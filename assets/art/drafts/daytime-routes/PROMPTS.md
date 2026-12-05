# Daytime route studies

Made with Codex’s built-in image tool. The [visual style spec](../../../../docs/art/VISUAL_SPEC.md) uses the mid-detail reservoir as the standard background reference.

| Asset | Purpose | Inputs |
| --- | --- | --- |
| [Mid-detail reservoir](reservoir-mid-detail.png) | Standard art reference. The spillway, banks, and wooded ridge sit beyond an open rail corridor. | The detailed and lo-fi reservoir trials, for light and brush economy. |
| Mid-detail terrain cutout | Matching scenery with a transparent sky for the native lighting and motion preview. | The mid-detail reservoir as the edit target. |
| Passing verge silhouettes | An independent low layer of grasses and seed heads that pass quickly below the wheels. | Text only. |
| [Grassy track bed](../../scenery/london-country/production/exports/downland-prototype/r001/grassy-track-bed.png) | One coordinated strip of rail, sleepers, ballast and supporting grass. | Starting locomotive draft for line weight. Fine-line rail for geometry. |
| Fine-line rail and painted grass bank | Earlier separate-asset study. | Starting locomotive draft for rail contour and mid-detail reservoir for grass brushwork. |
| Bellweather entry study | Transparent-sky town backdrop with a descending lane and river bridge. | Repaint of the first Bellweather study, inspired by [Bath's architecture and landscape](https://www.bathworldheritage.org.uk/bath-world-heritage). |
| [Bellweather downland](downland.png) | Separate place study with pasture, a red-brick pump house, and a pale chalk ridge. | The detailed reservoir trial for paint and light. |
| Outer estuary | Separate place study with tidal channels, salt grass, and a stone daymark tower. | The detailed reservoir trial for paint and light. |

The native frame tests use a transparent-sky plate and the wider mechanical train draft. The current track-bed study combines rail and supporting grass in one strip. Low silhouettes pass above it on their own layer. The main and far terrain in each backdrop preview are still painted together. The [scenery spec](../../../../docs/art/SCENERY_SPEC.md) covers the production layout.

The Windows preview aligned the train to the continuous opaque railhead at source row 346 of 724. It used a viewport rail position of 80% at the reservoir and 82% at Bellweather, with a closer background crop and a shorter verge overlay at Bellweather. Captures at two reservoir positions showed the rail bed supporting the wheels without a strip of water beneath the ballast.

## Mid-detail reservoir

```text
Create one new principal daytime landscape study for the Reservoir Branch in the side-on railway game A Quiet Carriage. The first attached plate is the detailed version of this place, and the second is the minimal lo-fi version. Make a new image at the midpoint of their detail levels. Keep the identity of the same place, a bend of blue reservoir water, a single small three-arch stone spillway left of centre, open sky, and a blue-grey wooded ridge. Use the detailed study's convincing light, depth and colour separation. Use the lo-fi study's big matte shapes and economy of painted marks. The result is a composed painted 2D game environment, rather than a photographic vista or a cel-flat poster.

Critical new framing: open the entire left side of the composition. Remove the left stone cliff, overhanging tree, left-edge reeds, close rocks, and dark cast-shadow wedge from the previous plates. The train must be able to pass continuously in a straight horizontal line across this view. Everything recognisable in this plate is beyond the rails and behind the train, even along both side edges. From left to right, continue a distant ridgeline and lake or a gently curving, low shore into the scene. No near-camera object in the composition. Leave only an unobtrusive continuous land or shore colour field at the bottom with no feature that pins it in place. The rail line and rapidly passing silhouettes will be separate foreground layers in the game. Do not draw them here.

Paint in clean, grouped gouache planes with a richer separation of blue-grey water, slate shadow, fresh greens and warm stone. Distant land reduces to quiet silhouettes, the shore has a handful of broken brush edges, and the stone spillway and outflow get just enough selected detail to be memorable. Put visible contrast where the water changes level. Retain airy daylight and saturated but natural colour. Leave generous blue sky with a few large, consciously grouped cumulus masses. Skip speckled overlay, texture noise, over-sharpened leaf clusters, heavy mist, exaggerated sunbeams or glossy digital gradients. Keep neutral late-morning light from the left with restrained baked shadows so it can inform a future dynamically lit version. Wide landscape around 16:10, entire frame filled, no rail, train, text or UI.
```

## Mid-detail terrain cutout

```text
Edit the provided medium-detail A Quiet Carriage Reservoir Branch study for use with the game's dynamic procedural weather. Replace only the painted blue sky and clouds above the skyline with genuinely transparent alpha. Follow the exact treetops and horizon on both sides. Keep full original wide canvas and the open composition. Precisely preserve the distant ridge, low banks, sunlit stone spillway, broad water and paint detail, with their same positions, proportions and colours. Keep the continuous low land colour at the bottom. Do not add any closer plants, buildings, rails, cliffs, arboreal framing, scenery, new highlights or texture. Keep everything at and below the horizon opaque. This is exactly the supplied plate with clear alpha for the full sky.
```

## Passing verge silhouettes

```text
Create one original transparent foreground sprite for A Quiet Carriage. It will pass quickly in front of the railway at the very bottom of the screen. Use a wide landscape canvas with real transparent alpha. Paint only a narrow scattering of low verge silhouettes along the bottom edge: a few broken clumps of wind-leaning grass and thin seed heads, separated by large open gaps. Keep all strokes in the bottom 25 percent of the canvas, with the highest stalk only slightly above the other grass. Dark matte olive-grey silhouettes with slight natural taper and firm gouache edges. The plants should read quickly in motion as isolated strokes. Keep the left and right edges open, with roots disappearing at the bottom edge. Everything above the stalks is fully transparent. No horizontal strip of painted ground, scenic backdrop, rock, cliff, wall, tall tree, sky, sweeping shadow, train or rails.
```

## Bellweather downland

```text
Create one original landscape-only concept plate for the standard daytime routes of the side-scrolling train game A Quiet Carriage. This is a calm, beautiful view to keep beside focused work. Wide canvas around 16:10, eye level from a railway embankment, looking across the landscape broadside. Compose for a 1120 × 720 game window. The game will place a slate-blue steam locomotive and stone-grey coach across the lower middle, with rail contact at 74% of the frame. Keep the main landmark away from that silhouette and away from the lower corner UI. Keep the top and bottom edges usable for a slight crop.

Art treatment: authored 2D gouache scenery for clean line-art trains. Establish three clearly separated depth planes. Build each with large, opaque painted shapes and broken brush edges where forms actually change. Aim for calm hard/soft edge choices and clear, slightly asymmetrical silhouettes. Give near surfaces a little dry brush texture and stronger contrast, distant scenery only two or three broad colour planes. Let late-morning light come consistently from the upper left. Use quiet blue-grey in the distance, olive and warm spring green on land, warm stone and muted mineral blue for water. Beautiful and bright but restrained and matte, with selective detail at the landmark. Leave open sky with only one substantial sunlight-facing cloud bank and a little wispy atmosphere. No sun disc, rays, stock gradient glow, symmetrical staging, saturated neon greens, evenly sprinkled detail, blur filters or canvas-grain overlays.

The plate includes the sky, distant landscape, middle-distance scene and a subdued near bank. Exclude train, tracks, UI, borders, text, buildings in the extreme foreground and obvious loops. Keep the lower quarter a relatively simple band of local colour behind the future train and rails.

Bellweather downland. Paint a broad, asymmetric view across sloping pasture on an ordinary stretch of railway, with a single weathered red-brick pump house and its narrow chimney on the middle-distance slope, left of centre and well above the future train silhouette. A long dry-stone wall and two hedgerows bend around the contours like separate planes. Make the grass quieter and warmer than the reservoir's foliage. A pale chalk shoulder breaks the far ridgeline at the right. Let an open swathe of pasture sit beside the buildings. This is landlocked countryside: no water, dam, cliff framing, deep forest, people, or iconic buildings. Allow the sunlit faces of the brick pump house and the pale chalk to carry the strongest accents.

Use the attached reservoir plate as the style reference only. Paint the same restrained, matte gouache planes, edge work and direction of light in a clearly different place. Keep the sky more open in this composition, with a low broken bank of cumulus rather than a tall cloud tower.
```

## Outer estuary

```text
Create one original landscape-only concept plate for the standard daytime routes of the side-scrolling train game A Quiet Carriage. This is a calm, beautiful view to keep beside focused work. Wide canvas around 16:10, eye level from a railway embankment, looking across the landscape broadside. Compose for a 1120 × 720 game window. The game will place a slate-blue steam locomotive and stone-grey coach across the lower middle, with rail contact at 74% of the frame. Keep the main landmark away from that silhouette and away from the lower corner UI. Keep the top and bottom edges usable for a slight crop.

Art treatment: authored 2D gouache scenery for clean line-art trains. Establish three clearly separated depth planes. Build each with large, opaque painted shapes and broken brush edges where forms actually change. Aim for calm hard/soft edge choices and clear, slightly asymmetrical silhouettes. Give near surfaces a little dry brush texture and stronger contrast, distant scenery only two or three broad colour planes. Let late-morning light come consistently from the upper left. Use quiet blue-grey in the distance, olive and warm spring green on land, warm stone and muted mineral blue for water. Beautiful and bright but restrained and matte, with selective detail at the landmark. Leave open sky with only one substantial sunlight-facing cloud bank and a little wispy atmosphere. No sun disc, rays, stock gradient glow, symmetrical staging, saturated neon greens, evenly sprinkled detail, blur filters or canvas-grain overlays.

The plate includes the sky, distant landscape, middle-distance scene and a subdued near bank. Exclude train, tracks, UI, borders, text, buildings in the extreme foreground and obvious loops. Keep the lower quarter a relatively simple band of local colour behind the future train and rails.

Outer estuary. A broad, quiet tidal reach where a pale stone daymark tower stands on a raised tongue of land in the middle distance at the right, high enough to read above the future train. Curving blue-grey tidal channels divide long planes of pale mud and salt grass. The spare horizon has the flat opposite shore and a faint distant chalk headland. Use a few dark wind-bent reeds at the near left edge and gentle oblique bands of light on the channels. Let the bend of tidal water lead into the view and keep the daymark as the sole landmark. No mountains, dam, spillway, or dense forest. This is the same ordinary railway as it approaches the coast, with pale warm stone beside muted blue-grey water and sea-green grasses.

Use the attached reservoir plate as the style reference only. Keep its deliberate matte gouache planes, atmospheric depth and upper-left late-morning light. Use a long, low soft-edged sea cloud and ample open sky in this composition.
```

## Superseded trials

The source prompts remain here for provenance. The medium-detail reference replaces the detailed and lo-fi reservoir alternatives and the earlier close-cutting study.

### Detailed reservoir trial

```text
Create one original landscape-only concept plate for the standard daytime routes of the side-scrolling train game A Quiet Carriage. This is a calm, beautiful view to keep beside focused work. Wide canvas around 16:10, eye level from a railway embankment, looking across the landscape broadside. Compose for a 1120 × 720 game window. The game will place a slate-blue steam locomotive and stone-grey coach across the lower middle, with rail contact at 74% of the frame. Keep the main landmark away from that silhouette and away from the lower corner UI. Keep the top and bottom edges usable for a slight crop.

Art treatment: authored 2D gouache scenery for clean line-art trains. Establish three clearly separated depth planes. Build each with large, opaque painted shapes and broken brush edges where forms actually change. Aim for calm hard/soft edge choices and clear, slightly asymmetrical silhouettes. Give near surfaces a little dry brush texture and stronger contrast, distant scenery only two or three broad colour planes. Let late-morning light come consistently from the upper left. Use quiet blue-grey in the distance, olive and warm spring green on land, warm stone and muted mineral blue for water. Beautiful and bright but restrained and matte, with selective detail at the landmark. Leave open sky with only one substantial sunlight-facing cloud bank and a little wispy atmosphere. No sun disc, rays, stock gradient glow, symmetrical staging, saturated neon greens, evenly sprinkled detail, blur filters or canvas-grain overlays.

The plate includes the sky, distant landscape, middle-distance scene and a subdued near bank. Exclude train, tracks, UI, borders, text, buildings in the extreme foreground and obvious loops. Keep the lower quarter a relatively simple band of local colour behind the future train and rails.

Reservoir Branch. At the instant a train emerges from a close cutting, dark rough stone and a few reeds frame only the far left edge. An asymmetrical bend of reservoir water opens across the frame. A low, weathered stone spillway with three distinct arches, stepped stone abutments and a single narrow service path sits across the middle distance just left of centre. Run the spillway high enough in the frame that the train will not cover it. The outflow carves a diagonal into open water rather than becoming a straight stripe across the frame. Beyond it, use one long wooded ridge and a faint second ridge, with a few sparse bands of open daylight sky. Keep the spillway as the sole landmark and give the bend room to breathe.

Reference 1 is for the small foreground silhouette framing a luminous sky and broad water. Reference 2 is for the dramatic sense of emerging from a close cutting into an open view. Use the references for those composition principles only. Make an original reservoir scene under calm late-morning daylight.
```

### Lo-fi reservoir trial

```text
Make one original lo-fi painted game background study for A Quiet Carriage. Repaint the attached Reservoir Branch concept as the same place, in the same broadside framing: dark foreground cutting on the far left, broad bend of cool water, one small three-arch stone spillway left of centre, a soft wooded ridge, and open late-morning sky. Keep the location and landmark recognisable. Match camera composition closely enough for an honest side-by-side comparison. Full landscape image, wide around 16:10.

The new version should be much more economical, like an expressive gouache sketch from a small artist's railway field notebook. Work in 7 to 10 matte pigment colours, with opaque, flat interlocking brush shapes, small dry-brush breaks only where a stroke ends, and only a handful of thin charcoal marks to define the arches and stairs. Turn the far hills into two plain blue-grey masses. Leave broad, quiet passages of sky and water; suggest clouds in a few uneven cream and pale-blue brush blocks. Reduce the vegetation to crisp silhouettes and a few hand-placed strokes. Use a short cream paint mark where water breaks at each arch, with only a handful of long horizontal reflections. Keep the rock edge dark and simple. Preserve the light from above left with one main light and shadow division per large shape. Maintain the original scene's quiet sense of wonder through scale, open space and the contrast between the dark cutting and luminous water.

Keep the palette sun-warmed but muted: grey-indigo ridge, pale slate-blue water, amber-limestone spillway, subdued spring green, eggshell sky highlights. No digital gradient, airbrushed edges, sharp detail everywhere, photographic rendering, artificial film grain, pixel-art filter, halftone, embellishment, captions, canvas border, rails, train, figures or UI. Finish as a clean full-bleed painted background.
```

### Lo-fi terrain cutout

```text
Edit the provided lo-fi reservoir landscape into a transparent game scenery layer. Remove ONLY the sky and all painted clouds, replacing those sky pixels with truly transparent alpha. Follow the exact original horizon and leave the rock, left tree and foliage silhouettes intact, including the gaps between leaves where sky shows through. Keep the full original image framing and the shoreline, hills, three-arch spillway, water, foreground grass, rock, their exact positions and scale, and all matte gouache colour and brush marks. Maintain the same canvas extent on every side, including the new transparent sky above the horizon. Preserve the opaque ground and water. No new geometry, colour correction, paint-over, texture, shadows, or background. This should be the original plate with one precise sky cutout so a procedural sky can be drawn behind it.
```

### Cutting transition trial

```text
Generate a single transparent game foreground sprite for a moving landscape transition in the side-on railway game A Quiet Carriage. Use the dark rock on the far left of reference image 1 only for paint treatment and colour. Draw original art.

Draw one imposing dark slate cutting face seen from its broad side, very close to the camera. Use a tall portrait canvas. A broad opaque mass of dark rock occupies the middle of the image from the top edge to the bottom edge, with the rock deliberately cropped at both the top and the bottom. Leave real transparency at the left and right. The central 55 percent of the canvas width must be solid rock, continuously opaque from top to bottom, to cover a scenery join behind it. Give both sides a naturally broken, vertically irregular profile, with one or two projecting stone ledges. Leave a little transparent padding at the left and right edges. Paint large cool charcoal, slate, and moss-grey planes with a weak light from upper left. Keep the packed texture and small fissures quiet and readable at game size. Use restrained gouache brushwork, with a few small moss patches on ledges. Do not include any sky, distant landscape, rail, train, foliage hanging alone, floor, light beams, legs, frames, vignette, geometry from the reference scene, or cast shadow outside the rock. Output exactly one vertical rock mass on genuine transparent alpha.
```

## Rail, bank and town drafts

### Fine-line rail

```text
Create one transparent horizontal railway-track sprite strip for A Quiet Carriage. Reference image 1 is the approved starting train draft only for its fine line weight, matte graphite shading, slate steel colours, and clean side-elevation geometry. Draw original track artwork. This asset is only the isolated rail structure and a little ballast, as a separate layer above a painted grass bank.

Draw one long uninterrupted standard railway track seen perfectly broadside, horizontally level. One slim readable steel railhead runs along the top, with a very thin cool-grey edge and a darker web and foot beneath it. Use the same delicate line weight as the train: confident graphite outer contour but finer details at fixings and sleepers. The rail head visibly spans the entire image from left to right at exactly the same height. Put equal-spaced, small muted wood sleeper ends and occasional dull-metal fasteners below it. Hint at ballast underneath with a slender tapered line of a few angular, muted shale shapes with clean small marks. Matte colour shapes, coherent engineering, no gleaming silver or decorative detail. Keep rail and sleeper scale plausible under a steam locomotive. The visible railway is a narrow horizontal stripe occupying at most the middle 18 percent of the image height. Everything above and below is genuinely transparent alpha, including through any ballast gaps. Draw the rail and ballast all the way out of both side edges at matching heights and matching material so it can tile on the horizontal axis. Very wide landscape around 3:1; orthographic side view only. No grass, land scenery, shadows outside the asset, bushes, rock in foreground, train, text or UI.
```

### Painted grass bank

```text
Create one original, horizontally repeatable near grass bank texture strip for A Quiet Carriage. The supplied medium-detail reservoir concept is a reference for its olive greens and grouped gouache strokes. This tile is the low strip of earth directly supporting a side-on railway, beneath separately drawn ballast and rail. The artwork is the embankment only. Fill the whole frame with opaque land texture out to all four edges on a very wide landscape canvas around 3:1. It must look like a shallow outdoor grass slope in late morning, viewed side-on from the railway camera, with a faint upper band of warm dry grass and subdued cooler olive-brown shadow below. Keep the top visibly grounded and let the slopes sit in a few long overlapping brush planes, broken by restrained sparse short grass strokes. Flat matte paint and deliberate texture variation, richer and warmer than a solid gradient. No large foreground objects anywhere. Keep pale or high-contrast flecks rare and small. The bands meet both side edges at matching heights and generally matching values so a repeating strip stays smooth. No rails, sleepers, rocks, large blades, bushes, flowers, tree shapes, upright posts, horizons, open sky, objects with roots, vines, distant scenery, decorative border or lettering.
```

### Bellweather entry first trial

```text
Create an original transparent-sky town background sprite for Bellweather, a fictional station approach in A Quiet Carriage. The reference image is the approved medium-detail Reservoir Branch study. Match its matte gouache paint, deliberate groupings of colour, sunny late-morning light, edge hierarchy and atmospheric depth. Draw a different place using real Bath, England, only as architectural inspiration: honey-coloured limestone terraces and repeating sash windows rising in stages along a green valley, trees between building groups, slate roofs, a small bridge over a river. Design an original railway town with original building shapes and composition; no literal Bath landmarks, copied street plan, labels, or modern signage.

Wide landscape around 16:10, strict broadside Outside train-camera view, town in the middle distance behind the railway. Place the strongest subject, a rising group of limestone terraces with some warm lamps or deep openings, above the centre-left. Keep the rail corridor open across the full bottom of the image. Give a clear sense that a side-on train could move continuously across the scene. Near buildings, walls and hills are beyond the railway. No objects in front of the train, no side-edge cliff, no fixed close tree or column, no foreground silhouettes in this asset. Keep bottom 20% a plain low terrace bank with minimal texture, so the game can draw its grounded tracks and separate foreground verge. Above the far-hill and roof skyline, leave genuine transparent alpha for the runtime sky and clouds; sky spans at least the top quarter. All scenery below skyline is opaque.

Use precise but economical architecture: coherent roof angles, readable groups of terrace windows, straight verticals and one memorable junction of road and river. Concentrate paint detail in the lit stone terraces and a small riverside bridge. Make far buildings quieter and less detailed. No train, tracks, UI, text, characters, tower skyline filling the empty sky, or frame.
```

### Bellweather entry repaint

```text
Repaint this fictional railway-town background as a restrained hand-painted gouache study. Keep the real-place inspiration of limestone houses in a green valley, but redesign the composition so the town feels lived in. Use a broadside wide 16:10 railway viewpoint, the same scale range and genuinely transparent sky for an animated sky layer. Keep the rail corridor and both sides of the image open, with an unadorned low bank across the lower fifth. Everything built is beyond the tracks. The town is Bellweather from A Quiet Carriage, an original setting.

The eye goes to one steep side street descending towards the water, framed by a short uneven group of three or four stone houses with different heights and one tall narrow corner building. Keep a small stone bridge further right, with a broader dark shape beneath it and sparse water marks. Give the open river and a long quiet retaining wall room to breathe. Set a few simple distant house silhouettes marching up the slope, in two values and without individual window grids. Light is clear but cool late morning, with a warm patch of pale limestone at the street corner and long stretches of unlit stone. Lamps are off. Houses can have different roof angles while sharing their regional materials. Draw just a handful of straight window marks at the focal group, with restrained, slightly uneven brush edges. Give the bank and trees broad shaped shadows like a painted set, with a few directional strokes around the bridge and the valley.

Use muted pale limestone, slightly dusty warm grey, dark blue-grey slate, soft olive, and a few strokes of cool river blue. Keep it middle-detail. Use intentional shapes, local variation and enough negative space to feel composed. Avoid evenly marching repeated windows, matching chimney clusters, uniformly golden grading, symmetrical flowering shrubs, multiple rows of cloned terraces, shiny trim, hazy bloom, artificial texture overlays and overrendered surfaces. No close framing rocks, no rail, train, people, sky, UI, text or logos. Preserve genuine alpha transparency above the distant skyline; keep scenery opaque below it.
```

## Coordinated grassy track bed

```text
Create a coordinated cross-section art study of an ordinary railway track sitting on a grassy bank for the side-on game A Quiet Carriage. Use reference 1, our steam locomotive, for thin graphite contours, soft matte colours, and simple filled material shapes. Use reference 2 for the horizontal rail geometry only. Draw the steel, ties, angular small ballast and grassy earth together as one coherent illustration, with grass growing into irregular gaps at the base of the ballast. Grass should use the same clean taper and finely judged selective outline as the rail and train; broad matte olive, sage and straw planes, with a handful of restrained blades and a few small patches of exposed earth. Make the change of material between grey ballast and green grass irregular and believable. Put dark contact shadows under the sleepers and in cracks where roots meet angular stone. Use the same upper-left light on the ballast and grass.

Very wide strip around 3:1, strict straight side elevation. Place the top of the head of the single, very thin horizontal steel rail exactly at 24 percent of the image height and full width from left to right, where the wheels will touch. The rail and its wooden ties and gravel should together take at most another 11 percent of the image height. Rail steel is matte dark cool grey, with one narrow light edge and no glowing stripe. Evenly spaced small wood ties pass below it, glimpsed rather than prominent. Support the ballast with the grassy bank, opaque from its top immediately under the rail through the bottom edge. Near the track show a gentle green slope, hand-shaped tuft groups and bare earth where worn. Further down keep broader patches of darker grass, with enough quiet negative space for UI to overlay. Use a healthy subdued range of olive-green tones without a uniform flat ochre fill. Keep the line of the top rail and the soil and grass levels matched at both side edges so it can repeat lengthwise. Keep the top margin above the rail genuinely transparent and fully empty. The study is an isolated strip with no train, grass taller than the rail, backdrop, landscape horizon, sky, rock wall, large objects, perspective, letters or UI.
```



## Wide Reservoir Branch layer studies

The spillway panel is a registration study. For the next art pass, follow the [Reservoir Branch route spec](../../../../docs/art/SCENERY_SPEC.md#route-sections-and-stations). Place the reveal late in the leg and tie both abutments into continuous valley banks.

Generated with the built-in image tool using [the mid-detail composition study](reservoir-mid-detail.png) as the visual reference. Each file preserves the original output and alpha. The three middle panels contain 6514 source pixels of horizontal art before overlaps. They are draft production examples.

| File | Layer | Left and right waterline or ridge anchors |
| --- | --- | --- |
| Shallows | Middle background, approach | Waterline y ≈ 460 px at both sides |
| Spillway | Middle background, landmark study | Waterline y ≈ 466 px at both sides |
| Reeds | Middle background, departure | Waterline y ≈ 439 and 438 px |
| Far ridge | Far background | Ridge y ≈ 359 and 357 px |

The middle panels are authored as a continuous stretch once registered. For the preview, place Shallows, Spillway and Reeds in that order, align their waterlines at source y = 466 px and overlap adjoining open water by 128 px. Preserve the native pixel scale. The far ridge scrolls independently. Review the waterline and joins through a full pass before approving an export.

### wide-reservoir-shallows.png

```text
Create one original near-3:1 wide horizontal game scenery panel for the moving middle background of Reservoir Branch in A Quiet Carriage. The reference is a style and palette reference. Match its restrained matte gouache, broad paint shapes, organic hard and soft edges, warm late-morning light from the upper left, muted olive and mineral-blue water. Use an eye-level broadside railway view at one fixed scale. Paint just the middle landscape on real transparent alpha. The runtime supplies sky and a separate pale far ridge. Keep the entire top 48 percent transparent so that ridge can show. Make a broad quiet expanse of blue reservoir water that is fully opaque from about 56 percent of image height to the bottom edge. Water extends to both edges, with even blue value, thin restrained horizontal brush strokes, no bright foam at the edges, and a ruler-level water horizon at 56 percent at both side edges. Keep the left and right outside eighths as unobstructed calm water with matching edge heights, colour and texture. Keep any distinct landform in the middle three quarters. Keep the bottom wholly water since the game places the track, grass and train in separate layers. No rail, train, foreground bank, sky, clouds, distant ridgelines, characters, lettering, UI, borders, haze gradients, texture filter, or stock rendering. Produce a single wide image with genuine transparency above the land and water. In the centre paint a low curving finger of rock and grass with a single modest clump of wind-shaped alders. The bank eases back into blue water well before either edge. Keep the tree silhouettes low and distinct, with a few deliberate warm highlights on the exposed stone.
```

### wide-reservoir-spillway.png

```text
Create one original near-3:1 wide horizontal game scenery panel for the moving middle background of Reservoir Branch in A Quiet Carriage. The reference is a style and palette reference. Match its restrained matte gouache, broad paint shapes, organic hard and soft edges, warm late-morning light from the upper left, muted olive and mineral-blue water. Use an eye-level broadside railway view at one fixed scale. Paint just the middle landscape on real transparent alpha. The runtime supplies sky and a separate pale far ridge. Keep the entire top 48 percent transparent so that ridge can show. Make a broad quiet expanse of blue reservoir water that is fully opaque from about 56 percent of image height to the bottom edge. Water extends to both edges, with even blue value, thin restrained horizontal brush strokes, no bright foam at the edges, and a ruler-level water horizon at 56 percent at both side edges. Keep the left and right outside eighths as unobstructed calm water with matching edge heights, colour and texture. Keep any distinct landform in the middle three quarters. Keep the bottom wholly water since the game places the track, grass and train in separate layers. No rail, train, foreground bank, sky, clouds, distant ridgelines, characters, lettering, UI, borders, haze gradients, texture filter, or stock rendering. Produce a single wide image with genuine transparency above the land and water. At centre-left paint the small honey-grey stone spillway with three low arches from the style reference reinterpreted in broad shapes. Keep the structure nestled between low green banks and keep its nearest water calm, with two restrained pale strokes below the arches. Place the complete landmark in the middle half of the frame. Have the land taper out to water on both sides before the edge gutters.
```

### wide-reservoir-reeds.png

```text
Create one original near-3:1 wide horizontal game scenery panel for the moving middle background of Reservoir Branch in A Quiet Carriage. The reference is a style and palette reference. Match its restrained matte gouache, broad paint shapes, organic hard and soft edges, warm late-morning light from the upper left, muted olive and mineral-blue water. Use an eye-level broadside railway view at one fixed scale. Paint just the middle landscape on real transparent alpha. The runtime supplies sky and a separate pale far ridge. Keep the entire top 48 percent transparent so that ridge can show. Make a broad quiet expanse of blue reservoir water that is fully opaque from about 56 percent of image height to the bottom edge. Water extends to both edges, with even blue value, thin restrained horizontal brush strokes, no bright foam at the edges, and a ruler-level water horizon at 56 percent at both side edges. Keep the left and right outside eighths as unobstructed calm water with matching edge heights, colour and texture. Keep any distinct landform in the middle three quarters. Keep the bottom wholly water since the game places the track, grass and train in separate layers. No rail, train, foreground bank, sky, clouds, distant ridgelines, characters, lettering, UI, borders, haze gradients, texture filter, or stock rendering. Produce a single wide image with genuine transparency above the land and water. Near centre-right, paint a quiet spit of warm grass and low reeds where the lake folds around one exposed, gently stepped slate shelf. Use a little bleached bank stone and an irregular dark olive reed line. Keep the water and negative space primary, with no architecture.
```

### wide-reservoir-far-ridge.png

```text
Create one original very wide horizontal far background scenery strip for A Quiet Carriage, around 3:1 on true transparent alpha. The supplied Reservoir Branch study is a style and colour reference only. Isolate one distant chain of rolling hills. Use soft mineral blue and slightly muted blue-green gouache in just two broadly grouped tones. A few soft tree canopy strokes make the horizon read naturally at game size. The ridge runs horizontally from edge to edge, with equal horizon height near the outer eighths at about 38 percent down, and matched blue tone and slope on both edges for tiling. Let the centre rise and fall subtly in a long asymmetric rolling line. Below the silhouette is filled all the way to the bottom with quiet opaque cool blue-green, to sit behind a separate water and shore panel. Above the silhouette is genuinely transparent for a separate moving sky. Keep all marks matte and restrained with no close detail. Only distant land. No sky colour, clouds, painted haze over transparency, lighting effects, water, shoreline, foreground, rail, train, structures, text, or labels.
```
