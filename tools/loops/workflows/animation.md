# Planned: train motion and heft refinement

Run after the direct route has passed its visual/native acceptance gate, or for a specific motion defect that blocks that gate. Use the mechanics workflow's verification and attempt budget. This is a planned specialization, not another active background worker.

Pin the train asset revision and source-pixel axle, rod, glazing and lamp anchors before changing motion. Keep the approved artwork stable while refining its mechanics. Treat any needed sprite edit and corresponding anchors/masks as one owned change. Store motion parameters in Rust and registration metadata beside the asset; do not encode behavior into generated filenames.

Compare start, steady cruise, scenic braking, standstill, resume and arrival using fixed travel positions and equivalent before/after clips. Look for progressive acceleration, weight in braking and consistent wheel/rod/track displacement. Keep the body registered to the rails. Avoid whole-train bobbing, camera shake, arbitrary vibration and exaggerated foreground flow.

Change one motion property per pass, render at native scale, then compare actual movement. Check Calm/Rolling/Express, reduced motion, uneven frame times and pace changes. Verify no timer change, teleport or long-running motion subscription at standstill. Retain measurements and the owner's perception of weight separately; a smooth numerical curve cannot approve the feel.
