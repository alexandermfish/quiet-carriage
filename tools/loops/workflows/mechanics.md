# Mechanics development loop

Read the task contract, feature direction and affected engineering contracts. Write the expected behavior before editing; choose the smallest usable change. Keep focus deadlines, scenery motion and world/weather clocks independent. No app task persistence is authorized.

Implement in Rust. Preserve integrated scenery distance through pace changes. A scenic stop brakes the scenery, wheels and rods together and eases back into motion when resumed. It holds a scenic event at standstill while the focus countdown continues. Route progress must not rewind after ETA changes. Events typically last 300 unpaused presentation seconds; short legs can skip optional events.

Add meaningful tests for the new behavior. Run focused tests first. `finish` runs formatting, all-targets Clippy/tests and a release build with locked dependencies. In this environment it uses the cached Cargo home offline. A failed gate returns the task for repair within its attempt budget.

For visual/native behavior, run the app or captures and inspect the actual output when available. Record exact commands, build/asset identities and limits in the checkpoint. A screenshot does not prove keyboard usability, a full ride or five minutes of presentation. Mark those checks NOT_TESTED when unavailable. Passing code gates does not approve artwork or establish focus benefit.

New visual deliverables also use the [quality contract](../../../docs/engineering/QUALITY_LOOPS.md): fixed references, candidate hashes, every required criterion and precise review evidence. Review after implementation, then repair the named defect within the existing attempt budget. Fixed code checks remain required alongside quality review. A missing native/integration check cannot be counted as passing, and leaf completion does not accept the assembled journey.
