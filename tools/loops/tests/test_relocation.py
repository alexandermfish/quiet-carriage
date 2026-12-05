import copy
import json
from pathlib import Path
import sys
import tempfile
import unittest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import loop
import quality
import relocation


class RelocationTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        for name in ("old", "new"):
            (self.root / name).mkdir()
        (self.root / "old/master.svg").write_text("unchanged source fixture")
        (self.root / "old/tile.png").write_text("unchanged image fixture")
        (self.root / "reference.png").write_text("fixed reference fixture")
        self.before = {
            "schema": 1, "label": "COMPOSITION BLOCKOUT fixture",
            "master": "old/master.svg", "master_sha256": quality.sha(self.root / "old/master.svg"),
            "camera_origin": 900, "scale": 0.8,
            "layers": [{"path": "old/tile.png", "sha256": quality.sha(self.root / "old/tile.png"),
                        "travel": 49.28, "padding": 1}],
        }
        self.write("old/study.json", self.before)
        self.write("before.json", self.before)
        standard = {"schema": 1, "id": "relocation-fixture", "version": 1, "scope": "Integrity only",
                    "references": [{**self.record("reference.png"), "role": "style-reference", "purpose": "Fixture"}],
                    "criteria": [{"id": "shape", "group": "visual", "requirement": "Unchanged fixture",
                                  "evidence_kinds": ["inspection"]}]}
        self.write("contract.json", standard)
        self.write("review.json", {"schema": 1, "contract_sha256": quality.sha(self.root / "contract.json"),
                                  "reviewer": "fixture", "candidates": [self.record("old/study.json"), self.record("old/tile.png")],
                                  "checks": [{"id": "shape", "status": "pass", "finding": "Fixture only",
                                              "evidence": [{**self.record("old/master.svg"), "kind": "inspection", "locator": "fixture"}]}]})
        self.task = {"id": "art", "workflow": "artwork", "objective": "Fixture",
                     "depends_on": [], "context": [], "outputs": ["old/master.svg"],
                     "quality": {"contract": "contract.json", "review": "review.json"}}
        self.state = loop.initialize({"objective": "Fixture", "max_tasks": 1, "max_attempts": 2,
                                      "tasks": [self.task]}, self.root / "run", self.root)
        self.state["tasks"]["art"].update(status="running", attempts=1)
        (self.root / "evidence.md").write_text("fixture evidence")
        loop.finish(self.state, self.task, self.root / "run/art", "evidence.md", self.root)
        self.rows = []
        for name in ("master.svg", "tile.png", "study.json"):
            old, new = f"old/{name}", f"new/{name}"
            before_hash = quality.sha(self.root / old)
            if name == "study.json":
                after = copy.deepcopy(self.before)
                after["master"] = "new/master.svg"
                after["layers"][0]["path"] = "new/tile.png"
                self.write(new, after)
            else:
                (self.root / new).write_bytes((self.root / old).read_bytes())
            after_hash = quality.sha(self.root / new)
            self.rows.append({"old": old, "new": new, "sha256_before": before_hash,
                              "sha256_after": after_hash, "bytes_preserved": before_hash == after_hash})
            (self.root / old).unlink()
        self.save_map()

    def write(self, name, value):
        (self.root / name).write_text(json.dumps(value))

    def record(self, name):
        return {"path": name, "sha256": quality.sha(self.root / name)}

    def save_map(self):
        self.write("moves.json", {"schema": 1, "files": self.rows})

    def reconcile(self):
        loop.relocate_review(self.state, self.task, self.root / "run", "moves.json",
                             "relocated.json", "before.json", self.root)

    def test_relocation_preserves_findings_owner_wait_attempts_and_originals(self):
        old_report = (self.root / "review.json").read_bytes()
        old_progress = copy.deepcopy(self.state["tasks"]["art"])
        self.reconcile()
        progress = self.state["tasks"]["art"]
        self.assertEqual(progress["status"], "awaiting_owner")
        self.assertEqual(progress["attempts"], 1)
        self.assertEqual(progress["evidence"], old_progress["evidence"])
        self.assertNotIn("owner_decision", progress)
        self.assertEqual((self.root / "review.json").read_bytes(), old_report)
        self.assertEqual(self.task["outputs"], ["new/master.svg"])
        self.assertEqual(progress["relocations"][0]["task_before"]["outputs"], ["old/master.svg"])
        self.assertEqual(quality.review(self.root, "contract.json", "relocated.json")["verdict"], "pass")
        self.assertEqual(json.loads((self.root / "relocated.json").read_text())["checks"][0]["finding"], "Fixture only")

    def test_changed_geometry_camera_or_hash_cannot_be_hidden_by_updated_table(self):
        after = json.loads((self.root / "new/study.json").read_text())
        for modified in [dict(after, scale=0.9), dict(after, camera_origin=901),
                         dict(after, master_sha256="f" * 64), dict(after, label="COMPOSITION BLOCKOUT changed")]:
            self.write("new/study.json", modified)
            self.rows[-1]["sha256_after"] = quality.sha(self.root / "new/study.json")
            self.save_map()
            with self.assertRaisesRegex(ValueError, "beyond relocated paths"):
                self.reconcile()
        self.assertEqual(self.state["tasks"]["art"]["attempts"], 1)
        self.assertFalse((self.root / "relocated.json").exists())

    def test_changed_pixels_stale_record_or_missing_original_fail(self):
        (self.root / "new/tile.png").write_text("changed art")
        with self.assertRaisesRegex(ValueError, "stale"):
            self.reconcile()
        self.rows[1]["sha256_after"] = quality.sha(self.root / "new/tile.png")
        self.rows[1]["bytes_preserved"] = False
        self.save_map()
        with self.assertRaises(ValueError):
            self.reconcile()
        (self.root / "before.json").unlink()
        with self.assertRaises(ValueError):
            self.reconcile()

    def test_manifest_needs_explicit_hash_verified_original(self):
        with self.assertRaisesRegex(ValueError, "fresh review"):
            relocation.prepare(self.root, "review.json", "moves.json")
        self.write("before.json", dict(self.before, scale=0.7))
        with self.assertRaisesRegex(ValueError, "supplied study original"):
            self.reconcile()

    def test_duplicate_paths_and_escape_cannot_redirect_evidence(self):
        rows = copy.deepcopy(self.rows)
        for bad in [rows + [rows[0]], [dict(rows[0], new="../escape")] + rows[1:],
                    [dict(rows[0], new=".git/config")] + rows[1:],
                    [dict(rows[0], new=rows[1]["new"])] + rows[1:]]:
            self.rows = bad
            self.save_map()
            with self.assertRaises(ValueError):
                self.reconcile()

    def test_external_symlink_cannot_redirect_target(self):
        outside = self.root.parent / (self.root.name + "-outside")
        outside.write_text("unchanged image fixture")
        self.addCleanup(outside.unlink)
        (self.root / "new/tile.png").unlink()
        (self.root / "new/tile.png").symlink_to(outside)
        with self.assertRaisesRegex(ValueError, "invalid relocation path"):
            self.reconcile()

    def test_changed_review_or_contract_and_overwrite_are_rejected(self):
        original = (self.root / "review.json").read_bytes()
        (self.root / "review.json").write_bytes(original + b" ")
        with self.assertRaisesRegex(ValueError, "review changed"):
            self.reconcile()
        (self.root / "review.json").write_bytes(original)
        contract = (self.root / "contract.json").read_bytes()
        (self.root / "contract.json").write_bytes(contract + b" ")
        with self.assertRaisesRegex(ValueError, "contract changed"):
            self.reconcile()
        (self.root / "contract.json").write_bytes(contract)
        (self.root / "relocated.json").write_text("do not replace")
        with self.assertRaises(FileExistsError):
            self.reconcile()
        self.assertEqual((self.root / "relocated.json").read_text(), "do not replace")

    def test_completed_or_failed_tasks_cannot_use_relocation_as_retry(self):
        for status in ("complete", "failed", "running", "pending"):
            self.state["tasks"]["art"]["status"] = status
            with self.assertRaisesRegex(ValueError, "owner-pending"):
                self.reconcile()


if __name__ == "__main__":
    unittest.main()
