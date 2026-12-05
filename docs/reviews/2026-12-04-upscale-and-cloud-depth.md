# Upscaling cost and cloud depth · 4 December 2026

The owner asked to compare upscaling with regeneration before rejecting the smaller outskirts source, and clarified that the deepest backdrop may contain clouds with three additional cloud depth bands above it. This changes the forward production guidance; existing pinned review receipts remain historical evidence.

## Cost conclusion

**Try conservative upscaling before regenerating an otherwise useful painting solely for resolution.** The 1672×941 source needs about **1.53×** enlargement to cover 2560×1440. This is a modest trial for broad painted shapes, especially the deepest backdrop. Whether it retains good brushwork is an inference to test, not an observed result here. Upscaling will not fix the regular house spacing or make independent layers/extra landscape coverage.

| Method | Marginal generation expense | Tradeoff |
| --- | --- | --- |
| Conventional local resampling | No new model/API call; local processing only. | Preserves composition; may soften detail or produce ringing. Useful baseline for a modest enlargement. |
| Local AI upscaler | No per-image service fee for free local software; hardware, electricity, setup and review still cost time. | Can improve apparent definition, but may oversharpen foliage, invent masonry or change brush character. Test against the conventional baseline. |
| Regenerate the whole scene | Another generation and another composition review. Actual cost depends on the service/model and accepted-result rate. | Appropriate for a changed composition or missing content, but can lose useful geometry and still return the wrong size. |

[Upscayl's official project](https://github.com/upscayl/upscayl) describes its desktop tool as free/open source and documents Vulkan GPU requirements. [Real-ESRGAN's official repository](https://github.com/xinntao/Real-ESRGAN) documents arbitrary final scale through a subsequent resize in its Python implementation, plus alpha/tile handling; its NCNN executable has different supported options. These are candidates for a controlled test, not installed or tested integrations here. No named local upscaler was found on PATH in this session. Initial setup can outweigh one regeneration in operator time; a repeated asset pipeline can amortize it.

Local feasibility remains unverified: `vulkaninfo --summary` was available but failed to connect to the display and exited 139 during this sandbox probe. Installed Vulkan driver files do not prove a usable upscaling device. No software was installed and no hardware-speed estimate is justified by that result.

The [official OpenAI pricing page](https://developers.openai.com/api/docs/pricing) and [image-generation guide](https://developers.openai.com/api/docs/guides/image-generation) price API generation by model/token usage and distinguish input/output costs. Current listed standard `gpt-image-2.6-sunburst` and `gpt-image-2.6-flare` image output is $30 per million tokens, plus inputs; that is **not a price quote for this session's built-in image tool**. The built-in result exposed neither model identity/token usage nor a per-call bill. Consequently no exact monetary saving or percentage is verified. Local upscaling avoids a fresh generation call, but no runtime benchmark or paid upscale comparison was performed.

## Revised resolution acceptance

The owner's requirement is a good **2560×1440 full-screen result**, not an automatic ban on upscaling. Earlier agent-authored guidance made the source requirement unnecessarily strict. Preserve the original and record source size separately from export size, enlargement method/model/settings, crop and hashes. Judge the result at actual 1440p and its native scene placement; a larger PNG alone does not pass.

For a test, compare the original displayed at target size with a conventional resample and, if available under existing permissions, a conservative AI upscale. Inspect skyline and cloud edges, broad paint planes, roofs/windows, alpha fringes and any tile join. Upscale a shared registered plane before slicing tiles so independent enhancement does not invent incompatible seams. Preserve transform/anchor relationships and avoid stretch: this source's nearly 16:9 ratio needs a tiny crop/pad recorded explicitly. Inspect alpha components on light/dark grounds. New detail is inferred, not recovered original brushwork.

Also inspect the upscaler's **internal inference-tile boundaries**. The [Real-ESRGAN NCNN notes](https://github.com/xinntao/Real-ESRGAN#portable-executable-files-ncnn) explicitly describe possible block inconsistency from processing tiles separately. Supplying one large master does not by itself prove an internally tiled upscale is seamless. Record the tool/version/model and tile settings; reject visible blocks or lost painted-edge character before making runtime tiles.

At the same exported resolution and texture format, an upscaled image has the same decoded/GPU pixel footprint as a newly painted image; the saving is in production, not automatically runtime memory. Upscaling cannot extend world coverage or create a half-hour of variety. Long source sections and completed underlap still need authored content.

No upscale or extra generation was performed during this comparison. The earlier study's original, v1 contract and failed receipt remain intact. Its resolution-only conclusion is superseded for future decisions by this evaluation-first policy; its architecture and missing native/layering checks remain real. A later derivative needs its own evidence rather than retroactively passing the old file.

### Measured export implications

The [read-only audit](../../test-results/loops/outskirts-paint-study-2026-12-04/upscale-cloud-audit.json) records original hashes, dimensions, alpha bounds and pixel payloads. Uniformly covering 2560×1440 from this source gives a rounded 2560×1441 image and one pixel of total vertical crop. Choose and record the crop anchor when exporting; do not stretch the painting to fit. The current runtime decoder caps individual textures at 2304×1536, so a 2560-wide finished plate needs registered bounded tiles, not a silent limit increase. Full-screen output resolution and individual texture dimensions are different requirements.

| Example | One RGBA8 pixel copy | Implication |
| --- | --- | --- |
| Current 1672×941 study | 6.00 MiB | Source quality still needs review at target placement. |
| One 2560×1440 export | 14.06 MiB | Same pixel payload whether upscaled or regenerated; tile before native binding. |
| Three existing 1536×1024 cloud sources | 18.00 MiB | Size each cloud for its intended projected rectangle; do not upscale all clouds to full-screen by default. |
| Three 2560×1440 cloud sheets | 42.19 MiB | More than twice the pixel payload, before other scenery or masks. |

These are arithmetic payloads, not measured process/GPU residency or frame timing. The current renderer retains decoded CPU buffers and uploads RGBA8 textures with one mip level, so both copies and other overhead matter. Transparent pixels still occupy texture storage and the bounding quad still contributes raster work. The three inspected fair-weather candidates have nonzero alpha in approximately 17–33% of their canvases; any future trim must retain soft wisps, guard pixels and the original placement offset. The alpha threshold used for inspection is not a cutout/edit instruction. No cloud image was trimmed or resized.

## Cloud stack

Back to front: **deep backdrop with optional painted distant clouds → medium-far cloud plane → mid cloud plane → close cloud plane**, then the appropriate terrain/train/UI occlusion. The three added planes are independently positioned RGBA assets with different parallax strengths. Keep the deepest cloud mass nearly stationary relative to the horizon and let progressively nearer planes move more against it. Leave deliberate open sky; every band need not be populated at all times.

Depth and size are separate: a broad distant bank may be larger on screen than a nearby wisp. Camera-related parallax and wind drift are separate terms. Wind comes from the atmospheric clock/weather state and does not accelerate with the train; the camera-displacement contribution follows the journey camera. Do not attach clouds to middle-ground terrain motion. Exact rates, pause policy for atmospheric motion and performance require a native trial.

Deep painted clouds must fit the region/weather/light of the backdrop and should not be reused as duplicate towers in the overlay planes. Preserve day/night/weather compatibility through authored variants or suitable treatment. A fixed sunny cloud painting is not automatically a universal storm/night sky. Superimposing clouds does not allow nearer land, train or UI to be accidentally painted over; use the intended depth order/masks. Keep shared weather instances continuous through city/country boundaries. This is recorded direction, not an implemented cloud renderer or selection system.

## Current renderer and next bounded implementation

Source inspection found a useful starting boundary, but not the requested layered library:

| Current source | Observed behaviour | Required change |
| --- | --- | --- |
| `src/environment/clouds.rs` | One deterministic procedural field. Its period is `viewport_width × 2.2`, so resizing changes the placement grid. | Stable world-space cells, per-instance identity and explicit depth roles; resize only changes culling/projection. |
| `src/ui/scenery.rs` | All cloud quads share `cloud_travel + travel × 1.5` and shader material 1; they draw behind the land. | Separate camera coefficients and stable ordering for medium-far, mid and close; retain the correct terrain occlusion. |
| `src/environment/mod.rs`, `src/scene.rs` | Integrated wind drift and train travel already reach the renderer independently. | Reuse these inputs; avoid new wall-clock reads or weather requests inside the renderer. |
| `src/app/startup.rs`, `src/app/update.rs` | Weather ticks independently of train speed while animation is subscribed. When scenery stops and weather has settled, the regular animation subscription can stop too. | Distinguish a scenic train stop from deliberate animation freeze before promising continuous atmospheric motion at rest. Preserve existing pause controls until that policy is deliberately changed. |
| `src/ui/art.rs`, `src/ui/material/mod.rs` | No painted-cloud collection or binding; fixed material kinds and texture slots; total frame cap is 128 quads. | Add bounded shared cloud bindings and account for their textures/quads explicitly. Do not multiply the current cloud field three times without a combined frame budget. |

The next mechanics task can proceed without new art: build and test pure placement for the three named depths, using diagnostic bounds and stable IDs. Proposed screen placement is `anchor_x − journey_distance × camera_factor − wind_distance × wind_factor`, with coefficients carrying explicit units and anchor coordinates independent of viewport size. Keep this pure function outside the shader/app state. Test deterministic positions, relative depth movement, fixed identities through resize, offscreen culling, sustained travel and a combined quad cap. Geography-bound scenic events remain separate from this weather composition.

Then bind a small explicitly selected set of existing cloud candidates in an opt-in native study. Review the complete frame with the train and landscape; the owner's positive feedback on `03-fair-tower` is a reference choice, not acceptance of every layer, weather state or assembled sky. Start with a quiet deep backdrop and sparse overlays so the same recognisable tower does not appear repeatedly. Review 1440p, tall/minimum crops, noon/night and stop/resume before any default asset replacement. This is a proposed next task, not a new scheduled run or roadmap addition.

### Mechanics acceptance cases before painted integration

| Case | Observable requirement |
| --- | --- |
| Fixed seed, region/weather composition and distances | Repeat calls produce the same instance IDs, asset choices, depth order and positions. No per-frame random selection. |
| Change journey distance, hold wind distance | Each instance moves by its declared camera coefficient; medium-far moves less than mid, which moves less than close. Zero journey delta produces no camera displacement. |
| Change wind distance, hold journey distance | Drift uses only the declared atmospheric contribution. Changing the train's current speed alone cannot teleport a cloud. |
| Resize at fixed distances | Existing world anchors, depth and asset IDs stay fixed; only projection/culling and newly revealed instances change. Include minimum, wide and tall crops. |
| Cross placement-cell and viewport boundaries | No newly visible rectangle has an unfinished silhouette. Culling includes soft margins; an existing bank keeps its identity until it leaves. The placement algorithm does not reseed all visible clouds on a boundary crossing. |
| Simulated thirty-minute travel | The deterministic sequence stays bounded without integer/float discontinuities. Numerical success does not certify invisible artistic repetition: a later native long-view review remains required. |
| Stop/resume and animation freeze | Test each control's declared policy separately. Train braking changes camera displacement continuously; resuming cannot integrate the whole paused interval in one frame. Atmospheric drift follows its explicit policy. |
| Resource pressure | Account for clouds together with terrain, station, train and diagnostic quads. Reject an unsupported configuration before drawing; never rely on the renderer's 128-quad assertion as ordinary culling. |

These are requirements for the next implementation, not tests claimed to pass in the current renderer. They can be exercised using diagnostic rectangles and IDs before commissioning new paintings.
