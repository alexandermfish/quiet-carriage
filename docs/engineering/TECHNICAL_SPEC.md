# A Quiet Carriage technical spec

## Current checkpoint: illustrated Outside view, responsive first

The geometric carriage was rejected for its art and reported unresponsive. The current visual direction is painterly backgrounds, a bold semi-minimal train informed by Hades, and tactile literary UI informed by Disco Elysium/Hades, with long rectangular carriages. The starting train is now steam-powered, with later electrification/maglev kept in brainstorming; the runtime should be lightweight and responsive, with Slay the Spire as an intent reference. See [art direction](../art/DIRECTION.md) and the measurable [performance contract](../testing/PERFORMANCE.md). Do not call the renderer lightweight without release-build measurements.

The native Rust/Iced surface opens in **Outside**, with the train in its landscape and its lead cab visible. The carriage interior is deferred. The scene includes one temporary to-do list and decorative motion controls. Task completion does not advance the train or award progression. Enter/+ adds literal trimmed text; blank submissions are ignored. The list belongs to the base scene, without a separate topmost window or modal notes editor.

Use original restrained painterly environment/foreground assets, decoded once into stable texture handles and composited as a few material-shaded GPU quads. No per-frame vector illustration, repeated decoding or large blur effects. Preserve art proportions across window sizes. Sky, distant land and track strips pass continuously at different speeds and leave the screen. Preserve tile parity through repeat boundaries and reuse immutable textures and GPU buffers. This is decorative repeating travel, not procedural geography. Pause removes the animation subscription; resuming must not jump through paused time.

Rust owns input, layout, drawing and application state; Cargo is the only build system. No JS/TS, HTML/CSS, webview shell, preview server or browser tooling. Embed fonts and bounded PNG assets. Use native window controls and Ctrl+Q/Cmd+Q. No saving, recovery system or gameplay progression. A separate monotonic journey clock drives the arrivals board; see [the checkpoint](STEP_ONE.md) for its stop/continue and ETA-revision rules.

Acceptance requires actual release-build runs in Outside, input/task/resize/exit checks, and CPU/memory measurements while moving and paused. A still capture and state tests are insufficient. Use the [0.1.0 plan](../testing/releases/0.1.0/PLAN.md).

Windows, macOS and Linux are intended targets with native CI. Native builds and runtime checks are required before compatibility claims. Configured workflows or Linux cross-checks do not establish Windows/Mac runtime behavior.

## Next technical experiment: native pseudo-wallpaper hosting

The current surface is an ordinary window. Investigate placing this same train-and-task surface behind ordinary desktop windows without taking focus unexpectedly or blocking desktop icons. Determine which limited interactions are available while it sits there, and how the user intentionally activates them. Do not equate fullscreen or always-on-bottom hints with a proven desktop host.

Keep platform integration in Rust. Prototype hosts on Windows, macOS and one named Linux desktop/session before promising their behavior. Establish explicit ownership, clean launch/quit, partial-startup rollback and crash cleanup. Avoid changing wallpaper configuration merely to prove the frontend. Decide multi-monitor scope, Dock/Spaces/workspace behavior, focus and recovery contracts before integration.

A floating foreground list can be reconsidered later if useful. It is not required for this milestone. Previous webview adapters were removed; their historical evidence does not validate the new renderer or a future Rust host.

## Later session behavior

The [narrative roadmap](../features/ROADMAP.md) describes future focus legs. Starting a leg enables opted-in site blocking. Arrival releases it immediately for the five-minute break. If the break ends before departure, blocking stays off. Introduce persistence when unfinished work and discoveries need to survive restarts, with a separately tested data contract.

Any future browser integration needs an explicit design decision. Session expiry must prevent a lost connection leaving sites blocked indefinitely. There is no browser integration or blocking in this checkpoint.

### Viceroy deposits

In a later release, let players opt in to reporting completed focus legs and qualifying task completions through the shared [Viceroy](https://github.com/alexandermfish/viceroy) activity interface. Use OAuth 2.0 Authorization Code with PKCE and a browser-based consent flow. Request activity-submission permission, store tokens in the OS credential store, and support disconnecting the account. Submit the activity type, completion time, applicable duration, and stable event ID. Keep task text local. Retry failed submissions with the same ID so Viceroy can prevent duplicate credits. Keep the focus session usable while Viceroy is unavailable.

Town spending requires its own authorization. Viceroy owns the balance, earning rules, and timed spending grants. Apply those grants only to sites the player has chosen to gate through Viceroy. Focus-leg blocking still ends on arrival, and the break starts even if Viceroy is offline.

### Train and journey persistence

Persist the player's train and its installed equipment across journeys and town stops. Save the current stop, chosen destination, discovered routes, and persistent anomalies so returning to the carriage continues the same journey history. Store the checklist and journey log with the player.

### Window-only mode

A later fullscreen ride may suppress ordinary input within its own experience. Show **Hold Esc to leave the window** before departure and on incidental input. Leaving restores the desktop immediately and lets the player continue or end the focus leg. Preserve system and accessibility shortcuts. Arrival restores interaction and releases blocking. Do not reinstate suppression automatically after a crash. Stronger desktop-wide restriction needs a separate experiment.

The material renderer uses authored analytic normal fields for train surfaces and broad landscape planes, plus ambient/directional sun/moon light and separate emission masks. Sky colours and sun/moon are procedural; painted clouds use independent parallax bands and an overlapping painted ceiling at high coverage, with the earlier sky PNG archived. No final per-pixel normal-map assets or recovered scene geometry is implied. See [architecture](ARCHITECTURE.md).

### Dynamic scenery and regional weather

The current weather adapter supplies cloud cover, wind speed and total precipitation intensity for the selected anchor. The next scene implementation should carry precipitation phase, wind direction and temperature through the environment snapshot, so a cold-weather scene can render snow and wind can drive cloud motion in either direction. Resolve the anchor from the route section, blend bounded snapshots, and keep fixed clear, storm and snow presets for regression captures. Keep weather and art updates independent of the focus clock and respect scenery pause. See the [visual weather requirements](../art/VISUAL_SPEC.md#dynamic-light-and-weather).


## Platform testing carried forward from the remote design update

Keep the core Rust-native, with desktop hosting behind platform interfaces. Test the ordinary app and eventual host separately on Windows, macOS, Hyprland/Wayland and KDE Plasma 6/Wayland; expand coverage to GNOME/Wayland and an X11 session. Record compositor/desktop versions, session type and setup. Do not claim desktop-host support from an ordinary-window run.

Run Rust tests/build checks from the first implementation change. Future host adapters need normal lifecycle tests for failed startup, fallback windows, partial-startup cleanup and quit. Verify stacking, focus, desktop interaction and cleanup on real sessions. Retain the usable ordinary-window experience where host integration is unavailable; report always-on-top and wallpaper placement separately if implemented. Add restart/recovery tests when persistence is actually introduced. The remote document's earlier TypeScript/Tauri implementation direction is superseded by the owner's Rust-only decision.
