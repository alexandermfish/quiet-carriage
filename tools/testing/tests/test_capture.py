import importlib.util
import os
from pathlib import Path
import tempfile
import sys
import unittest
from unittest.mock import patch

sys.path.insert(0, str(Path(__file__).parents[1]))

SPEC = importlib.util.spec_from_file_location("capture", Path(__file__).parents[1] / "capture.py")
capture = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(capture)


class CaptureTests(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory()
        self.addCleanup(self.temp.cleanup)
        self.directory = Path(self.temp.name)
        self.binary = self.directory / "fixture"

    def fixture(self, body):
        self.binary.write_text("#!/usr/bin/env python3\n" + body)
        self.binary.chmod(0o700)

    def test_real_timeout_kills_and_reaps_child(self):
        self.fixture("import time\ntime.sleep(30)\n")
        result = capture.capture_case(self.binary, self.directory, "country", 0.1)
        self.assertEqual(result["status"], "FAILED")
        self.assertEqual(result["error"], "capture timed out")
        self.assertTrue(result["child_reaped"])
        with self.assertRaises(ProcessLookupError):
            os.kill(result["pid"], 0)

    def test_output_mismatch_is_recorded_without_crop_acceptance(self):
        self.fixture("import sys\nfrom PIL import Image\nImage.new('RGBA', (7, 9)).save(sys.argv[sys.argv.index('--capture')+1])\n")
        result = capture.capture_case(self.binary, self.directory, "country", 5)
        self.assertEqual(result["status"], "CAPTURED")
        self.assertEqual(result["actual_pixel_size"], [7, 9])
        self.assertEqual(result["requested_crop"], "NOT_TESTED_SIZE_MISMATCH")
        self.assertTrue(result["child_reaped"])
        self.assertEqual(len(result["sha256"]), 64)

    def test_failed_window_setup_kills_the_owned_child(self):
        self.fixture("import time\ntime.sleep(30)\n")
        with patch.object(capture, 'floating_size', side_effect=RuntimeError('size refused')):
            result = capture.capture_case(self.binary, self.directory, 'country', 2, float_window=True)
        self.assertEqual(result['status'], 'FAILED')
        self.assertIn('size refused', result['error'])
        self.assertTrue(result['child_reaped'])
        with self.assertRaises(ProcessLookupError):
            os.kill(result['pid'], 0)

    def test_existing_image_is_not_reused(self):
        (self.directory / "country.png").write_bytes(b"stale")
        self.fixture("raise SystemExit(0)\n")
        with self.assertRaises(FileExistsError):
            capture.capture_case(self.binary, self.directory, "country", 1)

    def test_stale_native_sidecar_is_not_reused(self):
        (self.directory / 'country.json').write_text('{"travel": 999}')
        self.fixture('raise SystemExit(0)\n')
        with self.assertRaises(FileExistsError):
            capture.capture_case(self.binary, self.directory, 'country', 1)

    def test_success_exit_without_png_is_failure(self):
        self.fixture("raise SystemExit(0)\n")
        result = capture.capture_case(self.binary, self.directory, "country", 1)
        self.assertEqual(result["status"], "FAILED")
        self.assertIn("error", result)

    def test_bad_png_is_failure_even_with_success_exit(self):
        self.fixture("import sys\nfrom pathlib import Path\nPath(sys.argv[sys.argv.index('--capture')+1]).write_bytes(b'not PNG')\n")
        result = capture.capture_case(self.binary, self.directory, "country", 1)
        self.assertEqual(result["status"], "FAILED")

    def test_source_manifest_cannot_hash_an_escaped_runtime_path(self):
        manifest = self.directory / "assets.toml"
        manifest.write_text('[bindings]\nfar="far"\nmiddle="middle"\n[assets.far]\nruntime=["../secret"]\n[assets.middle]\nruntime=[]\n')
        with self.assertRaises(ValueError):
            capture.identities(self.directory, manifest)


if __name__ == "__main__":
    unittest.main()
