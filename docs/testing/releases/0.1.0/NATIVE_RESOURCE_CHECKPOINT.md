# Native sizing and resource checkpoint · 4 December 2026

Internal diagnostic checkpoint, not scene or release acceptance. The owner
requested a 30-minute development pass at 23:26 UTC, bounded to 23:56 UTC.
The [one-task plan](../../../../tools/loops/native-verification-pass.json)
preserves all older runs/budgets. No runtime Rust, shader, source image or
active asset changed in this pass; no generations were made.

## Delivered tooling

[Native diagnostics](../../../../tools/testing/README.md) now include a bounded
Linux CPU/RSS probe and opt-in Hyprland capture sizing. The adapter floats and
resizes only the freshly launched child PID, records before/after geometry,
refuses ambiguous windows and never falls back to the active window. Failures,
timeouts and interruption reap the preview. Stale PNG/log/sidecar outputs are
refused. It changes no desktop configuration or persistent rule.

The process probe separates successful measurement from performance verdicts.
It saves raw counters, monotonic timestamps, process start identity, binary and
source hashes, warmup/measurement durations and cleanup. Capture encoding is
excluded. The tests cover real child cleanup and early exit, interruption,
setup timeout, stale evidence, counter parsing/identity and one-core CPU units.
**20 diagnostic Python tests PASS**; CI now discovers this suite alongside the
existing loop and asset suites. Fixed Rust fmt/Clippy/tests/release results are
recorded independently by the coordinator in the
[attempt checks](../../../../test-results/loops/native-verification-2026-12-04/native-verification/attempt-1/checks.json).
These tooling checks do not convert the visual/performance findings below into
passes.

## Candidate and environment

All native evidence uses release binary SHA-256
`5a99cf1da6070616dc4ad2d9b620755b7da4cd29b651e83d5898eb9bdcedf274`,
the preceding sky/train/verge candidate. Repository is dirty; per-source and
binding hashes are retained in the packets, rather than relying on a commit.
Arch Linux, native Wayland (preview `xwayland=false`), Hyprland 0.56.2;
1920×1080 eDP display, scale 1, approximately 60 Hz; Intel i7-8565U and Intel
UHD Graphics 620 (PCI 8086:3ea0). The preview opened `/dev/dri/renderD128`,
whose device IDs match that Intel device. This is device-access evidence,
not GPU timestamp or memory accounting.

The previous 931×987 crop was compositor tiling. PID-scoped floating yielded
actual **1120×720, 760×600, 931×987 and 2560×1440** buffers. A 1440p buffer
extends beyond this physical 1080p display: native render/crop coverage is now
exercised, but physical full-screen 1440p display presentation remains untested.

## Resource measurements

No compilation, screenshots or profiling ran inside these sampling intervals.
Other desktop applications remained open; background system load was not
controlled. Five-second warmup, exact offline cloud cover, scene offset 200,
15:00 light, developer panel off, native 1120×720 window. CPU is percentage of
one logical core. Values are descriptive samples, not confidence intervals.

| Condition | Sample | CPU | RSS range | Target finding |
| --- | ---: | ---: | ---: | --- |
| Paused, full cloud | 30.00 s | 0.00% | 165.30 MiB | CPU/RSS pass in this sample |
| Moving, half cloud | 30.00 s | 9.33% | 165.41 MiB | CPU/RSS pass in this sample |
| Moving, full cloud | 30.00 s | 9.90% | 165.54 MiB | CPU/RSS pass, marginal CPU headroom |
| Moving, full cloud repeat | 60.00 s | **10.38%** | 165.04 MiB | **CPU target FAIL**; RSS pass |

Zero CPU means no additional ticks at the counter resolution, not mathematically
zero work. RSS stayed constant within each measured interval; minimize/restore
cycles and long-term growth were not tested. The repeat crosses the existing
10% target, so this checkpoint does **not** establish a moving CPU pass.
Do not attribute the difference to the ceiling shader from CPU samples alone.
GPU execution time, frame pacing and input latency remain NOT_TESTED.

[First measurements](../../../../test-results/performance/2026-12-04-sky-native/resources.json)
· [60-second repeat](../../../../test-results/performance/2026-12-04-sky-repeat/resources.json).
The first packet predates metadata/overwrite hardening of the harness; its
sampling math/commands are unchanged. The repeat retains final sampling-tool
identities. A two-second smoke probe was used only to validate window sizing,
not performance. Attempted 15-second `perf record` attachment failed with
performance-counter permission denial; the
[exact error](../../../../test-results/performance/2026-12-04-cpu-profile/perf-record.log)
and [probe receipt](../../../../test-results/performance/2026-12-04-cpu-profile/profile.json)
are preserved. No kernel settings or capabilities were changed. There is no
successful profile and no identified CPU hotspot.

## Native inspection

[Eight independent stills](../../../../test-results/screenshots/2026-12-04-native-sized/captures.json)
all match their requested sizes and were individually inspected. Normal and
wide half coverage show substantial painted banks/open sky; full coverage
fills the sky without broad blue gaps. At minimum size the notebook obscures
much of the coach, although its text and input remain inside the window.
Wheels sit on the rail in the inspected views; wide grass tips stay below the
mechanism and interface.

**Whole-scene continuity still FAILS.** The 1440p city edge visibly cuts the
brick buildings, wall and ground straight into country. Far hill and middle
field tiles expose rectangular joins and repeated recognizable shapes. The
bottom support extension produces a stretched vertical texture band in tall
views. More cloud forms are still needed; available banks repeat recognizably.
These are existing defects revealed clearly by wider native review, not fixed
by the sizing tool. No artwork approval is inferred.

[Live paused resize](../../../../test-results/screenshots/2026-12-04-live-resize/resize.json):
five captures in one process, 1120×720 → 760×600 → 2560×1440 → 931×987 →
1120×720, all individually inspected. Travel held at 200 and speed at zero.
The return image is **byte-identical** to the initial image (SHA-256
`897adf8c16fc4c8bb65282fe3046b71376b7eda67d6b599dc0ac1130527cad58`).
This proves paused layout/state preservation for that sequence, not pointer
resize usability, scenic braking or resume behavior.

[Wide moving sequence](../../../../test-results/screenshots/2026-12-04-wide-motion/motion.json):
20 actual 2560×1440 frames, elapsed 1.953–23.726 s, travel 203.829–293.209.
Frames 0, 6, 12 and 19 were inspected separately: train drift remains visible,
rail contact holds, terrain/cloud depths move, and passing grass appears briefly
(frame 12) then clears. Terrain seams remain conspicuous. PNG write/readback
makes these sparse samples; no fixed-FPS smoothness or GPU-performance claim.

All previews exited or were terminated/reaped by the harness. The helper scripts
and exact commands for resize, moving captures and the failed CPU profile are
in the [run directory](../../../../test-results/loops/native-verification-2026-12-04).

## Next work and limits

Prioritize the composed outskirts handoff and compatible finished terrain
edges before expanding the library. Use these actual wide crops as negative
examples, preserving the older pinned standards/reviews. Investigate moving
CPU cost with an available profiler or explicit render timing before choosing
an optimization; CPU counters do not measure the nine-sample cloud shader.

Still NOT_TESTED: native interactive scenic braking/resume, general keyboard
and pointer acceptance, minimized behavior, physical 1440p display, GPU timing
and memory, full-frame-rate motion, a complete trip/30-minute repetition,
Windows/macOS and participant testing. Owner choices about grass, expanded
cloud composition, terrain and city transition remain pending. Zero image
calls, no asset replacement, route/persistence/roadmap expansion, subagents,
commit, push or automation resumption.
