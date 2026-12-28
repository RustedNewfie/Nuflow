//! CSS cleanup: embedded-font removal, unsupported-layout stripping, and
//! fail-closed removal of unreferenced stylesheets / unused rules.

mod fonts;
mod layout;
mod scanner;
mod shared;
mod unused;

pub use fonts::{is_font_file, remove_embedded_fonts};
pub use layout::{drop_unsupported_layout, strip_unsupported_layout_css};
pub(crate) use scanner::{
    is_css_ident_char, skip_css_comment, skip_quoted_string, strip_css_comments,
};
pub use shared::is_css_file;
pub(crate) use shared::{
    decode_xml_entities_basic, find_pi_end, is_dynamic_script_ext, skip_markup_ignored,
    skip_markup_ignored_or_pi, transform_style_blocks,
};
pub(crate) use unused::has_dynamic_script;
pub use unused::remove_unused_css;
