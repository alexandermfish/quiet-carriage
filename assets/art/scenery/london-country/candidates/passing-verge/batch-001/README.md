# Passing verge · draft 1 · 4 December 2026

One built-in image generation for a near-camera grass pass. [Exact prompt](prompt-01.txt),
[charged-before-call ledger](generation-calls.json), [untouched original](grass-original.png).
Source: 1536×1024 RGBA, alpha0…254; visible alpha>16 bounds(169,333)…(1371,796).
The full leaf tips and broken foot have transparent margins. Inspected original
plus [light](review-light.png) and [dark](review-dark.png) diagnostic composites;
these composites are review aids, not exports. No visible matte/glow in the composites.
The broad olive/yellow-green shapes match the foreground palette; they are more
leafy than thin grass, so keep the group brief and low in the scene.

[Runtime record](../../../production/verge.json) and [regional placement](../../../production/verge.toml)
reference an unchanged copy. The foot lies below the crop, with visible leaves
below the running gear. No image repair, resampling or recolour; runtime lighting
is shared with vegetation. One of at most two task calls used; no repair was needed.
Older cloud/terrain generation budgets remain unchanged.

[Native checkpoint](../../../../../../../docs/testing/releases/0.1.0/TRAIN_VERGE_CHECKPOINT.md)
records actual moving review and its limits. Owner approval is pending. This is
one draft clump, not a varied finished verge kit or a solution to terrain seams.
