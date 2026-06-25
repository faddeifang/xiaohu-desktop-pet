use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader, Cursor};
use std::path::Path;

#[derive(Debug)]
pub struct RgbaImage {
    pub width: u32,
    pub height: u32,
    pub pixels: Vec<u8>,
}

#[derive(Debug)]
pub enum PngDecodeError {
    Io(std::io::Error),
    Decode(png::DecodingError),
    ImageTooLarge,
    UnsupportedOutput {
        color_type: png::ColorType,
        bit_depth: png::BitDepth,
    },
    InvalidBufferLength,
}

impl fmt::Display for PngDecodeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io(error) => write!(formatter, "{error}"),
            Self::Decode(error) => write!(formatter, "{error}"),
            Self::ImageTooLarge => formatter.write_str("PNG dimensions are too large"),
            Self::UnsupportedOutput {
                color_type,
                bit_depth,
            } => write!(
                formatter,
                "unsupported PNG decoder output: {color_type:?} {bit_depth:?}"
            ),
            Self::InvalidBufferLength => {
                formatter.write_str("PNG decoder returned an invalid buffer length")
            }
        }
    }
}

impl std::error::Error for PngDecodeError {}

impl From<std::io::Error> for PngDecodeError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<png::DecodingError> for PngDecodeError {
    fn from(error: png::DecodingError) -> Self {
        Self::Decode(error)
    }
}

pub fn decode_file(path: &Path) -> Result<RgbaImage, PngDecodeError> {
    let file = File::open(path)?;
    decode_reader(BufReader::new(file))
}

pub fn decode_memory(bytes: &[u8]) -> Result<RgbaImage, PngDecodeError> {
    decode_reader(Cursor::new(bytes))
}

fn decode_reader<R: BufRead>(reader: R) -> Result<RgbaImage, PngDecodeError> {
    let mut decoder = png::Decoder::new(reader);
    decoder.set_ignore_text_chunk(true);
    decoder.set_transformations(png::Transformations::ALPHA | png::Transformations::STRIP_16);

    let mut reader = decoder.read_info()?;
    let output_buffer_size = reader
        .output_buffer_size()
        .ok_or(PngDecodeError::ImageTooLarge)?;
    let mut decoded = vec![0_u8; output_buffer_size];
    let output = reader.next_frame(&mut decoded)?;
    decoded.truncate(output.buffer_size());

    let pixel_count = (output.width as usize)
        .checked_mul(output.height as usize)
        .ok_or(PngDecodeError::ImageTooLarge)?;
    let rgba_len = pixel_count
        .checked_mul(4)
        .ok_or(PngDecodeError::ImageTooLarge)?;

    let pixels = match (output.color_type, output.bit_depth) {
        (png::ColorType::Rgba, png::BitDepth::Eight) => {
            if decoded.len() != rgba_len {
                return Err(PngDecodeError::InvalidBufferLength);
            }
            decoded
        }
        (png::ColorType::GrayscaleAlpha, png::BitDepth::Eight) => {
            if decoded.len() != pixel_count.saturating_mul(2) {
                return Err(PngDecodeError::InvalidBufferLength);
            }
            let mut rgba = Vec::with_capacity(rgba_len);
            for pixel in decoded.chunks_exact(2) {
                rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]);
            }
            rgba
        }
        (color_type, bit_depth) => {
            return Err(PngDecodeError::UnsupportedOutput {
                color_type,
                bit_depth,
            });
        }
    };

    Ok(RgbaImage {
        width: output.width,
        height: output.height,
        pixels,
    })
}
