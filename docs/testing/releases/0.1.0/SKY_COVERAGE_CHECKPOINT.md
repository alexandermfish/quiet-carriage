# Painted cloud coverage checkpoint · 4 December 2026

Owner-authorized post-reset continuation; old automation and budgets remain unchanged.

At 50% coverage, larger distant banks remain fully painted rather than faint stamps.
At 100%, an overlapping painted ceiling fills the entire sky behind the independent
medium-far/mid/close banks. The ceiling normalizes alpha-weighted colour samples of
the unchanged existing overcast candidate; a bounded edge kernel prevents cell cuts.
No mirrored source edges or procedural cloud lobes. A stable per-depth asset pool
varies existing bank silhouettes without reselection on coverage or resize.

`--cloud-cover 0…100` is an exact offline diagnostic; it disables live weather fetches.
Cloud wind remains separate from journey motion. Existing scene/light/focus state
is unchanged. The deep ceiling uses one quad and nine texture samples per pixel;
four bounded cloud textures total 24 MiB per decoded RGBA8 copy. Performance is
unmeasured. No new generation calls. All originals and draft status are retained.

## Actual native inspection

[Five actual stills](../../../../test-results/screenshots/2026-12-04-sky-coverage-native/captures.json):
50%, 100%, later-travel requested-wide 100%, twilight and night. All inspected.
The half view has a large left/central bank and open blue sky to the right; full
coverage has painted forms throughout the sky with no large blue holes or texture
rectangles. Land, train and UI remain readable in daytime. Night retains existing
dark landscape grading. The desktop forced **931×987**, including the requested
2560×1440 case: native 1440p and the requested landscape crops remain NOT_TESTED.

[Motion/accounting](../../../../test-results/loops/sky-motion-pass-2026-12-04/cloud-measurements.json):
ten actual frames spanning 13.277 seconds, travel 203.725…256.850; frames 0/5/9
inspected. Near banks cross the distant ceiling at a greater rate; no bank jump or
rectangular boundary is visible in these samples. This is sampled movement, not
full-frame-rate, long-repeat or live-control acceptance. Every preview exits.
Initial sandbox previews failed with NoCompositor; authorized desktop captures succeeded.

## Verification and limits

The first alpha-support test exposed empty samples in the ceiling grid; the revised
registered sample span and zero-edge kernel pass the focused source-alpha check.
Full verification is recorded in the coordinator attempt logs and review report.
An unrestricted-thread test run was interrupted (exit 143); the final gate uses
`RUST_TEST_THREADS=2` to bound concurrent image decoding, with the same required tests.
[Bounded run](../../../../test-results/loops/sky-motion-pass-2026-12-04/run.json).

Owner art approval remains separate. The source palette/lighting is baked, the
library is still small, and existing terrain seams are not repaired by this change.
No full journey, 30-minute visual repetition, live input/resize, native 1440p,
performance or Windows/macOS check is claimed.
