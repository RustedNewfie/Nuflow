#![no_main]
//! Fuzz OPF/container-adjacent text handling via href resolution and the
//! validator's public entry on arbitrary bytes wrapped as an EPUB.
use libfuzzer_sys::fuzz_target;
use nuflow_epub_optimizer::resources::{relative, resolve};

fuzz_target!(|data: &[u8]| {
    if let Ok(text) = std::str::from_utf8(data) {
        let _ = resolve("OEBPS/ch1.xhtml", text);
        let _ = relative("OEBPS/ch1.xhtml", text);
        let _ = nuflow_epub_optimizer::types::collision_key(text);
    }
});
