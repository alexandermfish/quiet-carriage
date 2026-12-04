#!/usr/bin/env python3
"""Plan, or explicitly apply, cleanup of owner-rejected curation PNGs."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import time

ROOT = Path(__file__).resolve().parents[2]
SKIP = {".git", "target", "test-results", "__pycache__"}
TEXT = {".rs", ".wgsl", ".toml", ".json", ".md", ".txt", ".py", ".yaml", ".yml", ".ron"}


def consumers(root):
    for folder, directories, filenames in os.walk(root, followlinks=False):
        directories[:] = sorted(name for name in directories
                                if name not in SKIP and not (Path(folder) / name).is_symlink())
        for filename in sorted(filenames):
            path = Path(folder) / filename
            if path.suffix.lower() in TEXT and not path.is_symlink():
                yield path


def refers_to(source, contents, target, root):
    if str(target.relative_to(root)).replace("\\", "/") in contents.replace("\\", "/"):
        return True
    # Resolve local links instead of treating every batch's candidate-01.png as the same file.
    for token in re.findall(r"[\w./\\-]*" + re.escape(target.name), contents):
        relative = token.replace("\\", "/")
        if (source.parent / relative).resolve() == target.resolve():
            return True
    return False


def inspect(root, manifest_path):
    boundary = root / "assets/art/drafts/curation"
    if not manifest_path.resolve().is_relative_to(boundary.resolve()):
        raise ValueError("cleanup manifests must be inside assets/art/drafts/curation")
    if any(p.is_symlink() for p in [manifest_path, *manifest_path.parents] if p != root.parent):
        raise ValueError("symlinked batch paths are not eligible")
    manifest = json.loads(manifest_path.read_text())
    if manifest.get("version") != 1 or not isinstance(manifest.get("candidates"), list):
        raise ValueError("unsupported batch manifest")
    entries = manifest["candidates"]
    names = [entry.get("file") for entry in entries]
    if len(set(names)) != len(names) or not all(isinstance(name, str) for name in names):
        raise ValueError("candidate files must be unique strings")
    results = []
    for entry in entries:
        if entry.get("decision") != "reject":
            continue
        name = Path(entry["file"])
        if name.is_absolute() or name.parent != Path(".") or name.suffix.lower() != ".png":
            raise ValueError("only PNGs immediately inside this batch are eligible")
        path = manifest_path.parent / name
        reason = ""
        if entry.get("decision_by") != "owner" or not entry.get("feedback", "").strip():
            reason = "missing explicit owner rejection/note"
        elif path.is_symlink() or not path.resolve().is_relative_to(boundary.resolve()):
            reason = "symlink or escaped path"
        elif not path.is_file():
            reason = "already absent"
        elif hashlib.sha256(path.read_bytes()).hexdigest() != entry.get("sha256"):
            reason = "file changed since curation"
        relative = str(path.relative_to(root))
        # Own packet/provenance records describe the rejected file; other records are consumers.
        metadata = {manifest_path, manifest_path.parent / "review.md", manifest_path.parent / "PROMPTS.md"}
        if not reason:
            for source in consumers(root):
                if source in metadata:
                    continue
                contents = source.read_text(errors="replace")
                if refers_to(source, contents, path, root):
                    reason = "referenced by " + str(source.relative_to(root))
                    break
        results.append({"file": relative, "eligible": not reason, "reason": reason,
                        "bytes": path.stat().st_size if path.is_file() and not path.is_symlink() else 0})
    return manifest, results


def cleanup(root, manifest_path, apply=False):
    manifest, plan = inspect(root, manifest_path)
    deleted = []
    if apply:
        for item in plan:
            if not item["eligible"]:
                continue
            # Revalidate both references and the reviewed hash immediately before removing a file.
            manifest, current = inspect(root, manifest_path)
            fresh = next(value for value in current if value["file"] == item["file"])
            if not fresh["eligible"]:
                item.update(eligible=False, reason=fresh["reason"])
                continue
            path = root / item["file"]
            path.unlink()
            deleted.append(item["file"])
            manifest.setdefault("cleanup", []).append({"file": path.name, "time": time.time(),
                                                        "bytes": item["bytes"], "decision": "owner-rejected"})
            temporary = manifest_path.with_suffix(".json.tmp")
            temporary.write_text(json.dumps(manifest, indent=2) + "\n")
            temporary.replace(manifest_path)
    return {"mode": "apply" if apply else "plan", "files": plan, "deleted": deleted}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("manifest", type=Path)
    parser.add_argument("--apply", action="store_true")
    args = parser.parse_args()
    path = args.manifest if args.manifest.is_absolute() else ROOT / args.manifest
    print(json.dumps(cleanup(ROOT, path, args.apply), indent=2))


if __name__ == "__main__":
    try:
        main()
    except (ValueError, OSError, KeyError, TypeError) as error:
        print(f"cleanup: {error}", file=sys.stderr)
        sys.exit(2)
