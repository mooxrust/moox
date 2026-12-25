//! Read branch tips without switching worktrees, fetching, or executing branch code.
use super::{IssueStatus, git, parse_front_matter, parse_scopes};
use crate::targets;
use anyhow::{Context, Result, ensure};
use serde::Deserialize;
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::Write,
    fs,
    path::Path,
};

// Historical branches can still have extra fields and non-numeric priorities.
// Only work-check enforces the current schema.
#[derive(Clone, Debug, Deserialize, Eq, PartialEq)]
struct Entry {
    id: String,
    title: String,
    status: IssueStatus,
    priority: String,
    scope: Option<Vec<String>>,
    affects: Option<Vec<String>>,
    assignee: Option<String>,
    parent: Option<String>,
    blocked_by: Option<Vec<String>>,
}

fn overlaps(name: &str, query: &str) -> bool {
    name == query
        || name.strip_suffix('*').is_some_and(|p| query.starts_with(p))
        || query.strip_suffix('*').is_some_and(|p| name.starts_with(p))
}

impl Entry {
    fn open(&self) -> bool {
        !matches!(self.status, IssueStatus::Done | IssueStatus::Dropped)
    }

    fn matches(&self, query: &str) -> bool {
        self.scope
            .iter()
            .chain(&self.affects)
            .flatten()
            .any(|name| overlaps(name, query))
    }

    fn links(&self) -> impl Iterator<Item = &String> {
        self.parent.iter().chain(self.blocked_by.iter().flatten())
    }
}

#[derive(Debug)]
struct Row {
    entry: Entry,
    source: String,
    path: String,
    legacy: bool,
}

struct Tip {
    name: String,
    sha: String,
    age: String,
}

fn tips(root: &Path) -> Result<Vec<Tip>> {
    let output = git(
        root,
        &[
            "for-each-ref",
            "--format=%(refname)%09%(objectname)%09%(committerdate:relative)%09%(symref)",
            "refs/heads",
            "refs/remotes",
        ],
    )?;
    let mut tips = Vec::new();
    for line in output.lines() {
        let fields: Vec<_> = line.split('\t').collect();
        ensure!(fields.len() == 4, "Unexpected Git ref: {line}");
        if !fields[3].is_empty() {
            continue;
        }
        let name = fields[0]
            .trim_start_matches("refs/heads/")
            .trim_start_matches("refs/remotes/");
        tips.push(Tip {
            name: name.into(),
            sha: fields[1].into(),
            age: fields[2].into(),
        });
    }
    Ok(tips)
}

type Tree = BTreeMap<String, String>;

fn tree(root: &Path, revision: &str) -> Result<Tree> {
    let output = git(
        root,
        &["ls-tree", "-r", "-z", revision, "--", "work/issues/"],
    )?;
    let mut files = Tree::new();
    for line in output.split_terminator('\0') {
        let (info, path) = line.split_once('\t').context("Invalid Git tree entry")?;
        if path.ends_with(".md") {
            files.insert(
                path.into(),
                info.split_whitespace()
                    .last()
                    .context("Missing blob ID")?
                    .into(),
            );
        }
    }
    Ok(files)
}

fn branch_files(files: &mut Tree, ancestor: &Tree, integrated: &BTreeSet<&str>) -> bool {
    files.retain(|path, oid| ancestor.get(path) != Some(oid));
    let changed = !files.is_empty();
    files.retain(|_, oid| !integrated.contains(oid.as_str()));
    changed && files.is_empty()
}

fn collect(root: &Path) -> Result<Vec<Row>> {
    let head = git(root, &["rev-parse", "HEAD"])?;
    let head = head.trim();
    let branch = git(root, &["branch", "--show-current"])?;
    let age = git(root, &["log", "-1", "--format=%cr", "HEAD"])?;
    let local = if branch.trim().is_empty() {
        &head[..12]
    } else {
        branch.trim()
    };
    let source = format!("{local} (worktree, {})", age.trim());
    let mut rows = Vec::new();
    let mut current = BTreeMap::new();
    for (key, entry) in super::load_dir::<Entry>(&root.join("work/issues"))? {
        current.insert(entry.id.clone(), entry.clone());
        rows.push(Row {
            entry,
            path: format!("work/issues/{key}.md"),
            source: source.clone(),
            legacy: false,
        });
    }

    let refs = tips(root)?;
    let base = ["origin/main", "main"]
        .into_iter()
        .find_map(|name| refs.iter().find(|r| r.name == name))
        .map_or(head, |r| r.sha.as_str());
    // A squash changes commit IDs but preserves identical issue blobs. Include
    // earlier versions so later edits on main do not resurrect an old claim.
    let history = git(
        root,
        &[
            "rev-list",
            "--objects",
            "--no-object-names",
            base,
            "--",
            "work/issues/",
        ],
    )?;
    let integrated: BTreeSet<_> = history.lines().collect();
    let mut groups = BTreeMap::<&str, Vec<&Tip>>::new();
    for tip in &refs {
        if tip.sha != head {
            groups.entry(&tip.sha).or_default().push(tip);
        }
    }
    // A diverging base may contain newer decisions than the worktree.
    let fork = if head != base {
        match git(root, &["merge-base", base, head]) {
            Ok(id) => tree(root, id.trim())?,
            Err(err) => {
                eprintln!("Warning: {err}. Showing all available base differences.");
                Tree::new()
            }
        }
    } else {
        Tree::new()
    };
    let mut blobs = BTreeMap::<String, (Entry, bool)>::new();
    for (sha, aliases) in groups {
        let label = aliases
            .iter()
            .map(|r| r.name.as_str())
            .collect::<Vec<_>>()
            .join(", ");
        let suffix = if sha == base { "base, " } else { "" };
        let source = format!("{label} ({suffix}{})", aliases[0].age);
        let mut files = tree(root, sha)?;
        if sha != base {
            let ancestor = match git(root, &["merge-base", base, sha]) {
                Ok(rev) => tree(root, rev.trim())?,
                Err(err) => {
                    eprintln!("Warning: {label}: {err}. Showing all available issue differences.");
                    Tree::new()
                }
            };
            if branch_files(&mut files, &ancestor, &integrated) {
                eprintln!(
                    "{label}: issue versions already in main history (possible squash merge)"
                );
            }
        }
        for (path, oid) in files {
            if !blobs.contains_key(&oid) {
                let text = git(root, &["cat-file", "blob", &oid])?;
                let item = parse_front_matter(&text).with_context(|| format!("{label}:{path}"))?;
                let legacy = text
                    .lines()
                    .skip(1)
                    .take_while(|line| *line != "---")
                    .any(|line| line.starts_with("milestone:"));
                blobs.insert(oid.clone(), (item, legacy));
            }
            let (entry, legacy) = blobs[&oid].clone();
            if sha == base
                && current.get(&entry.id).is_some_and(|local| {
                    local == &entry
                        || (fork.get(&path) == Some(&oid) && entry.status != IssueStatus::Active)
                })
            {
                continue;
            }
            rows.push(Row {
                entry,
                source: source.clone(),
                path,
                legacy,
            });
        }
    }
    Ok(rows)
}

fn render(rows: &[Row], query: Option<&str>, context: bool) -> String {
    let mut selected = BTreeSet::new();
    let mut owners = BTreeMap::<&str, BTreeSet<&str>>::new();
    for row in rows {
        let item = &row.entry;
        if item.open() && query.is_none_or(|q| item.matches(q)) {
            selected.insert(item.id.as_str());
        }
        if item.status == IssueStatus::Active
            && let Some(owner) = &item.assignee
        {
            owners.entry(&item.id).or_default().insert(owner);
        }
    }
    if context {
        loop {
            let count = selected.len();
            for row in rows {
                if selected.contains(row.entry.id.as_str()) {
                    selected.extend(row.entry.links().map(String::as_str));
                }
            }
            if count == selected.len() {
                break;
            }
        }
    }
    let mut visible: Vec<_> = rows
        .iter()
        .filter(|row| selected.contains(row.entry.id.as_str()))
        .collect();
    visible.sort_by_key(|r| (r.legacy, &r.entry.priority, &r.entry.id));
    let mut out = String::new();
    for (id, claims) in owners {
        if selected.contains(id) && claims.len() > 1 {
            writeln!(
                out,
                "CONFLICT {id}: {}",
                claims.into_iter().collect::<Vec<_>>().join(", ")
            )
            .unwrap();
        }
    }
    for row in visible {
        let item = &row.entry;
        let prefix = if row.legacy { "legacy:" } else { "P" };
        write!(
            out,
            "{prefix}{} {} {:?}  {}  [{}]",
            item.priority, item.id, item.status, item.title, row.source
        )
        .unwrap();
        if item.status == IssueStatus::Active {
            write!(
                out,
                "  claimed by {}",
                item.assignee.as_deref().unwrap_or("UNKNOWN")
            )
            .unwrap();
        }
        out.push('\n');
        if context {
            write!(out, "  {}", row.path).unwrap();
            if let Some(parent) = &item.parent {
                write!(out, "  parent={parent}").unwrap();
            }
            if let Some(ids) = &item.blocked_by
                && !ids.is_empty()
            {
                write!(out, "  blocked_by={}", ids.join(",")).unwrap();
            }
            out.push('\n');
        }
    }
    for id in selected {
        if !rows.iter().any(|r| r.entry.id == id) {
            writeln!(out, "Missing related issue: {id}").unwrap();
        }
    }
    if out.is_empty() {
        out.push_str("No matching issues.\n");
    }
    out
}

pub fn show(query: Option<&str>, context: bool) -> Result<()> {
    let root = targets::root()?;
    let registry = parse_scopes(&fs::read_to_string(root.join("work/scopes.md"))?);
    if let Some(scope) = query {
        ensure!(
            registry.contains(scope),
            "Unknown scope {scope}. See work/scopes.md"
        );
    }
    eprintln!(
        "Offline view: remote refs may be stale. Use git fetch --all to refresh. Ages refer to branch tips."
    );
    let rows = collect(&root)?;
    if context {
        println!("Read STATUS.md and the related issues below.");
        let scope = query.context("A scope is required for context")?;
        let mut docs = BTreeSet::new();
        for name in registry
            .iter()
            .filter(|name| !name.ends_with('*') && overlaps(name, scope))
        {
            if name.starts_with("repo/") {
                docs.extend(["README.md".to_string(), "work/README.md".to_string()]);
            } else if let Some((_, component)) = name.split_once('/') {
                for directory in ["crates", "packages", "blueprints"] {
                    let path = format!("{directory}/{component}/README.md");
                    if root.join(&path).is_file() {
                        docs.insert(path);
                    }
                }
            }
        }
        for path in docs {
            println!("  {path}");
        }
    }
    print!("{}", render(&rows, query, context));
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn row(id: &str, source: &str, fields: &str) -> Row {
        let text = format!(
            "---\nid: {id}\ntitle: Example\npriority: 2\nscope: [repo/docs]\n{fields}\n---\n"
        );
        Row {
            entry: parse_front_matter(&text).unwrap(),
            source: source.into(),
            path: format!("work/issues/repo/docs_example_{id}.md"),
            legacy: false,
        }
    }

    #[test]
    fn squash_detection_uses_content_and_retains_new_work() {
        let ancestor = Tree::from([("a.md".into(), "old".into())]);
        let mut files = ancestor.clone();
        let integrated = BTreeSet::from(["merged"]);
        assert!(!branch_files(&mut files, &ancestor, &integrated));
        files.insert("b.md".into(), "merged".into());
        assert!(branch_files(&mut files, &ancestor, &integrated));
        files.insert("b.md".into(), "merged".into());
        files.insert("c.md".into(), "new".into());
        assert!(!branch_files(&mut files, &ancestor, &integrated));
        assert_eq!(files, Tree::from([("c.md".into(), "new".into())]));
    }

    #[test]
    fn context_follows_links_across_scopes_and_terminates_on_cycles() {
        let rows = [
            row(
                "a1111",
                "local",
                "status: open\naffects: [datio/datio-source-*]\nparent: b2222",
            ),
            row("b2222", "main", "status: ready\nblocked_by: [c3333, d4444]"),
            row("c3333", "origin/other", "status: done\nparent: a1111"),
            row("e5555", "other", "status: open"),
        ];
        let query = Some("datio/datio-source-go");
        let list = render(&rows, query, false);
        assert!(list.contains("a1111") && !list.contains("b2222"));
        let context = render(&rows, query, true);
        assert!(context.contains("b2222 Ready"));
        assert!(context.contains("c3333 Done"));
        assert!(context.contains("Missing related issue: d4444"));
        assert!(!context.contains("e5555"));
        assert!(overlaps("datio/datio-source-go", "datio/*"));
        assert!(!overlaps("datio/datio-worker", "datio/datio-source-*"));
    }

    #[test]
    fn conflicts_follow_issue_ids_and_distinct_claims_even_with_a_scope_filter() {
        let mut rows = vec![
            row(
                "a1111",
                "local",
                "status: active\nassignee: one\naffects: [moox/*]",
            ),
            row("a1111", "origin/local", "status: active\nassignee: one"),
        ];
        assert!(!render(&rows, None, false).contains("CONFLICT"));
        rows.push(row(
            "a1111",
            "origin/other",
            "status: active\nassignee: two",
        ));
        let output = render(&rows, Some("moox/moox-jobs"), false);
        assert!(output.contains("CONFLICT a1111: one, two"));
        assert!(output.contains("origin/other"));
    }

    #[test]
    fn legacy_backlog_is_not_reclassified_and_closed_only_work_is_hidden() {
        let mut item = row("a1111", "main", "status: open\nextra: historical");
        item.entry.priority = "backlog".into();
        item.legacy = true;
        let output = render(
            &[item, row("b2222", "local", "status: dropped")],
            None,
            false,
        );
        assert!(output.contains("legacy:backlog"));
        assert!(!output.contains("b2222"));
    }
}
