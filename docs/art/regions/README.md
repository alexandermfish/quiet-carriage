# Regional scenery profiles

The [asset organisation](../ASSET_ORGANIZATION.md) now separates London, London-country and the shared transition. These are art ownership units, not new route stops. London's files moved while its regional inventory below remains authoritative. The Downland production manifest now lives in the country package; no cross-package catalogue has been activated.

Give each real city its own folder. Use `city.toml` for regional keywords and sources, and `ASSET_GENERATION.md` for layer instructions, the route handoff and full-scene checks. Use the actual city name and the [route map](../../../assets/routes/map.json) directly. Start with London itself; no fictional-place mapping is required.

For ordinary city-adjacent countryside, use the [research-led countryside guide](COUNTRYSIDE_RESEARCH.md) to find landscape-character assessments and regional design sources, then proceed with a neutral brief without requiring owner direction for every ordinary detail. Distinctive settings need deliberate composition; final artwork and assembled-scene approval remain manual.

Keep the profile factual. Record camera compression, side-on framing and simplified bay counts as composition choices in the brief. Later strangeness can be authored separately; it is not a required city override.

## City asset workflow

Use this procedure for a city asset request before generating artwork. It is the detailed workflow linked from root `AGENTS.md`.

1. Resolve the named city directly against the [route map](../../../assets/routes/map.json) and profiles below. Start with London itself; do not create fictional aliases or counterpart mappings. Research the city and relevant rail approaches using primary sources. Capture terrain, water, vegetation, architecture and station details as specific, sourced keywords.
2. Reuse established real place IDs and names. An art request does not add a playable stop. Record camera compression and composition choices in the regional brief; later strangeness is separate story direction, not a required fictional-city layer.
3. Create or update `<real-city-id>/city.toml` here with facts, keyword groups and sources, and `<real-city-id>/ASSET_GENERATION.md` with layer-by-layer directives, physical layout, both travel directions and full-scene acceptance checks. Link both in this index and verify the existing route profile references resolve.
4. Generate from the brief. Record stable asset IDs and scene groups in `assets.toml` beside it. List city-specific EXIT and ENTRY layers and their shared assets; connection requests use a sparse INTERLUDE inventory under `interludes/`. Save exact prompts and sources with drafts. Inspect individual exports, then the moving native scene using the [full-scene checks](../SCENERY_ASSET_PRODUCTION.md#review-in-the-native-scene). Record any checks the preview cannot exercise.

## City profiles

| Real city | Profile | Generation brief | Asset map |
| --- | --- | --- | --- |
| London | [city.toml](london/city.toml) | [Asset generation](london/ASSET_GENERATION.md) | [assets.toml](london/assets.toml) |
| Lille | [city.toml](lille/city.toml) | [ENTRY/EXIT production brief](lille/ASSET_GENERATION.md) | [Planned assets](lille/assets.toml), awaiting owner review; no exports |

Use a `## STATION` section in each city generation brief. Name the real international station reference and link primary sources. Describe the platform, roof and track layout, the stopped berth, the EXIT departure sequence and the ENTRY approach. Mark where the station hands off to the city approach or the route. Record composition choices against the same plan.

Use EXIT and ENTRY inventories in the city brief to show which parts of the city kit are visible in each direction. Give each researched connection its own sparse INTERLUDE brief under `interludes/<city-a>-<city-b>/`. Share layers where the geography permits and keep finite crossings and sightings registered to the connecting route. These are asset ownership and visibility labels within one continuous journey.

| Connection | Interlude assets | Asset map |
| --- | --- | --- |
| London–Lille | [Asset generation](interludes/london-lille/ASSET_GENERATION.md) | [assets.toml](interludes/london-lille/assets.toml) |

Start with the London and Kent side of the corridor, then research Lille and Brussels in that order. Use the Channel crossing as a connection between the English and French approaches. The real service grounds the geography. Sightlines and travel spans are composed for the game while retaining the real city identities. [Network Rail HS1](https://www.networkrail.co.uk/our-work/our-routes/network-rail-high-speed/) · [Eurostar destinations](https://www.eurostar.com/uk-en/destinations)
