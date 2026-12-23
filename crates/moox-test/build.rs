use std::{fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=shell/dist");
    println!("cargo::rerun-if-changed=database/migrations");
    let dist = Path::new("shell/dist");
    if dist.is_dir() {
        return;
    }
    fs::create_dir_all(dist).expect("create shell/dist");
    fs::write(
        dist.join("index.html"),
        "<!DOCTYPE html><title>moox-test</title><div id=\"root\"></div>",
    )
    .expect("write stub index.html");
    fs::write(dist.join("app.js"), "").expect("write stub app.js");
    fs::write(dist.join("style.css"), "").expect("write stub style.css");
}
