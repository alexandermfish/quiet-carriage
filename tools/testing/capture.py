#!/usr/bin/env python3
"""Bounded native captures; this developer tool does not accept artwork or rides."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import time
import tomllib

from PIL import Image

from native_window import floating_size

ROOT = Path(__file__).resolve().parents[2]
CASES = {
    "cloud-half-wide": (200, 15, "clear", [2560, 1440], ["--cloud-cover", "50"]),
    "verge-wide": (217.157828315, 15, "clear", [2560, 1440], ["--cloud-cover", "50"]),
    "city-edge-wide": (140, 15, "clear", [2560, 1440], ["--cloud-cover", "50"]),
    "join-wide": (430, 15, "clear", [2560, 1440], ["--cloud-cover", "50"]),
    "verge-pass": (217.157828315, 15, "clear", [1120, 720], ["--cloud-cover", "50"]),
    "verge-clear": (238, 15, "clear", [1120, 720], ["--cloud-cover", "50"]),
    "verge-night": (217.157828315, 0, "clear", [1120, 720], ["--cloud-cover", "50"]),
    "cloud-half": (200, 15, "clear", [1120, 720], ["--cloud-cover", "50"]),
    "cloud-full": (200, 15, "overcast", [1120, 720], ["--cloud-cover", "100"]),
    "cloud-full-wide": (430, 15, "overcast", [2560, 1440], ["--cloud-cover", "100"]),
    "cloud-twilight": (200, 19, "overcast", [1120, 720], ["--cloud-cover", "100"]),
    "cloud-night": (200, 0, "overcast", [1120, 720], ["--cloud-cover", "100"]),
    "station": (0, 15, "clear", [1120, 720], []),
    "station-exit": (30, 15, "clear", [1120, 720], []),
    "city": (60, 15, "clear", [1120, 720], []),
    "city-edge": (140, 15, "clear", [1120, 720], []),
    "train-right": (225, 15, "clear", [1120, 720], []),
    "train-left": (315, 15, "clear", [1120, 720], []),
    "country": (200, 15, "clear", [1120, 720], []),
    "join": (430, 15, "clear", [1120, 720], []),
    "evening": (225, 19, "clear", [1120, 720], []),
    "map": (200, 15, "clear", [1120, 720], ["--route-map"]),
    "minimum": (200, 15, "rain", [760, 600], []),
    "wide": (200, 15, "overcast", [2560, 1440], []),
    "tall": (200, 15, "clear", [931, 987], []),
}


def digest(path):
    with path.open("rb") as stream:
        return hashlib.file_digest(stream, "sha256").hexdigest()


def identities(root, manifest):
    paths = [root / "Cargo.toml", root / "Cargo.lock"]
    paths += sorted((root / "src").rglob("*.rs"))
    paths += sorted((root / "src").rglob("*.wgsl"))
    paths += [root / "assets/routes/map.json"]
    clouds = root / "assets/art/weather/clouds/production"
    if (clouds / "assets.json").exists():
        paths += [clouds / "assets.json", clouds / "layout.toml"]
        for asset in json.loads((clouds / "assets.json").read_text())["assets"]:
            path = (root / asset["export"]).resolve()
            path.relative_to(root.resolve())
            paths.append(path)
    verge = root / "assets/art/scenery/london-country/production"
    if (verge / "verge.json").exists():
        paths += [verge / "verge.json", verge / "verge.toml"]
        record = json.loads((verge / "verge.json").read_text())
        path = (root / record["export"]).resolve()
        path.relative_to(root.resolve())
        paths.append(path)
    if manifest.exists():
        paths.append(manifest)
        data = tomllib.loads(manifest.read_text())
        ids = [data["bindings"]["far"]]
        middle = data["bindings"]["middle"]
        ids += [middle] if isinstance(middle, str) else middle
        for asset_id in ids:
            for name in data["assets"][asset_id]["runtime"]:
                path = (root / name).resolve()
                path.relative_to(root.resolve())
                paths.append(path)
    return {str(p.relative_to(root)): digest(p) for p in paths if p.is_file()}


def capture_case(binary, output, name, timeout, manifest=None, float_window=False):
    scene, hour, weather, requested, extra = CASES[name]
    image = output / f"{name}.png"
    log = output / f"{name}.log"
    # Refuse stale output even for callers outside the CLI's fresh directory guard.
    if image.exists() or log.exists() or image.with_suffix(".json").exists():
        raise FileExistsError(f"Capture output already exists: {name}")
    command = [str(binary), "--paused", "--no-dev", "--scene-time", str(scene),
               "--day-hour", str(hour), "--weather-preview", weather,
               "--window-size", "x".join(map(str, requested)), "--capture", str(image), *extra]
    if manifest:
        command += ["--assets-manifest", str(manifest.relative_to(ROOT))]
    result = {"case": name, "command": command, "cwd": str(ROOT),
              "scene_time": scene, "hour": hour, "weather": weather,
              "requested_logical_size": requested, "actual_pixel_size": None,
              "requested_crop": "NOT_TESTED", "status": "FAILED", "timeout_seconds": timeout}
    start = time.monotonic()
    process = None
    try:
        with log.open("xb") as stream:
            process = subprocess.Popen(command, cwd=ROOT, stdout=stream, stderr=subprocess.STDOUT,
                                       start_new_session=True)
            result["pid"] = process.pid
            try:
                if float_window:
                    result["window_setup"] = floating_size(process, requested, timeout=min(4, timeout))
                process.wait(timeout=max(.01, timeout - (time.monotonic() - start)))
            except subprocess.TimeoutExpired:
                result["error"] = "capture timed out"
            finally:
                # A capture has no authorized surviving child, even on interrupt/error.
                try:
                    os.killpg(process.pid, signal.SIGKILL)
                except ProcessLookupError:
                    pass
                process.wait()
            result["returncode"] = process.returncode
        if process.returncode == 0 and "error" not in result:
            with Image.open(image) as frame:
                frame.load()
                if frame.format != "PNG":
                    raise ValueError("capture is not PNG")
                result["actual_pixel_size"] = list(frame.size)
            result["sha256"] = digest(image)
            result["status"] = "CAPTURED"
            result["requested_crop"] = (
                "SIZE_MATCH_ONLY" if result["actual_pixel_size"] == requested else "NOT_TESTED_SIZE_MISMATCH"
            )
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        result["error"] = str(error)
    finally:
        result["elapsed_seconds"] = round(time.monotonic() - start, 3)
        result["child_reaped"] = process is None or process.poll() is not None
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="New evidence directory; existing paths refused")
    parser.add_argument("--binary", type=Path, default=ROOT / "target/release/quiet-carriage")
    parser.add_argument("--manifest", type=Path, help="Repository-relative runtime manifest")
    parser.add_argument("--case", choices=CASES, action="append")
    parser.add_argument("--timeout", type=float, default=20)
    parser.add_argument("--hyprland-float", action="store_true", help="size only this preview PID on Hyprland 0.55+")
    args = parser.parse_args()
    if not 2 <= args.timeout <= 30:
        parser.error("timeout must be 2–30 seconds")
    names = args.case or ["station", "country", "join", "evening"]
    if len(names) > 8 or len(set(names)) != len(names):
        parser.error("choose at most eight distinct cases")
    manifest = (ROOT / (args.manifest or "assets/art/scenery/london-country/production/assets.toml")).resolve()
    manifest.relative_to(ROOT)
    if args.manifest and not manifest.is_file():
        parser.error("selected manifest does not exist")
    binary = args.binary.resolve(strict=True)
    evidence = {"schema": 1, "binary": str(binary), "binary_sha256": digest(binary),
                "tool_sha256": {p.name: digest(p) for p in [Path(__file__), Path(__file__).with_name("native_window.py")]},
                "window_adapter": "hyprland-float" if args.hyprland_float else "ordinary request",
                "source_and_binding_sha256": identities(ROOT, manifest),
                "manifest": str(manifest.relative_to(ROOT)) if manifest.exists() else "embedded fallback",
                "desktop": {key: os.environ.get(key) for key in
                            ["DISPLAY", "WAYLAND_DISPLAY", "XDG_SESSION_TYPE"]},
                "limitations": ["NOT_TESTED: input, moving joins, 30-minute repetition, performance, art acceptance",
                                "Logical requested size and PNG physical pixels may differ with display scaling",
                                "No crop acceptance follows from a size match; inspect each capture",
                                "Embedded artwork is identified by the release binary hash"],
                "captures": []}
    output = args.output.resolve()
    output.mkdir(parents=True, exist_ok=False)
    try:
        for name in names:
            result = capture_case(binary, output, name, args.timeout, manifest if args.manifest else None, args.hyprland_float)
            evidence["captures"].append(result)
            print(f"{name}: {result['status']} {result['actual_pixel_size']} {result['requested_crop']}", flush=True)
    finally:
        (output / "captures.json").write_text(json.dumps(evidence, indent=2) + "\n")
    return 0 if all(c["status"] == "CAPTURED" for c in evidence["captures"]) else 1


if __name__ == "__main__":
    raise SystemExit(main())
