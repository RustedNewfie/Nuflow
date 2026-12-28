pub mod app;
pub(crate) mod css_cleanup;
pub mod errors;
pub(crate) mod html_cleanup;
pub mod i18n;
pub(crate) mod imaging;
#[cfg(target_os = "macos")]
pub mod macos_open;
pub(crate) mod menu;
pub mod pipeline;
pub(crate) mod resources;
pub mod types;

// Curated public API re-exports (NF-14): internal modules are pub(crate);
// only the items below are part of the supported surface.
pub use css_cleanup::{
    drop_unsupported_layout, is_css_file, is_font_file, remove_embedded_fonts, remove_unused_css,
    strip_css_comments, strip_unsupported_layout_css,
};
pub use html_cleanup::{clean_img_alt, is_html_file, strip_img_alt, transform_html};
pub use imaging::{
    apply_eink_grayscale, convert_entries, convert_entries_cancellable, decode_image_bounded,
    detect_image_traits, encode_image, ensure_image_format_matches_extension, is_convertible_image,
    read_jpeg_exif_orientation, ImageTraits, MAX_IMAGE_HEIGHT, MAX_IMAGE_WIDTH,
};
pub use resources::{
    is_os_artifact, optimize, reconcile_manifest, relative, remove_opf_items, remove_os_artifacts,
    resolve, rewrite,
};
