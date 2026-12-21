// Disposable integration fixture, NOT the production moox application.
#[path = "../../../xtask/integration/readiness.rs"]
mod readiness;

use std::{
    env, fs, io,
    path::PathBuf,
    process::Command,
    thread,
    time::Duration,
};

// For a rollback drill, change this to false and rebuild/validate.
// The previously running release still has REPORT_READY=true.
const REPORT_READY: bool = true;

fn main() -> io::Result<()> {
    if env::args().any(|arg| arg == "--moox-validate") {
        assert!(matches!(env::var("MOOX_MODE").as_deref(), Ok("validation")));
        let data = PathBuf::from(env::var_os("MOOX_DATA_DIR")
            .ok_or_else(|| io::Error::other("Missing test data directory"))?);
        fs::write(data.join("smoke-test"), "ok")?;
        println!("MOOX_VALIDATION_OK");
        return Ok(());
    }

    if REPORT_READY {
        readiness::signal_ready()?;
    }
    println!("Fixture PID {}, reports readiness: {REPORT_READY}", std::process::id());

    // Optional manual self-replacement drill: create the trigger only after
    // building and validating a new candidate. The existing app itself
    // invokes just deploy; the independent worker must survive its exit.
    let trigger = env::var_os("MOOX_DATA_DIR")
        .map(PathBuf::from).map(|path| path.join("request-deploy"));
    loop {
        if let Some(trigger) = &trigger
            && trigger.is_file()
        {
            fs::remove_file(trigger)?;
            let workspace = env::var_os("MOOX_WORKSPACE_DIR")
                .ok_or_else(|| io::Error::other("Missing workspace path"))?;
            let result = Command::new("just").current_dir(workspace)
                .args(["deploy", "deploy-fixture"]).status();
            eprintln!("Fixture self-deployment submission: {result:?}");
        }
        thread::sleep(Duration::from_millis(250));
    }
}
