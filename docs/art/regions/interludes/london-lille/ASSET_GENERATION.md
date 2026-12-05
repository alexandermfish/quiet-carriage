# London–Lille INTERLUDE assets

This connection owns the countryside and crossing between the city kits. Join the [London EXIT](../../london/ASSET_GENERATION.md) at its outskirts to the [draft Lille ENTRY](../../lille/ASSET_GENERATION.md). Use compatible assets in reverse order for a future return composition; this does not add a reverse playable link. Keep sky, track and distance continuous through the joins. London and Lille are real-world references for the authored route. [Network Rail HS1](https://www.networkrail.co.uk/our-work/our-routes/network-rail-high-speed/)

## Sparse inventory

The [connection asset map](assets.toml) records the IDs, order and repeat behavior. The continental countryside inventory remains sparse; the [Lille profile](../../lille/city.toml) now supplies sourced low-relief field/brick/vegetation keywords, with planned city-owned middle pieces in its own inventory. No continental exports are approved or generated. Do not duplicate those city IDs in this manifest before a cross-packet composition contract exists.

At the continental handoff, carry quiet low-relief land and the same railhead/sleeper scale into Lille's outskirts. Let authored field silhouettes overlap over far support, without terrain crossfade or reflected slopes. Register the city-owned `lille-open-track-join` against this connection's `london-lille-country-track-bed`; the latter remains connection-owned. A road, bank or water feature crossing that boundary requires matched endpoints and one transform where surfaces touch. Different scenery depth may change at the occluded boundary; the rail itself cannot jump scale or height. Both entry and exit are design checks, not implemented travel here.

| Layer | First-pass assets | Direction |
| --- | --- | --- |
| Sky and weather | Shared runtime sky and clouds. | Carry light and cloud motion through city overlaps, then blend regional conditions as the train travels. |
| Far background | `kent-chalk-far` and a quieter low-ridge variant for the continental side after the Lille profile is researched. | Broad wooded forms, transparent sky and compatible edge heights. Keep contrast low. Use London's [Kent keywords](../../london/city.toml) for the English side. |
| Middle background | `kent-fields-middle-a`, `kent-fields-middle-b` and shared regional field runs for the continental side. | Repeat quiet fields and broken hedges with different spacings. Put any wet ground below the railway bench. Continue hillsides and field boundaries through overlaps. Add regional variants only where the existing set cannot describe the transition. |
| Track bed and verge | Shared supported countryside track, plus one low grass or seedhead group. | Continue the railhead and ballast through the run. Reuse the same verge group at uneven intervals. |
| Crossing and terminal overlaps | Short transition panels at incompatible joins. A tunnel portal and supported tunnel track where the Channel crossing is visible. | Match the city and country halves at both ends. Register portals, approaching terrain and darkness as finite placements with a clear rail corridor. |
| Optional intrigue | A single route-specific cutout or effect when the route calls for it. | Place at one authored position, with quiet track on either side. Store its position apart from the loop tiles. An ordinary crossing can use none. |

Build the long quiet run from the shared country assets first. Review multiple repeats, both city joins and both directions before adding more panels. Check the widest supported crop, track support and level continuity at portals, and that landmarks and sightings pass once. Keep any mandatory crossing visible only for its assigned stretch of travel.
