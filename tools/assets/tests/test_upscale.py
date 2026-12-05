import importlib.util
from pathlib import Path
import tempfile
import unittest

from PIL import Image

SPEC = importlib.util.spec_from_file_location("upscale", Path(__file__).resolve().parents[1] / "upscale.py")
MODULE = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(MODULE)


class UpscaleExport(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        self.source = self.root / "source.png"

    def test_aspect_crop_original_integrity_and_repeatable_exports(self):
        Image.new("RGB", (17, 10), (30, 140, 70)).save(self.source)
        before = self.source.read_bytes()
        a = MODULE.export(self.source, self.root / "a", (34, 18))
        b = MODULE.export(self.source, self.root / "b", (34, 18))
        self.assertEqual(self.source.read_bytes(), before)
        self.assertEqual(a, b)
        self.assertEqual(a["rounded_scaled_dimensions"], [34, 20])
        self.assertEqual(a["crop_box"], [0, 1, 34, 19])
        self.assertEqual(a["generation_calls"], 0)

    def test_tiles_reconstruct_plane_and_all_guard_samples_match(self):
        im = Image.new("RGBA", (13, 9))
        im.putdata([(x * 16, y * 25, 70, 255) for y in range(9) for x in range(13)])
        im.save(self.source)
        out = self.root / "export"
        report = MODULE.export(self.source, out, (39, 27), (12, 10))
        with Image.open(out / "upscaled.png") as master:
            rebuilt = Image.new("RGBA", master.size)
            for entry in report["tiles"]:
                with Image.open(out / entry["path"]) as tile:
                    self.assertLessEqual(tile.width, 12)
                    self.assertLessEqual(tile.height, 10)
                    self.assertEqual(tile.tobytes(), master.crop(entry["source_box"]).tobytes())
                    x, y, w, h = entry["content_rect"]
                    bx, by, _, _ = entry["source_box"]
                    rebuilt.paste(tile.crop((x - bx, y - by, x - bx + w, y - by + h)), (x, y))
            self.assertEqual(rebuilt.tobytes(), master.tobytes())

    def test_hidden_transparent_rgb_does_not_bleed_into_alpha_edge(self):
        im = Image.new("RGBA", (4, 4), (255, 0, 0, 0))
        for y in range(4):
            for x in range(2):
                im.putpixel((x, y), (0, 0, 255, 255))
        im.save(self.source)
        MODULE.export(self.source, self.root / "alpha", (16, 16))
        with Image.open(self.root / "alpha/upscaled.png") as result:
            partial = [p for p in zip(*[iter(result.tobytes())] * 4) if 20 < p[3] < 235]
            self.assertTrue(partial)
            self.assertTrue(all(p[0] == 0 and p[2] >= 250 for p in partial))

    def test_existing_revisions_invalid_sizes_and_downscaling_are_rejected(self):
        Image.new("RGBA", (8, 8), "white").save(self.source)
        out = self.root / "existing"
        out.mkdir()
        with self.assertRaises(FileExistsError): MODULE.export(self.source, out, (16, 16))
        for size in [(0, 16), (-1, 16), (4, 4), (16385, 8)]:
            with self.subTest(size=size), self.assertRaises(ValueError):
                MODULE.export(self.source, self.root / "invalid", size)
        self.assertFalse((self.root / "invalid").exists())


if __name__ == "__main__":
    unittest.main()
