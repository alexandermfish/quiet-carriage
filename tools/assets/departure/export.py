#!/usr/bin/env python3
"""Export the editable SVG blockout, not a painting or an image-generation repair.

Requires the existing rsvg-convert. Each tile includes one source pixel of neighbour
padding. All tiles derive from the same master; no per-tile repainting or mirroring.
"""
import copy
import base64
import hashlib
import json
from pathlib import Path
import subprocess
import tempfile
import xml.etree.ElementTree as ET

ROOT = Path(__file__).resolve().parents[3]
PACKET = ROOT / "assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001"
SVG = "{http://www.w3.org/2000/svg}"


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def render(master, plane, x, y, width, height, target):
    document = copy.deepcopy(ET.parse(master).getroot())
    for node in list(document):
        if node.tag == SVG + "g" and node.get("data-plane") != plane:
            document.remove(node)
    document.set("width", str(width))
    document.set("height", str(height))
    document.set("viewBox", f"{x} {y} {width} {height}")
    target.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.NamedTemporaryFile(suffix=".svg") as source:
        ET.ElementTree(document).write(source, encoding="utf-8")
        source.flush()
        subprocess.run(["rsvg-convert", source.name, "-o", str(target)], check=True)


def export():
    master = PACKET / "source/master.svg"
    manifest = {"schema": 1, "label": "COMPOSITION BLOCKOUT · not painted game art",
                "master": str(master.relative_to(ROOT)), "master_sha256": digest(master),
                "camera_origin": 900.0, "scale": 0.8, "layers": []}
    for plane, top, height, travel in [("far", -600, 1100, 8.0),
                                      ("middle", -600, 1100, 49.28)]:
        # Rasterize the shared plane ONCE. Cairo may tessellate a long curve
        # differently when separately clipped, causing tiny boundary differences.
        # Reuse identical source samples for every tile and its neighbour padding.
        plane_path = PACKET / "planes" / f"{plane}.png"
        render(master, plane, -2001, top, 12002, height, plane_path)
        uri = "data:image/png;base64," + base64.b64encode(plane_path.read_bytes()).decode()
        for index in range(6):
            x = -2000 + index * 2000
            path = PACKET / "exports" / f"{plane}-{index:02}.png"
            tile = ET.Element(SVG + "svg", {"width":"2002", "height":str(height),
                "viewBox":f"{x-1} {top} 2002 {height}"})
            ET.SubElement(tile, SVG + "image", {"x":"-2001", "y":str(top),
                "width":"12002", "height":str(height), "href":uri})
            with tempfile.NamedTemporaryFile(suffix=".svg") as source:
                ET.ElementTree(tile).write(source, encoding="utf-8")
                source.flush()
                subprocess.run(["rsvg-convert", source.name, "-o", str(path)], check=True)
            manifest["layers"].append(dict(id=f"{plane}-{index:02}",
                path=str(path.relative_to(ROOT)), sha256=digest(path),
                x=x, y=top, width=2000, height=height, travel=travel, padding=1))
    (PACKET / "study.json").write_text(json.dumps(manifest, indent=2) + "\n")


if __name__ == "__main__":
    export()
