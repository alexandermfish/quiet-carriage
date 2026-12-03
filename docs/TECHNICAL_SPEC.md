# A Quiet Carriage technical spec

## Current checkpoint: two illustrated views, responsive first

The geometric carriage was rejected for its art and reported unresponsive. The current visual direction is painterly backgrounds, a bold semi-minimal train informed by Hades, and tactile literary UI informed by Disco Elysium/Hades, with long rectangular carriages. The starting train is now steam-powered, with later electrification/maglev kept in brainstorming; the runtime should be lightweight and responsive, with Slay the Spire as an intent reference. See [art direction](ART_DIRECTION.md) and the measurable [performance contract](testing/PERFORMANCE.md). Do not call the renderer lightweight without release-build measurements.

Provide two explicit cameras in the same native Rust/Iced surface:

- **Outside:** the train in its landscape, keeping its lead cab visible and its carriages proportional.
- **Window:** the traveller's view from within the carriage, with scenery visible through the interior's transparent window opening and no near-track layer.

Both share one temporary to-do list and decorative motion state. Camera switches must preserve tasks and pause state. Task completion does not advance the train or award progression. Enter/+ adds literal trimmed text; blank submissions are ignored. The list belongs to the base scene, without a separate topmost window or modal notes editor.

Use original restrained painterly environment/foreground assets, decoded once into stable texture handles and composited as a few material-shaded GPU quads. No per-frame vector illustration, repeated decoding or large blur effects. Preserve art proportions across window sizes. Sky, distant land and track strips pass continuously at different speeds and leave the screen. Preserve tile parity through repeat boundaries and reuse immutable textures and GPU buffers. This is decorative repeating travel, not procedural geography. Pause removes the animation subscription; resuming must not jump through paused time.

Rust owns input, layout, drawing and application state; Cargo is the only build system. No JS/TS, HTML/CSS, webview shell, preview server or browser tooling. Embed fonts and bounded PNG assets. Use native window controls and Ctrl+Q/Cmd+Q. No saving, recovery system or gameplay progression. A separate monotonic journey clock drives the arrivals board; see [the checkpoint](STEP_ONE.md) for its stop/continue and ETA-revision rules.

Acceptance requires actual release-build runs in both cameras, input/camera/task/resize/exit checks, and CPU/memory measurements while moving and paused. A still capture and state tests are insufficient. Use the [0.1.0 plan](testing/releases/0.1.0/PLAN.md).

Windows, macOS and Linux are intended targets with native CI. Native builds and runtime checks are required before compatibility claims. Configured workflows or Linux cross-checks do not establish Windows/Mac runtime behavior.

## Next technical experiment: native pseudo-wallpaper hosting

The current surface is an ordinary window. Investigate placing this same train-and-task surface behind ordinary desktop windows without taking focus unexpectedly or blocking desktop icons. Determine which limited interactions are available while it sits there, and how the user intentionally activates them. Do not equate fullscreen or always-on-bottom hints with a proven desktop host.

Keep platform integration in Rust. Prototype hosts on Windows, macOS and one named Linux desktop/session before promising their behavior. Establish explicit ownership, clean launch/quit, partial-startup rollback and crash cleanup. Avoid changing wallpaper configuration merely to prove the frontend. Decide multi-monitor scope, Dock/Spaces/workspace behavior, focus and recovery contracts before integration.

A floating foreground list can be reconsidered later if useful. It is not required for this milestone. Previous webview adapters were removed; their historical evidence does not validate the new renderer or a future Rust host.

## Later session behavior

The [narrative roadmap](NARRATIVE_ROADMAP.md) describes future focus legs. Starting a leg enables opted-in site blocking. Arrival releases it immediately for the five-minute break. If the break ends before departure, blocking stays off. Introduce persistence when unfinished work and discoveries need to survive restarts, with a separately tested data contract.

Any future browser integration needs an explicit design decision. Session expiry must prevent a lost connection leaving sites blocked indefinitely. There is no browser integration or blocking in this checkpoint.

### Window-only mode

A later fullscreen ride may suppress ordinary input within its own experience. Show **Hold Esc to leave the window** before departure and on incidental input. Leaving restores the desktop immediately and lets the player continue or end the focus leg. Preserve system and accessibility shortcuts. Arrival restores interaction and releases blocking. Do not reinstate suppression automatically after a crash. Stronger desktop-wide restriction needs a separate experiment.

The material renderer uses authored analytic normal fields for train surfaces and broad landscape planes, plus ambient/directional sun/moon light and separate emission masks. Sky colours and sun/moon are procedural; clouds are chroma-separated from the existing sky PNG. No final per-pixel normal-map assets or recovered scene geometry is implied. See [architecture](ARCHITECTURE.md).
