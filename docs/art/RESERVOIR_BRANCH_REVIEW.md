# Reservoir Branch physical and pacing review

The Windows Outside preview establishes stable wheel contact, fixed-scale cropping and independently scrolling scenery. The reservoir art reads as a painted backdrop, with a long improvised island carrying a three-arch structure. The next art pass needs a continuous valley, an ordinary railway through it and a dam with a clear reason to be there.

This review uses the wide and reference Windows captures of the current prototype, the later parallax capture, and the background preview layout. Its findings concern what those views communicate. Full-leg timing and the revised terrain remain to be tested in motion.

## What the image says

| Area | What reads in the preview | What the next art pass needs |
| --- | --- | --- |
| Railway | The steam engine, coach, wheels and level rail form one coherent side-on silhouette. The fine rail and sleeper marks reinforce the train's scale. The grassy strip supports the rail in the foreground. Behind it, blue water meets the rail along a nearly straight line, which can look like track laid at water level. | Give the railway a continuous dry bench above the water. Let the far shoulder of the ballast run down into a modest bank, with a visible waterline below the rail. Keep the near verge low and preserve contact through the crop. |
| Valley | Distinct warm middle forms and cool distant hills establish depth. The ends of both grassy mounds taper into water inside the wide crop. Those mounds read as one island, especially with water visible on both sides. | Continue the valley walls into adjoining panels. Use raised shoulders and connected contours to show where the dam meets each bank. The independent far ridge supplies distance. The two abutments and the terrain that supports them share a single middle-depth placement. |
| Dam and water | Water falls through the arches into the blue foreground, so this side reads as downstream. The blue strip visible beyond both ends looks continuous with the foreground. The drawing leaves the impounded side and the level change ambiguous, and the masonry can read as a bridge. | Block out a section through the valley first. Put higher reservoir water behind the crest, a lower channel or pool below the spillway, and a local outflow that follows that lower ground. Key the dam into both banks. A cropped viewpoint may hide some upstream water. The visible banks, crest and discharge should still explain the barrier. |
| Scale and lighting | The locomotive is crisp, the dam is warm and detailed, and the far hill is soft. The dam dominates because it is broad, centred and framed by similar slopes. The uniform blue surface and flat sky treatment make it look more like a stage set. | Establish scale with construction details that make sense together, such as rail sleepers, a service parapet and grouped trees. Let the stone draw the eye once. Give the shore broad reflected colour, modest depth changes and quiet edges. Match the light on the masonry, rail and hill so day and night feel like the same place. |
| Motion and resize | The middle and far shapes move independently and keep scale across the checked crops. The background renderer repeats and mirrors the packed plate, which carries the same dam. It can show the dam again, including in reverse. | Loop countryside art independently. Place the dam once in a finite stretch. Keep its banks, water at the foot and reflections registered through motion. Judge the whole approach at the widest crop, where detached edges and repeated silhouettes become easiest to spot. |

## What the player passes

1. **Leave Bellweather.** The terrace backs and gardens thin into field boundaries. Let the town roll behind the train and carry the valley's direction through the transition.
2. **Spend most of the trip in ordinary countryside.** Repeat compatible field, hedgerow and wooded-slope runs. Vary the width of fields, intervals between hedges and silhouette groupings. Preserve each district's drainage, vegetation and broad landform through joins. Give quiet stretches a chance to stay quiet.
3. **Approach the reservoir late.** Let the valley tighten and a glimpse of water establish the route's geography. The line follows a dry bench. The dam arrives once, fixed to the valley and visible only over its authored stretch.
4. **Return to quiet travel.** Let the outflow, lower valley and ordinary vegetation carry the scene onward, with space before the next station or visually distinctive event.

Treat visually memorable places and strange sightings as drawing on the same attention budget. For the first playable route, use the dam as the main encounter. Later legs can carry a brief unexplained glow under a distant treeline or a window lit in an empty structure. Some trips can be entirely ordinary. Keep an anomaly's own rule clear. If a light has an impossible source, its occlusion, placement and motion still describe where it is.

Loopable modules can carry generic hedges, field gates and unremarkable trees. Keep distinctive silhouettes, unusual lights, named structures and their identifying approach cues in finite placements. Select compatible loops with controlled variety tied to route position so restarting the view or changing cameras preserves the place. A sighting belongs to the current crossing of its position. Pausing, resizing, changing camera or wrapping a countryside tile should never schedule it again. Choose a quiet section when the leg is too short to give a reveal space.

## Review before more landmark art

- Draw a plan and side section that show the railway bench, ground levels, both dam abutments, the crest and water on each side. Trace one continuous path for the train and one downhill path for the outflow.
- Build a moving blockout with the simplest shapes first. Watch the small, standard and wide crops, including the first and last moment the dam is visible. Verify plausible supports, matching water levels and depth at each edge. Check both cameras against the same travel position.
- Run the quiet segment across multiple tile repeats. Identify which forms give the loop away, then vary the combinations or simplify those forms. Reserve a named landmark for one position, and watch the journey long enough to confirm it never wraps back into view.
- Review a short and a long focus leg. Scrub to before, during and after the reveal, then test resume and camera changes around it. There should be enough ordinary travel to make the encounter distinct. Let short legs stay quiet when needed.
- Once the geography reads in flat values, paint a noon and blue-hour pass. Check whether the shoreline, rail support and dam still read with the controls and train in the frame.

The next deliverable is a greybox of the valley and two compatible countryside loops, followed by one finite dam reveal. Use the [scenery spec](SCENERY_SPEC.md) for framing and the [asset production guide](SCENERY_ASSET_PRODUCTION.md) for layer exports.
