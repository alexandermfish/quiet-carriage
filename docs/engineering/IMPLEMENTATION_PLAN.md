# Compact board, train motion and daylight development controls

Ordered implementation, 3 December 2026.

1. Compact arrivals display: only destination and clock permanently visible. Reveal plain journey controls on hover; clicking the display pins them for keyboard access. Keep the display anchored while controls expand upward. Check normal and expanded rendering before the next step.
2. Animate the existing steam train without replacing its texture: aligned driving-wheel overlays and coupling rod, distance-driven rotation. Share motion with scenery so pace and stopping agree. Avoid whole-train bobbing, camera shake and extra asset decoding. Check alignment at native display scale and deterministic phase geometry.
3. Add a development panel (on by default for now, `--no-dev` disables it, F3 toggles visibility) with time-of-day scrubber, freeze and accelerated day rates. Daylight time is separate from ETA and motion. Add a restrained scene-only lighting preview using existing sprites; label its limitations. Test wraparound, rate changes and clock independence.
4. Run format/lint/state tests, platform compilation and release build. Capture both cameras, expanded controls, wheel phases and daylight endpoints. Record exact candidate and known gaps; launch the updated development preview.

Station-specific board themes remain TODO. The daylight preview is an engineering/art iteration tool, not final sunset/night art or a 3D renderer.

Completed in order: compact timer inspected first; wheel/rod overlay aligned and inspected next; daylight panel and debug-only doubled paces added afterward. Final validation and limitations are recorded in [the release results](../testing/releases/0.1.0/RESULTS.md). No asset regeneration, engine migration or persistence was introduced.

## Follow-up: material lighting, including background

1. Replace the final-image tint with one forward material pipeline; reuse existing textures and remove unused mirror copies.
2. Separate procedural sky from cloud rendering; light train surfaces, broad hills/ground planes and interior independently. Add window/lamp emission and preserve the distance-driven mechanism.
3. Inspect noon/night/sunset; refine glazing masks to avoid lighting coach frames. Add normal/base-colour/emission views in the debug panel.
4. Validate WGSL without a GPU, check mirrored normals and camera layer roles, capture the lighting states and measure CPU/RSS. Record retained-art/terrain-geometry limitations.

Implemented in that order; current evidence and acceptance limits are in [results](../testing/releases/0.1.0/RESULTS.md).

## Parallel foundation and painterly direction — 3 December

Ordered implementation: (1) replace conflicting art directives; (2) freeze immutable scene boundary and extract notebook/motion work areas; (3) integrate painted landscape/train variants, linear sampling and native ink/paper/brass UI; (4) provide Calm/Rolling/Express without changing focus deadlines; (5) research focus interventions and propose evaluation; (6) run checks and inspect native captures. Current results live in the release results document. This is a first art pass, not complete game-art production or owner approval.

Next independently assignable packages: repaint the older Window interior; refine procedural cloud art; extend scene diversity beyond mirrored terrain; extract arrivals/debug view props; native input/accessibility and sustained hardware testing; pilot the focus hypotheses. Do not add task persistence or a platform-hosting rewrite as prerequisites.
