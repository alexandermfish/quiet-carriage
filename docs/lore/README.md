# A Quiet Carriage — lore

This document holds agreed world and character direction. Use the [brainstorm](BRAINSTORM.md) for alternatives and unresolved explanations, the [narrative roadmap](../features/ROADMAP.md) for player-facing systems and pacing, and the [technical spec](../engineering/TECHNICAL_SPEC.md) for implementation requirements. A premise being settled here does not assign it to the next release.

The game is called **A Quiet Carriage**. The train can have its own name, spoken by the crew and painted on its side. **Here Comes Morning** is the current prototype name for the train; its final name remains open.

## Story principles

Start with a railway people rely on. Its routines, ordinary labour and recurring faces give strange events something to disturb. Let the traveller learn through encounters, objects and conflicting recollections. Give discoveries human stakes and leave space for uncertainty. Returning after time away should feel like returning to a place that remembers you.

## A place to stay

The traveller boards an ordinary-looking service. They have a seat, a destination, and whatever they brought to work on. There are other passengers, stations with everyday business, and a crew who know the line. The traveller begins with the standing of a passenger. Their eventual place in the train's life develops during the journey.

Repeated travel becomes familiarity. The crew remember how they take their tea. A seat is kept for them. Something they left beside the window is still there on the next journey. In time, returning feels less like boarding a service and more like coming home.

Let it become apparent that the traveller lives on the train through what the people aboard take for granted. A crew member leaves a letter at their seat. Another asks if they'll be home before supper. Their growing say in the train's future comes from living with its comforts, faults, people and peculiarities long enough for their judgement to matter.

Let that transition take a long time. An early choice concerns the traveller's own corner of a carriage. Later, the crew ask what should happen to a part of the train they all depend on. Eventually they turn to the resident and ask where the train should go.

Belonging survives time away. The player can take a break, leave a task unfinished, or stop playing and return. The train's welcome and the crew's trust do not depend on completing a checklist or maintaining a streak.

In time the traveller gets a sleeper room of their own. The room becomes their home. Their books, coat and things brought back from town begin to collect there. Coming back aboard comes to mean returning to that room.

## A resident changed by the journey

Over sustained travel, the traveller becomes an unusual being with a special relationship to the train. The change happens gradually as they travel. At the beginning, their experience should be that of an ordinary passenger.

Their becoming a resident and their becoming strange develop together. As the train travels beyond familiar geography and time, the person who has made a home aboard it is changed too. Their growing role in the train's fate has a human foundation in familiarity and trust, alongside a deeper connection that the journey slowly reveals.

The exact nature of that connection is unresolved. We have not decided what kind of being the traveller becomes, whether the train itself recognises the change, or whether anyone aboard can explain it. Keep those explanations in the brainstorm until chosen. There is no settled supernatural title, origin story or set of powers yet.

## Helping decide what the train becomes

The traveller's influence grows from personal surroundings to the shared future of the train. Early invitations are small and concrete. Later decisions concern fittings, repairs, alterations, capabilities and routes. Eventually the crew entrust the traveller with choices that can determine the train's fate.

The train remains inhabited. The crew and other residents have memories, needs and expertise. Their reasons for seeking the traveller's judgement should be visible in the story. The player should feel the weight of being trusted by people they have come to know.

One proposed way to show that trust growing is through [wear and repair](../features/ROADMAP.md#upgrading-the-train). At first, the crew ask what the traveller has noticed in the carriage they know best. Later, the fitter lays out two workable repairs and asks which they would live with. The crew bring the skill to do the work, and the resident takes on more responsibility for what gets changed and what is worth keeping.

Aesthetic decisions can have practical consequences. Choosing how a carriage looks, what materials it uses, or which fittings remain aboard may change what the train can do, what it reveals, or which journeys become possible. Its appearance gradually records the traveller's decisions.

Some consequences can be explained when a choice is offered. Others may emerge much later. An apparently decorative alteration can acquire another meaning after enough travel. These delayed effects should have details the player can recognise in retrospect. Specific choices, trade-offs and hidden effects remain design work; no particular upgrade is canonised by this principle.

Story uncertainty leaves the player's real commitment clear. Before departing, they still know the focus duration they are agreeing to. A hidden route or unexpected capability does not secretly extend their focus leg, postpone a break or change the conditions for leaving the app.

## The line and its map

Begin in London itself, with St Pancras, the railway approaches and the surrounding countryside. The current playable route is London → Lille. Use the real place names and researched regional profiles directly; there is no fictional-city counterpart map. Camera distances and views are composed for the game, without claiming a surveyed reconstruction of the service.

The player initially sees a familiar railway and ordinary places. The map can reveal branches and stops through travel. Later, familiar geography may become strange: a platform repeats, a branch connects somewhere unexpected, or a journey returns under different rules. These developments grow from recognisable places rather than requiring renamed versions at the outset.

The [route map](../../assets/routes/map.json) owns playable IDs and names. Keep journey history and the next destination legible as the wider story evolves. Further cities, hidden connections and their reveal rules remain design work.

## Familiar places, changing rules

The opening world is warm and inhabited: breakfast, flowers, reading lamps, working stations and kind crew. Daylight and night offer different experiences of the same places. Familiarity gives the traveller something to recognise when the world begins to change.

Ordinary time-zone crossings establish that station clocks and elapsed journey time can differ. Later, timing drifts, a platform repeats, or a reflection behaves unexpectedly. The long journey eventually reaches interstellar space and a crack between universes. On the other side, familiar places can return under subtly different rules.

The crew retain their kindness as the setting becomes stranger. Much of the story arrives in brief glimpses: a maintenance note, a platform sign, a receipt, something in the glass. Important discoveries can be found again in the log because the player may have been working while the train passed them.

## Early route anchors

London is the opening city; London country is its adjacent scenery kit, not a stop. Lille remains the destination of the current direct route, with its researched profile awaiting production art and arrival integration. [Places and weather](PLACES.md).

Bellweather, Glasswater Halt, Morrow Gap, Aster Coast and Yesterday Platform remain earlier brainstorm names. They are not active city aliases, regional assignments or requirements for the opening route. The Reservoir Branch painting remains an art reference, not a newly approved destination.

## Places and the travelling sky

Use the actual location for sky, season and weather. London and Rome are implemented preview anchors; Lille is researched but has no runtime weather anchor yet. The current preview selection is independent of the route. See [places and weather](PLACES.md) for that implementation boundary.

Weather sampling, decorative distance and the focus deadline remain separate. The later journey into space can introduce different sky/weather rules when that setting is developed. No fictional-country counterpart table is needed for the opening world.
