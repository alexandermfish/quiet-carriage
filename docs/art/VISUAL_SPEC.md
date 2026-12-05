# Visual style spec

Use this spec to review a new train, landscape, interior, or visual effect in the game. The [art direction](DIRECTION.md) explains the intent, and the [scenery spec](SCENERY_SPEC.md) defines the asset layers, rail framing and station workflow. The highest priority is that the train, landscape, light and interface belong together, even when the railway moves between places with very different visual styles.

## What stays consistent

| Area | Check at normal in-app size |
| --- | --- |
| Composition | Read the big shapes first. Each view has one clear point of interest and room for the eye to rest. Put one detail in the scene that could only belong to this place. Keep that detail beyond the rails so the line reads as an open path through the view. |
| Depth, edges and detail | Nearby surfaces have clearer edges and stronger local contrast. Distant silhouettes simplify into broad shapes. Paint the landscape in deliberate planes. Use fine line art for the train and details that explain its construction. Give repetitive shapes a reason to repeat. |
| Material and light | Train, scenery and window frame agree on light direction and time of day. Distinguish painted metal, glass, wood, stone and water by their shapes and light response. Give every bright accent an identifiable source. Use deep shadows and luminous colour where the scene calls for them. |
| Train and tracks | The [official slate mechanical train](../../assets/art/train-mechanical.png) sets the starting proportions, railway line weight and matte finish. The rail contact is stable, and wheels and rods remain readable in motion. Set the scale by a vehicle’s height and the rail line. When a carriage is added, the train can extend through the frame at the same scale. |
| Camera and interface | In Outside view, keep a continuous open rail corridor and leave room ahead of the locomotive to read its direction of travel. Frame the scene with distant landforms and a few fleeting foreground silhouettes. Window frames the same place from aboard, with enough opening to take in the view. Keep the paper notebook, enamel arrivals board, clock and focus states legible over every palette. |
| Movement and effects | Use layered motion to reveal depth. A recognisable landmark appears in a deliberate position and travels past once per encounter. Let bright effects stay local to their source, and preserve pause and reduced-motion behaviour. |

## What regions can change

Choose the skyline, palette, architecture, weather, surface treatment and level of strangeness for the place. A reservoir can feel open and sun-warmed with broad brush planes. A night town can use harder architectural shapes, deep blue haze and small amber windows. Both should hold up with the same train silhouette, materials, camera conventions and UI. Where a stranger story calls for a more pronounced style shift, establish which features of the location are changing and keep enough familiar cues to recognise the railway.

Use the [mid-detail Reservoir Branch study](../../assets/art/drafts/daytime-routes/reservoir-mid-detail.png) as the official scenery reference. Keep immediate railway architecture and rail geometry crisp against the broad painting. Group the land and sky into large, clear shapes, with a second tier of brushwork around landmarks, banks and changes of material. Keep the distant ridge strokes sparse and make the separation between grass, stone, water and shadow read at game size.

When proposing a new look, use the [reference catalogue](references/README.md) to name the specific thing each reference contributes, such as a distant ridgeline pulling the eye towards a settlement or a shaded interior framing bright sky. Record the place, intended light, foreground/middle distance/horizon, point of interest, and what the player will see change as the train moves. Keep original textures and their prompt or source notes with each draft.

## How landscapes connect along a route

Start on the station, glimpse the town behind it as the train leaves, and give most of the ride to looping country. The approach reverses the order and gives the station the final focus. Use the same visual identity in both directions, with placements that fit each approach. Carry a ridge, shore or treeline through the joins so the route reads as one place. Show distinctive vistas or strange sightings at finite positions, separated by long stretches of ordinary scenery. Across regions, use changes in vegetation, landform, weather and building materials to carry the sense of distance.

Use the [scenery asset design and review system](SCENERY_ASSET_PRODUCTION.md) to break down a place and check it as a full scene.

## Dynamic light and weather

- **Paint scenery in separate depth layers.** Keep the rail corridor clear along the whole frame. Use only passing silhouettes, such as low grasses, reeds or a brief trackside post, in front of the train. Keep these independent of the backdrop and let them pass quickly. Banks and one-off structures sit beyond the rails and pass at a middle rate. Distant ridges drift slowly. The deepest backdrop may include painted clouds; add independently moving medium-far, mid and close cloud layers above it for parallax. Keep this sky stack separate from moving middle terrain, with deliberate occlusion and weather/light compatibility. Use broad material directions and masks for water, exposed stone, vegetation and emissive windows where they help the same bank hold up at noon, in shadow and under moonlight.
- **Select authored painterly clouds for the weather.** The default uses existing painted clouds in separate depth bands; a larger curated library remains planned. Match the mid-detail study's substantial asymmetric banks, luminous warm planes, broad cool shadows and broken brush edges. Keep recognisably different forms, from sparse cumulus and streaks to deep overcast banks, with deliberate open sky. Give cloud layers independent wind-driven motion and gradual coverage changes. In a storm, gather a bank over the horizon and let rain and muted light follow as it arrives. [Reference analysis and production proposal](CLOUD_LIBRARY_PROPOSAL.md). At 50% coverage use large background banks; at 100% fill the sky with cloud. The first stable per-depth selection and deep ceiling are implemented; broader weather families still need curation.
- **Use conditions from the region being travelled.** Use the actual location and its [weather support](../lore/PLACES.md). Blend current observations across regional changes and use a seasonally plausible fallback offline. Use cloud cover, wind direction and speed, precipitation type and intensity, and temperature to drive the visuals. Snow can fall slowly in depth layers when the observation or fallback indicates snow. Give water, sheltered land and exposed ground their own light response.

## Prototype check

Earlier review on Windows using 1120 × 720 Outside and Window captures, including a later position, a midnight capture, and the selected mechanical draft in an isolated preview. The draft uses its painted values in that preview. Integration of its wheel motion and lighting remains open.

| Check | Finding |
| --- | --- |
| Place and composition | **Needs work.** The hills have useful painterly depth, but several stretches read as the same low green ridges above a straight band of water. The small house and cypresses carry most of the local character. The train obscures much of the water in Outside, and a later position exposes mirrored foreground plants. |
| Outside framing | **Wider draft is promising.** The active two-coach sprite covers about 90% of the frame width. The selected one-coach draft was compared at the current coach height of about 138 px and at about 121 px. The wider version leaves more space on both sides and the three driver rims still read in the still. Verify the animated rod at that size before adopting it. |
| Shared materials | **Partial.** The mechanical draft’s matte slate and stone-grey surfaces give us a useful reference. The bright cyan and white Window frame feels glossier, and the sky’s smooth clouds and visible rays feel more graphic than the brush planes below them. |
| Change in atmosphere and style | **Unproven.** The current day and night views reuse the same landscape, with changes to light and cloud. The project still needs one deliberately composed place and a second, visibly different scene that reads as part of the same world. |

## Next art check

**Build the London departure and London-country join first.** Compose the shed exit, brick backs, thinning buildings, completed wall/earth/hedge handoff and open fields at a shared camera scale. Review day and night with the actual train and UI. The Reservoir Branch study remains a reference for paint, light and landscape scale; its earlier destination sequence is not the current production brief.

1. Capture the approach and reveal in Outside at normal window size. Start the Outside framing trial at about 12% smaller per vehicle, keeping the rail contact fixed and leaving room ahead of the locomotive. Check whether the spillway remains visible and the wheels still read.
2. Watch the full approach in motion. Check that the countryside has time to establish itself and that both ends of the dam visibly join their banks through the reveal. Keep the rail contact steady and let nearby silhouettes establish speed.
3. Before expanding the landscape set, pair the reservoir with one still of a different style, such as a window-lit architectural town in blue haze. Keep the train and UI fixed. Use the checks above to decide which visual rules survive the change of place and which need refining.
4. Run the same layered view in clear daylight, blue hour, an approaching rainstorm and snow. Check that weather changes are legible without a hard cut, the same place remains recognisable under different light, and the clouds drift independently of the foreground. Use fixed conditions for these comparisons, then try live weather at the route anchor.
