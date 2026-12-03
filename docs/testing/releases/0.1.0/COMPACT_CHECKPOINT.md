# 0.1.0 compact board / train animation / daylight development results

Recorded 3 December 2026. Internal prototype, not an accepted platform release. Work followed [the ordered plan](../../../engineering/IMPLEMENTATION_PLAN.md): compact board, train mechanism, daylight development tools, validation. Debug is currently on by default and can be disabled with `--no-dev`.

## Current candidate

Uncommitted Rust implementation on the existing base commit. [Exact source/asset/binary manifest](evidence/compact-candidate.json). Current runtime evidence below belongs to that executable. The [large-board checkpoint](ARRIVALS_CHECKPOINT.md), [scenery checkpoint](SCENERY_CHECKPOINT.md), and their manifests/captures/resource numbers describe earlier binaries.

| Check | Result and limit |
| --- | --- |
| Formatting / lint | PASS, warning-free all-targets Clippy. |
| Rust tests | PASS, 21: existing task/art/seam/clock cases plus wheel periodicity/coupling alignment, day-rate changes and midnight wrap, scrubbing, lighting bounds, debug gating, world/focus/motion independence and platform stop/departure motion. |
| Build / cross-check | Linux release build PASS; Windows GNU compilation check PASS. No native Windows/macOS runtime run. |
| Compact display | [Day capture](evidence/compact-day-linux.png), visually inspected: only destination and clock, 250-pixel width; no permanent settings/status tray. |
| Expanded controls / night | [Pinned night capture](evidence/compact-night-controls-linux.png), visually inspected: plain controls expand above the anchored display; notebook/board remain ungraded. This uses a diagnostic pin, not native hover input. |
| Train animation | [Two paused phases](evidence/compact-wheel-phase-linux.png), visually inspected against the day capture: wheel spokes and eccentric coupling pins change with distance. Native-scale alignment checked. No separate sprite uploads per frame. |
| Development panel | [Outside](evidence/development-day-linux.png) and [Window dusk](evidence/development-window-linux.png), visually inspected: world time, scrubber, freeze/acceleration and doubled pace selector; Window still hides the track/verge. |
| Accelerated day | [Fast world-clock capture](evidence/development-fast-day-linux.png): launched at 23:00, 3600×, scenery paused; world time advances through midnight while focus clock remains at 25:00. |
| Resource screening | [Short CPU/RSS samples](evidence/compact-resource-smoke-linux.json). 10-second samples: clock-only 0.50%, moving+debug 15.80%, fast daylight/scenery-paused 15.50% of one core; RSS about 134–135 MiB. Moving remains above the provisional <10% target. Fast daylight deliberately redraws at the animation rate; neither is a release-budget pass. Desktop input uncontrolled. |

[Commands/output/exit codes](evidence/compact-checks-linux.json). [Native capture commands and exact binary hash](evidence/compact-captures-linux.json). Cached dependencies used `CARGO_HOME=/tmp/quiet-carriage-cargo`, offline and locked Cargo. Native captures are 931×987 physical pixels on the Linux Hyprland/Wayland desktop; display scale/protocol were not independently traced. Compare resource results only with their recorded conditions, not different-sized historical samples.

## Implemented behavior

The plaque reveals controls on pointer entry and hides them on exit; its bottom anchor remains fixed. Clicking the plaque or F2 toggles a pin so keyboard users can reach its controls. Departure, ETA revisions, next-leg minutes, pause/cancel, scenery pause and pin controls live in that transient area. Native hover crossings, focus retention, Tab order and touch interactions still need human testing. The status/decision text appears with the controls; the permanent clock reads DUE on arrival.

Three debug-only paces are 1.2×/2×/3.2×: all double the previous values. Cruise starts at 2×; rate changes ease without recomputing position. Wheels and coupling rod use the same accumulated travel, so scenery pause/platform stopping freezes them. Axles are explicit normalized anchors for the current train PNG. Window has no visible train mechanism. Coach wheels, steam/exhaust, suspension, braking animation and replacement train artwork remain future art work. Some nominally solid train pixels have alpha 253–254; moving scenery can produce a slight colour change through those pixels. Fix opacity deliberately in the replacement-art pass.

The development clock starts frozen at noon. Panel rates are 0/1/60/600/3600×; 3600× traverses a day in 24 seconds. Scrubbing preserves the selected rate. F3/close hides the panel without freezing playback; the header retains world time. `--no-dev` removes the debug button/panel and gates debug changes. Diagnostic `--day-hour`, `--day-rate` and `--board-controls` support captures. Development acceleration does not shorten focus/break time, move a stopped train or complete tasks.

Lighting is a labelled scene-only tint preview: a cached translucent quad changes at world-minute boundaries, with noon unchanged. UI is drawn afterward. It does not implement authored sunset clouds, independent sky/material grading, illumination masks, moving shadows, moon/stars or a finished night palette. Those remain in [the research plan](../../../reviews/2026-12-03-time-of-day-and-speed.md). Station-specific arrivals-board themeability remains TODO.

## Remaining acceptance

No native pointer/keyboard delivery, hover flicker, accessibility, small-window resizing, long task overflow, sustained animation comfort, minimized/long-run CPU/GPU behavior or platform release acceptance is claimed. Fixed captured phases do not prove smooth motion. No new formal participant session has run. See the expanded [plan](PLAN.md) and [user protocol](USER_TESTING.md).

No saving, restart recovery, notifications, blocking, actual station scenery or desktop-wallpaper hosting was added. The ordinary native window remains the delivered host.
