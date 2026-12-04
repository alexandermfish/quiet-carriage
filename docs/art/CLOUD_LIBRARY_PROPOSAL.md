# Painterly cloud library proposal

4 December 2026. Owner direction: clouds should be selected automatically from a large asset library, informed by regional weather. This is a production brief for review, not an implemented selector or a new roadmap milestone. The current procedural clouds remain rejected.

## References actually inspected

- [Reservoir Branch](../../assets/art/drafts/daytime-routes/reservoir-mid-detail.png), the official scenery reference: a substantial cloud bank enters from the left and rises nearly to the top of the sky. Warm ivory/cream sunward planes sit against broad cool blue-lilac shadows. Smaller trailing masses lead into an open blue area on the right. Angular brush edges and loose wisps give the bank character without outlining every puff.
- [Downland study](../../assets/art/drafts/daytime-routes/downland.png): a tall asymmetric cumulus group gives the sky scale above the mill, followed by lower broken forms and thin high streaks. The mass is readable at reduced game size; the internal brushwork supports its volume rather than becoming random texture.

Match those **large, luminous, sculpted painted masses** and their quiet surrounding sky. “Epic” means scale, volume, light and composition. It does not mean covering every scene with many equally detailed clouds. The current smooth scalloped shader forms, soft graphic shadow bands and repeated small silhouettes miss the reference's edge language and volume.

## Production approach

Author related families: tall fair-weather banks, low broken cumulus, long high streaks, broad overcast sheets and a gathering rain bank. Establish one approved reference-scale composition before multiplying variants. Each bank can occupy much of the visible sky. Keep some complete forms and some deliberately cropped edge-entering compositions; do not shrink every asset into an isolated stamp.

Keep a layered master with broad light and shadow groups where possible. Export true-alpha painted layers with no blue sky baked into the openings, no bright matte fringe and enough margin to move without exposing a rectangular boundary. Preserve silhouette/paint density at game scale. If one large bank needs bounded runtime tiles, export it from a common registered master; do not generate adjacent cloud tiles independently and assume they align.

Keep individual forms asymmetric and their lighting coherent. Do not mirror a bank to manufacture variety when that reverses its light. Cropping, authored variants, depth and spacing can provide variety without stretching the painting or putting the same distinctive tower twice in one view.

## Weather-informed selection

Proposed asset metadata: stable ID, source/export revision, cloud family, coverage role, altitude/depth, weather compatibility, lighting/mask capability, native scale, bounds, permitted crops and provenance/approval. Regional weather supplies selection constraints and coverage; it cannot supply artistic judgment. Current observations may not identify actual cloud genera, so family choice is an authored interpretation unless richer data is introduced.

Choose a stable composition from eligible families, preserve it through resize and ordinary camera changes, and transition gradually as conditions evolve. Use world wind for cloud movement, independently of train speed. Clear sky can be empty; high coverage needs a broad coherent bank rather than a screen full of small puffs. Provide deliberately authored daylight/twilight/night behavior and offline diagnostic presets. Keep selection and weather sampling independent of focus time.

## Acceptance before library expansion

Compare the first assembled sky beside the two references at the native crop. Review large-shape hierarchy, lit/shadow planes, brush scale, alpha on light/dark sky, rail/land/sky lighting agreement and a long slow passage. Check no obvious duplicate tower, hard tile boundary, reversed light or clipped rectangle. Profile transparent overdraw and texture residency. Owner approval of the first family precedes large-scale production; automation may prepare candidates and diagnostics, not declare the result painterly.
