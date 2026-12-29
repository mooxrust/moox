use crate::targets::{self, matches_target};
use anyhow::{Context, Result, ensure};
use std::{
    collections::BTreeSet,
    fs,
    path::{Path, PathBuf},
    process::Command,
};
use toml::Value;

const PRESERVED: &[&str] = &[
    ".env",
    "data",
    "live",
    "rollback",
    "runtime.env",
    ".runtime",
    "storage",
];

#[derive(Debug, Clone)]
struct Blueprint {
    name: String,
    root: PathBuf,
    domain: String,
}

pub fn execute(target: &str, rebuild: bool) -> Result<()> {
    let root = targets::root()?;
    let _lock = crate::lock_workspace(&root)?;
    let blueprints = select(&root, target)?;
    for blueprint in &blueprints {
        generate_one(&root, blueprint, rebuild)?;
    }
    refresh_lockfile(&root)
}

pub fn ensure(target: &str) -> Result<()> {
    let root = targets::root()?;
    let blueprints = select(&root, target)?;
    let missing = blueprints.iter().any(|blueprint| {
        !root
            .join("apps")
            .join(&blueprint.name)
            .join("Cargo.toml")
            .is_file()
    });
    if missing || !root.join("Cargo.lock").is_file() {
        execute(target, false)?;
    }
    Ok(())
}

fn select(root: &Path, target: &str) -> Result<Vec<Blueprint>> {
    let mut blueprints = discover(root)?;
    ensure!(!blueprints.is_empty(), "No blueprints found in blueprints/");
    let exact = blueprints.iter().any(|blueprint| blueprint.name == target);
    blueprints.retain(|blueprint| matches_target(&blueprint.name, target, exact));
    ensure!(
        !blueprints.is_empty(),
        "Unknown or empty blueprint target: {target}"
    );
    Ok(blueprints)
}

fn discover(root: &Path) -> Result<Vec<Blueprint>> {
    let dir = root.join("blueprints");
    let mut blueprints = Vec::new();
    if !dir.is_dir() {
        return Ok(blueprints);
    }
    for entry in fs::read_dir(&dir).with_context(|| format!("Read {}", dir.display()))? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name().to_string_lossy().into_owned();
        let blueprint_root = entry.path();
        if !blueprint_root.join("Cargo.toml").is_file() {
            continue;
        }
        for required in ["env.example", "README.md", "app.rs"] {
            ensure!(
                blueprint_root.join(required).is_file(),
                "{}: missing {required}",
                blueprint_root.display()
            );
        }
        blueprints.push(Blueprint {
            domain: domain_from_env(&blueprint_root.join("env.example"), &name)?,
            name,
            root: blueprint_root,
        });
    }
    blueprints.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(blueprints)
}

fn generate_one(root: &Path, blueprint: &Blueprint, rebuild: bool) -> Result<()> {
    let app_dir = root.join("apps").join(&blueprint.name);
    let exists = app_dir.join("Cargo.toml").is_file();
    if rebuild && app_dir.exists() {
        println!("Rebuilding {}", blueprint.name);
        recreate(root, blueprint, &app_dir)?;
    } else if !exists {
        println!("Generating {}", blueprint.name);
        if app_dir.exists() {
            fs::remove_dir_all(&app_dir)
                .with_context(|| format!("Remove incomplete {}", app_dir.display()))?;
        }
        laravel_new(root, &blueprint.name)?;
    } else {
        println!("Updating {}", blueprint.name);
    }
    apply_blueprint(blueprint, &app_dir, true)
}

fn recreate(root: &Path, blueprint: &Blueprint, app_dir: &Path) -> Result<()> {
    let stash = tempfile::tempdir()?;
    preserve(app_dir, stash.path())?;
    fs::remove_dir_all(app_dir).with_context(|| format!("Remove {}", app_dir.display()))?;
    laravel_new(root, &blueprint.name)?;
    restore(stash.path(), app_dir)
}

fn preserve(app_dir: &Path, stash: &Path) -> Result<()> {
    for name in PRESERVED {
        let source = app_dir.join(name);
        if source.exists() {
            copy_entry(&source, &stash.join(name))?;
        }
    }
    Ok(())
}

fn restore(stash: &Path, app_dir: &Path) -> Result<()> {
    for name in PRESERVED {
        let source = stash.join(name);
        if source.exists() {
            let destination = app_dir.join(name);
            if destination.exists() {
                if destination.is_dir() {
                    fs::remove_dir_all(&destination)?;
                } else {
                    fs::remove_file(&destination)?;
                }
            }
            copy_entry(&source, &destination)?;
        }
    }
    Ok(())
}

fn copy_entry(source: &Path, destination: &Path) -> Result<()> {
    if source.is_dir() {
        fs::create_dir_all(destination)?;
        for entry in fs::read_dir(source)? {
            let entry = entry?;
            copy_entry(&entry.path(), &destination.join(entry.file_name()))?;
        }
        Ok(())
    } else {
        if let Some(parent) = destination.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::copy(source, destination)
            .with_context(|| format!("Copy {} to {}", source.display(), destination.display()))?;
        Ok(())
    }
}

fn laravel_new(root: &Path, name: &str) -> Result<()> {
    let apps = root.join("apps");
    fs::create_dir_all(&apps)?;
    let status = Command::new("laravel")
        .current_dir(&apps)
        .args(["new", name, "--rust"])
        .status()
        .context("Failed to start laravel new")?;
    ensure!(status.success(), "laravel new failed for {name}");
    Ok(())
}

fn apply_blueprint(blueprint: &Blueprint, app_dir: &Path, overlay_env: bool) -> Result<()> {
    merge_cargo_toml(
        &blueprint.root.join("Cargo.toml"),
        &app_dir.join("Cargo.toml"),
    )?;
    fs::copy(blueprint.root.join("app.rs"), app_dir.join("src/app.rs"))?;
    fs::copy(blueprint.root.join("README.md"), app_dir.join("README.md"))?;
    fs::copy(
        blueprint.root.join("env.example"),
        app_dir.join(".env.example"),
    )?;
    overlay_seeders(blueprint, app_dir)?;
    write_main(app_dir)?;
    write_env(blueprint, app_dir, overlay_env)?;
    write_herd(blueprint, app_dir)?;
    patch_vite(blueprint, app_dir)?;
    strip_inertia(app_dir)?;
    overlay_testing(blueprint, app_dir)?;
    overlay_tests(blueprint, app_dir)?;
    write_cors(app_dir)?;
    use_jobs_worker(&app_dir.join("package.json"), &blueprint.name)?;
    ensure_database(blueprint)?;
    remove_if_exists(&app_dir.join("Cargo.lock"))?;
    Ok(())
}

fn write_cors(app_dir: &Path) -> Result<()> {
    let path = app_dir.join("src/config/cors.rs");
    fs::create_dir_all(path.parent().context("cors config directory")?)?;
    fs::write(
        path,
        "use laravel::config;\nuse laravel::config::cors::Cors;\n\n#[config::section]\nfn cors() -> Cors {\n    Cors {\n        paths: Vec::new(),\n        ..Cors::default()\n    }\n}\n",
    )?;
    Ok(())
}

fn overlay_seeders(blueprint: &Blueprint, app_dir: &Path) -> Result<()> {
    let source = blueprint.root.join("database/seeders");
    if !source.is_dir() {
        return Ok(());
    }
    copy_entry(&source, &app_dir.join("database/seeders"))
}

fn overlay_testing(blueprint: &Blueprint, app_dir: &Path) -> Result<()> {
    let source = blueprint.root.join("src/testing.rs");
    if !source.is_file() {
        return Ok(());
    }
    fs::copy(source, app_dir.join("src/testing.rs"))?;
    Ok(())
}

fn overlay_tests(blueprint: &Blueprint, app_dir: &Path) -> Result<()> {
    let source = blueprint.root.join("tests");
    if !source.is_dir() {
        return Ok(());
    }
    copy_entry(&source, &app_dir.join("tests"))
}

fn write_main(app_dir: &Path) -> Result<()> {
    fs::write(
        app_dir.join("src/main.rs"),
        "use std::process::ExitCode;\n\n#[global_allocator]\nstatic GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;\n\nfn main() -> ExitCode {\n    app::configure().run()\n}\n",
    )?;
    Ok(())
}

fn ensure_database(blueprint: &Blueprint) -> Result<()> {
    let example = fs::read_to_string(blueprint.root.join("env.example"))?;
    let Some(url) = env_value(&example, "DATABASE_URL") else {
        return Ok(());
    };
    let name = url
        .rsplit('/')
        .next()
        .unwrap_or("")
        .split('?')
        .next()
        .unwrap_or("")
        .trim();
    ensure!(
        !name.is_empty()
            && name
                .bytes()
                .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'),
        "Invalid database name for {}",
        blueprint.name
    );
    ensure_database_role(&url)?;
    let exists = Command::new("psql")
        .args([
            "-U",
            "postgres",
            "-d",
            "postgres",
            "-tAc",
            &format!("SELECT 1 FROM pg_database WHERE datname='{name}'"),
        ])
        .output()
        .context("Failed to start psql")?;
    ensure!(exists.status.success(), "psql failed while checking {name}");
    if String::from_utf8_lossy(&exists.stdout).trim() == "1" {
        grant_database_role(&url, name)?;
        return Ok(());
    }
    let created = Command::new("psql")
        .args([
            "-U",
            "postgres",
            "-d",
            "postgres",
            "-v",
            "ON_ERROR_STOP=1",
            "-c",
            &format!("CREATE DATABASE \"{name}\""),
        ])
        .status()
        .context("Failed to start psql")?;
    ensure!(created.success(), "CREATE DATABASE {name} failed");
    grant_database_role(&url, name)?;
    Ok(())
}

fn ensure_database_role(url: &str) -> Result<()> {
    let Some((user, password)) = database_login(url) else {
        return Ok(());
    };
    if user == "postgres" {
        return Ok(());
    }
    ensure!(
        user.bytes()
            .all(|byte| byte.is_ascii_alphanumeric() || byte == b'_'),
        "Invalid database role {user}"
    );
    let exists = Command::new("psql")
        .args([
            "-U",
            "postgres",
            "-d",
            "postgres",
            "-tAc",
            &format!("SELECT 1 FROM pg_roles WHERE rolname = '{user}'"),
        ])
        .output()
        .context("Failed to start psql")?;
    ensure!(
        exists.status.success(),
        "psql failed while checking role {user}"
    );
    if String::from_utf8_lossy(&exists.stdout).trim() != "1" {
        let password = password.unwrap_or_default().replace('\'', "''");
        let created = Command::new("psql")
            .args([
                "-U",
                "postgres",
                "-d",
                "postgres",
                "-v",
                "ON_ERROR_STOP=1",
                "-c",
                &format!(
                    "CREATE ROLE {user} LOGIN PASSWORD '{password}' NOSUPERUSER NOBYPASSRLS CREATEDB"
                ),
            ])
            .status()
            .context("Failed to start psql")?;
        ensure!(created.success(), "CREATE ROLE {user} failed");
    }
    Ok(())
}

fn grant_database_role(url: &str, database: &str) -> Result<()> {
    let Some((user, _)) = database_login(url) else {
        return Ok(());
    };
    if user == "postgres" {
        return Ok(());
    }
    let granted = Command::new("psql")
        .args([
            "-U",
            "postgres",
            "-d",
            database,
            "-v",
            "ON_ERROR_STOP=1",
            "-c",
            &format!(
                "GRANT ALL ON DATABASE \"{database}\" TO {user}; GRANT ALL ON SCHEMA public TO {user}; ALTER SCHEMA public OWNER TO {user}; DO $$ DECLARE r RECORD; BEGIN FOR r IN SELECT tablename FROM pg_tables WHERE schemaname = 'public' LOOP EXECUTE format('ALTER TABLE public.%I OWNER TO {user}', r.tablename); END LOOP; FOR r IN SELECT sequence_name FROM information_schema.sequences WHERE sequence_schema = 'public' LOOP EXECUTE format('ALTER SEQUENCE public.%I OWNER TO {user}', r.sequence_name); END LOOP; END $$;"
            ),
        ])
        .status()
        .context("Failed to start psql")?;
    ensure!(granted.success(), "GRANT for role {user} failed");
    Ok(())
}

fn database_login(url: &str) -> Option<(String, Option<String>)> {
    let rest = url.split("://").nth(1)?;
    let (auth, _) = rest.split_once('@')?;
    let (user, password) = auth
        .split_once(':')
        .map(|(user, password)| (user, Some(password.to_owned())))
        .unwrap_or((auth, None));
    if user.is_empty() {
        return None;
    }
    Some((user.to_owned(), password))
}

fn merge_cargo_toml(blueprint_manifest: &Path, app_manifest: &Path) -> Result<()> {
    let generated: Value = toml::from_str(&fs::read_to_string(app_manifest)?)
        .with_context(|| format!("Parse {}", app_manifest.display()))?;
    let blueprint: Value = toml::from_str(&fs::read_to_string(blueprint_manifest)?)
        .with_context(|| format!("Parse {}", blueprint_manifest.display()))?;

    let mut package = generated
        .get("package")
        .and_then(Value::as_table)
        .cloned()
        .context("Generated Cargo.toml is missing [package]")?;
    for key in ["name", "license"] {
        if let Some(value) = blueprint
            .get("package")
            .and_then(|package| package.get(key))
            .and_then(Value::as_str)
        {
            package.insert(key.into(), Value::String(value.to_owned()));
        }
    }

    let mut dependencies = generated
        .get("dependencies")
        .and_then(Value::as_table)
        .cloned()
        .context("Generated Cargo.toml is missing [dependencies]")?;
    dependencies.retain(|_, dependency| dependency.get("path").is_none());
    if let Some(blueprint_deps) = blueprint.get("dependencies").and_then(Value::as_table) {
        for (name, value) in blueprint_deps {
            dependencies.insert(name.clone(), value.clone());
        }
    }
    disable_inertia(&mut dependencies)?;

    let lib = generated
        .get("lib")
        .cloned()
        .unwrap_or(Value::Table(toml::map::Map::from_iter([(
            "name".into(),
            Value::String("app".into()),
        )])));

    let mut output = toml::map::Map::new();
    output.insert("package".into(), Value::Table(package));
    output.insert("lib".into(), lib);
    output.insert("dependencies".into(), Value::Table(dependencies));
    fs::write(app_manifest, toml::to_string_pretty(&Value::Table(output))?)?;
    Ok(())
}

fn write_env(blueprint: &Blueprint, app_dir: &Path, overlay: bool) -> Result<()> {
    let env_path = app_dir.join(".env");
    let example = fs::read_to_string(blueprint.root.join("env.example"))?;
    if !env_path.is_file() {
        fs::write(&env_path, initialize_platform_id(&example))?;
        return Ok(());
    }
    if !overlay {
        return Ok(());
    }
    let current = fs::read_to_string(&env_path)?;
    fs::write(
        &env_path,
        initialize_platform_id(&overlay_env(&current, &example)),
    )?;
    replace_skeleton_database_url(&env_path, &example)?;
    Ok(())
}

fn replace_skeleton_database_url(env_path: &Path, example: &str) -> Result<()> {
    let current = fs::read_to_string(env_path)?;
    let current_values = parse_env(&current);
    let example_values = parse_env(example);
    let Some(example_url) = example_values.get("DATABASE_URL") else {
        return Ok(());
    };
    let Some(current_url) = current_values.get("DATABASE_URL") else {
        return Ok(());
    };
    let example_user = database_login(example_url).map(|(user, _)| user);
    if (current_url == "postgres://postgres@127.0.0.1/laravel"
        || current_url == "postgres://postgres@127.0.0.1/moox_test")
        && example_user
            .as_deref()
            .is_some_and(|user| user != "postgres")
    {
        let mut values = current_values;
        values.insert("DATABASE_URL".into(), example_url.clone());
        fs::write(env_path, render_env(&current, &values))?;
    }
    replace_skeleton_app_url(env_path, example)
}

fn replace_skeleton_app_url(env_path: &Path, example: &str) -> Result<()> {
    let current = fs::read_to_string(env_path)?;
    let current_values = parse_env(&current);
    let example_values = parse_env(example);
    let Some(example_url) = example_values.get("APP_URL") else {
        return Ok(());
    };
    let Some(current_url) = current_values.get("APP_URL") else {
        return Ok(());
    };
    if current_url.contains("localhost") && example_url != current_url {
        let mut values = current_values;
        values.insert("APP_URL".into(), example_url.clone());
        fs::write(env_path, render_env(&current, &values))?;
    }
    replace_legacy_central_host(env_path, example)?;
    replace_empty_queue_connections(env_path, example)
}

fn replace_empty_queue_connections(env_path: &Path, example: &str) -> Result<()> {
    let current = fs::read_to_string(env_path)?;
    let mut values = parse_env(&current);
    let example_values = parse_env(example);
    let mut changed = false;
    for key in ["DB_QUEUE_CONNECTION", "DB_QUEUE_FAILED_CONNECTION"] {
        let current_empty = values.get(key).is_none_or(|value| value.trim().is_empty());
        if current_empty
            && let Some(example_value) = example_values.get(key)
            && !example_value.trim().is_empty()
        {
            values.insert(key.into(), example_value.clone());
            changed = true;
        }
    }
    if changed {
        fs::write(env_path, render_env(&current, &values))?;
    }
    Ok(())
}

fn replace_legacy_central_host(env_path: &Path, example: &str) -> Result<()> {
    let current = fs::read_to_string(env_path)?;
    let current_values = parse_env(&current);
    let example_values = parse_env(example);
    let Some(example_host) = example_values.get("MOOX_TENANCY_CENTRAL_HOST") else {
        return Ok(());
    };
    if current_values
        .get("MOOX_TENANCY_CENTRAL_HOST")
        .is_some_and(|host| host == "central.moox-test.test")
        && example_host != "central.moox-test.test"
    {
        let mut values = current_values;
        values.insert("MOOX_TENANCY_CENTRAL_HOST".into(), example_host.clone());
        fs::write(env_path, render_env(&current, &values))?;
    }
    Ok(())
}

fn initialize_platform_id(contents: &str) -> String {
    let mut values = parse_env(contents);
    if let Some(value) = values.get_mut("DATIO_PLATFORM_ID")
        && value.trim_matches('"').trim().is_empty()
    {
        *value = uuid::Uuid::new_v4().to_string();
    }
    render_env(contents, &values)
}

fn overlay_env(current: &str, example: &str) -> String {
    let mut values = parse_env(current);
    for (key, value) in parse_env(example) {
        values.entry(key).or_insert(value);
    }
    render_env(current, &values)
}

fn parse_env(contents: &str) -> std::collections::BTreeMap<String, String> {
    let mut values = std::collections::BTreeMap::new();
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        if let Some((key, value)) = trimmed.split_once('=') {
            values.insert(key.to_owned(), value.to_owned());
        }
    }
    values
}

fn env_value(contents: &str, key: &str) -> Option<String> {
    parse_env(contents).get(key).cloned()
}

fn render_env(original: &str, values: &std::collections::BTreeMap<String, String>) -> String {
    let mut seen = BTreeSet::new();
    let mut lines = Vec::new();
    for line in original.lines() {
        let trimmed = line.trim();
        if let Some((key, _)) = trimmed.split_once('=')
            && !trimmed.starts_with('#')
            && let Some(value) = values.get(key)
        {
            lines.push(format!("{key}={value}"));
            seen.insert(key.to_owned());
            continue;
        }
        lines.push(line.to_owned());
    }
    for (key, value) in values {
        if seen.insert(key.clone()) {
            lines.push(format!("{key}={value}"));
        }
    }
    let mut rendered = lines.join("\n");
    rendered.push('\n');
    rendered
}

fn write_herd(blueprint: &Blueprint, app_dir: &Path) -> Result<()> {
    let site = blueprint
        .domain
        .strip_suffix(".test")
        .unwrap_or(&blueprint.domain);
    let contents = format!(
        "name: {site}\nsecured: true\napp_server:\n  env:\n    SERVER_HOST: \"127.0.0.1\"\n    SERVER_PORT: \"{{{{port}}}}\"\n    APP_URL: \"https://{}\"\n",
        blueprint.domain
    );
    fs::write(app_dir.join("herd.yml"), contents)?;
    Ok(())
}

fn patch_vite(blueprint: &Blueprint, app_dir: &Path) -> Result<()> {
    let path = app_dir.join("vite.config.ts");
    let contents = fs::read_to_string(&path).with_context(|| format!("Read {}", path.display()))?;
    let updated = contents
        .replace(
            "detectTls: false",
            &format!("detectTls: '{}'", blueprint.domain),
        )
        .replace(
            "host: 'localhost'",
            &format!("host: '{}'", blueprint.domain),
        );
    ensure!(
        updated.contains(&format!("detectTls: '{}'", blueprint.domain))
            && updated.contains(&format!("host: '{}'", blueprint.domain)),
        "Unable to apply Vite domain for {}",
        blueprint.name
    );
    fs::write(path, updated)?;
    Ok(())
}

fn domain_from_env(path: &Path, name: &str) -> Result<String> {
    let contents = fs::read_to_string(path)?;
    if let Some(url) = env_value(&contents, "APP_URL") {
        let host = url
            .trim()
            .trim_start_matches("https://")
            .trim_start_matches("http://")
            .trim_end_matches('/');
        if !host.is_empty() {
            return Ok(host.to_owned());
        }
    }
    Ok(format!("{name}.test"))
}

fn refresh_lockfile(root: &Path) -> Result<()> {
    let mut command = Command::new("cargo");
    command.current_dir(root);
    if root.join("Cargo.lock").is_file() {
        if !all_apps_generated(root)? {
            return Ok(());
        }
        command.args(["update", "--workspace"]);
    } else {
        command.arg("generate-lockfile");
    }
    let status = command
        .status()
        .context("Failed to start cargo lockfile refresh")?;
    ensure!(status.success(), "cargo lockfile refresh failed");
    Ok(())
}

fn all_apps_generated(root: &Path) -> Result<bool> {
    for blueprint in discover(root)? {
        if !root
            .join("apps")
            .join(&blueprint.name)
            .join("Cargo.toml")
            .is_file()
        {
            return Ok(false);
        }
    }
    Ok(true)
}

fn disable_inertia(dependencies: &mut toml::map::Map<String, Value>) -> Result<()> {
    let Some(dependency) = dependencies.get_mut("laravel-rust") else {
        return Ok(());
    };
    let table = dependency
        .as_table_mut()
        .context("laravel-rust dependency must be a table")?;
    table.insert("default-features".into(), Value::Boolean(false));
    let mut features = table
        .get("features")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    features.retain(|feature| feature.as_str() != Some("inertia"));
    if !features
        .iter()
        .any(|feature| feature.as_str() == Some("minijinja"))
    {
        features.push(Value::String("minijinja".into()));
    }
    table.insert("features".into(), Value::Array(features));
    Ok(())
}

fn strip_inertia(app_dir: &Path) -> Result<()> {
    fs::write(
        app_dir.join("src/http/handlers/welcome.rs"),
        "use laravel::prelude::*;\nuse laravel::view::View;\n\npub async fn show() -> View {\n    view(\"app\", data! {})\n}\n",
    )?;
    fs::write(
        app_dir.join("resources/views/app.html"),
        "<!DOCTYPE html>\n<html lang=\"en\">\n    <head>\n        <meta charset=\"utf-8\">\n        <meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n        <title>Moox</title>\n    </head>\n    <body>\n        <p>Moox</p>\n    </body>\n</html>\n",
    )?;
    fs::write(
        app_dir.join("src/http/middleware/mod.rs"),
        "use laravel::http::{Next, middleware};\nuse laravel::prelude::*;\n\n#[middleware]\npub async fn example_middleware(request: Request, next: Next) -> Response {\n    next.run(request).await\n}\n",
    )?;
    remove_if_exists(&app_dir.join("src/http/middleware/handle_inertia_requests.rs"))?;
    remove_tree(&app_dir.join("resources/js/pages"))?;
    remove_tree(&app_dir.join("resources/js/welcome"))?;
    fs::write(
        app_dir.join("resources/js/app.tsx"),
        "import \"../css/app.css\";\n",
    )?;
    strip_vite_inertia(&app_dir.join("vite.config.ts"))?;
    strip_package_inertia(&app_dir.join("package.json"))?;
    remove_if_exists(&app_dir.join("package-lock.json"))?;
    remove_tree(&app_dir.join("node_modules/@inertiajs"))?;
    strip_env_inertia(&app_dir.join(".env"))?;
    strip_env_inertia(&app_dir.join(".env.example"))?;
    strip_env_inertia(&app_dir.join(".env.testing"))?;
    strip_testing_inertia(&app_dir.join("src/testing.rs"))?;
    strip_agents_inertia(app_dir)?;
    Ok(())
}

fn strip_vite_inertia(path: &Path) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let contents = fs::read_to_string(path)?;
    let updated = contents
        .replace("import inertia from '@inertiajs/vite';\n", "")
        .replace("        inertia(),\n", "");
    fs::write(path, updated)?;
    Ok(())
}

fn use_jobs_worker(path: &Path, app: &str) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let contents = fs::read_to_string(path)?.replace(
        "cargo run --quiet -- queue:work",
        "cargo run --quiet -- moox-jobs:work",
    );
    let mut manifest: serde_json::Value =
        serde_json::from_str(&contents).with_context(|| format!("Parse {}", path.display()))?;
    if let Some(scripts) = manifest
        .get_mut("scripts")
        .and_then(serde_json::Value::as_object_mut)
    {
        scripts.insert(
            "dev".into(),
            serde_json::Value::String(herd_dev_script(native_worker_unit(app))),
        );
    }
    fs::write(path, serde_json::to_vec_pretty(&manifest)?)?;
    Ok(())
}

fn herd_dev_script(native_worker: bool) -> String {
    if native_worker {
        "concurrently --kill-others --names server,vite --prefix-colors blue,magenta \"npm run dev:server\" \"npm run dev:vite\"".into()
    } else {
        "concurrently --kill-others --names server,queue,vite --prefix-colors blue,green,magenta \"npm run dev:server\" \"npm run dev:queue\" \"npm run dev:vite\"".into()
    }
}

fn native_worker_unit(app: &str) -> bool {
    let Some(home) = std::env::var_os("HOME") else {
        return false;
    };
    let home = PathBuf::from(home);
    match std::env::consts::OS {
        "macos" => home
            .join("Library/LaunchAgents")
            .join(format!("com.moox.jobs.{app}.plist"))
            .is_file(),
        "linux" => home
            .join(".config/systemd/user")
            .join(format!("moox-jobs-{app}.service"))
            .is_file(),
        _ => false,
    }
}

fn strip_package_inertia(path: &Path) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let mut manifest: serde_json::Value = serde_json::from_str(&fs::read_to_string(path)?)
        .with_context(|| format!("Parse {}", path.display()))?;
    if let Some(dependencies) = manifest
        .get_mut("dependencies")
        .and_then(serde_json::Value::as_object_mut)
    {
        dependencies.remove("@inertiajs/react");
        dependencies.remove("@inertiajs/vite");
    }
    fs::write(path, serde_json::to_vec_pretty(&manifest)?)?;
    Ok(())
}

fn strip_testing_inertia(path: &Path) -> Result<()> {
    replace_if_exists(path, &[("            (\"INERTIA_SSR\", \"false\"),\n", "")])
}

fn strip_agents_inertia(app_dir: &Path) -> Result<()> {
    remove_tree(&app_dir.join(".agents/skills/inertia-frontend"))?;
    replace_if_exists(
        &app_dir.join("AGENTS.md"),
        &[
            (
                "with an Inertia + React + TypeScript + Tailwind frontend.",
                "with a React + TypeScript + Tailwind frontend.",
            ),
            (" (including `HandleInertiaRequests`)", ""),
            (
                "- `resources/js/pages/` — Inertia React page components.\n",
                "",
            ),
            (
                "- `inertia-frontend` — Building Inertia v3 + React + TypeScript pages, forms, shared props, and Vite Plus assets.\n",
                "",
            ),
        ],
    )?;
    replace_if_exists(
        &app_dir.join(".agents/skills/writing-laravel-rust-apps/SKILL.md"),
        &[
            (
                "| Inertia, views, head metadata | `inertia.md`, `views.md`, `head.md` |",
                "| Views, head metadata | `views.md`, `head.md` |",
            ),
            (
                "4. Return the response—`inertia::render(...)`, `redirect!(...)`, or JSON.",
                "4. Return the response—`view(...)`, `redirect!(...)`, or JSON.",
            ),
            (
                "use laravel::inertia::{self, Page, props};\nuse laravel::model::create;\nuse laravel::prelude::*;",
                "use laravel::model::create;\nuse laravel::prelude::*;\nuse laravel::view::View;",
            ),
            (
                "pub async fn index() -> laravel::Result<Page> {\n    let posts = Post::query().latest(Post::created_at).get().await?;\n\n    Ok(inertia::render(\"Posts/Index\", props! { posts }))\n}",
                "pub async fn index() -> laravel::Result<View> {\n    let posts = Post::query().latest(Post::created_at).get().await?;\n\n    Ok(view(\"posts/index\", data! { posts }))\n}",
            ),
            (
                "pub async fn show(post: Post) -> Page {\n    inertia::render(\"Posts/Show\", props! { post })\n}",
                "pub async fn show(post: Post) -> View {\n    view(\"posts/show\", data! { post })\n}",
            ),
        ],
    )?;
    replace_if_exists(
        &app_dir.join(".agents/skills/testing-laravel-rust-apps/SKILL.md"),
        &[
            ("- Web / Inertia forms:", "- Web forms:"),
            (
                "- Inertia assertions: `.assert_inertia().component(\"Posts/Index\").has(\"posts\")` (see `<docs>/inertia.md#testing-pages`).\n",
                "",
            ),
        ],
    )?;
    replace_if_exists(
        &app_dir.join(".agents/skills/auth-and-authorization/SKILL.md"),
        &[(
            "this prevents secrets from leaking into Inertia props or JSON responses.",
            "this prevents secrets from leaking into JSON responses.",
        )],
    )
}

fn replace_if_exists(path: &Path, replacements: &[(&str, &str)]) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let mut contents = fs::read_to_string(path)?;
    for (from, to) in replacements {
        contents = contents.replace(from, to);
    }
    fs::write(path, contents)?;
    Ok(())
}

fn strip_env_inertia(path: &Path) -> Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let contents = fs::read_to_string(path)?;
    let mut lines: Vec<&str> = contents
        .lines()
        .filter(|line| !line.starts_with("INERTIA_"))
        .collect();
    while lines.last().is_some_and(|line| line.is_empty()) {
        lines.pop();
    }
    let mut rendered = lines.join("\n");
    rendered.push('\n');
    fs::write(path, rendered)?;
    Ok(())
}

fn remove_tree(path: &Path) -> Result<()> {
    match fs::remove_dir_all(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

fn remove_if_exists(path: &Path) -> Result<()> {
    match fs::remove_file(path) {
        Ok(()) => Ok(()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(error) => Err(error.into()),
    }
}

#[cfg(test)]
mod tests {
    use super::{
        database_login, disable_inertia, herd_dev_script, initialize_platform_id, merge_cargo_toml,
        overlay_env, parse_env, write_cors,
    };
    use std::fs;
    use toml::Value;

    #[test]
    fn blueprint_sets_identity_local_dependencies_and_framework_version() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        let app = dir.path().join("Cargo.toml");
        let blueprint = dir.path().join("blueprint.toml");
        fs::write(
            &app,
            "[package]\nname = 'test'\n[dependencies]\nlaravel-rust = { version = '0.7' }\nold = { path = '../../crates/old' }\n",
        )?;
        fs::write(
            &blueprint,
            "[package]\nname = 'blueprint'\nlicense = 'MIT'\n[dependencies]\nlaravel-rust = { workspace = true, features = ['database-postgres'] }\ncurrent = { path = '../../crates/current' }\n",
        )?;
        merge_cargo_toml(&blueprint, &app)?;
        let manifest: Value = toml::from_str(&fs::read_to_string(app)?)?;
        assert_eq!(manifest["package"]["name"].as_str(), Some("blueprint"));
        assert_eq!(manifest["package"]["license"].as_str(), Some("MIT"));
        let dependencies = &manifest["dependencies"];
        assert!(dependencies.get("old").is_none());
        assert_eq!(
            dependencies["current"]["path"].as_str(),
            Some("../../crates/current")
        );
        assert_eq!(
            dependencies["laravel-rust"]["workspace"].as_bool(),
            Some(true)
        );
        Ok(())
    }

    #[test]
    fn datio_platform_ids_are_generated_once_and_are_not_shared_between_installs() {
        let first = initialize_platform_id("DATIO_PLATFORM_ID=\nAPP_KEY=keep\n");
        let second = initialize_platform_id("DATIO_PLATFORM_ID=\nAPP_KEY=keep\n");
        let values = parse_env(&first);
        assert!(uuid::Uuid::parse_str(&values["DATIO_PLATFORM_ID"]).is_ok());
        assert_ne!(
            values["DATIO_PLATFORM_ID"],
            parse_env(&second)["DATIO_PLATFORM_ID"]
        );
        assert_eq!(first, initialize_platform_id(&first));
        assert_eq!(values["APP_KEY"], "keep");
        assert_eq!(initialize_platform_id("APP_NAME=Moox\n"), "APP_NAME=Moox\n");
    }

    #[test]
    fn overlay_keeps_existing_env_values_and_adds_missing_keys() {
        let current = "APP_KEY=base64:abc\nAPP_NAME=Laravel\nDATABASE_URL=postgres://root@127.0.0.1:5432/worker\n";
        let example = "APP_KEY=\nAPP_NAME=moox\nAPP_URL=https://moox.test\nDATABASE_URL=postgres://postgres@127.0.0.1/datio_worker\n";
        let merged = overlay_env(current, example);
        let values = parse_env(&merged);
        assert_eq!(
            values.get("APP_KEY").map(String::as_str),
            Some("base64:abc")
        );
        assert_eq!(values.get("APP_NAME").map(String::as_str), Some("Laravel"));
        assert_eq!(
            values.get("DATABASE_URL").map(String::as_str),
            Some("postgres://root@127.0.0.1:5432/worker")
        );
        assert_eq!(
            values.get("APP_URL").map(String::as_str),
            Some("https://moox.test")
        );
    }

    #[test]
    fn database_login_reads_role_and_password() {
        assert_eq!(
            database_login("postgres://moox_tenancy:moox_tenancy@127.0.0.1/moox_test"),
            Some(("moox_tenancy".into(), Some("moox_tenancy".into())))
        );
        assert_eq!(
            database_login("postgres://postgres@127.0.0.1/moox_test"),
            Some(("postgres".into(), None))
        );
    }

    #[test]
    fn herd_dev_script_omits_queue_when_native_worker_is_installed() {
        assert!(herd_dev_script(false).contains("dev:queue"));
        assert!(!herd_dev_script(true).contains("dev:queue"));
        assert!(herd_dev_script(true).contains("dev:server"));
        assert!(herd_dev_script(true).contains("dev:vite"));
    }

    #[test]
    fn laravel_rust_drops_inertia_and_keeps_minijinja() {
        let mut dependencies = toml::map::Map::new();
        dependencies.insert(
            "laravel-rust".into(),
            toml::from_str("version = \"0.6\"\nfeatures = [\"database-postgres\", \"inertia\"]\n")
                .unwrap(),
        );
        disable_inertia(&mut dependencies).unwrap();
        let laravel = dependencies
            .get("laravel-rust")
            .and_then(Value::as_table)
            .unwrap();
        assert_eq!(
            laravel.get("default-features").and_then(Value::as_bool),
            Some(false)
        );
        let features: Vec<_> = laravel
            .get("features")
            .and_then(Value::as_array)
            .unwrap()
            .iter()
            .filter_map(Value::as_str)
            .collect();
        assert_eq!(features, ["database-postgres", "minijinja"]);
    }

    #[test]
    fn generate_writes_a_closed_cors_policy() -> anyhow::Result<()> {
        let dir = tempfile::tempdir()?;
        write_cors(dir.path())?;
        let cors = fs::read_to_string(dir.path().join("src/config/cors.rs"))?;
        assert!(cors.contains("paths: Vec::new()"));
        assert!(!cors.contains("api/*"));
        Ok(())
    }
}
