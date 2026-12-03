# Visual direction

Updated 3 December 2026. The latest owner direction supersedes earlier pixel-art instructions: **painterly backgrounds; strong, semi-minimal train art; tactile, literary UI**. “Make it look less AI-generated” applies to every asset and UI decision. A generation succeeding is not art acceptance.

## Art philosophy

Make the view worth returning to. Give each scene a clear composition, enough open space to rest the eye, and one detail that makes the place feel observed or inhabited. Use the same railway to make room for clear summer light, a beautiful night, and a deeply eerie one. Let the art hold up at a glance and reward a longer look when the player chooses to give it.

## Visual hierarchy

Use the [visual style spec](VISUAL_SPEC.md) to check whether landscape, train, lighting and UI hold together across distinct regional looks.

The [official slate mechanical train](../../assets/art/train-mechanical.png) sets line weight, scale and material contrast for railway structures. The [Reservoir Branch study](../../assets/art/drafts/daytime-routes/reservoir-mid-detail.png) sets the scenery benchmark for broad colour masses and selective edges. Compare new artwork against both in the [current reference set](references/README.md).

The landscape supplies expansive colour and atmosphere: sweeping gouache-like shapes, quiet distant detail, intentional brush planes, clear water and fresh greens. Avoid a pixel grid, dither, noisy grass, airbrushed blur and a filter applied over old art. Daytime remains bright and happy. Twilight can use the supplied golden cloud/cool teal reference, without making the whole world permanently purple or antique. The supplied coastal piece shows how a shaded interior can frame a brilliant sky. Use a few close silhouettes to give the view depth, and give procedural fair-weather clouds room to build into tall, sunlit forms over water.

The train is the strong graphic anchor. Draw it with a confident outer contour, lighter interior lines and broad, clean colour fills. Use the locomotive and coach as the reference for where detail pays off. Up close, seams and fittings explain how the structure is built. At a distance, rooflines, proportions and a few blocks of colour carry the design. Use shaped shadows to describe curved metal and the recess under each coach. Concentrate line detail around windows, doors and working parts.

Start with a refined, streamlined steam engine and long rectangular coaches. Keep repeated windows, doors and wheels mechanically consistent. At normal Outside scale, the player should be able to follow the driving wheels and connecting rod through a full revolution. Check the silhouette and the wheel motion against the painterly scenery in daylight and under station lamps. Petrol blue, ivory and restrained copper distinguish the train from its softer setting.

## UI as part of the railway

The UI should feel made for the people who run and ride this railway. Start with clear type and a consistent layout, then give each surface a material appropriate to its job. Use ink and warm paper for the passenger notebook and archive, and enamel with brass edges for the arrivals board. Disco Elysium and Hades remain references for editorial hierarchy and tactile feedback. The Spiritfarer build UI is a reference for how a compact, decorated panel can communicate a distinct mode and still leave the world visible.

| Surface | What the player needs | Treatment |
| --- | --- | --- |
| Arrivals board | A destination and remaining time at a glance | Stable position and numerals, a compact silhouette, high contrast. Reveal controls on hover or keyboard-accessible pin. Keep the timer steady through scenery and lighting changes. |
| Journey notebook | An easy place to jot down and check off work | A paper surface with restrained ruling and readable body type. Keep the task field and completion state easy to find. A small ink mark can acknowledge completion. |
| Route map and archive | Space to compare branches and follow discoveries | Give these player-opened views room to breathe. Lead with place, date or source, then the entry itself. Use drawn railway lines, marginal notes and a distinct selection treatment. |
| Town and workshop | A clear view of choices, costs and consequences | Treat the selected item, its cost and the confirm action as one group. Give an upgrade a visible effect on the train where possible. Show confirmation through the affected control or object. |

Keep text and controls native. Use serif headings where they help establish character and plain, crisp text for controls. Selected, focused, unavailable and confirmed states must be distinguishable without colour or animation alone. Place ornament at the edges of panels and check legibility at small window sizes, larger display scales, and over both bright and dark scenery.

## Cameras and motion

### Nighttime atmosphere

Some nights should be eerie. Others should be beautiful enough to make the player stop what they are doing for a moment. Give each night its own view through the window, shaped by what the route passes and what the weather reveals.

*The Tall Grass* from *Love, Death & Robots* is a reference for the railway at its most unsettling. In Window view, use small pools of amber lamplight to pick out wood, upholstery and window frames, with cold blue darkness just beyond the glass. In Outside view, use low horizons, broad dark fields and sparse cool highlights to suggest depth beyond the train’s lamps. Let stretches of near-stillness give a single unusual detail time to register.

Try an original night passage where a faint band of light moves against the wind through the trackside grass and disappears behind the train. Players who look up can catch it, and a later station note can give it context. Keep the event quiet during focus and save the explanation for the archive. Use the reference for lighting, composition and restraint while developing the railway’s own places and stories.

The supplied images suggest three ways to make a night feel extraordinary:

- **An inhabited city at blue hour.** Layer towers, terraces and windows through the haze. Place warm lights at believable points and let a few nearby details suggest life in the streets below the railway.
- **A lit settlement beyond a dark valley.** Use overlapping ridges in the distance to reveal the settlement gradually as the train follows open track. A small number of amber lights against cool terrain can communicate distance and scale.
- **An open sky over dark water.** Let the sky take up most of the view. Set a few distinct stars and faint violet cloud edges above small reflections, with the shore or a carriage window frame in silhouette.

Let these views emerge through ordinary travel. Hold the composition long enough to take in at a glance, with slow motion and a clear focal point. A memorable night can be a discovery in its own right.

Outside is the active side-on view. The deferred Window view is inside the train and excludes the exterior track, verge and train mechanism. Landscape passes continuously in one direction and exits the screen.

In Outside view, leave the rail line open from one side of the frame to the other. The spillway, stone faces, buildings and other landmarks belong beyond the train. Foreground grasses, reeds or posts can briefly skim past as fast silhouettes. Keep them separate from the painted backdrop.

Give each view something worth coming back to as the train grows. Inside, the seat gives way to the resident's sleeper room, and the library becomes somewhere to read what people have made of the journey. A new lamp can change the light across the room. Outside, that same journey reads at the scale of the whole train. See the library carriage coupled behind the coaches, the train wearing its repairs, and strange details passing beyond the track. Let an Outside sighting and an Inside record illuminate each other when the player chooses to follow up.

Depth and near/far speed differences provide scale. The route shapes the normal pace, with a gentler cruise on legs booked for 50 minutes or longer. Keep pace presets available for developer tuning. Scenery pause remains available independently of the clock. Real day and weather changes blend gradually.

## Particles, light and feedback

The Spiritfarer comet scene shows how a few strong trajectories, a bright source, and a softer field of afterglow can give an event scale. Build Quiet Carriage’s own effects around visible causes. Steam comes off the engine, rain catches a lamp, a signal throws a brief wash across the carriage, and small airborne particles reveal wind direction.

| Situation | Effect direction |
| --- | --- |
| Ordinary travel | Use sparse, low-contrast atmosphere. Break exhaust into a few soft masses, give drifting weather depth, and keep foliage movement local. Preserve clear space around the wheel mechanism, clock and task input. |
| Immediate feedback | Let a signal move, a lamp settle into a new state, or a notebook mark appear where the player acted. The resulting state stays readable after the effect ends. |
| Rare sighting during focus | Keep it distant and comfortably slow. Let someone looking up catch it over several seconds. Any later follow-up waits at a stop or in the archive. |
| Chosen town or story moment | Allow the biggest effects here. A late-game signal test could send a curtain of colour along a viaduct, with a few sparks catching on the rail ahead of the train. Build toward one focal point, hold briefly, then let the light fall away. |

Avoid camera shake, rapid flashes and effects that wash over controls. Give reduced-motion mode a still or low-motion version of dramatic moments. Pause scenery freezes decorative effects while clock and interaction state remain readable. A discovery or state change must also be available through a stable visual cue or an archive entry.

### Locomotive smoke

Start with one small atlas of painted puff shapes with matte, broken edges. Put them on up to six short-lived transparent sprites above the chimney, using the same forward pass and motion clock as the train. Begin each puff at the chimney, then lift, drift with the wind, expand slightly and fade. Let the puffs stretch back in Outside view when the train is moving. Keep the plume near the locomotive and let the day and night palette tint the same artwork. Scenery pause freezes plume motion.

Compare the same moving scene with smoke enabled and disabled in a release build. Check frame time and input response on integrated graphics before adopting the effect. See the [performance contract](../testing/PERFORMANCE.md).

## Asset and rendering contract

Use a few decoded-once PNG layers and one bounded forward GPU pass. Linear texture sampling supports the painted art. Clouds have continuous silhouettes/light rather than quantized pixel shading. Sun/moon directions, broad authored material normals, emission and weather share one scene snapshot. This is inexpensive 2D lighting, not a reconstructed 3D environment or volumetric simulation.

Art and material masks are coupled: normalized window/axle/lamp anchors must be checked whenever a train image changes. Preserve alpha, dimensions, contact line, camera composition and mirrored boundary continuity. Generated shape changes require reviewing the UV masks, not just swapping filenames. Current asset specifications are in [the development contracts](../engineering/PARALLEL_DEVELOPMENT.md).

Keep future effect work within the [performance contract](../testing/PERFORMANCE.md). Bound the number of active particles, reuse textures, and compare a sustained ordinary journey with the busiest authored scene on the same release build. Check frame pacing and input response as well as the finished still.

## Art review

- Review Outside at native scale in bright day, twilight, darkness and rain. Check silhouettes, edge fringes, lighting, repeated geometry and mid-screen joins. On the train, inspect a full wheel cycle and the rod at departure and arrival.
- Review the notebook, board and any expanded panel over the lightest and darkest scenes. Keyboard focus, selected state and cost should be legible at a glance.
- Watch ordinary travel and a representative dramatic effect in motion. Verify contrast, focal point, reduced motion, pause and recovery after switching views. Owner art approval and measured performance are separate checks.

The existing Window interior uses an older art treatment. A future pass should establish the shaded carriage frame, readable materials and interior lamp hierarchy before adding elaborate effects there.

## Owner review of this checkpoint

3 December 2026: foreground and background look solid; clouds are rejected; train is serviceable but needs improvement. Preserve the painted landscape direction. Prioritize cloud art, then train quality. This feedback does not approve the entire scene. See [handoff](../engineering/HANDOFF.md).

Latest direction: the background needs a stronger sense of place and the Outside train should sit a little smaller in the frame. Review those together in the [next art check](VISUAL_SPEC.md#next-art-check).
