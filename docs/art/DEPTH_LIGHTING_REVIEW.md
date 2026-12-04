# Depth, lighting and effects direction review

4 December 2026. The owner rejected the mirrored countryside ridge and suggested Octopath Traveler-style 2.5D lighting, with Spiritfarer effects as a potentially lighter direction. This review records the comparison and a proposed experiment. It does not approve a visual style, replace the roadmap or select a new engine.

## What is failing now

The earlier country view mirrored one complete hill-and-field painting. That made recognisable chalk slopes form obvious pairs, locked far and near geography to one speed, and gave the scene a flat scrolling-card appearance. Its broadly painted lighting also competed with synthetic periodic hill normals in the material shader. More particles or a stronger light would not repair that composition.

The immediate working correction separates a distant ridge and nearer pasture into independent transparent layers, leaves the track as a third moving plane, removes reflection from those landscape layers and overlaps their quiet edge zones in the same orientation. The far ridge drifts much more slowly. This is a draft correction for native review, not a claim of final art quality or a real 3D scene.

## What the references establish

**Octopath Traveler:** Acquire describes combining 2D pixel sprites with 3D environments. Its developers also describe pairing some visual effects with point lights and shadows. That is a staged environment and lighting system, rather than a postprocessing filter applied to one illustration. We can borrow spatial separation, purposeful local illumination and coherent shadows while retaining this project's painterly art and avoiding pixelation. [Developer interview hosted by Epic](https://www.unrealengine.com/spotlights/octopath-traveler-s-hd-2d-art-style-and-story-make-for-a-jrpg-dream-come-true?lang=en-US).

**Spiritfarer:** Thunder Lotus describes hand-drawn/cutout animation, sprite-sheet exports, layer-depth/attachment metadata and a technical artist's in-engine lighting and dynamic effects. The team also says it built a custom lighting pipeline. Its appeal cannot be attributed to particles alone, and the cited sources do not establish its particle budgets, shader recipes or performance on our target hardware. [Animation director interview](https://www.toonboom.com/thunder-lotus-games-on-animating-the-afterlife-in-spiritfarer), [developer AMA](https://www.reddit.com/r/Games/comments/hbh022/were_thunder_lotus_creators_of_spiritfarer_a_cozy/), [official visual references](https://thunderlotusgames.com/press-kits/spiritfarer-press-kit/).

## Options for Quiet Carriage

| Approach | Gains | Cost and production implications |
| --- | --- | --- |
| Layered painted scene | Independent distant/middle/near movement, overlap and atmospheric separation; compatible with current Rust/wgpu pipeline. | More registered layers and fill/texture memory. Alpha edges and joins need real authoring; broad painted highlights remain baked in. |
| Painted layers with authored lighting data | Broad normal/material masks, limited local lights, restrained emission and contact shadows can make train/station surfaces respond coherently. | Colour/masks/anchors must share revisions. A single normal per quad cannot describe windows, wheels or terrain; brightness-to-normal conversion is not geometry. |
| 2D sprites in a shallow 3D stage | Actual depth, geometry receiving/casting shadows and controlled camera perspective. Can remain native Rust. | Requires camera/projection/depth conventions, simple geometry, light/shadow work and revised authoring tools. Not an engine toggle or a necessary first step for a side-on train. |
| Restrained 2D effects | Directional steam, sparse rain, lamp glow and occasional environmental motes can give movement a clear physical cause. | Transparent overdraw and constant animation can be expensive. Decorative density can distract from work. Effects cannot conceal seams or substitute for a readable train silhouette. |

These cost comparisons are engineering expectations, not benchmark results. A sparse 2.5D scene can be inexpensive; many full-screen transparent effects can be costly. Do not declare either reference's approach too demanding without a representative native prototype.

The corrected two-depth native preview was screened separately on this Linux session: after five seconds of warm-up, 30-second process samples measured approximately 0.0% of one logical core/131.5 MiB RSS paused and 9.9%/132.0 MiB moving. The GPU adapter and GPU timing were not identified. This is a baseline for the present scene, not a benchmark of either proposed lighting approach; moving CPU is already close to the provisional target. [Checkpoint and measurement limitations](../testing/releases/0.1.0/ROUTE_MECHANICS_CHECKPOINT.md).

## Recommended experiment after the immediate seam correction

Use the existing renderer to stage **one short station scene** with a stable camera and the same approved train reference. Give it distinct background, platform and train depths. Add one warm lamp with bounded influence, one broad occlusion/contact treatment, and a small train-attached steam effect only if it helps explain movement. Compare the same scene with each feature disabled so we can see whether it earns its cost. Do not introduce depth-of-field blur, heavy bloom, random grain or a constant field of sparkles as the definition of “2.5D.”

For effects, propose deterministic seeded instances with explicit lifetimes and a hard capacity, reused buffers and no per-frame allocation. Emitters belong to stable train/station anchors; speed and wind affect their trajectories deliberately. Define pause/reduced-motion behavior independently of the focus deadline and keep stop/start transitions coherent. This is a proposed implementation pattern, not a reverse-engineered account of Spiritfarer's renderer. No particle engine or new local-light/shadow system is implemented in this checkpoint.

Measure moving, scenic-held and immediate-paused states using the [performance contract](../testing/PERFORMANCE.md): actual GPU/driver/window size, 30-second CPU samples, RSS stability and input response. Record GPU frame time when available, transparent coverage and texture bytes; compare the baseline and prototype on the same hardware without compilation running. Preserve an effect-disable path. The current contract targets below 10% of one logical CPU core while moving, below 1% while paused and stable RSS below 200 MiB; these are targets, not demonstrated results for the new scene.

Adopt shallow 3D geometry only if the controlled comparison shows that the required shadows/occlusion cannot be achieved cleanly with painted planes and limited masks. Start with a platform or canopy receiver, not reconstruction of every landscape. Asset structure should permit either renderer: keep colours, masks, geometry/placement and review decisions independent, using the same stable asset IDs. A future renderer choice must not require renaming the route network or reauthoring its story criteria.

The next useful visual decision is an owner review of this one staged scene and its measured cost. Expanding the entire London–Lille asset library before that decision risks producing many paintings that are difficult to relight or edit precisely.
