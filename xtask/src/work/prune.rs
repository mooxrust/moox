//! Remove finished issues that main has recorded and nothing refers to any more.
use super::{INDEX, IssueStatus, Work, git, parse_front_matter};
use crate::targets;
use anyhow::{Context, Result, ensure};
use clap::Args;
use serde::Deserialize;
use std::{collections::BTreeMap, fs, io::ErrorKind, path::Path};

const BASE: &str = "origin/main";

#[derive(Args)]
pub struct Prune {
    /// List the result without deleting files.
    #[arg(long)]
    dry_run: bool,
}

#[derive(Deserialize)]
struct Record {
    status: IssueStatus,
}

/// Finds an ID as a whole word. An underscore separates words, as in issue file names.
fn mentions(text: &str, id: &str) -> bool {
    text.match_indices(id).any(|(start, _)| {
        let word = |c: char| c.is_ascii_alphanumeric();
        !text[..start].ends_with(word) && !text[start + id.len()..].starts_with(word)
    })
}

/// Finished issues whose exact current text is recorded on the base, by path and ID.
fn finished(root: &Path, work: &Work, base: &str) -> Result<BTreeMap<String, String>> {
    let mut result = BTreeMap::new();
    let recorded = git(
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
    let recorded: Vec<_> = recorded.split_terminator('\0').collect();
    for (key, issue) in &work.issues {
        let path = format!("work/issues/{key}.md");
        if issue.status != IssueStatus::Done || !recorded.contains(&path.as_str()) {
            continue;
        }
        let text = git(root, &["show", &format!("{base}:{path}")])?;
        let record: Record = parse_front_matter(&text).with_context(|| format!("{base}:{path}"))?;
        let current = fs::read_to_string(root.join(&path))?;
        if record.status == IssueStatus::Done
            && current.replace("\r\n", "\n") == text.replace("\r\n", "\n")
        {
            result.insert(path, issue.id.clone());
        }
    }
    Ok(result)
}

/// All tracked and new files. Paths count as text, so a file name can refer to an issue.
fn contents(root: &Path) -> Result<BTreeMap<String, String>> {
    let list = git(
        root,
        &[
            "ls-files",
            "--cached",
            "--others",
            "--exclude-standard",
            "-z",
        ],
    )?;
    let mut files = BTreeMap::new();
    for path in list.split_terminator('\0') {
        let file = root.join(path);
        let bytes = match fs::read(&file) {
            Ok(bytes) => bytes,
            // Deleted but not staged, or a link to a directory.
            Err(error) if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::IsADirectory) => {
                continue;
            }
            Err(error) => return Err(error).with_context(|| format!("Read {path}")),
        };
        files.insert(
            path.to_owned(),
            format!("{path}\n{}", String::from_utf8_lossy(&bytes)),
        );
    }
    Ok(files)
}

/// Splits the candidates into removable paths and kept paths with the files that mention them.
/// Mentions in issues that are removed as well do not count.
fn split(
    mut candidates: BTreeMap<String, String>,
    files: &BTreeMap<String, String>,
) -> (Vec<String>, BTreeMap<String, Vec<String>>) {
    let mut kept = BTreeMap::new();
    loop {
        let mut blocked = BTreeMap::new();
        for (path, id) in &candidates {
            let users: Vec<_> = files
                .iter()
                .filter(|(file, text)| !candidates.contains_key(*file) && mentions(text, id))
                .map(|(file, _)| file.clone())
                .collect();
            if !users.is_empty() {
                blocked.insert(path.clone(), users);
            }
        }
        if blocked.is_empty() {
            return (candidates.into_keys().collect(), kept);
        }
        candidates.retain(|path, _| !blocked.contains_key(path));
        kept.append(&mut blocked);
    }
}

pub fn run(args: Prune) -> Result<()> {
    let root = targets::root()?;
    let _lock = crate::lock_workspace(&root)?;
    let mut work = Work::load(&root)?;
    work.validate()?;
    let (removable, kept) = split(finished(&root, &work, BASE)?, &contents(&root)?);
    for (path, users) in &kept {
        println!("Keep {path}: mentioned in {}", users.join(", "));
    }
    let verb = if args.dry_run {
        "Would remove"
    } else {
        "Remove"
    };
    for path in &removable {
        println!("{verb} {path}");
    }

    // Check the remaining issues before touching any file.
    work.issues
        .retain(|key, _| !removable.contains(&format!("work/issues/{key}.md")));
    work.validate()?;
    if !args.dry_run {
        ensure!(
            fs::read_to_string(root.join(INDEX))?.replace("\r\n", "\n") == work.index(),
            "{INDEX} is stale. Run `just status` first."
        );
        for path in &removable {
            fs::remove_file(root.join(path)).with_context(|| format!("Remove {path}"))?;
        }
    }
    println!(
        "{} finished issues on {BASE}: {} removable, {} still mentioned",
        removable.len() + kept.len(),
        removable.len(),
        kept.len()
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::work::parse_scopes;

    fn map(entries: &[(&str, &str)]) -> BTreeMap<String, String> {
        entries
            .iter()
            .map(|(a, b)| (a.to_string(), b.to_string()))
            .collect()
    }

    #[test]
    fn mentions_match_whole_ids_only() {
        for text in [
            "a1234",
            "(repo/all_x_a1234.md)",
            "see a1234.",
            "[a1234, b1234]",
        ] {
            assert!(mentions(text, "a1234"), "{text}");
        }
        for text in ["", "a12345", "xa1234", "a123"] {
            assert!(!mentions(text, "a1234"), "{text}");
        }
        assert!(mentions("xa1234 a1234", "a1234"));
    }

    #[test]
    fn keeps_mentioned_issues_and_everything_they_mention() {
        let files = map(&[
            ("a_a1234.md", "a1234"),
            ("b_b1234.md", "b1234 parent: a1234"),
            ("c_c1234.md", "c1234 blocked_by: d1234"),
            ("d_d1234.md", "d1234 see c1234"),
            ("README.md", "history in b1234"),
        ]);
        let candidates = map(&[
            ("a_a1234.md", "a1234"),
            ("b_b1234.md", "b1234"),
            ("c_c1234.md", "c1234"),
            ("d_d1234.md", "d1234"),
        ]);
        let (removable, kept) = split(candidates, &files);
        assert_eq!(removable, ["c_c1234.md", "d_d1234.md"]);
        assert_eq!(kept["b_b1234.md"], ["README.md"]);
        assert_eq!(kept["a_a1234.md"], ["b_b1234.md"]);
    }

    #[test]
    fn only_unchanged_issues_that_are_done_on_the_base_qualify() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let root = tmp.path();
        let dir = root.join("work/issues/repo");
        fs::create_dir_all(&dir)?;
        fs::write(root.join("work/scopes.md"), "| `repo/xtask` | |\n")?;
        let write = |id: &str, status: &str, body: &str| {
            fs::write(
                dir.join(format!("xtask_x_{id}.md")),
                format!(
                    "---\nid: {id}\ntitle: X\ntype: task\nstatus: {status}\npriority: 4\nscope: [repo/xtask]\n---\n{body}"
                ),
            )
        };
        for (id, status) in [
            ("a1234", "done"),
            ("b1234", "done"),
            ("c1234", "active"),
            ("e1234", "dropped"),
        ] {
            write(id, status, "")?;
        }
        git(root, &["init", "-q"])?;
        git(root, &["add", "."])?;
        let tree = git(root, &["write-tree"])?;
        write("b1234", "done", "edited")?; // unrecorded text
        write("c1234", "done", "")?; // closed on this branch only
        write("d1234", "done", "")?; // new on this branch
        let work = Work::load(root)?;
        assert_eq!(work.scopes, parse_scopes("| `repo/xtask` |"));
        let found = finished(root, &work, tree.trim())?;
        assert_eq!(
            found,
            map(&[("work/issues/repo/xtask_x_a1234.md", "a1234")])
        );
        assert_eq!(contents(root)?.len(), 6);
        assert!(finished(root, &work, "missing-base").is_err());
        Ok(())
    }
}
