# Focus research and implications for A Quiet Carriage

Research reviewed 3 December 2026. Recommendation: build a pleasant companion that makes starting, continuing and resting easier, while asking for very little attention. Treat the train's changing world as atmosphere, with dramatic speed available by choice. Do not equate a beautiful or engaging app with improved work performance.

This is a targeted literature review, not an exhaustive systematic review or a clinical recommendation. Experimental findings below concern specific tasks/populations. Product proposals are our inferences; none establishes that this app improves focus.

## Evidence and concrete applications

| Intervention | What the research supports | Application to the train | Confidence / limitation |
| --- | --- | --- | --- |
| Short breaks | A meta-analysis of 22 independent samples, N=2,335, found small improvements in vigor and fatigue; overall performance improvement was not statistically significant. Demanding work may need longer recovery. [Albulescu et al., 2022](https://doi.org/10.1371/journal.pone.0272460) | Arrival offers a quiet chance to stop, stand up or look away. Allow continuing without punishment. Later allow break length to vary. | Stronger evidence for well-being than productivity; no universal timing prescription. |
| Systematic study intervals | A study of 87 students compared self-chosen breaks with 24/6 and 12/3 minute schedules. Systematic breaks had mood benefits and appeared more efficient; this was not proof of one optimal interval. [Biwer et al., 2023](https://doi.org/10.1111/bjep.12593) | Keep custom journey lengths and quick ETA adjustment. Offer presets as conveniences; preserve a run-through decision. | Limited population/context; 25/5 is a convention, not a scientifically established optimum. |
| Reduce interruptions | A randomized attention-task experiment found that phone notifications disrupted performance even without interacting with the phone. [Stothart, Mitchum & Yehnert, 2015](https://carystothart.com/publications/attentional-cost-cell-phone-notification/) | No surprise reward popups, modal arrivals or nagging weather alerts. Keep destination/ETA glanceable, controls transient, discoveries waiting until a chosen stop. | Direct evidence concerns personally relevant phone notifications. Applying it to visual events in our app is an inference. |
| Specific next-action planning | Experiments found that making specific plans for unfinished goals reduced their intrusive/interfering effects. [Masicampo & Baumeister, 2011](https://doi.org/10.1037/a0024192) | The notebook can hold one actionable intention before departure and a brief resumption cue before a break. Prefer “draft the opening paragraph” over an unbounded project name. | Evidence is about concrete plans, not proof that any checklist or writing everything down improves focus. |
| Nature exposure | Two experiments reported improvements in directed-attention measures after nature walks or viewing nature pictures. [Berman, Jonides & Kaplan, 2008](https://doi.org/10.1111/j.1467-9280.2008.02225.x) | Quiet landscapes and optional scenic breaks are plausible design choices. Invite looking away or walking during breaks rather than requiring more screen time. | A continuously moving painted train background is not the tested intervention. Do not promise “attention restoration” from the wallpaper. |
| Audio choice | In a controlled study, lyrical music impaired several memory/reading measures; instrumental lo-fi did not credibly improve or impair performance overall. [Souza & Barbosa, 2023](https://doi.org/10.5334/joc.273) | Silence must remain a first-class option. If audio is added, separate ambience/music levels, avoid compulsory vocals and sudden horns, make mute immediate. | Preference and perceived benefit can differ from task accuracy; no evidence here for a universal lo-fi or binaural-beat productivity effect. |

## Dynamic journey without competing with work

The following are design hypotheses, not experimentally demonstrated focus interventions.

**Calm:** slow, predictable movement and an optional fully paused scene. **Rolling:** broad parallax and gradual pace changes, with daylight/weather providing long-term variety. **Express:** explicitly chosen faster flow, stronger near/far separation and restrained foreground speed cues. Keep horizon and UI fixed; no camera shake. None changes ETA or the amount of work expected. These three profiles are implemented in the current prototype; the automatic rolling curve is a first route rhythm, not a route simulation.

Long-term variation should come from coherent regions, weather, changing daylight, distant landmarks and eventual train changes. Avoid a short obvious animation loop or randomized clutter. Rewarding constant checking would work against the app's purpose. Future discoveries should wait quietly until the user visits a station; stopping/continuing should never threaten a streak, punish breaks or gate the train's basic beauty. Those progression ideas are proposals, not shipped features.

A useful division is **ongoing atmosphere** versus **chosen attention**: scenery runs gently while working; route maps, lore, upgrades and elaborate station interactions are available when invited. Express should remain available for enjoyment, while low-motion settings remain easy to reach. We should test both appeal and distraction rather than assuming stimulation is universally good or bad.

## Priorities

1. Preserve the existing custom ETA, optional stop/run-through, independent scenery pause and compact board. Add no unsolicited alerts.
2. Verify Calm/Rolling/Express with users doing real work, including motion-sensitive users. Improve near/far scale before adding effects.
3. Trial a single optional “next action” line and a resumption cue in the notebook. No new persistence layer is needed to test the interaction.
4. Trial optional break suggestions such as stretch/look away/walk, chosen at arrival rather than interrupting mid-leg. Do not require a phone interaction.
5. Add audio only after a small silence-versus-ambience comparison. Keep mute and separate levels from the beginning.
6. Defer gamified pressure, streaks, forced breaks, attention scores and claims of clinically treating ADHD. There is no app-specific evidence supporting them.

## Empirical evaluation plan

Start with a formative study: 6–10 volunteers, two representative task types (reading/writing and repetitive work), two 25–40 minute sessions on different days. Counterbalance order between an ordinary timer/static scene and the moving train with the same duration and alerts. Hold audio, task difficulty, screen size and timer UI as constant as practical. Let people stop if uncomfortable. This small sample finds usability problems; it cannot establish efficacy.

Before each session, record task and a concrete success criterion. Afterward collect completed units and errors where objectively measurable, self-rated concentration/fatigue/enjoyment on the same 1–7 scales, voluntary app checks, interruption count and motion discomfort. Record abandoned sessions and reasons. Avoid treating timer completion or in-app engagement as productivity. Separate “I enjoyed it” from “I did better work.” Use consented observation/manual logs first; no automatic tracking or task-text collection has been added.

Next isolate motion: compare Calm, Rolling and Express in counterbalanced matched sessions. Ask whether speed felt convincing, scenery repeats were noticed, motion attracted unwanted attention, and the ETA was discoverable. Compare paired differences with uncertainty; do not proclaim a winner from a handful of ratings. Decide a larger study's sample size from a predeclared meaningful effect and pilot variability, not an arbitrary target.

Provisional product acceptance: users can start/change/stop a journey without help; no timer drift caused by effects; no forced interruption on arrival; reduced motion discoverable; no reproducible increase in discomfort; rendering stays within the documented resource budget. Any focus-benefit claim needs a separately designed and adequately powered evaluation. Testing and reporting belong in each version's user-testing folder.
