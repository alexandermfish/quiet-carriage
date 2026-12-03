# Superseded large arrivals-board checkpoint results

Recorded 3 December 2026. Internal prototype, not an accepted platform release. The current candidate adds an arrivals-board journey clock, explicit ETA adjustments, optional station breaks, code-drawn notebook paper and three scenery paces. Time-of-day lighting and station-specific board skins are proposed/TODO, not delivered.

## Candidate and evidence

Uncommitted Rust implementation on base `6aa8478760bf9b0024e71b3c7ad02f71fde8a609`. [Exact binary/source hashes](evidence/eta-candidate.json). The earlier [scenery checkpoint](SCENERY_CHECKPOINT.md) and its candidate/automated/seam evidence identify the previous binary; they are historical, not current performance or acceptance results.

| Check | Result / limits |
| --- | --- |
| Formatting, Clippy | PASS; warning-free all-targets lint. |
| Rust tests | PASS, 14. Includes clock deadlines, delayed ticks, pause/resume, configuration versus committed leg, explicit ±5 minute ETA revision and bounds, stop/break/manual departure, continue without break, scenery/task independence and pace integration. Existing art, tasks and scrolling tests still pass. |
| Release build | PASS on Linux. |
| Windows compilation | PASS, GNU target check only; no native Windows run. |
| Native Outside rendering | PASS for inspected [capture](evidence/eta-outside-linux.png): readable board and complete notebook input/footer, both within the captured window. Clock running while scenery paused. |
| Native Window rendering | PASS for inspected [capture](evidence/eta-window-linux.png): same controls, ready clock, landscape without near track/verge. |
| Resource smoke | 10-second screening samples: scenery paused 0.10%, clock-only 1.80%, moving+clock 13.20% of one core; RSS about 132–133 MiB. The moving sample is above the provisional <10% target, so no performance pass is claimed. [Raw results](evidence/eta-resource-smoke-linux.json); single samples only, desktop input uncontrolled. These do not establish latency, smoothness, GPU use, minimized behavior or release budgets. |

[Commands, output and exit codes](evidence/eta-checks-linux.json). Cached dependencies used `CARGO_HOME=/tmp/quiet-carriage-cargo` and offline locked Cargo commands. Both final PNGs are native application captures, 931×987 physical pixels on this Hyprland/Wayland desktop; monitor scale/protocol were not separately traced. An earlier short-window capture exposed notebook clipping; composition was changed to place notebook and board side by side. The final short-window layout still needs a native resize/input check.

## Behavioral contract and remaining work

The board uses a relative ETA (arrival in MM:SS), not a wall-clock arrival timestamp. Bellweather is a placeholder station. At DUE, scenery keeps moving while the player decides. Continue begins the next configured focus leg with no forced break. Stop holds scenery for a five-minute break and waits for manual departure afterward. Stopping is immediate; no approach/braking animation or actual station scenery exists yet. ± controls revise the active focus ETA, or the configured upcoming leg when not travelling; custom minutes configure the next leg once departed. Invalid custom text shows a warning and retains the last valid duration. Break duration is fixed.

Timer state is temporary and based on monotonic Instant deadlines during this process. No persistence, restart recovery, browser blocking or notifications are included. OS suspend/resume clock semantics have not been verified. Task completion and scenery speed do not change ETA. Timer pause and scenery pause are distinct controls.

Native pointer/keyboard delivery, long task overflow, station-decision/break screens, accessibility, resizing/scaling, sustained movement comfort and long/minimized runs remain NOT_TESTED. Unit tests establish state transitions, not successful human interaction with the native controls. Native Windows/macOS execution and formal recruited user sessions remain NOT_TESTED. Configured CI is not executed platform evidence.

Follow the expanded [plan](PLAN.md) and [user protocol](USER_TESTING.md). Station-specific board themeability is explicitly TODO in the [time-of-day/speed research](../../../reviews/2026-12-03-time-of-day-and-speed.md). No full 3D scene or renderer migration is recommended by that research.
