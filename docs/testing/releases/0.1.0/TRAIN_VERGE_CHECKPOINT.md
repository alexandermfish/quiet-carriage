# Train drift and passing verge checkpoint · 4 December 2026

The owner clarified that the train should drift **more noticeably**. Its travel-driven
X offset now combines amplitudes20+4px at periods240/630, bounded to±24px. All sprite,
wheel, rod and lamp coordinates continue through the existing shared bounds and
relative wheel phase. No focus/daylight/wind clock is borrowed for the motion.

London country now has one sparse close grass pass: a compiled regional TOML
profile, independent immutable world cells, 230logical px/travel-unit displacement
(2.57× track), and a maximum of two visible quads. A deterministic thirty-minute
placement simulation leaves more than80% of the reference crop clear. This is
placement testing, not long-ride visual acceptance. Original proportions and leaf
tips are retained; the foot sits below the crop and leaves clear the mechanism
at the minimum600px viewport height. UI draws above the vegetation.

## Artwork and native evidence

[Draft packet and exact prompt](../../../../assets/art/scenery/london-country/candidates/passing-verge/batch-001/README.md):
one built-in generation, zero repairs, one unused repair within this task's two-call
limit. Original1536×1024 RGBA copied unchanged to a versioned runtime export;
6MiB decoded. Inspected original and light/dark composites: complete asymmetric
leaf tips, clean margins, no visible matte. The base is somewhat flat/leafy and
is deliberately cropped below frame. No owner approval is inferred.

[Still captures](../../../../test-results/screenshots/2026-12-04-train-verge-native/captures.json):
pass, quiet gap, night and full clouds inspected. Grass is visibly close, below
wheels and under controls. The train moves roughly32px between sampled beginning
and end positions without changing rail contact. Forty actual native frames span
24.262seconds, travel203.829…304.424. Frames0/5/6/20/39 inspected;5→6 shows the first
clump crossing from right to left, with a clear view before/after. This is sampled
motion, not a smooth full-frame-rate recording. All actual captures are931×987.

Three paused native frames are byte-identical, travel217.157828315/speed0. Native
scenic braking was NOT_TESTED: an attempted capture used `--capture-stop-distance`,
which ends recording rather than braking and correctly exited after two frames.
Existing app scenic-stop tests verify the independent state behavior.

[Measurements, binary and frame hashes](../../../../test-results/loops/sky-motion-pass-2026-12-04/verge-measurements.json).
The moving/paused sequence precedes a zero-probability boundary guard fix; it uses
the same active0.75 profile. Final native default-pixel equivalence is recorded
separately. [Final stills](../../../../test-results/screenshots/2026-12-04-train-verge-final/captures.json).

## Verification and remaining work

85Rust tests passed before the final boundary guard; focused verge tests passed
after it. The coordinator fixed gate records final fmt, Clippy, all85tests and
release build against the current candidate. Python24asset/6capture tests pass.
[Run and actual check logs](../../../../test-results/loops/sky-motion-pass-2026-12-04/run.json).

Native1440p, requested landscape crops, live resize/input/scenic braking,
full-frame-rate movement,30-minute visual repetition and performance remain
NOT_TESTED. Wider vegetation/cloud variety, tree passes and completed overlapping
terrain edges remain separate work. No route, roadmap, persistence, old-budget
reset, editor/API switch, subagent, commit, push or resumed scheduler.
