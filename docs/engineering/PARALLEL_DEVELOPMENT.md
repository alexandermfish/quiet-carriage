# Parallel development contracts

This is one Rust package with independently testable modules, not a premature collection of services or crates. App startup/options/update/world/debug/capture are separated under `src/app/`. The coordinator owns state and integration; feature work should stay in its owner area. No worker needs to introduce a web layer.

## Work areas

| Work package | Own these files | Consume / deliver | Independent verification |
| --- | --- | --- | --- |
| World and weather | `src/environment/`, `src/daylight.rs` | `Weather`, `Sky`, sampled date/hour; async provider snapshots | `cargo test environment`; `cargo test daylight`; offline fixtures, optional live probe |
| Journey rules | `src/journey.rs` | monotonic deadline / phase transitions | `cargo test journey`; no renderer/network needed |
| Journey sensation | `src/motion.rs` | pure style + distance + base pace → target speed | `cargo test motion`; inspect slow/express captures separately |
| Landscape and cloud art | `assets/art/drafts/downland-depth/`, `assets/art/drafts/daytime-routes/`, `src/environment/clouds.rs`, `src/ui/material/shaders/clouds.wgsl` | transparent layer drafts / bounded cloud quads; source/registration retained | asset checks, seam checks, day/night captures |
| Train art and mechanisms | `assets/art/train-mechanical.png`, `src/ui/material/shaders/train.wgsl` | sprite plus matching axle/window/lamp anchors | albedo/emission captures, two wheel phases, alpha/contact review |
| Notes | `src/notes.rs`, `src/ui/notes.rs`, `src/ui/notebook.rs` | temporary `Todo` slice + draft; local `notes::Event` | Unicode/blank task integration tests; native text/keyboard review |
| UI and arrivals | `src/ui/station.rs`, shared UI tokens | journey presentation + existing actions | compact/expanded, keyboard, contrast and resize review |
| Renderer infrastructure | `src/ui/material/{mod,gpu}.rs`, world/material shaders, `src/ui/scenery.rs` | immutable `SceneFrame` + `Artwork` → frame | Naga validation, quad bounds, mirror-normal and seam tests |
| Research / evaluation | `docs/research/`, `docs/testing/` | evidence, hypotheses, reproducible cases | source review and release matrix |

## Shared boundaries

`src/scene.rs` is the integration contract. `SceneFrame` is a copied read-only value: accumulated decorative distance, hour, solar/lunar sample, weather, integrated cloud distance, current speed and diagnostic switches. The renderer receives no `Carriage`, `Environment`, provider client or task list. It cannot mutate the world, change timers or fetch weather. The app samples the frame in one adapter. The renderer currently presents Outside.

`src/motion.rs` does not read wall time, journey deadlines or widgets. A stop suppresses distance integration in the app; its pure speed curve never changes focus duration. Distance is accumulated, not recalculated from the latest pace, so pace changes cannot teleport scenery. A future route director can replace the curve behind the same contract.

Notes UI takes `&[Todo]` and `&str`, returning local events. The composition root maps those events to application actions. Other legacy UI panels still use `&Carriage`; arrivals/debug props are the next contained extraction, not a claim that all UI is already decoupled. `src/ui/mod.rs`, `src/app/mod.rs`, `src/app/update.rs`, `src/scene.rs`, Cargo files and shared UI tokens are integration-owned files: agree interface changes first, then make one small adapter change.

The weather provider returns a validated `Snapshot`; it does not mutate rendering state. Anchor + revision reject stale replies. Requests have bounded size/time and preserve offline/stale status. Simulated time acceleration does not pretend current weather is a future forecast.

## Asset contract v1

The material pipeline uses RGBA layers for distant country, middle fields, ground, train and the finite London backdrop, track and platform. Painted replacements use sibling filenames, retaining original provenance. Keep each layer within 2304×1536; preserve original aspect, alpha and contact line. Ground bottom must be opaque. Platform coping sits above the railhead and draws after the train. Country depths have independent manifest-supplied registration/travel and do not mirror or crossfade. The bounded startup binding consumes far/middle role exports and preserves embedded standalone fallback; see the production manifest contract. Current one-image loops remain technical drafts; the bounded native composition path now accepts finite ordered middle placements, while compatible authored regional paintings and physical join review are still required. Other repeating strips retain tile parity and shared rounded boundaries. Mirroring flips normal X. Material indices are currently fixed: sky0, cloud1, legacy hills2, ground3, train4, station backdrop5, station track6, station foreground platform7, scene fade8, far land9, middle land10. Ordered middle textures occupy texture slots9 onwards; material kinds and texture slots are different contracts. Instance48 bytes, world uniform96 bytes, maximum128 quads. Uniform `debug.y` carries current speed; rename/repack only with Rust + WGSL changed together.

The active 2172 × 724 mechanical sprite uses source-pixel anchors in `train.wgsl`. The three driving axles sit near x = 1524, 1668 and 1812, with y = 527 and rail contact near y = 594. The shader's wheel phase follows the rendered track displacement and displayed driver radius. Update the mechanism, framing and material masks with any sprite geometry change.

The shared railway camera now applies a 0.8 projection to train/rail/station world geometry and anchors rail contact at 0.80 viewport height. Country support uses a fixed world width through resize. World displacement remains 112 units per travel unit; wheel phase consumes projected 89.6px/unit displacement. Source UV endpoints occupy the existing four texture-coordinate floats; a lower support extension samples the bottom texel row without stretching the complete rail/platform sprite. Preserve adjacency when rounding projected edges. [Framing checkpoint](../testing/releases/0.1.0/FRAMING_CHECKPOINT.md).

## Integration procedure

Painted cloud addition: `src/environment/clouds.rs` owns pure seeded placement
for up to four ordered depths (the default enables medium-far/mid/close).
`src/ui/art/clouds.rs` loads four explicit RGBA exports and validates the
compiled layout in `assets/art/weather/clouds/production/layout.toml`.
Material kind14 draws the continuous painted ceiling (nine bounded source samples with a zero-edge kernel); kind13 samples painted alpha and grades the source for sky light;
instance material.y carries opacity, not mirror sign. Cloud textures append
**after** middle and optional study textures, starting at
`9 + middle.len() + study.layers.len()`. Existing material/texture indices and
48/96-byte layouts stay intact. Cloud quads, including the ceiling, are bounded to24 inside the shared
128-quad frame and render before land. No cloud decode occurs per frame.
Wind remains independent of train speed and continues during scenic stops;
the motion-pause control freezes wind. `Environment::tick(delta, move_clouds)`
still updates weather interpolation while cloud motion is disabled.

1. Select disjoint owner areas and name any shared contract change before coding. Use separate branches/worktrees when multiple developers actually work concurrently.
2. Land contract additions first, preserving existing behaviour with defaults. Consumers then work against the same fields and fixtures. Do not rename a shared enum opportunistically.
3. Run the work area's checks, then `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and a release build at integration. Use `--offline --locked` with the cached Cargo home in this environment.
4. Capture Outside, noon/twilight/night, two travel phases and a visible wrap boundary for art/render changes. Record binary/source hashes. Inspect actual output; passing shader validation cannot approve art.
5. Reconcile docs and test status after merge. Native Windows/macOS runtime, human input/accessibility and sustained resource budgets remain separate gates.

This makes parallel work practical within the prototype. It does not eliminate every shared file or require microservices, ECS, plugin systems, task persistence or a full game-engine migration.

Middle composition is owned by `src/ui/composition.rs` (pure placement/culling), `src/ui/art/binding.rs` (startup validation/decode) and the existing material upload path. Preserve ordered stable-ID bindings, centre/rail registration, integrated travel and finite culling without modulo wrapping. Native bounds are 8 middle exports, 16 placements per finite export, 64 maximum middle quads at 4096 logical pixels and 8,388,608 source pixels. The first middle texture shares the existing `fields` pixel alias and occupies slot9; later textures append once. [Exact contract](../art/ASSET_MANIFEST.md).

The later direct departure correction reserves material kind8 unused (blackout removed). Country layout projects at `composition::BACKGROUND_SCALE=0.92`, using a virtual viewport divided by that factor; `maximum_quads` uses the same expanded width before enforcing 64. Travel is multiplied by 0.8 before every middle/cover placement so seam relationships stay intact. City and its track overlay clip spatially with matching source UVs; lower support extensions retain clipped horizontal UVs. Train draw bounds and material-uniform anchors both use `moving_train_bounds`; relative wheel phase includes its horizontal displacement. Keep the 48-byte instance and 96-byte world layouts intact.

Material kind11 is the finite station backdrop: undo its known column-wide export alpha feather using the solid foot-row alpha as the divisor, preserving skyline/sky alpha. Do not apply this to arbitrary assets or the city painting. It assumes that source's registered foot remains physically solid before feathering; the asset regression test and native station-exit capture check that assumption. The original PNG remains unchanged. A corrected future export should carry its intended alpha rather than require this compensation.

Geometric middle loops may overlap using `loop_step` and absolute-tile alternating order. Seam-cover pools resolve an earlier loop by stable ID and inherit its step/travel; immutable index/seed hashing selects dressing without a mutable RNG or wall clock. Keep cover ground contact stable under uniform scale variation. This generic dressing is independent of location-bound event eligibility. Preserve finite culling and the existing quad/pixel budgets. See the manifest contract for fields and verification limits.

### Opt-in departure composition study · 4 December 2026

`--departure-study` loads the separate diagnostic `study.json` format through `ui/art/study.rs`. Runtime source/export hashes, path containment, dimensions, density registration, IDs and decoded budget are checked before use. Up to16 layers and128MiB of decoded RGBA are allowed for this review tool; the current12 layers consume105,705,600 bytes. This does not revise production manifest/terrain budgets or establish performance acceptance. Kind12 is an unlit diagnostic texture; the GPU appends study textures after the existing `9 + middle.len()` images. The optional scene uses the real train/track and normal UI with an explicit blockout label. Defaults and active art selection remain unchanged.

Capture sequences use existing native screenshots, bounded1…240 frames and100…5000ms write-to-next-request delay; optional stop distance is1…10000. They capture actual moving state and exit, with per-frame timestamps/travel/requested-vs-actual sizes. No interpolation or fixed-FPS claim; screenshot receipt metadata can lag the represented render slightly. Existing outputs are never overwritten. The sequence does not change focus/world/motion clocks or add game persistence.

### Near-camera verge and stronger train drift · 4 December 2026

`ui/verge.rs` owns immutable seeded London-country grass placement. Its compiled
regional profile is separate from source/export/approval records; at most two
visible quads are allowed at 4096 logical pixels. The explicit 1536×1024 draft
is decoded once by `ui/art/verge.rs` (6 MiB RGBA8) and appended after cloud textures.
Material kind15 uses ordinary vegetation lighting, full source alpha and no
mirroring, wind animation or travel-based opacity. It renders after railway and
train but below UI; diagnostic departure studies omit it. No SceneFrame or
48/96-byte GPU layout change. Actual texture index is `art.verge_texture()`.

Train drift combines amplitudes20+4px at travel periods240/630, bounded to24px.
Draw bounds and GPU anchors use the same `moving_train_bounds`, and the relative
wheel phase includes that displacement. Stop/pause holds it by holding travel.
The near-camera profile uses the same integrated distance and never reads wind,
wall time or focus state. Keep future trees/variants region-authored and sparse.
