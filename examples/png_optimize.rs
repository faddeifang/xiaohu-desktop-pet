use anyhow::{bail, Context, Result};
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ColorType, ImageEncoder, ImageFormat};
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Default)]
struct OptimizationStats {
    files_seen: usize,
    files_rewritten: usize,
    original_bytes: u64,
    optimized_bytes: u64,
}

fn main() -> Result<()> {
    let root = env::args_os()
        .nth(1)
        .map(PathBuf::from)
        .context("usage: cargo run --release --example png_optimize -- <directory>")?;

    if !root.is_dir() {
        bail!("PNG optimization root is not a directory: {}", root.display());
    }

    let mut paths = Vec::new();
    collect_pngs(&root, &mut paths)?;
    paths.sort();

    let mut stats = OptimizationStats::default();
    for path in paths {
        optimize_png_in_place(&path, &mut stats)?;
    }

    let saved = stats.original_bytes.saturating_sub(stats.optimized_bytes);
    println!(
        "Lossless PNG optimization verified: files={}, rewritten={}, before={:.2} MiB, after={:.2} MiB, saved={:.2} MiB",
        stats.files_seen,
        stats.files_rewritten,
        stats.original_bytes as f64 / 1_048_576.0,
        stats.optimized_bytes as f64 / 1_048_576.0,
        saved as f64 / 1_048_576.0,
    );

    Ok(())
}

fn collect_pngs(directory: &Path, paths: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(directory)
        .with_context(|| format!("failed to read directory {}", directory.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        if path.is_dir() {
            collect_pngs(&path, paths)?;
        } else if has_png_extension(&path) {
            paths.push(path);
        }
    }
    Ok(())
}

fn has_png_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
}

fn optimize_png_in_place(path: &Path, stats: &mut OptimizationStats) -> Result<()> {
    let original = fs::read(path)
        .with_context(|| format!("failed to read PNG {}", path.display()))?;
    let decoded = image::load_from_memory_with_format(&original, ImageFormat::Png)
        .with_context(|| format!("failed to decode PNG {}", path.display()))?
        .to_rgba8();

    let mut optimized = Vec::new();
    PngEncoder::new_with_quality(
        &mut optimized,
        CompressionType::Best,
        FilterType::Adaptive,
    )
    .write_image(
        decoded.as_raw(),
        decoded.width(),
        decoded.height(),
        ColorType::Rgba8.into(),
    )
    .with_context(|| format!("failed to encode PNG {}", path.display()))?;

    let verified = image::load_from_memory_with_format(&optimized, ImageFormat::Png)
        .with_context(|| format!("failed to verify PNG {}", path.display()))?
        .to_rgba8();
    if decoded.dimensions() != verified.dimensions() || decoded.as_raw() != verified.as_raw() {
        bail!("lossless pixel verification failed for {}", path.display());
    }

    stats.files_seen += 1;
    stats.original_bytes += original.len() as u64;

    if optimized.len() < original.len() {
        fs::write(path, &optimized)
            .with_context(|| format!("failed to replace PNG {}", path.display()))?;
        stats.files_rewritten += 1;
        stats.optimized_bytes += optimized.len() as u64;
    } else {
        stats.optimized_bytes += original.len() as u64;
    }

    Ok(())
}
