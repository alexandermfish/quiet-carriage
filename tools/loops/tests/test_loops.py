import copy
import hashlib
import json
from pathlib import Path
import sys
import tempfile
import unittest

from PIL import Image

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import art_packet
import cleanup
import loop


def task(name, workflow="research", dependencies=()):
    return {"id": name, "workflow": workflow, "objective": "A bounded behavior",
            "depends_on": list(dependencies), "context": [], "outputs": []}


def plan(*tasks, budget=2):
    return {"objective": "A test milestone", "max_tasks": budget, "max_attempts": 2,
            "tasks": list(tasks)}


class CoordinatorTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)

    def test_invalid_graph_and_escaped_output_fail_before_run_creation(self):
        for value in [plan(task("a", dependencies=["a"])), plan(task("a", dependencies=["missing"]))]:
            with self.assertRaises(ValueError):
                loop.initialize(value, self.root / "run", self.root)
            self.assertFalse((self.root / "run").exists())
        value = plan(task("a"))
        value["tasks"][0]["outputs"] = ["../outside"]
        with self.assertRaises(ValueError):
            loop.validate(value, self.root)

    def test_owner_wait_does_not_block_independent_work_or_release_dependents(self):
        state = loop.initialize(plan(task("art", "artwork"), task("cleanup", "cleanup", ["art"]),
                                     task("other"), budget=3), self.root / "run", self.root)
        state["tasks"]["art"].update(status="awaiting_owner", attempts=1)
        self.assertEqual(loop.next_task(state)["task"], "other")
        state["tasks"]["other"].update(status="complete", attempts=1)
        self.assertEqual(loop.next_task(state)["stop"], "waiting")
        state["tasks"]["art"]["status"] = "rejected"
        self.assertEqual(loop.next_task(state)["task"], "cleanup")

    def test_failed_verification_retries_within_budget_and_evidence_is_required(self):
        current = task("mechanic", "mechanics")
        state = loop.initialize(plan(current), self.root / "run", self.root)
        state["tasks"]["mechanic"].update(status="running", attempts=1)
        with self.assertRaises(ValueError):
            loop.finish(state, current, self.root, "absent.md", self.root)
        (self.root / "evidence.md").write_text("Observed failures")
        for attempt, expected in [(1, "pending"), (2, "failed")]:
            state["tasks"]["mechanic"].update(status="running", attempts=attempt)
            self.assertFalse(loop.finish(state, current, self.root, "evidence.md", self.root,
                                         verifier=lambda *_: False))
            self.assertEqual(state["tasks"]["mechanic"]["status"], expected)

    def test_task_budget_does_not_prevent_repair_of_started_work(self):
        state = loop.initialize(plan(task("a"), task("b"), budget=1), self.root / "run", self.root)
        state["tasks"]["a"].update(status="pending", attempts=1)
        self.assertEqual(loop.next_task(state)["task"], "a")
        state["tasks"]["a"]["status"] = "complete"
        self.assertEqual(loop.next_task(state)["stop"], "task_budget")

    def test_art_cannot_self_approve_and_existing_run_cannot_reset_budget(self):
        current = task("art", "artwork")
        state = loop.initialize(plan(current), self.root / "run", self.root)
        state["tasks"]["art"].update(status="running", attempts=1)
        (self.root / "evidence.md").write_text("Generated studies, awaiting owner")
        self.assertTrue(loop.finish(state, current, self.root, "evidence.md", self.root))
        self.assertEqual(state["tasks"]["art"]["status"], "awaiting_owner")
        archived = Path(state["tasks"]["art"]["evidence"][0]["snapshot"])
        (self.root / "evidence.md").write_text("Later changes do not rewrite checked evidence")
        self.assertEqual(archived.read_text(), "Generated studies, awaiting owner")
        with self.assertRaises(FileExistsError):
            loop.initialize(plan(current), self.root / "run", self.root)


class PacketTests(unittest.TestCase):
    def test_originals_are_preserved_and_all_allowed_join_orientations_are_visible(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            a, b = root / "a.png", root / "b.png"
            Image.new("RGBA", (20, 10), (200, 100, 40, 128)).save(a)
            Image.new("RGBA", (20, 10), (100, 200, 40, 0)).save(b)
            original = a.read_bytes()
            result = art_packet.prepare(root / "packet", [a, b], tileable=True, mirror=True)
            self.assertEqual(len(result["joins"]), 16)
            self.assertEqual(result["candidates"][0]["alpha_range"], [128, 128])
            self.assertEqual((root / "packet/candidate-01.png").read_bytes(), original)
            self.assertEqual(a.read_bytes(), original)
            self.assertTrue(all(c["decision"] == "pending" for c in result["candidates"]))

    def test_bad_inputs_leave_no_partial_packet(self):
        with tempfile.TemporaryDirectory() as temporary:
            root = Path(temporary)
            with self.assertRaises(OSError):
                art_packet.prepare(root / "packet", [root / "absent.png"])
            self.assertFalse((root / "packet").exists())


class CleanupTests(unittest.TestCase):
    def setUp(self):
        self.temporary = tempfile.TemporaryDirectory()
        self.addCleanup(self.temporary.cleanup)
        self.root = Path(self.temporary.name)
        self.folder = self.root / "assets/art/drafts/curation/london/batch-001"
        self.folder.mkdir(parents=True)
        self.manifest = self.folder / "batch.json"
        self.file = self.folder / "rejected.png"
        self.file.write_bytes(b"reviewed bytes")
        self.entry = {"id": "a", "file": "rejected.png", "decision": "reject", "decision_by": "owner",
                      "feedback": "Wrong roof proportions", "sha256": hashlib.sha256(self.file.read_bytes()).hexdigest()}
        self.save()

    def save(self, entry=None):
        self.manifest.write_text(json.dumps({"version": 1, "candidates": [entry or self.entry], "cleanup": []}))

    def test_default_is_dry_run_and_apply_retains_provenance_and_audit(self):
        (self.folder / "PROMPTS.md").write_text("Exact prompt for rejected.png")
        self.assertTrue(cleanup.cleanup(self.root, self.manifest)["files"][0]["eligible"])
        self.assertTrue(self.file.exists())
        result = cleanup.cleanup(self.root, self.manifest, apply=True)
        self.assertEqual(len(result["deleted"]), 1)
        self.assertFalse(self.file.exists())
        self.assertTrue((self.folder / "PROMPTS.md").exists())
        self.assertEqual(len(json.loads(self.manifest.read_text())["cleanup"]), 1)
        self.assertEqual(cleanup.cleanup(self.root, self.manifest, apply=True)["deleted"], [])

    def test_current_source_or_another_packet_reference_prevents_deletion(self):
        consumer = self.root / "src"
        consumer.mkdir()
        (consumer / "scene.rs").write_text('include_bytes!("../assets/art/drafts/curation/london/batch-001/rejected.png");')
        result = cleanup.cleanup(self.root, self.manifest, apply=True)
        self.assertFalse(result["files"][0]["eligible"])
        self.assertTrue(self.file.exists())

    def test_local_links_protect_dependencies_without_confusing_batch_filenames(self):
        other = self.folder.parent / "batch-002"
        other.mkdir()
        (other / "rejected.png").write_bytes(b"a different candidate")
        (other / "batch.json").write_text('{"file": "rejected.png"}')
        self.assertTrue(cleanup.cleanup(self.root, self.manifest)["files"][0]["eligible"])
        (other / "batch.json").write_text('{"source": "../batch-001/rejected.png"}')
        self.assertFalse(cleanup.cleanup(self.root, self.manifest)["files"][0]["eligible"])

    def test_pending_revised_kept_and_unattributed_rejections_are_preserved(self):
        for decision in ["pending", "revise", "keep"]:
            entry = copy.deepcopy(self.entry)
            entry["decision"] = decision
            self.save(entry)
            self.assertEqual(cleanup.cleanup(self.root, self.manifest, apply=True)["files"], [])
        entry["decision"] = "reject"
        entry["decision_by"] = "automated-reviewer"
        self.save(entry)
        self.assertFalse(cleanup.cleanup(self.root, self.manifest)["files"][0]["eligible"])
        self.assertTrue(self.file.exists())

    def test_changed_hash_path_traversal_and_symlink_are_preserved(self):
        self.file.write_bytes(b"replacement after owner decision")
        self.assertFalse(cleanup.cleanup(self.root, self.manifest)["files"][0]["eligible"])
        entry = copy.deepcopy(self.entry)
        entry["file"] = "../outside.png"
        self.save(entry)
        with self.assertRaises(ValueError):
            cleanup.cleanup(self.root, self.manifest, apply=True)
        self.save()
        self.file.unlink()
        outside = self.root / "outside.png"
        outside.write_bytes(b"reviewed bytes")
        self.file.symlink_to(outside)
        self.assertFalse(cleanup.cleanup(self.root, self.manifest)["files"][0]["eligible"])
        self.assertTrue(outside.exists())


if __name__ == "__main__":
    unittest.main()
