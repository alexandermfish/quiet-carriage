#!/usr/bin/env python3
"""Read-only delivery selection across child ledgers; the app scheduler wakes the agent."""
import argparse
from datetime import datetime, timezone
import json
from pathlib import Path

import loop

ROOT = Path(__file__).resolve().parents[2]


def select(config, root=ROOT, now=None):
    if config.get("schema") != 1 or not isinstance(config.get("objective"), str) or not config["objective"].strip():
        raise ValueError("delivery session requires schema 1 and an objective")
    deadline = datetime.fromisoformat(config["stop_at"].replace("Z", "+00:00"))
    if deadline.tzinfo is None:
        raise ValueError("stop_at must include a timezone")
    runs = config.get("runs")
    if not isinstance(runs, list) or not 1 <= len(runs) <= 8 or len(set(runs)) != len(runs):
        raise ValueError("delivery session needs 1–8 distinct child run paths")
    candidates, waits, summaries = [], [], []
    for name in runs:
        path = loop.relative_file(root, name)
        state = json.loads((path / "run.json").read_text())
        if Path(state["root"]).resolve() != root.resolve():
            raise ValueError(f"child belongs to a different checkout: {name}")
        loop.validate(state["plan"], root)
        # Never initialize, reset, begin or finish a child from this selector.
        action = loop.next_task(state)
        summaries.append({"run": name, "next": action})
        if "task" in action:
            candidates.append({"run": name, **action})
        waits.extend({"run": name, "task": task, "state": value["status"]}
                     for task, value in state["tasks"].items()
                     if value["status"] in {"awaiting_owner", "blocked", "failed"})
    result = {"objective": config["objective"], "stop_at": config["stop_at"],
              "children": summaries, "checkpoints": waits, "delivery_accepted": False}
    now = now or datetime.now(timezone.utc)
    if now.tzinfo is None:
        raise ValueError("current time must include a timezone")
    if now >= deadline:
        result["next"] = {"stop": "deadline", "note": "No new work; finish already-running verification safely and pause the observed automation."}
    elif candidates:
        # A running attempt anywhere wins over a fresh task, preserving serial work.
        result["next"] = next((c for c in candidates if c["action"] == "resume"), candidates[0])
    elif waits:
        result["next"] = {"stop": "checkpoints", "note": "All approved independent work is exhausted; report specific waits, do not infer delivery acceptance."}
    else:
        result["next"] = {"stop": "review", "note": "Child work is complete; inspect the integrated delivery criteria before declaring success. Do not invent another budget."}
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("session", type=Path)
    args = parser.parse_args()
    try:
        config = json.loads(args.session.read_text())
        print(json.dumps(select(config), indent=2))
    except (ValueError, KeyError, TypeError, OSError) as error:
        parser.exit(1, f"Delivery selection failed: {error}\n")


if __name__ == "__main__":
    main()
