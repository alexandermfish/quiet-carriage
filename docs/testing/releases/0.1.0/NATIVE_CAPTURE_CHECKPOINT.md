# Native capture checkpoint · 4 December 2026

Expected behavior: capture a bounded, reproducible native scene matrix serially, retain exact commands and source/binary/binding identities, reject stale outputs, and leave no preview process running. Capture success is evidence of rendering only; it does not accept artwork, input, motion or a journey.

Implemented `tools/testing/capture.py` using the existing Rust screenshot-and-exit path. It accepts at most eight distinct named cases, a 2–30 second per-case timeout and a fresh output directory. Every launched child has a separate process group; timeout, interruption and normal completion kill remaining group members and reap the direct child. Each capture records exit code, elapsed time, requested logical dimensions, actual PNG physical dimensions, exact command, scene distance/hour/weather and PNG SHA-256. Missing/invalid PNGs fail even after exit zero. `captures.json` is written after partial failure/interruption too. The packet records the release binary hash, Rust/shader/Cargo/map and selected runtime binding hashes. Embedded artwork is identified through the binary; those hashes do not assert a clean checkout or a build from another source revision.

Added diagnostic `--window-size WIDTHxHEIGHT`, bounded to 760–4096 × 600–2160 logical pixels. Defaults remain 1120×720 and developer tools stay enabled by default. Native/compositor scaling may change the actual PNG dimensions; even a match establishes size only and requires inspection. No compositor settings were changed.

Actual native command, from the repository root, with existing desktop access:

```sh
python3 tools/testing/capture.py test-results/screenshots/2026-12-04-harness --case station --case country --case join --case evening --case map --case minimum --case wide --case tall
```

The harness records each release-binary invocation in `test-results/screenshots/2026-12-04-harness/captures.json`. All eight PNGs were opened and inspected individually. Release binary SHA-256: `8c5e087ac836b1b6f294f869fa0ca7ba45a12210a25a83f11b87f7b40bd6a863`. Existing downland default manifest and painted PNGs were used unchanged. No diagnostic shapes or generated terrain study were activated.

| Case | Distance | Hour / weather | Requested logical size | Actual PNG | Result |
| --- | ---: | --- | --- | --- | --- |
| station | 0 | 15 / clear | 1120×720 | 931×987 | Captured; requested crop NOT_TESTED |
| country | 100 | 15 / clear | 1120×720 | 931×987 | Captured; requested crop NOT_TESTED |
| join | 430 | 15 / clear | 1120×720 | 931×987 | Captured; requested crop NOT_TESTED |
| evening | 165 | 19 / clear | 1120×720 | 931×987 | Captured; requested crop NOT_TESTED |
| map | 100 | 15 / clear | 1120×720 | 931×987 | Captured; requested crop NOT_TESTED |
| minimum | 100 | 15 / rain | 760×600 | 931×987 | Captured; requested crop NOT_TESTED |
| wide | 100 | 15 / overcast | 2560×1440 | 931×987 | Captured; requested crop NOT_TESTED |
| tall | 100 | 15 / clear | 931×987 | 931×987 | Captured; size matches, no acceptance inferred |

All processes exited zero in 2.24–2.46 seconds, with direct children reaped. `pgrep -a -x quiet-carriage` found no remaining game process afterward. The existing desktop forces the same tiled allocation; requested wide/minimum/default crop coverage remains unavailable on this compositor setup.

Observed visual defects remain open: country's middle-strip cut forms a vertical edge near x=116, repeated hedges remain recognisable, procedural clouds have a flat incompatible shape, and the large lower notes panel obscures part of the coach in this tall layout. Station platform support is a plain lower band; the evening scene is very dark. The join-at-430 sample looks continuous at this crop but cannot establish continuity along a full pass. The map renders endpoint labels and ready controls; still rendering does not establish pointer/keyboard operation. The smaller train/rail projection renders without an obvious detached wheel/rail anchor in these stills, but visual balance remains unaccepted. No active art changes were made to hide these defects.

Verification:

- PASS: one Rust boundary/rejection test for requested window sizes, including malformed/nonfinite/negative/out-of-range input.
- PASS: six Python harness tests, including real timeout kill/reap, stale-image refusal, actual-size mismatch reporting, success-without-PNG and corrupt-PNG failure, and escaped source-path rejection. Fixtures are test executables, not native game evidence.
- PASS: 20 manifest validator tests and 19 coordinator/delivery/curation/cleanup tests.
- The coordinator independently runs the fixed formatting, warning-free all-targets Clippy, all-targets Rust tests and locked offline release build; its final logs and candidate identities sit under `test-results/loops/direct-trip-delivery-pass-2026-12-04/native-capture-harness/attempt-1/`.
- NOT_TESTED: native input, resize interaction, requested minimum/wide/default crops, moving seams, thirty-minute repetition, five-minute event lifespan, complete real-time journey, destination art, CPU/GPU/memory budgets, cross-platform/accessibility or owner art acceptance. These paused samples do not prove pixel-identical repeatability across machines, drivers or rain animation frames.

Changed files: `src/app/options.rs`, `src/app/startup.rs`, the harness and its tests, engineering launch guidance and this checkpoint. Zero generation calls. No server/editor, persistent app tasks, extra route, owner art decision, commit or push.
