# Artwork library

Start with [London](scenery/london/README.md), [London country](scenery/london-country/README.md) and their [shared transition](scenery/transitions/london--london-country/README.md). Each index separates candidates, production source/exports and review evidence. London is the actual setting; there is no fictional-city counterpart map. [Organisation and remaining work](../../docs/art/ASSET_ORGANIZATION.md) · [Relocation record](migrations/2026-12-04-london-layout/README.md)

The first relocation is implemented. Current runtime artwork remains draft; using an export in the app does not imply owner approval. Shared [cloud candidates](drafts/curation/clouds/) and the official train/style references retain their existing locations for the later subject-package migration.

| Asset | Role |
| --- | --- |
| [Official mechanical train](train-mechanical.png) | Slate one-coach steam train with animated drivers and coupling rod. [Generation record](drafts/train-line-art/PROMPTS.md) |
| [Downland far](scenery/london-country/production/exports/downland-prototype/r001/downland-far.png) and [middle fields](scenery/london-country/production/exports/downland-prototype/r001/downland-fields.png) | Generated working drafts split into independent depths after the owner rejected the mirrored ridge. No landscape reflection; different travel speeds. [Exact prompts and status](scenery/london-country/production/source/downland-prototype/r001/PROMPTS.md). |
| [Grassy track bed](scenery/london-country/production/exports/downland-prototype/r001/grassy-track-bed.png) | Open-line rail, sleepers and bank. |
| [London shed exit](scenery/london/production/exports/station/r001/london-station-backdrop.png) and [shed bays](scenery/london/production/exports/station/r001/london-shed-bays.png) | Registered painted station rear and finite extension. |
| [City exit](scenery/london/production/exports/town/r001/london-exit-city.png) | Warm city approach with a registered wall and skyline used for the 30-second London section. |
| [London track](scenery/london/production/exports/station/r001/london-station-track.png), [platform end](scenery/london/production/exports/station/r001/london-near-platform.png) and [platform bays](scenery/london/production/exports/station/r001/london-platform-bays.png) | Grass-free rail and a foreground platform above the railhead. |

The runtime sky and lighting respond to time and weather. Assets decode once. The downland far/middle roles now read the [production manifest](scenery/london-country/production/assets.toml) at startup when present, with an embedded standalone fallback. Other artwork remains embedded. [Binding contract and limits](../../docs/art/ASSET_MANIFEST.md#first-native-binding). The [London station brief](../../docs/art/regions/london/ASSET_GENERATION.md#playable-departure) describes registration and draw order. [Current art references](../../docs/art/references/README.md) · [London generation prompts and source](scenery/london/production/source/legacy-r001/PROMPTS.md)

Earlier prompts and review notes preserve the provenance of superseded artwork. The active references and source files are kept alongside the build assets.

The original [downland open-line plate](downland-open-line.png) is retained as a source/reference. The new depth drafts are not owner-approved. [Layering and lighting review](../../docs/art/DEPTH_LIGHTING_REVIEW.md).
