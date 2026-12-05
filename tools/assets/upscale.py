#!/usr/bin/env python3
"""Deterministic local enlargement and padded PNG tiles; no AI generation.

Resize the complete plane once using premultiplied alpha, then crop and slice.
Originals are read-only and output revisions must be new directories.
"""
import argparse
import hashlib
import json
import math
from pathlib import Path

from PIL import Image, __version__ as PILLOW_VERSION

ROOT = Path(__file__).resolve().parents[2]
MAX_PIXELS = 64 * 1024 * 1024


def digest(path):
    return hashlib.sha256(Path(path).read_bytes()).hexdigest()


def recorded_path(path):
    path = Path(path).resolve()
    return str(path.relative_to(ROOT)) if path.is_relative_to(ROOT) else str(path)


def dimensions(value):
    if len(value) != 2 or any(type(v) is not int or v <= 0 or v > 16384 for v in value):
        raise ValueError("dimensions must be positive integer pixels, at most 16384 per side")
    if math.prod(value) > MAX_PIXELS:
        raise ValueError("plane exceeds 64 megapixel processing bound")


def export(source, output, target=(2560, 1440), tile_limit=(2304, 1536)):
    source, output = Path(source), Path(output)
    dimensions(target)
    dimensions(tile_limit)
    if min(tile_limit) <= 2 or tile_limit[0] > 2304 or tile_limit[1] > 1536:
        raise ValueError("tile limits must allow guard pixels and fit 2304x1536")
    if output.exists():
        raise FileExistsError("output revision already exists; originals/reviews are never overwritten")
    source_hash = digest(source)
    with Image.open(source) as original:
        if original.format != "PNG" or original.mode not in ("RGB", "RGBA"):
            raise ValueError("expected an RGB/RGBA PNG plane")
        dimensions(original.size)
        original.load()
        source_size, source_mode = original.size, original.mode
        icc = original.info.get("icc_profile")
        scale = max(target[0] / original.width, target[1] / original.height)
        if scale < 1:
            raise ValueError("target would downscale; this command is for enlargement")
        scaled = tuple(math.ceil(n * scale) for n in original.size)
        dimensions(scaled)
        rgba = original.convert("RGBA")
        if scaled != original.size:
            # Filter premultiplied colours so transparent hidden RGB cannot bleed.
            rgba = rgba.convert("RGBa").resize(scaled, Image.Resampling.LANCZOS).convert("RGBA")
        left, top = (scaled[0] - target[0]) // 2, (scaled[1] - target[1]) // 2
        crop = (left, top, left + target[0], top + target[1])
        plane = rgba.crop(crop)
    output.mkdir(parents=True, exist_ok=False)
    save_options = {"icc_profile": icc} if icc else {}
    master = output / "upscaled.png"
    plane.save(master, **save_options)
    tiles = []
    core_w, core_h = tile_limit[0] - 2, tile_limit[1] - 2
    for y in range(0, plane.height, core_h):
        for x in range(0, plane.width, core_w):
            right, bottom = min(x + core_w, plane.width), min(y + core_h, plane.height)
            box = (max(0, x - 1), max(0, y - 1), min(plane.width, right + 1), min(plane.height, bottom + 1))
            tile = plane.crop(box)
            name = f"tile-{len(tiles):03}.png"
            tile.save(output / name, **save_options)
            uv = [(x - box[0]) / tile.width, (y - box[1]) / tile.height,
                  (right - box[0]) / tile.width, (bottom - box[1]) / tile.height]
            tiles.append({"path": name, "sha256": digest(output / name),
                          "dimensions": list(tile.size), "source_box": list(box),
                          "content_rect": [x, y, right - x, bottom - y], "uv": uv})
    report = {
        "schema": 1, "status": "draft", "owner_decision": "pending", "generation_calls": 0,
        "method": "Pillow Lanczos, premultiplied alpha, whole plane before tiling",
        "pillow_version": PILLOW_VERSION, "tool_sha256": digest(__file__),
        "source": recorded_path(source), "source_sha256": source_hash,
        "source_dimensions": list(source_size), "source_mode": source_mode,
        "nominal_uniform_scale": scale, "rounded_scaled_dimensions": list(scaled),
        "crop_box": list(crop), "crop_anchor": "centre; odd excess removed at right/bottom",
        "output": master.name, "output_sha256": digest(master), "dimensions": list(plane.size),
        "mode": "RGBA", "icc_profile_preserved": icc is not None,
        "tile_limit": list(tile_limit), "guard_pixels": 1, "tiles": tiles,
        "runtime_rgba8_bytes": sum(math.prod(t["dimensions"]) * 4 for t in tiles),
        "limitations": "Resampling adds no authored detail or world coverage. Not native-scene or owner acceptance.",
    }
    (output / "export.json").write_text(json.dumps(report, indent=2) + "\n")
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    parser.add_argument("--width", type=int, default=2560)
    parser.add_argument("--height", type=int, default=1440)
    args = parser.parse_args()
    try:
        report = export(args.source, args.output, (args.width, args.height))
    except (ValueError, OSError) as error:
        parser.exit(1, f"Export failed: {error}\n")
    print(json.dumps({key: report[key] for key in
                      ("source_dimensions", "dimensions", "nominal_uniform_scale", "runtime_rgba8_bytes", "generation_calls")}, indent=2))


if __name__ == "__main__":
    main()
