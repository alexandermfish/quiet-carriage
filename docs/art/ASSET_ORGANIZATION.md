# Asset organisation · London and London country

4 December 2026. **London-first file relocation implemented.** [Package index](../../assets/art/README.md) · [Exact relocation record](../../assets/art/migrations/2026-12-04-london-layout/README.md). London itself is the setting; the separate fictional-place mapping was removed. The [dated review](../reviews/2026-12-04-asset-organisation.md) preserves the original findings. Cross-package catalogue consolidation, finished transition painting and weather-library integration remain future work; the existing [manifest contract](ASSET_MANIFEST.md) and [production guide](SCENERY_ASSET_PRODUCTION.md) still govern them.

## Organise by subject, then production stage

A person should be able to open London and find its candidates, the source of the current painting, the exact exports used in the app and their review. Avoid a growing global `drafts` folder divided by the task that happened to create each image.

Target convention below. London/country exports and the shared transition candidate now follow it; unmade production assets and the later weather/train/reference migration remain requirements, not files or approvals:

```text
assets/art/
  README.md                         # human entry point and current package links
  scenery/
    london/
      README.md                     # brief, current revision, known gaps
      candidates/
      production/
        source/
        exports/
        assets.toml                 # eventual canonical production/inventory record
      reviews/
    london-country/
      README.md
      candidates/
      production/
        source/
        exports/
        assets.toml
      reviews/
    transitions/
      london--london-country/
        README.md                   # both endpoints and shared passage plan
        candidates/
        production/
          source/
          exports/
          assets.toml
        reviews/
  weather/
    clouds/                         # shared across places
      candidates/
      production/
      reviews/
    precipitation/                  # rain/snow resources only when needed
    lightning/
  trains/                           # later migration, same package convention
  references/                       # later migration of art-owned style references
```

Create folders when they contain work; do not create hundreds of empty weather/region combinations. Keep city research, briefs and source citations under `docs/art/regions/`. Route sequencing stays with the route, not in image filenames. Existing owner references and exact historical prompts remain intact throughout migration.

`London country` means the London-adjacent countryside kit, initially using the researched Kent direction. It is **not a new station or playable route**. London is London, with no fictional alias or counterpart. Existing `london`, `lille`, `london-station` and `london-lille-country` map identities remain unchanged. Other approaches can later select different country kits without making a copy of London's station.

### Candidates: compare and curate

Use `candidates/<study>/batch-NNN/`, for example `london/candidates/station-exit/batch-001/`. A batch contains:

| Item | Purpose |
| --- | --- |
| `originals/` | Unchanged generated images or supplied source studies, with stable candidate IDs. |
| `PROMPTS.md`, generation records | Exact submitted prompts, references, tool and output provenance. Separate unsubmitted plans from completed calls. |
| `batch.json` | Candidate identities/hashes, decisions and references to evidence; extend the current batch format rather than invent a competing tracker. |
| `review/` | Contact sheets, light/dark alpha composites, scale studies and written findings. These are derivatives, not candidate originals. |
| `source/`, `exports/` when needed | Editable composition blockout and its reproducible diagnostic exports. Their location inside `candidates` keeps their study status explicit. |

Keep rejected, superseded and selected candidates traceable inside their batch. Record the verdict and reason instead of copying them into `good`, `best`, `final` and `old` folders. Mixed cloud batches stay together under `weather/clouds/candidates/weather-range/`; tag each candidate with its family rather than splitting a historical batch or duplicating it across families.

### Production: editable source and runtime exports

Use `production/source/<scene-or-family>/rNNN/` for the registered editable master, provenance and export settings. Use `production/exports/<scene-or-family>/rNNN/` for the exact colour PNGs and necessary aligned masks. For example:

```text
scenery/london/production/source/station/r001/...
scenery/london/production/exports/station/r001/london-station-backdrop.png
scenery/london/production/exports/town/r001/london-exit-city.png
scenery/london-country/production/exports/downland-prototype/r001/downland-fields.png
scenery/transitions/london--london-country/production/source/outskirts/r001/...
scenery/transitions/london--london-country/production/exports/outskirts/r001/...
```

An export is an app-consumable file, not a claim of owner approval. Retain the contract's `planned`, `draft`, `ready` states and exact revision/hash review. Current usable images move as **drafts**. A flattened source image is recorded honestly as flattened; putting it under `source` does not make it a layered painting. A selected candidate can become source material while retaining its original candidate ID/hash. It does not become `ready` merely by selection or copying.

Keep source edits and their exports in matching revisions. Avoid overwriting a reviewed revision. The manifest selects the current revision; no duplicated `latest/` export. Place durable acceptance records under `reviews/<scene>/rNNN/`, referencing hashes and native captures. Bulky capture runs stay in the existing `test-results` convention, with durable findings in the repository review. Generated contact sheets never enter runtime bindings.

## London → outskirts → London country

Treat the boundary as a small authored place with two known neighbours. Compose it with those neighbours before splitting it into export panels.

| Package | Owns | First production need |
| --- | --- | --- |
| `scenery/london` | Platform, shed, roof extension, railway throat, brick town and their attached details. | Preserve current registration; identify source versus derived bay/track/platform exports. |
| `scenery/transitions/london--london-country` | The finite outskirts passage: thinning brick backs, lower buildings, trees, a finished wall end, earth/hedge and the urban-to-country track support join. | One registered editable composition covering **both** joins. The existing `london-outskirts-connector` requirement belongs here. |
| `scenery/london-country` | Quiet open ground, distant land, compatible field/hedge variations and ordinary verge. | Retain current Downland as a labelled stand-in; develop genuinely compatible Kent-based scenery after the joined passage works. |
| London–Lille connection | Ordering, distances, crossings and route-specific one-off placements. | Reference the kits; retain ownership of the Channel crossing and shared country track asset until an explicit catalogue migration. |

The transition source may contain several depth planes and export tiles. It is not necessarily one large PNG. Give each exported component one canonical identity and reference it from both compositions; never keep separate London and country copies of the same seam. A new component ID must not silently replace existing inventory IDs.

The first sequence is: **shed exit → brick town → thinning outskirts → completed wall/earth/hedge join → open fields**. This is the existing compressed surface continuity study, not a surveyed itinerary or a rewrite of the researched London route's tunnel order. Its master fixes railhead, ground support, horizon bands, object anchors, lighting direction and camera scale. Pieces in physical contact share a compatible transform. Parallax must not pull a wall off its ground or open a gap between banks.

Record each transition's endpoints, participating asset IDs, world placements, rail/ground anchors, useful underlap and entry/exit order. This is proposed composition metadata, **not additional supported version-1 manifest fields**. Share geometry in reverse where valid, and review the incoming composition separately; do not mirror painted architecture or lighting. The route currently provides no playable reverse London–Lille link, so reverse movement remains a separate preview requirement.

Review four or five joined key views with the actual train and UI before detailed art: shed exit, town, the worst mixed city/country view, wall termination and open fields. Then run them in the moving native scene. Keep the boundary visible in review; hiding it behind the train is not sufficient. Landscape joins use complete painted contours and real overlap, not a crossfade. Reuse the same transition pattern for future city/country pairs only after this first pair works.

## First migration map

London, Downland and departure-study rows below are implemented. The [machine relocation record](../../assets/art/migrations/2026-12-04-london-layout/relocations.json) contains exact old/new paths and hashes. Artwork bytes and stable identities were retained; repainting is a later change.

| Current location | Proposed destination / treatment |
| --- | --- |
| Root `london-station-backdrop.png`, `london-shed-bays.png`, `london-station-track.png`, `london-near-platform.png`, `london-platform-bays.png` | `scenery/london/production/exports/station/r001/`, preserving basenames and draft status. |
| Root `london-exit-city.png` | `scenery/london/production/exports/town/r001/`; retain the current boundary defect in its review. |
| `drafts/london-station/` sources and prompts | `scenery/london/production/source/legacy-r001/`; preserve original filenames and exact prompt record. Record which derivatives came from each source. |
| `drafts/london-departure/` | `scenery/transitions/london--london-country/candidates/departure-composition/batch-001/`, retaining the blockout source, exports, earlier revision and repair proof together. This is not production painting. |
| `drafts/downland-depth/r001/` | PNGs to `scenery/london-country/production/exports/downland-prototype/r001/`; exact prompts to its matching source record. Preserve `downland-far` / `downland-fields` identities and explicitly label the kit as a generic stand-in, not approved Kent artwork. |
| `drafts/daytime-routes/grassy-track-bed.png` | Initially `scenery/london-country/production/exports/downland-prototype/r001/`. Do not silently equate this prototype with the planned connection-owned `london-lille-country-track-bed` ID. Extract a shared railway package only when another kit needs the same export. |
| `drafts/curation/clouds/batch-001` and `batch-002` | Later: `weather/clouds/candidates/weather-range/`, preserving whole batches; original images and diagnostic derivatives get distinct subfolders with a relocation map. No weather production export yet. |
| Reservoir/Downland style studies, root train and older sources | Later, separate reference/train migration. Keep current authoritative reference paths in the London-first pass. |

The terrain-edge study stays in its present location until its owner kit is resolved. Do not file it as finished London country merely because it depicts grass. Historical prompts that mention old paths remain the submitted text; navigation and reproducible helper paths can be updated separately.

## One catalogue, staged migration

The target is one canonical `production/assets.toml` per package, with stable asset IDs, source provenance, export revision/hash, registration and review. Folder names aid browsing; manifests define runtime use. No directory glob should load every PNG in a package. Planning-only records may coexist with exports using the existing `planned` state.

Today London's regional manifest is a legacy inventory, the connection owns planned Kent IDs, and only the Downland manifest has native far/middle bindings. There is **no cross-package composition loader**. Do not create duplicate inventories under the new tree and assume those references work.

1. **Relocate files first — implemented.** London exports/source and the transition candidate moved into their packages, with updated Rust embeds, capture/export helpers, tests, CI and navigation. London's regional inventory remains authoritative in its original location. The standalone Downland manifest moved to `assets/art/scenery/london-country/production/assets.toml` with the same schema, owner and IDs; this does not require cross-package references. Planned Kent/connection ownership and route IDs are unchanged. The relocation record preserves provenance and no draft was promoted.
2. **Then consolidate the catalogue.** Define and validate cross-package references and composition ownership before transferring `kent-chalk-far`, `kent-fields-middle-a/b` or other existing IDs. Move the authoritative manifests to their package once all consumers can resolve them; remove the old authority, leaving documentation links. Split legacy multi-PNG London records into distinct export IDs with a documented mapping, retaining their meaningful group identities. Update the route asset-set manifest paths without changing place/link identity. The London–Lille inventory becomes a consumer of the country kit, while its crossings remain connection-owned.
3. **Prove the joined scene.** Use the existing blockout to review geometry, then prove an editable painterly master and one local repair. Produce the finite connector before expanding country variation or resuming broad generation.

The implemented path change covers `src/ui/art.rs`, binding/study fixtures, `tools/assets/departure/`, `tools/testing/capture.py`, CI, future loop-plan context and current documentation. Historical run ledgers stay unchanged. Cleanup still only recognises `assets/art/drafts/curation`; the relocated transition study has no cleanup-eligible rejection batch. Before later candidate cleanup support, add explicitly recognised roots with boundary tests. Never broaden deletion to production sources, exports or references.

Quality contracts and captured manifests are hash-pinned evidence. Preserve old versions and recorded verdicts; create a new contract version for relocated references rather than rewriting a pinned baseline. Preserve exact generation payloads even when they contain historical paths. The relocation map explains those paths without inventing new provenance.

Verify a file-only migration with affected manifests, image hashes, relevant asset/tool tests, Rust tests/build and native captures against the same distance, seed, lighting and actual crop. Check both manifest loading and the embedded fallback. Directory changes should produce no visual difference. They do not pass an existing failed art gate.

## Weather fits the same structure

First compiled implementation: [shared cloud package](../../assets/art/weather/clouds/README.md).
Three candidate originals remain in their historical batch; byte-identical
draft exports now live under `assets/art/weather/clouds/production/` with
explicit provenance and a separate placement layout. This is an additive
binding, not the planned whole-batch migration or full weather catalogue.

Day and night are the primary requested lighting range. Keep weather shared across London, the transition and country: the sky and cloud instances continue through the boundary instead of restarting at a package change. The city profile selects suitable conditions/family mixes; it does not contain duplicate cloud images.

The deepest backdrop may contain painted distant clouds; additional medium-far, mid and close cloud planes provide independent parallax. See the [cloud depth stack](CLOUD_LIBRARY_PROPOSAL.md#depth-stack). Keep depth role distinct from small/medium/large silhouette variants and from atmospheric wind drift.

Use family and silhouette identity within cloud production, for example `production/exports/cirrus/wisp-a/r001/{small,medium,large}/`. Small/medium/large are related authored forms with common registration, not three arbitrary resizes or unrelated pictures. Keep projected scale, silhouette variation and growth state separate in metadata. Record family, coverage role, depth, lighting capability and permitted crops. Exceptional shelf/anvil/luminous compositions receive an explicit rare-composition role; no occurrence rate is agreed.

Keep day/twilight/night comparison images in `review/`. Prove lighting on one family before choosing aligned light/shadow masks versus registered lighting variants. Do not multiply every size × weather × city × hour into its own generated bitmap. The current cloud candidates have baked daylight and no demonstrated day/night production masks; positive feedback on `03-fair-tower` is a composition benchmark, not scene acceptance.

Future Rust responsibilities should remain small and separate: provider/location sampling → weather state → stable family selection and cloud evolution → cloud rendering and bounded precipitation/lightning effects. Load only the active assets and immediate transition variants. Use weather-driven motion independent of train/focus time; keep instances stable through resizing and ordinary updates. Smooth cloud growth can blend aligned related forms, unlike terrain joins. Rain, snow and finite lightning events need their own simulation time and explicit pause/reduced-motion behaviour. These are implementation requirements to revisit after the folder migration and London passage; no weather engine or particle system is added by this plan.

## Completion criteria for the first slice

- Opening London or London country shows candidates, source, exports, current status and missing work without searching a global draft pile.
- Every active image has one canonical export, known provenance and a resolvable binding; existing hashes/IDs/reviews survive relocation.
- The shared transition owns a complete physical passage and both endpoint checks. London country remains visibly labelled a prototype until replaced and reviewed.
- Day, twilight and night are checked in the same passage with the actual train/UI. Native crops, reverse preview, slow motion, repeated fields and performance that cannot be exercised are recorded as `NOT_TESTED`.
- Owner scene review remains distinct from technical validation. A better folder tree does not approve current art or complete the missing connector.
