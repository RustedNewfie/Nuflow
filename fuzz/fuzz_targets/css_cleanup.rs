#![no_main]
//! Fuzz CSS comment stripping, font/layout cleanup, and unused CSS pruning.
use libfuzzer_sys::fuzz_target;
use nuflow_epub_optimizer::{
    drop_unsupported_layout, remove_embedded_fonts, remove_unused_css, strip_css_comments,
    types::Entry,
};

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = strip_css_comments(text);
        let mut entries: Vec<Entry> = vec![
            (
                "OEBPS/style.css".to_owned(),
                text.as_bytes().to_vec(),
                false,
            ),
            (
                "OEBPS/ch1.xhtml".to_owned(),
                format!("<html><head><link rel=\"stylesheet\" href=\"style.css\"/><style>{text}</style></head><body><p class=\"a\">x</p></body></html>").into_bytes(),
                false,
            ),
        ];
        let _ = remove_embedded_fonts(&mut entries);
        let _ = drop_unsupported_layout(&mut entries);
        let _ = remove_unused_css(&mut entries);
    }
});
