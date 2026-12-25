#![no_main]
//! Fuzz image trait detection and bounded decoding across all supported extensions.
use libfuzzer_sys::fuzz_target;
use nuflow_epub_optimizer::{decode_image_bounded, detect_image_traits};

fuzz_target!(|data: &[u8]| {
    for name in [
        "img.jpg", "img.png", "img.gif", "img.webp", "img.tif", "img.bmp",
    ] {
        let _ = detect_image_traits(name, data);
    }
    let _ = decode_image_bounded(data);
});
