# Asset organisation review · 4 December 2026

Requested before further cloud/scenery generation. Scope: current folders, active bindings, candidate provenance and the first London → London country passage. The [proposed structure and migration map](../art/ASSET_ORGANIZATION.md) is the lasting planning document. This pass changes documentation only; no artwork moved, generated, promoted or deleted, and no renderer changed.

## Findings

| Finding | Inspected evidence | Consequence |
| --- | --- | --- |
| `drafts` does not mean unused candidate | `src/ui/art.rs` embeds `drafts/daytime-routes/grassy-track-bed.png` and `drafts/downland-depth/r001/` PNGs; the latter manifest is also the startup default. | Separate candidate work from runtime exports physically. Preserve draft review status in metadata. |
| London exports are loose at the art root | Six London PNGs sit beside the train, retained Downland plate and historical prompt files. The London inventory groups some exports together. | Put London source and exports under one subject, with explicit derivation and binding records. |
| Source and review conventions depend on the task | `drafts/london-station/` has flattened source paintings and prompts; `drafts/london-departure/` has an editable SVG blockout, tiled diagnostics and repair proof; cloud batches mix originals with composites and scale studies. | Adopt one package convention while retaining each file's honest role and provenance. |
| Directory presence does not establish a production asset | London and London–Lille manifests are legacy inventories; planned Kent IDs have no exports. Only the Downland terrain subset currently binds through the native production manifest. | Do not present a new tree as a working cross-package catalogue or call planned assets complete. |
| There is no finished London/country boundary | The native city-edge capture below cuts building, tree, wall and ground at a single vertical line. | Give the finite outskirts passage one owner and a shared master; include both endpoint views in review. |
| The new blockout is useful but has a different purpose | `london-departure/repair-proof/after-whole.png` shows reducing building density and a wall-to-field passage; its SVG source is editable. It is a flat geometric study. | Keep it as a composition candidate. It does not demonstrate finished painterly exports or native art acceptance. |
| Weather studies are not an integrated library | Batch 002 records twelve originals, positive feedback on `03-fair-tower`, weaker initial candidates, tight production margins and no native cloud preview. | Preserve the batch and decisions. Add family/growth/lighting production only after a representative family works in the scene. |
| A rename has more consumers than the PNG loader | CI, asset validators, capture/export scripts, study tests, loop plans, cleanup boundaries and hash-pinned quality contracts reference current paths. | Migrate atomically with a relocation record, preserve historical evidence and version changed quality contracts. |

## Visual inspection

Inspected the existing [native city-edge capture](../../test-results/screenshots/2026-12-04-continuous-departure-alpha-fix/city-edge.png), [London city painting](../../assets/art/scenery/london/production/exports/town/r001/london-exit-city.png), [Downland middle export](../../assets/art/scenery/london-country/production/exports/downland-prototype/r001/downland-fields.png) and [departure blockout overview](../../assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001/repair-proof/after-whole.png). The overview was displayed reduced; it supports the broad density/ground sequence assessment, not fine-pixel or motion acceptance.

The native frame places warm, close brick architecture beside quieter open meadow with an abrupt full-height crop. Even where rail height agrees, the wall and ground do not explain the change of place. The country painting offers a long quiet hedge/field mass, but its repeated use cannot supply the missing urban edge. The scene needs the completed wall/earth/hedge passage named in the London brief. This agrees with the earlier [whole-scene assessment](2026-12-04-scene-production.md); organising files must support that composition work rather than replace it.

No new native run was performed for this documentation-only review. Motion, reverse approach, other crops, day/night cloud lighting and resource cost remain outside this review. Existing captures and [continuous-departure checkpoint](../testing/releases/0.1.0/CONTINUOUS_DEPARTURE_CHECKPOINT.md) retain their original limits and verdicts.

## Recommended first change

Relocate the existing London files, the Downland stand-in and the departure composition study into the three proposed subject packages, updating all active references without changing image bytes. Keep current manifest authority until cross-package references are deliberately implemented. Then complete one shared London/country composition and its editable painterly source before commissioning more scenery or multiplying cloud variants.
