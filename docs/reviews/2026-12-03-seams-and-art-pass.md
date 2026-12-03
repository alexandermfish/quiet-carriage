# Scrolling seams and art cleanup

The owner reported slightly broken seams and asked for a less generated-looking scene. This pass treats the reported seams as scrolling scenery joins; feedback identifying a different seam can refine that scope.

## Two separate problems

The old renderer rounded each image origin down to a whole pixel while retaining a fractional image width. For example, one image could end at x=1572.7 while its neighbour began at x=1573. Hardware snapping made this especially difficult to assess from a single startup capture. Tile width and offset are now quantized once, so adjoining rectangles share the same whole-pixel boundary. A regression exercises fractional sizes and positions on either side of a wrap.

Matching rectangle edges does not make a well-authored repeating landscape. Alternating mirrored strips match endpoint colors but can reveal symmetric houses or a V-shaped ridge. The landscape cleanup simplifies foliage, water and cloud shading; the final terrain edit removes distinctive buildings from the outer ends and gives those ends quieter profiles. Mirroring remains a prototype repetition technique, with an artistic limit rather than a claim of unique generated geography.

Source-image previews also show cyan/blue RGB remnants above the ridge. Analysis found those bright-blue fragments had alpha at most 13/255 in the prior file and 9/255 in the first cleanup. Their raw appearance on a preview background is not proof of a conspicuous native halo. Inspect actual composited pixels before diagnosing a color seam from the source preview alone.

## Repeatable inspection

`--paused --scene-time SECONDS --capture PATH` holds a known decorative position. This permits captures with a sky, terrain or verge join in mid-screen, plus a pair just before/after a full wrap. It changes no saved state, focus duration or gameplay. Shared-boundary math and native pixels answer different questions: both are useful.

The versioned [results](../testing/releases/0.1.0/RESULTS.md) identify the actual candidate, captures and executed checks. A still frame cannot establish sustained motion comfort, and a clean geometric join cannot establish that repetition is artistically invisible.

## Recommended next checkpoint

Keep the scope to one short, polished daytime stretch before adding gameplay, new regions or a sunset cycle. Agree the scene's working pixel scale and a small reference palette; check train, interior, clouds and plants against that same visual language. Prioritize deliberate silhouettes, believable repeated construction and a few memorable details over additional texture.

Then build a small set of compatible terrain/verge segments with intentional matching end profiles, so variety does not depend on mirroring an entire painting. Review those segments at actual display scale and at their joins. Generated drafts can help explore the composition, but more regeneration alone does not establish an authored tile/sprite library or satisfy the standing art directive.

Native interaction/accessibility checks and the previously inconsistent paused-CPU measurement remain separate open work. Keep saving, the technology tree and narrative progression out of this visual checkpoint.
