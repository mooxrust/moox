//! Mirror Paraframe boards into design/. Paraframe stays the source.
mod gallery;

use crate::targets;
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs,
    io::IsTerminal,
    path::Path,
    process::Command,
};

const API: &str = "http://127.0.0.1:35890";
/// Boards without a style of their own follow Paraframe's stock guide, which is not ours to publish.
const STOCK_STYLES: [&str; 2] = ["board", "none"];

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct Config {
    boards: BTreeMap<String, String>,
}

#[derive(Deserialize)]
struct Board {
    id: String,
    name: String,
    link: String,
    style: Option<Style>,
    frames: Vec<Frame>,
}

#[derive(Deserialize)]
struct Style {
    id: String,
}

#[derive(Deserialize)]
struct Frame {
    id: String,
    reference: String,
    title: String,
    width: u32,
    height: u32,
    x: i64,
    y: i64,
    status: String,
}

#[derive(Serialize)]
struct Index<'a> {
    id: &'a str,
    name: &'a str,
    link: &'a str,
    screens: Vec<Screen>,
}

#[derive(Serialize)]
struct Screen {
    id: String,
    title: String,
    width: u32,
    height: u32,
    link: String,
    file: String,
}

/// Everything one board writes, fetched completely before any file changes.
struct Snapshot {
    index: String,
    guide: Option<String>,
    /// Screen ID to title, file name and HTML.
    screens: BTreeMap<String, (String, String, String)>,
}

fn is_id(value: &str) -> bool {
    !value.is_empty() && value.bytes().all(|b| b.is_ascii_alphanumeric())
}

fn slug(title: &str) -> String {
    let ascii = title
        .to_lowercase()
        .replace('ä', "ae")
        .replace('ö', "oe")
        .replace('ü', "ue")
        .replace('ß', "ss");
    let slug = ascii
        .split(|c: char| !c.is_ascii_alphanumeric())
        .filter(|part| !part.is_empty())
        .collect::<Vec<_>>()
        .join("-");
    match slug[..slug.len().min(64)].trim_end_matches('-') {
        "" => "screen".into(),
        short => short.into(),
    }
}

fn get(path: &str) -> Result<String> {
    let output = Command::new("curl")
        .args(["--fail", "--silent", "--show-error", "--noproxy", "*"])
        .args(["--max-time", "30"])
        .arg(format!("{API}{path}"))
        .output()
        .context("Cannot run curl")?;
    ensure!(
        output.status.success(),
        "Paraframe did not answer {path}. Open the app, sign in and try again. {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );
    String::from_utf8(output.stdout).with_context(|| format!("{path} is not UTF-8"))
}

fn snapshot(board: &str, get: impl Fn(&str) -> Result<String>) -> Result<Snapshot> {
    ensure!(is_id(board), "Invalid board ID {board}");
    let mut board: Board = serde_json::from_str(&get(&format!("/boards/{board}"))?)
        .context("Unexpected board format")?;
    // Never read an empty answer as the deletion of every screen.
    ensure!(
        !board.frames.is_empty(),
        "Board {} has no screens",
        board.name
    );
    board.frames.sort_by_key(|f| (f.y, f.x));
    let guide = match &board.style {
        Some(style) if !STOCK_STYLES.contains(&style.id.as_str()) => {
            let guide = get(&format!("/boards/{}/design-guide", board.id))?;
            Some(guide.trim_end().to_owned() + "\n")
        }
        _ => None,
    };
    let mut entries = Vec::new();
    let mut screens = BTreeMap::new();
    for frame in board.frames {
        ensure!(
            frame.status == "ready",
            "Screen \"{}\" is {}. Wait until Paraframe has finished it.",
            frame.title,
            frame.status
        );
        let id = frame.reference.trim_start_matches("frame:").to_owned();
        ensure!(is_id(&id) && is_id(&frame.id), "Invalid screen ID {id}");
        let html = get(&format!("/frames/{}/html", frame.id))?;
        ensure!(
            !html.trim().is_empty(),
            "Screen \"{}\" is empty",
            frame.title
        );
        let file = format!("{}--{id}.html", slug(&frame.title));
        entries.push(Screen {
            id: id.clone(),
            title: frame.title.clone(),
            width: frame.width,
            height: frame.height,
            link: format!("{}?frame={}", board.link, frame.id),
            file: format!("frames/{file}"),
        });
        ensure!(
            screens
                .insert(id.clone(), (frame.title, file, html))
                .is_none(),
            "Duplicate screen ID {id}"
        );
    }
    let index = Index {
        id: &board.id,
        name: &board.name,
        link: &board.link,
        screens: entries,
    };
    Ok(Snapshot {
        index: serde_json::to_string_pretty(&index)? + "\n",
        guide,
        screens,
    })
}

fn write(path: &Path, contents: &str) -> Result<bool> {
    if fs::read(path).is_ok_and(|old| old == contents.as_bytes()) {
        return Ok(false);
    }
    fs::write(path, contents).with_context(|| format!("Cannot write {}", path.display()))?;
    Ok(true)
}

fn id_of(file: &str) -> Option<&str> {
    let (_, id) = file.strip_suffix(".html")?.rsplit_once("--")?;
    is_id(id).then_some(id)
}

/// Apply a snapshot and return one line per change. Only generated files are touched.
fn apply(dir: &Path, snapshot: &Snapshot) -> Result<Vec<String>> {
    let frames = dir.join("frames");
    fs::create_dir_all(&frames)?;
    let mut old = BTreeMap::new();
    for entry in fs::read_dir(&frames)? {
        let name = entry?.file_name().to_string_lossy().into_owned();
        if let Some(id) = id_of(&name) {
            old.entry(id.to_owned())
                .or_insert_with(Vec::new)
                .push(name.clone());
        }
    }
    let mut changes = Vec::new();
    for (id, (_, file, html)) in &snapshot.screens {
        let previous = old.remove(id).unwrap_or_default();
        let written = write(&frames.join(file), html)?;
        let mut renamed = false;
        for stale in previous.iter().filter(|name| *name != file) {
            fs::remove_file(frames.join(stale))?;
            changes.push(format!("renamed {stale} -> {file}"));
            renamed = true;
        }
        if previous.is_empty() {
            changes.push(format!("added   {file}"));
        } else if written && !renamed {
            changes.push(format!("changed {file}"));
        }
    }
    for stale in old.into_values().flatten() {
        fs::remove_file(frames.join(&stale))?;
        changes.push(format!("removed {stale}"));
    }
    if write(&dir.join("board.json"), &snapshot.index)? {
        changes.push("changed board.json".into());
    }
    let guide = dir.join("design-guide.md");
    if let Some(contents) = &snapshot.guide {
        if write(&guide, contents)? {
            changes.push("changed design-guide.md".into());
        }
    } else if guide.exists() {
        fs::remove_file(guide)?;
        changes.push("removed design-guide.md".into());
    }
    Ok(changes)
}

/// Screen IDs in the first column of the status table, written as `id`.
fn listed(readme: &str) -> BTreeSet<&str> {
    readme
        .lines()
        .filter_map(|line| line.strip_prefix("| `")?.split_once('`'))
        .map(|(id, _)| id)
        .filter(|id| is_id(id))
        .collect()
}

fn unlisted(readme: &str, snapshot: &Snapshot) -> Vec<String> {
    let listed = listed(readme);
    let missing = snapshot
        .screens
        .iter()
        .filter(|(id, _)| !listed.contains(id.as_str()))
        .map(|(id, (title, ..))| format!("no status: `{id}` {title}"));
    let gone = listed
        .iter()
        .filter(|id| !snapshot.screens.contains_key(**id))
        .map(|id| format!("no longer on the board: `{id}`"));
    missing.chain(gone).collect()
}

fn mirror(design: &Path, boards: &BTreeMap<String, String>) -> Result<()> {
    let mut snapshots = Vec::new();
    for (name, id) in boards {
        let snapshot = snapshot(id, get).with_context(|| format!("Cannot pull {name}"))?;
        snapshots.push((name, snapshot));
    }
    for (name, snapshot) in snapshots {
        let dir = design.join(name);
        let changes = apply(&dir, &snapshot)?;
        println!(
            "{name}: {} screens, {} changes",
            snapshot.screens.len(),
            changes.len()
        );
        let readme = fs::read_to_string(dir.join("README.md")).unwrap_or_default();
        for line in changes.into_iter().chain(unlisted(&readme, &snapshot)) {
            println!("  {line}");
        }
    }
    Ok(())
}

/// Mirror the boards, then show them. A failed pull still shows the state in the repository.
pub fn pull(target: Option<&str>) -> Result<()> {
    let root = targets::root()?;
    let design = root.join("design");
    let config =
        fs::read_to_string(design.join("boards.toml")).context("Cannot read design/boards.toml")?;
    let config: Config = toml::from_str(&config).context("Invalid design/boards.toml")?;
    if let Some(name) = target {
        ensure!(config.boards.contains_key(name), "Unknown board {name}");
    }
    let mut boards = config.boards;
    for name in boards.keys() {
        ensure!(*name == slug(name), "Use a kebab-case folder, not {name}");
    }
    boards.retain(|name, _| target.is_none_or(|t| t == name));

    let mirrored = mirror(&design, &boards);
    if mirrored.is_err() {
        eprintln!("The pull failed. The gallery shows the last state in design/.");
    }
    let names = boards.into_keys().collect::<Vec<_>>();
    let shown = gallery::build(&design, &names, &root.join(".xtask/design")).and_then(|page| {
        println!("Gallery: {}", page.display());
        // Agents and scripts run this too. Only a person at a terminal wants a browser window.
        if std::io::stdout().is_terminal() {
            gallery::open(&page)?;
        }
        Ok(())
    });
    mirrored.and(shown)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(frames: &[(&str, &str, &str)]) -> Result<Snapshot> {
        styled("s1", frames)
    }

    fn styled(style: &str, frames: &[(&str, &str, &str)]) -> Result<Snapshot> {
        let list = frames
            .iter()
            .enumerate()
            .map(|(x, (id, title, status))| {
                serde_json::json!({
                    "id": format!("01{id}"), "reference": format!("frame:{id}"),
                    "title": title, "width": 1280, "height": 800, "x": x, "y": 0,
                    "status": status, "origin": {"first_prompt": "private"},
                })
            })
            .collect::<Vec<_>>();
        let json = serde_json::json!({
            "id": "b1", "name": "Admin", "link": "https://example.test/b1",
            "style": {"id": style}, "frames": list,
        });
        snapshot("b1", |path| {
            Ok(match path {
                "/boards/b1" => json.to_string(),
                "/boards/b1/design-guide" => "# Guide".into(),
                path => format!("<p>{path}</p>"),
            })
        })
    }

    #[test]
    fn slugs() {
        assert_eq!(
            slug("Orders: List, nested grouping"),
            "orders-list-nested-grouping"
        );
        assert_eq!(slug("Größe ändern"), "groesse-aendern");
        assert_eq!(slug("../日本"), "screen");
        assert_eq!(slug(&"a".repeat(90)).len(), 64);
    }

    #[test]
    fn follows_ids_and_keeps_handwritten_files() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let dir = tmp.path();
        fs::write(dir.join("README.md"), "mine")?;
        let first = board(&[("a1", "One", "ready"), ("b2", "Two", "ready")])?;
        assert_eq!(apply(dir, &first)?.len(), 4);
        assert!(apply(dir, &first)?.is_empty());
        assert!(!fs::read_to_string(dir.join("board.json"))?.contains("private"));

        fs::write(dir.join("frames/notes.txt"), "mine")?;
        let next = board(&[("a1", "Uno", "ready"), ("c3", "Three", "ready")])?;
        assert_eq!(
            apply(dir, &next)?,
            [
                "renamed one--a1.html -> uno--a1.html",
                "added   three--c3.html",
                "removed two--b2.html",
                "changed board.json",
            ]
        );
        let mut files = fs::read_dir(dir.join("frames"))?
            .map(|e| Ok(e?.file_name().into_string().unwrap()))
            .collect::<Result<Vec<_>>>()?;
        files.sort();
        assert_eq!(files, ["notes.txt", "three--c3.html", "uno--a1.html"]);
        assert_eq!(fs::read_to_string(dir.join("README.md"))?, "mine");
        Ok(())
    }

    #[test]
    fn leaves_out_the_stock_guide() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let frames = [("a1", "One", "ready")];
        apply(tmp.path(), &board(&frames)?)?;
        assert!(tmp.path().join("design-guide.md").exists());
        assert_eq!(
            apply(tmp.path(), &styled("board", &frames)?)?,
            ["removed design-guide.md"]
        );
        Ok(())
    }

    #[test]
    fn rejects_incomplete_boards() {
        assert!(board(&[]).is_err());
        assert!(board(&[("a1", "One", "designing")]).is_err());
        assert!(board(&[("../x", "One", "ready")]).is_err());
        assert!(snapshot("b1/../x", |_| Ok(String::new())).is_err());
    }

    #[test]
    fn reports_missing_and_stale_status() -> Result<()> {
        let snapshot = board(&[("a1", "One", "ready"), ("b2", "Two", "ready")])?;
        let readme = "Mentions `b2` in text.\n\n| ID | Screen |\n| --- | --- |\n| `a1` | One |\n| `z9` | Old |\n";
        assert_eq!(
            unlisted(readme, &snapshot),
            ["no status: `b2` Two", "no longer on the board: `z9`"]
        );
        Ok(())
    }
}
