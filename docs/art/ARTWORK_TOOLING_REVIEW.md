# Artwork management and precise editing review

Later owner clarification: [upscaling cost and cloud depth](../reviews/2026-12-04-upscale-and-cloud-depth.md). Compare a conservative upscale before regenerating useful art solely for resolution; preserve source/export provenance and judge the 1440p result. Deep painted clouds may coexist with three separate parallax cloud bands. This adds production direction, not an installed tool or renderer.

Reviewed 4 December 2026 against this checkout, the exposed generation tool and the primary tool documentation linked below. This is an assessment and a proposed production approach, not an approved tooling migration or roadmap addition. No new artwork, software installation or source-art conversion was performed for this review.

## Assessment

The largest gap is **editable source art with a controlled export path**. More generations or a thumbnail browser alone will not solve precision. Generated paintings are useful studies and source material; small repairs to approved geometry need a way to change one part while retaining everything else. Treat owner approval as attached to an exact revision and its scene context.

The inventory before this review's depth-separation follow-up contained 13 PNGs and seven Markdown files under `assets/art/`, with no `.kra`, `.ora`, `.psd` or SVG masters in that tree. Two generated depth-layer drafts were subsequently added after the owner rejected the mirrored ridge; their [exact prompts](../../assets/art/scenery/london-country/production/source/downland-prototype/r001/PROMPTS.md) retain provenance. This is a checkout inventory, not a claim about files kept elsewhere. Importing a flattened PNG into a layered editor gives us a useful base layer, but cannot recover the original painter's objects, hidden surfaces or semantic layers. Splitting it later involves deliberate reconstruction.

## What we have

| Component | Useful now | Limit affecting iteration |
| --- | --- | --- |
| [Regional manifests](regions/README.md) | Stable descriptive IDs, scene groups, some runtime paths and planned layer/companion relationships. | Incomplete runtime records; no enforced revision/registration schema or global dependency index. London–Lille is planned; Lille's regional packet does not exist yet. |
| [Runtime artwork loader](../../src/ui/art.rs) | Embeds ten texture inputs after the depth-separation follow-up, decodes once, reuses handles. | Named fields and `include_bytes!` paths remain hardcoded. Editing a route manifest does not yet swap textures. |
| [Route graph](../../assets/routes/map.json) | Separates places/connections/universes from asset-set identity. | Validates references to asset sets, not the production contents of their regional manifests. Planned paths may intentionally be missing. |
| [Curation packet helper](../../tools/loops/art_packet.py) | Copies originals, records hashes, creates contact sheets and all intended normal/mirrored pair joins. | Measures edge differences, not coherent geography or sustained movement. It neither edits images nor approves them. |
| [Cleanup helper](../../tools/loops/cleanup.py) | Dry-run by default; protects referenced/changed/pending art and retains rejection provenance. | Text-reference scanning is conservative, not a semantic dependency graph. It needs review before applying deletion. |
| Generation tool | Prompted generation and reference-image editing; accepts local references and a transparency option. | The exposed call has no explicit pixel selection/mask, exact coordinate transform, layer stack, seed or patch-only preservation contract. A carefully worded instruction cannot guarantee unchanged pixels elsewhere. |

The [production guide](SCENERY_ASSET_PRODUCTION.md) already describes much of the right target: separate layers, shared coordinates, exact prompts, wide coverage, exports and native review. The problem is enforcing and exercising that contract on real assets. Its suggested 8192-pixel masters also exceed the current runtime texture test's 2304 × 1536 bound: author wide source art, then plan bounded tiles and memory before integrating exports. Do not silently lift that bound or pretend a prompt guarantees source resolution.

## Choosing the operation

| Requested change | Proposed approach | Approval evidence |
| --- | --- | --- |
| Explore a station composition or broad landscape | Small bounded generation batch using a researched brief, shared palette and composition reference. | Compare complete studies; select before generating coordinated layers. |
| Repair one window, wheel contact, straight platform edge or sign | A local layer/selection edit in an editor; use exact transforms/vector guides where appropriate. Keep live lettering in the UI. | Compare the affected crop, silhouette/anchor positions and full scene; check the protected area stayed unchanged. |
| Replace a building or extend a landscape | Generate a referenced draft or patch, then place and integrate it in the layered master. | Inspect context overlap, new geometry, alpha, scale and neighboring panels. Do not replace the entire approved image by default. |
| Change daylight, weather or lamp glow | Use the existing runtime system and aligned masks where possible. | Check material boundaries and several lighting states. Repainting every time of day multiplies assets and bakes in conflicting light. |
| Change framing, parallax, layer depth or event duration | Edit placement/mechanics data. | Review movement and coverage without changing the source painting unnecessarily. |

For any generated repair, preserve the original and compare the result at full resolution. If the exposed tool cannot confine the change, treat the output as a candidate patch requiring compositing, or use manual editing. Do not promise that “change only this” is a technical lock. A future masked-generation adapter could improve control, but still needs outside-region and integration checks. No alternative generation service is selected here.

## Recommended small tool stack

**Evaluate Krita as the editable master.** Named groups, selections and masks fit painterly scenery and exact local corrections; `.kra` preserves its editing features. Wrap Around Mode provides a useful repeat preview. It cannot establish that two different geographical panels join correctly, so retain our pair sheets and moving scene checks. These are documented capabilities, not an integration tested in this project. [Layers and masks](https://docs.krita.org/en/user_manual/layers_and_masks.html), [KRA format](https://docs.krita.org/en/general_concepts/file_formats/file_kra.html), [wrap preview](https://docs.krita.org/en/reference_manual/main_menu/view_menu.html).

Krita includes layer/batch exporters and a Python API for automation. Start by testing a manual export of one small registered group, then assess a narrow exporter that preserves canvas size and offsets. Do not assume a plugin is a headless command-line service or that this session can operate its native UI. No Krita connector has been exercised here; autonomous local editing needs a tested adapter or a human handoff. [Exporter plugins](https://docs.krita.org/en/reference_manual/default_python_plugins.html), [scripting model](https://docs.krita.org/en/user_manual/python_scripting/introduction_to_python_scripting.html).

**Optionally evaluate PureRef for research/composition boards.** It has Linux downloads, saved boards, image links/embedding and limited command-line export. Use it to compare references and review a set, while retaining sources and owner decisions in repository records. It does not own registration, approval or runtime dependencies. Check the appropriate project licence before adopting it. [Download/licensing](https://www.pureref.com/download.php), [image storage](https://www.pureref.com/handbook/images/), [automation](https://www.pureref.com/handbook/automation/).

**Keep the repository manifests authoritative.** A catalogue can be a convenient view over them. Eagle currently offers Windows/macOS downloads, so I would not make it a required tool for this Linux workspace. There is no need to select a full digital asset manager before trying one end-to-end asset revision. [Eagle platforms](https://en.eagle.cool/download?os=macOS).

## A revision we can safely change later

For the next actual asset packet, propose a structure like this, adapting it to existing regional directories rather than moving all current art:

```text
regional assets.toml        stable asset IDs, placements and selected export revision
sources/<asset-id>/r001/    layered master and immutable generated inputs
exports/<asset-id>/r001/    colour + required aligned companion PNGs
reviews/<asset-id>/r001/    exact prompts, references, decisions, crops, moving evidence
```

The manifest should identify the source revision/hash, export paths/hashes, dimensions, colour/alpha convention, source-to-scene scale, untrimmed origin, rail/base anchors, mirror policy, companions and intended join family. Put route order/depth/speed in placements rather than encoding behavior in filenames. A review records `pending`, `revise`, `reject` or `accepted-study`; scene acceptance is a separate decision tied to the assembled revision. New exports invalidate old scene acceptance when relevant geometry or companions change. This is a proposed schema, not metadata already enforced by the loader.

Treat wheel/rod/glazing anchors and companion masks as one revisioned set. Swapping just the colour texture after changing a window or train silhouette can leave its animation and lighting registered to the old geometry. Preserve known-good exports for rollback, without duplicating mutable “final-final” files.

## Seams, mirroring and repetition

Author ordinary terrain as quiet compatible runs. Put memorable buildings and landmarks in finite placements so they cannot recur every loop. Explicitly declare which pieces may mirror; lettering, distinctive stations and asymmetric physical structures usually need authored reverse-facing arrangements. Matching first/last pixel colours is insufficient when a field boundary, horizon or railway slope changes direction across the join.

Review A→A, A→B, B→A and each allowed mirrored orientation, including several repeats and native motion. Check light/dark alpha composites, narrow/wide/tall crops, fixed rail contact and enough hidden land beneath every cutout. A five-minute distant view needs adequate source coverage at its intended depth and pace. A wide image or slow parallax alone does not prove its point of interest remains visible for that duration.

## Next practical decision

Finish the direct-route mechanics checkpoint, then prepare the missing Lille brief and a small destination composition packet for manual review. Before commissioning many more layers, trial one local repair and one neighboring-panel join through a layered master, export and native review. Measure how much unrelated artwork changes and whether anchors remain exact. That trial should decide whether a Krita exporter, a small manifest validator/catalogue, or a different editing tool provides the next useful improvement. A larger generator or manager should earn its place through that concrete failure, not become another prerequisite for making the trip work.

The subsequent [depth/lighting review](DEPTH_LIGHTING_REVIEW.md) compares the owner's Octopath Traveler and Spiritfarer references. The two depth exports are a limited working correction to a rejected scene; they still lack layered editable masters and owner acceptance. Their generation did not solve the precision-management gap identified here.
