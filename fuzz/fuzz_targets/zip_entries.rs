#![no_main]
//! Fuzz the EPUB pipeline entry point with arbitrary bytes as a .epub file:
//! ZIP parsing, caps, preflight and validation must never panic.
use libfuzzer_sys::fuzz_target;
use nuflow_epub_optimizer::{pipeline::process, types::Settings};
use std::io::Write;

fuzz_target!(|data: &[u8]| {
    let dir = std::env::temp_dir().join(format!("nuflow-fuzz-{}", std::process::id()));
    struct Cleanup(std::path::PathBuf);
    impl Drop for Cleanup {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }
    let _cleanup = Cleanup(dir.clone());
    let _ = std::fs::create_dir_all(&dir);
    let input = dir.join("fuzz.epub");
    if let Ok(mut f) = std::fs::File::create(&input) {
        let _ = f.write_all(data);
    }
    let out = dir.join("out");
    let _ = std::fs::create_dir_all(&out);
    let _ = process(&input, Settings::default(), &out);
});
