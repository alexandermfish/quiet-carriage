# Scenery asset design and production

Use this workflow to deliver a route section that can be cropped at a fixed scale, move in depth, and take the game's lighting and weather. Begin from the scene's composition and references. Use the mid-detail Reservoir Branch study for brush economy and the grassy track bed for rail geometry and line weight. [Scenery spec](SCENERY_SPEC.md) · [Visual style](VISUAL_SPEC.md) · [Reference catalogue](references/README.md)

The wide-plate workflow is the production target. The sizes and coordinates below are starting points for an art pass. Check the current renderer contract before replacing active assets. [Prototype asset contract](../../assets/art/README.md) · [Engineering contracts](../engineering/PARALLEL_DEVELOPMENT.md)

## City asset packet

Start with a brief for the place and a labelled sketch of the line through it. Mark rail and ground levels, which side of the track buildings stand on, the platform edge, road and water connections, dominant roof shapes, and where the town skyline becomes visible. Choose a few distinguishing motifs and a shared palette. Record architectural references separately from the [weather anchor](../lore/PLACES.md).

| Part | Produce | Check in context |
| --- | --- | --- |
| Station | Platform track bed, near platform or canopy pieces where needed, station building and a separate sign or lamp layer where the game supplies text or light. | Train and platform align. Doors open toward a plausible platform. Near elements occlude only what their positions justify. |
| Town massing | One or more middle-depth groups of streets, roofs and building blocks. Make any distinctive building or bridge a finite placement. | Buildings meet the ground, streets can reach the station and the same roofline is recognisable from both travel directions. The town reads during a brief glimpse. |
| Far profile | An independent ridge, distant neighbourhood or skyline that sits behind the main town silhouettes. | Distant landmarks keep their relative scale. Terrain makes sense behind the buildings as the crop and parallax change. |
| Outskirts and join | Shared ground profile, gardens, walls and fields tying the station and town into the local countryside kit. | The track, slope, drainage and field boundaries carry across the join. Town geometry gives way to open land gradually. |
| Countryside kit | Compatible repeatable land, track bed and verge runs with quiet variants. | The most memorable forms belong to finite landmarks or sightings. The repeated terrain reads as the same district over several cycles. |

Compose the same authored place in both directions. Departure starts at the station, holds a brief town glimpse in the background, then settles into countryside. On approach, the countryside gives way to the familiar skyline and then the station. Reuse the city's pieces and placements where geography permits. Use direction-specific crops or supporting art when the view needs it. Lettering and recognisable architecture keep their orientation in the world. Position seams within quiet terrain so that station, town, and country can share the frame. Place rare intrigue separately along the route.

List every visible layer in the city's EXIT and ENTRY inventories, including shared runtime layers and any directional pieces. Give the connection its own sparse INTERLUDE inventory for countryside loops, city overlaps and finite features. These labels define the asset sets for a continuous journey. See the [regional index](regions/README.md) for the London and London–Lille examples.

For London, start with St Pancras, the lower roof extension and brick railway approach, then compose the outskirts and London country together. Block out their shared ground, rail support and thinning skyline before commissioning individual pieces. [London brief](regions/london/ASSET_GENERATION.md)

## Regional keywords

Store these in the [real-city profiles](regions/README.md), with a TOML keyword profile and a separate asset-generation brief per city. The [route map](../../assets/routes/map.json) selects the actual city profile directly.

For each city, identify the researched terrain, materials, architecture and railway forms that make the place recognisable. Record framing, scale compression and necessary simplifications in the brief, keeping streets, water and rail support physically coherent. Do not invent a renamed counterpart or require fictional visual differences. London is London; later strangeness remains separate direction.

Start every scenery brief with a short, source-backed keyword set for a real landscape region. Tag a city kit and its connecting route with the regional profile, then add keywords local to the town or stretch. Use observable features that a painter can place. Give each keyword a reference and a job in the scene.

| Keyword group | What to capture | Where it guides the art |
| --- | --- | --- |
| Landform and water | Valley shape, ridge profile, slope, drainage, shore material and water level. | Far profile, middle terrain and physical joins. |
| Vegetation and land use | Field size, boundary plants or stonework, tree groups, ground cover and seasonal variation. | Repeatable country, track bank and verge. |
| Settlement and railway | Building materials, roof forms, density, street layout, platforms and embankments. | Station, town massing and the town-to-country join. |
| Light and weather | Typical atmospheric character and the local effect of water, exposure or altitude. | Palette and weather review. Resolve live conditions through the separate weather anchor. |

For London and London country, use the sourced St Pancras/railway approach and Kent keyword groups in the [London profile](regions/london/city.toml). Each asset inherits the traits relevant to its layer. Use London conditions for the first weather preview and check the assembled scene against the physical plan. [Places and weather](../lore/PLACES.md)

## Deliver the scene in layers

Paint one small assembled study first. Mark the clear rail corridor, intended crop, relative depth, major forms and the edge through which the next panel enters. Use that study and a common palette swatch as references for all the layers.

| Layer | Deliverable and transparency | Register to the scene | Motion |
| --- | --- | --- | --- |
| Sky / deepest backdrop | Runtime sky and weather, optionally a painted deepest cloud mass in the backdrop. Add separate medium-far, mid and close cloud planes above it; see the cloud brief. Ordinary terrain openings stay transparent. | Align the horizon; preserve the backdrop's weather/light compatibility and terrain occlusion. | Deepest mass lingers; overlay planes have distinct camera parallax and independent wind drift. |
| Far background | Wide RGBA ridge, hills or distant skyline strip. Keep clean alpha above its silhouette and paint a solid underlap wherever the midground edge could expose it. Use broad cool shapes with sparse detail. | Record the strip origin and the silhouette height where it joins the next panel. | Slow continuous drift. Repeat low-information stretches when useful. |
| Middle background | Wide RGBA panels for the shore, fields, streets or town massing. Keep openings clear for the far ridge and sky. Carry the land or water well below the track's visible edge. Place the finer brushwork around changes in material. | Record each panel's origin, overlap and shared features. Match shorelines, contours and roof profiles at joins. | Continuous passage at a higher rate than the far background. Compose distinct panels where the player should notice progress. |
| Landmark | Individual RGBA cutout for a spillway, bridge, pump house or other named feature. Keep the surrounding layer intact behind it. Export separate material or emission masks when they have a clear use. | Record the placement point both inside the cutout and in the scene, usually its base at the waterline or on the ground. | Passes once at its authored position and moves with its depth layer. |
| Track bed | Repeatable RGBA strip containing the rail, sleepers, ballast and supporting ground or platform. Keep the air above the visible bed clear. Opaque supporting earth continues through the bottom of the crop. | Record railhead row in source pixels, its fraction of image height, the tile's horizontal period and visible depth below the rail. Keep railhead position and sleeper spacing continuous across a full repeat. | Moves with train travel. The train and bed share a wheel contact line. |
| Verge | Individual RGBA silhouettes for low grasses, reeds or a brief trackside post. Keep the shapes sparse, low and separate from the bed. | Record each cutout's bottom anchor and visible bounds. Keep groups out of the wheel and rod area at the reference crop. | Passes faster than the bed in irregular groups. |

Use the same material colours and restrained, broadly diffuse daylight across plates. Paint the value changes needed to describe the shape of a hill or building. Leave time-of-day shadows, glowing windows, precipitation and transient effects to their dedicated material masks or runtime layers. Owner clarification permits clouds in the deepest backdrop, with additional independent cloud planes for parallax; do not bake the whole moving atmosphere into the middle terrain. Keep the train, characters, signage with live text, interface and journey machinery separate from the paints. An encounter or story sighting can have its own cutout and position so its discovery logic stays with the route.

## Plan for viewport and travel

The first local resampling/export path is implemented in
[`tools/assets/upscale.py`](../../tools/assets/README.md#local-upscale-and-bounded-export).
It produces a complete review plane plus registered, guarded tiles without
new generation calls. Inspect the enlarged painting before native integration.

Owner requirement, clarified 4 December 2026: full-screen artwork must support a good **2560×1440 result**. Compare upscaling cost/quality before regenerating a useful lower-resolution source solely to meet that size. Earlier agent-authored wording banned upscaling too broadly. A conservatively upscaled export is eligible for review, not automatically accepted: preserve original dimensions and provenance, record the enlargement/crop, and inspect paint, geometry and alpha at actual target size and native scene scale. [Cost comparison and acceptance method](../reviews/2026-12-04-upscale-and-cloud-depth.md). Small components need the density/coverage of their placed rectangle, not necessarily a full 16:9 canvas. Source size, export size, requested window size and actual native capture size are distinct. The [departure blockout](../../assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001/README.md) contains planning renders, not native 1440p acceptance or finished paintings.

Use one scene coordinate system for all layers, with x increasing along the line and y increasing down from the railhead. Register each asset's top-left in logical scene pixels. At export, record its dimensions, source pixels per logical scene pixel and any trim offset. Keep colour and material masks aligned at the same dimensions. The placement note belongs with the art packet and uses plain text or a table.

Plan middle and far source runs wider than 5120 px. Start with a joined **8192 × 3072 px** study per depth layer at **2 export px per logical scene px**. That supplies a 4096 × 1536 logical painting. Treat this as a registration/coverage target, not proof of genuine detail or a mandate to regenerate. If more world coverage is needed, extend the composition in adjacent passes and paint through the joins. If only pixel density is short, trial upscaling and inspect it. Upscaling a narrow painting preserves its existing world coverage; it cannot create new scenery. Enhance a shared plane before cutting runtime tiles, retaining exact guard samples and registration.

For each finite layer, size the joined width in logical pixels to at least the widest crop plus its full signed-motion span (maximum offset minus minimum offset) plus edge margins on both sides. For example, a 2560 px wide crop, 1300 px of middle-layer travel and a 64 px margin per side need 3988 logical pixels, or 7976 source pixels at 2×. Give the far layer its own span. Check the full vertical extent around the rail anchor for the tallest crop. For long stretches of countryside, reuse compatible low-detail panels between placed landmarks. Add unique width for a town approach or a departure reveal that would expose a repeated skyline.

Plan travel for the shot and preserve that travel when resizing. The Outside camera makes a centered horizontal crop and anchors vertical cropping to the shared rail line. A departure can let the station pass before a brief town view opens into countryside. Quiet travel and idle views can use subtler drift. Name the intended intensity, depth order and important reveal positions so the renderer can use the same continuous accumulated travel through panel joins. The route owns train pace, elapsed focus time and weather sampling.

## Generate or paint the plates

Attach the assembled study, the labelled palette, a crop or annotated layout at the reference scale, and the preceding panel when extending. Freeze the view angle and material hierarchy. Generate one deliverable at a time and describe its edge match and intended use. These prompts are briefs to adapt with the chosen location and references.

**Far background**

> Paint a separate distant ridge for [place] in a side-on 2D railway scene. Use [palette] in broad cool matte planes, with a simple skyline and just enough variation to mark this location. Continue [ridge height and contour] through the marked overlap with the preceding panel. Return the entire transparent canvas with clean alpha above the silhouette and solid coverage below it. Leave long, quiet shapes that can drift gradually.

**Middle background**

> Paint the next middle-distance panel of [place], viewed from the same track height and angle as the reference. Carry [shoreline, hillside or roof contour] through the marked overlap at the same height and brush scale, then develop [single new broad shape]. Use clean grouped brush strokes, [palette] and restrained neutral daylight. Paint the continuous land or water below the rail corridor. Keep the far ridge and sky openings transparent. Supply [space and waterline or ground detail] so the separate landmark can sit naturally here.

**Landmark**

> Paint [specific original spillway, bridge or building] alone on transparent canvas, in the same view, scale and light as the middle panel. Keep the outline clean. Use detail around [construction or material detail] and broad values on the main surfaces. Match the marked waterline or base and preserve fully transparent openings between masonry, supports or branches. Deliver the whole object and leave space around its silhouette.

**Track bed**

> Paint one perfectly straight side-on strip of [grassy embankment or station track] from edge to edge. Give it the reference train's fine graphite line work. Set a continuous railhead at the guide row, consistent sleeper spacing and a fine matte steel head with restrained highlights. Run the ballast into low irregular grass or paving and carry supporting earth or platform to the bottom edge. Finish both ends on the same sleeper beat with matching rail and ground cross sections. Leave the air above the bed transparent.

**Verge**

> Paint [three separate groups of grass, reeds or seedheads] as sparse passing silhouettes on transparent canvas. Use the track-bed palette with a slightly stronger shape contrast and clear, tapered leaf edges. Keep the shapes low and the density uneven. Leave enough transparent space around each group to place it individually below the wheel mechanism.

## Assemble and export

Keep an `assets.toml` beside each city or connection brief. Give each asset a stable descriptive ID in lower-case kebab case, using the place or region and the feature or render role, such as `london-platform-bed` or `kent-fields-middle-a`. Use letter suffixes for interchangeable variants and indexed tile names for consecutive parts of one plate. Name colour exports with the asset ID and append the channel name to companion files, such as `london-station-detail-emission.png`.

Map the asset once and reference its ID from every scene that uses it. Put direction, travel order and route positions on scene groups or placements. Assign one-off features to fixed placements. When a draft is exported, record its actual file path and registration. Track revision and approval in the map or brief so an art replacement can retain the asset ID. The [London asset map](regions/london/assets.toml) and [London–Lille map](regions/interludes/london-lille/assets.toml) are design manifests with planned IDs.

1. Extend at the agreed scale with an overlap wide enough to see a whole shared feature. Start around 10–15% of each horizontal source panel. Record both edge coordinates, align them on the master and paint over geometry or colour jumps. Join while features still occupy the same pixels in both images. Check a full leftward passage and any intentional repeat. Reserve mirroring for terrain that survives reversal.
2. Keep layered working art and the untouched generated sources. Export lossless sRGB RGBA PNGs with straight alpha. Check the alpha channel and composite on light and dark backgrounds for fringes, painted sky remnants and accidental holes. Keep alpha edges clean at the displayed scale. Export masks only when needed and keep their registration identical to the colour plate.
3. Preserve the wide registered master. Cut runtime tiles at measured boundaries and include matching neighbour texels as padding where the sampler needs them. Exclude the padding from each tile's placed world rectangle. At RGBA8, a 2048 × 1024 texture is about 8 MiB before mipmaps and an 8192 × 3072 plate is about 96 MiB. A single PNG's disk size does not give its decoded budget. Treat tile dimensions and residency as performance decisions. Measure active tiles, decode memory and frame time before expanding the route library. [Performance contract](../testing/PERFORMANCE.md)
4. Give each export a descriptive layer name and ordered panel or tile index. Include a brief with its paint treatment, palette, source and output dimensions, placements, overlaps, masks, repeat range and reveal positions. Record full prompts, tool and model when known, reference filenames and credits, raw export size, and the edits made after generation. Keep contact sheets and review captures with the draft.

## Example scene packet

The Reservoir Branch registration study joins Shallows, Spillway and Reeds at native pixel scale. Two 128 px overlaps combine 6514 source pixels of panel width into 6258 px of scenery. The waterline registers around master source y = 466 px and a separate far ridge drifts behind it. Use the draft to review registration and movement. The dam geometry needs a new landmark pass with continuous banks. [Source files and exact prompts](../../assets/art/drafts/daytime-routes/PROMPTS.md#wide-reservoir-branch-layer-studies)

**Historical Bellweather to Reservoir Branch study**, retained as a production-method example only. It is not an active city mapping or the current London brief. Begin on limestone terraces, then spend most of the leg in open countryside. Later, bring the reservoir into view and pass the dam once at a valley narrows.

| Packet item | Example |
| --- | --- |
| Direction | Matte limestone, cool blue-grey water, fresh muted grass and a simple cool ridge. Borrow terrace rhythm and the shape of the hillside from Bath. Check the route's weather anchor in the [city mapping](../lore/PLACES.md). |
| Painted depths | Start each painted depth at 8192 × 3072 source px at 2×. Build adjoining or repeatable countryside panels to cover long countryside travel. Keep the valley banks continuous across the dam section and its neighbours. |
| Travel | Let the terraces roll away after departure. Use a restrained drift through fields, hedgerows and wooded hills. Place the dam on a late, finite section after the countryside and the first view of water. |
| Individual cutouts | Register `reservoir-dam` to both abutment points on the middle master and to the upstream waterline and downstream outflow. Record those anchors on the colour export and the terrain it joins. `grassy-track-bed` registers its railhead to y = 0. |
| References and evidence | Assembled study at the nominal crop, reference filenames and intended traits, exact prompts, tile rectangles and edge matches, plus captures across crop sizes and weather states. |

## Review in the native scene

Review generated art at three points. Keep the prompt, original output and editable layers linked so a failed check can be traced to the plate, its placement or the renderer.

1. **Inspect each export.** Check dimensions and alpha against its brief. Verify registered origins, mask alignment, rail and platform guide rows, and colour at panel edges. Check it at game size and in isolation on both light and dark backgrounds.
2. **Assemble and assess the whole place.** Capture the in-game composite with train and UI, and keep a layer overlay or labelled still for diagnosis. Trace the rail corridor, platform access, building supports, and flow of water and roads across the frame. Compare familiar sizes and light across layers. Check both ends of each bridge or dam, whether every foreground object occludes what it should, and whether two surfaces that touch move together. Write down what the image actually implies, including where that differs from the brief.
3. **Watch it in motion.** Review departure and approach, the joins between town and countryside, several full countryside repeats, and the first and last frames of a placed sighting. Use the crop and lighting checks below. Pause and resize on a join or landmark, then resume and change camera. Verify that the same place remains visible and that a sighting never wraps with the loops.

Record each finding with the capture size, route position, camera, light preset and asset versions. Say what reads physically, what breaks, which layer or placement owns the fix, and how to verify it afterwards. Repair geography, rail contact, lost silhouettes, visible joins and duplicated landmarks before approving the scene. Review the repaired composite and adjacent views as well as the individual replacement. The [reservoir assessment](RESERVOIR_BRANCH_REVIEW.md) shows this format in practice.

| Check | Pass condition |
| --- | --- |
| Reference, small, wide and tall crops | Compare 1120 × 720, 760 × 600, 2560 × 1440 and a tall crop at one paused travel position. A named feature keeps the same width in logical pixels. Wider crops reveal more scenery and tall crops preserve the rail relationship. Wheel contact holds and the forward path stays legible. |
| Far and middle | Inspect both depth layers isolated, then together. The sky shows through intended openings, the silhouette edges stay clean, and the depth difference stays readable throughout movement. Watch joins at the widest crop for holes, doubled forms, seams and repeated landmarks. |
| Landmark | Check its base line against the bank, water or street in daylight and at night. It passes once at the intended point and remains behind the rail corridor. Check any emission mask in isolation and in the night composite. |
| Track bed and verge | Observe a full strip repeat. Railhead and sleeper rhythm stay continuous, grass or platform supports the rail, and passing silhouettes clear the mechanism and interface. |
| Atmosphere and pacing | Check clear noon, blue hour, dark night, rain and snow in both planned scene intensities. Watch the departure and approach and a quiet stretch. Clouds, light and weather stay continuous between panels, and pause holds the crop. |
| Handoff | Note the renderer build, actual crop sizes, tested travel span and observed sharpness and seams. Measure performance separately from art review. Record which assets remain drafts and which have been accepted. |
