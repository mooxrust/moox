//! Explicit, signed issue writes in the caller's published worktree.
use super::{
    INDEX, Issue, IssueStatus, IssueType, Work, git, location, parse_front_matter, valid_id,
};
use crate::targets;
use anyhow::{Context, Result, bail, ensure};
use clap::Args;
use serde::Deserialize;
use std::{collections::BTreeMap, fs, path::Path, process::Command};

#[derive(Args)]
pub struct Create {
    /// Confirmed user_worker identity, e.g. alf_codex.
    worker: String,
    title: String,
    #[arg(long)]
    description: String,
    /// Acceptance criterion. Repeat for multiple criteria.
    #[arg(long, required = true)]
    done: Vec<String>,
    /// Repeat for multiple scopes. Omit for the inbox.
    #[arg(long)]
    scope: Vec<String>,
    #[arg(long)]
    affects: Vec<String>,
    #[arg(long)]
    parent: Option<String>,
    #[arg(long)]
    blocked_by: Vec<String>,
    #[arg(long, default_value_t = 7, value_parser = clap::value_parser!(u8).range(1..=7))]
    priority: u8,
    #[arg(long = "type", value_enum, default_value = "task")]
    kind: IssueType,
    /// Allow the primary checkout. Only for disposable remote environments without a maintainer.
    #[arg(long)]
    remote_checkout: bool,
}

#[derive(Args)]
pub struct Claim {
    id: String,
    /// Confirmed user_worker identity, e.g. alf_codex.
    worker: String,
    /// Confirm an explicit direct implementation request from a maintainer for an open issue.
    #[arg(long)]
    direct_request: bool,
    /// Allow the primary checkout. Only for disposable remote environments without a maintainer.
    #[arg(long)]
    remote_checkout: bool,
}

pub enum Action {
    Create(Create),
    Claim(Claim),
}

fn new_id() -> String {
    const ALPHABET: &[u8] = b"abcdefghijklmnopqrstuvwxyz0123456789";
    uuid::Uuid::new_v4().as_bytes()[..5]
        .iter()
        .enumerate()
        .map(|(i, b)| ALPHABET[*b as usize % if i == 0 { 26 } else { 36 }] as char)
        .collect()
}

fn draft(args: Create, id: &str) -> Result<(String, String)> {
    ensure!(
        !args.title.trim().is_empty() && !args.title.contains(['\n', '\r']),
        "Use a one-line title"
    );
    ensure!(
        !args.description.trim().is_empty() && args.done.iter().all(|d| !d.trim().is_empty()),
        "Provide a description and acceptance criteria"
    );
    let slug = args
        .title
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|s| !s.is_empty())
        .collect::<Vec<_>>()
        .join("-")
        .to_ascii_lowercase();
    let slug = slug[..slug.len().min(64)].trim_end_matches('-');
    ensure!(!slug.is_empty(), "Include letters or digits in the title");
    let (dir, prefix) = args
        .scope
        .first()
        .map(|s| location(s))
        .unwrap_or_else(|| ("inbox".into(), String::new()));
    let key = format!("{dir}/{prefix}{slug}_{id}");
    let issue = Issue {
        id: id.into(),
        title: args.title,
        r#type: args.kind,
        status: IssueStatus::Open,
        priority: args.priority,
        scope: Some(args.scope),
        affects: Some(args.affects),
        parent: args.parent,
        blocked_by: Some(args.blocked_by),
        assignee: None,
        _github: None,
    };
    let yaml = serde_yaml_ng::to_string(&issue)?;
    let criteria = args.done.join("\n- ");
    Ok((
        key,
        format!(
            "---\n{yaml}---\n\n# {}\n\n## Description\n\n{}\n\n## Done when\n\n- {criteria}\n",
            issue.title, args.description
        ),
    ))
}

fn claimable(work: &Work, args: &Claim) -> Result<String> {
    let (key, issue) = work
        .issues
        .iter()
        .find(|(_, i)| i.id == args.id)
        .with_context(|| format!("Unknown issue {}", args.id))?;
    ensure!(
        issue.status == IssueStatus::Ready
            || (args.direct_request && issue.status == IssueStatus::Open),
        "{} is {:?}. Claim a ready issue or confirm a direct maintainer request for open work.",
        issue.id,
        issue.status
    );
    ensure!(issue.assignee.is_none(), "Already assigned: {}", issue.id);
    ensure!(
        issue.scope.as_ref().is_some_and(|s| !s.is_empty()),
        "Set a registered scope before claiming {}",
        issue.id
    );
    for id in issue.blocked_by.iter().flatten() {
        ensure!(
            work.issues
                .values()
                .any(|i| &i.id == id && i.status == IssueStatus::Done),
            "{} is blocked by {id}",
            issue.id
        );
    }
    Ok(key.clone())
}

// Change only the two top-level fields, keeping comments and Markdown intact.
fn assign(text: &str, branch: &str) -> Result<String> {
    let newline = if text.starts_with("---\r\n") {
        "\r\n"
    } else {
        "\n"
    };
    let normalized = text.replace("\r\n", "\n");
    let (header, body) = normalized
        .split_once("\n---\n")
        .context("Missing issue header")?;
    let mut lines = header
        .lines()
        .map(|line| {
            if line.starts_with("status:") {
                "status: active".to_string()
            } else if line.starts_with("assignee:") {
                format!("assignee: {branch}")
            } else {
                line.to_string()
            }
        })
        .collect::<Vec<_>>();
    if !lines.iter().any(|s| s.starts_with("assignee:")) {
        lines.push(format!("assignee: {branch}"));
    }
    let result = format!("{}\n---\n{body}", lines.join("\n")).replace('\n', newline);
    let issue: Issue = parse_front_matter(&result)?;
    ensure!(
        issue.status == IssueStatus::Active && issue.assignee.as_deref() == Some(branch),
        "Cannot update issue header"
    );
    Ok(result)
}

fn check_branch(branch: &str, worker: &str, registry: &str) -> Result<()> {
    let parts: Vec<_> = branch.split('_').collect();
    ensure!(
        parts.len() == 4
            && parts
                .iter()
                .all(|part| part.split('-').all(|word| !word.is_empty()
                    && word
                        .bytes()
                        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit()))),
        "Use a dedicated user_worker_product_details branch, got {branch:?}"
    );
    ensure!(
        format!("{}_{}", parts[0], parts[1]) == worker,
        "Worker {worker} does not match {branch}"
    );
    let prefix = format!("| `{}` |", parts[0]);
    ensure!(
        registry
            .split_once("### Identity registry")
            .is_some_and(|(_, section)| section
                .split("\n### ")
                .next()
                .unwrap_or_default()
                .lines()
                .any(|s| s.starts_with(&prefix))),
        "Unknown user prefix {}",
        parts[0]
    );
    Ok(())
}

#[derive(Deserialize)]
struct Record {
    id: String,
    status: IssueStatus,
    assignee: Option<String>,
}

fn check_record(
    record: Record,
    id: &str,
    source: &str,
    branch: &str,
    creating: bool,
) -> Result<()> {
    if record.id != id {
        return Ok(());
    }
    if creating {
        bail!("Issue {id} already exists on {source}");
    }
    if record.status == IssueStatus::Active && record.assignee.as_deref() != Some(branch) {
        bail!(
            "Competing claim for {id} on {source}: {}. Stop and contact a maintainer.",
            record.assignee.as_deref().unwrap_or("unknown assignee")
        );
    }
    Ok(())
}

// Worktrees can hold a claim that has not been committed or published yet.
fn check_worktrees(root: &Path, id: &str, branch: &str, creating: bool) -> Result<()> {
    let list = git(root, &["worktree", "list", "--porcelain", "-z"])?;
    let suffix = format!("_{id}.md");
    for dir in list.split('\0').filter_map(|s| s.strip_prefix("worktree ")) {
        let path = Path::new(dir).join("work/issues");
        if !path.try_exists()? {
            continue;
        }
        for product in fs::read_dir(path)? {
            let product = product?;
            if !product.file_type()?.is_dir() {
                continue;
            }
            for file in fs::read_dir(product.path())? {
                let file = file?;
                if !file.file_name().to_string_lossy().ends_with(&suffix) {
                    continue;
                }
                ensure!(
                    file.file_type()?.is_file(),
                    "Expected an issue file: {:?}",
                    file.path()
                );
                let text = fs::read_to_string(file.path())?;
                check_record(parse_front_matter(&text)?, id, dir, branch, creating)?;
            }
        }
    }
    Ok(())
}

// Check refs directly. A filtered overview or an account login is not ownership evidence.
fn refresh(root: &Path, branch: &str, id: &str, creating: bool) -> Result<()> {
    git(root, &["fetch", "--all"])?;
    let head = git(root, &["rev-parse", "HEAD"])?;
    let refs = git(
        root,
        &[
            "for-each-ref",
            "--format=%(refname) %(objectname)",
            "refs/heads",
            "refs/remotes",
        ],
    )?;
    let refs: BTreeMap<_, _> = refs
        .lines()
        .filter_map(|line| line.split_once(' '))
        .collect();
    let remote = git(root, &["ls-remote", "--heads", "origin"])?;
    let mut published = false;
    for line in remote.lines() {
        let (sha, name) = line
            .split_once("\trefs/heads/")
            .context("Invalid remote branch")?;
        ensure!(
            refs.get(format!("refs/remotes/origin/{name}").as_str()) == Some(&sha),
            "Cannot inspect origin/{name} at {sha}. Fetch all heads and retry."
        );
        if name == branch {
            ensure!(
                head.trim() == sha,
                "Local and published branch tips differ. Inspect {branch} before continuing."
            );
            published = true;
        }
    }
    ensure!(
        published,
        "Publish the assigned branch on origin before writing issues"
    );
    check_worktrees(root, id, branch, creating)?;
    let suffix = format!("_{id}.md");
    for (name, sha) in refs {
        let files = git(
            root,
            &[
                "ls-tree",
                "-r",
                "--name-only",
                "-z",
                sha,
                "--",
                "work/issues/",
            ],
        )?;
        for path in files
            .split_terminator('\0')
            .filter(|p| p.ends_with(&suffix))
        {
            let text = git(root, &["show", &format!("{sha}:{path}")])?;
            let record: Record =
                parse_front_matter(&text).with_context(|| format!("{name}:{path}"))?;
            if name == "refs/remotes/origin/main" && !creating {
                ensure!(
                    !matches!(record.status, IssueStatus::Done | IssueStatus::Dropped),
                    "{id} is closed on origin/main"
                );
            }
            check_record(record, id, name, branch, creating)?;
        }
    }
    Ok(())
}

fn verify_github(root: &Path, sha: &str) -> Result<()> {
    let url = git(root, &["remote", "get-url", "--push", "origin"])?;
    let url = url.trim().trim_end_matches(".git");
    let Some(repo) = url
        .strip_prefix("https://github.com/")
        .or_else(|| url.strip_prefix("git@github.com:"))
    else {
        eprintln!("GitHub verification unavailable for this remote. Verify {sha} before review.");
        return Ok(());
    };
    let result = Command::new("gh")
        .current_dir(root)
        .args([
            "api",
            "--hostname",
            "github.com",
            &format!("repos/{repo}/commits/{sha}"),
            "--jq",
            ".commit.verification.verified",
        ])
        .output()
        .with_context(|| format!("Published {sha}. Check GitHub verification manually."))?;
    ensure!(
        result.status.success() && result.stdout.trim_ascii() == b"true",
        "Published {sha}, but GitHub verification was not confirmed. Stop and inspect the signature."
    );
    Ok(())
}

pub fn run(action: Action) -> Result<()> {
    let root = targets::root()?;
    let _lock = crate::lock_workspace(&root)?;
    let branch = git(&root, &["branch", "--show-current"])?;
    let branch = branch.trim();
    let (worker, id, creating, remote_checkout) = match &action {
        Action::Create(a) => (&a.worker, new_id(), true, a.remote_checkout),
        Action::Claim(a) => (&a.worker, a.id.clone(), false, a.remote_checkout),
    };
    if !remote_checkout {
        super::worktree::ensure_linked(&root)?;
    }
    ensure!(valid_id(&id), "Invalid issue ID {id}");
    check_branch(
        branch,
        worker,
        &fs::read_to_string(root.join("work/README.md"))?,
    )?;
    ensure!(
        git(&root, &["status", "--porcelain", "--", "work", INDEX])?.is_empty(),
        "Commit or resolve pending work/ and STATUS.md changes first"
    );
    let initial_head = git(&root, &["rev-parse", "HEAD"])?;
    let mut work = Work::load(&root)?;
    work.validate()?;
    ensure!(
        fs::read_to_string(root.join(INDEX))?.replace("\r\n", "\n") == work.index(),
        "STATUS.md is stale. Run just status first."
    );
    let (key, text, verb) = match action {
        Action::Create(args) => {
            ensure!(
                args.scope
                    .iter()
                    .chain(&args.affects)
                    .all(|s| work.scopes.contains(s)),
                "Unknown scope. See work/scopes.md"
            );
            let (key, text) = draft(args, &id)?;
            (key, text, "Create")
        }
        Action::Claim(args) => {
            let key = claimable(&work, &args)?;
            let text = fs::read_to_string(root.join(format!("work/issues/{key}.md")))?;
            let text = assign(&text, branch)?;
            (key, text, "Claim")
        }
    };
    let path = format!("work/issues/{key}.md");
    let previous = work.issues.insert(key, parse_front_matter(&text)?);
    ensure!(
        previous.is_none() == creating,
        "Unexpected issue path collision at {path}"
    );
    work.validate()?;
    let index = work.index();
    refresh(&root, branch, &id, creating)?;
    ensure!(
        git(&root, &["status", "--porcelain", "--", "work", INDEX])?.is_empty(),
        "Work files changed during discovery"
    );
    ensure!(
        git(&root, &["rev-parse", "HEAD"])? == initial_head
            && git(&root, &["branch", "--show-current"])?.trim() == branch,
        "Branch changed during discovery"
    );
    let file = root.join(&path);
    if creating {
        use std::io::Write;
        fs::create_dir_all(file.parent().context("Missing issue directory")?)?;
        fs::File::create_new(&file)?.write_all(text.as_bytes())?;
    } else {
        fs::write(&file, text)?;
    }
    if fs::read_to_string(root.join(INDEX))?.replace("\r\n", "\n") != index {
        fs::write(root.join(INDEX), index)?;
    }
    super::check()?;
    git(&root, &["add", "--", &path, INDEX])?;
    let message = format!("{verb} issue {id} on {branch}");
    git(
        &root,
        &["commit", "-S", "--only", "-m", &message, "--", &path, INDEX],
    )
    .context(
        "Signed commit failed. Inspect the worktree and arrange a signing handoff if needed.",
    )?;
    let sha = git(&root, &["rev-parse", "HEAD"])?;
    let sha = sha.trim();
    println!("{message}: {path} ({sha})");
    git(
        &root,
        &["push", "origin", &format!("{sha}:refs/heads/{branch}")],
    )
    .context(
        "Push failed. The signed commit remains local. Inspect remote changes before retrying.",
    )?;
    refresh(&root, branch, &id, false)
        .context("Published. Post-publication check failed. Stop before implementation.")?;
    verify_github(&root, sha)?;
    println!("Published {id} on {branch}. No competing claim found.");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    fn example() -> Create {
        Create {
            worker: "alf_codex".into(),
            title: "Check: jobs & UI".into(),
            description: "An example".into(),
            done: vec!["One".into(), "Two".into()],
            scope: vec![],
            affects: vec![],
            parent: None,
            blocked_by: vec![],
            priority: 7,
            kind: IssueType::Task,
            remote_checkout: false,
        }
    }

    #[test]
    fn new_issues_are_open_and_yaml_safe() -> Result<()> {
        assert!(valid_id(&new_id()));
        let mut args = example();
        args.title = "true".into();
        let (key, text) = draft(args, "a1234")?;
        assert_eq!(key, "inbox/true_a1234");
        let issue: Issue = parse_front_matter(&text)?;
        assert_eq!(issue.title, "true");
        assert_eq!(issue.status, IssueStatus::Open);
        assert!(issue.assignee.is_none());
        assert!(text.contains("- One\n- Two"));
        let mut args = example();
        args.scope.push("moox/moox-jobs".into());
        let (key, text) = draft(args, "b1234")?;
        assert_eq!(key, "moox/jobs_check-jobs-ui_b1234");
        assert_eq!(
            parse_front_matter::<Issue>(&text)?.title,
            "Check: jobs & UI"
        );
        Ok(())
    }

    #[test]
    fn assignment_changes_only_front_matter() -> Result<()> {
        let (_, text) = draft(example(), "a1234")?;
        let text =
            format!("{text}\nstatus: unchanged\nassignee: unchanged\n").replace('\n', "\r\n");
        let assigned = assign(&text, "alf_codex_repo_sample")?;
        assert!(assigned.ends_with("status: unchanged\r\nassignee: unchanged\r\n"));
        assert_eq!(
            parse_front_matter::<Issue>(&assigned)?.assignee.as_deref(),
            Some("alf_codex_repo_sample")
        );
        Ok(())
    }

    #[test]
    fn only_approved_scoped_unblocked_work_is_claimable() -> Result<()> {
        let mut args = Claim {
            id: "a1234".into(),
            worker: "alf_codex".into(),
            direct_request: false,
            remote_checkout: false,
        };
        let (key, text) = draft(example(), "a1234")?;
        let mut work = Work {
            scopes: BTreeSet::new(),
            issues: BTreeMap::from([(key.clone(), parse_front_matter(&text)?)]),
        };
        let update = |work: &mut Work, status| work.issues.get_mut(&key).unwrap().status = status;
        update(&mut work, IssueStatus::Ready);
        assert!(claimable(&work, &args).is_err());
        work.issues.get_mut(&key).unwrap().scope = Some(vec!["repo/docs".into()]);
        assert!(claimable(&work, &args).is_ok());
        update(&mut work, IssueStatus::Open);
        assert!(claimable(&work, &args).is_err());
        args.direct_request = true;
        assert!(claimable(&work, &args).is_ok());
        for status in [IssueStatus::Done, IssueStatus::Dropped, IssueStatus::Active] {
            update(&mut work, status);
            assert!(claimable(&work, &args).is_err());
        }
        update(&mut work, IssueStatus::Ready);
        work.issues.get_mut(&key).unwrap().blocked_by = Some(vec!["b1234".into()]);
        assert!(claimable(&work, &args).is_err());
        let (_, text) = draft(example(), "b1234")?;
        let mut blocker: Issue = parse_front_matter(&text)?;
        blocker.status = IssueStatus::Done;
        work.issues.insert("blocker".into(), blocker);
        assert!(claimable(&work, &args).is_ok());
        Ok(())
    }

    #[test]
    fn shared_accounts_do_not_hide_competing_workers() {
        let registry = include_str!("../../../work/README.md");
        let branch = "alf_codex_repo_one";
        assert!(check_branch(branch, "alf_codex", registry).is_ok());
        assert!(check_branch(branch, "alf_cursor", registry).is_err());
        assert!(check_branch("main", "alf_codex", registry).is_err());
        assert!(check_branch("unknown_codex_repo_one", "unknown_codex", registry).is_err());
        let claim = |owner: &str| Record {
            id: "a1234".into(),
            status: IssueStatus::Active,
            assignee: Some(owner.into()),
        };
        assert!(check_record(claim(branch), "a1234", "origin", branch, false).is_ok());
        assert!(
            check_record(
                claim("alf_cursor_repo_two"),
                "a1234",
                "origin",
                branch,
                false
            )
            .is_err()
        );
        assert!(check_record(claim(branch), "a1234", "origin", branch, true).is_err());
    }
}
