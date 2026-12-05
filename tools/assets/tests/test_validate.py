import hashlib
import importlib.util
from pathlib import Path
import tempfile
import unittest

from PIL import Image

MODULE = Path(__file__).resolve().parents[1] / "validate.py"
SPEC = importlib.util.spec_from_file_location("asset_validate", MODULE)
VALIDATOR = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(VALIDATOR)


class ManifestValidation(unittest.TestCase):
    def setUp(self):
        self.directory = tempfile.TemporaryDirectory()
        self.addCleanup(self.directory.cleanup)
        self.root = Path(self.directory.name)
        (self.root / "brief.md").write_text("Production fixture; no art approval.\n")
        Image.new("RGBA", (8, 4), (30, 100, 70, 255)).save(self.root / "layer.png")
        self.digest = hashlib.sha256((self.root / "layer.png").read_bytes()).hexdigest()
        self.header = ('schema = 1\nowner = "fixture"\nstatus = "draft"\n'
                       'generation_brief = "brief.md"\n')
        self.asset = f'''[assets.fields]
state = "draft"
layer = "middle"
usage = "loop"
revision = "r001"
runtime = ["layer.png"]
dimensions = [8, 4]
sha256 = "{self.digest}"
source_scale = 1.0
top_relative_to_rail = -4.0
travel_factor = 3.5
mirror = false
'''

    def check(self, text=None, usable=False):
        (self.root / "assets.toml").write_text(text if text is not None else self.header + self.asset)
        return VALIDATOR.validate("assets.toml", self.root, require_usable=usable)

    def invalid(self, text, fragment):
        report = self.check(text)
        self.assertTrue(any(fragment in error for error in report["errors"]), report)
        self.assertFalse(any(record["usable"] for record in report["assets"].values()))

    def test_draft_is_usable_but_never_promoted(self):
        before = (self.root / "layer.png").read_bytes()
        report = self.check(usable=True)
        self.assertEqual(report["errors"], [])
        self.assertEqual(report["assets"]["fields"], {"state": "draft", "usable": True})
        self.assertEqual(before, (self.root / "layer.png").read_bytes())
        self.assertNotIn("review", (self.root / "assets.toml").read_text())

    def test_planned_packet_is_valid_but_not_usable(self):
        text = self.header + '[assets.future]\nstate="planned"\nlayer="far"\nusage="placed"\n'
        self.assertEqual(self.check(text)["errors"], [])
        self.assertTrue(self.check(text, usable=True)["errors"])

    def test_planned_records_still_validate_provided_values(self):
        self.invalid(self.header + '[assets.future]\nstate="planned"\nlayer="far"\nusage="loop"\nsource_scale=nan\n', "finite")

    def test_changed_export_invalidates_hash_even_at_same_dimensions(self):
        Image.new("RGBA", (8, 4), "red").save(self.root / "layer.png")
        self.invalid(self.header + self.asset, "sha256 differs")

    def test_dimensions_and_decode_are_measured(self):
        self.invalid(self.header + self.asset.replace("[8, 4]", "[9, 4]"), "dimensions differ")
        (self.root / "layer.png").write_bytes(b"not a PNG")
        self.invalid(self.header + self.asset, "cannot decode")

    def test_png_requires_rgba(self):
        Image.new("RGB", (8, 4), "red").save(self.root / "layer.png")
        self.invalid(self.header + self.asset, "RGBA")

    def test_invalid_geometry_and_crossfade_are_rejected(self):
        for old, new, fragment in (
            ("source_scale = 1.0", "source_scale = 0.0", "positive"),
            ("source_scale = 1.0", "source_scale = true", "finite"),
            ("top_relative_to_rail = -4.0", "top_relative_to_rail = inf", "finite"),
            ("travel_factor = 3.5", "travel_factor = -1.0", "nonnegative"),
            ("mirror = false", "mirror = 1", "boolean"),
            ("dimensions = [8, 4]", "dimensions = [2305, 4]", "bound"),
            ("mirror = false", "mirror = false\nedge_overlap_fraction = 0.12", "alpha overlaps"),
        ):
            with self.subTest(new=new):
                self.invalid(self.header + self.asset.replace(old, new), fragment)

    def test_missing_export_fields_fail(self):
        self.invalid(self.header + self.asset.replace('revision = "r001"\n', ""), "missing revision")

    def test_parent_absolute_and_symlink_escape_fail(self):
        (self.root / "escape.png").symlink_to("/etc/hosts")
        for filename in ("../layer.png", "/etc/hosts", "escape.png", ".git/config"):
            with self.subTest(filename=filename):
                self.invalid(self.header + self.asset.replace("layer.png", filename), "path")

    def test_group_scene_binding_references_are_checked(self):
        for addition, fragment in (
            ('[groups]\ncountry=["absent"]\n', "unknown ID"),
            ('[scenes]\nexit=["absent"]\n', "unknown ID"),
            ('[bindings]\nfar="absent"\n', "unknown asset"),
            ('[groups]\ncountry=["fields", "fields"]\n', "duplicate IDs"),
            ('[connection]\nfrom="a"\nto="b"\nforward=["absent"]\nreverse=[]\n', "unknown ID"),
        ):
            with self.subTest(addition=addition):
                self.invalid(self.header + self.asset + addition, fragment)

    def test_ordered_middle_bindings_check_ids_duplicates_and_bound(self):
        other = self.asset.replace("assets.fields", "assets.other")
        text = self.header + self.asset + other + '[bindings]\nmiddle=["fields", "other"]\n'
        self.assertEqual(self.check(text)["errors"], [])
        for old, new, fragment in (
            ('["fields", "other"]', '["fields", "absent"]', "unknown ID"),
            ('["fields", "other"]', '["fields", "fields"]', "duplicate IDs"),
            ('["fields", "other"]', '[]', "1–8"),
            ('["fields", "other"]', '[1]', "list of IDs"),
        ):
            with self.subTest(new=new):
                self.invalid(text.replace(old, new), fragment)

    def test_geometric_overlap_checks_step_and_has_no_crossfade(self):
        text = self.header + self.asset + 'loop_step=6.0\nalternate_overlap=true\n'
        self.assertEqual(self.check(text)["errors"], [])
        self.invalid(text.replace('loop_step=6.0', 'loop_step=3.0'), "half to full")
        self.invalid(text.replace('alternate_overlap=true', 'alternate_overlap=1'), "boolean")
        self.invalid(text.replace('loop_step=6.0\n', ''), "requires loop_step")

    def test_seam_cover_checks_geographic_target_travel_and_recipe(self):
        cover = self.asset.replace('assets.fields', 'assets.tree').replace('usage = "loop"', 'usage = "seam-cover"')
        recipe = '[assets.tree.seam_cover]\nof="fields"\nseed=97\nvariants=1\nvariant=0\ndensity=0.8\n'
        text = self.header + self.asset + cover + recipe
        self.assertEqual(self.check(text)["errors"], [])
        for old, new, fragment in (
            ('of="fields"', 'of="absent"', "known middle loop"),
            ('seed=97', 'seed=-1', "unsigned"),
            ('variant=0', 'variant=1', "index"),
            ('density=0.8', 'density=nan', "finite"),
        ):
            with self.subTest(new=new): self.invalid(text.replace(old, new), fragment)
        self.invalid(self.header + self.asset + cover, "requires recipe")

    def test_stale_or_nonowner_review_cannot_approve(self):
        review = f'''[assets.fields.review]
level = "scene"
by = "owner"
note = "Explicit fixture decision, not actual project art approval"
revision = "r001"
sha256 = "{self.digest}"
'''
        text = self.header + self.asset.replace('state = "draft"', 'state = "ready"') + review
        self.assertEqual(self.check(text)["errors"], [])
        self.invalid(text.replace('revision = "r001"\nsha256', 'revision = "r000"\nsha256'), "exact export")
        self.invalid(text.replace('by = "owner"', 'by = "agent"'), "requires owner")
        self.invalid(self.header + self.asset.replace('state = "draft"', 'state = "ready"'), "scene review")

    def test_companion_mismatch_unknown_and_cycle(self):
        companion = self.asset.replace("assets.fields", "assets.mask")
        text = self.header + self.asset + 'companions=["mask"]\n' + companion
        self.assertEqual(self.check(text)["errors"], [])
        self.invalid(text + 'companions=["fields"]\n', "cycle")
        self.invalid(text.replace('top_relative_to_rail = -4.0', 'top_relative_to_rail = -5.0', 1), "mismatches top")
        self.invalid(self.header + self.asset + 'companions=["missing"]\n', "unknown ID")

    def test_usable_export_cannot_depend_on_planned_companion(self):
        self.invalid(self.header + self.asset + 'companions=["mask"]\n'
                     '[assets.mask]\nstate="planned"\nlayer="mask"\nusage="loop"\n', "not a usable")

    def test_authored_placements_require_geometry_and_known_occlusions(self):
        text = self.header + self.asset.replace('usage = "loop"', 'usage = "layered"')
        self.invalid(text, "authored placements")
        placement = '[[assets.fields.placements]]\nid="field-a"\nx=100.0\ntop_relative_to_rail=-4.0\nscale=1.0\n'
        self.assertEqual(self.check(text + placement)["errors"], [])
        self.invalid(text + placement + placement, "duplicate placement")
        self.invalid(text + placement + 'occludes=["missing"]\n', "unknown ID")
        self.invalid((text + placement).replace("scale=1.0", "scale=-1.0"), "positive")

    def test_malformed_toml_and_wrong_types_report_errors(self):
        for text in ("[", self.header + "assets=[]", self.header + "[assets]\nfields=1"):
            with self.subTest(text=text):
                self.assertTrue(self.check(text)["errors"])
        self.invalid(self.header.replace("schema = 1", "schema = 2") + self.asset, "unsupported")

    def test_existing_project_inventories_remain_readable(self):
        paths = ("docs/art/regions/london/assets.toml",
                 "docs/art/regions/interludes/london-lille/assets.toml")
        for path in paths:
            with self.subTest(path=path):
                report = VALIDATOR.validate(path)
                self.assertEqual(report["errors"], [])
                self.assertEqual(report["kind"], "inventory")
                self.assertFalse(any(record["usable"] for record in report["assets"].values()))
                self.assertTrue(VALIDATOR.validate(path, require_usable=True)["errors"])

    def test_bound_downland_packet_is_a_technical_draft_without_owner_approval(self):
        report = VALIDATOR.validate("assets/art/scenery/london-country/production/assets.toml", require_usable=True)
        self.assertEqual(report["errors"], [])
        self.assertEqual(report["kind"], "production")
        self.assertTrue(all(record["state"] == "draft" and record["usable"] for record in report["assets"].values()))


if __name__ == "__main__":
    unittest.main()
