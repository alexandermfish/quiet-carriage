# 0.1.0 user evaluation

No formal participant sessions have run. The owner has provided active formative feedback during this implementation; that feedback is recorded below and is not a population usability result.

## Owner feedback and changes

| Observation | Response |
| --- | --- |
| Notepad-only proof was too narrow. | Train view became primary; tasks remain part of the same base surface. |
| Geometric carriage looked poor and the app was unresponsive. | Measured the CPU-heavy renderer; replaced per-frame software drawing with cached GPU image composition. |
| Dense illustrated art was too busy. | Reduced visual density and moved toward pixel art and open scenery. |
| Coarse steam-train pass was too primitive. | User supplied Focus Train as the closer reference: finer pixels, modern rectangular trains and a lovely sweeping landscape. Current art remains pending approval. |
| Muted grading looked antiquated; user asked for happy and bright. | Replaced yellowed cream, petrol/olive and amber with clean white/blue, fresh greens and clear daylight; owner evaluation pending. |
| Flat foreground looked poor; inside view showed track. | Replace the clipped strip/lawn with a complete pixel-art bank; exclude rails/verge from Window. Sunset reference informs later time-of-day art without replacing daytime. |
| Starting train should probably be steam, with later electric/maglev possibilities. | Revise the starting sprite to a practical steam engine and plain rectangular coaches; keep infrastructure/technology progression in brainstorming. |
| Steam engine should look more modern, informed by research. | Reviewed DLM modern-steam material and the proposed 5AT, then revised the sprite with partial casing, integrated cab and a longer profile; references and interpretation retained. |
| Slightly broken seams and an overly generated-looking scene. | Quantize shared tile edges, add a fractional-scale coverage regression, inspect delayed scene positions and simplify landscape texture/contours. Owner identification of the most visible seam remains optional feedback. |
| Window alone was insufficient. | Explicit Window and Outside cameras share the same tasks and motion state. |

## Planned sessions

Aim for 3–5 people who use brief task lists while working, including someone new to the build and a keyboard-focused participant. Record exact candidate/environment and allow 10–15 minutes. Explain that the app is being tested, participation can stop and disposable tasks should be used. Obtain consent for anonymized notes; recording requires separate consent and an agreed access/deletion policy. Keep identities and recordings outside this repository.

Give goals without coaching:

| ID | Prompt | Observe |
| --- | --- | --- |
| USER-01 | “What does this feel like, and what can you do here?” | Scene readability and discovery of the task card/cameras. |
| USER-02 | “Try both views, then settle on the one you'd use while working.” | Camera discovery, response, visual comfort and state continuity. |
| USER-03 | “Add two small tasks; complete one, then change your mind.” | Input, submission and checkbox/label interaction. |
| USER-04 | “Make it comfortable to sit beside another app.” | Motion/pause, layout, scaling, distraction and native controls. |
| USER-05 | “Before closing, tell me what you expect to happen to the list.” | Whether temporary-state messaging is understood. Explain loss before closing. |

Record unaided/assisted/failed, help, rough duration, observations and confidence 1–5 (1 not confident, 5 very confident). Separate participant words from interpretation. Record action/owner and retest for each problem. Small qualitative samples do not establish population success percentages.

| Alias | Candidate/environment | Task | Outcome | Observation/action |
| --- | --- | --- | --- | --- |
| Pending | — | — | — | — |

Formal findings remain pending. These sessions cannot validate wallpaper placement, saved work, timers, focus benefits, narrative progression or long-term usefulness. A positive art reaction does not waive input failures or performance problems.

## Arrivals-board follow-up session

Ask the participant to choose a journey length, depart, revise the estimate with −/+, and explain which time will change when editing “Leg minutes” during travel. Observe confusion rather than coaching. Exercise both continue-without-break and stop-for-break transitions using a short developer-assisted clock; record this assistance. Ask what they expect the train and timer to do when each pause control is used. Check that the notebook reads as a temporary task list and that scenery pace does not imply a shorter ETA. Record board readability and how much it obscures the train. Station skins and day/night lighting are not available for evaluation yet.

## Compact timer follow-up

Ask the participant to find journey controls from the collapsed clock without instruction; record discoverability. Try hover crossings, pin/unpin and F2 with keyboard navigation. Ask whether the compact board feels less intrusive and whether the animated mechanism or doubled pace becomes distracting. Use the debug panel to compare frozen day and accelerated transitions; make clear that tint-only lighting is a development preview, and collect art feedback separately from clock correctness. No new participant session has yet been run.

## Painted journey / focus pilot

Use the [research protocol](../../../research/2026-12-03-focus-and-journey.md). Ask separately whether the scene is pleasant, speed feels convincing, repeated terrain distracts, the board is discoverable and work is easier. Compare Calm/Rolling/Express, inspect motion sensitivity and test keyboard pin/F2 plus hover controls. This has not yet been conducted; do not record automated captures as participant results.
