# Route and station scenery spec

The player watches one train travel through identifiable places. The view should feel open along the rails, and ordinary travel can stay quiet for minutes at a time. Use the [mid-detail Reservoir Branch study](../../assets/art/drafts/daytime-routes/reservoir-mid-detail.png) for the daytime level of detail and the [visual style spec](VISUAL_SPEC.md) for checks across regions.

Use the production guide for per-layer deliverables, generation briefs, panel registration, export and review. [Scenery asset production](SCENERY_ASSET_PRODUCTION.md)

## Asset layers and draw order

| Draw order | Layer | What goes in it |
| --- | --- | --- |
| 1 | **Sky and cloud depth stack** | Runtime sky colour, sun and moon; deepest backdrop may contain painted distant clouds. Superimpose independent medium-far, mid and close cloud planes with increasing parallax. The default uses painted cloud banks and a continuous deep ceiling at full coverage. Sky/weather continue across scenery joins. [Cloud depth contract](CLOUD_LIBRARY_PROPOSAL.md#depth-stack). |
| 2 | **Far background** | Distant hills, mountains or a skyline. Separate art with clear alpha above the horizon. It drifts slowly. |
| 3 | **Background** | Mid-distance terrain, water, streets, buildings and distinct landmarks. Keep skyline openings transparent where the far background should show. Position a named landmark once along the route. |
| 4 | **Track bed** | Rail, sleepers, ballast and the supporting bank or platform share one repeatable strip. Use transparent space above the rail. Keep the ground continuous from the ballast to the bottom of the view. |
| 5 | **Train** | Draw the train on the shared railhead line. Its wheels, rod and position follow the same track and travel state. |
| 6 | **Foreground** | A separate transparent overlay drawn in front of the backgrounds and train. Sparse low grasses, reeds or a passing post move faster than the track bed. Let the train and the line ahead stay readable. Keep close walls, rocks and trees beyond the rail corridor. |
| 7 | **Interface** | The notebook, clock and controls sit above the scene. |

A full painting can establish composition and colour. Prepare sky, far background, background, track bed and foreground as independent runtime layers, with alpha edges where a layer behind should show. Review the assembled frame at normal in-app size. Align the top of the rail with the bottom of the wheels and carry the supporting bank below the ballast, down to the bottom of the frame.

Owner clarification, 4 December 2026: **layer terrain over terrain rather than crossfading neighbouring paintings**. Each region needs a deliberate kit: quiet far support, several compatible middle pieces with authored overlaps, a continuous rail support and sparse foreground. Use silhouettes and real occlusion to reveal the layer behind. Do not mirror recognisable hills, dissolve between incompatible slopes or claim variety from the same middle PNG at different offsets. Put memorable features at finite placements. Registration, underlap, direction and crop limits belong to that regional brief; the shared machinery reads those choices. See the [manifest contract](ASSET_MANIFEST.md).

The [owner's rolling meadow reference](references/README.md#meadow-reference--4-december-2026) contributes a sense of rushing close ground beneath broad rolling hills and a lingering horizon. It supplies movement/composition direction, while the official slate train remains the vehicle reference. Establish depth through relative travel and overlapping forms before adding effects. The older shader crossfade has been removed. Current downland drafts still loop one image per depth. The native manifest now supports ordered finite middle pieces over quiet support, without wrapping or crossfading; compatible painted pieces and native join acceptance remain outstanding. [Composition implementation and limits](../testing/releases/0.1.0/COMPOSITION_CHECKPOINT.md).

Owner clarification after the native screenshots, 4 December: middle plates need **completed irregular painted side silhouettes**, with geometric overlap and stable alternating over/under order. Use compatible trees, houses or small clusters to obscure selected joins, attached to the same ground plane and displacement as the join. Random placement is planned once per journey; resize/pause must not reshuffle it. Avoid a repeated object every tile. Judge conspicuous repeated layouts over a **30-minute ride**, not just one loop. This needs both composition machinery and enough distinct compatible art: reordering one opaque clipped PNG cannot establish finished edges or low repetition. No dissolve is permitted as a shortcut.

The owner's follow-up on the current native capture matrix is that the scene still is not seamless and the asset edges are too sharp. This is an unresolved visual defect. Finish forms before exporting: let slopes taper and vegetation interrupt the contour, leaving transparent space around complete painted shapes. Keep contour softness appropriate to the painted depth; do not replace a rectangular crop with a conspicuous polygon cut, a uniformly feathered alpha band or blurred whole layer. Inspect the exposed edge and its overlap at native scale. Current runtime exports and the failed precision study do not pass this requirement.

Paint the rail, sleepers, ballast and bank together on the same track-bed tile, as in the [grassy track-bed study](../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/grassy-track-bed.png). Match the train's fine graphite line weight, matte steel and restrained wood colour. Use fine outlines and grouped shapes on both sides of the ballast-to-grass boundary. Let the grass meet the stone in irregular tufts, with small earth patches where the slope is worn. Repeat the whole strip at the track's speed, keeping the railhead and sleeper rhythm aligned across tile joins. Give the foreground silhouettes their own texture and faster movement.

## Wide backgrounds and viewport crops

Full-screen art targets a good 2560×1440 output, with additional world coverage for camera crops/travel. Compare a conservative upscale before regenerating solely for pixel dimensions; source/export size and actual native quality remain separately recorded and reviewed. [Production resolution guidance](SCENERY_ASSET_PRODUCTION.md#plan-for-viewport-and-travel). The editable [departure blockout](../../assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001/README.md) provides 1440p planning views; its geometric 1× tiles are diagnostic, not final art. Native presentation at 1440p must still be verified separately.

Author main and far backgrounds on separate wide canvases. Start a route study at 8192 × 3072 source pixels per painted depth layer, with wider runs assembled from adjoining panels where travel needs them. The source run must exceed 5120 px in width. At two source pixels per logical scene pixel, the example gives 4096 × 1536 logical pixels before cropping. Reserve enough sky and ground above and below the composition for the tallest supported crop. Reserve horizontal room on both sides for the widest crop and for each layer to drift during the shot. Check coverage at the start and end of the travel range.

Use a shared scene origin and register each panel, terrain mask and landmark to it. Carry ridgelines, shores and broad values through joins. Keep main and far backgrounds moving throughout the leg at different speeds, with repeatable stretches and placed landmarks covering long runs. Keep the runtime sky continuous above both layers.

Give each scene its own motion intensity. On departure, let the platform pass into a brief view of the town, then into countryside. Quiet stretches and idle screens can sustain only subtle ambient drift. Resizing changes the visible area while the current scene keeps its pace.

Keep each layer at its authored logical scale as the player resizes Outside. A wider window reveals more to either side of the camera centre. A taller window reveals more above or below the rail-relative vertical anchor. Keep the current travel position and the train's wheel contact through the change. Use shared registration for any tile or resolution variant so the visible crop and parallax stay consistent. Preserve the original wide plates and prepare runtime tiles sized to the memory budget. Load visible tiles and neighbouring tiles needed for travel, and measure residency on the target hardware. See the [performance contract](../testing/PERFORMANCE.md).

## Per-scene framing

Latest direct owner request, 4 December: default movement is **Express at 2.4×**, with country backgrounds feeling slightly farther away. Country depth presentation applies 0.92 scale about the rail-relative scene origin and 0.8 of authored travel, preserving relative far/middle rates, registration and cover attachment. Native quad-budget estimation accounts for the wider world revealed by that scale. Railway/station geometry keeps its separate 0.8 projection. The train has a noticeable slow horizontal drift bounded to ±24 logical pixels, combining 240- and 630-travel-unit rhythms driven by integrated scenery travel; wheel/rod source anchors and rotation use the same displayed train position and relative rail displacement. Scenery pause, scenic hold and arrival freeze it. No vertical bounce or world-clock animation is added.

The post-reset near-camera pass uses a separate London-country grass profile in
`assets/art/scenery/london-country/production/verge.toml`. Sparse complete grass
silhouettes pass at 230 logical pixels per travel unit (about 2.57× projected
track displacement), selected once per immutable world cell. The foot sits below
the crop and visible leaf tips clear the wheels even at the minimum size. Most
of the ride stays unobstructed; this is generic local dressing, not a geographic
scenic event or a fixed five-minute sighting. It freezes with travel at scenic
stops and motion pause, while cloud wind retains its independent behaviour.
The first clump is a draft; more vegetation variants and deliberate tree passes
still need art review. Existing terrain joins are not concealed or accepted by it.

London's finite station uses its defined architectural exit without opacity fading. City-to-country travel is visible and spatial, with countryside behind the outgoing city rather than a black transition. A deliberately painted outskirts connector and urban/open-track join remain required; the present clipped city boundary is provisional and cannot pass final art review. See the [London EXIT brief](regions/london/ASSET_GENERATION.md#exit-city).

Share the train and rail layout across scenes. Give each shot a background zoom and a near-foreground profile. The example below gives London country a wider view and grass at the bottom; the London station approach brings buildings closer with less verge. Values are illustrative starting points, not final framing or 1440p acceptance.

The latest framing request is a smaller train and finer, longer visible railway, as if viewed from farther away, leaving more landscape in view. The shared rail camera now projects train, rails and station geometry at 0.8 of their authored logical size, with rail contact at 0.80 of viewport height. Distant layers retain their manifest scale. Wide crops reveal more track; tall crops extend only the bottom support texel row below the complete rail image instead of enlarging railway geometry. This is a bounded fallback pending a deeper painted bank, not an approved visual treatment. [Geometry checks and native verification limits](../testing/releases/0.1.0/FRAMING_CHECKPOINT.md). The illustrative shot records below remain proposed data, not a loaded per-shot configuration.

```toml
[shot.london_country.outside]
rail_y = 0.80
train_scale = 0.88
background_zoom = 1.00
foreground_height = 0.080
track_bed = "grassy_track"

[shot.london_station.outside]
rail_y = 0.82
train_scale = 0.88
background_zoom = 1.12
foreground_height = 0.045
track_bed = "station_track"
```

- `rail_y` is the railhead measured from the top as a fraction of viewport height. Wheel contact uses the same value. The track-bed tile carries supporting earth or platform continuously to the bottom at every supported size.
- `train_scale` is relative to the current reference train size. Preserve a plausible sleeper and ballast scale with the train, and keep its forward path visible.
- `background_zoom` multiplies the authored background scale for the shot. It stays fixed during resize. Account for it when checking the painted area needed for all crop sizes and parallax positions.
- `foreground_height` caps the visible passing silhouettes as a fraction of viewport height. The cap can vary with the setting while the embankment under the rails stays continuous.

Prototype framing controls can be tried in the isolated preview. The example is a proposed scene-data format for the game.

## Route sections and stations

Treat the route as one continuous view. Start at the station, let the town pass briefly in the background, and settle into looping countryside. On approach, the order is countryside, a glimpse of the town, then the station. City assets can overlap naturally in the view. Stage their positions along the line and carry the terrain, track, weather and motion through the whole passage. Use the [city asset packet](SCENERY_ASSET_PRODUCTION.md#city-asset-packet) for the station, town and countryside joins.

Start with London and London country. The station and brick railway approach give way to lower buildings, trees, a completed retaining-wall/earth/hedge handoff and quiet open fields. Compose both ends of this passage together. The current surface blockout is a continuity study; the researched London route includes tunnels, and the blockout does not establish a literal surface itinerary. No fictional-city mapping is required.

Keep distinctive landmarks and strange sightings out of the repeating countryside. Place them at finite route positions and leave long intervals of ordinary travel between them. A quiet leg is a valid outcome. Pause, camera switches and viewport resizing preserve the crossing in progress. See the [Reservoir Branch review](RESERVOIR_BRANCH_REVIEW.md) for the physical blockout and full-leg checks.

Random scenic events typically last five minutes. Put much of the landscape far from the railway and use slow, continuous parallax so the view can linger. Plan finite plate coverage for that full viewing time, including the widest crop and supported pace changes. Entrance and departure belong to the same physical landscape. The proposed [route timeline](../features/ROUTE_TIMELINE.md) supplies progress between stations and event timing; its general scheduler is not yet implemented.

Start each station brief with the actual city and its researched railway approach. Record sources for materials, roof and street forms, and how buildings meet their terrain. London uses St Pancras and its approach directly, without a Bath/Bellweather substitute. Record any camera compression or simplification as a composition choice; later strangeness can develop from this familiar setting.

Keep the architecture reference and [weather anchor](../lore/PLACES.md) in distinct scene fields. The weather anchor supplies local conditions for moving clouds, rainfall or snowfall and light. Carry those conditions across layers and regional transitions so a live update changes the same view gradually. Use stable clear, blue-hour, storm and snow presets for repeatable art checks.

## Acceptance checks

1. Check straight travel across the whole Outside frame at standard and small window sizes. Look for space ahead of the locomotive, consistent wheel contact, a supported rail bed and independently moving foreground silhouettes.
2. Watch the rail and bank repeat for a full tile. Check fine line weight beside the train, railhead continuity, sleeper rhythm and whether the grass and ballast meet cleanly while scrolling.
3. Compare wide countryside with a closer station approach using the same train. The artwork can become denser near town. The stage hierarchy, local scale and foreground occlusion should still feel continuous.
4. Check the layers at noon, blue hour, in a storm and in snow. Keep the key silhouette, open track and interface readable through weather changes.

5. Pause at the same travel position and drag the Outside window wider, narrower, taller and shorter. Check that a distinctive background feature keeps the same logical size, that the crop reveals the edges cleanly and that the wheel contact holds. Resume and watch both painted depths scroll through quiet stretches and across panel joins.
