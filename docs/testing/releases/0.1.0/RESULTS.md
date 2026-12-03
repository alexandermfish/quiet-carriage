# 0.1.0 parallel foundation / painted journey results

Recorded 3 December 2026. Internal prototype candidate; owner art approval, participant testing and platform release acceptance remain pending. The [compact checkpoint](COMPACT_CHECKPOINT.md) and older evidence describe earlier binaries.

## Verification

| Check | Result / limits |
| --- | --- |
| Formatting / lint / build | PASS: fmt, all-targets warning-free Clippy, Linux release build |
| Rust tests | PASS: 30 tests, including timer/scene separation, pause/resume, stop/run-through, weather validation/stale replies, daylight/astronomy, deterministic cloud bounds, seams, material shader validation, motion bounds and immutable scene sampling |
| Native captures | PASS launch/capture: [noon](evidence/painted-noon-linux.png), [twilight + controls](evidence/painted-twilight-linux.png), [night / wheel phase](evidence/painted-night-linux.png), [Window](evidence/painted-window-linux.png), [rain/debug](evidence/painted-weather-linux.png), [Express](evidence/painted-express-linux.png). Visually inspected; diagnostic pin does not test native hover or keyboard focus. |
| Public weather provider | PASS real London and Rome requests; [recorded replies](evidence/weather-provider-live-linux.json). Current observations, not future weather during acceleration. |
| CPU / RSS screening | About 97MiB RSS. 2s warmup + 10s each: paused clock-only 0.5%, Rolling 10.0%, Express 10.2% of one CPU core. [Exact RSS, conditions and binary hash](evidence/parallel-painted-resource-linux.json). No GPU/frame-time, sustained soak or controlled target-hardware acceptance. Moving is around/above the provisional <10% CPU target. |
| Windows / macOS | Native runtimes NOT RUN. Local Windows GNU cross-check blocked by absent `x86_64-w64-mingw32-gcc` required by HTTPS dependency `ring`; [raw prior attempt](evidence/weather-checks-linux.json). Earlier pre-weather Windows checks do not cover this candidate. Native CI workflow exists but was not dispatched here. |
| User testing | NOT RUN. [Protocol](USER_TESTING.md) and [focus pilot](../../../research/2026-12-03-focus-and-journey.md) are proposals, not participant results or evidence of improved productivity. |

[Check commands and output](evidence/parallel-painted-checks-linux.json), [capture commands and binary hash](evidence/parallel-painted-captures-linux.json), [source / asset / executable manifest](evidence/parallel-painted-candidate.json). Captures 1876×987 physical pixels on the Linux Wayland desktop. Do not compare these CPU numbers as a controlled A/B against differently sized historical captures.

## Delivered and practical limits

Renderer consumes an immutable `SceneFrame`; notebook has data/local-event boundaries; pure motion module supports Calm/Rolling/Express without revising ETA. [Parallel work guide](../../../engineering/PARALLEL_DEVELOPMENT.md) names owners, integration files, contracts and focused checks. Arrivals/debug still read coordinator state and can be extracted in their own work package.

Painted landscape/foreground and graphic train variants replace three active inputs; originals remain provenance. Linear sampling, continuous cloud silhouettes, smoother boiler normals and painted wheel texture rotation support the new direction. UI uses embedded serif headings and ink/paper/brass styling. Window camera still excludes rails/train. The window interior is the older artwork; clouds remain procedural drafts and terrain still mirrors/repeats. Some generated edges/material regions need further art refinement. No claim of finished Hades/Disco Elysium production quality or owner acceptance is made.

Native click/hover/Tab order, touch, reduced-motion discoverability, minimum-size input usability, suspend/recovery and all-day resource/frame pacing remain manual/platform checks. No persistence, desktop wallpaper host, route/progression simulation or audio has been added. Real focus benefits remain untested.
