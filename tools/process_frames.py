#!/usr/bin/env python3
"""Prepare Xiaohu animation frames for smooth high-DPI rendering.

The source-of-truth art remains under assets/pet. This script:
1. rebuilds the head-exercise loop from existing Xiaohu idle art,
2. removes very-low-alpha noise and decontaminates translucent edge colors,
3. places every runtime frame on one bottom-center anchored canvas,
4. exports 1x and 2x PNGs plus assets/frames.json.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFilter


CANVAS_SIZE = (248, 264)
ANCHOR = (124, 248)
PADDING = 16
ALPHA_THRESHOLD = 8
SOURCE_BASELINE_INSET = 5
HEAD_SUPERSAMPLE = 4
HEAD_CROP_BOTTOM = 116
HEAD_PIVOT_Y_RATIO = 0.88
NECK_OVERLAP = 9
SPRITE_CELL_SIZE = (192, 208)


def resampling(name: str) -> int:
    return getattr(Image.Resampling, name)


def alpha_composite_at(base: Image.Image, overlay: Image.Image, xy: tuple[int, int]) -> None:
    base.alpha_composite(overlay, dest=xy)


def aligned_canvas(image: Image.Image, size: tuple[int, int] = (192, 208)) -> Image.Image:
    canvas = Image.new("RGBA", size)
    x = round((size[0] - image.width) / 2)
    y = size[1] - image.height
    alpha_composite_at(canvas, image, (x, y))
    return canvas


def head_mask(
    size: tuple[int, int],
    cutoff: int = 104,
    horizontal_inset: int = 28,
) -> Image.Image:
    mask = Image.new("L", size)
    draw = ImageDraw.Draw(mask)
    draw.rectangle(
        (horizontal_inset, 0, size[0] - horizontal_inset, cutoff - 22),
        fill=255,
    )
    draw.ellipse(
        (
            horizontal_inset + 2,
            cutoff - 58,
            size[0] - horizontal_inset - 2,
            cutoff + 4,
        ),
        fill=255,
    )
    return mask.filter(ImageFilter.GaussianBlur(2.5))


def scarf_foreground_mask(size: tuple[int, int]) -> Image.Image:
    """Keep the scarf/chest junction in front of the moving head."""
    mask = Image.new("L", size)
    draw = ImageDraw.Draw(mask)
    top = HEAD_CROP_BOTTOM - NECK_OVERLAP
    draw.rectangle((0, top + 5, size[0], size[1]), fill=255)
    draw.rounded_rectangle(
        (20, top, size[0] - 20, top + 24),
        radius=12,
        fill=255,
    )
    return mask.filter(ImageFilter.GaussianBlur(1.5))


def old_head_removal_mask(size: tuple[int, int]) -> Image.Image:
    """Clear the original ears/face without cutting into the neck overlap."""
    mask = Image.new("L", size)
    draw = ImageDraw.Draw(mask)
    cutoff = HEAD_CROP_BOTTOM - NECK_OVERLAP
    draw.rectangle((0, 0, size[0], cutoff - 12), fill=255)
    draw.rounded_rectangle(
        (10, cutoff - 24, size[0] - 10, cutoff + 2),
        radius=12,
        fill=255,
    )
    return mask.filter(ImageFilter.GaussianBlur(1.25))


def transform_head(
    base: Image.Image,
    source: Image.Image,
    *,
    shift_x: int,
    scale_x: float,
    mirror: bool,
    angle: float,
    lift: int,
) -> Image.Image:
    size = base.size
    source = source.copy()
    source_alpha = np.asarray(source.getchannel("A"), dtype=np.uint16)
    source_mask = np.asarray(head_mask(size), dtype=np.uint16)
    source.putalpha(Image.fromarray(np.uint8(source_alpha * source_mask // 255), "L"))
    if mirror:
        source = source.transpose(Image.Transpose.FLIP_LEFT_RIGHT)

    head = source.crop((0, 0, size[0], HEAD_CROP_BOTTOM))
    high_size = (
        head.width * HEAD_SUPERSAMPLE,
        head.height * HEAD_SUPERSAMPLE,
    )
    head = head.resize(high_size, resampling("LANCZOS"))
    target_width = round(head.width * scale_x)
    head = head.resize((target_width, head.height), resampling("LANCZOS"))
    head = head.rotate(
        angle,
        resample=resampling("BICUBIC"),
        expand=False,
        center=(head.width / 2, head.height * HEAD_PIVOT_Y_RATIO),
    )
    head = head.resize(
        (round(head.width / HEAD_SUPERSAMPLE), round(head.height / HEAD_SUPERSAMPLE)),
        resampling("LANCZOS"),
    )
    transformed = Image.new("RGBA", size)
    x = round((size[0] - head.width) / 2) + shift_x
    alpha_composite_at(transformed, head, (x, -lift))

    # Remove only the old upper head. The lower chin/neck remains as a soft
    # overlap under the rotated layer, so transparent corners cannot cut a
    # hole through to the desktop.
    removal_mask = old_head_removal_mask(size)
    cleared = base.copy()
    base_alpha = np.asarray(cleared.getchannel("A"), dtype=np.uint16)
    keep = 255 - np.asarray(removal_mask, dtype=np.uint16)
    cleared.putalpha(Image.fromarray(np.uint8(base_alpha * keep // 255), "L"))
    cleared.alpha_composite(transformed)

    # The scarf is the natural foreground seam cover. Reapply it after the
    # head so its upper edge consistently hides the chin/neck junction.
    scarf_mask = scarf_foreground_mask(size)
    scarf_layer = Image.new("RGBA", size)
    scarf_layer.paste(base, mask=scarf_mask)
    cleared.alpha_composite(scarf_layer)
    return cleared


def sprite_cell(sheet: Image.Image, row: int, column: int) -> Image.Image:
    """Extract a 1-based sprite cell from the original transparent art sheet."""
    width, height = SPRITE_CELL_SIZE
    left = (column - 1) * width
    top = (row - 1) * height
    return sheet.crop((left, top, left + width, top + height))


def rebuild_head_exercise(pet_root: Path) -> list[Path]:
    sheet = Image.open(pet_root / "spritesheet_reference.png").convert("RGBA")
    center = decontaminate(sprite_cell(sheet, 9, 1))

    # These two extremes are the exact transparent source sprites behind the
    # user-provided preview images. The transition poses come from the same
    # original sheet, so the fox identity, fur, scarf, badges, and edge style
    # stay unchanged instead of being regenerated or warped.
    left_transition = decontaminate(sprite_cell(sheet, 1, 3))
    left_extreme = decontaminate(sprite_cell(sheet, 9, 2))
    right_transition = decontaminate(sprite_cell(sheet, 9, 6))
    right_extreme = decontaminate(sprite_cell(sheet, 9, 5))

    output = pet_root / "head_exercise"
    output.mkdir(parents=True, exist_ok=True)

    frames = [
        ("head_center_01.png", center),
        ("head_left_01.png", left_transition),
        ("head_left_02.png", left_extreme),
        ("head_center_02.png", center),
        ("head_right_01.png", right_transition),
        ("head_right_02.png", right_extreme),
        ("head_center_03.png", center),
    ]
    paths: list[Path] = []
    for name, image in frames:
        path = output / name
        image.save(path, optimize=True)
        paths.append(path)
    return paths


def render_hole(size: tuple[int, int] = (220, 90)) -> Image.Image:
    """Render a feathered side-view hole at 4x and downsample cleanly."""
    scale = size[0] / 220.0
    supersample = 4
    high_size = (round(size[0] * supersample), round(size[1] * supersample))
    layer_scale = scale * supersample
    offset_x = 20
    offset_y = 10

    def box(values: tuple[int, int, int, int]) -> tuple[int, int, int, int]:
        x1, y1, x2, y2 = values
        return tuple(
            round(value * layer_scale)
            for value in (
                x1 + offset_x,
                y1 + offset_y,
                x2 + offset_x,
                y2 + offset_y,
            )
        )

    canvas = Image.new("RGBA", high_size)

    shadow = Image.new("RGBA", high_size)
    shadow_draw = ImageDraw.Draw(shadow)
    shadow_draw.ellipse(
        box((7, 20, 173, 53)),
        fill=(41, 24, 17, 92),
    )
    shadow = shadow.filter(ImageFilter.GaussianBlur(3.8 * layer_scale))
    canvas.alpha_composite(shadow)

    rim = Image.new("RGBA", high_size)
    rim_draw = ImageDraw.Draw(rim)
    rim_draw.ellipse(
        box((10, 14, 170, 49)),
        fill=(78, 49, 34, 220),
    )
    rim_draw.ellipse(
        box((14, 17, 166, 46)),
        fill=(38, 23, 17, 248),
    )
    rim_draw.ellipse(
        box((20, 20, 160, 43)),
        fill=(13, 9, 8, 255),
    )
    rim_draw.ellipse(
        box((31, 22, 149, 38)),
        fill=(5, 4, 4, 238),
    )
    rim_draw.arc(
        box((17, 16, 163, 45)),
        start=190,
        end=350,
        fill=(130, 91, 66, 96),
        width=max(1, round(1.2 * layer_scale)),
    )
    canvas.alpha_composite(rim)

    result = canvas.resize(size, resampling("LANCZOS"))
    rgba = np.asarray(result, dtype=np.uint8).copy()
    rgba[rgba[..., 3] == 0, :3] = 0
    return Image.fromarray(rgba, "RGBA")


def decontaminate(image: Image.Image) -> Image.Image:
    rgba = np.asarray(image.convert("RGBA"), dtype=np.float32)
    alpha = rgba[..., 3]
    alpha[alpha < ALPHA_THRESHOLD] = 0

    opaque_weight = np.clip((alpha - 32.0) / 223.0, 0.0, 1.0)
    weight_image = Image.fromarray(np.uint8(opaque_weight * 255), "L").filter(
        ImageFilter.GaussianBlur(2.0)
    )
    blurred_weight = np.asarray(weight_image, dtype=np.float32) / 255.0

    corrected = rgba[..., :3].copy()
    for channel in range(3):
        weighted = Image.fromarray(
            np.uint8(rgba[..., channel] * opaque_weight), "L"
        ).filter(ImageFilter.GaussianBlur(2.0))
        weighted_array = np.asarray(weighted, dtype=np.float32)
        nearby = weighted_array / np.maximum(blurred_weight, 1.0 / 255.0)
        edge_mix = np.clip((160.0 - alpha) / 152.0, 0.0, 1.0)[..., None]
        corrected[..., channel] = (
            corrected[..., channel] * (1.0 - edge_mix[..., 0])
            + nearby * edge_mix[..., 0]
        )

    rgba[..., :3] = np.clip(corrected, 0, 255)
    rgba[..., 3] = alpha
    rgba[alpha == 0, :3] = 0
    return Image.fromarray(np.uint8(rgba), "RGBA")


def edge_metrics(image: Image.Image) -> dict[str, int]:
    rgba = np.asarray(image.convert("RGBA"), dtype=np.uint8)
    alpha = rgba[..., 3]
    translucent = (alpha > 0) & (alpha < 224)
    cyan_residue = (
        translucent
        & (rgba[..., 1].astype(np.int16) - rgba[..., 0].astype(np.int16) > 18)
        & (rgba[..., 2].astype(np.int16) - rgba[..., 0].astype(np.int16) > 18)
    )
    pale_residue = (
        translucent
        & (rgba[..., :3].min(axis=2) > 185)
        & ((rgba[..., :3].max(axis=2) - rgba[..., :3].min(axis=2)) < 24)
    )
    return {
        "low_alpha_pixels": int(((alpha > 0) & (alpha < ALPHA_THRESHOLD)).sum()),
        "translucent_pixels": int(translucent.sum()),
        "cyan_edge_candidates": int(cyan_residue.sum()),
        "pale_edge_candidates": int(pale_residue.sum()),
    }


def visible_bbox(image: Image.Image) -> tuple[int, int, int, int]:
    bbox = image.getchannel("A").getbbox()
    if bbox is None:
        return (0, 0, 1, 1)
    return bbox


def place_on_canvas(
    image: Image.Image,
    *,
    canvas_size: tuple[int, int] = CANVAS_SIZE,
    anchor: tuple[int, int] = ANCHOR,
    padding: int = PADDING,
    baseline_inset: int = SOURCE_BASELINE_INSET,
) -> tuple[Image.Image, dict[str, object]]:
    cleaned = decontaminate(image)
    bbox = visible_bbox(cleaned)
    crop = cleaned.crop(bbox)

    source_anchor_x = image.width / 2 - bbox[0]
    source_anchor_y = image.height - baseline_inset - bbox[1]
    x = round(anchor[0] - source_anchor_x)
    y = round(anchor[1] - source_anchor_y)

    if x < 0 or y < 0 or x + crop.width > canvas_size[0] or y + crop.height > canvas_size[1]:
        raise ValueError(f"Frame does not fit safe canvas: bbox={bbox}, paste={(x, y)}")

    canvas = Image.new("RGBA", canvas_size)
    alpha_composite_at(canvas, crop, (x, y))
    output_bbox = visible_bbox(canvas)
    margins = {
        "left": output_bbox[0],
        "top": output_bbox[1],
        "right": canvas_size[0] - output_bbox[2],
        "bottom": canvas_size[1] - output_bbox[3],
    }
    if min(margins.values()) < padding:
        raise ValueError(f"Frame violates {padding}px safety margin: {margins}")

    metadata = {
        "original_width": image.width,
        "original_height": image.height,
        "display_width": canvas_size[0],
        "display_height": canvas_size[1],
        "anchor_x": anchor[0],
        "anchor_y": anchor[1],
        "padding": padding,
        "bbox": list(output_bbox),
        "margins": margins,
    }
    return canvas, metadata


def source_frames(pet_root: Path) -> list[Path]:
    paths: list[Path] = []
    for path in sorted(pet_root.rglob("*.png")):
        if path.name == "spritesheet_reference.png":
            continue
        paths.append(path)
    return paths


def write_contact_sheet(frames: list[tuple[str, Image.Image]], output: Path) -> None:
    thumb_size = (120, 128)
    columns = 6
    rows = (len(frames) + columns - 1) // columns
    sheet = Image.new("RGBA", (columns * thumb_size[0], rows * thumb_size[1]), (28, 28, 32, 255))
    for index, (_, frame) in enumerate(frames):
        thumb = frame.resize(thumb_size, resampling("LANCZOS"))
        x = (index % columns) * thumb_size[0]
        y = (index // columns) * thumb_size[1]
        sheet.alpha_composite(thumb, (x, y))
    output.parent.mkdir(parents=True, exist_ok=True)
    sheet.convert("RGB").save(output, quality=92)


def main() -> None:
    parser = argparse.ArgumentParser()
    parser.add_argument("--assets-root", type=Path, default=Path("assets"))
    args = parser.parse_args()

    assets_root = args.assets_root.resolve()
    pet_root = assets_root / "pet"
    frames_root = assets_root / "frames"
    frames_2x_root = assets_root / "frames_2x"

    rebuild_head_exercise(pet_root)
    hole_source = render_hole()
    hole_source_2x = render_hole((440, 180))
    hole_source.save(pet_root / "hole.png", optimize=True)

    manifest: list[dict[str, object]] = []
    contact_frames: list[tuple[str, Image.Image]] = []
    before_totals = {
        "low_alpha_pixels": 0,
        "translucent_pixels": 0,
        "cyan_edge_candidates": 0,
        "pale_edge_candidates": 0,
    }
    after_totals = before_totals.copy()
    for source in source_frames(pet_root):
        relative = source.relative_to(pet_root)
        image = Image.open(source).convert("RGBA")
        for key, value in edge_metrics(image).items():
            before_totals[key] += value
        frame, metadata = place_on_canvas(
            image,
            baseline_inset=21 if relative.as_posix() == "hole.png" else SOURCE_BASELINE_INSET,
        )
        for key, value in edge_metrics(frame).items():
            after_totals[key] += value

        destination = frames_root / relative
        destination_2x = frames_2x_root / relative
        destination.parent.mkdir(parents=True, exist_ok=True)
        destination_2x.parent.mkdir(parents=True, exist_ok=True)
        frame.save(destination, optimize=True)
        if relative.as_posix() == "hole.png":
            frame_2x, _ = place_on_canvas(
                hole_source_2x,
                canvas_size=(CANVAS_SIZE[0] * 2, CANVAS_SIZE[1] * 2),
                anchor=(ANCHOR[0] * 2, ANCHOR[1] * 2),
                padding=PADDING * 2,
                baseline_inset=42,
            )
        else:
            frame_2x = frame.resize(
                (CANVAS_SIZE[0] * 2, CANVAS_SIZE[1] * 2), resampling("LANCZOS")
            )
            frame_2x = decontaminate(frame_2x)
        frame_2x.save(destination_2x, optimize=True)

        record = {
            "frame": relative.as_posix(),
            **metadata,
            "source": f"pet/{relative.as_posix()}",
            "output_1x": f"frames/{relative.as_posix()}",
            "output_2x": f"frames_2x/{relative.as_posix()}",
            "pixel_width_2x": CANVAS_SIZE[0] * 2,
            "pixel_height_2x": CANVAS_SIZE[1] * 2,
        }
        manifest.append(record)
        contact_frames.append((relative.as_posix(), frame))

    payload = {
        "version": 1,
        "display_size": list(CANVAS_SIZE),
        "pixel_size_2x": [CANVAS_SIZE[0] * 2, CANVAS_SIZE[1] * 2],
        "anchor": {"x": ANCHOR[0], "y": ANCHOR[1], "origin": "bottom-center"},
        "padding": PADDING,
        "alpha_threshold": ALPHA_THRESHOLD,
        "resampling": "Lanczos",
        "processing_report": {
            "before": before_totals,
            "after": after_totals,
            "notes": [
                "All frames share one bottom-center anchor and one canvas size.",
                "Pixels with alpha below 8 are cleared.",
                "Translucent RGB is rebuilt from nearby opaque pet colors.",
                "Head turns are supersampled before Lanczos downsampling.",
            ],
        },
        "frames": manifest,
    }
    (assets_root / "frames.json").write_text(
        json.dumps(payload, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )
    write_contact_sheet(contact_frames, assets_root / "frames_contact_sheet.jpg")
    print(f"Processed {len(manifest)} frames into {frames_root} and {frames_2x_root}")


if __name__ == "__main__":
    main()
