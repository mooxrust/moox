use crate::catalog::{COMPONENTS, Component, Side};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct PreviewCell {
    pub name: &'static str,
    pub variant: &'static str,
    pub state: &'static str,
    pub side: Side,
}

pub const THEMES: &[&str] = &["light", "dark"];

const INTERACTIVE: &[&str] = &["button", "input", "select", "checkbox"];
const STATES: &[&str] = &["default", "disabled", "focus"];

pub fn preview_cells() -> Vec<PreviewCell> {
    let mut cells = Vec::new();
    for component in COMPONENTS {
        for variant in component.variants {
            for state in states_for(component) {
                cells.push(PreviewCell {
                    name: component.name,
                    variant,
                    state,
                    side: component.side,
                });
            }
        }
    }
    cells
}

pub fn preview_cell(name: &str, variant: &str, state: &str, side: Side) -> Option<PreviewCell> {
    preview_cells().into_iter().find(|cell| {
        cell.name == name
            && cell.variant == variant
            && cell.state == state
            && side_matches(cell.side, side)
    })
}

pub fn cell_id(cell: &PreviewCell, theme: &str) -> String {
    format!("{}-{}-{}-{theme}", cell.name, cell.variant, cell.state)
}

pub fn side_name(side: Side) -> &'static str {
    match side {
        Side::Admin => "admin",
        Side::Web => "web",
        Side::Both => "both",
    }
}

fn states_for(component: &Component) -> &'static [&'static str] {
    if INTERACTIVE.contains(&component.name) {
        STATES
    } else {
        &STATES[..1]
    }
}

fn side_matches(defined: Side, requested: Side) -> bool {
    matches!(
        (defined, requested),
        (Side::Both, Side::Admin | Side::Web | Side::Both)
            | (Side::Admin, Side::Admin)
            | (Side::Web, Side::Web)
    )
}
