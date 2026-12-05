from datetime import datetime, timezone
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import delivery
import loop


class DeliveryTests(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.config = {"schema": 1, "objective": "Deliver one route", "stop_at": "2026-12-04T04:20:00Z", "runs": ["art", "mechanics"]}
        for name in self.config["runs"]:
            plan = {"objective": name, "max_tasks": 1, "max_attempts": 2, "tasks": [{"id": name, "workflow": "artwork" if name == "art" else "mechanics", "objective": "One change", "depends_on": [], "context": [], "outputs": []}]}
            loop.initialize(plan, self.root / name, self.root)
        self.now = datetime(2026, 12, 4, 3, 30, tzinfo=timezone.utc)

    def state(self, name, status):
        path = self.root / name / "run.json"
        state = json.loads(path.read_text())
        state["tasks"][name].update(status=status, attempts=1)
        path.write_text(json.dumps(state))

    def select(self):
        return delivery.select(self.config, self.root, self.now)

    def test_owner_wait_is_not_a_global_stop_and_selection_is_read_only(self):
        self.state("art", "awaiting_owner")
        before = {p: p.read_bytes() for p in self.root.glob("*/run.json")}
        self.assertEqual(self.select()["next"], {"run": "mechanics", "task": "mechanics", "action": "begin"})
        self.assertEqual(before, {p: p.read_bytes() for p in self.root.glob("*/run.json")})
        self.assertEqual(self.select()["checkpoints"][0]["state"], "awaiting_owner")

    def test_completed_child_moves_to_next_child_without_resetting_attempts(self):
        self.state("art", "complete")
        self.assertEqual(self.select()["next"]["task"], "mechanics")
        self.assertEqual(json.loads((self.root / "art/run.json").read_text())["tasks"]["art"]["attempts"], 1)

    def test_resume_any_running_attempt_before_starting_another_child(self):
        self.state("mechanics", "running")
        self.assertEqual(self.select()["next"], {"run": "mechanics", "task": "mechanics", "action": "resume"})

    def test_deadline_precedes_ready_or_running_work(self):
        self.state("mechanics", "running")
        self.now = datetime(2026, 12, 4, 4, 20, tzinfo=timezone.utc)
        self.assertEqual(self.select()["next"]["stop"], "deadline")

    def test_global_owner_wait_and_completed_children_do_not_claim_acceptance(self):
        self.state("art", "awaiting_owner")
        self.state("mechanics", "complete")
        self.assertEqual(self.select()["next"]["stop"], "checkpoints")
        self.state("art", "complete")
        self.assertEqual(self.select()["next"]["stop"], "review")
        self.assertFalse(self.select()["delivery_accepted"])

    def test_missing_or_escaped_child_fails_instead_of_claiming_no_work(self):
        for value in ["missing", "../escape", "/tmp"]:
            self.config["runs"] = [value]
            with self.assertRaises((ValueError, OSError)):
                self.select()

    def test_wrong_checkout_duplicate_child_and_naive_deadline_fail(self):
        self.config["runs"] = ["art", "art"]
        with self.assertRaises(ValueError): self.select()
        self.config["runs"] = ["art"]
        self.config["stop_at"] = "2026-12-04T04:20:00"
        with self.assertRaises(ValueError): self.select()
        self.config["stop_at"] += "Z"
        path = self.root / "art/run.json"
        state = json.loads(path.read_text()); state["root"] = "/tmp/another-checkout"
        path.write_text(json.dumps(state))
        with self.assertRaises(ValueError): self.select()
