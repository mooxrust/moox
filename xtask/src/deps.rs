use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use toml::Value;

use crate::targets;

const LARAVEL_RUST_PIN: &str = "=0.7.0";
const LARAVEL_RUST_VERSION: &str = "0.7.0";

pub fn check() -> Result<()> {
    let root = targets::root()?;
    let mut failures = Vec::new();
    let mut warnings = Vec::new();

    check_workspace_pin(&root, &mut failures)?;
    check_manifest_pins(&root, &mut failures)?;
    check_lockfile(&root, &mut failures)?;
    check_installed_tools(&root, &mut failures, &mut warnings)?;
    check_freshness(&root, &mut warnings);

    // GitHub shows workflow commands as annotations on the pull request.
    let label = if std::env::var_os("GITHUB_ACTIONS").is_some() {
        "::warning title=just deps::"
    } else {
        "warning: "
    };
    for warning in &warnings {
        println!("{label}{warning}");
    }
    if failures.is_empty() {
        println!("Pinned main dependencies match the workspace.");
        Ok(())
    } else {
        for failure in &failures {
            eprintln!("error: {failure}");
        }
        bail!("{} pinned dependency check(s) failed", failures.len())
    }
}

fn check_workspace_pin(root: &Path, failures: &mut Vec<String>) -> Result<()> {
    let manifest = read_toml(&root.join("Cargo.toml"))?;
    let version = manifest
        .get("workspace")
        .and_then(|workspace| workspace.get("dependencies"))
        .and_then(|dependencies| dependencies.get("laravel-rust"))
        .and_then(dependency_version);
    match version {
        Some(version) if version == LARAVEL_RUST_PIN => Ok(()),
        Some(version) => {
            failures.push(format!(
                "workspace.dependencies.laravel-rust is {version}, expected {LARAVEL_RUST_PIN}"
            ));
            Ok(())
        }
        None => {
            failures
                .push("workspace.dependencies.laravel-rust is missing an exact version pin".into());
            Ok(())
        }
    }
}

fn check_manifest_pins(root: &Path, failures: &mut Vec<String>) -> Result<()> {
    for path in manifest_paths(root)? {
        let manifest = read_toml(&path)?;
        for table_name in ["dependencies", "dev-dependencies"] {
            let Some(dependency) = manifest
                .get(table_name)
                .and_then(|table| table.get("laravel-rust"))
            else {
                continue;
            };
            if !uses_workspace_pin(dependency) {
                failures.push(format!(
                    "{} [{table_name}] laravel-rust must use workspace = true",
                    relative(root, &path)
                ));
            }
        }
    }
    Ok(())
}

fn check_lockfile(root: &Path, failures: &mut Vec<String>) -> Result<()> {
    let lock = fs::read_to_string(root.join("Cargo.lock")).context("Read Cargo.lock")?;
    let versions = lock_versions(&lock, "laravel-rust");
    if versions.is_empty() {
        failures.push("Cargo.lock does not contain laravel-rust".into());
    } else if versions
        .iter()
        .any(|version| version != LARAVEL_RUST_VERSION)
    {
        failures.push(format!(
            "Cargo.lock resolves laravel-rust to {}, expected {LARAVEL_RUST_VERSION}",
            versions.join(", ")
        ));
    }
    Ok(())
}

fn check_installed_tools(
    root: &Path,
    failures: &mut Vec<String>,
    warnings: &mut Vec<String>,
) -> Result<()> {
    let rust = pinned_rust(root)?;
    match command_version("rustc", &["--version"]) {
        Ok(output) if output.contains(&rust) => {}
        Ok(output) => failures.push(format!("rustc is {output}, expected {rust}")),
        Err(error) => failures.push(format!("rustc is unavailable: {error}")),
    }

    let laravel = pinned_laravel_cli(root)?;
    match command_version("laravel", &["--version"]) {
        Ok(output) if output.contains(&laravel) => {}
        Ok(output) => failures.push(format!("Laravel CLI is {output}, expected {laravel}")),
        Err(_) => warnings.push(format!(
            "Laravel CLI {laravel} is not installed; generate cannot run"
        )),
    }

    let just = pinned_just(root)?;
    match command_version("just", &["--version"]) {
        Ok(output) if output.contains(&just) => {}
        Ok(output) => warnings.push(format!("just is {output}, CI pins {just}")),
        Err(error) => failures.push(format!("just is unavailable: {error}")),
    }

    let pnpm = pinned_pnpm(root)?;
    match command_version("pnpm", &["--version"]) {
        Ok(output) if output.trim() == pnpm => {}
        Ok(output) => warnings.push(format!("pnpm is {output}, expected {pnpm}")),
        Err(_) => warnings.push(format!("pnpm {pnpm} is not installed")),
    }

    match command_version("node", &["--version"]) {
        Ok(output) => {
            let version = output.trim().trim_start_matches('v');
            if !node_satisfies_engine(version, &pinned_node_engine(root)?) {
                failures.push(format!(
                    "node is {output}, expected {}",
                    pinned_node_engine(root)?
                ));
            }
        }
        Err(_) => warnings.push("node is not installed".into()),
    }
    Ok(())
}

fn check_freshness(root: &Path, warnings: &mut Vec<String>) {
    type Lookup<'a> = &'a (dyn Fn() -> Result<String> + Sync);
    let releases: [(&str, Lookup, Lookup); 5] = [
        (
            "laravel-rust",
            &|| Ok(LARAVEL_RUST_VERSION.into()),
            &latest_laravel_rust,
        ),
        ("Laravel CLI", &|| pinned_laravel_cli(root), &|| {
            latest_github_release("laravel/cli-releases")
        }),
        ("Rust", &|| pinned_rust(root), &|| {
            latest_github_release("rust-lang/rust")
        }),
        ("just", &|| pinned_just(root), &|| {
            latest_github_release("casey/just")
        }),
        ("pnpm", &|| pinned_pnpm(root), &latest_pnpm),
    ];
    std::thread::scope(|scope| {
        let releases = releases.map(|(name, pinned, latest)| {
            scope.spawn(move || match pinned().and_then(|p| Ok((p, latest()?))) {
                Ok((pinned, latest)) if latest != pinned => Some(format!(
                    "{name} {latest} is available; workspace pins {pinned}"
                )),
                Ok(_) => None,
                Err(error) => Some(format!("{name} freshness check unavailable: {error}")),
            })
        });
        let crates = scope.spawn(|| outdated_crates(root));
        let packages = scope.spawn(|| outdated_packages(root));
        for release in releases {
            warnings.extend(release.join().expect("Freshness check panicked"));
        }
        for (name, result) in [("Crate", crates), ("npm", packages)] {
            match result.join().expect("Freshness check panicked") {
                Ok(outdated) if outdated.is_empty() => {}
                Ok(outdated) => warnings.push(format!(
                    "{name} updates for direct dependencies: {}",
                    outdated.join(", ")
                )),
                Err(error) => {
                    warnings.push(format!("{name} freshness check unavailable: {error}"));
                }
            }
        }
    });
}

/// Direct dependencies with a newer release, from Cargo's own resolver. Changes no file.
fn outdated_crates(root: &Path) -> Result<Vec<String>> {
    let output = Command::new("cargo")
        .current_dir(root)
        .args(["update", "--dry-run", "--verbose", "--color", "never"])
        .output()
        .context("Start cargo update")?;
    ensure!(
        output.status.success(),
        "cargo update --dry-run exited with {}",
        output.status
    );
    Ok(parse_crate_updates(
        &String::from_utf8_lossy(&output.stderr),
        &direct_crates(root)?,
    ))
}

fn parse_crate_updates(output: &str, direct: &BTreeSet<String>) -> Vec<String> {
    output
        .lines()
        .filter_map(|line| {
            let mut words = line.split_whitespace();
            if !matches!(words.next()?, "Updating" | "Unchanged") {
                return None;
            }
            let name = words.next().filter(|name| direct.contains(*name))?;
            let current = words.next()?.strip_prefix('v')?;
            // "(available: v2.0.0)" names the newest release, "-> v1.1.0" the compatible one.
            let newest = line
                .split_once("(available: v")
                .or_else(|| line.split_once("-> v"))?
                .1
                .split([',', ')', ' '])
                .next()?;
            Some(format!("{name} {current} -> {newest}"))
        })
        .collect()
}

fn direct_crates(root: &Path) -> Result<BTreeSet<String>> {
    let mut names = BTreeSet::new();
    let mut paths = manifest_paths(root)?;
    paths.push(root.join("xtask/Cargo.toml"));
    for path in paths {
        let manifest = read_toml(&path)?;
        for table in ["dependencies", "dev-dependencies", "build-dependencies"] {
            for (key, value) in manifest
                .get(table)
                .and_then(Value::as_table)
                .into_iter()
                .flatten()
            {
                let package = value.get("package").and_then(Value::as_str);
                names.insert(package.unwrap_or(key).to_owned());
            }
        }
    }
    Ok(names)
}

fn outdated_packages(root: &Path) -> Result<Vec<String>> {
    let output = Command::new("pnpm")
        .current_dir(root)
        .args(["outdated", "-r", "--format", "json"])
        .output()
        .context("Start pnpm outdated")?;
    // pnpm exits with 1 when it finds outdated packages.
    ensure!(
        matches!(output.status.code(), Some(0 | 1)),
        "pnpm outdated exited with {}",
        output.status
    );
    parse_package_updates(&output.stdout)
}

fn parse_package_updates(json: &[u8]) -> Result<Vec<String>> {
    #[derive(Deserialize)]
    struct Package {
        current: Option<String>,
        wanted: String,
        latest: String,
    }
    let packages: std::collections::BTreeMap<String, Package> =
        serde_json::from_slice(json).context("Parse pnpm outdated")?;
    Ok(packages
        .into_iter()
        .map(|(name, package)| {
            let current = package.current.unwrap_or(package.wanted);
            format!("{name} {current} -> {}", package.latest)
        })
        .collect())
}

fn latest_pnpm() -> Result<String> {
    #[derive(Deserialize)]
    struct Release {
        version: String,
    }
    let body = curl("https://registry.npmjs.org/pnpm/latest")?;
    Ok(serde_json::from_str::<Release>(&body)?.version)
}

fn latest_laravel_rust() -> Result<String> {
    #[derive(Deserialize)]
    struct CrateResponse {
        #[serde(rename = "crate")]
        krate: CrateInfo,
    }
    #[derive(Deserialize)]
    struct CrateInfo {
        max_stable_version: String,
    }
    let body = curl("https://crates.io/api/v1/crates/laravel-rust")?;
    let parsed: CrateResponse = serde_json::from_str(&body)?;
    Ok(parsed.krate.max_stable_version)
}

fn latest_github_release(repo: &str) -> Result<String> {
    #[derive(Deserialize)]
    struct Release {
        tag_name: String,
    }
    let body = curl(&format!(
        "https://api.github.com/repos/{repo}/releases/latest"
    ))?;
    let parsed: Release = serde_json::from_str(&body)?;
    Ok(parsed.tag_name.trim_start_matches('v').to_owned())
}

fn curl(url: &str) -> Result<String> {
    let output = Command::new("curl")
        .args(["-fsSL", "--retry", "2", "-A", "moox-deps", url])
        .output()
        .with_context(|| format!("Start curl for {url}"))?;
    ensure!(
        output.status.success(),
        "curl failed for {url}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout).context("curl returned non-UTF-8")
}

fn command_version(program: &str, args: &[&str]) -> Result<String> {
    let output = Command::new(program)
        .args(args)
        .output()
        .with_context(|| format!("Start {program}"))?;
    ensure!(
        output.status.success(),
        "{program} exited with {}",
        output.status
    );
    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);
    let text = if stdout.trim().is_empty() {
        stderr
    } else {
        stdout
    };
    Ok(text.lines().next().unwrap_or_default().trim().to_owned())
}

fn pinned_rust(root: &Path) -> Result<String> {
    let manifest = read_toml(&root.join("rust-toolchain.toml"))?;
    manifest
        .get("toolchain")
        .and_then(|toolchain| toolchain.get("channel"))
        .and_then(Value::as_str)
        .map(str::to_owned)
        .context("rust-toolchain.toml is missing toolchain.channel")
}

fn pinned_laravel_cli(root: &Path) -> Result<String> {
    let script = fs::read_to_string(root.join("xtask/ci-tools.sh"))?;
    capture_pin(&script, "laravel/cli-releases/releases/download/v", '/')
        .context("xtask/ci-tools.sh does not pin the Laravel CLI")
}

fn pinned_just(root: &Path) -> Result<String> {
    let script = fs::read_to_string(root.join("xtask/ci-tools.sh"))?;
    capture_pin(&script, "casey/just/releases/download/", '/')
        .context("xtask/ci-tools.sh does not pin just")
}

fn pinned_pnpm(root: &Path) -> Result<String> {
    let package = read_json(&root.join("package.json"))?;
    package
        .get("packageManager")
        .and_then(|value| value.as_str())
        .and_then(|value| value.strip_prefix("pnpm@"))
        .map(str::to_owned)
        .context("package.json is missing packageManager pnpm@...")
}

fn pinned_node_engine(root: &Path) -> Result<String> {
    let package = read_json(&root.join("package.json"))?;
    package
        .get("engines")
        .and_then(|engines| engines.get("node"))
        .and_then(|value| value.as_str())
        .map(str::to_owned)
        .context("package.json is missing engines.node")
}

fn node_satisfies_engine(version: &str, engine: &str) -> bool {
    let Some(minimum) = engine.strip_prefix(">=") else {
        return version == engine;
    };
    compare_versions(version, minimum).is_some_and(|ordering| ordering != std::cmp::Ordering::Less)
}

fn compare_versions(left: &str, right: &str) -> Option<std::cmp::Ordering> {
    let parse = |value: &str| {
        value
            .split('.')
            .map(|part| part.parse::<u64>().ok())
            .collect::<Option<Vec<_>>>()
    };
    Some(parse(left)?.cmp(&parse(right)?))
}

fn capture_pin(text: &str, prefix: &str, end: char) -> Option<String> {
    let start = text.find(prefix)? + prefix.len();
    let rest = &text[start..];
    let end_at = rest.find(end)?;
    Some(rest[..end_at].to_owned())
}

fn lock_versions(lock: &str, name: &str) -> Vec<String> {
    let mut versions = BTreeSet::new();
    let mut current_name = None;
    for line in lock.lines() {
        if let Some(value) = line.strip_prefix("name = ") {
            current_name = Some(value.trim_matches('"').to_owned());
        } else if let Some(value) = line.strip_prefix("version = ")
            && current_name.as_deref() == Some(name)
        {
            versions.insert(value.trim_matches('"').to_owned());
        }
    }
    versions.into_iter().collect()
}

fn uses_workspace_pin(dependency: &Value) -> bool {
    dependency
        .as_table()
        .and_then(|table| table.get("workspace"))
        .and_then(Value::as_bool)
        == Some(true)
}

fn dependency_version(dependency: &Value) -> Option<&str> {
    dependency.as_str().or_else(|| {
        dependency
            .as_table()
            .and_then(|table| table.get("version"))
            .and_then(Value::as_str)
    })
}

fn manifest_paths(root: &Path) -> Result<Vec<PathBuf>> {
    let mut paths = Vec::new();
    for directory in ["crates", "blueprints"] {
        let entries =
            fs::read_dir(root.join(directory)).with_context(|| format!("Read {directory}"))?;
        for entry in entries {
            let path = entry?.path().join("Cargo.toml");
            if path.is_file() {
                paths.push(path);
            }
        }
    }
    paths.sort();
    Ok(paths)
}

fn read_toml(path: &Path) -> Result<Value> {
    toml::from_str(&fs::read_to_string(path).with_context(|| format!("Read {}", path.display()))?)
        .with_context(|| format!("Parse {}", path.display()))
}

fn read_json(path: &Path) -> Result<serde_json::Value> {
    serde_json::from_str(
        &fs::read_to_string(path).with_context(|| format!("Read {}", path.display()))?,
    )
    .with_context(|| format!("Parse {}", path.display()))
}

fn relative(root: &Path, path: &Path) -> String {
    path.strip_prefix(root)
        .unwrap_or(path)
        .display()
        .to_string()
}

#[cfg(test)]
mod tests {
    use super::{
        capture_pin, compare_versions, lock_versions, node_satisfies_engine, parse_crate_updates,
        parse_package_updates, uses_workspace_pin,
    };
    use std::collections::BTreeSet;
    use toml::Value;

    #[test]
    fn lockfile_parser_collects_named_versions() {
        let lock = r#"
[[package]]
name = "serde"
version = "1.0.0"

[[package]]
name = "laravel-rust"
version = "0.7.0"
"#;
        assert_eq!(lock_versions(lock, "laravel-rust"), vec!["0.7.0"]);
    }

    #[test]
    fn workspace_pin_requires_workspace_true() {
        let pinned: Value = toml::from_str("workspace = true\nfeatures = ['database']").unwrap();
        let loose: Value = toml::from_str("version = '0.7'").unwrap();
        assert!(uses_workspace_pin(&pinned));
        assert!(!uses_workspace_pin(&loose));
    }

    #[test]
    fn tool_pins_are_read_from_ci_script_urls() {
        let script = "download https://github.com/laravel/cli-releases/releases/download/v0.5.5/laravel-cli-x86_64-unknown-linux-gnu.tar.xz";
        assert_eq!(
            capture_pin(script, "laravel/cli-releases/releases/download/v", '/').as_deref(),
            Some("0.5.5")
        );
    }

    #[test]
    fn node_engine_accepts_newer_major_versions() {
        assert!(node_satisfies_engine("24.1.0", ">=24"));
        assert!(!node_satisfies_engine("22.0.0", ">=24"));
        assert_eq!(
            compare_versions("1.101.0", "1.101.0"),
            Some(std::cmp::Ordering::Equal)
        );
    }

    #[test]
    fn only_direct_crates_are_reported_with_their_newest_release() {
        let output = "    Updating crates.io index
     Locking 2 packages to latest compatible versions
    Updating tokio v1.55.0 -> v1.55.1
    Updating syn v3.0.10 -> v3.0.12
    Updating zip v6.0.0 -> v6.1.0 (available: v9.10.1, requires Rust 1.99)
   Unchanged toml v0.8.23 (available: v1.2.3+spec-1.1.0)
note: to see how you depend on a package, run `cargo tree --invert <dep>@<ver>`";
        let direct = BTreeSet::from(["tokio", "toml", "zip"].map(str::to_owned));
        assert_eq!(
            parse_crate_updates(output, &direct),
            [
                "tokio 1.55.0 -> 1.55.1",
                "zip 6.0.0 -> 9.10.1",
                "toml 0.8.23 -> 1.2.3+spec-1.1.0"
            ]
        );
    }

    #[test]
    fn npm_updates_work_without_installed_packages() {
        let json = br#"{"vite-plus":{"wanted":"1.11.1","latest":"1.12.0"}}"#;
        assert_eq!(
            parse_package_updates(json).unwrap(),
            ["vite-plus 1.11.1 -> 1.12.0"]
        );
        assert!(parse_package_updates(b"{}").unwrap().is_empty());
    }
}
