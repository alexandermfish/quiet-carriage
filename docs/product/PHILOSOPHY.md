# Guiding philosophy

A Quiet Carriage gives you a place to do something you chose, and a railway worth coming back to. While you work, the landscape can change in the background. At a stop, you can follow up on what you saw, spend time with the crew, or close the app. The railway is still there when you return.

## Make it easier to start, stop, and return

- **Before departure**, offer an optional line for the next concrete action. “Find the two examples for section three” gives the player somewhere to start. Before a break, offer a short place to leave a resumption cue. A ready-to-resume plan reduced attention residue and improved performance on the interrupting task in the conditions studied. A notebook prompt is our design hypothesis. [Leroy and Glomb, 2018](https://doi.org/10.1287/orsc.2017.1184)
- **While travelling**, keep the clock glanceable and let discoveries wait. Preserve quiet, optional motion and, if sound arrives, easy silence. The route sets the pace, with a gentler ride for longer sessions. Test whether movement helps the train feel alive and how often it draws attention away from the task. [Focus research and pilot plan](../research/2026-12-03-focus-and-journey.md)
- **At arrival**, offer a break or a run-through. Short breaks have better evidence for easing fatigue and increasing vigor than for improving overall performance. Treat 25/5 as a useful default and let the player work in longer or shorter stretches. [Albulescu et al., 2022](https://doi.org/10.1371/journal.pone.0272460)

## Give the player meaningful choices

Game motivation research treats autonomy, competence, and relatedness as useful lenses. Apply those here through choices about where to go, growing familiarity with the railway, and relationships with people aboard. A useful route choice changes what the player can learn or whom they can meet. A familiar conductor remembering a conversation can make time on the train matter. These ideas are design applications of the research. [Ryan, Rigby, and Przybylski, 2006](https://doi.org/10.1007/s11031-006-9051-8)

Keep the welcome intact after time away. Discovery can follow travel, observation, and choices, while real-world task text stays private. An optional Viceroy connection gives players another kind of agency. They can set a budget for passive pastimes, earn time across activities or games, and decide in town whether to spend it. The railway story and the time bank serve different player goals.

## Give the player an archive worth keeping

The lasting reward is a personal archive of strange findings and unfinished stories. Gather things with a human source and a reason to revisit them, such as a porter’s note, a timetable with a disputed correction, or a station name remembered by one crew member. Give each entry enough context to make sense weeks later. A later journey can connect entries, change their meaning, or give the player a way to act on what they learned.

Give the archive a physical home as the train grows. Once the [library carriage](../features/ROADMAP.md#a-sleeper-room-and-a-library-carriage) joins the train, the player can walk there to read what they have learned and discover which accounts sit uneasily beside one another.

For example, a porter keeps a platform lamp burning for a service erased from the timetable. Weeks later, the player finds a repair receipt signed by a passenger who remembers arriving on it. Returning with both records opens a conversation about why the porter is still waiting. The player comes away with a place, a person, and a question they might care about.

Take inspiration from *Fallen London*’s short, state-aware episodes and the way a small encounter can belong to a much larger world. Let entries accumulate quietly and make any follow-up available when the player opens the archive or visits the relevant stop. [Failbetter’s writer guidelines](https://www.failbettergames.com/news/fallen-london-writer-guidelines-part-ii) · [Quiet Carriage lore](../lore/README.md)

## Enforce player control in code

- An ordinary session waits for an explicit departure. The app uses a single motion condition for frame subscriptions, distance updates and scene speed. A regression test checks that waiting at the berth keeps distance and speed at zero.
- The journey owns the focus deadline. Notes and scenery are separate, and the renderer receives a read-only scene frame. Tests exercise the countdown while scenery is paused and tasks are completed. A station plate only observes distance, so its placement and length cannot change the deadline.
- At arrival, the journey enters a decision phase. The player chooses to stop for a break or continue. Keep that decision in the journey and its controls as destination art is added.

## How we’ll know it’s working

Test the focus experience and the story separately. Compare a moving journey with a plain timer using the same work and break settings. Record completed work, errors, fatigue, and interruptions separately from enjoyment. For the archive, ask returning players what they remember, whether they can recover a thread after time away, and whether a discovery makes them curious enough to follow it on their own. Start with one optional resumption cue and one short chain of discoveries. [Pilot protocol](../research/2026-12-03-focus-and-journey.md#empirical-evaluation-plan)
