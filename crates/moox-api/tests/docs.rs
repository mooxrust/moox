use moox_api::docs::{SCRIPT_PATH, VERSION, html, script};
use serde_json::json;

#[test]
fn docs_html_loads_scalar_from_the_same_origin() {
    let page = html(json!({
        "openapi": "3.1.0",
        "info": { "title": "Test", "version": "1" },
        "paths": {}
    }));
    assert!(page.contains(&format!(r#"src="{SCRIPT_PATH}""#)));
    assert!(!page.contains("jsdelivr"));
    assert!(!page.contains("cdn."));
    assert!(!page.contains("https://"));
}

#[test]
fn pinned_scalar_script_is_the_standalone_build() {
    assert_eq!(VERSION, "1.89.0");
    assert_eq!(script().len(), 4_904_677);
    assert!(script().contains("Scalar"));
}
