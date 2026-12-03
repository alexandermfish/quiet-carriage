# Fictional city and stop mapping

The [fictional place map](city-map.toml) records assignments to the [researched real-city profiles](../art/regions/README.md). It is design data. Places with anchors still awaiting a regional brief stay listed below while those profiles are developed.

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

## Architecture references

Give each fictional place and connecting route a [regional scenery brief](../art/SCENERY_ASSET_PRODUCTION.md#regional-keywords) for landform, vegetation, land use, buildings, railway materials and atmospheric character. A region can supply a shared kit across multiple towns. Record local differences on the city packet.

Record a visual reference separately from a weather anchor. For the first Bellweather town study, use Bath's pale limestone buildings and hillside terraces as reference for the fictional town's materials and massing. The proposed weather anchor remains London. [Bath World Heritage Site](https://www.bathworldheritage.org.uk/bath-world-heritage) · [Scenery spec](../art/SCENERY_SPEC.md#route-sections-and-stations)
