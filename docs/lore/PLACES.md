# Places and weather

Start in **London itself**, with St Pancras and its railway approaches. London country is the nearby scenery area, initially using the Kent research for the London–Lille corridor. There is no fictional-city counterpart or alias table. The world can become stranger through later travel; those changes are future story direction.

The [route map](../../assets/routes/map.json) is the single authority for playable place IDs and names. It currently contains `london` / London and `lille` / Lille. Their `real_city` fields select the corresponding [regional profiles](../art/regions/README.md); the existing schema is retained without adding another mapping layer. The active departure uses London art; a Lille profile is not yet an integrated arrival scene.

| Place / preview | Profile and environment status |
| --- | --- |
| London | [Researched profile](../art/regions/london/city.toml); London sky/weather preview is implemented. |
| London country | Scenery package, not a route stop. Uses the London/Kent regional direction. Current Downland art is a generic temporary stand-in. |
| Lille | [Researched draft](../art/regions/lille/city.toml); runtime weather anchor and destination art selection are not implemented. |
| Rome | Available weather/sky preview; not a stop on the current playable route. |

Coordinates live in the [environment module](../../src/environment/mod.rs). Preview weather is currently selected independently of the route; the location-aware engine remains future integration. Keep weather, focus duration and decorative distance independent.

Use the actual city's name, regional materials, station and approach research. Record camera compression and side-on composition choices in the brief, without calling them surveyed geometry or inventing a replacement city. Bellweather and other earlier named-place ideas remain historical brainstorms, not assignments to real-world cities or active production briefs.
