use moox_components::{
    COMPONENTS, Side, VARIABLES_CSS, component, contract, preview_cell, preview_cells,
    scan_packages, theme_css,
};
use std::path::Path;

#[test]
fn first_set_covers_admin_and_web() {
    assert!(component("button").is_some());
    assert!(component("input").is_some());
    assert!(component("card").is_some());
    assert_eq!(COMPONENTS.len(), 13);
    assert!(contract().optional);
    assert!(VARIABLES_CSS.contains("--primary"));
    assert!(VARIABLES_CSS.contains("--success"));
    assert!(VARIABLES_CSS.contains("--warning"));
    assert!(VARIABLES_CSS.contains("--spacing"));
    assert!(VARIABLES_CSS.contains("IBM Plex Sans"));
    assert!(theme_css(Some("#ff00aa")).contains("--primary-foreground"));
}

#[test]
fn preview_cells_cover_shared_and_admin_only_components() {
    let cells = preview_cells();
    assert!(preview_cell("button", "outline", "focus", Side::Web).is_some());
    assert!(preview_cell("card", "sm", "default", Side::Admin).is_some());
    assert!(preview_cell("dialog", "default", "default", Side::Admin).is_some());
    assert!(preview_cell("dialog", "default", "default", Side::Web).is_none());
    assert!(
        cells
            .iter()
            .any(|cell| cell.name == "button" && cell.state == "disabled")
    );
}

#[test]
fn scan_reports_foreign_button_copies() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let findings = scan_packages(&root).expect("scan packages");
    assert!(
        findings
            .iter()
            .all(|finding| finding.package != "moox-admin" && finding.package != "moox-web")
    );
}
