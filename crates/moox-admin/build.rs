use std::{fs, path::Path};

fn main() {
    println!("cargo::rerun-if-changed=admin/dist");
    let dist = Path::new("admin/dist");
    if dist.is_dir() {
        return;
    }
    fs::create_dir_all(dist).expect("create admin/dist");
    fs::write(dist.join("app.js"), "").expect("write stub app.js");
    fs::write(dist.join("style.css"), "").expect("write stub style.css");
    fs::write(dist.join("variables.css"), "").expect("write stub variables.css");
    fs::write(dist.join("react.js"), "").expect("write stub react.js");
    fs::write(dist.join("jsx-runtime.js"), "").expect("write stub jsx-runtime.js");
    fs::write(dist.join("react-dom.js"), "").expect("write stub react-dom.js");
    fs::write(dist.join("react-dom-client.js"), "").expect("write stub react-dom-client.js");
}
