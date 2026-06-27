use crate::easter_egg::EasterEggAsset;
use eframe::egui::{self, TextureHandle};
use std::collections::VecDeque;

pub(super) fn load_texture(
    ctx: &egui::Context,
    name: &str,
    asset: EasterEggAsset,
) -> Option<TextureHandle> {
    let image = decode_color_image(asset)?;
    Some(ctx.load_texture(name, image, egui::TextureOptions::LINEAR))
}

fn decode_color_image(asset: EasterEggAsset) -> Option<egui::ColorImage> {
    let mut image = match image::load_from_memory(asset.bytes) {
        Ok(image) => image.to_rgba8(),
        Err(error) => {
            eprintln!(
                "easter-eggs: failed to decode image for id={} path={} error={}",
                asset.id, asset.path, error
            );
            return None;
        }
    };

    remove_baked_checkerboard(&mut image);
    let size = [image.width() as usize, image.height() as usize];
    Some(egui::ColorImage::from_rgba_unmultiplied(
        size,
        image.as_raw(),
    ))
}

fn remove_baked_checkerboard(image: &mut image::RgbaImage) {
    let width = image.width() as usize;
    let height = image.height() as usize;
    if width == 0 || height == 0 {
        return;
    }

    let mut background = vec![false; width * height];
    let mut queue = VecDeque::new();
    let mut push_background = |x: usize, y: usize, queue: &mut VecDeque<(usize, usize)>| {
        let index = y * width + x;
        if !background[index] && is_checkerboard_pixel(image.get_pixel(x as u32, y as u32)) {
            background[index] = true;
            queue.push_back((x, y));
        }
    };

    for x in 0..width {
        push_background(x, 0, &mut queue);
        push_background(x, height - 1, &mut queue);
    }
    for y in 0..height {
        push_background(0, y, &mut queue);
        push_background(width - 1, y, &mut queue);
    }

    while let Some((x, y)) = queue.pop_front() {
        if x > 0 {
            push_background(x - 1, y, &mut queue);
        }
        if x + 1 < width {
            push_background(x + 1, y, &mut queue);
        }
        if y > 0 {
            push_background(x, y - 1, &mut queue);
        }
        if y + 1 < height {
            push_background(x, y + 1, &mut queue);
        }
    }
    drop(push_background);

    for y in 0..height {
        for x in 0..width {
            if background[y * width + x] {
                let mut pixel = image.get_pixel(x as u32, y as u32);
                pixel.0[3] = 0;
                image.put_pixel(x as u32, y as u32, pixel);
            }
        }
    }
}

fn is_checkerboard_pixel(pixel: image::Rgba<u8>) -> bool {
    let [red, green, blue, alpha] = pixel.0;
    if alpha <= 16 {
        return true;
    }

    let max_channel = red.max(green).max(blue);
    let min_channel = red.min(green).min(blue);
    max_channel.saturating_sub(min_channel) <= 14 && min_channel >= 232
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::easter_egg::EASTER_EGG_DEFINITIONS;

    #[test]
    fn decode_accepts_real_embedded_png() {
        let asset = EASTER_EGG_DEFINITIONS[0].colored_asset();
        let image = decode_color_image(asset).expect("embedded easter egg PNG should decode");
        assert!(image.size[0] > 0);
        assert!(image.size[1] > 0);
    }

    #[test]
    fn decode_rejects_invalid_png_bytes_without_panicking() {
        let asset = EasterEggAsset {
            id: "broken",
            path: "assets/eggs/broken.png",
            bytes: b"not-a-png",
        };
        assert!(decode_color_image(asset).is_none());
    }

    #[test]
    fn checkerboard_cleanup_keeps_enclosed_subject_pixels() {
        let mut image = image::RgbaImage::from_pixel(5, 5, image::Rgba([245, 245, 245, 255]));
        image.put_pixel(2, 2, image::Rgba([255, 128, 32, 255]));
        image.put_pixel(2, 1, image::Rgba([92, 48, 25, 255]));
        image.put_pixel(2, 3, image::Rgba([92, 48, 25, 255]));
        image.put_pixel(1, 2, image::Rgba([92, 48, 25, 255]));
        image.put_pixel(3, 2, image::Rgba([92, 48, 25, 255]));

        remove_baked_checkerboard(&mut image);

        assert_eq!(image.get_pixel(0, 0).0[3], 0);
        assert_eq!(image.get_pixel(2, 2).0, [255, 128, 32, 255]);
    }
}
