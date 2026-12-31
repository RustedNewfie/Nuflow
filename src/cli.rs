//! Minimal headless CLI (NF2-01): batch-optimize EPUBs without the GUI.
//!
//! ```text
//! nuflow-epub-optimizer optimize --output <dir> [--format jpeg|webp|png]
//!     [--quality 1..100] [--lossless] [--no-suffix] <book.epub>...
//! nuflow-epub-optimizer --help | --version
//! ```
//! Exit code 0 when every book succeeded, 1 on any failure, 2 on usage error.
//! Originals are never modified and existing outputs are never overwritten
//! (same pipeline guarantees as the GUI).

use crate::{
    pipeline,
    types::{OutputFormat, Settings},
};
use std::path::PathBuf;

pub const USAGE: &str = "Nuflow - EPUB Optimizer\n\nUSAGE:\n    nuflow-epub-optimizer optimize --output <dir> [OPTIONS] <book.epub>...\n    nuflow-epub-optimizer --help\n    nuflow-epub-optimizer --version\n\nOPTIONS:\n    --output <dir>     Output directory (required, must exist)\n    --format <fmt>     jpeg (default), webp or png\n    --quality <1-100>  Lossy quality (default 80)\n    --lossless         Lossless WebP/PNG encoding\n    --no-suffix        Do not append _jpeg/_webp/_png to output names\n\nWith no arguments the GUI starts (gui feature). EPUB paths as plain\narguments also start the GUI with those books queued (Open With).";

/// True when argv asks for the CLI instead of the GUI.
pub fn wants_cli(args: &[String]) -> bool {
    matches!(
        args.first().map(String::as_str),
        Some("optimize" | "--help" | "-h" | "help" | "--version" | "-V" | "version")
    )
}

#[derive(Debug)]
pub struct CliOptions {
    pub output_dir: PathBuf,
    pub settings: Settings,
    pub files: Vec<PathBuf>,
}

pub fn parse_optimize(args: &[String]) -> Result<CliOptions, String> {
    let mut settings = Settings::default();
    let mut output_dir: Option<PathBuf> = None;
    let mut files = Vec::new();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let mut value = |name: &str| -> Result<String, String> {
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{name} requires a value"))
        };
        match arg.as_str() {
            "--output" | "-o" => output_dir = Some(PathBuf::from(value("--output")?)),
            "--format" => {
                settings.format = match value("--format")?.to_ascii_lowercase().as_str() {
                    "jpeg" | "jpg" => OutputFormat::Jpeg,
                    "webp" => OutputFormat::Webp,
                    "png" => OutputFormat::Png,
                    other => return Err(format!("unknown --format '{other}' (jpeg|webp|png)")),
                };
            }
            "--quality" => {
                let raw = value("--quality")?;
                settings.quality = raw
                    .parse::<f32>()
                    .map_err(|_| format!("--quality must be a number, got '{raw}'"))?;
            }
            "--lossless" => settings.lossless = true,
            "--no-suffix" => settings.append_format_suffix = false,
            "--" => {
                files.extend(args[i + 1..].iter().map(PathBuf::from));
                break;
            }
            other if other.starts_with('-') => return Err(format!("unknown option '{other}'")),
            other => files.push(PathBuf::from(other)),
        }
        i += 1;
    }
    let output_dir = output_dir.ok_or("--output <dir> is required")?;
    if files.is_empty() {
        return Err("no EPUB files given".into());
    }
    settings.validate().map_err(|e| format!("{e:#}"))?;
    Ok(CliOptions {
        output_dir,
        settings,
        files,
    })
}

/// Run the CLI; returns the process exit code.
pub fn run(args: &[String]) -> i32 {
    match args.first().map(String::as_str) {
        Some("--help" | "-h" | "help") => {
            println!("{USAGE}");
            0
        }
        Some("--version" | "-V" | "version") => {
            println!("nuflow-epub-optimizer {}", env!("CARGO_PKG_VERSION"));
            0
        }
        Some("optimize") => match parse_optimize(&args[1..]) {
            Ok(opts) => {
                let mut failed = 0usize;
                for file in &opts.files {
                    match pipeline::process(file, opts.settings, &opts.output_dir) {
                        Ok((out, stats)) => {
                            println!(
                                "OK {} -> {} ({} images)",
                                file.display(),
                                out.display(),
                                stats.images
                            );
                        }
                        Err(e) => {
                            failed += 1;
                            eprintln!("FAILED {}: {e:#}", file.display());
                        }
                    }
                }
                if failed == 0 {
                    0
                } else {
                    eprintln!("{failed} of {} book(s) failed", opts.files.len());
                    1
                }
            }
            Err(msg) => {
                eprintln!("error: {msg}\n\n{USAGE}");
                2
            }
        },
        _ => {
            eprintln!("{USAGE}");
            2
        }
    }
}
