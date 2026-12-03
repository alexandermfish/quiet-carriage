# Regional scenery profiles

Give each researched real city its own folder. Use `city.toml` for the real city, regional keywords and their references. Use `ASSET_GENERATION.md` for the layer-by-layer instructions, the route handoff and the required full-scene checks. The [fictional place map](../../lore/city-map.toml) assigns multiple fictional places to the same real city and can record more specific architectural references.

Keep the real profile factual. Put the fictional place's subtle visual differences in its mapping or linked brief and carry them into its generation prompts.

| Real city | Profile | Generation brief | Asset map |
| --- | --- | --- | --- |
| London | [city.toml](london/city.toml) | [Asset generation](london/ASSET_GENERATION.md) | [assets.toml](london/assets.toml) |

Use a `## STATION` section in each city generation brief. Name the real international station reference and link primary sources. Describe the platform, roof and track layout, the stopped berth, the EXIT departure sequence and the ENTRY approach. Mark where the station hands off to the city approach or the route. Record fictional changes against the same plan.

Use EXIT and ENTRY inventories in the city brief to show which parts of the city kit are visible in each direction. Give each researched connection its own sparse INTERLUDE brief under `interludes/<city-a>-<city-b>/`. Share layers where the geography permits and keep finite crossings and sightings registered to the connecting route. These are asset ownership and visibility labels within one continuous journey.

| Connection | Interlude assets | Asset map |
| --- | --- | --- |
| London–Lille | [Asset generation](interludes/london-lille/ASSET_GENERATION.md) | [assets.toml](interludes/london-lille/assets.toml) |

Start with the London and Kent side of the corridor, then research Lille and Brussels in that order. Use the Channel crossing as a connection between the English and French approaches. The real service grounds the geography. Fictional station locations, sightlines and travel times are authored for the game. [Network Rail HS1](https://www.networkrail.co.uk/our-work/our-routes/network-rail-high-speed/) · [Eurostar destinations](https://www.eurostar.com/uk-en/destinations)
