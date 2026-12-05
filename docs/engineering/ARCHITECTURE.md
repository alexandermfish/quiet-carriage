# Architecture and project map

A Quiet Carriage is one Rust desktop application: a focus timer and temporary notebook over an illustrated moving railway. Iced supplies the native window, controls and event loop; wgpu draws the scenery. Python scripts help develop, validate and review the project, but do not run inside the game.

This is the high-level map of the current implementation. Use the [feature guide](../features/README.md) for behaviour, the [development guide](README.md) for commands and the [shared contracts](PARALLEL_DEVELOPMENT.md) before changing interfaces. Future product ideas live in the [roadmap](../features/ROADMAP.md), not in this implementation map.

## Application pieces

| Piece | Where it lives | What it does |
| --- | --- | --- |
| Launch and configuration | `src/main.rs`, `src/lib.rs`, `src/app/options.rs`, `src/app/startup.rs` | Parse launch options, select route/art, load fonts, open the window and subscribe to input and clock updates. The entry point can also run a one-shot weather probe. |
| Application coordinator | `src/app/mod.rs`, `update.rs`, `debug.rs`, `world.rs`, `capture.rs` | Own the current visit's state and translate actions into timer, note, motion and weather updates. Capture code saves diagnostic screenshots and exits. |
| Focus journey | `src/journey.rs` | Own the focus/break deadline, pause, reset, explicit ETA changes and arrival decisions. Timing uses monotonic deadlines rather than counting rendered frames. |
| Routes and progress | `src/route.rs`, `src/route/network.rs`, `assets/routes/map.json` | Define places, directed links, universes and asset references; select an immutable leg and track progress through its remaining time. A finite scenic-event timing primitive exists, but event selection/art integration is unfinished. |
| Decorative movement | `src/motion.rs` | Calculate speed rhythms, easing for scenic stops and small train drift. The app integrates movement into distance independently of the focus clock. |
| Day and weather | `src/daylight.rs`, `src/environment/` | Maintain the separate world clock, weather presets/live observations, gradual weather transitions, approximate sun/moon positions and cloud layout. Provider requests are asynchronous. |
| Scene snapshot | `src/scene.rs` | Supply immutable `SceneFrame` values to the renderer. Also define the London departure's consumed moving time and exit position. |
| Native interface | `src/ui/mod.rs`, `station.rs`, `route_map.rs`, `notes.rs`, `notebook.rs`, `development.rs` | Compose the arrivals board, route progress map, paper task list and developer controls over the scenery. `src/notes.rs` holds temporary task data. |
| Art loading | `src/ui/art.rs`, `src/ui/art/binding.rs`, `src/ui/art/study.rs` | Decode embedded art or validated startup bindings, retain shared image bytes and optionally load a labelled composition blockout. |
| Scene layout | `src/ui/scenery.rs`, `src/ui/composition.rs` | Place train, track, station and landscape layers; apply parallax, clipping, repeat/finite placement rules, overlap and viewport culling. |
| GPU rendering | `src/ui/material/mod.rs`, `gpu.rs`, `shaders/*.wgsl` | Upload textures once and draw bounded material quads with procedural sky/clouds, lighting, weather and wheel/rod motion. |

## How the pieces connect

```mermaid
flowchart TD
    Config[Launch options, route map and selected art] --> App[App state and messages]
    Events[Input, clock ticks and weather replies] --> App
    App --> UI[Native controls and notes]
    App --> Snapshot[SceneFrame and Artwork]
    Snapshot --> Layout[Scenery placement]
    Layout --> GPU[GPU scene under the UI]
```

The renderer receives the copied scene snapshot and artwork, not mutable application state or a network client. It cannot revise a timer, complete a task or fetch weather. Notes widgets return local events that the UI composition root maps to app messages. Arrivals and developer panels still read `Carriage` directly; the entire UI is not yet decoupled.

## Clocks and state

The focus clock, decorative travel and world time have different jobs. Journey deadlines determine arrival; scenery speed determines how the landscape passes; world time determines the sky. Task completion, pace changes and day acceleration cannot revise the focus deadline. Stop to look brakes scenery while the focus timer continues. Longer booked legs have a gentler cruise without slowing real focus time.

The app requests 33 ms updates while scenery moves, world time is highly accelerated or weather is still settling. A separate one-second subscription updates running countdowns or a slowly running sky when the animation subscription is inactive. Day defaults frozen at noon. Weather refreshes have their own subscription; drawing and timers never await HTTP. Anchor/revision checks reject stale replies after a place or preview change.

At arrival, scenery holds while the player chooses another focus leg or a five-minute break. After a break, departure is manual. Starting another leg resets focus progress; accumulated decorative travel is separate, so it does not automatically replay London. Notes, journey state and route discoveries are not saved between visits. OS-suspend recovery remains a separate acceptance question.

## Rendering

Outside is the active view; the carriage interior is deferred. One custom Iced shader widget draws the world, with native UI above it. Decoded PNG bytes are shared and textures are uploaded on first use. The texture set depends on the selected middle layers and optional study; it is not a fixed four-image scene. Per-frame uploads use a 96-byte world uniform and 48-byte quad instances, with a maximum of 128 quads. Exact geometry and asset budgets belong in the [shared contracts](PARALLEL_DEVELOPMENT.md).

The shared railway framing keeps train, rails and station aligned. Integrated distance drives scenery and mechanism phase. Country layers have separate depth/speed and authored loop or finite placements; finite landmarks do not wrap. London departure clips city and track spatially as country is revealed. Compatible paintings and moving-scene review are still needed to make those transitions convincing.

Sky and clouds are procedural. Broad analytic surface normals, sun/moon lighting and independent lamp/window emission shade retained painted art. This does not reconstruct 3D terrain or provide physically based lighting, dynamic cast shadows or authored per-pixel normal maps. Shader validation establishes technical correctness, not visual approval or performance acceptance.

## Assets, documentation and development tools

| Piece | Purpose |
| --- | --- |
| `assets/art/`, `assets/fonts/` | Runtime images/fonts, source art, candidates, exact generation prompts and review evidence. Scenery is grouped into city, country and shared-transition packages. See [asset organisation](../art/ASSET_ORGANIZATION.md). |
| `docs/art/regions/` | Real-city research, generation briefs and planned inventories. A listed asset is not necessarily an exported or approved painting. The [manifest contract](../art/ASSET_MANIFEST.md) defines usable production packets. |
| `docs/features/`, `product/`, `lore/`, `research/` | Current behaviour, intended milestones, product principles, world direction and supporting evidence. Brainstorms and proposals do not authorize implementation. |
| `docs/engineering/`, `testing/`, `reviews/` | Current technical contracts, release acceptance/evidence and dated checkpoint history. Use the [documentation index](../README.md) to select relevant material. |
| `tools/loops/` | Bounded task plans, attempt/deadline accounting, evidence and owner-review states. `delivery.py` selects ready approved work; `loop.py` records execution. Quality, review-packet, relocation and rejected-draft cleanup helpers support that workflow. These scripts do not run models or schedule themselves. See [development loops](LOOPS.md). |
| `tools/assets/` | Validate production manifests; export the editable departure study, make review boards and exercise a local repair trial. Study tools are development experiments, not a general in-app editor. |
| `tools/testing/` | Run bounded native captures with hashes, metadata, timeouts and process cleanup. Captures require a graphical desktop and do not establish interactive acceptance. |
| `Cargo.toml`, `Cargo.lock`, `.github/workflows/checks.yml` | Define and lock Rust dependencies; configure native builds, Rust checks and Python tool/asset validation. Configured CI is not proof that a particular build or desktop passed. |

## Current limits and next decisions

The timer/scene/network separation is worth keeping. One package remains sufficient; no extra service, orchestration framework or frontend is needed for this structure.

Route names and topology are data-driven, but the rendered journey still centres on London and the current country kit. Selecting a different destination does not automatically bind its station art or compose its arrival. The first delivery target remains a coherent London → Lille trip. Scenic discovery selection, persistent progression, train upgrades, Viceroy and desktop hosting are later work.

The main integration risk is treating finished components as a finished trip: a valid manifest, correct timer or good still does not establish continuous geography, a distinct arrival or usable controls in motion. Keep engineering checks, assembled-scene review, owner art decisions and participant testing distinct. The [4 December project review](../reviews/2026-12-04-project-map.md) records the scope and verification of this documentation refresh.
