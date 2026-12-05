# Asset generation pipeline review

4 December 2026. Reviewed the production/spec/reference documents, regional manifests, embedded renderer, loop scripts/tests and the two depth-layer generations made after the owner rejected the mirrored ridge. This is a review of the current approach and a proposed correction, not an approved tooling migration or roadmap expansion.

## Verdict

**We have a useful preparation and curation workflow, but not yet a dependable production pipeline.** It can research a brief, make drafts, prepare review evidence and protect rejection decisions. It cannot yet reliably turn a chosen composition into precisely editable, interchangeable assets that preserve their registration in the game. More autonomous generations would scale that weakness.

The hard part is preserving art direction and physical constraints across successive edits, layers, exports and runtime placements. A graph coordinator can organize that work; it cannot make an imprecise image edit exact or turn a contact sheet into motion acceptance. Keep automation strongest around repeatable measurement, export and bookkeeping, with explicit human judgments at composition and assembled-scene review.

The review also caught a concrete integration error in the new overlap: using a full source-width tile for only 88% of sampled source width stretched the painting horizontally. The correction shortens the repeat period and preserves the source's horizontal/vertical scale, with a regression assertion. This fixes a measurable registration error; it does not establish artistic quality. The post-review candidate is verified separately from the earlier archived first-run candidate.

## What should survive

- The official train/Reservoir references and city-specific sourced briefs give work a visual and geographical target. Keep fictional identity, architectural sources and weather anchors distinct.
- The production guide already calls for a composed study, independent depths, shared coordinates, opaque underlap, regional asset IDs, native review and retained prompts. Improve implementation of that contract before inventing another system.
- The coordinator bounds task attempts and independently checks Rust changes. The packet helper preserves original PNGs, hashes, contacts and source-scale join diagnostics. Art always stops for owner review.
- Cleanup defaults to dry-run, requires an unchanged owner-rejected file, checks references and retains provenance. It is appropriate for rejected curation PNGs, not general asset garbage collection.

## Where the current approach breaks down

| Priority | Finding and concrete evidence | Proposed correction |
| --- | --- | --- |
| First | We generated/extracted raster layers without a layered production master. The original combined downland painting could be mirrored coherently at its pixels while still forming an implausible paired ridge. Two replacement drafts separate depth, but remain flattened images. | Lock a small full-scene layout before production, then keep a layered master, anchors and protected regions. Trial one local repair before scaling generation. |
| First | Generation instructions are descriptive, not exact constraints. Requested far output was about 2304 × 1024; actual output is 1881 × 836. The fields output is 2172 × 724. The exposed tool has no explicit pixel mask, layer selection or seed contract. | Validate actual dimensions/alpha/coverage, and register measured outputs. Use an editor or tested patch-compositing path for precise local changes; never promise untouched pixels from prose alone. |
| First | The renderer and regional manifests are separate systems. `Artwork::load` still names embedded fields and paths; map-file asset-set references do not resolve textures. Some manifest entries are intentionally planned, with no runtime export. | Make one production packet the basis of a small validated runtime asset contract. Resolve IDs, revisions, companions and anchors together. Preserve decode-once behavior and explicit fallback before expanding swapping. |
| First | We can check seam pixels but not infer continuous geography. The new same-orientation overlap removes the reflection mechanism; it can still blend incompatible contours or leave a repetitive landmark. | Distinguish technical continuity from art acceptance. Author compatible edge zones; review multiple passes at native speed/crops, including meaningful features and occlusion. Avoid treating shader overlap as an approved join. |
| Next | Review records mix levels of acceptance. A kept study, technically valid PNG and accepted moving scene are different outcomes. The packet's `awaiting_owner` status is not runtime readiness. | Record those levels separately against exact hashes and invalidate downstream acceptance when relevant exports, masks or placements change. Never infer owner acceptance from helper success. |
| Next | The general artwork workflow's default budget is study-oriented: three concepts plus one repair. A coordinated production kit may require more than four separate deliverables. Actual generation-call accounting is a session evidence rule, not enforced by the ledger. | Name the phase and outputs per task. Bound a study batch separately from subsequent approved layer/export tasks; record calls before generation. Do not reset a run to get extra retries. |
| Next | The wide-master target (8192 × 3072 starting study) and current runtime bound (2304 × 1536 per texture) need a real export bridge. More width also increases texture residency. | Tile a registered master at a declared scale with deliberate joins/underlap. Validate coverage at each depth and measure residency; larger prompts and upscaling cannot create new geography. |
| Later | Cleanup scans text references, not all semantic dependencies or external editor libraries. The new depth drafts sit outside its intentionally narrow curation boundary. | Keep that boundary. Add dependency-index coverage only when runtime manifests and editor sources are real. Do not broaden deletion based on missing text hits alone. |

## A small end-to-end production sequence

| Stage | Concrete output | Advance when |
| --- | --- | --- |
| Research and intent | Named place/station, primary references, palette and a short list of distinguishing forms. | Brief describes one route need and declares what remains fictional. |
| Scene layout | Rail-relative blockout, camera crops, depth order, geometry and travel/coverage ranges. | Supports, occlusion and both neighboring joins make sense before detailed painting. |
| Composition studies | A bounded set of assembled views with exact prompts and references. | Owner chooses a direction; rejected/pending candidates retain provenance. |
| Production master | Layered art with named groups, measured anchors and protected regions. | A representative local repair can be made without drifting approved geometry elsewhere. |
| Exports | Bounded RGBA colour files and only the required registered companions. | Validator confirms dimensions, alpha/coverage, scale, alignment, provenance and valid references. |
| Native assembly | Selected IDs/revisions bound to placements and cached textures. | Crops, motion, light, seams, repeated travel and resource cost are inspected/measured; owner approves the assembled scene. |
| Promotion/cleanup | Selected runtime revision, review record and dry-run rejected-draft list. | Exact owner decisions and dependencies support promotion or deletion; rollback/provenance remain available. |

Use the existing coordinator to represent these as a few concrete tasks with required outputs and owner gates. It does not need another agent framework or many new loops. Work can continue around an awaiting-owner task where dependencies permit. A later animation refinement task should consume accepted asset revisions and anchors rather than regenerating imagery to solve a motion problem.

## What tooling would actually help

First evaluate a layered editor/export path on one asset. The [artwork tooling review](../art/ARTWORK_TOOLING_REVIEW.md) proposes Krita for that trial, optionally PureRef for reference boards, and repository manifests as the source of truth. Those tool capabilities were checked against their primary documentation; no editor integration has been installed or validated here.

The next project-specific helper should probably validate a production manifest and prepare an exact native preview, rather than generate more images. Its useful checks are missing exports, actual hashes/dimensions, scale/trim/anchor consistency, matching companions, mirror policy, scene coverage and stale acceptance. This is a recommendation, not a new CLI already implemented. Add a visual catalogue when browsing and choosing revisions becomes the demonstrated bottleneck; do not ask a separate library database to own runtime identity.

## Clouds are the test of art direction

The actual inspected Reservoir and downland references show large asymmetric cloud banks, luminous warm planes, broad cool shadows, broken painted edges and deliberate open sky. The current procedural silhouettes fail that target. The [cloud-library proposal](../art/CLOUD_LIBRARY_PROPOSAL.md) specifies weather-informed selection from authored assets. Start with one compelling approved sky family before producing a huge catalogue. Weather metadata should choose compatible forms and coverage, not reroll the composition every frame or pretend current cloud-cover data identifies precise cloud genera.

The [Octopath/Spiritfarer review](../art/DEPTH_LIGHTING_REVIEW.md) likewise recommends a measured scene before selecting a more elaborate lighting architecture. Asset readability, editability and depth remain prerequisites. Particle density and stronger shading cannot substitute for them.

## Recommended next work

Complete the current mechanics verification and retain the rejected/updated native frames. Then review the layered countryside, with the cloud mismatch explicitly outstanding. Before commissioning the full Lille kit, trial one local repair and one joined layer through an editable master and native preview. Prepare Lille's sourced destination layout/study packet next, and integrate its arrival only after selection. Finish a complete direct London → Lille ride before a broader network or encounter pool.

The safe autonomous boundary today is research, bounded draft preparation, diagnostics and code checks. Final art selection and moving-scene quality still require owner review. The first run's two-task budget does not authorize unlimited asset generation, and this review does not add its recommendations to the roadmap.

## Bounded-pass follow-up · 4 December 2026

The later four-task pass implemented production-manifest validation and one startup-only Rust binding for the existing downland depths. [Contract and limits](../art/ASSET_MANIFEST.md). The old terrain crossfade was removed; repeated middle scenery and authored finite overlap remain unresolved. A source-backed [Lille brief](../art/regions/lille/REVIEW.md) prepares planned assets without generating them.

The [cloud study](../../assets/art/drafts/curation/clouds/batch-001/review.md) used exactly three built-in composition calls and one targeted alpha-only repair. It retains every original, exact prompt and hash. Inspection found that the tool's black preview exaggerated low-alpha exterior haze; actual blue/dark/pale RGBA composites were cleaner. Evaluate actual exported pixels, not that preview alone. The repair retained broad composition but changed 90.76% of the original opaque-body pixels beyond a small tolerance, so it failed exact body preservation. This is concrete evidence that a plausible-looking repair still cannot replace an editable master for protected local changes. No art was accepted or put into the runtime.
