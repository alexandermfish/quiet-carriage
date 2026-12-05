# Documentation

Start with the [project map](engineering/ARCHITECTURE.md) for what each part does. For a change, choose the relevant area below and read only the sections needed for that work. Follow further links when they resolve a specific question or touched contract. Current area documents describe direction; dated reviews and handoffs preserve checkpoint history.

| Area | Start here |
| --- | --- |
| Features and controls | [Feature guide](features/README.md) for current behaviour; [roadmap](features/ROADMAP.md) for milestones. |
| Art, UI and effects | [Visual spec](art/VISUAL_SPEC.md), [art direction](art/DIRECTION.md) and relevant [references](art/references/README.md). Scenery/framing: [scenery spec](art/SCENERY_SPEC.md). Painted layers: [production guide](art/SCENERY_ASSET_PRODUCTION.md). City assets: [regional workflow](art/regions/README.md#city-asset-workflow). |
| Lore and world | [Lore](lore/README.md), [places and weather](lore/PLACES.md); [brainstorm](lore/BRAINSTORM.md) for open ideas. |
| Product philosophy | [Philosophy](product/PHILOSOPHY.md) for focus and player agency; [research](research/2026-12-03-focus-and-journey.md) for evidence and evaluation. |
| Engineering | [Development guide](engineering/README.md) for setup and diagnostics; [project map](engineering/ARCHITECTURE.md) for module responsibilities. |
| Testing | [Testing index](testing/README.md) for acceptance policy, performance targets and versioned evidence. |
| Checkpoint history | [Handoff](engineering/HANDOFF.md) and [dated reviews](reviews). Consult the checkpoint relevant to the task. |

## Current delivery references

Polish the direct London → Lille journey before expanding the route network. These links are task-specific entry points, not a reading checklist.

| Work | Reference |
| --- | --- |
| Continuous departure | [Joined composition study](../assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001/README.md): editable blockout, movement evidence, repair trial and 2560×1440 crop plans; not finished scenery. [Scene-production assessment](reviews/2026-12-04-scene-production.md) explains the problem. |
| Asset ownership and binding | [Asset organisation](art/ASSET_ORGANIZATION.md), [production manifest contract](art/ASSET_MANIFEST.md), [relocation review](reviews/2026-12-04-asset-organisation.md). London, country and transition packages are separate; [places](lore/PLACES.md) use real city identities. |
| Bounded development and review | [Development loops](engineering/LOOPS.md), [main-loop review](reviews/2026-12-04-main-loop.md), [quality loops](engineering/QUALITY_LOOPS.md) and [terrain standard](art/quality/TERRAIN_PAIR.md). |
| Art production experiments | [Pipeline review](reviews/2026-12-04-asset-pipeline.md), [tooling review](art/ARTWORK_TOOLING_REVIEW.md), [upscaling/cloud-depth assessment](reviews/2026-12-04-upscale-and-cloud-depth.md), [cloud brief](art/CLOUD_LIBRARY_PROPOSAL.md) and [depth/lighting review](art/DEPTH_LIGHTING_REVIEW.md). These distinguish proposals and experiments from delivered capabilities. |
| Project overview and instruction cleanup | [4 December review](reviews/2026-12-04-project-map.md): source-backed project map, corrected stale architecture details and reduced routine reading. |

[Proposed improvements](features/PROPOSED_IMPROVEMENTS.md) remain separate from the roadmap and scheduled work.
