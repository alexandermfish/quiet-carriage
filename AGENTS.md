# Repository instructions

Use the [documentation index](docs/README.md) to find the current direction. Before changing a feature, read the entry for that feature and the documents for any area the change touches. Use dated handoffs and reviews for checkpoint history.

| Work | Read first |
| --- | --- |
| Timer, notes, controls, cameras or desktop behaviour | [Feature guide](docs/features/README.md), then the linked feature direction. For place/link/universe data, read the [map-file contract](docs/features/ROUTE_MAP.md). Read the [technical spec](docs/engineering/TECHNICAL_SPEC.md) when changing state, rendering or native behaviour. |
| Train, carriage, scenery, lighting, UI styling or effects | [Visual style spec](docs/art/VISUAL_SPEC.md) for what to check across different looks. For landscapes, stations, rail assets or camera framing use the [scenery spec](docs/art/SCENERY_SPEC.md). For generating, extending or exporting painted layers use the [scenery asset production guide](docs/art/SCENERY_ASSET_PRODUCTION.md). Check [art direction](docs/art/DIRECTION.md) and the relevant images in the [reference catalogue](docs/art/references/README.md). For sprite or shader changes, also check the [art asset contract](assets/art/README.md) and [shared engineering contracts](docs/engineering/PARALLEL_DEVELOPMENT.md). |
| Characters, places, route fiction or archive entries | [Lore](docs/lore/README.md) for agreed fiction. Check [city mapping](docs/lore/CITY_MAPPING.md) for real-world anchors and [art references](docs/art/references/README.md) for candidate settings. The [brainstorm](docs/lore/BRAINSTORM.md) tracks open ideas. |
| Focus interventions, player incentives or Viceroy | [Product philosophy](docs/product/PHILOSOPHY.md), [focus research](docs/research/2026-12-03-focus-and-journey.md), and the relevant [roadmap section](docs/features/ROADMAP.md). |
| Build, architecture, performance or release checks | [Development guide](docs/engineering/README.md) for setup and boundaries. [Testing index](docs/testing/README.md) and the relevant versioned test plan for validation. |

Put lasting decisions in the relevant area's docs. Keep the root README to the project introduction, launch instructions and documentation entry point.

## Development loops

For requests to run or continue autonomous project work, use [the coordinator skill](tools/loops/SKILL.md). It creates bounded tasks, routes them to focus research, mechanics, artwork or cleanup, and records verification before moving on. Read only the selected workflow. Owner art decisions and participant testing are human checkpoints. The skill is linked here because this workspace's `.agents/` directory is read-only. [Commands and design sources](docs/engineering/LOOPS.md).

For new or revised scenery, inspect the individual exports and then review them together in the moving native scene. Use the [full-scene checks](docs/art/SCENERY_ASSET_PRODUCTION.md#review-in-the-native-scene) for physical continuity, crops, loops and one-off sightings. Record any checks the current preview cannot exercise.

## City asset requests

When asked for assets for a city, follow the [regional scenery profile workflow](docs/art/regions/README.md) before generating artwork.

1. Resolve the named city against the [fictional place map](docs/lore/city-map.toml). Research the real city and the relevant rail approaches using primary sources. Capture terrain, water, vegetation, architecture and station details as specific, sourced keywords.
2. Add or update the mapping entry in `docs/lore/city-map.toml`. Reuse established fictional place IDs and real-city profiles. If a new real-city request has no fictional counterpart yet, record its mapping as a draft. Record architectural overrides and the small visual differences that give the fictional place its identity.
3. Create or update `docs/art/regions/<real-city-id>/city.toml` with the real-city facts, keyword groups and sources. Create or update `docs/art/regions/<real-city-id>/ASSET_GENERATION.md` with the layer-by-layer generation directives, physical layout, both travel directions and full-scene acceptance checks. Link the pair in the regional index and verify the mapping resolves.
4. Use the brief to generate the requested assets. Record stable asset IDs and their scene groups in `assets.toml` beside the brief. List the city-specific EXIT and ENTRY layers and which assets they share. For a connection request, use a sparse INTERLUDE inventory under `docs/art/regions/interludes/`. Save exact prompts and sources with the drafts, then inspect the exports and the assembled scene following the checks above.

## Standing art and engineering direction

The owner's directive for **every art decision** is “make it look less AI-generated.” Use deliberate composition, coherent geometry, clear material hierarchy and restraint. Inspect at native in-app scale; generated artwork is a draft, not owner-approved or handmade art. Preserve honest provenance and exact prompts.

The latest direction supersedes the earlier fine-pixel-art target: **painterly backgrounds, a bold semi-minimal train informed by Hades, and tactile literary UI informed by Disco Elysium / Hades**. These references supply principles, not assets, logos or copied layouts. No pixel filter, random grain, excessive microdetail, generic ornament, malformed windows or muddy grading. Keep bright happy daytime; twilight has its own light and palette. Train starts as refined modern steam with rectangular coaches; electric/maglev remain brainstorms.

Use the [slate one-coach mechanical train](assets/art/train-mechanical.png) and the [Reservoir Branch study](assets/art/drafts/daytime-routes/reservoir-mid-detail.png) as the official train and scenery references. Keep scenery painterly and railway structures crisp. Keep the wheel, rod, window and lamp anchors aligned to the train as it evolves. Compare new artwork to both references at native scale.

Keep Rust-native presentation and domain logic. No JS/TS/web frontend or local web server. No task persistence until requested. Keep clocks, decorative motion and network operations independent. Debug defaults on for now, with a single disable flag.

Development boundaries and independently assignable work packages are in [docs/PARALLEL_DEVELOPMENT.md](docs/engineering/PARALLEL_DEVELOPMENT.md). Coordinate shared contracts before editing them. Do not infer authorization to spawn agents merely from a request to make the architecture parallelizable.
