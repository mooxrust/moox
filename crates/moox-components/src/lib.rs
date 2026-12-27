mod catalog;
mod check;
mod contract;
mod preview;
mod theme;

pub use catalog::{COMPONENTS, Component, Side, component};
pub use check::{Finding, scan_packages};
pub use contract::{CONTRACT, Contract, contract};
pub use preview::{PreviewCell, THEMES, cell_id, preview_cell, preview_cells, side_name};
pub use theme::{
    encode_query, live_variables_css, relative_vendor_asset, safe_color, theme_css,
    variables_css_for,
};

pub const VARIABLES_CSS: &str = include_str!("../assets/variables.css");
pub const FONT_REGULAR: &[u8] = include_bytes!("../assets/fonts/ibm-plex-sans-400.woff2");
pub const FONT_MEDIUM: &[u8] = include_bytes!("../assets/fonts/ibm-plex-sans-500.woff2");
