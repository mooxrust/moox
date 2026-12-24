//! Validates `work/` and generates the index in `STATUS.md`.

use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, de::DeserializeOwned};
use std::{
    collections::{BTreeMap, BTreeSet},
    fmt::{self, Write as _},
    fs,
    path::{Path, PathBuf},
};

use crate::targets;

const INDEX: &str = "STATUS.md";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum IssueType {
    Bug,
    Feature,
    Task,
    Docs,
}

impl fmt::Display for IssueType {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Bug => "bug",
            Self::Feature => "feature",
            Self::Task => "task",
            Self::Docs => "docs",
        })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum IssueStatus {
    Open,
    Ready,
    Active,
    Done,
    Dropped,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum PlanStatus {
    Draft,
    Accepted,
    Implemented,
    Rejected,
    Superseded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
enum MilestoneStatus {
    Open,
    Closed,
}

const PRIORITIES: [(u8, &str); 7] = [
    (1, "P1 — Critical"),
    (2, "P2 — Blocker"),
    (3, "P3 — Major bug"),
    (4, "P4 — Important"),
    (5, "P5 — Enhancement"),
    (6, "P6 — Backlog / waiting"),
    (7, "P7 — Unknown (triage)"),
];

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Issue {
    id: String,
    title: String,
    r#type: IssueType,
    status: IssueStatus,
    priority: u8,
    scope: Option<Vec<String>>,
    affects: Option<Vec<String>>,
    milestone: Option<String>,
    plan: Option<String>,
    parent: Option<String>,
    blocked_by: Option<Vec<String>>,
    assignee: Option<String>,
    #[serde(rename = "github")]
    _github: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Plan {
    title: String,
    summary: String,
    status: PlanStatus,
    scope: Vec<String>,
    affects: Option<Vec<String>>,
    milestone: Option<String>,
    depends_on: Option<Vec<String>>,
    #[serde(rename = "owner")]
    _owner: Option<String>,
    #[serde(rename = "github")]
    _github: Option<u64>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
struct Milestone {
    title: String,
    status: MilestoneStatus,
    due: Option<String>,
    #[serde(rename = "github")]
    _github: Option<u64>,
}

/// Everything under `work/`, keyed by the path relative to its directory without `.md`.
#[derive(Debug)]
struct Work {
    scopes: BTreeSet<String>,
    issues: BTreeMap<String, Issue>,
    plans: BTreeMap<String, Plan>,
    milestones: BTreeMap<String, Milestone>,
}

/// Writes the index to `STATUS.md`.
pub fn write_index() -> Result<()> {
    let root = targets::root()?;
    let work = Work::load(&root)?;
    work.validate()?;
    fs::write(root.join(INDEX), work.index()).with_context(|| format!("Write {INDEX}"))?;
    println!("Wrote {INDEX}");
    Ok(())
}

/// Validates `work/` and fails when `STATUS.md` is not up to date.
pub fn check() -> Result<()> {
    let root = targets::root()?;
    let work = Work::load(&root)?;
    work.validate()?;
    let current = fs::read_to_string(root.join(INDEX)).with_context(|| format!("Read {INDEX}"))?;
    ensure!(
        current.replace("\r\n", "\n") == work.index(),
        "{INDEX} is out of date. Run `just status`."
    );
    println!(
        "work/ is valid: {} issues, {} plans, {} milestones",
        work.issues.len(),
        work.plans.len(),
        work.milestones.len()
    );
    Ok(())
}

impl Work {
    fn load(root: &Path) -> Result<Self> {
        let work = root.join("work");
        let scopes = fs::read_to_string(work.join("scopes.md")).context("Read work/scopes.md")?;
        Ok(Self {
            scopes: parse_scopes(&scopes),
            issues: load_dir(&work.join("issues"))?,
            plans: load_dir(&work.join("plans"))?,
            milestones: load_dir(&work.join("milestones"))?,
        })
    }

    fn validate(&self) -> Result<()> {
        let mut errors = Vec::new();
        let mut ids = BTreeMap::new();
        for (path, issue) in &self.issues {
            if let Some(other) = ids.insert(issue.id.as_str(), path) {
                errors.push(format!("issues/{path}: id is already used by {other}"));
            }
        }
        for (path, issue) in &self.issues {
            let mut error = |message: String| errors.push(format!("issues/{path}: {message}"));
            if !valid_id(&issue.id) {
                error(format!("invalid id `{}`", issue.id));
            }
            let priority = issue.priority;
            if !PRIORITIES.iter().any(|(key, _)| *key == priority) {
                error(format!("invalid priority `{priority}`"));
            }
            let scope = issue.scope.as_deref().unwrap_or_default();
            self.check_scopes(scope, &mut error);
            self.check_scopes(issue.affects.as_deref().unwrap_or_default(), &mut error);
            let (dir, name) = path.split_once('/').unwrap_or(("", path));
            let expected = match scope.first() {
                Some(first) if dir != "inbox" => location(first),
                Some(_) | None => ("inbox".into(), String::new()),
            };
            if dir != expected.0
                || !name.starts_with(&expected.1)
                || !name.ends_with(&format!("_{}", issue.id))
            {
                error(format!(
                    "expected {}/{}<topic>_{}.md",
                    expected.0, expected.1, issue.id
                ));
            }
            if scope.is_empty()
                && matches!(
                    issue.status,
                    IssueStatus::Ready | IssueStatus::Active | IssueStatus::Done
                )
            {
                error("needs a scope before it is ready".into());
            }
            if issue.status == IssueStatus::Active && issue.assignee.is_none() {
                error("is active without an assignee".into());
            }
            for id in issue.parent.iter().chain(issue.blocked_by.iter().flatten()) {
                if !ids.contains_key(id.as_str()) {
                    error(format!("unknown issue `{id}`"));
                }
            }
            if let Some(plan) = issue
                .plan
                .as_ref()
                .filter(|plan| !self.plans.contains_key(*plan))
            {
                error(format!("unknown plan `{plan}`"));
            }
            self.check_milestone(issue.milestone.as_deref(), &mut error);
        }
        for (path, plan) in &self.plans {
            let mut error = |message: String| errors.push(format!("plans/{path}: {message}"));
            self.check_scopes(&plan.scope, &mut error);
            self.check_scopes(plan.affects.as_deref().unwrap_or_default(), &mut error);
            match plan.scope.first().map(|first| location(first)) {
                None => error("needs a scope".into()),
                Some((dir, prefix)) if !path.starts_with(&format!("{dir}/{prefix}")) => {
                    error(format!("expected {dir}/{prefix}<topic>.md"));
                }
                Some(_) => {}
            }
            for other in plan.depends_on.iter().flatten() {
                if !self.plans.contains_key(other) {
                    error(format!("unknown plan `{other}`"));
                }
            }
            self.check_milestone(plan.milestone.as_deref(), &mut error);
        }
        let issues = self.issues.values();
        let graphs = [
            (
                "parent",
                issues
                    .clone()
                    .map(|issue| (issue.id.as_str(), issue.parent.iter().collect()))
                    .collect(),
            ),
            (
                "blocked_by",
                issues
                    .map(|issue| {
                        (
                            issue.id.as_str(),
                            issue.blocked_by.iter().flatten().collect(),
                        )
                    })
                    .collect(),
            ),
            (
                "depends_on",
                self.plans
                    .iter()
                    .map(|(path, plan)| (path.as_str(), plan.depends_on.iter().flatten().collect()))
                    .collect(),
            ),
        ];
        for (field, graph) in graphs {
            if let Some(node) = find_cycle(&graph) {
                errors.push(format!("{field}: cycle through `{node}`"));
            }
        }
        if errors.is_empty() {
            return Ok(());
        }
        bail!("work/ is invalid:\n- {}", errors.join("\n- "))
    }

    fn check_scopes(&self, scopes: &[String], error: &mut impl FnMut(String)) {
        for scope in scopes.iter().filter(|scope| !self.scopes.contains(*scope)) {
            error(format!("unknown scope `{scope}`"));
        }
    }

    fn check_milestone(&self, milestone: Option<&str>, error: &mut impl FnMut(String)) {
        if let Some(name) = milestone.filter(|name| !self.milestones.contains_key(*name)) {
            error(format!("unknown milestone `{name}`"));
        }
    }

    fn index(&self) -> String {
        let mut out = String::from(
            "<!-- Generated by `just status` from work/. Do not edit. -->\n\n# Status\n\nIndex of the open [issues](work/README.md#issues), [plans](work/README.md#plans) and [milestones](work/README.md#milestones).\n",
        );
        out.push_str("\n## Issues\n");
        for (key, heading) in PRIORITIES {
            let mut rows = String::new();
            for (path, issue) in &self.issues {
                if issue.priority != key
                    || matches!(issue.status, IssueStatus::Done | IssueStatus::Dropped)
                {
                    continue;
                }
                // `active` counts as approved, so claiming an issue does not change the index.
                let approved = match issue.status {
                    IssueStatus::Ready | IssueStatus::Active => "yes",
                    _ => "no",
                };
                let _ = writeln!(
                    rows,
                    "| [{}](work/issues/{path}.md) | {} | {} | {approved} |",
                    escape(&issue.title),
                    issue.r#type,
                    scope_list(issue.scope.as_deref().unwrap_or_default()),
                );
            }
            section(
                &mut out,
                heading,
                "| Issue | Type | Scope | Ready |\n| --- | --- | --- | --- |\n",
                &rows,
            );
        }

        let mut rows = String::new();
        for (path, plan) in &self.plans {
            let status = match plan.status {
                PlanStatus::Draft => "draft",
                PlanStatus::Accepted => "accepted",
                PlanStatus::Implemented | PlanStatus::Rejected | PlanStatus::Superseded => continue,
            };
            let _ = writeln!(
                rows,
                "| [{}](work/plans/{path}.md) | {status} | {} | {} |",
                escape(&plan.title),
                scope_list(&plan.scope),
                escape(&plan.summary),
            );
        }
        out.push_str("\n## Plans\n\n");
        table(
            &mut out,
            "| Plan | Status | Scope | Summary |\n| --- | --- | --- | --- |\n",
            &rows,
        );

        let mut rows = String::new();
        for (path, milestone) in &self.milestones {
            if milestone.status == MilestoneStatus::Open {
                let _ = writeln!(
                    rows,
                    "| [{}](work/milestones/{path}.md) | {} |",
                    escape(&milestone.title),
                    milestone.due.as_deref().unwrap_or_default(),
                );
            }
        }
        out.push_str("\n## Milestones\n\n");
        table(&mut out, "| Milestone | Due |\n| --- | --- |\n", &rows);
        out
    }
}

fn section(out: &mut String, heading: &str, header: &str, rows: &str) {
    let _ = write!(out, "\n### {heading}\n\n");
    table(out, header, rows);
}

fn table(out: &mut String, header: &str, rows: &str) {
    if rows.is_empty() {
        out.push_str("None.\n");
    } else {
        out.push_str(header);
        out.push_str(rows);
    }
}

fn escape(text: &str) -> String {
    text.replace('|', "\\|")
}

fn scope_list(scopes: &[String]) -> String {
    scopes
        .iter()
        .map(|scope| format!("`{scope}`"))
        .collect::<Vec<_>>()
        .join(", ")
}

fn load_dir<T: DeserializeOwned>(dir: &Path) -> Result<BTreeMap<String, T>> {
    let mut files = Vec::new();
    collect_markdown(dir, &mut files)?;
    files
        .into_iter()
        .map(|path| {
            let contents =
                fs::read_to_string(&path).with_context(|| format!("Read {}", path.display()))?;
            let item = parse_front_matter(&contents)
                .with_context(|| format!("Front matter of {}", path.display()))?;
            let key = path
                .strip_prefix(dir)?
                .with_extension("")
                .to_string_lossy()
                .replace('\\', "/");
            Ok((key, item))
        })
        .collect()
}

fn collect_markdown(dir: &Path, files: &mut Vec<PathBuf>) -> Result<()> {
    if !dir.is_dir() {
        return Ok(());
    }
    for entry in fs::read_dir(dir).with_context(|| format!("Read {}", dir.display()))? {
        let path = entry?.path();
        if path.is_dir() {
            collect_markdown(&path, files)?;
        } else if path.extension().is_some_and(|extension| extension == "md") {
            files.push(path);
        }
    }
    Ok(())
}

fn parse_front_matter<T: DeserializeOwned>(contents: &str) -> Result<T> {
    let contents = contents.replace("\r\n", "\n");
    let (yaml, _) = contents
        .strip_prefix("---\n")
        .and_then(|rest| rest.split_once("\n---\n"))
        .context("Missing block between `---` lines")?;
    Ok(serde_yaml_ng::from_str(yaml)?)
}

/// Reads the scopes from the first table column and the wildcards from the `Wildcards:` line.
fn parse_scopes(contents: &str) -> BTreeSet<String> {
    let mut scopes = BTreeSet::new();
    for line in contents.lines() {
        let mut names = line.split('`').skip(1).step_by(2);
        if line.starts_with("| `") {
            scopes.extend(names.next().map(str::to_owned));
        } else if line.starts_with("Wildcards:") {
            scopes.extend(names.map(str::to_owned));
        }
    }
    scopes
}

/// Directory and file name prefix that belong to a scope.
fn location(scope: &str) -> (String, String) {
    let (product, component) = scope.split_once('/').unwrap_or((scope, ""));
    let component = match component {
        "*" => "all",
        name if name == product => "app",
        name => {
            let name = name.strip_suffix("-*").unwrap_or(name);
            name.strip_prefix(product)
                .and_then(|rest| rest.strip_prefix('-'))
                .unwrap_or(name)
        }
    };
    (product.into(), format!("{component}_"))
}

fn valid_id(id: &str) -> bool {
    id.len() == 5
        && id.starts_with(|c: char| c.is_ascii_lowercase())
        && id
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit())
}

fn find_cycle<'a>(graph: &BTreeMap<&'a str, Vec<&'a String>>) -> Option<&'a str> {
    fn visit<'a>(
        node: &'a str,
        graph: &BTreeMap<&'a str, Vec<&'a String>>,
        path: &mut Vec<&'a str>,
        done: &mut BTreeSet<&'a str>,
    ) -> bool {
        if path.contains(&node) {
            return true;
        }
        if done.contains(node) {
            return false;
        }
        path.push(node);
        let cycle = graph
            .get(node)
            .is_some_and(|next| next.iter().any(|next| visit(next, graph, path, done)));
        path.pop();
        done.insert(node);
        cycle
    }
    let mut done = BTreeSet::new();
    graph
        .keys()
        .copied()
        .find(|node| visit(node, graph, &mut Vec::new(), &mut done))
}

#[cfg(test)]
mod tests {
    use super::*;

    const SCOPES: &str = "Wildcards: `moox/*` and `datio/datio-source-*`.\n| `moox/moox` | App |\n| `moox/moox-jobs` | uses `other` |\n";

    fn issue(id: &str, status: &str, extra: &str) -> Issue {
        parse_front_matter(&format!(
            "---\nid: {id}\ntitle: A | B\ntype: bug\nstatus: {status}\npriority: 1\nscope: [moox/moox-jobs]\n{extra}\n---\n\n# A\n"
        ))
        .unwrap()
    }

    fn work(issues: Vec<(&str, Issue)>) -> Work {
        Work {
            scopes: parse_scopes(SCOPES),
            issues: issues
                .into_iter()
                .map(|(path, issue)| (path.to_owned(), issue))
                .collect(),
            plans: BTreeMap::new(),
            milestones: BTreeMap::new(),
        }
    }

    #[test]
    fn scopes_come_from_the_first_column_and_the_wildcards() {
        let scopes = parse_scopes(SCOPES);
        assert!(scopes.contains("moox/*"));
        assert!(scopes.contains("moox/moox-jobs"));
        assert!(!scopes.contains("other"));
    }

    #[test]
    fn location_follows_the_scope() {
        let prefix = |scope| location(scope).1;
        assert_eq!(prefix("moox/moox-jobs"), "jobs_");
        assert_eq!(prefix("moox/moox"), "app_");
        assert_eq!(prefix("repo/xtask"), "xtask_");
        assert_eq!(prefix("moox/*"), "all_");
        assert_eq!(prefix("datio/datio-source-*"), "source_");
    }

    #[test]
    fn front_matter_rejects_unknown_fields_and_values() {
        let parse = |yaml: &str| parse_front_matter::<Milestone>(yaml);
        assert!(parse("---\ntitle: A\nstatus: open\ndue: 2027-01-31\ngithub:\n---\n").is_ok());
        assert!(parse("---\ntitle: A\nstatus: maybe\n---\n").is_err());
        assert!(parse("---\ntitle: A\nstatus: open\nowner: x\n---\n").is_err());
        assert!(parse("# No front matter\n").is_err());
    }

    #[test]
    fn priorities_group_issues_in_order() {
        let mut data = work(vec![]);
        for level in 1..=7 {
            let id = format!("k7f3{level}");
            let mut item = issue(&id, "open", "");
            item.priority = level;
            item.title = format!("Item {level}");
            data.issues.insert(format!("moox/jobs_a_{id}"), item);
        }
        data.validate().unwrap();
        let index = data.index();
        let mut rest = index.as_str();
        for level in 1..=7 {
            rest = rest.split_once(&format!("### P{level} —")).unwrap().1;
            assert!(
                rest.split("### ")
                    .next()
                    .unwrap()
                    .contains(&format!("[Item {level}]"))
            );
        }
        assert!(rest.contains("Unknown (triage)"));
    }

    #[test]
    fn invalid_priorities_are_rejected() {
        for field in ["", "priority: backlog", "priority: -1", "priority: '2'"] {
            let yaml =
                format!("---\nid: k7f3q\ntitle: Test\ntype: task\nstatus: open\n{field}\n---\n");
            assert!(parse_front_matter::<Issue>(&yaml).is_err(), "{field}");
        }
        for level in [0, 8] {
            let mut item = issue("k7f3q", "open", "");
            item.priority = level;
            assert!(work(vec![("moox/jobs_a_k7f3q", item)]).validate().is_err());
        }
    }

    #[test]
    fn valid_issue_passes() {
        work(vec![("moox/jobs_a_k7f3q", issue("k7f3q", "open", ""))])
            .validate()
            .unwrap();
    }

    #[test]
    fn validation_reports_every_error() {
        let error = work(vec![
            (
                "moox/jobs_a_k7f3q",
                issue("k7f3q", "active", "blocked_by: [m2x8d]"),
            ),
            (
                "moox/jobs_b_m2x8d",
                issue("m2x8d", "open", "blocked_by: [k7f3q]"),
            ),
            (
                "moox/web_c_p4r5s",
                issue("p4r5s", "open", "plan: moox/none"),
            ),
            (
                "moox/jobs_d_p4r5s",
                issue("p4r5s", "open", "affects: [moox/none]"),
            ),
        ])
        .validate()
        .unwrap_err()
        .to_string();
        for expected in [
            "active without an assignee",
            "blocked_by: cycle",
            "expected moox/jobs_<topic>_p4r5s.md",
            "unknown plan `moox/none`",
            "unknown scope `moox/none`",
            "id is already used",
        ] {
            assert!(error.contains(expected), "{expected} missing in {error}");
        }
    }

    #[test]
    fn index_hides_finished_issues_and_ignores_claims() {
        let index = |status| work(vec![("moox/jobs_a_k7f3q", issue("k7f3q", status, ""))]).index();
        assert!(index("open").contains(
            "| [A \\| B](work/issues/moox/jobs_a_k7f3q.md) | bug | `moox/moox-jobs` | no |"
        ));
        assert_eq!(index("ready"), index("active"));
        assert!(!index("done").contains("k7f3q"));
    }
}
