# Direct-trip state checkpoint · 4 December 2026

This task verifies/repairs the direct focus-leg integration using existing scenery. It does not add Lille arrival artwork, route scheduling, event selection, another city, persistence or new asset approval.

Two app-level regressions failed before the fixes:

- A frame at the authoritative focus deadline still integrated residual scenery speed before a delayed `ClockTick` arrived. The fixture moved from travel 114.33612688245303 to 114.3814232199815 rather than staying parked.
- If an ETA-edit action discovered an already expired leg, arrival did not clear the internal speed through the usual clock-notification path. Starting the next leg exposed speed about 1.99995 instead of zero, despite retaining the current position.

Frames now consult the existing journey deadline/pace before decorative distance integration and clear speed/last-frame time at its cutoff. The separate clock notification still owns countdown/progress/phase mutation. Frame rate and accelerated daylight therefore do not consume focus time. A genuinely new departure from Ready/Decision/AtStation clears residual speed and scenic-stop state before easing from standstill; it preserves accumulated scenery distance and consumed London-departure state. An invalid departure during an existing leg does not gain this reset.

A longer integration sequence covers platform departure, country transition, ETA extension and reduction without progress rewind, focus pause with five seconds remaining, a separate gradual scenic hold, world-time continuation, arrival while held, and explicit timer reset. Reset returns the focus booking to Ready with progress zero and the booked duration, clears the scenic hold and speed, and leaves current scenery/geography, the immutable route and temporary note/completion state intact. It is a focus-clock reset, not a teleport to London or a new route-selection command. A pause/reset in the existing city transition retains that presentation state; a completed London exit remains consumed for this visit.

Actual verification:

- PASS: `cargo test --offline --locked app::tests:: -- --nocapture`, 19 app tests. The two new regressions first failed on the old code, then passed after the fixes; a third full trip sequence passed. Existing timer/frame independence, scenic braking, delayed ticks, long-leg pace, map keyboard messages, notes and weather/daylight tests remain green.
- The coordinator `finish` independently runs formatting, all-targets warning-free Clippy/tests and the locked offline release build. Final results and exact source/build hashes are recorded under `test-results/loops/direct-trip-delivery-pass-2026-12-04/direct-trip-state/attempt-1/` and in the consolidated handoff after it returns.
- NOT_TESTED: actual native keyboard/pointer delivery of these sequences, a complete real-time ride, thirty-minute visual repetition, platform/destination arrival art and native performance/resource acceptance. These are deterministic app/model checks; message delivery in tests does not substitute for human native interaction. Existing still captures concern earlier candidates and are not claimed as new runtime evidence for this change.

Changed runtime files: `src/app/update.rs`, `src/app/tests.rs`. Added this checkpoint and clarified the existing focus-mechanics/route-timeline contracts. No image-generation calls, active asset changes, roadmap changes, subagents, commits or pushes. The next independent task is the reproducible native capture harness; pending art choices remain separate.
