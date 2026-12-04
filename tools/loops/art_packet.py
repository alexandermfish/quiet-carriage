#!/usr/bin/env python3
"""Prepare a curation packet from existing generated images; never approve art."""
import argparse
import hashlib
import itertools
import json
from pathlib import Path
import shutil
import sys

from PIL import Image, ImageChops, ImageDraw, ImageStat


def composite(image, colour):
    result = Image.new("RGBA", image.size, colour)
    result.alpha_composite(image)
    return result.convert("RGB")


def prepare(destination, sources, tileable=False, mirror=False):
    if not 1 <= len(sources) <= 6:
        raise ValueError("provide 1–6 candidates per packet")
    if mirror and not tileable:
        raise ValueError("mirroring diagnostics require --tileable")
    images = []
    candidates = []
    # Decode all inputs before creating the output, so bad inputs leave no partial packet.
    for index, path in enumerate(sources, 1):
        with Image.open(path) as source:
            if source.width * source.height > 32_000_000:
                raise ValueError(f"source exceeds diagnostic pixel budget: {path}")
            image = source.convert("RGBA")
        if path.suffix.lower() != ".png":
            raise ValueError("use original PNG exports")
        images.append(image)
        candidates.append({
            "id": f"candidate-{index:02}", "file": f"candidate-{index:02}.png",
            "source": str(path.resolve()), "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
            "dimensions": list(image.size), "alpha_range": list(image.getchannel("A").getextrema()),
            "decision": "pending", "decision_by": "", "feedback": "",
        })
    if tileable and len({image.height for image in images}) != 1:
        raise ValueError("join diagnostics require matching source heights/registration")
    destination.mkdir(parents=True, exist_ok=False)
    sheet = Image.new("RGB", (960, 320 * ((len(images) + 1) // 2)), "#e9e2d3")
    draw = ImageDraw.Draw(sheet)
    for index, (path, image, candidate) in enumerate(zip(sources, images, candidates)):
        shutil.copyfile(path, destination / candidate["file"])
        thumbnail = composite(image, "#343c43")
        thumbnail.thumbnail((464, 272))
        x, y = (index % 2) * 480 + 8, (index // 2) * 320 + 8
        sheet.paste(thumbnail, (x, y))
        draw.text((x, y + 280), f"{candidate['id']} | {image.width} x {image.height}", fill="#252a2c")
    sheet.save(destination / "review.png")
    joins = []
    if tileable:
        folder = destination / "joins"
        folder.mkdir()
        orientations = [False, True] if mirror else [False]
        for a, b, flip_a, flip_b in itertools.product(range(len(images)), range(len(images)), orientations, orientations):
            left = images[a].transpose(Image.Transpose.FLIP_LEFT_RIGHT) if flip_a else images[a]
            right = images[b].transpose(Image.Transpose.FLIP_LEFT_RIGHT) if flip_b else images[b]
            width = min(128, left.width, right.width)
            detail = Image.new("RGBA", (width * 2, left.height))
            detail.paste(left.crop((left.width - width, 0, left.width, left.height)), (0, 0))
            detail.paste(right.crop((0, 0, width, right.height)), (width, 0))
            view = Image.new("RGB", (detail.width * 2, detail.height))
            view.paste(composite(detail, "#f4efe5"), (0, 0))
            view.paste(composite(detail, "#202a32"), (detail.width, 0))
            name = f"{a + 1}{'m' if flip_a else 'n'}-{b + 1}{'m' if flip_b else 'n'}"
            view.save(folder / f"{name}-detail.png")
            strip = Image.new("RGBA", (left.width + right.width, left.height))
            strip.paste(left, (0, 0))
            strip.paste(right, (left.width, 0))
            strip.thumbnail((1600, 600))
            composite(strip, "#343c43").save(folder / f"{name}-overview.png")
            delta = ImageChops.difference(left.crop((left.width - 1, 0, left.width, left.height)),
                                          right.crop((0, 0, 1, right.height)))
            joins.append({"pair": name, "mean_edge_difference_rgba": ImageStat.Stat(delta).mean,
                          "detail": f"joins/{name}-detail.png", "overview": f"joins/{name}-overview.png"})
    manifest = {"version": 1, "status": "awaiting_owner", "tileable": tileable,
                "mirroring_allowed": mirror, "candidates": candidates, "joins": joins,
                "cleanup": [], "limits": "Edge metrics and static previews do not approve joins, repetition or native motion."}
    (destination / "batch.json").write_text(json.dumps(manifest, indent=2) + "\n")
    (destination / "review.md").write_text(
        "# Curation packet\n\nStatus: awaiting owner review.\n\n"
        "See `review.png` and `batch.json` for candidate IDs, hashes and decisions. "
        "Save exact generation prompts and source references in `PROMPTS.md` before handoff.\n\n"
        "Join details retain source pixels; overviews are scaled and labelled by normal (n) "
        "or mirrored (m) orientation. Inspect geometry and several repeats in the moving native "
        "scene. Matching edge pixels alone cannot detect mirrored slope cusps or repetitive composition.\n"
    )
    return manifest


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("destination", type=Path)
    parser.add_argument("images", type=Path, nargs="+")
    parser.add_argument("--tileable", action="store_true")
    parser.add_argument("--mirror", action="store_true")
    args = parser.parse_args()
    manifest = prepare(args.destination, args.images, args.tileable, args.mirror)
    print(json.dumps({"packet": str(args.destination), "candidates": len(manifest["candidates"]),
                      "join_pairs": len(manifest["joins"]), "status": manifest["status"]}))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError) as error:
        print(f"art packet: {error}", file=sys.stderr)
        sys.exit(2)
