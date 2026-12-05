# London outskirts paint study · 4 December 2026

**Internal result: failed. Do not promote or request owner selection as a passing export.** One built-in call was requested at 2560×1440; the untouched original returned **1672×941 RGB**. No upscaling or repaint was performed after generation. It is a flattened composition/colour study, not an editable layered master or production connector. The scene has not been activated.

[Original](originals/london-outskirts-colour-01.png) · [exact prompt](prompt-01.txt) · [generation receipt](generation.json) · [measurements](technical-review.json) · [numbered comparison packet](review/review.png).

## Separate review pass

Reopened the official Reservoir Branch, slate train, owner meadow reference and the 1440p outskirts layout before generation. Inspected the returned full original at its actual 1672×941 size after generation. Review by the same Codex session, not an independent reviewer or owner decision.

| Check | Finding |
| --- | --- |
| Source resolution | **FAIL.** Only about 65.3% of required width/height and 42.7% of required pixels. The prompt explicitly required native 2560×1440. The built-in interface available in this session exposes prompt/references/transparency but no separate size parameter; this call did not honour the requested dimensions. This observation does not prove every future call will behave the same way. |
| Joined composition | **FAIL / revise before production.** The wall has a returned end near x1135, supported by sloping earth/hedge to its right; the ground continues. Brick gives way to fields without an image-boundary wipe. However, the six main roof groups form a regular descending row with similar windows and near-even spacing. The low service building is barely distinct. At x0…1000 the composition still resembles a sequence of house icons, instead of naturally thinning grouped backs and gardens. |
| Painterly hierarchy | **PASS for this colour study only.** Broad fresh green slopes, cool wooded distance and warm brick read as separate masses. Clouds have sculpted light/shadow groups with open blue space; land has intentional broad planes. This is closer to Reservoir's paint economy than the geometric blockout. Architecture remains the composition defect above. Final owner taste, tiny detail and layered edge quality are not passed. |
| Native context | **NOT_TESTED.** Stopped before native binding because the original fails the required source resolution. The displayed image is a generated study, not a native screenshot. No train/track/UI appear in the painting; their correct integration is still unverified. |

The houses, wall, field, distant ridge and sky are all baked into this one RGB image. There are no independent masks, completed hidden surfaces or differently moving depth exports. A plausible wall end in this still does not establish A/B overlap, city-neighbour colour continuity, reverse movement, track support, repeated travel, lighting integration or thirty-minute variety. No precise protected-area repair was attempted or proved.

## Source and composition decisions

Reuse the existing London regional brief. The [Canal & River Trust's Bow Back Rivers account](https://canalrivertrust.org.uk/canals-and-rivers/bow-back-rivers) describes connected waterways and surviving industrial buildings; the [Kent Downs landscape assessment](https://kentdowns.org.uk/wp-content/uploads/2023/02/Kent-Downs-AONB-Landscape-Character-Assessment-2020.pdf) supplies the regional landscape context already used by the brief. Both primary sources were reopened for this study. The exact house grouping, wall exit and town-to-fields compression are authored layout choices, not a surveyed view or a change to HS1 route order. This slice deliberately excludes a water crossing.

## Next repair method

Keep the existing editable SVG for registration. In the next actual painting stage, group brick backs in two uneven masses, open a wider garden/tree interval, make one modest service building distinct, and let supported hedge/earth progressively take over. Keep the useful broad field/cloud value direction as a reference, subject to owner judgement. Do not repeatedly regenerate the same row of houses.

Production still requires genuine source coverage at the densities in the [slice handoff](../../departure-composition/batch-001/PRODUCTION_HANDOFF.md): the x3300…5600 core needs 4600px of authored width at 2× plus its neighbouring context/overlap. A 1440p assembled study alone would not meet that long source requirement either. Use a real editable layered painting/selection workflow to preserve local geometry; the available generator has not demonstrated that capability. Do not install an editor, switch to an API/CLI or bulk-generate assets as an implicit response to this failure.

This newly scoped study used **1/1 built-in calls**, charged before submission. No repair call remains in this task. The old cloud 4/4 and terrain 1/2 accounting is untouched. The original composition task remains `awaiting_owner`; this new study grants no acceptance to it or the assembled game. No active art, route, runtime code or roadmap changed.
