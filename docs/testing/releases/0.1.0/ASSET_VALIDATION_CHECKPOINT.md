# Asset validation checkpoint · 4 December 2026

This checkpoint covers development tooling, not a new renderer or art acceptance. The native application remains Rust. [Production contract](../../../art/ASSET_MANIFEST.md) · [Implementation](../../../../tools/assets/validate.py).

`tools/assets/validate.py` reads repository-relative TOML manifests without modifying files. Legacy London, London–Lille and downland manifests remain inventories; planned IDs and exported file references are checked without declaring those packets usable production. Version 1 validates exact PNG dimensions/hash, RGBA mode, bounded export size, finite registration, scale/travel, groups/scenes/bindings, aligned acyclic companions, authored placements and exact-revision owner review. Production crossfade fractions are rejected. A valid draft can be previewed; it is never automatically promoted to ready. `--require-usable` rejects planned/inventory packets.

Verification on this checkpoint:

- PASS: `python3 -m unittest discover -s tools/assets/tests -v`, 16 tests, including changed PNG bytes at unchanged size, invalid geometry, missing files, path/symlink escape, bad group/scene/binding references, companion mismatch/cycle/planned dependency, duplicate placements and stale/non-owner review.
- PASS: current three manifests validate as inventories; the tests assert all remain unusable production and reject `--require-usable`.
- CI configuration now runs the validator tests and current-inventory check alongside the existing development-loop tests. Hosted CI execution is NOT_TESTED locally.
- Fixed Rust gates are run by coordinator `finish`; their command logs and outcomes are retained under `test-results/loops/asset-pipeline-pass-2026-12-04/asset-validation/attempt-1/`. Their completion is recorded in the handoff after the gate returns.
- NOT_TESTED: native visual seam/alpha/crop/motion review. No renderer or PNG export was changed. The owner requested the running game closed; it remains closed. Validation cannot establish physical geography or visual quality.

The existing downland inventory still records the older 12% shader crossfade. It has deliberately not been relabelled production-ready. The owner's later no-fade, layered-composition direction supersedes that approach. Runtime binding and removal of that transition need coordinated Rust/WGSL/manifest changes in the next task; multiple compatible regional middle pieces are still absent. This checkpoint does not claim that repeated middle scenery is solved.

No image generation calls, asset deletion, owner acceptance, route expansion or roadmap changes occurred. Python requires the existing Pillow development dependency, now documented for both art packets and validation.
