# Visual direction

Updated 3 December 2026. The latest owner direction supersedes earlier pixel-art instructions: **painterly backgrounds; strong, semi-minimal train art; tactile, literary UI**. “Make it look less AI-generated” applies to every asset and UI decision. A generation succeeding is not art acceptance.

## Visual hierarchy

The landscape supplies expansive colour and atmosphere: sweeping gouache-like shapes, quiet distant detail, intentional brush planes, clear water and fresh greens. Avoid a pixel grid, dither, noisy grass, airbrushed blur and a filter applied over old art. Daytime remains bright and happy. Twilight can use the supplied golden cloud/cool teal reference, without making the whole world permanently purple or antique.

The train is the strong graphic anchor. Hades informs confident contour, shaped shadows and readable material planes; it does not imply copied motifs or fantasy decoration. Start with a refined streamlined steam engine, coherent driving rods and long rectangular coaches. Keep repeated windows, doors and wheels mechanically consistent. Petrol blue, ivory and restrained copper distinguish the train from its softer setting. No skulls, baroque steampunk ornament or gratuitous microdetail.

Disco Elysium and Hades inform the UI's editorial hierarchy and tactile pleasure: ink, warm paper, restrained brass/rust accents, serif headings, crisp readable body type, compact framing and immediate feedback. Do not simulate usability with generated text. All controls remain real native widgets. Decoration must leave room for the landscape. The destination and clock remain the only permanent arrivals-board contents; controls appear on hover or a keyboard-accessible pin.

## Cameras and motion

Outside is side-on; Window is inside the train and must exclude the exterior track, verge and train mechanism. Both share the same world, tasks and timer. Landscape passes continuously in one direction and exits the screen.

Depth and near/far speed differences provide scale. Rolling mode gradually changes pace over route sections. Express deliberately exaggerates nearby flow; Calm reduces it. No camera shake, flashing streaks across the screen or forced dramatic events during focused work. Scenery pause remains available independently of the clock. Real day/weather changes blend rather than snap.

## Asset and rendering contract

Use a few decoded-once PNG layers and one bounded forward GPU pass. Linear texture sampling supports the painted art. Clouds have continuous silhouettes/light rather than quantized pixel shading. Sun/moon directions, broad authored material normals, emission and weather share one scene snapshot. This is inexpensive 2D lighting, not a reconstructed 3D environment or volumetric simulation.

Art and material masks are coupled: normalized window/axle/lamp anchors must be checked whenever a train image changes. Preserve alpha, dimensions, contact line, camera composition and mirrored boundary continuity. Generated shape changes require reviewing the UV masks, not just swapping filenames. Current asset specifications are in [the development contracts](PARALLEL_DEVELOPMENT.md).

An in-app visual review checks silhouette, edge fringes, lighting, repeated geometry, native-scale legibility and mid-screen joins. Empirical performance and owner art approval are separate gates. The existing window-interior asset remains an older art treatment and is an explicit follow-up; it must not be described as fully repainted.

## Owner review of this checkpoint

3 December 2026: foreground and background look solid; clouds are rejected; train is serviceable but needs improvement. Preserve the painted landscape direction. Prioritize cloud art, then train quality. This feedback does not approve the entire scene. See [handoff](HANDOFF.md).
