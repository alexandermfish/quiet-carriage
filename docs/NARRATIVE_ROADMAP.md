# Night Train narrative and roadmap

Night Train is a desktop focus timer with a world unfolding behind your work. A small, always-on-top to-do list handles the trip. The optional live wallpaper is the view from the train. It starts as an ordinary night service and slowly travels somewhere the timetable can no longer explain.

## Version 0.1 desktop foundation

The first milestone is the launch experience. A floating notepad opens automatically above ordinary apps while a placeholder scene sits behind them. The [technical spec](TECHNICAL_SPEC.md) defines the desktop behavior and platform checks.

The visual direction is open. Pixel art and the illustrated warmth of Spiritfarer are references for later exploration.

## Product direction after 0.1

### What a trip feels like

1. **Plan the stop.** Pick a destination and focus duration. Write a short checklist for what you hope to finish by arrival. Choose any websites you want blocked during the leg.
2. **Depart.** The clock starts, blocking engages, and the scenery begins to move. The floating list shows your destination, time remaining, and open tasks. Expand it to edit or tick items, collapse it to a strip, or hide it and reopen it on demand. It stays where you put it and leaves keyboard focus with your work.
3. **Arrive.** The scenery comes to a stop and blocking lifts immediately for a five-minute break. The list shows what remains. A short note, a visual oddity, or an upgrade offer may be waiting when you open it.
4. **Choose the next leg.** Depart when ready. If the break runs out first, the train waits with blocking off. Unfinished work and discoveries persist when you leave and come back.

Focus time advances the world. The checklist helps you decide where to go next. Checking items off earns no extra progress, and leaving work open costs none.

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

### The window-only ride

Before departure, the crew asks, “Will you need your laptop for this stretch?” Choose **Yes, I'm working here** for the usual desktop experience or **No, give me the window** for a 30-minute ride suited to reading, sketching, or other offline work.

### How the world changes

The early game feels like a familiar service. Rain on the glass, the same reading lamp, the same platforms. Then the timing drifts, a station appears twice, or a reflection moves out of step. Around 200 accumulated focus hours is the long-form target for the train to reach interstellar space, find a crack in the universe, and pass through it. On the other side, the first station looks familiar. As you pull away, your reflection stays at the platform. Give each universe a subtle new rule the scenery can reveal over time.

Upgrades appear to solve something the player has already noticed. If the train keeps arriving thirteen minutes late, a station receiver can correct the clock. A few trips later it corrects itself out in open country. The next morning a station is there. A recorder could reveal a different clue about the same missing time. These choices affect what appears in the view and on the map, and how the player first encounters the crack.

Tell the story in brief glimpses. A pencilled maintenance note, a receipt, a platform sign, a strange reflection in the tunnel. Let offers and notes wait until the player opens the list. Record key sightings and discoveries in a log so the world still makes sense if the desktop was covered.

## Later gameplay slice

- One ordinary line to Bellweather, one off-map scenic stop that rejoins it, one curious visual event, and one upgrade whose effect becomes apparent on a later ride.
- Persistent floating checklist, focus timer, reliable five-minute break, and one supported browser integration for opt-in site blocking.
- One animated scene that moves and stops with the timer, visible behind real desktop icons on Windows and the first supported Linux desktop.
- An expandable map, the conductor's route choice, and a window-only ride with a tested escape and automatic return.

Use a short development timer to exercise the whole loop. The slice is ready when a player can finish a leg with an open task, take the break with browsing restored, choose the scenic detour, reach the original destination, and see the discovered branch on reopening the app. Verify that hiding the list leaves the timer running and that escape, arrival, and restart all leave the desktop usable.
