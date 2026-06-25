use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ColorType, ImageEncoder, ImageFormat};
use std::env;
use std::error::Error;
use std::fs;
use std::io::{Error as IoError, ErrorKind};
use std::path::{Path, PathBuf};

fn main() {
    if let Err(error) = optimize_embedded_easter_egg_pngs() {
        panic!("failed to prepare embedded easter egg PNGs: {error}");
    }
}

fn optimize_embedded_easter_egg_pngs() -> Result<(), Box<dyn Error>> {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR")?);
    let source_dir = manifest_dir.join("assets").join("eggs");
    let output_dir = PathBuf::from(env::var("OUT_DIR")?).join("eggs");

    println!("cargo:rerun-if-changed={}", source_dir.display());
    fs::create_dir_all(&output_dir)?;

    let mut entries = fs::read_dir(&source_dir)?.collect::<Result<Vec<_>, _>>()?;
    entries.sort_by_key(|entry| entry.file_name());

    for entry in entries {
        let source = entry.path();
        if !source.is_file() || !has_png_extension(&source) {
            continue;
        }

        println!("cargo:rerun-if-changed={}", source.display());
        let destination = output_dir.join(entry.file_name());
        optimize_png(&source, &destination)?;
    }

    Ok(())
}

fn has_png_extension(path: &Path) -> bool {
    path.extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("png"))
}

fn optimize_png(source: &Path, destination: &Path) -> Result<(), Box<dyn Error>> {
    let original = fs::read(source)?;
    let decoded = image::load_from_memory_with_format(&original, ImageFormat::Png)?.to_rgba8();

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
    )?;

    let verified = image::load_from_memory_with_format(&optimized, ImageFormat::Png)?.to_rgba8();
    if decoded.dimensions() != verified.dimensions() || decoded.as_raw() != verified.as_raw() {
        return Err(IoError::new(
            ErrorKind::InvalidData,
            format!(
                "lossless PNG verification failed for {}",
                source.display()
            ),
        )
        .into());
    }

    if optimized.len() < original.len() {
        fs::write(destination, optimized)?;
    } else {
        fs::write(destination, original)?;
    }

    Ok(())
}
