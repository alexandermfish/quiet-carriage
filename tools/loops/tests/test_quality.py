import copy
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import loop
import quality


class QualityTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for name in ["reference.png", "candidate.png", "motion.txt", "evidence.md"]:
            (self.root / name).write_text(f"fixture {name}")
        self.standard = {
            "schema": 1, "id": "test-pair", "version": 1, "scope": "A test pair",
            "references": [{**self.record("reference.png"), "role": "style-reference", "purpose": "Shape target"}],
            "criteria": [{"id": "edge", "group": "visual", "requirement": "No cut edge",
                          "evidence_kinds": ["native-motion"]}],
        }
        self.save("contract.json", self.standard)
        self.report = {"schema": 1, "contract_sha256": quality.sha(self.root / "contract.json"),
                       "reviewer": "test fixture; not real visual evidence",
                       "candidates": [self.record("candidate.png")],
                       "checks": [{"id": "edge", "status": "pass", "finding": "Fixture passes",
                                   "evidence": [{**self.record("motion.txt"), "kind": "native-motion", "locator": "fixture only"}]}]}
        self.save("review.json", self.report)

    def record(self, name):
        return {"path": name, "sha256": quality.sha(self.root / name)}

    def save(self, name, data):
        (self.root / name).write_text(json.dumps(data))

    def check(self):
        return quality.review(self.root, "contract.json", "review.json")

    def task(self, workflow="mechanics"):
        return {"id": "pair", "workflow": workflow, "objective": "Review pair",
                "depends_on": [], "context": [], "outputs": [],
                "quality": {"contract": "contract.json", "review": "review.json"}}

    def state(self, workflow="mechanics"):
        task = self.task(workflow)
        state = loop.initialize({"objective": "A quality gate", "max_tasks": 1, "max_attempts": 2,
                                 "tasks": [task]}, self.root / "run", self.root)
        state["tasks"]["pair"].update(status="running", attempts=1)
        return task, state

    def finish(self, state, task, verifier=lambda *_: True):
        return loop.finish(state, task, self.root / "run/pair", "evidence.md", self.root, verifier)

    def fail(self):
        self.report["checks"][0].update(status="fail", defect="vertical-cut", finding="Left edge at x10",
                                         repair="Complete the left slope; preserve interior")
        self.save("review.json", self.report)

    def test_complete_current_review_can_pass_but_art_waits_for_owner(self):
        self.assertEqual(self.check()["verdict"], "pass")
        task, state = self.state("artwork")
        self.assertTrue(self.finish(state, task))
        self.assertEqual(state["tasks"]["pair"]["status"], "awaiting_owner")

    def test_stale_candidate_reference_and_evidence_are_rejected(self):
        for name in ["candidate.png", "reference.png", "motion.txt"]:
            original = (self.root / name).read_bytes()
            (self.root / name).write_bytes(b"changed")
            with self.assertRaisesRegex(ValueError, "stale"):
                self.check()
            (self.root / name).write_bytes(original)

    def test_missing_duplicate_unknown_and_invalid_verdict_cannot_pass(self):
        for checks in [[], self.report["checks"] * 2,
                       [{**self.report["checks"][0], "id": "unknown"}],
                       [{**self.report["checks"][0], "status": "looks-good"}]]:
            report = copy.deepcopy(self.report)
            report["checks"] = checks
            self.save("review.json", report)
            with self.assertRaises(ValueError):
                self.check()

    def test_still_cannot_stand_in_for_required_motion(self):
        self.report["checks"][0]["evidence"][0]["kind"] = "native-still"
        self.save("review.json", self.report)
        with self.assertRaisesRegex(ValueError, "evidence kinds"):
            self.check()

    def test_contract_cannot_change_mid_run_even_with_rewritten_report(self):
        task, state = self.state()
        self.standard["criteria"][0]["requirement"] = "A weaker requirement"
        self.save("contract.json", self.standard)
        self.report["contract_sha256"] = quality.sha(self.root / "contract.json")
        self.save("review.json", self.report)
        with self.assertRaisesRegex(ValueError, "changed after"):
            self.finish(state, task)
        self.assertEqual(state["tasks"]["pair"]["status"], "running")

    def test_quality_failure_retries_then_stops_stagnation_without_new_budget(self):
        task, state = self.state()
        self.fail()
        self.assertFalse(self.finish(state, task))
        self.assertEqual(state["tasks"]["pair"]["status"], "pending")
        archived = self.root / "run/pair/attempt-1/artifacts/review.json"
        first = archived.read_bytes()
        state["tasks"]["pair"].update(status="running", attempts=2)
        self.report["checks"][0]["finding"] += "; still present after repair"
        self.save("review.json", self.report)
        self.assertFalse(self.finish(state, task))
        self.assertEqual(state["tasks"]["pair"]["status"], "blocked")
        self.assertEqual(state["tasks"]["pair"]["attempts"], 2)
        self.assertIn("Change repair method", state["tasks"]["pair"]["note"])
        self.assertEqual(archived.read_bytes(), first)

    def test_untested_is_blocked_and_requires_an_unblock_action(self):
        task, state = self.state()
        self.report["checks"][0].update(status="not_tested", evidence=[], finding="No GUI",
                                         repair="Obtain authorized native motion capture")
        self.save("review.json", self.report)
        self.assertFalse(self.finish(state, task))
        self.assertEqual(state["tasks"]["pair"]["status"], "blocked")

    def test_failure_requires_specific_repair_and_stable_defect(self):
        self.fail()
        for field in ["repair", "defect", "finding"]:
            report = copy.deepcopy(self.report)
            report["checks"][0][field] = ""
            self.save("review.json", report)
            with self.assertRaises(ValueError):
                self.check()

    def test_rust_gate_still_runs_and_can_prevent_completion(self):
        task, state = self.state()
        calls = []
        self.assertFalse(self.finish(state, task, lambda *_: calls.append(True) or False))
        self.assertEqual(calls, [True])
        self.assertEqual(state["tasks"]["pair"]["status"], "pending")

    def test_evidence_escape_and_symlink_escape_are_rejected(self):
        outside = self.root.parent / (self.root.name + "-outside")
        outside.write_text("outside")
        self.addCleanup(outside.unlink)
        (self.root / "link").symlink_to(outside)
        for name in ["../escape", "link", ".git/config", "/tmp/escape"]:
            self.report["candidates"][0]["path"] = name
            self.save("review.json", self.report)
            with self.assertRaises(ValueError):
                self.check()


if __name__ == "__main__":
    unittest.main()
