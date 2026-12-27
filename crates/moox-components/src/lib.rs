mod catalog;
mod check;
mod contract;
mod preview;

pub use catalog::{COMPONENTS, Component, Side, component};
pub use check::{Finding, scan_packages};
pub use contract::{CONTRACT, Contract, contract};
pub use preview::{PreviewCell, THEMES, cell_id, preview_cell, preview_cells, side_name};

pub const VARIABLES_CSS: &str = include_str!("../assets/variables.css");
