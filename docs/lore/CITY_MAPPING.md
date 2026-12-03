# Fictional city and stop mapping

Use a real city as an environmental anchor for one or more fictional places. The anchor provides the time zone, approximate sky and seasonal cycle, and a weather observation when available. The fictional place retains its own architecture, terrain, route and stories. A coastal place can borrow the Rome weather anchor and still use an authored coastline and local haze.

## Anchor configuration

| Anchor ID | Real city | Time zone | Prototype status |
| --- | --- | --- | --- |
| `london` | London, United Kingdom | `Europe/London` | Available in the weather and sky preview. Established anchor for the England counterpart. |
| `rome` | Rome, Italy | `Europe/Rome` | Available in the weather and sky preview. Established anchor for the Italy counterpart. |

Coordinates used by the current prototype live in the [environment module](../../src/environment/mod.rs). These mappings are design configuration for future routing. Today the preview anchor is chosen independently of the destination.

## Fictional places

| Place ID | Fictional place | Anchor ID | Status and rationale |
| --- | --- | --- | --- |
| `bellweather` | Bellweather | `london` | Established early destination. Proposed anchor for the temperate main line. |
| `reservoir-branch` | Reservoir branch | `london` | Established early detour. Proposed shared anchor with Bellweather, with an exposed shore and authored water and wind character. |
| `yesterday-platform` | Yesterday Platform | `london` | Brainstorm. A proposed shared anchor with Bellweather gives a familiar baseline for the anomaly. |
| `aster-coast` | Aster Coast | `rome` | Brainstorm. Proposed anchor for stronger summer light and coastal vista scenarios. |
| `morrow-gap` | Morrow Gap | TBD | Brainstorm. Choose an anchor once its climate and place on the route are decided. |

Use stable place IDs in scenario and route data. Resolve their anchor IDs through the shared anchor list, so adding a fictional stop can reuse an existing environment profile. Keep local scenic variation and any deliberate anomalies with the fictional place. See [lore](README.md) for the status of the named locations.
