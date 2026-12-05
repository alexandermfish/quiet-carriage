# Lille ENTRY and EXIT production brief

4 December 2026. **Phase: research and layout brief only; zero generation calls. Awaiting owner review.** No files in this inventory are production exports. Lille is the actual city; this document does not add its destination scene to the game.

Use the [factual city profile](city.toml), [planned asset inventory](assets.toml), [production guide](../../SCENERY_ASSET_PRODUCTION.md) and [manifest contract](../../ASSET_MANIFEST.md). Reuse the official slate mechanical train and Reservoir Branch painting. The [rolling meadow reference](../../references/README.md) informs depth and passage, not vehicle design or Lille's actual terrain. Place ID `lille` already exists in the playable map; retain that ID and name and resolve its regional profile directly. There is no separate fictional-place assignment.

## Source-backed direction

| Reference | Concrete contribution | Limit |
| --- | --- | --- |
| [City museum: the two stations](https://mhc.lille.fr/45-minutes-chrono-les-deux-gares) | Lille-Europe's glass, concrete and wave roof distinguish it from the older Lille-Flandres. | Do not substitute a grand stone terminal for the international station. |
| [Municipal Euralille booklet, PDF page 12](https://mhc.lille.fr/download/file/2315?key=ZYVHd%2FppR2dwTClOsaLXLQ%3D%3D#page=12) | Inspected photograph: one coherent undulating roof edge, long ribs and restrained glazing divisions; nearby tower massing. | Exterior viewpoint, not a measured platform elevation. |
| [SNCF station plan, June 2012](https://www.garesetconnexions.sncf/sites/default/files/migrate/station/plan-de-la-gare_0.pdf) | Inspected plan: longitudinal halls, labelled tracks and access on both sides; park/city context. | Historical wayfinding diagram, not current operating data or exact structure. |
| [SNCF Réseau LGV Nord](https://www.sncf-reseau.com/fr/projets/hauts-de-france/renouvellement-lgv-nord) | Grounds the Channel–Lille connection in the high-speed corridor. | Do not infer every local canal, suburb or sightline from a network connection. |
| [Metropolitan landscape diagnostic, printed pp. 91, 95](https://documents-plu2.lillemetropole.fr/PLU2_en_vigueur/1_RAPPORT_DE_PRESENTATION/Livre_2_ContexteTerritorial/LIVRE_II_PARTIE_1_DIAGNOSTIC_TERRITORIAL.pdf#page=95) | Low relief, cultivated expanses, sparse hedges/groves and red-brick building character. | Regional vocabulary; not a precise sequence of trackside views. Text extraction was accessible; local PDF download returned HTTP 403. |
| [Metropolitan environmental study](https://www.lillemetropole.fr/sites/plu/files/2018-10/LIVRE-II_PARTIE-2_ETAT-INITIAL-ENVIRONNEMENT.pdf#page=25) | Lowland water network and vegetation bands explain damp pockets. | Water is contextual; no unverified canal at the platform. |

All accessed 4 December 2026. Exact source URLs and factual notes remain in `city.toml`. Real station/platform allocation, timetable and current construction details are outside this production brief. Architecture and weather remain separate: a proposed Lille/Europe-Paris weather profile is **not implemented**; this task does not switch the current provider.

## STATION

Reference **Lille-Europe**, a through-station in the LGV corridor. Keep a strong horizontal wave roof and glazed wall against quiet modern urban masses. Its identity must remain legible beside the game's modern-steam train without copying a branded Eurostar vehicle, logo or station graphic. Railway structures use the train's crisp graphite edges; landscapes use Reservoir Branch's broad paint planes. Bright daytime first, then a separate blue-hour check. Avoid dense window noise and incidental microdetail.

Proposed game composition, **not a surveyed view or approved fiction**: one readable platform berth, a simplified long roof rhythm, a modest modern skyline behind it and a few brick approach groups. Compress route distances and the number of visible structural bays; keep blank sign faces for native lettering. No fictional place rename, unusual event, monumental extra tower or fantasy architecture is selected here. These changes need owner review before production.

The berth must have an actual platform beside the coach doors, coping above the railhead and continuous support down to the frame bottom. Roof columns meet the platform behind or in front of the train according to their physical side. Do not put all columns in one rear painting if some must cross in front. Every column, its attached canopy, near platform, lamps and shadows share the same local travel transform. A slower skyline can sit behind them, with its ground hidden by the closer built support; it cannot be painted as touching the station and then drift away.

### Rail-relative blockout for owner review

Coordinates below are **proposed logical scene coordinates**, not current loaded placements. Set railhead `y = 0`; screen rail height and train scale remain the shared camera contract. Trial the owner's smaller train/rail framing before locking any export. The common reference crop is 1120 × 720 with the rail near `0.80 × height`; verify all supported crops rather than baking that crop into a painting.

| Element | Proposed registration and extent | Movement/continuity |
| --- | --- | --- |
| Rail and supporting bed | Railhead at y=0; support continues below it to the tallest crop bottom. Shared country sleeper/rail scale. | Continuous local ground transform; never slide independently of a contacting platform. |
| Quiet far land | Approximately y=-500 to +160; shallow contours, opaque underlap below silhouette. | Slow independent drift. Exclude roof, tower and other unique landmarks from any loop. |
| Three middle pieces | Each roughly 800–1400 logical px wide, y=-360 to +180; different broad field/hedge silhouettes. | Explicit ordered placements at one middle transform; overlap opaque land at edges. Never crossfade or mirror them. |
| Finite town group | Approximately y=-420 to +100; brick backs and a quiet modern mass. | One passage, with masked/occluded base behind railway support. No floating buildings or accidental wrapping. |
| Station structure | Blockout spans local x=-1800 to +1800; rear roof/wall from about y=-430 to +80. | Finite, split into registered consecutive tiles; all structural attachments use the local ground transform. |
| Near platform | Platform top initially y=-22, with train door clearance reviewed; extend support to crop bottom. | Near coping/columns draw after the train; front edge does not cut through doors. Height is a blockout trial, not an exported anchor. |
| Berth | Fix a station-local stopping marker against the coach door anchor after shared framing is settled. | Record exact train/door/rail anchors in the selected layout; no guessed mapping from a real platform number. |

Do not assign final image dimensions, hashes, approved revisions or `ready` state until actual exports exist. Keep source/master origins separate from camera/world positions. At production, record measured source scale and `top_relative_to_rail` on each export. A background scale change must never alter vehicle proportions or the focus deadline.

## ENTRY, EXIT and shared ownership

For London → Lille, **ENTRY** is interlude countryside → Lille outskirts → finite town glimpse → supported platform/roof → stopped berth. An identifying roof should read before arrival completes. Any final approach timing must fit the chosen focus duration and yield to the authoritative arrival deadline; no new timetable is specified here.

**EXIT** is the design return sequence from berth → platform end → town → outskirts → connection country. This prepares reusable art ownership; it does not add a playable reverse link. The current production graph still contains London → Lille only. Reverse travel needs a later explicit route decision and direction-specific placement. Do not flip the station, signage, water or an asymmetric roof to fake that view.

| Group | ENTRY visibility | EXIT visibility | Shared/directional treatment |
| --- | --- | --- | --- |
| Runtime sky/weather/train/UI | Throughout | Throughout | Existing shared systems; cloud replacement is a separate owner-reviewed task. |
| `outskirts` | Before town; quiet far support can remain visible behind town | After town | Three planned middle silhouettes share a deliberate join family; far support hides openings. |
| `approach` | One town passage before platform | One town passage after platform | Same stable IDs; placements/travel order are directional. Do not loop skyline landmarks. |
| `station` | Reveals berth and stops | Berth then clears | Rear/near roof split, supported bed/platform and attached detail/emission. Near canopy order depends on the selected side. |
| Connection country track | Leads into `lille-open-track-join` | Resumes after join | Owned by the London–Lille interlude; do not duplicate its identity in this city packet. City join and platform bed must match its physical rail/sleeper scale. |

The local manifest lists all city-owned IDs once. The interlude retains its own country track. Resolve the shared-role handoff during composition integration rather than copying an unresolved external ID into a group. The current runtime only binds downland far/middle loops; it cannot exercise this planned city layout yet.

## Layer-by-layer production directives

| Assets | Direction and physical requirements |
| --- | --- |
| `lille-outskirts-far` | Quiet low land and sparse trees, broad cool/green masses, transparent sky and solid supporting land. Research rules out importing steep Kent-style ridges wholesale. Author compatible quiet end zones; no tower in the repeat. |
| `lille-fields-middle-a/b/c` | Three visibly different, compatible compositions: broad cultivated plane, broken hedge/grove grouping, and settlement-edge field. Natural silhouettes overlap over far support. Shared rail-relative master, palette, horizon and overlap coordinates; no same PNG shifted repeatedly and no opacity dissolve. |
| `lille-town-middle` | Finite brick approach and restrained modern skyline. One point of interest, few readable window groups. Entire base has land/support; buildings behind the station do not move as attached parts. |
| `lille-station-rear` | Measured wave-roof blockout, concrete structure and large glazing planes. Deliberate bay spacing; continuous supports; sky openings and clean alpha. Keep train clearance readable. |
| `lille-station-roof-near` | Only near-side fascia/columns required by the chosen station view. Same master, geometry and travel as the rear structure; not a second invented roof or arbitrary foreground decoration. |
| `lille-open-track-join`, `lille-platform-bed` | Rail, sleepers and support share measured guide rows. Join country to platform by authored matching geometry, not grass abruptly pasted over concrete. Final rail scale follows the smaller shared camera trial. |
| `lille-near-platform` | Finite coping and platform edge in front of the train, grounded to the bed. Preserve access/door relationship and support to crop bottom. |
| `lille-station-detail` and emission | Blank sign faces, a small set of attached lamp/window accents. Emission is a separate registered channel with identical dimensions/origin/revision to its colour asset; runtime supplies lettering. |

### Masters, exports and editability

Begin with one labelled full-scene blockout, not twelve unrelated image generations. Keep far/middle/structure/near-platform/detail/masks in separate editable layers, with rail and support guides locked. Retain untouched generated originals and exact submitted prompts if production is later authorized. Current image tools cannot promise pixel-exact local edits; an approved roof or platform should be repaired in an editable master, or handed off with named protected geometry, rather than repeatedly regenerated.

Start wide depth masters at the production guide's 8192 × 3072 source target at 2 source px per logical px. Export measured tiles no larger than 2304 × 1536. A typical 2048-source-px tile maps to 1024 logical px at source_scale=0.5; **do not** squash the full master into one runtime texture. Split long station runs into adjoining registered tiles. Exclude neighbour padding from placed rectangles. Preserve straight-alpha sRGB RGBA8; test on light/dark backgrounds. Register masks exactly.

Layering needs real coverage: author 10–15% physical overlap on the master as a starting trial, then place over opaque supporting land. Runtime `edge_overlap_fraction` remains zero; it is not the authored world overlap distance. Draw near pieces over farther pieces, never interpolate two entire paintings. Paint over any mismatched landform at the master before export. A shared hedge, road or bank must join spatially and move at one transform where it touches.

For every depth, compute required logical coverage as **widest crop + absolute travel displacement over the intended passage + both margins**. Then multiply by source density and tile it. Do not assume that slow parallax alone prevents a finite plate running out. No optional five-minute sighting is commissioned here; a later 300-second scenic task must demonstrate that full span separately. Station/city framing is an arrival requirement, not a promise of a five-minute station event.

### Future prompt scaffold, not submitted

After owner layout selection, name one export, its source/master bounds, exact rail/overlap guides, depth, protected geometry and both neighbouring IDs. Supply only that layer's relevant sourced keywords, the official references and the selected blockout. Ask for broad painterly land or crisp structural planes as appropriate, clean alpha above silhouettes, opaque support below and no lettering. State the fixed guide geometry explicitly. Save the exact final prompt and actual output measurements; prose instructions alone do not establish registration or editable layers. A later task must name its own bounded outputs/call allowance.

## Full-scene acceptance and owner choices

Before production, owner review needs three concrete choices: **(1)** keep/revise the contemporary wave-roof identity and restrained urban approach, **(2)** accept/revise the compressed side-on platform composition rather than a surveyed real-station reconstruction, and **(3)** approve a blockout with the smaller common train/rail framing and chosen near/far platform side. None is accepted by this brief.

After exports, inspect each layer's actual dimensions, alpha, native-scale clarity, registration and provenance, then assemble the complete place and review both travel directions. Check:

1. At 1120 × 720, 760 × 600, 2560 × 1440 and a tall crop (e.g. 931 × 987), the same feature retains its logical scale; rail contact, forward space and support hold. Tall coverage must not stretch railway geometry.
2. Platform, doors, roof supports, near canopy, lamps and emission form one physically plausible berth. Check all attachments while moving, not only in a still. Grounded objects do not shear through parallax.
3. Every A→B, B→C, C→A planned ordinary-terrain join has coherent land, no holes, alpha fringes, mirrored cusps or dissolved double forms. Repeat quiet stretches several times and assess whether the three compositions actually reduce repetition.
4. Town/roof/unique skyline passes once; it never wraps into a loop. Inspect first and last frames plus ordinary country on both sides. Direction changes use authored placement, not reflected labels or architecture.
5. Pause at a join, resize, switch diagnostic pace and resume. Landscape remains in place; scenic braking and wheels/rail agree; focus timing remains independent. Reaching the focus deadline while stopped must still arrive.
6. Inspect clear noon, blue hour, night, rain and snow if the renderer supports them. Record unavailable presets. Keep roof silhouette, mechanism and UI readable, with light local to its sources.
7. Record renderer/source/asset hashes, crop, travel span, normal-speed duration and actual performance. A contact sheet, accelerated scrub or technical validator cannot approve geography, five-minute motion or owner taste.

Current checks: source plan and municipal roof photograph inspected; all scene/export/moving/native acceptance is **NOT_TESTED** because no Lille assets exist or are loaded, and the owner requested the game closed. The brief is ready for owner review only. No artwork, precise-edit tool, new station, reverse route, random event, progression, persistence or roadmap implementation is claimed.
