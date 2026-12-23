use laravel::foundation::ApplicationBuilder;
use std::{
    env, fs,
    io::{self, Write},
    path::{Path, PathBuf},
    process::ExitCode,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn run(configure: fn() -> ApplicationBuilder) -> ExitCode {
    if let Err(error) = prepare() {
        eprintln!("{error}");
        return ExitCode::FAILURE;
    }
    if env::args().any(|argument| argument == "--moox-validate") {
        return validate(configure);
    }
    configure()
        .booted(|_| async {
            if let Err(error) = signal_ready() {
                eprintln!("{error}");
                return Err(laravel::abort(500));
            }
            Ok(())
        })
        .run()
}

fn prepare() -> io::Result<()> {
    if env::var_os("APP_BASE_PATH").is_none()
        && let Some(release) = env::var_os("MOOX_RELEASE_DIR")
    {
        set_var("APP_BASE_PATH", release);
    }
    if env::var("MOOX_MODE").ok().as_deref() == Some("production")
        && let Some(path) = env::var_os("MOOX_RUNTIME_ENV_FILE")
    {
        load_runtime_env(Path::new(&path))?;
    }
    Ok(())
}

fn validate(configure: fn() -> ApplicationBuilder) -> ExitCode {
    match validate_inner(configure) {
        Ok(()) => {
            println!("MOOX_VALIDATION_OK");
            ExitCode::SUCCESS
        }
        Err(error) => {
            eprintln!("{error}");
            ExitCode::FAILURE
        }
    }
}

fn validate_inner(configure: fn() -> ApplicationBuilder) -> io::Result<()> {
    if env::var("MOOX_MODE").ok().as_deref() != Some("validation") {
        return Err(io::Error::other("MOOX_MODE must be validation"));
    }
    let release = PathBuf::from(
        env::var_os("MOOX_RELEASE_DIR")
            .ok_or_else(|| io::Error::other("Missing MOOX_RELEASE_DIR"))?,
    );
    let data = PathBuf::from(
        env::var_os("MOOX_DATA_DIR").ok_or_else(|| io::Error::other("Missing MOOX_DATA_DIR"))?,
    );
    ensure_dir(&release.join("public"))?;
    ensure_dir(&release.join("resources/views"))?;
    fs::create_dir_all(data.join("storage/app"))?;
    fs::create_dir_all(data.join("storage/framework"))?;
    fs::create_dir_all(data.join("storage/logs"))?;
    set_var("APP_BASE_PATH", &release);
    let application = configure()
        .for_testing(&release)
        .with_envs([
            ("APP_ENV", "testing"),
            ("CACHE_STORE", "memory"),
            ("SESSION_DRIVER", "memory"),
            ("QUEUE_CONNECTION", "sync"),
            ("MAIL_MAILER", "log"),
        ])
        .try_create()
        .map_err(|error| io::Error::other(error.to_string()))?;
    let runtime = tokio::runtime::Runtime::new()?;
    runtime
        .block_on(application.boot())
        .map_err(|error| io::Error::other(error.to_string()))?;
    Ok(())
}

fn ensure_dir(path: &Path) -> io::Result<()> {
    if path.is_dir() {
        Ok(())
    } else {
        Err(io::Error::other(format!("Missing {}", path.display())))
    }
}

fn load_runtime_env(path: &Path) -> io::Result<()> {
    if !path.is_file() {
        return Ok(());
    }
    let contents = fs::read_to_string(path)?;
    for line in contents.lines() {
        let trimmed = line.trim();
        if trimmed.is_empty() || trimmed.starts_with('#') {
            continue;
        }
        let Some((key, value)) = trimmed.split_once('=') else {
            continue;
        };
        if env::var_os(key).is_none() {
            set_var(key, unquote(value));
        }
    }
    Ok(())
}

fn unquote(value: &str) -> &str {
    let value = value.trim();
    if value.len() >= 2
        && ((value.starts_with('"') && value.ends_with('"'))
            || (value.starts_with('\'') && value.ends_with('\'')))
    {
        &value[1..value.len() - 1]
    } else {
        value
    }
}

pub fn signal_ready() -> io::Result<()> {
    let Some(path) = env::var_os("MOOX_READY_FILE") else {
        return Ok(());
    };
    let path = PathBuf::from(path);
    let pid = std::process::id();
    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?
        .as_nanos();
    let temporary = path.with_extension(format!("{pid}-{nonce}.tmp"));
    let result = (|| {
        let mut file = fs::OpenOptions::new()
            .create_new(true)
            .write(true)
            .open(&temporary)?;
        writeln!(file, "{pid}")?;
        drop(file);
        fs::rename(&temporary, &path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}

fn set_var(key: impl AsRef<std::ffi::OsStr>, value: impl AsRef<std::ffi::OsStr>) {
    unsafe {
        env::set_var(key, value);
    }
}
