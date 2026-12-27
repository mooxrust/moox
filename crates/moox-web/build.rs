use std::{fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=website/dist");
    let dist = Path::new("website/dist");
    if dist.is_dir() {
        return;
    }
    fs::create_dir_all(dist).expect("create website/dist");
    fs::write(dist.join("app.js"), "").expect("write stub app.js");
    fs::write(dist.join("style.css"), "").expect("write stub style.css");
    fs::write(dist.join("variables.css"), "").expect("write stub variables.css");
}
