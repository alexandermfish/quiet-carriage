#!/usr/bin/env python3
"""Validate review evidence against a pinned quality contract; never judge taste."""
import argparse
import hashlib
import json
from pathlib import Path
import re

KINDS = {"inspection", "native-still", "native-motion", "test-log", "measurement"}


def file_at(root, name):
    if not isinstance(name, str):
        raise ValueError("quality path must be a repository-relative string")
    path = Path(name)
    if path.is_absolute() or not path.parts or any(p in {"..", ".git", ".agents", ".codex", ".aws"} for p in path.parts):
        raise ValueError(f"invalid quality path: {name}")
    result = root / path
    if not result.resolve().is_relative_to(root.resolve()) or not result.is_file():
        raise ValueError(f"missing or escaped quality file: {name}")
    return result


def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def text(value, label):
    if not isinstance(value, str) or not value.strip():
        raise ValueError(f"quality {label} needs nonempty text")


def records(root, values, label):
    if not isinstance(values, list) or not values:
        raise ValueError(f"quality {label} needs file records")
    names = set()
    for entry in values:
        if not isinstance(entry, dict):
            raise ValueError(f"invalid {label} record")
        path = file_at(root, entry.get("path"))
        if entry["path"] in names or not re.fullmatch(r"[a-f0-9]{64}", entry.get("sha256", "")):
            raise ValueError(f"duplicate path or invalid hash in {label}")
        names.add(entry["path"])
        if sha(path) != entry["sha256"]:
            raise ValueError(f"stale {label} file: {entry['path']}")


def contract(root, name):
    path = file_at(root, name)
    data = json.loads(path.read_text())
    if data.get("schema") != 1 or type(data.get("version")) is not int or data["version"] < 1:
        raise ValueError("quality contract needs schema 1 and a positive version")
    text(data.get("id"), "contract ID")
    text(data.get("scope"), "scope")
    records(root, data.get("references"), "reference")
    for entry in data["references"]:
        if entry.get("role") not in {"style-reference", "constraint", "negative-example"}:
            raise ValueError("reference needs an explicit role; negative examples are not targets")
        text(entry.get("purpose"), "reference purpose")
    criteria = data.get("criteria")
    if not isinstance(criteria, list) or not criteria:
        raise ValueError("quality contract needs criteria")
    ids = set()
    for criterion in criteria:
        name = criterion.get("id", "")
        if not isinstance(name, str) or not re.fullmatch(r"[a-z][a-z0-9-]{0,63}", name) or name in ids:
            raise ValueError("quality criterion IDs must be unique")
        ids.add(name)
        if criterion.get("group") not in {"technical", "visual", "integration"}:
            raise ValueError("criterion needs technical/visual/integration group")
        text(criterion.get("requirement"), "requirement")
        kinds = criterion.get("evidence_kinds")
        if not isinstance(kinds, list) or not kinds or not set(kinds) <= KINDS or len(set(kinds)) != len(kinds):
            raise ValueError("criterion needs distinct supported evidence kinds")
    return data, sha(path)


def review(root, contract_name, review_name, pinned=None):
    standard, identity = contract(root, contract_name)
    if pinned is not None and pinned != identity:
        raise ValueError("quality contract changed after run initialization; version a new standard")
    report = json.loads(file_at(root, review_name).read_text())
    if report.get("schema") != 1 or report.get("contract_sha256") != identity:
        raise ValueError("review must name the exact quality contract hash")
    text(report.get("reviewer"), "reviewer")
    records(root, report.get("candidates"), "candidate")
    checks = report.get("checks")
    if not isinstance(checks, list):
        raise ValueError("review needs checks")
    expected = {c["id"]: c for c in standard["criteria"]}
    seen, failures, missing = set(), [], []
    for check in checks:
        name = check.get("id")
        if name not in expected or name in seen:
            raise ValueError("unknown or duplicate reviewed criterion")
        seen.add(name)
        status = check.get("status")
        if status not in {"pass", "fail", "not_tested"}:
            raise ValueError("review status must be pass/fail/not_tested")
        text(check.get("finding"), "finding")
        evidence = check.get("evidence")
        if not isinstance(evidence, list):
            raise ValueError("each check needs an evidence list")
        if status != "not_tested" or evidence:
            # Reuse of a capture between criteria is allowed; duplication within one is not.
            records(root, evidence, "evidence")
            supplied = set()
            for entry in evidence:
                if entry.get("kind") not in KINDS:
                    raise ValueError("evidence needs a supported kind")
                text(entry.get("locator"), "evidence locator")
                supplied.add(entry["kind"])
            if status == "pass" and not set(expected[name]["evidence_kinds"]) <= supplied:
                raise ValueError(f"passing {name} lacks required evidence kinds")
        if status != "pass":
            text(check.get("repair"), "repair/unblock action")
            if status == "fail":
                text(check.get("defect"), "stable defect ID")
                failures.append([name, check["defect"]])
            else:
                missing.append(name)
    if seen != set(expected):
        raise ValueError("review must cover every criterion exactly once")
    return {"contract_sha256": identity, "review_sha256": sha(file_at(root, review_name)),
            "verdict": "fail" if failures else "not_tested" if missing else "pass",
            "failures": sorted(failures), "not_tested": sorted(missing),
            "note": "Evidence integrity and declared review only; not independent visual judgment or owner approval."}


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("contract")
    parser.add_argument("review")
    args = parser.parse_args()
    try:
        result = review(Path(__file__).resolve().parents[2], args.contract, args.review)
        print(json.dumps(result, indent=2))
        return 0 if result["verdict"] == "pass" else 1
    except (ValueError, OSError, KeyError, TypeError) as error:
        parser.exit(2, f"Quality review invalid: {error}\n")


if __name__ == "__main__":
    raise SystemExit(main())
