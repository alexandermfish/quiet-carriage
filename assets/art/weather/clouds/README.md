# Shared painted clouds

The normal native scene uses three independently moving bands: medium-far,
mid and close. They draw over the sky and behind terrain, railway and UI.
A fourth, continuous deep ceiling builds from 65% coverage and fills the sky
at 100%. It blends overlapping samples of the existing overcast painting,
with a zero-edge weighting kernel and normalized colour; the underlying sky
still supplies clear-sky colour and celestial light. No landscape is loaded
as a sky. At 50%, large distant banks retain open sky between them.

`production/layout.toml` owns the compiled spacing, size range, rail-relative
height, per-depth candidate pools and separate journey/wind coefficients. Changes require recompilation.
World cells and seeded offsets are stable through resizing and city/country
boundaries. There is no per-frame asset selection, mirroring or stretching.

`production/assets.json` records the stable IDs, explicit texture slots,
unchanged source/export hashes and draft status. The four bounded RGBA8
exports consume 24 MiB per pixel copy. They are copied from the existing
[weather candidates](../../drafts/curation/clouds/batch-002/review.md), whose
[exact prompts](../../drafts/curation/clouds/batch-002/PROMPTS.md) remain intact.
No new image-generation call was used. Adding an embedded image currently
requires an explicit entry in `src/ui/art/clouds.rs`; this is not a generic
cross-package asset loader.

Wind keeps moving when the train is stopped or braking. The motion-pause
control freezes both cloud drift and train motion; weather interpolation and
the focus/daylight clocks keep their separate existing responsibilities.
Cloud cover changes visibility continuously without changing instance IDs or
reselecting silhouettes. The ceiling costs one extra quad and nine bounded
paint samples per covered pixel; GPU timing remains to be measured. Use
`--cloud-cover 50` or `--cloud-cover 100` for exact offline comparisons.
Day/night/rain use broad shader grading of the painted colours. Dedicated
weather families, authored lighting masks and exceptional-sky scheduling
remain future work; the paintings' baked lighting is still a limitation.

Generated exports remain **drafts**. A successful build and placement tests
do not constitute owner approval, a full thirty-minute visual review or
performance acceptance. See the [cloud brief](../../../../docs/art/CLOUD_LIBRARY_PROPOSAL.md).
