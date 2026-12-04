# Configurable places, links and universe iterations

## First slice and boundary

Polish **London → Lille** first. The earlier London–Bellweather prototype label is superseded for this playable slice; Bellweather remains a fictional place in the lore. A larger network is authored data we can add later, rather than a requirement to build more cities now.

The game's map is a versioned directed graph in [`assets/routes/map.json`](../../assets/routes/map.json). It owns playable place IDs, display names, real-city mapping, asset-set references and available links per universe iteration. Existing lore mappings remain proposals for places outside the playable map. Do not independently hardcode playable names in UI or duplicate the network in artwork filenames.

## Data ownership

| Record | Responsibility | Stable across ordinary edits |
| --- | --- | --- |
| Place | Stable ID, displayed name, real-city profile ID and station asset-set ID. Fictional names can map to real European city profiles. | Place ID, even when its name or artwork changes. |
| Link | From/to place IDs and a scenery asset-set ID. A return link is explicit and can share art with direction-specific placement. | Link ID for that connection; an inserted station creates new links. |
| Universe | Explicit list of available link IDs and a default leg. The full list makes removed connections unambiguous. | Iteration number and its authored topology. |
| Asset set | Reference to a regional/connection `assets.toml` manifest and its production status. Those manifests own stable layer IDs, source/export revisions and registration. | Asset IDs; image paths and revisions can change independently. |

Use JSON schema version 1 for the initial loader, with unknown fields and invalid references reported at startup. Keep behavior, focus minutes and event timing outside this map. A graph link is not a fixed real-world travel duration; chosen focus time still determines the leg's deadline.

## Space can expand between journeys

An illustrative later topology is:

```text
Universe 0: london → lille
Universe 1: london → new-city → lille
```

Add the new place and its real-city/asset-set mappings, define `london-new-city` and `new-city-lille`, and list only those links in universe 1. Leave `london-lille` available in universe 0. A London-to-Lille path query in universe 1 must return two legs, and selecting the old direct link must fail. Merely adding a place without changing links does not split the connection.

Use complete topology snapshots initially. There is no inheritance/override language, automatic station insertion or rule engine. Shared records keep snapshots small while avoiding accidentally inherited direct trains. The initial production file contains only universe 0 and the direct link; later graphs are tested as fixtures, not introduced as approved fiction.

## Runtime and unfinished work

Read the default map file at launch when available; use the embedded default for a standalone binary. An explicit `--map PATH` is authoritative and must fail clearly if invalid. `--universe NUMBER` and `--route LINK_ID` select a valid leg; the board and small map observe the selected place names. The selected graph/leg is immutable for the running session, so an edit cannot teleport an in-progress train. A future universe transition will select a new graph at a station before the next departure, with a separately designed progression/persistence contract.

The first loader validates topology and asset-set references and supports multi-link path queries. It does not automatically switch weather providers, render arbitrary station art, build a full network-selection UI, transition universes or save progress. The current embedded London departure/countryside remain a labelled prototype until the Lille packet and arrival are integrated.

Asset-set references are the contract for later renderer binding, not a claim that changing a manifest already swaps every GPU texture. Preserve the existing asset/rig contract while adding a loader: decode selected exports once, validate registration/material companions together, reuse unchanged textures, and report missing art honestly. A dedicated asset tool should index these same manifests and dependencies so cleanup and mechanics do not invent parallel asset identities.

## Acceptance

- Rename either endpoint or change its real-city mapping in a map fixture and observe that parsed records/board props use it.
- Reject unknown places, asset sets, links, universe iterations and unavailable direct links.
- Test both the original direct graph and a later graph with an inserted station, including an unreachable destination and directed return travel.
- Map lookup, editing and universe selection cannot revise focus deadlines, replay consumed scenic events or mutate a travelling leg.
- Finish the direct route's art, seams/mirroring, movement and destination review before expanding the production network.
