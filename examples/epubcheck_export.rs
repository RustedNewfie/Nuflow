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
    Ok(())
}
