# Route and station scenery spec

The player watches one train travel through identifiable places. The view should feel open along the rails, and ordinary travel can stay quiet for minutes at a time. Use the [mid-detail Reservoir Branch study](../../assets/art/drafts/daytime-routes/reservoir-mid-detail.png) for the daytime level of detail and the [visual style spec](VISUAL_SPEC.md) for checks across regions.

Use the production guide for per-layer deliverables, generation briefs, panel registration, export and review. [Scenery asset production](SCENERY_ASSET_PRODUCTION.md)

## Asset layers and draw order

| Draw order | Layer | What goes in it |
| --- | --- | --- |
| 1 | **Sky** | Runtime sky colour, sun and moon. Current clouds are procedural and rejected; the proposed replacement selects authored painterly cloud assets by regional weather. Sky continues over scenery joins and responds to weather and time. [Cloud brief](CLOUD_LIBRARY_PROPOSAL.md). |
| 2 | **Far background** | Distant hills, mountains or a skyline. Separate art with clear alpha above the horizon. It drifts slowly. |
| 3 | **Background** | Mid-distance terrain, water, streets, buildings and distinct landmarks. Keep skyline openings transparent where the far background should show. Position a named landmark once along the route. |
| 4 | **Track bed** | Rail, sleepers, ballast and the supporting bank or platform share one repeatable strip. Use transparent space above the rail. Keep the ground continuous from the ballast to the bottom of the view. |
| 5 | **Train** | Draw the train on the shared railhead line. Its wheels, rod and position follow the same track and travel state. |
| 6 | **Foreground** | A separate transparent overlay drawn in front of the backgrounds and train. Sparse low grasses, reeds or a passing post move faster than the track bed. Let the train and the line ahead stay readable. Keep close walls, rocks and trees beyond the rail corridor. |
| 7 | **Interface** | The notebook, clock and controls sit above the scene. |

A full painting can establish composition and colour. Prepare sky, far background, background, track bed and foreground as independent runtime layers, with alpha edges where a layer behind should show. Review the assembled frame at normal in-app size. Align the top of the rail with the bottom of the wheels and carry the supporting bank below the ballast, down to the bottom of the frame.

Paint the rail, sleepers, ballast and bank together on the same track-bed tile, as in the [grassy track-bed study](../../assets/art/drafts/daytime-routes/grassy-track-bed.png). Match the train's fine graphite line weight, matte steel and restrained wood colour. Use fine outlines and grouped shapes on both sides of the ballast-to-grass boundary. Let the grass meet the stone in irregular tufts, with small earth patches where the slope is worn. Repeat the whole strip at the track's speed, keeping the railhead and sleeper rhythm aligned across tile joins. Give the foreground silhouettes their own texture and faster movement.

## Wide backgrounds and viewport crops

Author main and far backgrounds on separate wide canvases. Start a route study at 8192 × 3072 source pixels per painted depth layer, with wider runs assembled from adjoining panels where travel needs them. The source run must exceed 5120 px in width. At two source pixels per logical scene pixel, the example gives 4096 × 1536 logical pixels before cropping. Reserve enough sky and ground above and below the composition for the tallest supported crop. Reserve horizontal room on both sides for the widest crop and for each layer to drift during the shot. Check coverage at the start and end of the travel range.

Use a shared scene origin and register each panel, terrain mask and landmark to it. Carry ridgelines, shores and broad values through joins. Keep main and far backgrounds moving throughout the leg at different speeds, with repeatable stretches and placed landmarks covering long runs. Keep the runtime sky continuous above both layers.

Give each scene its own motion intensity. On departure, let the platform pass into a brief view of the town, then into countryside. Quiet stretches and idle screens can sustain only subtle ambient drift. Resizing changes the visible area while the current scene keeps its pace.

Keep each layer at its authored logical scale as the player resizes Outside. A wider window reveals more to either side of the camera centre. A taller window reveals more above or below the rail-relative vertical anchor. Keep the current travel position and the train's wheel contact through the change. Use shared registration for any tile or resolution variant so the visible crop and parallax stay consistent. Preserve the original wide plates and prepare runtime tiles sized to the memory budget. Load visible tiles and neighbouring tiles needed for travel, and measure residency on the target hardware. See the [performance contract](../testing/PERFORMANCE.md).

## Per-scene framing

Share the train and rail layout across scenes. Give each shot a background zoom and a near-foreground profile. The example below gives the reservoir a wider view and grass at the bottom. Bellweather can bring the buildings slightly closer and leave just a little verge in an approach shot. Values are starting points for review at 1120 × 720.

```toml
[shot.reservoir_countryside.outside]
rail_y = 0.80
train_scale = 0.88
background_zoom = 1.00
foreground_height = 0.080
track_bed = "grassy_track"

[shot.bellweather_station.outside]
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

On Reservoir Branch, Bellweather's outskirts give way to broad stretches of fields, hedgerows and wooded hills. Let this countryside carry most of the leg. Open onto water later, then reveal the dam once at a narrow part of the valley. Set both abutments into continuous land on opposite banks. Carry each landform into the adjoining panels so the banks remain legible as the dam enters and leaves the crop. Show the impounded water and a lower outflow where the viewing angle allows.

Keep distinctive landmarks and strange sightings out of the repeating countryside. Place them at finite route positions and leave long intervals of ordinary travel between them. A quiet leg is a valid outcome. Pause, camera switches and viewport resizing preserve the crossing in progress. See the [Reservoir Branch review](RESERVOIR_BRANCH_REVIEW.md) for the physical blockout and full-leg checks.

Random scenic events typically last five minutes. Put much of the landscape far from the railway and use slow, continuous parallax so the view can linger. Plan finite plate coverage for that full viewing time, including the widest crop and supported pace changes. Entrance and departure belong to the same physical landscape. The proposed [route timeline](../features/ROUTE_TIMELINE.md) supplies progress between stations and event timing; its general scheduler is not yet implemented.

Start each station brief with one real place and a few specific traits worth carrying over. Record a source for building material, roof and street forms, and how the buildings sit in their terrain. Make the fictional town's arrangement and distinguishing landmark original. For a **Bellweather study**, Bath suggests pale limestone terraces following the contours of a green valley. Give Bellweather a particular street running down to a small bridge and vary massing around that street. Use selective window and chimney marks so the town has a clear focal group at screen size. [Bath World Heritage Site](https://www.bathworldheritage.org.uk/bath-world-heritage)

Keep the architecture reference and [weather anchor](../lore/CITY_MAPPING.md) in distinct scene fields. The weather anchor supplies local conditions for moving clouds, rainfall or snowfall and light. Carry those conditions across layers and regional transitions so a live update changes the same view gradually. Use stable clear, blue-hour, storm and snow presets for repeatable art checks.

## Acceptance checks

1. Check straight travel across the whole Outside frame at standard and small window sizes. Look for space ahead of the locomotive, consistent wheel contact, a supported rail bed and independently moving foreground silhouettes.
2. Watch the rail and bank repeat for a full tile. Check fine line weight beside the train, railhead continuity, sleeper rhythm and whether the grass and ballast meet cleanly while scrolling.
3. Compare wide countryside with a closer station approach using the same train. The artwork can become denser near town. The stage hierarchy, local scale and foreground occlusion should still feel continuous.
4. Check the layers at noon, blue hour, in a storm and in snow. Keep the key silhouette, open track and interface readable through weather changes.

5. Pause at the same travel position and drag the Outside window wider, narrower, taller and shorter. Check that a distinctive background feature keeps the same logical size, that the crop reveals the edges cleanly and that the wheel contact holds. Resume and watch both painted depths scroll through quiet stretches and across panel joins.
