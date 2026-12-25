//! Local pages for the mirrored screens. Reads design/ only, so it also works without Paraframe.
use anyhow::{Context, Result};
use serde::Deserialize;
use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const FONT: &str = r#"<link rel="stylesheet" href="https://fonts.googleapis.com/css2?family=Inter:wght@400;500;600;700&display=swap">"#;

#[derive(Deserialize)]
struct Index {
    name: String,
    screens: Vec<Screen>,
}

#[derive(Deserialize)]
struct Screen {
    id: String,
    title: String,
    width: u32,
    height: u32,
    file: String,
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}

fn page(title: &str, css: &str, body: &str) -> String {
    format!(
        "<!doctype html>\n<meta charset=\"utf-8\">\n<title>{}</title>\n{FONT}\n<style>\n{css}</style>\n<body>\n{body}\n",
        escape(title)
    )
}

/// Replace portraits, which only Paraframe can resolve, with initials.
fn avatars(html: &str) -> String {
    const MARK: &str = "src=\"avatar:";
    let mut parts = html.split(MARK);
    let mut out = parts.next().unwrap_or_default().to_owned();
    for part in parts {
        let (person, rest) = part.split_once('"').unwrap_or((part, ""));
        let initials: String = person
            .rsplit('/')
            .next()
            .unwrap_or_default()
            .split('-')
            .filter_map(|name| name.chars().next())
            .filter(char::is_ascii_alphanumeric)
            .take(2)
            .collect::<String>()
            .to_ascii_uppercase();
        let svg = format!(
            "<svg xmlns='http://www.w3.org/2000/svg' viewBox='0 0 40 40'><rect width='40' height='40' fill='#d4d4d8'/><text x='20' y='25' text-anchor='middle' font-family='sans-serif' font-size='14' fill='#3f3f46'>{initials}</text></svg>"
        )
        .replace('#', "%23")
        .replace('<', "%3C")
        .replace('>', "%3E");
        out += &format!("src=\"data:image/svg+xml,{svg}\"{rest}");
    }
    out
}

/// Screen ID to status, from the table in the board README.
fn statuses(readme: &str) -> BTreeMap<&str, &str> {
    readme
        .lines()
        .filter_map(|line| {
            let mut cells = line.strip_prefix('|')?.split('|').map(str::trim);
            let id = cells.next()?.strip_prefix('`')?.strip_suffix('`')?;
            Some((id, cells.nth(2)?.trim_matches('`')))
        })
        .collect()
}

fn board(source: &Path, name: &str, out: &Path) -> Result<String> {
    let index = fs::read_to_string(source.join("board.json"))
        .with_context(|| format!("{name} has not been pulled yet"))?;
    let index: Index = serde_json::from_str(&index)?;
    let readme = fs::read_to_string(source.join("README.md")).unwrap_or_default();
    let statuses = statuses(&readme);
    fs::create_dir_all(out.join(name))?;
    let mut cards = String::new();
    for screen in &index.screens {
        let html = fs::read_to_string(source.join(&screen.file))
            .with_context(|| format!("Cannot read {}", screen.file))?;
        let link = format!("{name}/{}.html", screen.id);
        fs::write(
            out.join(&link),
            page(&screen.title, include_str!("screen.css"), &avatars(&html)),
        )?;
        cards += &format!(
            "<a href=\"{link}\"><div class=\"view\"><iframe src=\"{link}\" loading=\"lazy\" tabindex=\"-1\" width=\"{}\" height=\"{}\" style=\"transform:scale({:.4})\"></iframe></div><b>{}</b><small><code>{}</code> · {}</small></a>\n",
            screen.width,
            screen.height,
            320.0 / f64::from(screen.width.max(1)),
            escape(&screen.title),
            screen.id,
            escape(statuses.get(screen.id.as_str()).unwrap_or(&"no status")),
        );
    }
    Ok(format!(
        "<h2>{}</h2>\n<main>\n{cards}</main>\n",
        escape(&index.name)
    ))
}

/// Rebuild the gallery from the files in design/ and return its start page.
pub fn build(design: &Path, boards: &[String], out: &Path) -> Result<PathBuf> {
    if out.exists() {
        fs::remove_dir_all(out)?;
    }
    fs::create_dir_all(out)?;
    let mut body = "<h1>Design</h1>\n".to_owned();
    for name in boards {
        body += &board(&design.join(name), name, out)?;
    }
    let start = out.join("index.html");
    fs::write(&start, page("Design", include_str!("gallery.css"), &body))?;
    Ok(start)
}

pub fn open(page: &Path) -> Result<()> {
    let mut command = if cfg!(target_os = "macos") {
        Command::new("open")
    } else if cfg!(windows) {
        Command::new("explorer")
    } else {
        Command::new("xdg-open")
    };
    command
        .arg(page)
        .status()
        .context("Cannot open a browser")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn completes_screens_and_shows_their_status() -> Result<()> {
        let tmp = tempfile::tempdir()?;
        let source = tmp.path().join("design/admin");
        let out = tmp.path().join("out");
        fs::create_dir_all(source.join("frames"))?;
        fs::create_dir_all(&out)?;
        fs::write(out.join("stale.html"), "old")?;
        fs::write(
            source.join("board.json"),
            r#"{"name":"Admin","screens":[{"id":"a1","title":"A <b>","width":640,"height":800,"file":"frames/a--a1.html"},{"id":"b2","title":"B","width":320,"height":800,"file":"frames/a--a1.html"}]}"#,
        )?;
        fs::write(
            source.join("frames/a--a1.html"),
            r#"<img src="avatar:woman/dana-okafor" alt="Dana">"#,
        )?;
        fs::write(
            source.join("README.md"),
            "| ID | Screen | Area | Status | Issue |\n| --- | --- | --- | --- | --- |\n| `a1` | [A](a) | List | `binding` | |\n",
        )?;
        let start = build(&tmp.path().join("design"), &["admin".into()], &out)?;
        let gallery = fs::read_to_string(start)?;
        assert!(gallery.contains("A &lt;b&gt;</b><small><code>a1</code> · binding"));
        assert!(gallery.contains("<code>b2</code> · no status"));
        assert!(gallery.contains("scale(0.5000)"));
        let screen = fs::read_to_string(out.join("admin/a1.html"))?;
        assert!(screen.contains("--surface"));
        assert!(screen.contains("%3EDO%3C") && screen.contains(r#"" alt="Dana">"#));
        assert!(!screen.contains("avatar:"));
        assert!(!out.join("stale.html").exists());
        Ok(())
    }

    #[test]
    fn reports_a_board_that_was_never_pulled() {
        let tmp = tempfile::tempdir().unwrap();
        assert!(build(tmp.path(), &["new".into()], &tmp.path().join("out")).is_err());
    }
}
