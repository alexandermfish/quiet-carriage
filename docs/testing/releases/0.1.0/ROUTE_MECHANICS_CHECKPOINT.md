# Route mechanics and development loops checkpoint

Recorded 4 December 2026 on Linux. Pulled `prototyping-and-compatibility` to `cb07441` before this work; this candidate is an uncommitted working tree on that baseline. The owner subsequently specified London → Lille, configurable universe topology and core-first scope. Earlier London–Bellweather labels in the immutable initial run are superseded by that direction; historical lore is retained.

## Implemented

- Optional native two-point map, board control, F4 toggle and Esc close. Its endpoints and destination board read the selected route snapshot.
- Game-readable [`assets/routes/map.json`](../../../../assets/routes/map.json) with stable places, displayed names, real-city references, asset-set references, directed links and explicit universe link lists. Invalid maps fail at startup. `--map`, `--universe` and `--route` select at launch; embedded defaults support a standalone binary.
- Directed path queries prove a later fixture can insert a city and remove the direct connection. The production map still has one London → Lille leg. Editing a source map cannot alter a selected in-flight snapshot.
- Monotonic focus-leg progress through ETA revisions, timer pauses, arrival and new-leg reset. It measures completion of the chosen focus leg, rather than physical distance; it continues during a scenic stop.
- A four-second scenic brake and eased resumption, preserving integrated travel and the independence of focus/world/weather clocks. The immediate scenery pause remains available.
- A pure 300-second scenic-event clock that holds when presentation is stopped, finishes once and skips too-short intervals. No live random-event scheduler or event art is integrated.
- After owner feedback on the first capture, split the rejected mirrored country painting into far-ridge and middle-field generated drafts, with independent travel factors (0.8 and 3.5), no terrain reflection and same-orientation 12% edge overlaps. Source artwork is retained and exact prompts recorded. Broad layer normals replace periodic relighting of the whole painting. This is a working visual correction, not approved art or a full 3D stage.
- A bounded session coordinator with research/mechanics/artwork/cleanup workflows, task and attempt budgets, evidence snapshots and fixed Rust verification gates. Art always waits for owner curation. Cleanup requires explicit owner rejection and defaults to dry-run. The helper is not an unattended agent service.

## Verification performed

| Check | Result |
| --- | --- |
| `cargo fmt --all -- --check` | PASS |
| `cargo clippy --offline --locked --all-targets -- -D warnings` | PASS |
| `cargo test --offline --locked --all-targets` | PASS: 44 Rust tests |
| `cargo build --offline --release --locked` | PASS |
| `python3 -m unittest discover -s tools/loops/tests -v` | PASS: 12 development-tool tests |
| Repository skill `quick_validate.py tools/loops` | PASS |
| Invalid route, unknown universe, missing explicit map through release CLI | PASS: nonzero exits with specific errors, before window startup |
| Native platform/map and separated country noon/middle-wrap/twilight far-wrap captures | Captured and visually inspected at 931 × 987; labels, progress line and controls fit. Reflected ridge removed; static boundary views are not moving seam acceptance. |
| Native keyboard/input, full moving ride, five-minute viewing, resize/accessibility | NOT_TESTED in this checkpoint |
| Current candidate on Windows/macOS | NOT_TESTED |

Release resource screening on this Linux session, five-second warm-up followed by 30-second process samples: immediate-paused averaged 0.0% of one logical CPU core at 131.5 MiB RSS; moving averaged 9.9% at 132.0 MiB RSS, with no material RSS growth during the sample. `resources.json` records exact intervals and the tested binary hash. No compilation ran during sampling. GPU adapter, GPU time/memory, input response and minimize/restore behavior were not identified/measured. Moving CPU is near the provisional 10% target, so this provides little demonstrated headroom for additional lighting/effects and does not establish full release acceptance.

Rust commands used the cached Cargo home `/tmp/quiet-carriage-cargo`. CI also runs the development-tool tests; configured CI does not establish remote platform results. Tests include map wiring and graph replacement, keyboard message handling, braking/standstill/resume, focus independence, progress retiming, finite event timing, bounded coordinator retries, curation joins and reference-aware cleanup against temporary fixtures. No project art was deleted.

The depth follow-up adds a regression for separate landscape travel, draw order and absence of landscape reflection. It does not prove that source contours or every crop are artistically correct.

Native capture commands, both exit 0:

```sh
target/release/quiet-carriage --no-dev --paused --route-map --scene-time 0 --capture test-results/loops/first-journey/journey-mechanics/map-platform-lille.png
target/release/quiet-carriage --no-dev --paused --route-map --scene-time 100 --day-hour 12 --capture test-results/loops/first-journey/journey-mechanics/map-countryside-lille.png
```

These captures show a stationary diagnostic scene with zero leg progress, not a completed journey or proof of animation quality. No artwork approval is implied. The earlier Bellweather-labelled capture is superseded. Local `test-results/loops/first-journey/journey-mechanics/candidate.json` records binary/source/map/capture hashes and CLI outputs. The coordinator records fixed-gate logs and archived evidence under `attempt-1/` when completing the task; `run.json` preserves task state. These ignored local artifacts should be retained separately if the checkout is cleaned.

Additional depth-preview captures use the same flags at scene time `100`/hour `12` (`depth-noon.png`), `620`/hour `12` (`depth-middle-wrap.png`) and `2352`/hour `18` (`depth-far-wrap-twilight.png`). The pre-depth `map-countryside-lille.png` is the rejected mirrored view, retained as before evidence. See [generation provenance](../../../../assets/art/scenery/london-country/production/source/downland-prototype/r001/PROMPTS.md) and the [lighting assessment](../../../art/DEPTH_LIGHTING_REVIEW.md).

Matching-light before/after captures at `2350` and `2352`, hour `12`, were also inspected (`depth-before-far-wrap.png`, `depth-after-far-wrap.png`). They show no reflected ridge or visible jump in the examined distant repeat. This is one static boundary comparison, not acceptance of all joins or a sustained moving review. Night, wide/tall resize, every middle-layer repeat and five-minute actual viewing remain open. The current procedural clouds remain rejected.

Post-gate pipeline review found that the overlap's tile width stretched source proportions. The follow-up shortens the repeat period to the non-overlapped width and tests equal horizontal/vertical source scale. The earlier 2350/2352 captures and resource sample describe the pre-correction binary, whose hash is retained; they are historical evidence, not final repeat-boundary/resource acceptance. Fixed Rust checks are rerun under `journey-mechanics/post-review/`. The original coordinator completion and evidence snapshots are retained without resetting its two-task budget.

All four post-review Rust gates passed (44 tests). `post-review/final-native.png` captures the final checked binary at scene time `2069`, hour `12`, with the map open; it was inspected at 931 × 987. `candidate.json` records the final source/asset/binary hashes and preserves the differing historical capture identities. Final sustained-resource profiling and moving seam acceptance remain open.

## Scope and next work

The map contracts are usable foundations; **the polished direct trip is not finished**. Rendering still uses the existing embedded London/countryside textures. Manifest-based texture swapping, a Lille regional packet, a distinct arrival platform and complete native ride verification remain to be done. The template for later runs now targets Lille destination studies rather than redundant London calibration; the already-initialized run retains its original plan for audit. It is limited to the two started tasks, so artwork was not started by silently resetting its budget.

Next: review the [artwork tooling assessment](../../../art/ARTWORK_TOOLING_REVIEW.md), research the Lille destination packet, prepare a bounded composition batch for owner review, then integrate the selected destination and test the full direct journey. Test a local repair and neighboring-panel join before committing to further asset tooling. Keep final art, companions, registration and runtime placements separately revisioned. [Proposed improvements](../../../features/PROPOSED_IMPROVEMENTS.md) collect station markers, encounters, upgrades and future refinements; they have not been added to the roadmap or runtime.
