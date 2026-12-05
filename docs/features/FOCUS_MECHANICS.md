# First journey: focus and mechanics contract

Recorded 4 December 2026. This is the implementation contract for the first bounded development run. It follows the [product philosophy](../product/PHILOSOPHY.md), [focus review](../research/2026-12-03-focus-and-journey.md) and owner direction. It does not claim improved productivity from the app.

## Evidence and hypotheses

| Basis | Finding and limitation | First-journey decision |
| --- | --- | --- |
| [Albulescu et al., 2022](https://journals.plos.org/plosone/article?id=10.1371/journal.pone.0272460) | Micro-breaks had small beneficial effects on vigor/fatigue; the overall performance effect was not significant. This does not prescribe a universal 25/5 schedule. | Preserve adjustable focus durations and an optional break/continue choice. A scenic stop is voluntary and separate from a timer pause. |
| [Leroy and Glomb, 2018](https://doi.org/10.1287/orsc.2017.1184) | A ready-to-resume intervention mitigated attention residue in the studied interruption conditions. An app notebook prompt is an application hypothesis. | Queue one optional next-action/resumption cue for a later contained experiment. Do not make it a compulsory departure screen. |
| [Stothart et al., 2015](https://carystothart.com/publications/attentional-cost-cell-phone-notification/) | Personally relevant phone notifications disrupted an attention task even without interaction. Generalizing this to background scenery needs testing. | Keep discoveries quiet and the map optional. No surprise modal, reward alert or mandatory interaction mid-leg. |
| Owner direction | Five-minute distant views, convincing parallax, seamless terrain, varied routes and stopping to look are desired experience. Their focus benefit is untested. | Default scenic-event lifespan is 300 unpaused presentation seconds. Keep slow distant forms, quiet intervals and finite landmarks. Test appeal and distraction separately. |

## Implement now

1. **Know where the train is.** An optional map shows the selected endpoints, one line and a progress marker. London → Lille is the first direct route; names and universe-specific links come from the [map file](ROUTE_MAP.md). Open/close it from the board and keyboard; closing leaves the running timer alone. Progress follows the focus leg, remains monotonic when ETA changes, resets for a new leg and reaches the destination at arrival. A timer pause holds progress. A scenic stop holds scenery while the independent focus leg/map can continue; the map expresses leg completion rather than simulated geographical distance.
2. **Stop to look.** A dedicated scenic stop eases speed down to a standstill, preserving distance throughout braking. Resume eases speed up from there. Wheels, rod and track use the same integrated motion. Keep the existing immediate scenery pause for reduced-motion/debug use. Neither action changes the focus deadline. Ready, arrival and station break remain stationary.
3. **Establish finite event timing.** Provide a pure testable timing rule for a selected event, with a 300-second default, no countdown during a scenic hold, no repeat after completion and no event when the available interval is too short. This foundation does not pretend the event artwork or route composition is already integrated.
4. **Preserve existing behavior.** Notes stay temporary and literal, debug retains one disable flag, and weather/world clocks remain independent. Route art, broad random-event selection, persistence, desktop hosting, audio, next-action prompts and a destination platform are separate queued work.

## Direct-trip integration clarification · 4 December 2026

The focus deadline cuts off scenery integration even if its low-frequency clock notification is late. Render frames may read that deadline but do not mutate focus remaining/progress; world and weather clocks remain independent. A new focus leg starts decorative acceleration from zero at the current scenery position, with the London exit still consumed after it has passed. Reset resets the focus booking/progress and scenic hold, preserving scenery distance/current transition, the selected route and temporary notes. It does not rewind geography or select another destination. The distinct Lille arrival scene remains unimplemented. [Regressions and verification](../testing/releases/0.1.0/DIRECT_TRIP_CHECKPOINT.md).

## Acceptance and honest limits

- State tests cover ETA extension/reduction, delayed ticks, focus pause versus scenic stop, a new leg and exact arrival. Motion tests cover finite braking, nonnegative speed and continuous distance on resume. Event tests cover a full five-minute duration, holds and a short leg.
- Run format, Clippy, all Rust tests and release build on the actual candidate. Record native capture commands and inspect the map with train/UI at normal scale. Verify keyboard toggling and a full moving ride on the native window where available; label missing checks NOT_TESTED.
- Seamless joins and low repetition are visual acceptance gates. Pixel-boundary tests cannot approve landscape composition. A later art packet must show intended normal/mirrored joins, several repeats in motion, event entrance/middle/exit and wide/tall crops.
- Evaluate focus separately: counterbalance plain timer/static scene and moving train with matched task/duration. Record work units/errors, fatigue, enjoyment, voluntary checking and discomfort separately. The existing 6–10-person formative protocol can identify usability problems; no participant findings exist yet. Stop or revise a feature if unwanted checking or discomfort increases, even when participants like its appearance.
