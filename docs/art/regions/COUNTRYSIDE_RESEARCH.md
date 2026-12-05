# Research-led countryside briefs

4 December 2026. Owner direction: ordinary countryside outside a city should be researched and drafted autonomously, with subtle differences that make travel interesting. Distinctive geography such as Lake Como needs deliberate composition. This is a production method, not new route approval, an asset generator or accepted artwork.

## Use landscape-character guides

Search for the real **landscape area and rail corridor**, not just the nearest city. Natural England's National Character Area profiles describe areas defined by landscape rather than administrative boundaries; the government links the current interactive profiles and their older evidence records. They are a useful source of visual vocabulary and maps. [DEFRA guide](https://www.gov.uk/guidance/national-character-area-profiles-information-for-local-decision-making).

The government's Landscape Character Assessment guidance describes mapping and explaining the combinations that distinguish places. Use that principle to extract coherent sets of features, rather than making every export contain a famous building. This is our application of the guidance to game production, not a claim that it prescribes game art. [Landscape-character guidance](https://www.gov.uk/guidance/landscape-and-seascape-character-assessments).

For France, search the regional DREAL landscape atlas, metropolitan/local planning landscape studies and CAUE design guidance. Retrieve the actual relevant section before treating a search result as evidence. Elsewhere use the equivalent public landscape assessment, park-management/municipal design guide or regional environmental atlas. Use the infrastructure owner's map to constrain the rail corridor; a tourism image alone cannot establish a view from the train. For this first trip, Network Rail identifies its high-speed operation between St Pancras and Folkestone; this provides corridor context, not a complete sequence of visible scenery. [Network Rail Kent](https://www.networkrail.co.uk/our-work/our-routes/kent/).

## Minimum research packet

A bounded pass produces one normal regional brief without waiting for the owner to name ordinary trees or roof materials. Resolve the real city profile and the actual route connection first; no fictional counterpart is required. Save retrieved source URLs, access date, relevant page/section, applicability and uncertainty with the regional profile. Inspect primary reference photographs when writing a generation brief; record inspected images separately from text-only sources. Sources establish regional traits; regional photographs remain references, not reusable game assets.

| Evidence field | What to extract | Turn it into |
| --- | --- | --- |
| Landform | Relief, slope direction, horizon shape, cuttings, wet/low ground | Far silhouettes and the middle ground's broad supporting planes |
| Field pattern | Enclosure/open fields, parcel shape, pasture/crop balance, boundary types | A few different field widths, hedge runs and quiet gaps |
| Vegetation | Broad canopy/hedge character and supported species | Compatible groves, isolated trees, hedges and seam-cover families |
| Water | Drainage, streams, canals or lake banks and their physical support | Authored placement and connected banks; no decorative floating water |
| Settlement/material | Dispersed/grouped buildings, roof shapes, local wall/roof materials | Restrained farm/house clusters with different silhouettes |
| Rail relationship | Line location, approach direction, side, embankment/cutting, platform handoff | A credible side-on view and shared rail-relative registration |
| Exclusions | Features from a different subregion, season or unsurveyed sightline | Explicit negative prompt and scene-rejection checks |

When a source is broad, stay broad. Do not invent species, crop calendars or exact trackside building positions. Record an authored compressed view as fiction/composition, not a surveyed rail panorama. Weather selection is separate from geography and cannot introduce incompatible vegetation or relocate a landmark.

## Starting examples for the direct trip

**London's Kent/downland corridor:** Natural England describes the North Downs as chalk ridges, dry valleys and wooded field boundaries; its historical profile identifies compact villages, scattered farms and flint/brick/timber detailing. Use these as candidate cues only where the chosen corridor section supports them. This does not mean every direction outside London has downland or that the train continuously sees a dramatic scarp. [Current North Downs characteristics](https://nationalcharacterareas.co.uk/north-downs/key-characteristics/), [Natural England NE431](https://publications.naturalengland.org.uk/publication/7036466).

**Lille's wider rural region:** DREAL's Lys-plain countryside guide describes low agricultural land, medium parcels, drainage ditches, scattered farms, red brick, and modest boundary features such as reed margins, isolated hedges and willow/poplar lines. These support subtle lowland differences from the English kit. The Lys plain is a particular landscape area; **do not assert it is the exact LGV approach to Lille** without corridor evidence. Use the existing Lille profile and metropolitan studies to select the correct local character. [DREAL: Paysages de campagne](https://www.hauts-de-france.developpement-durable.gouv.fr/paysages-de-campagne-a5554.html), [existing Lille profile](lille/city.toml).

**Lake Como, exceptional example only:** the local destination organization identifies a surrounding Prealpine mountain landscape with distinct valleys and villages. That suggests a deliberate lake/mountain composition rather than substituting a generic field kit. Shore, rail side, tunnels, banks and landmark positions still need their own sources and layout. No Como route or profile has been created here. [Local mountain guide](https://www.lakecomo.is/en/destination/lake-como-mountains/).

## From facts to a coherent asset kit

Create a small regional vocabulary, then separate **geographical anchors**, **quiet supporting plates** and **generic compatible dressing**. Fixed landmarks belong to an exact place or connection interval. Randomness may change when a location-bound occurrence appears; it cannot move its geography. Generic bushes or ordinary houses can vary within their supported region and ground plane.

Specify a common rail baseline, scale, light/palette, horizon band, land support and foreground/middle/far separation before generating. Far silhouettes should linger; broad middle forms should roll; close detail supplies rush sparingly. Do not introduce density everywhere merely to hide a join. Each overlapping plate needs complete, irregular painted side silhouettes and transparent margins/underlap; an opaque rectangular crop is a failed export. Grounded covers can conceal selected joins, but must share the join's displacement and ground contact. No dissolve or reflected landmark is a fallback.

Use the official Reservoir Branch image for painterly grouping and the official slate mechanical train for scale/line hierarchy. Research should change the region's contours, boundaries, materials and settlement rhythm while keeping the art treatment coherent. It should not change each export into a different illustration style.

A reusable prompt contract:

```text
Asset ID / source revision / layer:
Real place + verified landscape area + connection/direction:
Sourced regional cues (3–6, each with source ID):
Authored composition, separate from those facts:
Camera scale, rail baseline and ground-contact row:
Far / middle / near placement and compatible neighbours:
Complete side silhouettes, transparent margins and geometric underlap:
Allowed subtle variations; fixed landmarks and forbidden substitutions:
Shared bright daytime palette and deliberate broad painted shapes:
No train, sky or buildings baked into another depth unless explicitly scoped:
Acceptance: isolated alpha edges, paired overlap, native scene, passage/crops:
```

Keep image identity, file revisions, hashes, registration and review in the existing regional `assets.toml`, not a second catalogue. Record exact prompts and untouched originals. Generated edits can change supposedly preserved areas; compare the interior and report the difference rather than trusting the wording of the prompt.

## Thirty-minute variation and review

Plan a deterministic arrangement once for a visit. Vary compatible plate sequences, long quiet gaps, grove shapes, field proportions and sparse clusters. Track conspicuous motifs and repeated combinations across the full composition, not just unique filenames or hash-generated offsets. Never fill every seam with the same house. A small pool can produce many numerical arrangements while remaining visibly repetitive.

There is no evidence yet for a sufficient asset count. Start with a compact coordinated kit, review it together, then add variants only where repetition is actually visible. Keep a motif/placement log and review thirty normal-paced minutes at the reference crop, including a wrap, pause/resume and neighbouring regions where implemented. Also check small/wide/tall crops. Record repeated recognisable silhouettes and exact layouts, exposed cuts, lost ground support and incompatible joins. Accelerated geometry sampling or a contact sheet cannot pass this visual gate.

Ordinary sourced facts and a neutral countryside brief can proceed without owner direction at each step. Ask for deliberate input when a distinctive vista, deliberate departure from the real setting or unresolved choice materially affects the scene. **Final artwork selection and assembled-scene acceptance remain manual.** This changes where direction is needed, not who approves the art. Keep ordinary work moving around those specific waits.

## Evidence and limits

Retrieved primary text on 4 December 2026: DEFRA/Natural England guidance and profiles, Network Rail Kent, DREAL Lys-plain countryside and the Lake Como local guide above. DREAL's separate metropolitan overview and regional overview appeared in search but full retrieval failed; they were not used as verified factual support. No reference photographs from these newly found guides were inspected, no images copied/generated, no city map/topology changed, and no regional artwork accepted. The existing source photographs previously inspected for Lille remain separately recorded in its brief.

Behavior contract for the development loop: a city-countryside request resolves its map/corridor, gathers a bounded primary-source packet, writes a neutral sourced profile/brief, then prepares coordinated drafts for manual art review. It preserves stable asset IDs, fixed event geography, independent focus clocks and the owner's quiet/passive direction. Evaluate this method by source traceability, distinguishable but coherent regional cues and the native repetition/join checks above. It makes no claim about improved concentration; participant research remains separate.
