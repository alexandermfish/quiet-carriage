# Daylight cloud-family review · 4 December 2026

**Awaiting owner. Four calls used: three compositions plus one repair; zero remain.** All PNGs are untouched original generated drafts. No active cloud replacement, library selector or runtime artwork was implemented.

| ID | Composition | Technical/art finding |
| --- | --- | --- |
| 01 | Ascending connected bank with trailing wisps | Broad cream/light and lilac/shadow planes, large readable mass. Denser and busier than the long bank; left/top/bottom transparent margins are smaller than requested. Native sky balance needs review. |
| 02 | Long rolling bank with two unequal rises | Quieter horizontal rhythm and more open sky at the display-scale study. The painted edge reads more cleanly in actual blue/dark/pale composites than the tool's black preview suggested. Still a generated flattened draft, with limited edge padding. |
| 03 | Tall monumental tower and low skirt | Strong height/scale, with a more angular crest. Could dominate the sky; native crop and brush-density review remain needed. Not an approved default fair-weather bank. |
| 04 | Alpha/edge repair of 02 | Boundary alpha reaches zero and low-alpha bounds contract. Broad layout survives, but internal painted pixels also change extensively: **fails strict alpha-only preservation**. Retained as a repair result, not silently substituted for 02. |

Inspect [numbered contact](review.png), [three-background alpha sheet](alpha-review.png), the four labelled `candidate-XX-scale-study.png` files and originals. The scale studies are static 1120×720 schematic fields; they are **not game captures or proof of native composition**. No tiled/mirrored joins are proposed: these are finite banks, not horizontal wallpaper strips.

All four files are 1536×1024 RGBA with alpha range 0–254. Maximum outermost-edge alpha is 1 for 01–03, zero for 04; none has a boundary pixel above 16/255. Requested 100px margins are not consistently present. The ordinary compositing backgrounds show no strong rectangular matte, but tiny alpha tails and future crop/motion need production review. Do not confuse the source viewer's low-alpha haze display with an opaque baked sky.

The repair changed **319,153 of 351,662** original body pixels (alpha≥240) by more than 2 in any RGBA channel: **90.76%**. Mean absolute RGB differences in that mask are approximately 8.05, 7.48 and 4.43, with alpha difference 4.26, on 0–255 channels. This measures failure to preserve exact pixels, not a visual quality score. Even an apparently similar composition does not demonstrate precision editing.

PASS: originals preserved, PNG decode/dimensions/alpha checked, copied hashes verified, exact prompts and precharged call accounting retained; actual references, contact, alpha sheet and 02/04 display-scale studies inspected. Native scene, motion duration, lighting/weather behavior, repeat/selection behavior, GPU overdraw and resource profiling are **NOT_TESTED**. The owner asked the game closed; no native preview was launched. These images cannot yet be considered production-ready cloud layers.

Owner action: keep/revise/reject a **composition direction** among 01–03 and optionally comment on 04's repair appearance. Selection does not waive precision/registration work or approve a future scene. All machine decision fields remain `pending`; no cleanup is authorized by this report.

[Exact prompts, provenance and limits](PROMPTS.md) · [Technical measurements](technical-review.json) · [Generation-call ledger](generation-calls.json).
