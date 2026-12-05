#!/usr/bin/env python3
"""Read-only validation of regional inventories and versioned production exports."""

import argparse
import hashlib
import json
import math
from pathlib import Path
import re
import tomllib

from PIL import Image

ROOT = Path(__file__).resolve().parents[2]
IDENTIFIER = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*\Z")
HASH = re.compile(r"[0-9a-f]{64}\Z")
PROTECTED = {".git", ".agents", ".codex", ".aws"}


def validate(manifest, root=ROOT, require_usable=False):
    """Return a JSON-safe report. Never repair files or infer owner acceptance."""
    root = Path(root).resolve()
    errors = []
    records = {}

    def fail(where, message):
        errors.append(f"{where}: {message}")

    def safe_path(value, where, base=root):
        if not isinstance(value, str) or not value:
            fail(where, "expected a nonempty relative path")
            return None
        relative = Path(value)
        if relative.is_absolute() or ".." in relative.parts:
            fail(where, "path must be relative without parent traversal")
            return None
        try:
            path = (base / relative).resolve()
        except (OSError, ValueError, RuntimeError) as error:
            fail(where, f"invalid path: {error}")
            return None
        if not path.is_relative_to(root) or PROTECTED.intersection(path.relative_to(root).parts):
            fail(where, "path escapes repository or enters a protected directory")
            return None
        if not path.is_file():
            fail(where, "file does not exist")
            return None
        return path

    def string(value, where):
        if not isinstance(value, str) or not value.strip():
            fail(where, "expected nonempty text")

    def number(value, where, positive=False, nonnegative=False):
        if type(value) not in (int, float) or not math.isfinite(value):
            fail(where, "expected a finite number")
        elif positive and value <= 0:
            fail(where, "must be positive")
        elif nonnegative and value < 0:
            fail(where, "must be nonnegative")

    def names(value, where, known=None):
        if not isinstance(value, list) or any(not isinstance(x, str) for x in value):
            fail(where, "expected a list of IDs")
            return []
        if len(set(value)) != len(value):
            fail(where, "duplicate IDs")
        for name in value:
            if not IDENTIFIER.fullmatch(name):
                fail(where, f"invalid ID {name!r}")
            elif known is not None and name not in known:
                fail(where, f"unknown ID {name!r}")
        return value

    path = safe_path(str(manifest), "manifest")
    report = {"manifest": str(manifest), "kind": "invalid", "assets": records, "errors": errors}
    if path is None:
        return report
    try:
        with path.open("rb") as source:
            data = tomllib.load(source)
    except (OSError, ValueError) as error:
        fail("manifest", str(error))
        return report
    schema = data.get("schema")
    production = type(schema) is int and schema == 1
    report["kind"] = "production" if production else "inventory"
    if schema is not None and not production:
        fail("schema", "unsupported version (expected integer 1)")
    for field in ("owner", "status", "generation_brief"):
        string(data.get(field), field)
    safe_path(data.get("generation_brief"), "generation_brief", path.parent)
    assets = data.get("assets")
    if not isinstance(assets, dict) or not assets:
        fail("assets", "expected a nonempty asset table")
        return report
    for name in assets:
        if not IDENTIFIER.fullmatch(name):
            fail("assets", f"invalid ID {name!r}")

    groups = data.get("groups", {})
    if not isinstance(groups, dict):
        fail("groups", "expected table")
        groups = {}
    for name, members in groups.items():
        if not IDENTIFIER.fullmatch(name):
            fail("groups", f"invalid ID {name!r}")
        names(members, f"groups.{name}", assets)
    scenes = data.get("scenes", {})
    if not isinstance(scenes, dict):
        fail("scenes", "expected table")
    else:
        for name, members in scenes.items():
            names(members, f"scenes.{name}", groups)
    connection = data.get("connection", {})
    if not isinstance(connection, dict):
        fail("connection", "expected table")
    elif connection:
        for field in ("from", "to"):
            string(connection.get(field), f"connection.{field}")
        for field in ("forward", "reverse"):
            names(connection.get(field), f"connection.{field}", groups)
    if "runtime_layers" in data:
        names(data["runtime_layers"], "runtime_layers")
    bindings = data.get("bindings", {})
    if not isinstance(bindings, dict):
        fail("bindings", "expected table")
    else:
        for role, asset in bindings.items():
            if not IDENTIFIER.fullmatch(role):
                fail("bindings", f"invalid role {role!r}")
            if role == "middle" and isinstance(asset, list):
                if not 1 <= len(asset) <= 8:
                    fail("bindings.middle", "expected 1–8 ordered asset IDs")
                names(asset, "bindings.middle", assets)
            elif not isinstance(asset, str) or asset not in assets:
                fail(f"bindings.{role}", "unknown asset ID")

    companions = {}
    for name, asset in assets.items():
        where = f"assets.{name}"
        before = len(errors)
        if not isinstance(asset, dict):
            fail(where, "expected table")
            continue
        string(asset.get("layer"), f"{where}.layer")
        state = asset.get("state") if production else "inventory"
        if production:
            if state not in ("planned", "draft", "ready"):
                fail(where, "state must be planned, draft or ready")
            if asset.get("usage") not in ("loop", "placed", "layered", "seam-cover"):
                fail(where, "usage must be loop, placed, layered or seam-cover")
        exported = production and state in ("draft", "ready")
        required = ("revision", "runtime", "dimensions", "sha256", "source_scale",
                    "top_relative_to_rail", "travel_factor", "mirror")
        if exported:
            for field in required:
                if field not in asset:
                    fail(where, f"missing {field}")
        if "revision" in asset:
            string(asset["revision"], f"{where}.revision")
        for field in ("source_scale", "top_relative_to_rail", "travel_factor"):
            if field in asset:
                number(asset[field], f"{where}.{field}", positive=field == "source_scale",
                       nonnegative=field == "travel_factor")
        if "mirror" in asset and type(asset["mirror"]) is not bool:
            fail(where, "mirror must be boolean")
        if production and "edge_overlap_fraction" in asset:
            if type(asset["edge_overlap_fraction"]) not in (int, float) or asset["edge_overlap_fraction"] != 0:
                fail(where, "edge_overlap_fraction must be zero; author alpha overlaps")
        if "alternate_overlap" in asset and type(asset["alternate_overlap"]) is not bool:
            fail(where, "alternate_overlap must be boolean")
        if asset.get("alternate_overlap") and "loop_step" not in asset:
            fail(where, "alternate_overlap requires loop_step")
        if "loop_step" in asset:
            step = asset["loop_step"]
            number(step, f"{where}.loop_step", positive=True)
            if asset.get("usage") != "loop" or asset.get("layer") != "middle":
                fail(where, "geometric overlap requires a middle loop")
            dims, scale = asset.get("dimensions"), asset.get("source_scale")
            if (isinstance(dims, list) and len(dims) == 2 and type(dims[0]) is int
                    and type(scale) in (int, float) and type(step) in (int, float)):
                if not dims[0] * scale * .5 <= step <= dims[0] * scale:
                    fail(where, "loop_step must be half to full logical width")
        recipe = asset.get("seam_cover")
        if exported and asset.get("usage") == "seam-cover" and recipe is None:
            fail(where, "seam-cover requires recipe")
        if recipe is not None:
            if not isinstance(recipe, dict):
                fail(where, "seam_cover must be a table")
            else:
                if asset.get("usage") != "seam-cover":
                    fail(where, "seam recipe requires seam-cover usage")
                target = assets.get(recipe.get("of")) if isinstance(recipe.get("of"), str) else None
                if not isinstance(target, dict) or target.get("usage") != "loop" or target.get("layer") != "middle":
                    fail(where, "seam target must be a known middle loop")
                elif asset.get("travel_factor") != target.get("travel_factor"):
                    fail(where, "seam cover must share target travel")
                seed, count, index = (recipe.get(key) for key in ("seed", "variants", "variant"))
                if type(seed) is not int or not 0 <= seed < 2**64:
                    fail(where, "seed must be an unsigned 64-bit integer")
                if type(count) is not int or not 1 <= count <= 8:
                    fail(where, "variants must be between 1 and 8")
                if type(index) is not int or type(count) is not int or not 0 <= index < count:
                    fail(where, "variant must index the declared pool")
                density = recipe.get("density")
                number(density, f"{where}.density")
                if type(density) in (int, float) and not 0 <= density <= 1:
                    fail(where, "density must be between 0 and 1")
        dimensions = asset.get("dimensions")
        if dimensions is not None:
            if (not isinstance(dimensions, list) or len(dimensions) != 2
                    or any(type(x) is not int or x <= 0 for x in dimensions)):
                fail(where, "dimensions must be two positive integers")
            elif production and (dimensions[0] > 2304 or dimensions[1] > 1536):
                fail(where, "dimensions exceed runtime bound 2304 x 1536")
        digest = asset.get("sha256")
        if digest is not None and (not isinstance(digest, str) or not HASH.fullmatch(digest)):
            fail(where, "sha256 must be 64 lowercase hex characters")
        runtime = asset.get("runtime", [])
        if not isinstance(runtime, list):
            fail(where, "runtime must be a list of paths")
            runtime = []
        if production and "runtime" in asset and len(runtime) != 1:
            fail(where, "production runtime must contain exactly one PNG")
        for index, filename in enumerate(runtime):
            export = safe_path(filename, f"{where}.runtime[{index}]")
            if export is None:
                continue
            try:
                with Image.open(export) as picture:
                    if production and (picture.width > 2304 or picture.height > 1536):
                        fail(where, "actual PNG exceeds runtime bound 2304 x 1536")
                        continue
                    picture.load()
                    if picture.format != "PNG":
                        fail(where, "export must be a PNG")
                    if production and picture.mode != "RGBA":
                        fail(where, "production PNG must use RGBA")
                    if dimensions is not None and list(picture.size) != dimensions:
                        fail(where, "actual PNG dimensions differ from record")
                actual_hash = hashlib.sha256(export.read_bytes()).hexdigest()
                if digest is not None and actual_hash != digest:
                    fail(where, "actual PNG sha256 differs from record")
            except (OSError, ValueError, Image.DecompressionBombError) as error:
                fail(where, f"cannot decode PNG: {error}")
        if "companions" in asset:
            companions[name] = names(asset["companions"], f"{where}.companions", assets if production else None)
        if production:
            placements = asset.get("placements", [])
            if exported and asset.get("usage") in ("placed", "layered") and not placements:
                fail(where, "placed/layered exports require authored placements")
            if not isinstance(placements, list):
                fail(where, "placements must be a list")
                placements = []
            if placements and asset.get("usage") in ("loop", "seam-cover"):
                fail(where, "loop/seam-cover cannot carry finite placements")
            seen = set()
            for placement in placements:
                if not isinstance(placement, dict):
                    fail(where, "placement must be a table")
                    continue
                identifier = placement.get("id")
                if not isinstance(identifier, str) or not IDENTIFIER.fullmatch(identifier):
                    fail(where, "invalid placement ID")
                elif identifier in seen:
                    fail(where, "duplicate placement ID")
                else:
                    seen.add(identifier)
                for field in ("x", "top_relative_to_rail", "scale"):
                    number(placement.get(field), f"{where}.placement.{field}", positive=field == "scale")
                names(placement.get("occludes", []), f"{where}.placement.occludes", assets)
            review = asset.get("review", {"level": "pending"})
            if not isinstance(review, dict):
                fail(where, "review must be a table")
                review = {}
            level = review.get("level")
            if level not in ("pending", "study", "scene"):
                fail(where, "unknown review level")
            if level in ("study", "scene"):
                if review.get("by") != "owner" or not isinstance(review.get("note"), str) or not review["note"].strip():
                    fail(where, "review requires owner and nonempty decision note")
                if not exported or review.get("revision") != asset.get("revision") or review.get("sha256") != digest:
                    fail(where, "review does not identify this exact export revision/hash")
            if state == "ready" and level != "scene":
                fail(where, "ready requires exact owner scene review")
        records[name] = {"state": state, "usable": exported and len(errors) == before}
        if require_usable and not records[name]["usable"]:
            fail(where, "usable production export required")

    if production:
        for name, targets in companions.items():
            for target in targets:
                other = assets.get(target)
                if not isinstance(other, dict):
                    continue
                if records.get(name, {}).get("usable") and not records.get(target, {}).get("usable"):
                    fail(f"assets.{name}", f"companion {target} is not a usable export")
                for field in ("revision", "dimensions", "source_scale", "top_relative_to_rail"):
                    if assets[name].get(field) != other.get(field):
                        fail(f"assets.{name}", f"companion {target} mismatches {field}")
        visited, visiting = set(), set()

        def visit(name):
            if name in visiting:
                fail(f"assets.{name}", "companion cycle")
                return
            if name in visited:
                return
            visiting.add(name)
            for target in companions.get(name, []):
                visit(target)
            visiting.remove(name)
            visited.add(name)

        for name in companions:
            visit(name)
    # A broken packet cannot be advertised as swappable, even if one PNG decodes.
    if errors:
        for record in records.values():
            record["usable"] = False
    return report


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifests", nargs="+")
    parser.add_argument("--require-usable", action="store_true")
    arguments = parser.parse_args()
    reports = [validate(path, require_usable=arguments.require_usable) for path in arguments.manifests]
    print(json.dumps(reports, indent=2))
    return int(any(report["errors"] for report in reports))


if __name__ == "__main__":
    raise SystemExit(main())
