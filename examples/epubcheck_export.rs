//! Converts a sample EPUB across WebP, JPEG, and PNG formats so CI can run
//! EPUBCheck against Nuflow's actual output (R2-09), not only the raw fixture.
use nuflow_epub_optimizer::{
    pipeline::process,
    types::{OutputFormat, Settings},
};
use std::path::Path;

fn main() -> anyhow::Result<()> {
    let mut args = std::env::args().skip(1);
    let input = args
        .next()
        .unwrap_or_else(|| "tests/corpus/pl/pan-tadeusz.epub".to_string());
    let out_dir = args
        .next()
        .unwrap_or_else(|| "target/epubcheck-out".to_string());
    let out_path = Path::new(&out_dir);
    std::fs::create_dir_all(out_path)?;

    for format in [OutputFormat::Jpeg, OutputFormat::Webp, OutputFormat::Png] {
        let settings = Settings {
            format,
            ..Settings::default()
        };
        let (output, _stats) = process(Path::new(&input), settings, out_path)?;
        println!("{}", output.display());
    }

    let input_path = Path::new(&input);
    let stem = input_path
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| "book".to_string());
    let full_opts_settings = Settings {
        format: OutputFormat::Webp,
        drop_layout: true,
        remove_unused_css: true,
        repair: true,
        clean: true,
        duplicates: true,
        unused: true,
        grayscale: true,
        strip_alt: true,
        append_format_suffix: false,
        ..Settings::default()
    };
    let full_opts_dir = out_path.join("full-opts");
    std::fs::create_dir_all(&full_opts_dir)?;
    let (full_out, _stats) = process(input_path, full_opts_settings, &full_opts_dir)?;
    let full_named = out_path.join(format!("{stem}_full_opts.epub"));
    std::fs::rename(&full_out, &full_named)?;
    if let Err(err) = std::fs::remove_dir(&full_opts_dir) {
        eprintln!(
            "Warning: could not remove {}: {err}",
            full_opts_dir.display()
        );
    }
    println!("{}", full_named.display());
    Ok(())
}
