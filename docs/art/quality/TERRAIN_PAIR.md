# Terrain pair quality standard · version 1

Proving ground: two compatible middle-distance downland plates for the current direct trip. The purpose is to establish one convincing physical join and a review method before producing regional libraries. This is an engineering/art quality standard, not owner approval of any current export. [Machine contract](terrain-pair-v1.json) · [Current failed baseline](terrain-baseline-2026-12-04.json) · [Review mechanism](../../engineering/QUALITY_LOOPS.md).

## Reference pack

- Official Reservoir Branch image: broad deliberate light/shadow planes, a sparse distant ridge and controlled brush scale. It supplies painting principles; the dam geography is not the target for this trip.
- Official slate train: keep railway structures crisp and materials restrained alongside the painting; do not paint outlines around distant hills to match the vehicle.
- Owner meadow still: overlapping rounded landforms, directional strokes and strong near/far separation. Its train is excluded; a still supplies no verified speed or animation duration.
- `references/current-hard-join-2026-12-04.png`: an unchanged native **negative example**, 931×987, scene distance 100, hour 15, clear. Near x116, y585–695, the middle hedge/field abruptly changes at a vertical boundary. This is the defect to remove, not an approved style reference. Native capture/binary provenance is in the baseline report's capture JSON.

The JSON pins all four reference files by SHA-256. The official style references are not seamless production masters. There is **no owner-approved production terrain pair yet**. Do not silently substitute the current draft as the quality ceiling or interpret an official reference as approved runtime geometry.

## Named output and physical contract

Produce `downland-middle-a` and `downland-middle-b`, each with an editable layered source, untouched generated originals where relevant, exported RGBA and its registration/placement record. Keep stable IDs in the production manifest and revisions separate from runtime behavior. Declare repair versus replacement before work; preserve source/provenance either way. No activation until the appropriate owner review.

For the first compatibility trial, use source canvas 2172×724, logical width 2172, top -362 relative to rail, travel factor 3.5 and geometric step 1629, alternating absolute over/under order. These are trial registrations, not permission to scale/warp the painting until a seam disappears. Quiet far support remains a separately painted depth. Both lateral outer 32 source-pixel columns should be fully transparent, around complete shapes; a more appropriate layout requires a revised explicit registration/contract, not an undocumented crop. Keep underlap wide enough to support the whole visible ground at all test crops. Maintain premultiplication/export expectations from the asset contract.

Complete the actual landforms: carry slopes into a plausible foot, break the contour with grouped vegetation and keep the material hierarchy continuous. Do not terminate a hedge/field at a vertical image boundary. Edge softness follows distance and painterly brush scale; no uniform opacity ramp, global blur, mirrored slopes or jagged polygon mask. Trees/houses are sparse grounded dressing after the ground itself works. A cover cannot conceal an unsupported landform or recur at every join.

For a **repair**, freeze the source centre x380–1791 inclusive (all rows) byte-for-byte in RGBA; measure changes against the declared original. Changes outside that window still need inspection. For a **replacement**, declare that the centre will change, retain the original, and review the whole composition. A regenerated replacement cannot pass a repair-preservation claim. The previous edit changing 91.94% of the protected opaque centre is a failed repair, regardless of broad visual similarity.

## Comparison scenes and gates

Inspect both plates alone on light/dark support and side-by-side with the official references at intended scale. Then inspect A→B and B→A, and A→A/B→B only if declared permitted repeats. Sample just before/on/after the join reaches centre: scene positions 100/430 are reproducible baseline probes, but measure the new join's actual centre distances from its registration. Do not assume a convenient crop covers every edge. Use the current capture harness, identify the release binary and manifest, and record requested logical size, actual pixel size and display scaling.

Required crops: 760×600, 1120×720, 2560×1440 and 931×987 tall. A compositor override is untested requested coverage. Conditions: clear hour 15, blue-hour 19, rain and overcast with fixed preview weather; inspect grounded forms, readable depth and contour transitions rather than averaging RGB across the seam. Snow remains a later scene-wide condition, not asserted by this initial downland trial.

Watch at normal motion through at least three complete A/B passages, pausing/resuming and resizing on a join. The seam and any attached cover must move with the same ground; no pop, doubled hedge, void, unsupported bank, fade or mirror. A separate 30-minute deterministic sequence inspection checks conspicuous repeated layouts before claiming regional variety. Record the actual duration, seed/recipe, travel span, clip/time locations and findings; screenshots or 1800 simulated samples do not prove this gate. Preserve focus/world/weather clock independence.

Every machine criterion is required; no score averaging or compensating visual charm. Passing technical checks permits further review. Passing all internal criteria permits owner review. Owner approval and whole-game acceptance remain separate.

## Baseline and exact next repair

The current default binds one repeating middle PNG, not the requested A/B pair. It is valid RGBA 2172×724, but 563/724 left-edge pixels and 543/724 right-edge pixels have alpha >128. Those counts alone do not establish a seam; the inspected native negative frame shows the actual abrupt boundary. Current JSON marks the pair/edges/physical join failed, and preservation/crop/motion/long-view checks untested. A later paused sample at 430 looks better but does not cancel the failing sample at 100.

Next production operation: create an editable master of the source draft, lock the declared centre and paint complete left/right slope/hedge terminations within the repair bands, with transparent lateral margins and solid supported underlap. Export A and a deliberately different compatible B, then run the pair checks. If exact preservation is impossible with the available tool, stop that repair method and choose an explicitly reviewed replacement or a local paint/matte handoff. No new editor is installed or selected here; the built-in edit was already observed to redraw protected content. The unused old terrain repair allowance remains unused, and old cloud allowance remains exhausted.

This task establishes the standard and honest baseline only. It does not create the accepted pair, add a route, put a proposal on the roadmap or restart autonomous execution beyond the original window.
