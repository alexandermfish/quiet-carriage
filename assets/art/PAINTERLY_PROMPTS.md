# Painterly variants: exact prompts and provenance

Built-in imagegen edits, 3 December 2026. Actual transparent outputs copied into the repository; no Python image editing. Originals retained. These are draft game assets, not handmade art or owner-approved final art.

## hills-painted.png

Input first: `hills.png` (edit target). First output `exec-2192693b-7cc5-45f1-baeb-ebbd44045942.png` was not shipped because of stray bright alpha-edge marks.

> Use case: style-transfer. Edit target: attached transparent scrolling landscape strip for a Rust game. Replace pixel art with a beautiful restrained painterly landscape, visible broad gouache brush planes and elegant sweeping shapes, fresh luminous green fields, blue lake, distant teal hills and a tiny coherent white farmhouse cluster. No pixel grid, no dithering, no noisy texture, no airbrushed blur. Preserve exact panoramic composition, lower-third landscape occupancy, horizon heights and transparent empty upper area. Preserve full opaque coverage across bottom edge. Both left and right boundaries must share matching horizontal terrain/water bands, sparse boundary detail suitable for mirror tiling. Keep forms quiet, spacious, low contrast in distance. No sky, no clouds, no train, no text. Designed as a day/night relit parallax layer. Actual transparent background.

Input second: preceding output, inspected before editing. Shipped output `exec-61164a16-e2a8-4961-a395-5415c0c558c0.png`.

> Change only the sky-facing alpha silhouette: remove every stray bright cyan/blue/green pixel speck and fringe above and along the distant hills. Give hills a clean coherent painted silhouette against actual transparency, no floating marks. Preserve exact canvas, placement, lower landscape, brushwork and colours. No sky. Preserve genuine alpha and opaque bottom. Do not introduce a cyan matte or any edge glow.

## train-painted.png

Input: `train.png` edit target. Output `exec-a2827c4d-8c76-4419-8598-2fa055226b45.png`. Output shifted vertically despite the requested invariants; shader anchors were updated. Do not assume future generated edits preserve UVs.

> Use case: style-transfer. Edit the attached transparent side-on train game sprite. Preserve EXACT silhouette placement, transparent margins, right-facing orientation, aspect ratio and all window, wheel, axle, door and coach positions so existing animation masks still align. Same two rectangular coaches and refined streamlined modern STEAM engine at right. Restyle into strong confident graphic painted game art inspired by Hades: bold clean dark contours, large deliberate angular shadow planes, semi-minimal detail, deep petrol blue engine, warm ivory coaches, restrained copper/brass trim and teal glazing. Elegant modern steam, no fantasy ornaments, no skulls, no copied symbols. Remove pixel clusters and fussy micro-texture. Slight hand-painted edge character, clear geometry, no blur. No scenery, no rails, no smoke, no text, no glow, no ground shadow. Real transparent background. The train should remain sparse, coherent and beautiful at small screen scale. Keep each original wheel centre and window geometry exactly.

## ground-painted.png

Input: `ground.png` edit target. Output `exec-ea4b029b-fb46-406e-836c-4d5a1daa9e43.png`.

> Use case: style-transfer. Edit target attached transparent railway foreground strip. Preserve exact panoramic canvas, horizontal rail level, transparent upper area, opaque bottom edge and perspective. Restyle as restrained beautiful gouache game landscape matching sweeping painted hills: broad brush planes, composed fresh green grass masses, a few elegant leaf silhouettes. No pixel grid, no dithering, no tiny repetitive noise. Railway steel and sleepers remain mechanically coherent. Less busy than original. Clean natural alpha silhouette, no neon green or cyan fringes. Left/right boundaries matching terrain/rail heights and colours suitable for mirror scrolling. No train, sky, buildings, text or ground shadow. Actual transparent background above railway, full opaque coverage across bottom.
