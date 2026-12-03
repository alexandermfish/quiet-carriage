# Architecture

The integration boundary is now `src/scene.rs`: a copied immutable `SceneFrame`, sampled by `Carriage::scene_frame()`. The renderer imports this contract rather than app state or the environment service. `src/motion.rs` owns pure decorative speed rhythms; `src/notes.rs` owns temporary task data. The notebook UI has local events mapped by the composition root. See [parallel work packages and contracts](PARALLEL_DEVELOPMENT.md) for ownership, shared-file rules, asset anchors and verification.


One Cargo package owns one native Iced/wgpu window. Rust messages update temporary application state; native widgets compose tasks and the compact arrivals board above a custom GPU scene. There is no web frontend, server or scripting layer.

| Location | Responsibility |
| --- | --- |
| `src/main.rs` | CLI entry and reproducible camera/time/material captures. |
| `src/app/mod.rs` | Window, temporary tasks, camera, motion, debug state, quit and capture; integration rules. |
| `src/journey.rs` | Monotonic focus/break deadlines, explicit ETA revisions and station decisions. |
| `src/daylight.rs` | Independent world clock, rates, scrubbing and midnight wrap. |
| `src/ui/mod.rs` | Scene/UI composition. |
| `src/ui/art.rs` | Decode five embedded PNGs once into shared RGBA bytes and layout metadata. |
| `src/ui/scenery.rs` | Bounded material quads, scrolling, shared tile boundaries and camera-specific layers. |
| `src/ui/material/mod.rs` | Iced shader primitive, one forward wgpu pipeline, reused GPU textures and small instance/uniform uploads. |
| `src/ui/material/shaders/` | Procedural sky, cloud separation, authored surface-direction fields, diffuse/specular lighting, emission and driving mechanism. |
| `src/ui/notebook.rs` | Cached code-drawn ruled paper. |
| `src/ui/station.rs` | Compact destination/clock and hover/pinned plain controls. |
| `src/ui/development.rs` | Flag-gated time/pace controls and lit/normal/base-colour/emission inspection. |
| `assets/art/` | Existing generated prototype art and exact prompts; unchanged by the material pass. |
| `docs/testing/` | Shared testing policy, version-specific evidence and remaining native acceptance. |

## Rendering

The scene uses one custom Iced shader widget. The four active PNGs are decoded once, retained in Arc-backed source bytes and uploaded to four immutable sRGB GPU textures on first use. They are not re-decoded, re-uploaded or duplicated for mirroring each frame. The previous Canvas image compositor, separate vector-wheel canvas and screen-tint canvas were replaced; their source implementations were removed.

Each frame supplies a 96-byte world uniform and a short list of 48-byte quad instances. There is one bounded 128-instance allocation and at most a handful of visible copies per layer. Texture coordinates mirror horizontally; the surface normal's X component flips with them. Quads share quantized tile widths and offsets, preserving adjacent boundaries and parity through wrapping. Scene scale is continuous with viewport width, avoiding the earlier speed step at 800 pixels. The Window camera omits ground/track and exterior train materials entirely.

The shader has separate sky, cloud, distant land, ground, train and interior materials. The sky is a procedural colour field with sun/moon. Clouds use a deterministic field of analytic lobes with continuous silhouettes and broad lighting planes; there is no runtime painted-sky texture or chroma extraction.

Train roof, body and nose have explicit analytic surface normals, including a curved boiler approximation. Landscape normals use broad analytic slope fields, not inferred texture brightness or recovered terrain geometry. A directional sun/moon, ambient sky contribution and restrained train highlight shade those normals. Glazing/lamp masks emit independently at night, and a bounded headlamp pool affects the ground. Driving wheels and the coupling rod are evaluated only within a small train-UV region, using the same accumulated distance as scenery motion. UI is rendered afterward, without world lighting.

These are real directional material calculations, but the retained colour textures still contain painted lighting. No per-pixel authored normal-map assets, neutral-albedo redraw, dynamic cast shadows, GI, bloom or physically based renderer is claimed. Native GPU execution plus Naga parsing/validation checks the WGSL; material inspection modes expose the actual normals and light masks.

## Clocks and state

A shared 33 ms subscription exists while scenery moves or world time runs. Scenery uses capped decorative deltas and integrated, eased speed; world time uses monotonic real elapsed time and wraps at 24 hours. Day defaults frozen at noon. The focus/break clock has its own one-second subscription while running and uses Instant deadlines, not accumulated render deltas.

At arrival, continue begins the next focus leg without a forced break; stop holds the train for a five-minute break and waits for manual departure afterward. Pending decisions coast. Scenery pause, pace, day acceleration and task completion do not alter focus deadlines. Explicit board ± revisions change active ETA; custom duration edits configure the next leg once departed. No persistence or verified OS-suspend recovery is promised.

Debug is one RunOptions flag, currently default true. `--no-dev` hides it and debug changes are gated. F3 toggles panel visibility without changing day playback. Debug-only paces are 1.2×/2×/3.2×, double the earlier values. `--lighting lit|normals|albedo|emission`, `--day-hour`, `--day-rate`, `--scene-time` and `--board-controls` support inspection/capture. `--capture` writes only this application's pixels; it does not save tasks.

Task input trims blanks and preserves literal Unicode. Items use indexed toggles because deletion/reordering do not exist. No storage, progression or desktop-host adapter is included. Keep future wallpaper integration separate from presentation.

## Environment and module split

App startup, options, dispatch, debug/world actions, capture and tests now live in separate `src/app/` files. `src/environment/` owns capital anchors, weather state/blending, bounded async provider requests, approximate solar/lunar calculations and generated-cloud layout. `src/ui/material/gpu.rs` isolates GPU setup; short WGSL modules separate sky/cloud/train/material rules. The former painted sky is archived and not embedded. Cloud coverage fades, wind and precipitation respond to weather state; the renderer and clocks never await HTTP.

Open-Meteo is queried only for selected real anchors, initially and at 15-minute refresh intervals, with explicit source/error state. A revision token prevents old city responses or pending live requests from overriding manual previews. Latitude/date drive daylight duration, and approximate lunar state drives moonlight. World-hour wrap advances the simulated date; manual scrub preserves that date. Fictional distances and later space environments remain independent policies. See the [implementation note](../reviews/2026-12-03-material-lighting.md) for precision, provider and rendering limits.
