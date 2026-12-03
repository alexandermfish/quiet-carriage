# Development handoff — 3 December 2026

## Owner feedback and direction

Foreground/background look solid: preserve the painterly direction. **Clouds are rejected and are the first priority. Train is serviceable, but needs improvement next.** Overall art is not approved. Continue toward painterly scenery, a strong semi-minimal Hades-informed train, and tactile literary Disco Elysium/Hades-informed UI. “Less AI-looking” applies to every art decision.

## Accomplished

- Rust-native Iced/wgpu app with Outside and Window cameras; Window hides exterior rails/train. Temporary scene-integrated to-do list.
- Compact destination/ETA board, hover/pinned controls, custom 1–240 minute journeys and ±5-minute revisions. Arrival offers a break or continuing without one. Focus deadlines are independent of scenery and world time.
- Painted landscape/foreground, graphic modern-steam train, distance-driven wheels/rod, initial ink/paper/brass UI and embedded serif headings.
- Bounded GPU material renderer with reused textures, broad surface normals, sun/moon lighting and glazing/lamp emission. Calm/Rolling/Express vary decorative speed. Debug includes time scrub/acceleration, pace and lighting inspection; on by default, disable with `--no-dev`.
- London/Rome weather anchors, seasonal daylight, approximate lunar positions, asynchronous Open-Meteo observations, blended weather and stale/offline status. Live requests succeeded. Current weather is not a forecast under accelerated time.
- Split app/world/render modules, immutable `SceneFrame`, separate notebook data/local events and pure motion model. [Parallel contracts](PARALLEL_DEVELOPMENT.md) define ownership and shared integration files. Arrivals/debug view props remain a contained extraction.

## Research handoff

| Request | Finding / reference |
| --- | --- |
| Actual focus interventions | [Evidence report and pilot](../research/2026-12-03-focus-and-journey.md): optional breaks, low interruption and concrete next-action planning are useful candidates. No universal ideal Pomodoro duration or app-specific focus benefit established. Nature/audio/motion claims need qualification and testing. |
| Low-cost lighting / time / speed | [Technique research](../reviews/2026-12-03-time-of-day-and-speed.md), followed by [implemented material/weather approach](../reviews/2026-12-03-material-lighting.md). Reused 2D textures, analytic normals/emission and parallax avoid full 3D or hourly sprite sets. Baked painted lighting remains a limitation. |
| Modern steam | [Primary-source review](../reviews/2026-12-03-modern-steam-reference.md): functional modernization and partial streamlining can retain steam identity. Current train is fictional; improve its steam character without decorative steampunk clutter. |
| Structure / parallel work | [Current review](../reviews/2026-12-03-parallel-foundation.md). World/weather, landscape, train, UI, motion and evaluation can proceed separately once shared contracts are agreed. Train art and its UV masks belong to one work package. |

## Next, in order

1. **Cloud art:** replace the artificial/repetitive lobe appearance with composed painted masses, varied silhouettes and convincing light/shadow planes. Preserve coverage/wind/lighting controls and bounded cost. Review noon, twilight, night and rain at native scale; avoid merely softer blobs.
2. **Train:** strengthen silhouette, modern-steam identity and deliberate material planes. Update wheel/glazing/lamp anchors with any sprite change; inspect multiple wheel phases and emission masks.
3. **Cohesion:** repaint the older Window interior; refine UI feedback, contrast, hover/F2/Tab and resize behaviour. Keep the board compact. Station-specific themes remain TODO.
4. **All-day variety:** authored landscape variants/landmarks and coherent region transitions. Terrain still mirrors/repeats. Strengthen speed through near/far flow and chosen Express sections; preserve Calm/pause and avoid forced interruptions.
5. **Validation:** native macOS/Windows, sustained CPU/GPU/frame pacing, input/accessibility and suspend/recovery, then the counterbalanced focus pilot. Measure work output/errors separately from enjoyment. Trial optional next-action/resumption cues before adding speculative productivity mechanics.

## Checkpoint evidence and limits

Linux release build, formatting, warning-free Clippy and **30 tests pass**; six native captures inspected. Short samples: about **97 MiB RSS**, paused clock **0.5%**, Rolling **10.0%**, Express **10.2%** of one CPU core. These are screening results, not all-day/low-end acceptance. [Versioned results](../testing/releases/0.1.0/RESULTS.md).

Native Windows/macOS and participant testing have not run. Windows GNU cross-check is blocked locally by missing MinGW C compiler for `ring`; native CI matrix is configured. Clouds remain rejected; train needs refinement. No persistence, desktop wallpaper host, audio, progression/upgrades, route map or space travel is delivered; lore/brainstorm entries are not shipped features.

Run `cargo run --release --locked`; F3 toggles debug, F2 pins arrivals controls. Cached local checks use `CARGO_HOME=/tmp/quiet-carriage-cargo` with `--offline --locked`. Art prompts/provenance remain in `assets/art/`.

Remote design additions for optional Viceroy integration, towns and multiple recurring trains were preserved during integration. They remain later design scope, not authorization to add persistence or replace the current Rust-only/single-surface milestone. Platform test coverage retains Hyprland/KDE and later GNOME/X11.
