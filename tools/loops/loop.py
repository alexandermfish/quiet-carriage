#!/usr/bin/env python3
"""Small task ledger for an existing coding-agent session; no model/server dependency."""
import argparse
from contextlib import contextmanager
import hashlib
import json
import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time
import quality
import relocation

ROOT = Path(__file__).resolve().parents[2]
WORKFLOWS = {"research", "mechanics", "artwork", "cleanup"}
RUST_CHECKS = [
    ["cargo", "fmt", "--all", "--", "--check"],
    ["cargo", "clippy", "--offline", "--locked", "--all-targets", "--", "-D", "warnings"],
    ["cargo", "test", "--offline", "--locked", "--all-targets"],
    ["cargo", "build", "--offline", "--release", "--locked"],
]


def dump(path, value):
    temporary = path.with_suffix(path.suffix + ".tmp")
    temporary.write_text(json.dumps(value, indent=2, ensure_ascii=False) + "\n")
    temporary.replace(path)


def relative_file(root, value):
    path = Path(value)
    if path.is_absolute() or not path.parts or any(p in {"..", ".git", ".agents", ".codex"} for p in path.parts):
        raise ValueError(f"expected a repository-relative file: {value}")
    result = root / path
    if not result.resolve().is_relative_to(root.resolve()):
        raise ValueError(f"file escapes repository: {value}")
    return result


def validate(plan, root):
    if not isinstance(plan.get("objective"), str) or not plan["objective"].strip():
        raise ValueError("plan needs an objective")
    for field in ("max_tasks", "max_attempts"):
        if type(plan.get(field)) is not int or not 1 <= plan[field] <= 20:
            raise ValueError(f"{field} must be between 1 and 20")
    tasks = plan.get("tasks")
    if not isinstance(tasks, list) or not 1 <= len(tasks) <= 20:
        raise ValueError("plan must contain 1–20 tasks")
    ids = set()
    outputs = set()
    for task in tasks:
        name = task.get("id", "")
        if not isinstance(name, str) or not re.fullmatch(r"[a-z][a-z0-9-]{0,63}", name) or name in ids:
            raise ValueError(f"invalid or duplicate task ID: {name}")
        ids.add(name)
        if task.get("workflow") not in WORKFLOWS or not isinstance(task.get("objective"), str) or not task["objective"].strip():
            raise ValueError(f"invalid workflow/objective for {name}")
        for field in ("depends_on", "context", "outputs"):
            if not isinstance(task.get(field), list) or not all(isinstance(x, str) for x in task[field]):
                raise ValueError(f"{name}.{field} must be a list of strings")
        for value in task["context"] + task["outputs"]:
            relative_file(root, value)
        if "quality" in task:
            gate = task["quality"]
            if not isinstance(gate, dict) or set(gate) != {"contract", "review"}:
                raise ValueError("quality needs contract and review paths")
            quality.contract(root, gate["contract"])
            relative_file(root, gate["review"])
        for value in task["outputs"]:
            if value in outputs:
                raise ValueError(f"shared output requires one owner: {value}")
            outputs.add(value)
    pending = {t["id"]: set(t["depends_on"]) for t in tasks}
    if any(not dependencies <= ids for dependencies in pending.values()):
        raise ValueError("unknown dependency")
    while pending:
        ready = {name for name, dependencies in pending.items() if not dependencies}
        if not ready:
            raise ValueError("dependency cycle")
        pending = {name: dependencies - ready for name, dependencies in pending.items() if name not in ready}


def initialize(plan, run, root=ROOT):
    validate(plan, root)
    # A fresh directory preserves earlier evidence and prevents resetting retry budgets.
    run.mkdir(parents=True, exist_ok=False)
    state = {"version": 1, "root": str(root.resolve()), "plan": plan, "tasks": {}, "history": []}
    for task in plan["tasks"]:
        state["tasks"][task["id"]] = {"status": "pending", "attempts": 0}
        if "quality" in task:
            state["tasks"][task["id"]]["quality_contract_sha256"] = quality.contract(root, task["quality"]["contract"])[1]
        folder = run / task["id"]
        folder.mkdir()
        template = (ROOT / "tools/loops/workflows" / (task["workflow"] + ".md")).read_text()
        (folder / "workflow.md").write_text(
            f"# {task['id']}\n\nRun objective: {plan['objective']}\n\n"
            f"Task: {task['objective']}\n\n"
            f"Context: {', '.join(task['context']) or 'root AGENTS.md'}\n\n"
            f"Required outputs: {', '.join(task['outputs']) or 'evidence file'}\n\n"
            f"Attempt limit: {plan['max_attempts']}. Run task budget: {plan['max_tasks']}.\n\n"
            + (f"Quality contract: {task['quality']['contract']}\nReview output: {task['quality']['review']}\n"
               "Every criterion must pass with current evidence before technical completion; owner artwork approval remains separate.\n\n"
               if "quality" in task else "") +
            f"---\n\n{template}"
        )
    dump(run / "run.json", state)
    return state


def next_task(state):
    for task in state["plan"]["tasks"]:
        if state["tasks"][task["id"]]["status"] == "running":
            return {"task": task["id"], "action": "resume"}
    started = sum(value["attempts"] > 0 for value in state["tasks"].values())
    ready_over_budget = False
    for task in state["plan"]["tasks"]:
        progress = state["tasks"][task["id"]]
        if progress["status"] != "pending":
            continue
        accepted = {"complete", "rejected"} if task["workflow"] == "cleanup" else {"complete"}
        if not all(state["tasks"][dep]["status"] in accepted for dep in task["depends_on"]):
            continue
        if not progress["attempts"] and started >= state["plan"]["max_tasks"]:
            ready_over_budget = True
            continue
        return {"task": task["id"], "action": "begin"}
    if all(value["status"] == "complete" for value in state["tasks"].values()):
        return {"stop": "complete"}
    if ready_over_budget:
        return {"stop": "task_budget"}
    return {"stop": "waiting", "states": {key: value["status"] for key, value in state["tasks"].items()}}


@contextmanager
def locked(run):
    path = run / ".lock"
    descriptor = os.open(path, os.O_CREAT | os.O_EXCL | os.O_WRONLY, 0o600)
    try:
        os.write(descriptor, str(os.getpid()).encode())
        state = json.loads((run / "run.json").read_text())
        if Path(state["root"]).resolve() != ROOT:
            raise ValueError("run belongs to a different checkout")
        yield state
        dump(run / "run.json", state)
    finally:
        os.close(descriptor)
        path.unlink()


def check_rust(root, folder):
    environment = os.environ.copy()
    if "CARGO_HOME" not in environment and Path("/tmp/quiet-carriage-cargo/registry").is_dir():
        environment["CARGO_HOME"] = "/tmp/quiet-carriage-cargo"
    results = []
    for index, command in enumerate(RUST_CHECKS, 1):
        log = folder / f"check-{index}.log"
        print("Checking: " + " ".join(command), flush=True)
        try:
            with log.open("w") as output:
                result = subprocess.run(command, cwd=root, env=environment, stdout=output,
                                        stderr=subprocess.STDOUT, timeout=900, check=False)
            code = result.returncode
        except (OSError, subprocess.TimeoutExpired) as error:
            with log.open("a") as output:
                output.write(str(error) + "\n")
            code = -1
        results.append({"command": command, "returncode": code, "log": str(log)})
        if code:
            break
    dump(folder / "checks.json", results)
    return all(result["returncode"] == 0 for result in results)


def finish(state, task, folder, evidence, root=ROOT, verifier=check_rust):
    progress = state["tasks"][task["id"]]
    if progress["status"] != "running":
        raise ValueError("task must be running")
    files = [relative_file(root, evidence)] + [relative_file(root, p) for p in task["outputs"]]
    assessment = None
    if "quality" in task:
        gate = task["quality"]
        assessment = quality.review(root, gate["contract"], gate["review"], progress["quality_contract_sha256"])
        files += [relative_file(root, gate["contract"]), relative_file(root, gate["review"])]
    if any(not path.is_file() or not path.stat().st_size for path in files):
        raise ValueError("all required outputs and a nonempty evidence file must exist")
    attempt = folder / f"attempt-{progress['attempts']}"
    progress["evidence"] = snapshot(files, root, attempt / "artifacts")
    if task["workflow"] == "mechanics" and not verifier(root, attempt):
        progress["status"] = "pending" if progress["attempts"] < state["plan"]["max_attempts"] else "failed"
        return False
    if assessment is not None:
        history = progress.setdefault("quality_reviews", [])
        previous = history[-1] if history else None
        history.append({"attempt": progress["attempts"], **assessment})
        if assessment["verdict"] != "pass":
            stagnant = previous is not None and assessment["failures"] and previous["failures"] == assessment["failures"]
            if stagnant or assessment["verdict"] == "not_tested":
                progress.update(status="blocked", note="Change repair method: repeated defects." if stagnant else "Supply missing quality evidence; NOT_TESTED cannot pass.")
            else:
                progress["status"] = "pending" if progress["attempts"] < state["plan"]["max_attempts"] else "failed"
                progress["note"] = "Repair the recorded quality defects within the remaining attempt budget."
            return False
    progress["status"] = "awaiting_owner" if task["workflow"] == "artwork" else "complete"
    return True


def snapshot(files, root, destination):
    records = []
    for path in files:
        relative = path.relative_to(root)
        archived = destination / relative
        archived.parent.mkdir(parents=True, exist_ok=True)
        shutil.copyfile(path, archived)
        records.append({"path": str(relative), "sha256": hashlib.sha256(path.read_bytes()).hexdigest(),
                        "snapshot": str(archived)})
    return records


def relocate_review(state, task, run, map_name, report_name, study_before=None, root=ROOT):
    """Rebind an owner-pending review after a verified move, without a new attempt."""
    progress = state["tasks"][task["id"]]
    if progress["status"] != "awaiting_owner" or "quality" not in task:
        raise ValueError("only a quality-gated owner-pending review can be relocated")
    gate = task["quality"]
    original_name = gate["review"]
    if quality.sha(quality.file_at(root, original_name)) != progress["quality_reviews"][-1]["review_sha256"]:
        raise ValueError("original review changed after finish")
    identity = quality.contract(root, gate["contract"])[1]
    if identity != progress["quality_contract_sha256"]:
        raise ValueError("quality contract changed after run initialization")
    report = relocation.prepare(root, original_name, map_name, study_before)
    destination = relocation.contained(root, report_name)
    destination.parent.mkdir(parents=True, exist_ok=True)
    # An audit is an additional immutable artifact, never a replacement receipt.
    with destination.open("x") as output:
        output.write(json.dumps(report, indent=2, ensure_ascii=False) + "\n")
    assessment = quality.review(root, gate["contract"], report_name, identity)
    if assessment["verdict"] != "pass":
        raise ValueError("relocated review must preserve a passing assessment")
    original_task = json.loads(json.dumps(task))
    moves = {entry["old"]: entry["new"] for entry in report["relocation"]["files"]}
    files = [destination, quality.file_at(root, map_name)]
    if study_before:
        files.append(quality.file_at(root, study_before))
    archive = run / task["id"] / f"relocation-{len(progress.get('relocations', [])) + 1}"
    evidence = snapshot(files, root, archive / "artifacts")
    gate["review"] = report_name
    task["outputs"] = [moves.get(name, name) for name in task["outputs"]]
    progress.setdefault("relocations", []).append({"task_before": original_task, "evidence": evidence})
    progress["quality_reviews"].append({"attempt": progress["attempts"], "action": "relocate-review", **assessment})
    # Status, attempts, prior evidence and owner decisions are deliberately retained.


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    commands = parser.add_subparsers(dest="command", required=True)
    create = commands.add_parser("init")
    create.add_argument("plan", type=Path)
    create.add_argument("run", type=Path)
    for name in ("status", "next", "begin", "finish", "block", "retry", "decide", "relocate-review"):
        command = commands.add_parser(name)
        command.add_argument("run", type=Path)
        if name not in {"status", "next"}:
            command.add_argument("task")
        if name == "finish":
            command.add_argument("--evidence", required=True)
        if name in {"block", "retry", "decide", "relocate-review"}:
            command.add_argument("--note", required=True)
        if name == "decide":
            command.add_argument("--decision", choices=["accept", "revise", "reject"], required=True)
        if name == "relocate-review":
            command.add_argument("--relocations", required=True)
            command.add_argument("--review", required=True)
            command.add_argument("--study-before")
    args = parser.parse_args()
    if args.command == "init":
        initialize(json.loads(args.plan.read_text()), args.run)
    elif args.command in {"status", "next"}:
        state = json.loads((args.run / "run.json").read_text())
        if args.command == "next":
            print(json.dumps(next_task(state), indent=2))
        else:
            print(json.dumps({"objective": state["plan"]["objective"], "tasks": state["tasks"],
                              "next": next_task(state)}, indent=2))
    else:
        passed = True
        with locked(args.run) as state:
            task = next((t for t in state["plan"]["tasks"] if t["id"] == args.task), None)
            if task is None:
                raise ValueError("unknown task")
            progress = state["tasks"][args.task]
            if args.command == "begin":
                if next_task(state) != {"task": args.task, "action": "begin"}:
                    raise ValueError("task is not the next ready work")
                if progress["attempts"] >= state["plan"]["max_attempts"]:
                    raise ValueError("attempt budget exhausted")
                progress.update(status="running", attempts=progress["attempts"] + 1)
            elif args.command == "finish":
                passed = finish(state, task, args.run / args.task, args.evidence)
            elif args.command == "block":
                if progress["status"] != "running":
                    raise ValueError("only running tasks can be blocked")
                progress.update(status="blocked", note=args.note)
            elif args.command == "retry":
                if progress["status"] not in {"blocked", "failed"} or progress["attempts"] >= state["plan"]["max_attempts"]:
                    raise ValueError("task cannot retry within its attempt budget")
                progress.update(status="pending", note=args.note)
            elif args.command == "relocate-review":
                relocate_review(state, task, args.run, args.relocations, args.review, args.study_before)
            else:
                if progress["status"] != "awaiting_owner":
                    raise ValueError("task is not awaiting owner review")
                if args.decision == "revise" and progress["attempts"] >= state["plan"]["max_attempts"]:
                    raise ValueError("revision needs a new bounded plan; attempt budget exhausted")
                if args.decision == "accept" and "quality" in task:
                    gate = task["quality"]
                    current = quality.review(ROOT, gate["contract"], gate["review"], progress["quality_contract_sha256"])
                    if current["verdict"] != "pass" or current["review_sha256"] != progress["quality_reviews"][-1]["review_sha256"]:
                        raise ValueError("owner decision requires the unchanged passing reviewed candidate")
                progress.update(status={"accept": "complete", "revise": "pending", "reject": "rejected"}[args.decision],
                                owner_decision=args.decision, note=args.note)
            state["history"].append({"time": time.time(), "task": args.task, "action": args.command,
                                     "status": progress["status"], "note": getattr(args, "note", "")})
        if not passed:
            return 1
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except (ValueError, OSError, KeyError, TypeError) as error:
        print(f"loop: {error}", file=sys.stderr)
        sys.exit(2)
