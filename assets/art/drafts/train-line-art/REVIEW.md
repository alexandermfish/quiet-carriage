# Train line-art draft review

The [mechanical locomotive](../../train-mechanical.png) is the official starting train. Its artwork remains a work in progress. Use its exposed boiler, distinct chimney, and muted livery as the visual baseline. Use this baseline to judge how each [player-installed upgrade](../../../../docs/features/ROADMAP.md#upgrading-the-train) changes the train you see. Keep the sprite and animation anchors together for each variant that changes running gear, glazing, or lighting.

The original comparison used two generated drafts. The sleek sprite has since been retired. The revised livery uses smoky slate-blue, stone grey, and matte charcoal. The coaches use the same design, with small differences in window reflections and trim between generations. See the [exact prompts](PROMPTS.md).

The Windows Outside captures used a temporary preview build at 1120 × 720. It matched the existing coach height at approximately 138 px and aligned each sprite with the rail at y ≈ 532 px. The draft body colours were shown directly. The active sprite's wheel overlay and material masks apply to different geometry and were bypassed in the preview. Both source PNGs are 2172 × 724 RGBA with transparent margins.

| Draft | Outline measurements | Before animation |
| --- | --- | --- |
| Sleek | The three outer wheel diameters are approximately 123, 128 and 128 source pixels. The leftmost driver has a centre about 3 px lower than the other two, although all three rim bottoms sit near y = 589 px. | Rebuild the three wheel faces from one circular template. Set an exact shared axle height, equal spacing and a common rail tangent. |
| Mechanical | The three outer diameters are approximately 133 px. Fitted centre spacings are about 144 px and rim bottoms sit near y = 593 px. | Snap the hub centres to the fitted axle geometry, separate the rotating wheel faces and crankpins, and place the rod on the same phase. |

The mechanical silhouette reads more clearly as steam at Outside scale. On either candidate, keep the chassis and wheel faces distinct when reviewing the motion, and reauthor the glazing and lamp masks for the final sprite. The rim measurements are approximate fits to the alpha silhouette.

## Running gear motion preview

In the Windows reservoir preview, all three drivers turn clockwise as the track scrolls left. The displayed wheel radius and track displacement set the rotation. The outer rims and body hold position while the wheel faces turn. Three crankpins share a phase and throw so the coupling rod stays straight and rigid. At 1120 × 720, the drivers are about 45 px across and meet the rail near y = 576 px.

The main app uses the official mechanical sprite, with running-gear geometry and masks aligned to the source. The Outside camera uses the wider composition with the coach at approximately 121 logical pixels.
