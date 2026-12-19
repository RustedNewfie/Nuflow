//! CSS cleanup: embedded-font removal, unsupported-layout stripping, and
//! fail-closed removal of unreferenced stylesheets / unused rules.

mod fonts;
mod layout;
mod shared;
mod unused;

pub use fonts::{is_font_file, remove_embedded_fonts};
pub use layout::{drop_unsupported_layout, strip_unsupported_layout_css};
pub use shared::is_css_file;
pub use unused::{remove_unused_css, UnusedCssStats};
