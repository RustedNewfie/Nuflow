#![no_main]
//! Fuzz HTML cleanup transforms: must never panic on arbitrary markup.
use libfuzzer_sys::fuzz_target;
use nuflow_epub_optimizer::{clean_img_alt, strip_img_alt, transform_html, types::Settings};

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = clean_img_alt(text, false);
        let _ = clean_img_alt(text, true);
        let _ = strip_img_alt(text);
        let _ = transform_html(text, Settings::default());
    }
});
