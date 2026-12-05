# Painterly cloud library proposal

Implementation checkpoint, 4 December: the normal native scene now uses the
existing three fair-weather paintings in medium-far, mid and close bands.
World placement survives resize; wind and camera movement are separate.
The next coverage pass adds larger distant banks at 50% and a continuous
painted deep ceiling at 100%, using an existing overcast candidate. Stable
per-depth candidate pools add variation; a large curated library remains needed.
[Shared cloud package](../../assets/art/weather/clouds/README.md) records the
compiled layout, provenance and remaining weather/lighting limitations. This
implements the first depth stack, not the complete proposed family library.

4 December 2026. Owner direction: clouds should be selected automatically from a large asset library, informed by regional weather. The wider selection/curation system remains a production brief, not a new roadmap milestone. The rejected procedural cloud forms are no longer used in the default scene.

Latest scope: review and plan asset organisation before further generation, starting with London and London country. The [organisation plan](ASSET_ORGANIZATION.md#weather-fits-the-same-structure) keeps clouds shared across both, separates candidates from production, and records related small/medium/large forms, slow evolution, precipitation/lightning and **day/night as the primary lighting requirement**. Those remain planned work.

## References actually inspected

- [Reservoir Branch](../../assets/art/drafts/daytime-routes/reservoir-mid-detail.png), the official scenery reference: a substantial cloud bank enters from the left and rises nearly to the top of the sky. Warm ivory/cream sunward planes sit against broad cool blue-lilac shadows. Smaller trailing masses lead into an open blue area on the right. Angular brush edges and loose wisps give the bank character without outlining every puff.
- [Downland study](../../assets/art/drafts/daytime-routes/downland.png): a tall asymmetric cumulus group gives the sky scale above the mill, followed by lower broken forms and thin high streaks. The mass is readable at reduced game size; the internal brushwork supports its volume rather than becoming random texture.

Match those **large, luminous, sculpted painted masses** and their quiet surrounding sky. “Epic” means scale, volume, light and composition. It does not mean covering every scene with many equally detailed clouds. The current smooth scalloped shader forms, soft graphic shadow bands and repeated small silhouettes miss the reference's edge language and volume.

## Production approach

### Depth stack

Owner clarification, 4 December: the **deepest backdrop may contain clouds**, with additional **medium-far, mid and close clouds superimposed as independent parallax layers**. This replaces a blanket assumption that every cloud must be removed from every backdrop; it does not merge clouds with moving middle terrain.

| Back to front | Role | Movement direction |
| --- | --- | --- |
| Deepest backdrop | Optional painted distant cloud masses anchoring the large sky composition. | Least camera-relative movement; linger with the horizon. |
| Medium-far cloud plane | Broad independent banks/wisps above the deepest sky. | Small separate parallax offset and atmospheric drift. |
| Mid cloud plane | Selected forms that visibly overlap the distant masses. | Greater camera parallax; coherent wind drift. |
| Close cloud plane | Sparse nearer forms framing or crossing the sky. | Strongest of the cloud parallax offsets; preserve open sky and readable train/land. |

These are depth roles, not fixed bitmap sizes: a far bank can be enormous. Give the added planes true alpha, complete silhouettes and movement margins. Camera displacement multiplied by depth and wind drift are separate contributions; do not accelerate the weather clock with train pace. Keep ordinary clouds behind nearer terrain/train/UI unless a deliberate low-cloud/fog composition specifies otherwise. Exact rates and atmospheric pause behaviour need native review, not arbitrary hard-coded defaults in the brief.

The deep layer and overlays must agree on light/weather; a fixed sunny background is not a universal storm/night asset. Avoid duplicating its recognisable towers in nearer planes. Use the shared weather library across city/country boundaries and bound transparent overdraw. [Resolution/upscaling comparison](../reviews/2026-12-04-upscale-and-cloud-depth.md). The first three overlay bands are implemented; a painted overcast ceiling now fills the deep layer as coverage approaches 100%.

The [earlier renderer audit](../reviews/2026-12-04-upscale-and-cloud-depth.md#current-renderer-and-next-bounded-implementation) found viewport-dependent procedural placement. The replacement now uses stable world cells, independent wind/camera inputs, culling and a combined frame budget with existing paintings in the default scene. A component's pixel requirement comes from its projected rectangle, not from the fact that the complete frame is 1440p; the audited 1536×1024 cloud sources already fit current individual texture bounds.

Author related families: tall fair-weather banks, low broken cumulus, long high streaks, broad overcast sheets and a gathering rain bank. Establish one approved reference-scale composition before multiplying variants. Each bank can occupy much of the visible sky. Keep some complete forms and some deliberately cropped edge-entering compositions; do not shrink every asset into an isolated stamp.

Keep a layered master with broad light and shadow groups where possible. Export true-alpha painted layers with no blue sky baked into the openings, no bright matte fringe and enough margin to move without exposing a rectangular boundary. Preserve silhouette/paint density at game scale. If one large bank needs bounded runtime tiles, export it from a common registered master; do not generate adjacent cloud tiles independently and assume they align.

Keep individual forms asymmetric and their lighting coherent. Do not mirror a bank to manufacture variety when that reverses its light. Cropping, authored variants, depth and spacing can provide variety without stretching the painting or putting the same distinctive tower twice in one view.

### Weather range and exceptional skies · owner direction, 4 December

The range should occasionally be **utterly fearsome, inspiring and awe inspiring**. Give ordinary weather quiet forms and room to breathe; reserve exceptional scale, deep storm undersides, immense spreading crowns and luminous vertical banks for rare compositions. Express that power through silhouette, volume, light and the relationship to a low landscape, rather than extra fine detail. No numerical occurrence rate is agreed.

The owner liked the first displayed tall sunlit candidate in the [weather study batch](../../assets/art/drafts/curation/clouds/batch-002/review.md), `03-fair-tower`, and found the initial high streaks and overcast sheet weak. Eight later variants use that first bank directly as their painting reference. The batch records twelve generated originals, ten current comparison directions, exact prompts, reference/alpha inspection and the native-preview limitations. Candidates `06-fearsome-shelf`, `09-colossal-anvil` and `12-luminous-cathedral` explore the exceptional range; they are not owner-approved or integrated. Overcast and fog still need stronger full-scene treatment.

## Weather-informed selection

Proposed asset metadata: stable ID, source/export revision, cloud family, coverage role, altitude/depth, weather compatibility, lighting/mask capability, native scale, bounds, permitted crops and provenance/approval. Regional weather supplies selection constraints and coverage; it cannot supply artistic judgment. Current observations may not identify actual cloud genera, so family choice is an authored interpretation unless richer data is introduced.

Choose a stable composition from eligible families, preserve it through resize and ordinary camera changes, and transition gradually as conditions evolve. Use world wind for atmospheric drift independently of train speed, then add the camera-related displacement appropriate to each cloud depth. Clear sky can be empty; high coverage needs a broad coherent bank rather than a screen full of small puffs. Provide deliberately authored daylight/twilight/night behavior and offline diagnostic presets. Keep selection and weather sampling independent of focus time.

## Acceptance before library expansion

Compare the first assembled sky beside the two references at the native crop. Review large-shape hierarchy, lit/shadow planes, brush scale, alpha on light/dark sky, rail/land/sky lighting agreement and a long slow passage. Check no obvious duplicate tower, hard tile boundary, reversed light or clipped rectangle. Profile transparent overdraw and texture residency. Owner approval of the first family precedes large-scale production; automation may prepare candidates and diagnostics, not declare the result painterly.
