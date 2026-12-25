//! Check the net branch diff, including local edits, against its claimed issues.
use super::{IssueStatus, Work};
use crate::targets;
use anyhow::{Context, Result, bail, ensure};
use std::{collections::BTreeSet, env, path::Path, process::Command};

fn git(root: &Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git").current_dir(root).args(args).output()?;
    ensure!(
        output.status.success(),
        "git {} failed: {}",
        args.join(" "),
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).context("Git returned a non-UTF-8 path or revision")
}

fn merge_base(root: &Path, base: &str) -> Result<String> {
    let common = git(root, &["merge-base", "--", base, "HEAD"])
        .with_context(|| format!("No common base with {base}. Fetch the base and its history."))?;
    Ok(common.trim().to_owned())
}

fn changed_paths(root: &Path, base_tree: &str) -> Result<BTreeSet<String>> {
    // Check both sides of moves, even when Git would normally report only the destination.
    let tracked = git(
        root,
        &["diff", "--no-renames", "--name-only", "-z", base_tree, "--"],
    )?;
    let new = git(root, &["ls-files", "--others", "--exclude-standard", "-z"])?;
    Ok(tracked
        .split_terminator('\0')
        .chain(new.split_terminator('\0'))
        .map(str::to_owned)
        .collect())
}

fn owner<'a>(path: &str, registry: &'a BTreeSet<String>) -> Result<Option<&'a str>> {
    let scope = match path {
        "STATUS.md" | "pnpm-lock.yaml" => return Ok(None),
        "Cargo.toml" | "rust-toolchain.toml" => "repo/rust",
        "package.json" | "pnpm-workspace.yaml" | "vite.config.ts" => "repo/npm",
        "justfile" | ".gitignore" | ".agents/setup" | ".agents/resume" => "repo/xtask",
        "README.md"
        | "AGENTS.md"
        | "CLAUDE.md"
        | "LICENSE"
        | ".github/pull_request_template.md"
        | "apps/README.md"
        | "blueprints/README.md"
        | "crates/README.md"
        | "packages/README.md" => "repo/docs",
        _ if path.starts_with("work/") => return Ok(None),
        _ if path.starts_with("xtask/") || path.starts_with(".github/workflows/") => "repo/xtask",
        _ => {
            let mut parts = path.split('/');
            let (Some("crates" | "packages" | "blueprints"), Some(component), Some(_)) =
                (parts.next(), parts.next(), parts.next())
            else {
                bail!("unmapped path")
            };
            let mut matches = registry.iter().filter(|name| {
                !name.contains('*')
                    && !name.starts_with("repo/")
                    && name
                        .split_once('/')
                        .is_some_and(|(_, dir)| dir == component)
            });
            let first = matches.next().context("unmapped component")?;
            ensure!(matches.next().is_none(), "ambiguous component {component}");
            return Ok(Some(first));
        }
    };
    Ok(Some(
        registry
            .get(scope)
            .with_context(|| format!("unregistered scope {scope}"))?,
    ))
}

// A documentation edit to an already closed issue must not reactivate its scopes.
// Match only the stable ID, so moving a completed issue does not revive it either.
fn completed_at_base(root: &Path, base: &str) -> Result<BTreeSet<String>> {
    let files = git(
        root,
        &[
            "ls-tree",
            "-r",
            "--name-only",
            "-z",
            base,
            "--",
            "work/issues/",
        ],
    )?;
    let mut ids = BTreeSet::new();
    for path in files.split_terminator('\0').filter(|p| p.ends_with(".md")) {
        let contents = git(root, &["show", &format!("{base}:{path}")])?;
        #[derive(serde::Deserialize)]
        struct PreviousIssue {
            id: String,
            status: IssueStatus,
        }
        let previous: PreviousIssue = super::parse_front_matter(&contents)
            .with_context(|| format!("Cannot read issue at {base}:{path}"))?;
        if previous.status == IssueStatus::Done {
            ids.insert(previous.id);
        }
    }
    Ok(ids)
}

fn validate(work: &Work, branch: &str, paths: &BTreeSet<String>) -> Result<()> {
    let mut allowed = BTreeSet::new();
    for (path, issue) in &work.issues {
        if matches!(issue.status, IssueStatus::Active | IssueStatus::Done)
            && issue.assignee.as_deref() == Some(branch)
            && paths.contains(&format!("work/issues/{path}.md"))
        {
            println!("{}: {}", issue.id, issue.title);
            allowed.extend(
                issue
                    .scope
                    .iter()
                    .chain(&issue.affects)
                    .flatten()
                    .map(String::as_str),
            );
        }
    }
    println!("Declared on {branch}: {allowed:?}");
    let mut errors = Vec::new();
    for path in paths {
        match owner(path, &work.scopes) {
            Ok(None) => (),
            Ok(Some(scope)) => {
                if !allowed.iter().any(|name| {
                    name.strip_suffix('*')
                        .map_or(*name == scope, |prefix| scope.starts_with(prefix))
                }) {
                    errors.push(format!("{path}: {scope} outside scope and affects"));
                }
            }
            Err(error) => errors.push(format!("{path}: {error}")),
        }
    }
    ensure!(errors.is_empty(), "{}", errors.join("\n"));
    Ok(())
}

pub fn check() -> Result<()> {
    let root = targets::root()?;
    let mut work = Work::load(&root)?;
    work.validate()?;
    let base = env::var("MOOX_SCOPE_BASE").unwrap_or_else(|_| "origin/main".into());
    let branch = match env::var("MOOX_SCOPE_BRANCH") {
        Ok(value) => value,
        Err(_) => git(&root, &["branch", "--show-current"])?.trim().to_owned(),
    };
    ensure!(
        !branch.is_empty(),
        "Detached HEAD: set MOOX_SCOPE_BRANCH to the source branch"
    );
    let common = merge_base(&root, &base)?;
    let paths = changed_paths(&root, &common)?;
    let completed = completed_at_base(&root, &common)?;
    work.issues
        .retain(|_, issue| !completed.contains(&issue.id));
    validate(&work, &branch, &paths)?;
    println!("Scope OK: {} changed paths relative to {base}", paths.len());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::work::{parse_front_matter, parse_scopes};
    use std::{collections::BTreeMap, fs};

    const CLAIM: &str = "work/issues/moox/jobs_example_a1234.md";

    fn fixture() -> Work {
        let issue = parse_front_matter("---\nid: a1234\ntitle: Example\ntype: task\nstatus: active\npriority: 2\nscope: [moox/moox-jobs]\naffects: [datio/datio-source-*]\nassignee: worker\n---\n").unwrap();
        Work {
            scopes: parse_scopes(include_str!("../../../work/scopes.md")),
            issues: BTreeMap::from([("moox/jobs_example_a1234".into(), issue)]),
        }
    }

    fn paths(entries: &[&str]) -> BTreeSet<String> {
        entries.iter().map(|s| s.to_string()).collect()
    }

    #[test]
    fn checks_component_boundaries_and_reports_all_errors() {
        let mut work = fixture();
        let changed = paths(&[
            CLAIM,
            "packages/moox-jobs/index.ts",
            "crates/moox-jobs/src/lib.rs",
            "crates/datio-source-go/src/lib.rs",
            "blueprints/datio-worker/app.rs",
            "packages/moox-other/index.ts",
        ]);
        let error = validate(&work, "worker", &changed).unwrap_err().to_string();
        assert_eq!(error.lines().count(), 2);
        assert!(error.contains("blueprints/datio-worker/app.rs: datio/datio-worker"));
        assert!(error.contains("packages/moox-other/index.ts: unmapped"));
        let issue = work.issues.values_mut().next().unwrap();
        issue.status = IssueStatus::Done;
        issue.affects = Some(vec!["datio/*".into()]);
        validate(
            &work,
            "worker",
            &paths(&[CLAIM, "blueprints/datio-worker/app.rs"]),
        )
        .unwrap();
    }

    #[test]
    fn shared_files_need_no_claim_but_foreign_or_unrelated_issues_grant_nothing() {
        let mut work = fixture();
        validate(
            &work,
            "other",
            &paths(&[CLAIM, "work/scopes.md", "STATUS.md", "pnpm-lock.yaml"]),
        )
        .unwrap();
        let package = "packages/moox-jobs/src/index.ts";
        assert!(validate(&work, "worker", &paths(&[package])).is_err());
        let changed = paths(&[CLAIM, package]);
        assert!(validate(&work, "other", &changed).is_err());
        work.issues.values_mut().next().unwrap().status = IssueStatus::Open;
        assert!(validate(&work, "worker", &changed).is_err());
    }

    #[test]
    fn combines_claims_without_allowing_other_products() {
        let mut work = fixture();
        let other = parse_front_matter("---\nid: b1234\ntitle: Tooling\ntype: task\nstatus: done\npriority: 2\nscope: [repo/*]\nassignee: worker\n---\n").unwrap();
        work.issues.insert("repo/all_example_b1234".into(), other);
        let mut changed = paths(&[
            CLAIM,
            "work/issues/repo/all_example_b1234.md",
            "justfile",
            "packages/moox-jobs/src/index.ts",
        ]);
        validate(&work, "worker", &changed).unwrap();
        changed.insert("blueprints/alf-mx/app.rs".into());
        assert!(validate(&work, "worker", &changed).is_err());
    }

    #[test]
    fn repository_paths_and_ambiguous_names() {
        let mut work = fixture();
        for (path, scope) in [
            ("Cargo.toml", "repo/rust"),
            ("vite.config.ts", "repo/npm"),
            ("packages/README.md", "repo/docs"),
            (".github/workflows/ci.yml", "repo/xtask"),
        ] {
            assert_eq!(owner(path, &work.scopes).unwrap(), Some(scope));
        }
        work.scopes.insert("other/moox-jobs".into());
        assert!(owner("packages/moox-jobs/package.json", &work.scopes).is_err());
        assert!(owner("unregistered.txt", &work.scopes).is_err());
    }

    #[test]
    fn diff_includes_both_sides_of_moves_and_local_files() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        git(root, &["init", "-q"])?;
        fs::write(root.join("old file"), "tracked")?;
        fs::write(root.join("README.md"), "old")?;
        fs::create_dir_all(root.join("work/issues/repo"))?;
        fs::write(
            root.join("work/issues/repo/old.md"),
            "---\nid: a1234\nstatus: done\ntitle: Old\n---\n",
        )?;
        git(root, &["add", "."])?;
        let tree = git(root, &["write-tree"])?;
        assert_eq!(completed_at_base(root, tree.trim())?, paths(&["a1234"]));
        git(root, &["mv", "old file", "new file"])?;
        fs::write(root.join("README.md"), "changed")?;
        fs::write(root.join("untracked"), "new")?;
        assert_eq!(
            changed_paths(root, tree.trim())?,
            paths(&["old file", "new file", "README.md", "untracked"])
        );
        assert!(merge_base(root, "missing-base").is_err());
        Ok(())
    }
}
