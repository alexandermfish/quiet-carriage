# Time of day and perceived speed

Recommendation, 3 December 2026: keep the Rust/wgpu 2D layered scene. Use authored lighting colours and a small number of masks; a 3D world is unnecessary for these fixed side-on cameras. Time-of-day rendering is proposed, not implemented in this checkpoint. Variable scenery pace is implemented independently of the journey clock.

## What “redraw” means

The GPU still draws visible scenery when a frame changes. The saving is reusing uploaded sprite textures instead of repainting assets, decoding PNGs, uploading new pixels or rendering a simulated 3D landscape each frame. The existing renderer already reuses texture handles and draws layered image quads. “2.5D” describes the impression of depth here; parallax alone supplies it.

[Godot's official parallax guide](https://docs.godotengine.org/en/stable/tutorials/2d/2d_parallax.html) describes this exact principle: move near layers faster than distant layers. This is a reference for the technique, not a recommendation to change engines.

## Options

| Approach | Asset work | Runtime / visual trade-off |
| --- | --- | --- |
| Whole-scene translucent colour overlay | Almost none | Useful experiment, but flattens contrast, tints emissive windows and cannot turn a blue daytime sky into a convincing sunset. Do not accept this alone as finished art. |
| Per-layer colour grading + sky treatment + emission masks | Separate sky/clouds; paint small light masks; choose deliberate palettes | Recommended first slice. Reuse base textures; simple shader arithmetic and a few extra quads. Actual cost needs measurement on our integrated GPU. |
| Indexed palette / palette lookup | Re-author a controlled palette and indices | Precise pixel-art colour control with tiny colour tables; stronger art-pipeline requirements than our existing full-colour PNGs. Consider when replacing the train and scenery. |
| Full dawn/day/dusk/night sprite sets | Highest redraw effort | Predictable art control with ordinary sprite drawing. Crossfade only two sets; do not keep every decoded set resident by default. Useful fallback for sky or assets with strong baked lighting. |
| Normal maps and dynamic lights/shadows | Material maps and geometry/occluders | Potentially flexible, but added asset complexity, shader work and fill cost. Not justified for the first time-of-day pass. |

[Godot's 2D lighting documentation](https://docs.godotengine.org/en/stable/tutorials/2d/2d_lights_and_shadows.html) documents ambient modulation and notes that additive light sprites avoid the separate lighting pipeline. That supports trying painted window/headlamp masks first; it does not measure Iced performance. [Iced's shader widget](https://docs.rs/iced/latest/iced/widget/shader/index.html) supports custom wgpu rendering, so a small Rust/WGSL pipeline is possible without a framework migration. The current Canvas image API does not itself provide the proposed material grading: this needs a focused renderer prototype.

## Proposed first implementation

1. Four art-directed lighting keys: dawn, bright day, dusk, night. Interpolate a small set of colour parameters slowly; preserve readable pixel clusters, a deliberate highlight/shadow relationship and bright daytime. No bloom, noise, blur or random colour wash.
2. Separate sky colour from transparent clouds. Our current sky contains baked daytime colour, so some asset preparation is unavoidable. Use a simple authored sky ramp and a restrained sun/moon layer; avoid pretending that darkening blue pixels creates sunset clouds.
3. Reuse land and train textures with separate grading parameters. Keep the passenger information display and notebook outside world grading. The Window frame/interior needs its own subdued lighting, not the exterior's exact tint.
4. Paint a small train emission mask for windows, headlamp and firebox. Render those after ambient grading; limit glow to a few deliberate pixels. Replacement train art should include matching base + emission layers and explicit alignment metadata. Moving highlights or changing shadow direction may require a small alternate art set.
5. Offer a preview time-of-day slider first. Later choose between local time and a fictional travel-day clock explicitly. Neither changes the focus ETA. Do not force night every short focus cycle or silently tie lighting to timer duration.
6. Benchmark existing versus graded scene at identical viewport, camera, pace and frame cap. Record moving, scenery-paused, clock-only and minimized CPU/RSS/GPU/frame timing. Compare at least both cameras and transition endpoints. No lightweight claim based solely on shader line count.

A 2304 × 1536 RGBA texture is 13.5 MiB before extra copies/mipmaps: PNG file size is not resident texture size. Replacing every sprite with four lighting versions can materially increase memory. Keep masks small and remove unused mirrored copies before expanding the asset set.

## Perceived speed

The current pace button cycles gentle (0.6×), cruising (1×), swift (1.6×). The motion rate eases toward the target; accumulated distance is integrated rather than recomputed as elapsed time times a new speed, avoiding a scenery teleport. Existing near/middle/far ratios preserve parallax. Pace does not shorten ETA or the break. Stopping at a station holds the scene; continuing runs another timed leg without a compulsory break.

Later: sparsely placed nearby posts/grass provide stronger speed cues than making the sky race; keep close objects out of the Window camera's hidden track layer. Wheel/rod animation and restrained steam cadence can follow visual speed once the replacement train is prepared. Avoid camera shake and motion blur by default. Add reduced-motion control if moving detail grows. Proper acceleration/braking and approach signalling are future polish; the current station stop is immediate.

## Acceptance experiment and TODO

- TODO: station-specific, themeable arrivals boards (type, palette, layout/material), matching each station's aesthetics. Keep clock state independent of board appearance; test readability and long station names in every skin. No theme framework is implemented yet.
- TODO: time-of-day preview and material prototype described above; inspect bright day/dusk/night before extending all artwork.
- Test the same sprite at all four lighting keys and between keys; transparent edges must not halo, dark shades must remain distinct, windows must light independently, and UI contrast must remain stable.
- Compare a shader/mask prototype against two authored sky variants on the integrated GPU. Retain the simpler version if the visual benefit does not justify its measured cost.

## Subsequent development checkpoint

The world-clock scrubber/accelerator and a deliberately limited scene-tint preview are now implemented for development. This validates clock separation and composition, not the proposed finished grading/emission pipeline. Paces are now doubled to 1.2×/2×/3.2× and available only in debug UI. Driving-wheel/rod animation follows travelled distance. See [current results](../testing/releases/0.1.0/RESULTS.md). The asset-preparation and station-board-theme TODOs above still apply.
