"""Explicit evidence relocation; never refresh changed artwork or grant approval."""
import copy
import json
from pathlib import Path
import re

import quality


def contained(root, name):
    if not isinstance(name, str):
        raise ValueError("relocation path must be a repository-relative string")
    path = Path(name)
    if (path.is_absolute() or not path.parts or
            any(p in {"..", ".git", ".agents", ".codex", ".aws"} for p in path.parts) or
            not (root / path).resolve().is_relative_to(root.resolve())):
        raise ValueError(f"invalid relocation path: {name}")
    return root / path


def prepare(root, report_name, map_name, study_before=None):
    """Return a new report, leaving all inputs unchanged.

    The sole changed-content adapter is schema-1 departure study registration:
    only master/layer path strings may change. Geometry, ordering, image hashes,
    camera and label must remain identical to a hash-verified original.
    """
    source = quality.file_at(root, report_name)
    table_path = quality.file_at(root, map_name)
    table = json.loads(table_path.read_text())
    if table.get("schema") != 1 or not isinstance(table.get("files"), list):
        raise ValueError("relocation table needs schema 1 and files")
    moves, destinations = {}, set()
    for entry in table["files"]:
        old, new = entry.get("old"), entry.get("new")
        contained(root, old)
        contained(root, new)
        if old in moves or new in destinations or old == new:
            raise ValueError("duplicate or ambiguous relocation")
        for field in ("sha256_before", "sha256_after"):
            if not isinstance(entry.get(field), str) or not re.fullmatch(r"[a-f0-9]{64}", entry[field]):
                raise ValueError("relocation needs exact before/after hashes")
        if type(entry.get("bytes_preserved")) is not bool or entry["bytes_preserved"] != (
                entry["sha256_before"] == entry["sha256_after"]):
            raise ValueError("inconsistent relocation byte-preservation claim")
        moves[old] = entry
        destinations.add(new)
    if set(moves) & destinations:
        raise ValueError("chained relocations need a separate explicit reconciliation")

    report = copy.deepcopy(json.loads(source.read_text()))
    if "relocation" in report:
        raise ValueError("already relocated report; do not silently chain provenance")
    changes = {}
    snapshot_record = None

    def move(record):
        nonlocal snapshot_record
        name = record["path"]
        if name not in moves:
            return
        entry = moves[name]
        target = quality.file_at(root, entry["new"])
        if record["sha256"] != entry["sha256_before"] or quality.sha(target) != entry["sha256_after"]:
            raise ValueError(f"stale relocation: {name}")
        method = "identical-bytes"
        if not entry["bytes_preserved"]:
            if study_before is None:
                raise ValueError(f"changed file needs a fresh review: {name}")
            original = quality.file_at(root, study_before)
            if quality.sha(original) != entry["sha256_before"]:
                raise ValueError(f"changed file is not the supplied study original: {name}")
            before, after = json.loads(original.read_text()), json.loads(target.read_text())
            if (before.get("schema") != 1 or set(before) != {
                    "schema", "label", "master", "master_sha256", "camera_origin", "scale", "layers"} or
                    not before["label"].startswith("COMPOSITION BLOCKOUT") or
                    not isinstance(before["layers"], list)):
                raise ValueError("only diagnostic departure-study paths can be reconciled")

            def moved_path(value):
                contained(root, value)
                return moves[value]["new"] if value in moves else value

            before["master"] = moved_path(before["master"])
            for layer in before["layers"]:
                layer["path"] = moved_path(layer["path"])
            if json.dumps(before, sort_keys=True) != json.dumps(after, sort_keys=True):
                raise ValueError("study changed beyond relocated paths; fresh review required")
            # Also recheck every source/export referenced inside the manifest.
            quality.records(root, [{"path": after["master"], "sha256": after["master_sha256"]}] +
                            [{"path": layer["path"], "sha256": layer["sha256"]}
                             for layer in after["layers"]], "study source/export")
            method = "departure-study-paths-only"
            snapshot_record = {"path": study_before, "sha256": quality.sha(original)}
        changes[name] = {**entry, "verification": method}
        record.update(path=entry["new"], sha256=entry["sha256_after"])

    for record in report["candidates"]:
        move(record)
    quality.records(root, report["candidates"], "candidate")
    for check in report["checks"]:
        for record in check["evidence"]:
            move(record)
        if check["evidence"]:
            quality.records(root, check["evidence"], "evidence")
    if not changes:
        raise ValueError("no reviewed files were relocated")
    report["relocation"] = {
        "source_review": {"path": report_name, "sha256": quality.sha(source)},
        "table": {"path": map_name, "sha256": quality.sha(table_path)},
        "study_before": snapshot_record,
        "files": list(changes.values()),
        "note": "Path reconciliation only. Prior findings and capture limitations remain; no new visual review or owner approval.",
    }
    return report
