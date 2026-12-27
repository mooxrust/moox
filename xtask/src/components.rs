use anyhow::{Context, Result};
use moox_components::scan_packages;

use crate::targets;

pub fn check() -> Result<()> {
    let root = targets::root()?;
    let findings = scan_packages(&root).context("Scan packages for central components")?;
    if findings.is_empty() {
        println!("No package builds its own version of a central component.");
        return Ok(());
    }
    for finding in &findings {
        println!(
            "{} builds its own {} at {}",
            finding.package,
            finding.component,
            finding.path.display()
        );
    }
    let blocking = findings
        .iter()
        .any(|finding| finding.package == "moox-webshell" || finding.package == "moox-test");
    if blocking {
        anyhow::bail!("A current consumer still builds its own central component");
    }
    Ok(())
}
