# Painted cloud depth and local upscale checkpoint · 4 December 2026

The owner requested implementation and compilation of the cloud-depth and
upscaling approach. The release binary is `target/release/quiet-carriage`,
SHA-256 `32eccc3b09280aba4f223cbbf9ada6983bd5228caa8577d5cdc46fcdedc7ed06`.
It was built from the existing dirty checkout; unrelated work is preserved.

## Delivered

- Three painted cloud bands in the default native scene: medium-far, mid and
  close. Shared world cells survive resize and city/country changes. Wind and
  train displacement are independent; motion-pause freezes wind while scenic
  train stops leave it moving. Coverage changes eligibility/opacity without
  reselecting geometry. Explicit cloud textures draw behind land/train/UI.
- A compiled TOML layout separate from the image revisions and a provenance
  inventory for three unchanged candidate copies. Deep-cloud placement is an
  optional supported depth; no additional deep painted backdrop is active.
- Local Lanczos enlargement, premultiplied-alpha filtering and guarded export
  tiles. A 1672×941 study now has a 2560×1440 derivative and two runtime-bounded
  tiles. All tiles come from one enlarged plane. This used zero generation
  calls and no installed tool/model/API. It is resampling, not AI enhancement.

## Verification

[Machine record and test log](../../../../test-results/verification/cloud-depth-upscale-2026-12-04/verification.json):
fmt PASS; warning-free Clippy PASS; **78 Rust tests PASS**; **24 Python asset
tests and 6 capture tests PASS**; offline locked release build PASS. Tests
cover cloud identity through resize, independent motion coefficients, culling
over simulated thirty-minute travel, shared quad budgets, shader validation,
texture provenance, stop/pause clock separation, alpha-edge resampling,
original preservation and exact reconstruction from padded tiles. Actual
derivative source/tile hashes, every guard sample and full reconstruction PASS.

Sandbox captures failed because Wayland was unavailable. With approved desktop
access, [final native captures](../../../../test-results/screenshots/2026-12-04-painted-clouds-final/captures.json)
all succeeded and exited. Country/day, evening and overcast were inspected.
All actual captures are **931×987** despite 1120×720 or 2560×1440 requests.
The first native pass exposed low/washed-out cloud placement; the final build
raises the banks and retains their paint volume. The fair-weather principal
bank is large and partly enters from the left/top, while high coverage adds
distinct overlapping banks. Evening grading darkens the painted volume;
terrain and UI retain their own draw order. Baked lighting remains a draft
limitation and the current overcast interpretation still has blue openings.

Ten actual native [motion frames](../../../../test-results/screenshots/2026-12-04-painted-clouds-motion)
span **11.984 seconds**, travel **203.725→251.357**, all at931×987. Frames0,4,9
were inspected: the nearer cloud moves left faster than the principal and
distant banks, with coherent overlap and no visible rectangle in those samples.
This sampled sequence is not full-frame-rate, long-repeat or input acceptance.
Every preview exited; no game process remained.

The [1440p derivative](../../../../assets/art/scenery/transitions/london--london-country/candidates/outskirts-paint/batch-001/derivatives/lanczos-1440-r001/upscaled.png)
and both tile exports were inspected. Broad paint and geometry are retained;
the regular house sequence remains an art defect. This flattened study is not
activated as scenery. Its original and pinned failed v1 receipt remain intact.

NOT_TESTED: actual native1440p/wide/minimum crops, live resize/stop/input,
thirty-minute visual repetition, CPU/GPU/RSS budgets, AI upscaling, authored
weather-family selection/lighting masks, and owner acceptance. Existing terrain
seam/composition defects are not resolved by this cloud change.
