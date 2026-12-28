#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() -> eframe::Result<()> {
    // Finder delivers opened EPUBs as an Apple Event, not argv (macOS only).
    #[cfg(target_os = "macos")]
    nuflow_epub_optimizer::macos_open::install();
    nuflow_epub_optimizer::app::run()
}
