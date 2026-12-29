//! Keep workers in their own worktrees and remove the ones they have finished.
use super::git;
use crate::targets;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde::Deserialize;
use std::{path::Path, process::Command};

#[derive(Args)]
pub struct Prune {
    /// Confirmed user_worker identity, e.g. alf_codex. Other workers' worktrees stay untouched.
    worker: String,
    /// List the result without removing anything.
    #[arg(long)]
    dry_run: bool,
    /// Also discard generated apps, including their .env, data/ and storage/. Inspect them first.
    #[arg(long)]
    discard_apps: bool,
}

#[derive(Debug, PartialEq)]
struct Worktree {
    path: String,
    head: String,
    branch: String,
}

/// The primary checkout stays free for the maintainer. Its Git directory is the shared one.
pub fn ensure_linked(root: &Path) -> Result<()> {
    let dir = |kind| git(root, &["rev-parse", "--path-format=absolute", kind]);
    ensure!(
        dir("--git-dir")? != dir("--git-common-dir")?,
        "This is the primary checkout, which stays free for the maintainer. Create a worktree first:\n  \
         git worktree add -b <branch> ../<branch> origin/main\n\
         Pass --remote-checkout only in a disposable remote environment."
    );
    Ok(())
}

/// Linked worktrees on a branch of this worker. Git lists the primary checkout first.
fn owned(list: &str, worker: &str) -> Vec<Worktree> {
    let prefix = format!("{worker}_");
    list.split("\0\0")
        .skip(1)
        .filter_map(|entry| {
            let field = |name: &str| entry.split('\0').find_map(|line| line.strip_prefix(name));
            let branch = field("branch refs/heads/")?;
            branch.starts_with(&prefix).then_some(Worktree {
                path: field("worktree ")?.into(),
                head: field("HEAD ")?.into(),
                branch: branch.into(),
            })
        })
        .collect()
}

/// Build output and dependencies that a command restores.
fn rebuildable(path: &str) -> bool {
    path.trim_end_matches('/').split('/').any(|part| {
        matches!(
            part,
            "target" | "node_modules" | "dist" | ".xtask" | ".pnpm-store" | ".vitest" | ".DS_Store"
        )
    })
}

/// Why a worktree must stay, or `None` when nothing in it would be lost.
fn blocker(
    root: &Path,
    tree: &Worktree,
    discard_apps: bool,
    merged: impl Fn(&str) -> Result<Vec<String>>,
) -> Result<Option<String>> {
    if Path::new(&tree.path).canonicalize()? == root.canonicalize()? {
        return Ok(Some("this is the current worktree".into()));
    }
    let status = git(
        Path::new(&tree.path),
        &["status", "--porcelain", "-z", "--ignored=matching"],
    )?;
    let (ignored, changed): (Vec<_>, Vec<_>) = status
        .split_terminator('\0')
        .partition(|line| line.starts_with("!! "));
    if !changed.is_empty() {
        return Ok(Some("it has uncommitted changes".into()));
    }
    let local: Vec<_> = ignored
        .iter()
        .map(|line| &line[3..])
        .filter(|path| !rebuildable(path) && !(discard_apps && path.starts_with("apps/")))
        .collect();
    if !local.is_empty() {
        return Ok(Some(format!(
            "inspect its ignored local data first, --discard-apps accepts generated apps: {}",
            local.join(", ")
        )));
    }
    if !merged(&tree.branch)?.contains(&tree.head) {
        return Ok(Some("no merged pull request has its current commit".into()));
    }
    Ok(None)
}

fn merged_heads(root: &Path, branch: &str) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    #[serde(rename_all = "camelCase")]
    struct Pull {
        head_ref_oid: String,
    }
    let output = Command::new("gh")
        .current_dir(root)
        .args(["pr", "list", "--state", "merged", "--head", branch])
        .args(["--json", "headRefOid"])
        .output()
        .context("Start gh")?;
    ensure!(
        output.status.success(),
        "gh pr list failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    let pulls: Vec<Pull> = serde_json::from_slice(&output.stdout)?;
    Ok(pulls.into_iter().map(|pull| pull.head_ref_oid).collect())
}

pub fn prune(args: Prune) -> Result<()> {
    let root = targets::root()?;
    let list = git(&root, &["worktree", "list", "--porcelain", "-z"])?;
    let trees = owned(&list, &args.worker);
    if trees.is_empty() {
        println!("No worktrees of {}.", args.worker);
    }
    for tree in trees {
        let reason = blocker(&root, &tree, args.discard_apps, |branch| {
            merged_heads(&root, branch)
        })
        .unwrap_or_else(|error| Some(format!("it cannot be checked: {error:#}")));
        if let Some(reason) = reason {
            println!("Keep {}: {reason}", tree.path);
        } else if args.dry_run {
            println!("Would remove {}", tree.path);
        } else {
            git(&root, &["worktree", "remove", &tree.path])?;
            // A squash merge leaves the branch unmerged for Git. Its tip was checked above.
            git(&root, &["branch", "-D", &tree.branch])?;
            println!("Removed {} and its local branch", tree.path);
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    #[test]
    fn only_finished_worktrees_of_the_worker_are_removable() -> Result<()> {
        let temp = tempfile::tempdir()?;
        let root = temp.path().join("primary");
        fs::create_dir(&root)?;
        git(&root, &["init", "-q", "-b", "main"])?;
        fs::write(
            root.join(".gitignore"),
            "/target/\n/apps/**\n/crates/*/admin/dist/\n.env\n",
        )?;
        git(&root, &["add", "."])?;
        let commit = |dir: &Path| {
            git(
                dir,
                &[
                    "-c",
                    "user.name=Test",
                    "-c",
                    "user.email=test@example.com",
                    "-c",
                    "commit.gpgsign=false",
                    "commit",
                    "-q",
                    "--allow-empty",
                    "-m",
                    "Test",
                ],
            )
        };
        commit(&root)?;
        for branch in ["alf_claude_repo_one", "alf_claude-2_repo_two"] {
            let path = temp.path().join(branch);
            git(
                &root,
                &[
                    "worktree",
                    "add",
                    "-q",
                    "-b",
                    branch,
                    path.to_str().unwrap(),
                ],
            )?;
        }
        let list = git(&root, &["worktree", "list", "--porcelain", "-z"])?;
        let trees = owned(&list, "alf_claude");
        assert_eq!(trees.len(), 1);
        let tree = &trees[0];
        assert_eq!(tree.branch, "alf_claude_repo_one");
        let path = temp.path().join("alf_claude_repo_one");

        assert!(ensure_linked(&root).is_err());
        assert!(ensure_linked(&path).is_ok());

        let merged = |_: &str| Ok(vec![tree.head.clone()]);
        let unmerged = |_: &str| Ok(vec![]);
        assert_eq!(blocker(&root, tree, false, merged)?, None);
        assert!(
            blocker(&path, tree, false, merged)?
                .unwrap()
                .contains("current")
        );
        assert!(blocker(&root, tree, false, unmerged)?.is_some());

        fs::create_dir(path.join("target"))?;
        fs::write(path.join("target/output"), "")?;
        fs::create_dir_all(path.join("crates/example/admin/dist"))?;
        fs::write(path.join("crates/example/admin/dist/index.js"), "")?;
        assert_eq!(blocker(&root, tree, false, merged)?, None);
        fs::write(path.join(".env"), "")?;
        assert!(
            blocker(&root, tree, false, merged)?
                .unwrap()
                .contains(".env")
        );
        assert!(blocker(&root, tree, true, merged)?.is_some());
        fs::remove_file(path.join(".env"))?;
        fs::create_dir_all(path.join("apps/example/data"))?;
        fs::write(path.join("apps/example/data/local.sqlite"), "")?;
        assert!(
            blocker(&root, tree, false, merged)?
                .unwrap()
                .contains("apps/example")
        );
        assert_eq!(blocker(&root, tree, true, merged)?, None);
        fs::write(path.join("draft"), "")?;
        assert!(
            blocker(&root, tree, false, merged)?
                .unwrap()
                .contains("uncommitted")
        );
        Ok(())
    }
}
