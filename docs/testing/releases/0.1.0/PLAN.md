# 0.1.0 native train frontend test plan

Status: internal checkpoint. Implementation/check execution: Codex. Candidate/release decision owner: repository maintainer, pending review. Identify the actual binary by the hash in [RESULTS](RESULTS.md), not the base commit alone.

## Scope

Outside view, temporary tasks, painterly illustrated scenery, continuous layered travel, pause/resume and ordinary native window behavior. No separate floating list, native wallpaper host, saving, blocking or gameplay progression.

Risks include rendering load, stale/late input, scenery continuity, tile seams/orientation, task overflow, scaling and false expectations about saving. Windows, macOS and Linux remain intended targets. Each runtime claim needs native build and interaction evidence on the exact OS/version, architecture, desktop/session, scale and monitor setup.

## Automated checks

```sh
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --release --locked
cargo run --release --locked -- --view outside --capture /tmp/outside.png
```

Focused Rust tests cover tasks, scenery motion controls, pause/resume, asset bounds/alpha, reflected texture/normal encoding, wrap continuity and gap-free tile coverage at fractional viewport scales. They do not exercise native UI delivery. Still captures need visual inspection and cannot prove responsive input or smooth travel.

## Native acceptance

Use disposable tasks and the exact release binary. Record PASS/FAIL/NOT_TESTED per case and environment. Earlier notepad/lamp case IDs are superseded by this scope.

| ID | Action | Expected result |
| --- | --- | --- |
| VIEW-01 | Launch Outside without a server | Steam-powered train with plain rectangular coaches, sweeping scenery and restrained controls render legibly; train is upright and proportionate; the paved platform hides track and lower running gear at the berth. |
| VIEW-02 | Check the header and tab order, then try launching with `--view window` | Camera switching is absent and the former CLI argument reports that Window view is temporarily disabled. |
| STATION-01 | Depart, watch the platform end, and follow the station track into the open line | Coping occludes the rail until its authored end, railhead stays aligned, the hall does not repeat after the exit and grass appears only at the open-line join. |
| FLOW-01 | Watch until a foreground tile leaves, then for a full distant-layer pass | Scenery passes in one direction and disappears; no visible jump, vertical flip or hole at repeat boundaries. Near/far speeds differ. Use paused diagnostic captures with `--scene-time` to put each join mid-screen, and inspect just before/after a full wrap. Test both tall tiled and landscape windows when available. |
| FLOW-02 | Pause for ten seconds, then resume | Scenery stops and resumes without advancing through paused time or jumping after a delayed frame. |
| TASK-01 | Add blank, Unicode and literal angle-bracket text via Enter/+; tick/untick by box and label | Blank is ignored, valid text appears once, draft clears; completion does not move the train. |
| TASK-02 | Add long tasks and overflow the card | Text wraps, list scrolls and input/controls stay usable. |
| NATIVE-01 | Resize, change scale, switch apps, minimize/restore and quit via native close and Ctrl+Q/Cmd+Q | Usable composition, ordinary window behavior, accessible exit. Tasks survive minimizing; reopening after exit starts empty. |
| ACCESS-01 | Use keyboard only, inspect focus/contrast, try assistive technology | Essential controls work; record actual screen-reader findings rather than assuming support. |
| PERF-01 | Measure Outside moving, paused and minimized behavior | Follow [the performance contract](../../PERFORMANCE.md), retaining raw measurements and any failures. |

Run the [user protocol](USER_TESTING.md), then apply [shared release gates](../../README.md). Internal art evaluation can proceed with open cases labelled honestly. A platform release requires its mandatory native cases, relevant builds, reviewed user findings and an explicit decision. Installer, upgrade and persistence tests are not applicable until those features exist. Wallpaper hosting will need separate desktop/icon/focus/cleanup cases.

## Journey / arrivals board additions

- ETA-01: configure 1 and 240 minute legs, blank/invalid input and ±5 min boundaries. During travel, custom minutes affect the next leg; board revisions explicitly change the current ETA. No negative countdown.
- ETA-02: pause/resume the clock; pause scenery independently. Delayed ticks must not lengthen the countdown. Timer state rules have deterministic tests; native input delivery still needs testing.
- ETA-03: at DUE choose continue, confirming no break; separately choose stop, confirming a five-minute break with still scenery, then manual departure. Clock pauses must not restart expired legs.
- PACE-01: cycle all paces in Outside; verify smooth rate changes without offset jumps, timer changes or increased repetition discomfort. Station stopping currently snaps to stillness.
- UI-03: inspect notebook scrolling, input, board and controls in short tiled and landscape windows; test long station names before adding board themes.
- TOD-01: proposed only; use the [lighting experiment](../../../reviews/2026-12-03-time-of-day-and-speed.md) when implemented.

## Compact HUD / motion / development additions

- HUD-01: collapsed view contains only destination and clock. Hover opens plain controls above the plaque without moving its anchor; crossing between display and controls must not flicker. Leave to collapse. Click/F2 pins; Tab/Enter reaches settings when pinned. Test native input, focus retention and short-window overflow.
- ANIM-01: compare two paused distance phases. Driver rims stay aligned to axles; spokes and coupling pins rotate together. Pause scenery/stop at platform freezes both travel and mechanism; departure has no catch-up jump. Check all three doubled rates for aliasing and distracting motion.
- DEV-01: default debug visible; F3/close hides/reopens. `--no-dev` removes its button/panel and rejects debug messages. Pace exists only in debug UI.
- DEV-02: scrub dawn/noon/dusk/midnight; choose 1×/60×/600×/3600×; freeze and resume. Wrap at midnight without jumping scenery or ETA. Close the panel during playback and verify time continues. Accelerate time with scenery paused and at a platform.
- LIGHT-01: default noon changes no scene colours; clock/notebook retain exact pixels at night. Grade the whole scene including mechanical overlays, and verify Window still excludes track. This is tint-only preview acceptance, not final sunset/night art acceptance.

## Material-lighting additions (supersede tint-only LIGHT-01)

- MAT-01: inspect identical paused positions at dawn/noon/sunset/night. Roof and side must respond differently; normal debug view exposes authored directions. Compare roof/side illumination against base-colour mode to distinguish relighting from uniform dimming.
- MAT-02: emission view shows glazing/lamp masks; inspect lit night view for frame/body leakage and independent warm windows. The headlamp pool must be limited to ground; no near track in Window.
- MAT-03: mirrored UVs must flip normal X as well as texture U. Validate shared tile boundaries and parity. Broad analytic hill fields are a known approximation; inspect joins through a whole scroll cycle before art acceptance.
- MAT-04: parse/validate WGSL in tests, run on the native GPU, inspect resize and Outside. Verify UI pixels remain unchanged across lighting states. Native GPU input/runtime checks remain distinct from cross-compilation.
- MAT-05: compare resource screening with the previous candidate under matching viewport/clock/debug conditions. Record CPU/RSS, but do not infer GPU frame time or accept a release budget from short samples.

## Parallel / painted candidate

| ID | Case | Acceptance |
| --- | --- | --- |
| PAR-01 | Change provider/weather state, sample renderer frame | Renderer holds only copied scene values; no network wait or timer mutation |
| MOT-01 | Calm/Rolling/Express and debug pace, stop/resume | Bounded continuous speed; no teleport; ETA remains independent |
| ART-06 | Outside noon/twilight/night, Window, two wheel phases | Coherent painted hierarchy; no bad masks/alpha gaps; Window hides rails |
| ART-07 | Mid-screen terrain join and wrap | No exposed gap; assess visible mirrored/repeated motif separately |
| UX-06 | New themed UI at minimum size and full size | Legible body text, unclipped controls, fixed compact board; keyboard/hover tested by human |
| FOC-01 | Matched static timer versus moving train sessions | Record task output/errors, fatigue/focus/enjoyment/discomfort independently; no efficacy claim from a pilot |

See [focus research](../../../research/2026-12-03-focus-and-journey.md) for pilot design. Source tests do not replace native input testing or subjective art review.
