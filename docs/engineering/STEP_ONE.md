# Step one: what we have

**A Quiet Carriage** is a single Rust-native train surface with two cameras: **Outside** shows the steam-powered train side-on, and **Window** looks out from inside. The current art direction follows the user's Focus Train reference: finer pixel detail, long rectangular carriages, open atmosphere and sweeping scenery, with white/blue coaches, a refined modern-steam engine and a fictional river-valley setting.

Clouds, distant scenery and the exterior railway verge pass at different speeds and leave the viewport. Outside has a complete layered foreground bank; Window excludes the near track/verge and frames the valley below its sill. This is continuous repeating scenery rather than a painting drifting back and forth. A small temporary task list belongs to the same base layer. Enter/+ adds a task, checkbox/label toggles it, and longer lists scroll. Camera switches and pause preserve the list. Task completion has no effect on motion or progression.

The earlier geometric scene missed the art direction and was reported unresponsive. Its software renderer measured roughly one saturated CPU core in a short local debug sample. The replacement decodes artwork once, retains GPU texture handles, composites a few layers and caches unchanged geometry. [Current results](../testing/releases/0.1.0/RESULTS.md) distinguish measured behavior from pending checks; [architecture](ARCHITECTURE.md) explains the implementation.

## Evidence and limits

Focused Rust tests cover literal/blank task entry, completion flags, shared camera/motion state, pause/resume, bounded assets and transparency, horizontal sprite orientation, and tile-wrap continuity. These are application rules, not native pointer/keyboard acceptance. Actual captures of both cameras and CPU/memory samples belong to the exact versioned candidate.

The surface currently runs as one ordinary native window. Native pseudo-wallpaper placement behind normal desktop apps/icons is still a platform-integration experiment. A separate floating notes view is not required now. Windows and macOS are intended targets; cross-checks and configured CI do not establish runtime support there.

Everything remains in memory. No saving, blocking, map progression, story events or upgrade system is implemented. The [lore](../lore/README.md), [roadmap](../features/ROADMAP.md) and [brainstorm](../lore/BRAINSTORM.md) remain design sources, not delivered features. Artwork is provisional until the user accepts its direction.

The arrivals board now provides a monotonic focus clock with configurable 1–240 minute legs, explicit ±5 minute ETA revisions, pause/resume, and a stop/continue decision. A stop starts a five-minute break and holds scenery still; after the break departure is manual. Until a decision, scenery keeps passing with the board marked DUE. Continuing starts the next leg without a forced break. Bellweather is a placeholder station, not map progression. Tasks sit on code-drawn ruled paper. Scenery pace and scenery pause are independent of the clock.

Station-specific board themes and finished time-of-day lighting remain TODOs; see the [research and proposed experiment](../reviews/2026-12-03-time-of-day-and-speed.md).

The permanent timer is now a 250-pixel-wide destination/clock plaque. Plain controls appear above it on hover; click/F2 pins them for keyboard use. Driving wheels and the coupling rod now animate in the train material from accumulated scenery distance and stop at a platform or scenery pause. Body bobbing, steam particles and a full animated train sprite sheet are not included.

Debug mode currently defaults on and is controlled by `RunOptions.dev` / `--no-dev`. F3 toggles its panel; pace is debug-only and all presets are doubled (1.2×/2×/3.2×). The panel scrubs a separate 24-hour world clock and offers frozen, real-time, 60×, 600× and 3600× playback. Default is frozen noon. A custom wgpu shader now lights explicit surface directions for the train and broad terrain forms. The sky/cloud pass and window/lamp emission are independent; the former screen tint is removed. This is still a material prototype using existing painted textures, not final per-pixel relightable art. UI is drawn afterward and retains its colour/contrast. Closing the panel leaves its chosen rate running.

The [material-lighting implementation note](../reviews/2026-12-03-material-lighting.md) describes the retained-art limits, debug inspection modes and measured cost. The background is included: sky/sun/moon, clouds, hills and exterior bank each have separate shading behavior. UI retains its own colours.

Weather now has a dedicated environment engine and bounded async capital-city provider. Generated clouds replace the painted sky strip. Debug tabs expose place/date/time, source-labelled weather/previews and render controls. Seasonal solar and approximate lunar calculations share state with the visible bodies and lighting. Route-selected anchors, space weather, exact astronomy and full storm effects are not implemented. App state, startup, options, world/debug actions, capture and tests are now split under `src/app/`.
