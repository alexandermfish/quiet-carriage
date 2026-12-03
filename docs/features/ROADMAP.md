# A Quiet Carriage narrative and roadmap

A Quiet Carriage is a desktop focus timer with a world unfolding behind your work. The train view is the main surface, with a small to-do list within the carriage. Native pseudo-wallpaper hosting and any later floating companion should support that experience. It starts as an ordinary night service and slowly travels somewhere the timetable can no longer explain.

The [lore](../lore/README.md) holds agreed setting and character direction; the [brainstorm](../lore/BRAINSTORM.md) holds open alternatives. This roadmap describes the experience and its implementation sequence.

The [guiding philosophy](../product/PHILOSOPHY.md) connects focus research, player agency, and the design of the discovery archive.

## Version 0.1: the train view first

Evaluate a single Rust-native surface with the Outside camera, illustrated scenery, a pause control and a small shared temporary to-do list. Use the current painterly landscape / bold semi-minimal train art direction, plain rectangular coaches and refined modern steam in sweeping side-on scenery. Verify lightweight responsiveness empirically. This checkpoint includes a temporary journey clock and optional five-minute station break, but no saving or gameplay progression. Notes do not need a separate floating or overlay view.

The next technical experiment is hosting this same surface as an interactive pseudo-wallpaper. Establish placement, focus, desktop input and cleanup on Windows, macOS and one named Linux desktop/session before claiming compatibility. The [technical spec](../engineering/TECHNICAL_SPEC.md) defines the current boundary. Revisit a separate floating list only if a later workflow needs one.

The current visual direction is painterly scenery with open atmosphere, a bold Hades-informed train and tactile literary UI. Foreground/background direction is positively reviewed; clouds are rejected and the train needs refinement. See the current handoff.

## Product direction after 0.1

### What a trip feels like

1. **Plan the stop.** Pick a destination and focus duration. Write a short checklist for what you hope to finish by arrival. Choose any websites you want blocked during the leg.
2. **Depart.** The clock starts, blocking engages, and the scenery begins to move. The list shows your destination, time remaining, and open tasks. Expand it to edit or tick items, collapse it to a strip, or hide it and reopen it on demand. It stays where you put it and leaves keyboard focus with your work.
3. **Arrive.** The scenery comes to a stop and blocking lifts immediately for a five-minute break. The list shows what remains. A short note, a visual oddity, or an upgrade offer may be waiting when you open it.
4. **Choose the next leg.** Depart when ready. If the break runs out first, the train waits with blocking off. Unfinished work and discoveries persist when you leave and come back.

Focus time advances the railway story. The checklist helps you decide where to go next. Leaving work open costs no story progress. In the later Viceroy mode, completed tasks can earn time credits alongside completed focus legs.

### Extending a running timer

Offer **Skip this stop** shortly before arrival as the primary extension. Show the reachable onward destinations and their revised arrival times. When the player picks one, run through the original station and continue the same focus leg. Keep elapsed focus time, open tasks, scenery position and any active blocks. Start the arrival break at the newly chosen destination.

Offer **Slow down** when the player wants more time and still wants to get off at the original destination. Show the revised time before the player confirms. The train settles into a slower pace while the focus clock continues in real time. The next arrival stays at the same station.

Both choices are deliberate. If the player reaches the original stop without confirming a change, use the ordinary arrival flow. The [0.1 clock](../engineering/STEP_ONE.md) describes the existing minute-based prototype controls.

### Get off and spend time in town

An optional Viceroy connection lets players earn time credits by completing Pomodoros and qualifying tasks. At a town stop, step off the train, see what the balance buys, and choose whether to spend credits on a timed window for a feed or other passive pastime. Players choose in advance which sites need a spend. For those sites, arriving in town gives the player a chance to spend their balance. The ordinary break still starts on arrival.

Night Train is one of several focus games that could earn into the same bank. Give each game a loop worth playing on its own, with choices and discoveries that carry across sessions. A player who wants stronger boundaries can choose to make passive browsing something they unlock through active play or focused work. Viceroy carries the balance between games.

### Routes and the map

If a stop needs more time, tap **Needs more time**. The train is already at a stopping point and the break is yours. Sometimes the conductor has a reason to ask what would help.

> “All the other passengers got off here. Would you rather run straight through, or make another stop along the way?”

| Choice | Effect |
| --- | --- |
| **Straight through · 25 min** | Carry the open list forward in one uninterrupted leg. |
| **Via the reservoir · 15 min to the next stop** | Pick one task to tackle by the reservoir. After that break, choose when to continue. The rest stay on the destination list. |
| **Stay here** | Save the list and the train's position until next time. |

Track works can explain a longer leg. A scenic detour can create useful checkpoints. Show the duration and destination of the next commitment before departure, including when part of the route is hidden.

The map folds out from the list. Early on it resembles an ordinary rail diagram. Later, a local can stop at an unmarked platform and still get you to Bellweather. A discovered branch becomes visible and can be revisited. Its geography may be strange. For example, a siding gets pencilled in on the far side of Bellweather, even though you remember taking it before you arrived.

The larger line crosses fictional geography loosely inspired by Turkey through to western Europe. Some stations and connections are visible from the outset; other parts of the line emerge through travel. Use a shared set of [regional scenery keywords](../art/SCENERY_ASSET_PRODUCTION.md#regional-keywords) for towns and connecting terrain. Exact map layout, station placement and reveal rules remain design work. Keep the next destination and focus duration clear even when the surrounding route is hidden.

### Becoming a resident

Across sustained travel, the player slowly moves from passenger to permanent resident. Everyday recognition develops into trust, and the crew increasingly involve the traveller in decisions about the train's future. In parallel, the journey changes the traveller into an unusual being with a special relationship to the train. The [lore](../lore/README.md) establishes this arc; the exact transformation and milestones are open.

This supports a later system of aesthetic and functional choices. Personal surroundings offer an early scale of influence; alterations to the train, its capabilities and routes offer a later one. Some effects are explained when choosing, while others can emerge after further journeys. Specific upgrades, trade-offs, reversibility and hidden consequences need their own feature design and acceptance criteria before implementation.

Residency and trust persist through absences and unfinished work. Their progression follows the long journey rather than checklist completion or a daily streak. These systems have no assigned release yet and do not expand the 0.1 desktop foundation or the already scoped early gameplay slice.

### The window-only ride

Before departure, the crew asks, “Will you need your laptop for this stretch?” Choose **Yes, I'm working here** for the usual desktop experience or **No, give me the window** for a 30-minute ride suited to reading, sketching, or other offline work.

### How the world changes

The [station gives way to a brief town view and then long stretches of looping countryside](../art/VISUAL_SPEC.md#how-landscapes-connect-along-a-route). Reverse that order on approach. Place rare landmarks and sightings along the journey, with room for quiet legs. Scenery timing fits inside the focus duration the player selected.

The early game feels like a familiar service. Rain on the glass, the same reading lamp, the same platforms. Then the timing drifts, a station appears twice, or a reflection moves out of step. Around 200 accumulated focus hours is the long-form target for the train to reach interstellar space, find a crack in the universe, and pass through it. On the other side, the first station looks familiar. As you pull away, your reflection stays at the platform. Give each universe a subtle new rule the scenery can reveal over time.

### Upgrading the train

The player starts with a working modern-steam train and helps change it one fitting at a time. Early choices can change a familiar part of the carriage, such as its reading lamp. Later equipment can change what the train can detect or where it can go. Show the installed changes in the appropriate camera so the train gradually becomes recognisable as the one the player has helped build.

**Proposed repair loop.** The journey takes a toll on the train. Let wear become apparent through a familiar fitting starting to fail, then bring it to the workshop at a stop. The crew explain what they can do. As the traveller becomes a trusted resident, they get more say in whether to restore a part or fit something different. Tie wear to particular stretches of travel and story events so choices arrive at meaningful moments. Taking time away from the game carries no maintenance cost.

If the train keeps arriving thirteen minutes late, a receiver fitted to it can correct its clock. A few trips later it corrects itself out in open country. The next morning a station is there. Fitting a recorder instead could reveal a different clue about the same missing time. The repair stays aboard, and the discovered station goes on the map as somewhere the train can return to.

### Choosing where the train goes

The same train carries the player through the story. A town stop is somewhere to get off and spend time before coming back aboard. On return there may be a coat still hanging by their seat, a repair they chose still in place, or somebody who asks when they got home. By the time the crew ask where to go next, it can feel as though the traveller has been living here for some time.

Early route choices are between stops and detours the crew already offer. Later, the resident can name the next destination for the train itself. Familiar routes, previously discovered branches, and places made reachable by repairs give that choice concrete consequences. The same carriage and the same people go with them.

### A sleeper room and a library carriage

The traveller starts with a seat. Eventually they have a full sleeper room of their own, and that room becomes home. Let the change show in the things that stay there between journeys and the way the crew refer to the room as theirs.

Early discoveries collect in a portable notebook. Later in the progression, a library carriage is coupled to the train and the archive moves aboard it. Bring earlier findings into the library, including observations, crew accounts, route records and reports of unusual phenomena. Returning to an old record can help the resident recognise a new sighting or choose a place to revisit.

Possible ways to discover and stock the library are in the [brainstorm](../lore/BRAINSTORM.md#discovering-and-stocking-the-library).

Tell the story in brief glimpses. A pencilled maintenance note, a receipt, a platform sign, a strange reflection in the tunnel. Let offers and notes wait until the player opens the list. Record key sightings and discoveries in a log so the world still makes sense if the desktop was covered.

## Later gameplay slice

- One ordinary line to Bellweather, one off-map scenic stop that rejoins it, one curious visual event, and one upgrade whose effect becomes apparent on a later ride.
- Persistent checklist, focus timer, reliable five-minute break, and one supported browser integration for opt-in site blocking.
- One animated scene that moves and stops with the timer, visible behind real desktop icons on Windows, macOS, Hyprland/Wayland and KDE Plasma 6/Wayland. Desktop icons remain usable where the environment provides them.
- An expandable map, the conductor's route choice, and a window-only ride with a tested escape and automatic return.

Use a short development timer to exercise the whole loop. The slice is ready when a player can finish a leg with an open task, take the break with browsing restored, choose the scenic detour, reach the original destination, and see the discovered branch on reopening the app. Verify that hiding the list leaves the timer running and that escape, arrival, and restart all leave the desktop usable.
