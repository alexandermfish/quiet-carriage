# Game brainstorm

Open questions and candidate ideas for **A Quiet Carriage**. Move agreed world and character direction into the [lore](README.md), player-facing systems and pacing into the [narrative roadmap](../features/ROADMAP.md), and implementation requirements into the [technical spec](../engineering/TECHNICAL_SPEC.md). Ideas below remain proposals unless those documents adopt them.

## Discovering and stocking the library

One possible progression is that the traveller discovers a library carriage after enough time commuting. Its shelves have gaps where books are missing. Each town could offer books for the traveller to buy with cash after getting off the train. Bring the books back aboard to build up the collection. Some might put an earlier sighting in context or suggest a place to revisit. Discovery timing, book prices and where cash comes from are open questions.

## Earlier title explorations

The game is now called **A Quiet Carriage**. These earlier alternatives remain useful references for possible service, route or chapter names. The naming direction for the railway is a service with a direction and a faraway destination; daylight and time zone crossings matter alongside the opening night-service mood.

| Working title | What it suggests |
| --- | --- |
| **The Meridian Limited** | A named long-distance service with a real timetable and a reason for clocks to change. |
| **The Dayline Express** | A train tracing the boundary between daylight and darkness. Brighter and more adventurous. |
| **The Turn of Day** | A quieter title for a journey where sunrise gradually stops behaving as expected. |
| **The Far Meridian** | Something geographical at first, with room for the far side of the universe later. |
| **Second Morning** | A specific, memorable impossibility. Could also be the name of a chapter or a service. |

**The Meridian Limited** was an early departure-board candidate. The game title, service name, and line name can be different. The train's final name and name availability are still open.

## Place names

Give the railway a believable geography early. Let stranger names come from things that happened there, or from handwritten names passengers use.

| Place | An idea for the scene |
| --- | --- |
| **Bellweather** | The junction where everybody gets off. Red brick by day, honey-colored platform lamps at night. |
| **Glasswater Halt** | The reservoir detour. Glare hides the opposite shore by day. After dark, lights move under the water. |
| **Morrow Gap** | A pass with a clock on either side of the platform, showing the two neighboring time zones. |
| **Aster Coast** | White cliffs in the afternoon. On a night run, the lighthouse beam passes through the carriage. |
| **Yesterday Platform** | A pencilled name for a siding that only appears on journeys crossing the date line. |

The [lore](README.md) now settles the setting direction: fictional geography loosely inspired by Turkey through to western Europe, with a partly visible, partly hidden railway map. Exact station placement, regional references and the map layout remain open.

## The traveller's residency and changing nature

The settled premise is in [the lore](README.md): the traveller slowly becomes a permanent resident, is changed by sustained travel, and is increasingly trusted with the train's future. Aesthetic choices can also affect capabilities and routes. The following questions are still open:

- What everyday moments make the progression from passenger to resident feel convincing? A kept seat, somewhere to leave possessions, or being included in a discussion about a repair are possible signals.
- What sort of being does the traveller become? Does living aboard change their relationship to time or make them an anchor for the train between worlds? These are alternative explanations, not established powers.
- Who first recognises the change: the traveller, a crew member, another resident, or the train itself? Does anyone have a reliable explanation?
- How does responsibility grow from choosing something for a personal corner to deciding alterations, routes and eventually the train's fate? No ranks, hour thresholds or formal role names are set.
- Which apparently aesthetic choices have functional effects, and how are delayed consequences foreshadowed? Candidate examples include a different window material revealing something outside, or a fitting that later helps the train cross an unusual stretch. Neither effect is committed.
- How do other residents take part in consequential decisions? How can the player defer a decision or live with an unexpected result?

These questions inform later feature design. They do not expand the desktop-foundation release.

## From steam to electricity to maglev

Proposal: begin with a steam-powered service in open countryside. Much later, the traveller could help electrify the railway and eventually choose a maglev conversion. This would change the line as well as the train: track, infrastructure, sound, travel character and perhaps which routes or distances become possible.

Keep the initial coaches plain and rectangular, with a practical steam locomotive rather than ornate steampunk decoration. The current visual prototype adopts that starting train; the upgrade system remains brainstorming. Open countryside is the setting choice, not a claim that real rural railways require steam.

Open questions: who shares those decisions, what is retained of the old train, and how do visible changes express practical consequences? Does electrification cover a whole route or selected stretches? Is maglev one possible future or an inevitable stage? Can the traveller keep a familiar service or choose different branches of development? Do not commit costs, unlock thresholds, speed multipliers, obligatory upgrades or a linear technology tree yet. These could connect with the resident's growing responsibility and the expanding-world idea.

## Drawing the larger line

Explore a plausible sequence of fictional regions inspired by the Turkey-to-western-Europe corridor. Borrow terrain, architecture and changing light for setting/background references. Do not fix a real-world itinerary by accident.

- Where do Bellweather and the reservoir branch sit on the larger map?
- How much of the ordinary main line is visible at the start? Which hidden branches leave hints, and which are complete surprises?
- Does the first map emphasise connections, approximate geography, or both? How does it preserve journey history when a later connection becomes impossible?
- Which regional references give each stretch a distinct identity by day and by night?
- When does the map first depart from the geography the traveller thought they understood?

## Day, night, and time zones

Day and night should feel like distinct versions of a route. In daylight you see workers, terrain, and how far you've come. At night, the window turns into a mirror and lit platforms feel like islands. Give both halves scenes worth catching. A station can change character without changing its geography.

Keep three kinds of time legible:

- **Focus time** is the real elapsed duration you've agreed to. It determines when you get your break.
- **Train time** is the local time on the route. It drives the light, station clocks, and what the crew says.
- **Your time** is the desktop clock. Let the player choose whether departures start near their own time of day or follow the train's timetable. This is especially useful for players who always focus at the same hour.

A zone change can make the station clock jump while daylight continues smoothly across the landscape. Start with this ordinary distinction so an impossible crossing later feels earned.

- **Early trip.** Your 25-minute leg arrives at 08:05 local time after leaving at 08:40. The departure board marks the zone change. You still got exactly 25 minutes to work.
- **Scenic route.** The main line crosses a pass in full sun. The local gives you a work break at the reservoir as the lights come on. The same destination, two ways of seeing the day turn.
- **Later trip.** You cross the date line and see the same sunrise again. The crew serves breakfast twice. The timetable has a pencilled footnote for the second one.
- **After the crack.** The timetable still looks sensible. On one route, daylight reaches the far shore an hour before it reaches its reflection. You can see that change in a place you already know.

## Questions to explore

- Should the map show a moving daylight boundary, or let you infer it from the local arrival times?
- Can a conductor offer a daylight run and a night run with the same focus duration? What would make each worth choosing?
- Which everyday ritual anchors the different times of day? Breakfast service, the lamps coming on, or the evening platform announcement?
- How long should a station's daylight and night scenes stay familiar before the first oddity appears?
- What name belongs on the first ticket, and what name would someone pencil over it after the crossing?

## Successive journeys and the expanding cycle

Proposal only: each great journey could return to a recognisable cycle at a greater, stranger, perhaps more divine scale. The train grows faster, but the world it crosses also grows. Greater capability need not make the journey feel smaller. A later passage might cover what once seemed an entire world on the way to somewhere much farther away.

“Journey” here could mean a multi-session route, a chapter, or a whole traversal between universes. Decide which scale this applies to before designing progression. It need not mean making each individual focus leg longer.

Possibilities to explore:

- **A longer cycle.** Each world expands faster than the train gains speed, so completing a great journey gradually takes more accumulated travel. Familiar stops become landmarks within a larger map.
- **A larger world in familiar time.** The train's growing speed roughly matches the world's expansion. The player keeps a comfortable rhythm while the distances and significance of the journey become extraordinary.
- **An altered kind of distance.** Early journeys cross valleys and countries; later ones cross skies, universes, or something the timetable can only describe indirectly. What it means for the train to be “faster” changes too.
- **A greater version of the same ritual.** Departure, work, arrival, breakfast and another departure remain recognisable. Over repeated cycles, the traveller and train take on a more divine character while those small routines keep them familiar.

This could connect the traveller's changing nature to the expanding train: someone who first needed a seat eventually helps decide the course of a service whose reach has become almost sacred. Whether “divine” describes literal beings, the scale of the experience, or simply its atmosphere remains open.

### A literal and literary expansion of the universe

Tentative interpretation: “the expansion of the universe” becomes something the traveller lives through. The world can physically grow while their understanding of what constitutes a world grows with it. Early on, their universe is a carriage and a few stations. Later it encompasses a country, a sky, other universes, and connections they could not previously have recognised. These meanings of expansion could gradually become difficult to separate.

The train grows faster and the traveller becomes more capable, yet the horizon keeps receding. Even a more divine version of the traveller still has somewhere to go and something to learn. Explore whether familiar places themselves grow farther apart, whether new stretches appear between them, or whether an old map is revealed to describe only a small part of a much larger whole. These are alternatives, not a chosen cosmology or a simulation requirement.

Let the idea enter through railway particulars before anyone explains it. A tentative exchange: “Bellweather used to be closer.” “It did. We should still be there in time for breakfast.” A revised timetable, a longer line on the same folded map, and an unchanged cup of tea can carry the contrast between an expanding universe and a place that remains home. Exact dialogue and the explanation remain open.

Questions: what carries between cycles—residency, alterations, discoveries, relationships, or remembered geography? Does the map unfold farther, acquire another layer, or show familiar regions at a new scale? Can earlier places still be revisited? How do we keep later journeys varied and meaningful if their total duration grows? Can the traveller choose to stay with a familiar line?

The existing focus contract still applies while exploring this idea: any longer individual focus leg is offered with its duration visible before departure. World expansion or speed changes do not silently extend a running timer or defer a break. No progression formula, reset mechanic, duration increase or divine explanation is committed by this entry.

## Philosophy in the scenery

Open on a genuinely cheerful railway. Breakfast in the sun, fresh flowers in a jam jar, the crew remembering which window seat you like. Keep the crew kind as the world gets stranger. The philosophical layer can be a line of dialogue, an object, or a small change in who gets to make a decision.

| Inspiration | A detail you could miss |
| --- | --- |
| Byung-Chul Han, *The Burnout Society* | A cheery placard says “Make the most of every minute.” Much later, a steward turns it around before sitting down to watch the hills with you. The reverse is blank. |
| Mark Fisher, *Capitalist Realism* | The map legend has a symbol for a world ending and none for a route changing hands. When a nearby town takes over its own station, an attendant draws in the new symbol by hand. |
| Marx and Engels, *Manifesto of the Communist Party* | The glossy carriage history lists every owner. The underside of the reading lamp is crowded with the initials of people who kept it working. At the next depot, one of them lends you a screwdriver. |
| Katie Mack, *The End of Everything* | Far down the line, put a warm carriage beside a sky with fewer and fewer stars. The buffet keeps serving breakfast. A note mentions that the butter took longer to soften this morning. |
| Consciousness and personal identity | From the carriage, two parallel trains split at a junction on either side of you. In each window you see yourself reaching for your tea. Next morning, both conductors remember how you take it. Only one remembers the joke you made. |

The focus ritual can carry the same ideas. Don't turn breaks into a streak to maintain. Let a passenger put down their list, take the local, or sit through a stretch with the window open. The quietest place on the map might turn out to be the only one the railway keeps open year-round.

Try one tiny seed early and one later echo. For instance, a steward hands you a card at breakfast.

> Tea is included. There's no need to be going anywhere.

Much later, the train passes a departure board with every destination blank. The steward still knows which cup is yours.

## More names to try

| Name | First impression and later meaning |
| --- | --- |
| **The Daybreak Limited** | A bright, named service on a departure board. Later you learn how many daybreaks one trip can have. |
| **Here Comes Morning** | Warm and simple. It becomes an open question when the train outruns dawn. |
| **The Long Way to Morning** | Room for scenic routes, night landscapes, and the feeling of taking your time. |
| **Breakfast in Another Time Zone** | Breezy travel-postcard energy with the clock premise right on the ticket. |
| **A Window for the Journey** | A small promise about how the app fits on your desktop. Eventually the window shows something the map can't. |
| **Morning, Again** | Reads like a friendly greeting. Later it describes a scheduling oddity the crew have stopped questioning. |

### The game and the train

**A Quiet Carriage** is the chosen game title. It sounds like somewhere you can sit down to focus, read, or watch the countryside. The train itself can have a phrase for a name, painted on its side and spoken in full by the crew. The alternatives below remain open; **Here Comes Morning** is the current prototype name.

| Train name | How it lands |
| --- | --- |
| **Here Comes Morning** | The benchmark. Sounds like good news over the tannoy. It gets stranger once morning starts arriving twice. |
| **There Will Be Breakfast** | A cheerful promise. Imagine hearing it again just before the train crosses the crack. |
| **We Have All Day** | A generous thing for a conductor to say. What counts as a day changes as the train crosses time zones. |
| **Write When You Get There** | Sounds like something someone who loves you would say at the platform. It leaves “there” wonderfully open. |
| **I Thought You'd Like the View** | Feels like a message from whoever arranged the trip. A little more mysterious from the start. |
| **We'll Be in Time for Tea** | The most railway-like of the phrases. Everyone agrees about tea even when the clocks disagree about when. |

Keep **Second Morning** in reserve for the date-line chapter or a station nickname. Try the train names as actual announcements. “Now boarding *Here Comes Morning*. Breakfast will be served after the clocks go back.”

Place names with the same double reading: **Sunward** (a bright first departure), **Evening Ferry** (a riverside junction you first see at noon), and **Common Ground** (a station the surrounding towns take turns staffing).

### Reading behind the details

- [Byung-Chul Han, excerpt from The Burnout Society](https://courtauld.ac.uk/research/events-archive/vital-exhaustion/beyond-disciplinary-society/)
- [Mark Fisher, Capitalist Realism](https://www.simonandschuster.net/books/Capitalist-Realism/Mark-Fisher/9781803414300)
- [Karl Marx and Friedrich Engels, Manifesto of the Communist Party](https://www.gutenberg.org/files/31193/31193-h/31193-h.htm)
- [Katie Mack, The End of Everything](https://www.simonandschuster.com/books/The-End-of-Everything/Katie-Mack/9781982103552)
- [Stanford Encyclopedia of Philosophy, Personal Identity](https://plato.stanford.edu/entries/Identity-personal/)

These concepts are for later design. The current proof is the train view with a small in-scene task list. Native pseudo-wallpaper hosting follows; these story concepts remain later design.

## Weather, celestial light and later space travel

Use a real capital for each fictional-country counterpart's weather/seasonal daylight: England → London, Italy → Rome, extend with the world's other pairs. Keep the lookup independent of expanding geography and travel distance. Sun/moon position should drive actual material illumination; restrained rays and layered generated clouds can make twilight expressive without a heavy renderer. The eventual space setting can stop using terrestrial weather altogether. Exact fictional country names, route progression and space-weather rules remain open.
