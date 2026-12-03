# Repository instructions

Use the [documentation index](docs/README.md) to find the current direction. Before changing a feature, read the entry for that feature and the documents for any area the change touches. Use dated handoffs and reviews for checkpoint history.

| Work | Read first |
| --- | --- |
| Timer, notes, controls, cameras or desktop behaviour | [Feature guide](docs/features/README.md), then the linked feature direction. Read the [technical spec](docs/engineering/TECHNICAL_SPEC.md) when changing state, rendering or native behaviour. |
| Train, carriage, scenery, lighting, UI styling or effects | [Art direction](docs/art/DIRECTION.md), then the relevant images and scenario notes in the [reference catalogue](docs/art/references/README.md). For sprite or shader changes, also check the [art asset contract](assets/art/README.md) and [shared engineering contracts](docs/engineering/PARALLEL_DEVELOPMENT.md). |
| Characters, places, route fiction or archive entries | [Lore](docs/lore/README.md) for agreed fiction. Check [city mapping](docs/lore/CITY_MAPPING.md) for real-world anchors and [art references](docs/art/references/README.md) for candidate settings. The [brainstorm](docs/lore/BRAINSTORM.md) tracks open ideas. |
| Focus interventions, player incentives or Viceroy | [Product philosophy](docs/product/PHILOSOPHY.md), [focus research](docs/research/2026-12-03-focus-and-journey.md), and the relevant [roadmap section](docs/features/ROADMAP.md). |
| Build, architecture, performance or release checks | [Development guide](docs/engineering/README.md) for setup and boundaries. [Testing index](docs/testing/README.md) and the relevant versioned test plan for validation. |

Put lasting decisions in the relevant area's docs. Keep the root README to the project introduction, launch instructions and documentation entry point.

## Standing art and engineering direction

The owner's directive for **every art decision** is “make it look less AI-generated.” Use deliberate composition, coherent geometry, clear material hierarchy and restraint. Inspect at native in-app scale; generated artwork is a draft, not owner-approved or handmade art. Preserve honest provenance and exact prompts.

The latest direction supersedes the earlier fine-pixel-art target: **painterly backgrounds, a bold semi-minimal train informed by Hades, and tactile literary UI informed by Disco Elysium / Hades**. These references supply principles, not assets, logos or copied layouts. No pixel filter, random grain, excessive microdetail, generic ornament, malformed windows or muddy grading. Keep bright happy daytime; twilight has its own light and palette. Train starts as refined modern steam with rectangular coaches; electric/maglev remain brainstorms.

Keep Rust-native presentation and domain logic. No JS/TS/web frontend or local web server. No task persistence until requested. Keep clocks, decorative motion and network operations independent. Debug defaults on for now, with a single disable flag.

Development boundaries and independently assignable work packages are in [docs/PARALLEL_DEVELOPMENT.md](docs/engineering/PARALLEL_DEVELOPMENT.md). Coordinate shared contracts before editing them. Do not infer authorization to spawn agents merely from a request to make the architecture parallelizable.
