#![cfg_attr(
    all(not(debug_assertions), feature = "gui"),
    windows_subsystem = "windows"
)]

fn main() -> std::process::ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    // NF2-01: headless CLI (optimize/--help/--version) in every build.
    if nuflow_epub_optimizer::cli::wants_cli(&args) {
        return std::process::ExitCode::from(nuflow_epub_optimizer::cli::run(&args) as u8);
    }
    #[cfg(feature = "gui")]
    {
        // Finder delivers opened EPUBs as an Apple Event, not argv (macOS only).
        #[cfg(target_os = "macos")]
        nuflow_epub_optimizer::macos_open::install();
        match nuflow_epub_optimizer::app::run() {
            Ok(()) => std::process::ExitCode::SUCCESS,
            Err(e) => {
                eprintln!("Nuflow GUI failed: {e}");
                std::process::ExitCode::FAILURE
            }
        }
    }
    #[cfg(not(feature = "gui"))]
    {
        eprintln!(
            "This build has no GUI (built without the default `gui` feature).\n{}",
            nuflow_epub_optimizer::cli::USAGE
        );
        std::process::ExitCode::from(2)
    }
}
