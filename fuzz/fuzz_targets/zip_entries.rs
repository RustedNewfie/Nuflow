#![no_main]
//! Fuzz the EPUB pipeline entry point with arbitrary bytes as a .epub file:
//! ZIP parsing, caps, preflight and validation must never panic.
use libfuzzer_sys::fuzz_target;
use nuflow_epub_optimizer::{pipeline::process, types::Settings};
use std::{cell::RefCell, fs, io::Write, path::PathBuf};

thread_local! {
    static WORK_DIRS: RefCell<(PathBuf, PathBuf)> = RefCell::new({
        let dir = std::env::temp_dir().join(format!("nuflow-fuzz-zip-{}", std::process::id()));
        let out = dir.join("out");
        let _ = fs::create_dir_all(&out);
        (dir.join("fuzz.epub"), out)
    });
}

fuzz_target!(|data: &[u8]| {
    WORK_DIRS.with(|cell| {
        let borrowed = cell.borrow();
        let (input, out) = &*borrowed;
        if let Ok(entries) = fs::read_dir(out) {
            for entry in entries.flatten() {
                let _ = fs::remove_file(entry.path());
            }
        }
        if let Ok(mut f) = fs::File::create(input) {
            let _ = f.write_all(data);
        }
        let _ = process(input, Settings::default(), out);
        let _ = fs::remove_file(input);
        if let Ok(entries) = fs::read_dir(out) {
            for entry in entries.flatten() {
                let _ = fs::remove_file(entry.path());
            }
        }
    });
});
