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

The material pipeline uses RGBA layers for distant country, middle fields, ground, train and the finite London backdrop, track and platform. Painted replacements use sibling filenames, retaining original provenance. Keep each layer within 2304×1536; preserve original aspect, alpha and contact line. Ground bottom must be opaque. Platform coping sits above the railhead and draws after the train. Country depths have independent travel and do not mirror: the shader overlaps 12% quiet edge zones in the same orientation, with premultiplied colour blending. This is a continuity aid, not proof of authored geographical joins. Other repeating strips retain tile parity and shared rounded boundaries. Mirroring flips normal X. Material indices are currently fixed: sky0, cloud1, legacy hills2, ground3, train4, station backdrop5, station track6, station foreground platform7, scene fade8, far land9, middle land10. The middle texture is appended at texture slot9; material kinds and texture slots are different contracts. Instance48 bytes, world uniform96 bytes, maximum128 quads. Uniform `debug.y` carries current speed; rename/repack only with Rust + WGSL changed together.

The active 2172 × 724 mechanical sprite uses source-pixel anchors in `train.wgsl`. The three driving axles sit near x = 1524, 1668 and 1812, with y = 527 and rail contact near y = 594. The shader's wheel phase follows the rendered track displacement and displayed driver radius. Update the mechanism, framing and material masks with any sprite geometry change.

## Integration procedure

1. Select disjoint owner areas and name any shared contract change before coding. Use separate branches/worktrees when multiple developers actually work concurrently.
2. Land contract additions first, preserving existing behaviour with defaults. Consumers then work against the same fields and fixtures. Do not rename a shared enum opportunistically.
3. Run the work area's checks, then `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`, and a release build at integration. Use `--offline --locked` with the cached Cargo home in this environment.
4. Capture Outside, noon/twilight/night, two travel phases and a visible wrap boundary for art/render changes. Record binary/source hashes. Inspect actual output; passing shader validation cannot approve art.
5. Reconcile docs and test status after merge. Native Windows/macOS runtime, human input/accessibility and sustained resource budgets remain separate gates.

This makes parallel work practical within the prototype. It does not eliminate every shared file or require microservices, ECS, plugin systems, task persistence or a full game-engine migration.
