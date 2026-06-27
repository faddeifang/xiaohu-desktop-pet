use std::fmt;
use std::fs::File;
use std::io::{BufRead, BufReader, Cursor, Seek};
use std::path::Path;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Rgba<T>(pub [T; 4]);

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct RgbaImage {
    width: u32,
    height: u32,
    pixels: Vec<u8>,
}

impl RgbaImage {
    pub fn from_pixel(width: u32, height: u32, pixel: Rgba<u8>) -> Self {
        let pixel_count = (width as usize)
            .checked_mul(height as usize)
            .expect("image dimensions are too large");
        let rgba_len = pixel_count
            .checked_mul(4)
            .expect("image dimensions are too large");
        let mut pixels = Vec::with_capacity(rgba_len);
        for _ in 0..pixel_count {
            pixels.extend_from_slice(&pixel.0);
        }
        Self {
            width,
            height,
            pixels,
        }
    }

    pub fn width(&self) -> u32 {
        self.width
    }

    pub fn height(&self) -> u32 {
        self.height
    }

    pub fn as_raw(&self) -> &[u8] {
        &self.pixels
    }

    pub fn as_raw_mut(&mut self) -> &mut [u8] {
        &mut self.pixels
    }

    pub fn into_raw(self) -> Vec<u8> {
        self.pixels
    }

    pub fn get_pixel(&self, x: u32, y: u32) -> Rgba<u8> {
        let index = self.pixel_offset(x, y);
        Rgba([
            self.pixels[index],
            self.pixels[index + 1],
            self.pixels[index + 2],
            self.pixels[index + 3],
        ])
    }

    pub fn put_pixel(&mut self, x: u32, y: u32, pixel: Rgba<u8>) {
        let index = self.pixel_offset(x, y);
        self.pixels[index..index + 4].copy_from_slice(&pixel.0);
    }

    fn pixel_offset(&self, x: u32, y: u32) -> usize {
        assert!(x < self.width && y < self.height, "pixel coordinates out of bounds");
        ((y as usize) * (self.width as usize) + x as usize) * 4
    }
}

#[derive(Debug)]
pub struct DynamicImage {
    rgba: RgbaImage,
}

impl DynamicImage {
    pub fn to_rgba8(self) -> RgbaImage {
        self.rgba
    }
}

#[derive(Debug)]
pub enum ImageError {
    Io(std::io::Error),
    Decode(png::DecodingError),
    ImageTooLarge,
    UnsupportedOutput {
        color_type: png::ColorType,
        bit_depth: png::BitDepth,
    },
    InvalidBufferLength,
}

impl fmt::Display for ImageError {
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

impl std::error::Error for ImageError {}

impl From<std::io::Error> for ImageError {
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

impl From<png::DecodingError> for ImageError {
    fn from(error: png::DecodingError) -> Self {
        Self::Decode(error)
    }
}

pub fn open(path: impl AsRef<Path>) -> Result<DynamicImage, ImageError> {
    let file = File::open(path)?;
    decode(BufReader::new(file))
}

pub fn load_from_memory(bytes: &[u8]) -> Result<DynamicImage, ImageError> {
    decode(Cursor::new(bytes))
}

fn decode<R: BufRead + Seek>(reader: R) -> Result<DynamicImage, ImageError> {
    let mut decoder = png::Decoder::new(reader);
    decoder.set_ignore_text_chunk(true);
    decoder.set_transformations(png::Transformations::ALPHA | png::Transformations::STRIP_16);

    let mut reader = decoder.read_info()?;
    let output_buffer_size = reader
        .output_buffer_size()
        .ok_or(ImageError::ImageTooLarge)?;
    let mut decoded = vec![0_u8; output_buffer_size];
    let output = reader.next_frame(&mut decoded)?;
    decoded.truncate(output.buffer_size());

    let pixel_count = (output.width as usize)
        .checked_mul(output.height as usize)
        .ok_or(ImageError::ImageTooLarge)?;
    let rgba_len = pixel_count
        .checked_mul(4)
        .ok_or(ImageError::ImageTooLarge)?;

    let pixels = match (output.color_type, output.bit_depth) {
        (png::ColorType::Rgba, png::BitDepth::Eight) => {
            if decoded.len() != rgba_len {
                return Err(ImageError::InvalidBufferLength);
            }
            decoded
        }
        (png::ColorType::GrayscaleAlpha, png::BitDepth::Eight) => {
            let grayscale_len = pixel_count
                .checked_mul(2)
                .ok_or(ImageError::ImageTooLarge)?;
            if decoded.len() != grayscale_len {
                return Err(ImageError::InvalidBufferLength);
            }
            let mut rgba = Vec::with_capacity(rgba_len);
            for pixel in decoded.chunks_exact(2) {
                rgba.extend_from_slice(&[pixel[0], pixel[0], pixel[0], pixel[1]]);
            }
            rgba
        }
        (color_type, bit_depth) => {
            return Err(ImageError::UnsupportedOutput {
                color_type,
                bit_depth,
            });
        }
    };

    Ok(DynamicImage {
        rgba: RgbaImage {
            width: output.width,
            height: output.height,
            pixels,
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn encode_png(color_type: png::ColorType, width: u32, height: u32, pixels: &[u8]) -> Vec<u8> {
        let mut encoded = Vec::new();
        {
            let mut encoder = png::Encoder::new(&mut encoded, width, height);
            encoder.set_color(color_type);
            encoder.set_depth(png::BitDepth::Eight);
            let mut writer = encoder.write_header().expect("header should encode");
            writer
                .write_image_data(pixels)
                .expect("pixels should encode");
        }
        encoded
    }

    #[test]
    fn decodes_rgba_png_without_changing_pixels() {
        let expected = [255, 128, 32, 255, 40, 50, 60, 128];
        let encoded = encode_png(png::ColorType::Rgba, 2, 1, &expected);

        let decoded = load_from_memory(&encoded)
            .expect("PNG should decode")
            .to_rgba8();
        assert_eq!(decoded.width(), 2);
        assert_eq!(decoded.height(), 1);
        assert_eq!(decoded.as_raw(), &expected);
    }

    #[test]
    fn expands_grayscale_png_to_opaque_rgba() {
        let encoded = encode_png(png::ColorType::Grayscale, 2, 1, &[25, 220]);
        let decoded = load_from_memory(&encoded)
            .expect("grayscale PNG should decode")
            .to_rgba8();
        assert_eq!(decoded.as_raw(), &[25, 25, 25, 255, 220, 220, 220, 255]);
    }

    #[test]
    fn rejects_invalid_data() {
        assert!(load_from_memory(b"not-a-png").is_err());
    }
}
