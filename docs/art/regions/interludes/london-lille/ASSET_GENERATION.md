# London–Lille INTERLUDE assets

This connection owns the countryside and crossing between the city kits. Join the [London EXIT](../../london/ASSET_GENERATION.md) at its outskirts to the future Lille ENTRY. Use compatible assets in reverse order on the return crossing. Keep sky, track and distance continuous through the joins. London and Lille are real-world references for the authored route. [Network Rail HS1](https://www.networkrail.co.uk/our-work/our-routes/network-rail-high-speed/)

## Sparse inventory

The [connection asset map](assets.toml) records the IDs, order and repeat behavior. The continental countryside inventory is open pending the Lille study.

| Layer | First-pass assets | Direction |
| --- | --- | --- |
| Sky and weather | Shared runtime sky and clouds. | Carry light and cloud motion through city overlaps, then blend regional conditions as the train travels. |
| Far background | `kent-chalk-far` and a quieter low-ridge variant for the continental side after the Lille profile is researched. | Broad wooded forms, transparent sky and compatible edge heights. Keep contrast low. Use London's [Kent keywords](../../london/city.toml) for the English side. |
| Middle background | `kent-fields-middle-a`, `kent-fields-middle-b` and shared regional field runs for the continental side. | Repeat quiet fields and broken hedges with different spacings. Put any wet ground below the railway bench. Continue hillsides and field boundaries through overlaps. Add regional variants only where the existing set cannot describe the transition. |
| Track bed and verge | Shared supported countryside track, plus one low grass or seedhead group. | Continue the railhead and ballast through the run. Reuse the same verge group at uneven intervals. |
| Crossing and terminal overlaps | Short transition panels at incompatible joins. A tunnel portal and supported tunnel track where the Channel crossing is visible. | Match the city and country halves at both ends. Register portals, approaching terrain and darkness as finite placements with a clear rail corridor. |
| Optional intrigue | A single route-specific cutout or effect when the route calls for it. | Place at one authored position, with quiet track on either side. Store its position apart from the loop tiles. An ordinary crossing can use none. |

Build the long quiet run from the shared country assets first. Review multiple repeats, both city joins and both directions before adding more panels. Check the widest supported crop, track support and level continuity at portals, and that landmarks and sightings pass once. Keep any mandatory crossing visible only for its assigned stretch of travel.
