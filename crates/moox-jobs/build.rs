use std::{fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=database/migrations");
    println!("cargo::rerun-if-changed=admin/dist");
    let dist = Path::new("admin/dist");
    if dist.is_dir() {
        return;
    }
    fs::create_dir_all(dist).expect("create admin/dist");
    fs::write(
        dist.join("index.html"),
        "<!DOCTYPE html><title>Jobs</title><div id=\"root\"></div>",
    )
    .expect("write stub index.html");
    fs::write(dist.join("app.js"), "").expect("write stub app.js");
    fs::write(dist.join("style.css"), "").expect("write stub style.css");
}
