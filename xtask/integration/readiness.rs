// Copy this small helper into moox-core or the application's runtime module.
// Call only after all services are ready, in the non-forking main process.
use std::{
    env, fs,
    io::{self, Write},
    path::PathBuf,
    time::{SystemTime, UNIX_EPOCH},
};

pub fn signal_ready() -> io::Result<()> {
    let Some(path) = env::var_os("MOOX_READY_FILE") else {
        return Ok(()); // Local dev, validation and manually started apps.
    };
    let path = PathBuf::from(path);
    let pid = std::process::id();
    let nonce = SystemTime::now().duration_since(UNIX_EPOCH)
        .map_err(io::Error::other)?.as_nanos();
    let temporary = path.with_extension(format!("{pid}-{nonce}.tmp"));
    let result = (|| {
        let mut file = fs::OpenOptions::new().create_new(true).write(true).open(&temporary)?;
        writeln!(file, "{pid}")?;
        drop(file);
        // Same-directory rename publishes the completed marker atomically
        // on the supported deployment platforms (macOS and Linux).
        fs::rename(&temporary, &path)?;
        Ok(())
    })();
    if result.is_err() {
        let _ = fs::remove_file(temporary);
    }
    result
}
