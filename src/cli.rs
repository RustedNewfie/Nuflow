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
    errors::{error_code, ErrorCode},
    pipeline,
    types::{
        collision_key, CancelToken, OutputFormat, Settings, DEFAULT_MAX_HEIGHT, DEFAULT_MAX_WIDTH,
    },
};
use std::{collections::HashSet, path::PathBuf};

pub const USAGE: &str = "Nuflow - EPUB Optimizer\n\nUSAGE:\n    nuflow-epub-optimizer optimize --output <dir> [OPTIONS] <book.epub>...\n    nuflow-epub-optimizer --help\n    nuflow-epub-optimizer --version\n\nOPTIONS:\n    --output <dir>       Output directory (required, must exist)\n    --format <fmt>       jpeg (default), webp or png\n    --quality <1-100>    Lossy quality (default 80)\n    --lossless           Lossless WebP/PNG encoding\n    --max-width <px>     Maximum image width (default 800)\n    --max-height <px>    Maximum image height (default 1280)\n    --grayscale          Convert images to 4-level E-Ink grayscale\n    --duplicates         Remove duplicate images\n    --unused             Remove unreferenced images\n    --keep-fonts         Keep embedded font files\n    --drop-layout        Drop fixed/flex/grid layout CSS\n    --remove-unused-css  Remove unused CSS rules & stylesheets\n    --repair             Repair broken HTML entities\n    --clean              Clean invisible characters, soft hyphens, ligatures & spaces\n    --strip-alt          Strip all image alt attributes\n    --no-suffix          Do not append _jpeg/_webp/_png to output names\n\nWith no arguments the GUI starts (gui feature). EPUB paths as plain\narguments also start the GUI with those books queued (Open With).";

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
        let (opt_name, inline_val) = match arg.split_once('=') {
            Some((name, val)) if name.starts_with('-') => (name, Some(val)),
            _ => (arg.as_str(), None),
        };
        let mut value = |name: &str| -> Result<String, String> {
            if let Some(v) = inline_val {
                return Ok(v.to_owned());
            }
            i += 1;
            args.get(i)
                .cloned()
                .ok_or_else(|| format!("{name} requires a value"))
        };
        let reject_inline = |name: &str| -> Result<(), String> {
            if inline_val.is_some() {
                Err(format!("{name} does not take a value"))
            } else {
                Ok(())
            }
        };
        match opt_name {
            "--output" | "-o" => {
                let raw = value("--output")?;
                if raw.is_empty() {
                    return Err("--output requires a non-empty directory path".into());
                }
                if inline_val.is_none() && raw.starts_with("--") {
                    return Err(format!(
                        "--output requires a directory path, got flag '{raw}'"
                    ));
                }
                output_dir = Some(PathBuf::from(raw));
            }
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
            "--max-width" => {
                let raw = value("--max-width")?;
                let w = raw
                    .parse::<u32>()
                    .map_err(|_| format!("--max-width must be an integer, got '{raw}'"))?;
                let h = settings
                    .limits
                    .map(|(_, h)| h)
                    .unwrap_or(DEFAULT_MAX_HEIGHT);
                settings.limits = Some((w, h));
            }
            "--max-height" => {
                let raw = value("--max-height")?;
                let h = raw
                    .parse::<u32>()
                    .map_err(|_| format!("--max-height must be an integer, got '{raw}'"))?;
                let w = settings.limits.map(|(w, _)| w).unwrap_or(DEFAULT_MAX_WIDTH);
                settings.limits = Some((w, h));
            }
            "--lossless" => {
                reject_inline("--lossless")?;
                settings.lossless = true;
            }
            "--no-suffix" => {
                reject_inline("--no-suffix")?;
                settings.append_format_suffix = false;
            }
            "--grayscale" => {
                reject_inline("--grayscale")?;
                settings.grayscale = true;
            }
            "--duplicates" => {
                reject_inline("--duplicates")?;
                settings.duplicates = true;
            }
            "--unused" => {
                reject_inline("--unused")?;
                settings.unused = true;
            }
            "--keep-fonts" => {
                reject_inline("--keep-fonts")?;
                settings.remove_fonts = false;
            }
            "--drop-layout" => {
                reject_inline("--drop-layout")?;
                settings.drop_layout = true;
            }
            "--remove-unused-css" => {
                reject_inline("--remove-unused-css")?;
                settings.remove_unused_css = true;
            }
            "--repair" => {
                reject_inline("--repair")?;
                settings.repair = true;
            }
            "--clean" => {
                reject_inline("--clean")?;
                settings.clean = true;
            }
            "--strip-alt" => {
                reject_inline("--strip-alt")?;
                settings.strip_alt = true;
            }
            "--" if inline_val.is_none() => {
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
                if !opts.output_dir.is_dir() {
                    eprintln!(
                        "FAILED: output folder is not a directory: {}",
                        opts.output_dir.display()
                    );
                    return 1;
                }
                let mut dir_keys: Option<HashSet<String>> =
                    match std::fs::read_dir(&opts.output_dir) {
                        Ok(entries) => {
                            let mut keys = HashSet::new();
                            let mut ok = true;
                            for entry in entries {
                                match entry {
                                    Ok(e) => {
                                        keys.insert(collision_key(
                                            &e.file_name().to_string_lossy(),
                                        ));
                                    }
                                    Err(err) => {
                                        eprintln!(
                                            "WARNING: could not scan output directory {}: {err}",
                                            opts.output_dir.display()
                                        );
                                        ok = false;
                                        break;
                                    }
                                }
                            }
                            ok.then_some(keys)
                        }
                        Err(err) => {
                            eprintln!(
                                "WARNING: could not scan output directory {}: {err}",
                                opts.output_dir.display()
                            );
                            None
                        }
                    };
                let cancel = CancelToken::new();
                let mut failed = 0usize;
                for file in &opts.files {
                    let out_key = collision_key(&pipeline::output_filename(file, opts.settings));
                    match pipeline::process_cancellable_with_dir_keys(
                        file,
                        opts.settings,
                        &opts.output_dir,
                        &cancel,
                        dir_keys.as_mut(),
                    ) {
                        Ok((out, stats)) => {
                            println!(
                                "OK {} -> {} ({} images)",
                                file.display(),
                                out.display(),
                                stats.images
                            );
                            for warning in &stats.warnings {
                                eprintln!("WARNING {}: {warning}", file.display());
                            }
                        }
                        Err(e) => {
                            if error_code(&e) == Some(ErrorCode::OutputExists) {
                                if let Some(keys) = dir_keys.as_mut() {
                                    keys.insert(out_key);
                                }
                            }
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
