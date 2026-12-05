# Repository instructions

Use the [documentation index](docs/README.md) to choose the affected area. Read its current direction and relevant sections before editing; follow additional links only for a touched contract or unresolved question. Dated handoffs and reviews are checkpoint history, not a routine reading list.

| Work | Read first |
| --- | --- |
| Features, controls or desktop behaviour | [Feature guide](docs/features/README.md). State/rendering/native changes: [technical spec](docs/engineering/TECHNICAL_SPEC.md). Place/link/universe changes: [map contract](docs/features/ROUTE_MAP.md). |
| Art, UI styling or effects | [Visual spec](docs/art/VISUAL_SPEC.md), [direction](docs/art/DIRECTION.md), relevant [references](docs/art/references/README.md). Scenery/framing: [scenery spec](docs/art/SCENERY_SPEC.md). Painted-layer production: [production guide](docs/art/SCENERY_ASSET_PRODUCTION.md). Sprite/shader changes: [asset contract](assets/art/README.md) and [shared contracts](docs/engineering/PARALLEL_DEVELOPMENT.md). |
| Lore or settings | [Lore](docs/lore/README.md); settings also use [places/weather](docs/lore/PLACES.md) and relevant [references](docs/art/references/README.md). [Brainstorm](docs/lore/BRAINSTORM.md) is unapproved direction. |
| Focus incentives or Viceroy | [Philosophy](docs/product/PHILOSOPHY.md), relevant [research](docs/research/2026-12-03-focus-and-journey.md) and [roadmap](docs/features/ROADMAP.md) sections. |
| Architecture, build or validation | [Development guide](docs/engineering/README.md); [testing index](docs/testing/README.md) and the relevant release plan when validating behaviour. |

Put lasting decisions in the relevant area's docs. Keep the root README to the project introduction, launch instructions and documentation entry point.

## Work efficiently

- Keep each request bounded by its outcome and acceptance checks. Complete authorized work, then stop; do not expand into adjacent roadmap items or extra polishing.
- Reuse context already read unless it changed or is missing. Search before opening large files; keep tool output focused.
- Run checks appropriate to the change and all required integration/release gates. Repeat only after relevant changes, failures or unresolved concerns. Documentation-only edits need link/content checks, not a Rust rebuild.
- For autonomous runs or explicit loop continuation, use the [coordinator skill](tools/loops/SKILL.md) and only the selected workflow. Preserve task, retry and deadline budgets. Ordinary bounded edits do not require a loop ledger. [Commands](docs/engineering/LOOPS.md).

Owner art decisions and participant testing remain human checkpoints. For scenery, inspect individual exports and the moving native scene using the [full-scene checks](docs/art/SCENERY_ASSET_PRODUCTION.md#review-in-the-native-scene); record checks the preview cannot exercise.

## City asset requests

Follow the [regional profile workflow](docs/art/regions/README.md#city-asset-workflow) before generation. Use real city IDs/names, primary sources, city briefs and stable asset inventories. An art request does not add a playable stop or fictional alias.

## Standing art and engineering direction

For **every art decision**, “make it look less AI-generated”: deliberate composition, coherent geometry, clear materials and restraint. Inspect at native scale; generated artwork is a draft, not owner-approved or handmade. Preserve provenance and exact prompts.

Use **painterly backgrounds, a bold semi-minimal Hades-informed train, and tactile literary Disco Elysium / Hades-informed UI**. References supply principles, not copied assets/layouts. No pixel filter, random grain, excessive microdetail, generic ornament, malformed windows or muddy grading. Keep bright happy daytime and distinct twilight. Start with refined modern steam and rectangular coaches; electric/maglev remain brainstorms.

Compare against the official [slate one-coach train](assets/art/train-mechanical.png) and [Reservoir Branch](assets/art/drafts/daytime-routes/reservoir-mid-detail.png) at native scale. Keep scenery painterly, railway structures crisp, and wheel/rod/window/lamp anchors aligned.

Keep Rust-native presentation and domain logic. No JS/TS/web frontend or local web server. No task persistence until requested. Keep clocks, decorative motion and network operations independent. Debug defaults on for now, with a single disable flag.

Coordinate [shared contracts](docs/engineering/PARALLEL_DEVELOPMENT.md) before editing them. Making architecture parallelizable does not authorize spawning agents.
