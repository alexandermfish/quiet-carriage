# Downland depth separation · r001

Generated 4 December 2026 with the built-in image generation tool. These are generated working drafts for the owner's requested mirrored-ridge correction, not owner-approved or handmade art. Original `assets/art/downland-open-line.png` and generator outputs are retained unchanged. No third-party game artwork was used as an input.

The far and middle layers replace the single mirrored countryside plate in the working native preview. The renderer gives them independent travel and same-orientation edge overlaps. The train, station and track assets remain separately owned. Alpha boundaries, repeats and lighting still need owner review at native scale.

## Far layer

Source: `/home/al/.codex/generated_images/01a23e36-4515-79b3-8a14-84876ece8247/exec-8097e2a6-ec71-4109-bdc3-7755f9a2d0b2.png`. Reference: `assets/art/downland-open-line.png`. Actual export: 1881 × 836 RGBA.

## Fields layer

Source: `/home/al/.codex/generated_images/01a23e36-4515-79b3-8a14-84876ece8247/exec-59674d92-27da-4c67-b15e-2d349e4f6771.png`. References: the original downland plate and the far-layer output. Actual export: 2172 × 724 RGBA.

## Exact prompts

### Far

Use case: background-extraction / precise-object-edit. Asset type: a single distant landscape RGBA layer for the native side-on railway game Quiet Carriage. Input image 1 is the existing painterly downland source. Produce ONLY the far landscape, reconstructing the obscured broad blue-green valley and low chalk downland, with no foreground fields, stone walls, hedges, train, track, sky or clouds. Preserve the restrained painterly brushwork, cheerful diffuse daytime and broad atmospheric shapes, no grain or pixel filter. Compose an asymmetrical long quiet horizon, a single very understated chalk slope off centre, no twin hills, no V-shaped mirror geometry. The left and right edges must join in the SAME orientation as a horizontal repeating landscape: match skyline height, terrain contours, colour and visual mass in wide edge zones, do not mirror either edge. Keep edge zones especially low-information with no distinctive object on them. Real transparent alpha above the continuous skyline, solid fully painted terrain down through the entire bottom edge, enough underlap for a separate near field layer. Landscape canvas about 2304 x 1024, at most 2304 pixels wide and 1536 high. Return only this far landscape layer, not a diagram, contact sheet or assembled scene. No text. Do not include the original source image alongside the output.

`transparent_background=true`

### Fields

Use case: background-extraction / precise-object-edit. Asset type: one independent near-field RGBA layer for a painterly side-on 2D railway landscape. Reference 1 is our existing downland landscape; reference 2 is the separated far ridge that will sit BEHIND this new layer and must not be painted into it. Extract and reconstruct only the quiet yellow-green pasture and long broad hedge masses from reference 1. No distant hills, chalk escarpment, skyline, sky, train, track or buildings. No stone wall or dominant diagonal line: use only broad calm grass planes and two restrained irregular hedgerow groups, with open ground between. A gentle low rolling upper silhouette of grass and shrubs, truly transparent above it; opaque painted grass continuing to the whole bottom edge. Painterly coherent broad brush shapes, bright happy diffuse daytime, same restrained palette as reference 1. Compose a full-width landscape strip of about 2304 x 768, never above 2304 wide and 1536 high. The left/right edges must tile horizontally in the same orientation with matched hedge/grass height, colour and contours; low-information edges, no mirrored halves, no symmetrical V, no chevrons, no repeated landmark. We will move this layer faster than the independent distant ridge. Avoid grain, detailed sprigs, halos, blue/cyan fringe, outlines. Return only this complete field/hedge layer on real transparency, no layout sheet, no labels, no other layer.

`transparent_background=true`
