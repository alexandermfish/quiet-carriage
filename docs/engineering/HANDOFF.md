# Development handoff

## Scheduled continuation · 4 December 2026

At the owner's request to leave the project working for a few hours, a local current-chat scheduled continuation is active: `quiet-carriage-bounded-pipeline-pass`, every 15 minutes for at most 12 scheduled continuations. Its work window ends at **04:20 Europe/London on 4 December 2026**. The desktop app and machine must stay running. This is a scheduler invoking the agent session; the repository ledger itself still does not execute models.

The validated [pass plan](../../tools/loops/asset-pipeline-pass.json) is initialized at `test-results/loops/asset-pipeline-pass-2026-12-04`. It permits four tasks and two attempts each: a production-manifest validator, one existing downland-set runtime binding, a Lille regional brief with no generations, and a small daylight cloud-family review packet capped at three candidates plus one repair. The first task is pending for the scheduled runner. The older first-journey run and its completed evidence remain unchanged.

Follow `tools/loops/SKILL.md`. Preserve the current working tree, work serially, verify actual outputs and stop for owner art decisions while allowing independent tasks to proceed. No bulk generation, active-cloud replacement, asset deletion, roadmap expansion, editor installation, subagents, commits or pushes are included. Stop early when remaining work is complete, owner-gated or blocked; record evidence and disable the scheduled continuation when finished or expired. Permission/tool limitations must be recorded rather than bypassed. This entry records setup, not a claim that the four tasks have run.

## Current checkpoint · 4 December 2026 · route foundations and loops

The first playable direction is now **London → Lille**, superseding the earlier Bellweather prototype endpoint. A JSON [map file](../features/ROUTE_MAP.md) supplies place names, real-city/asset-set mappings and directed links per universe. The board and optional F4/Esc progress diagram read an owned selected leg. A later-universe fixture proves an inserted station can replace a direct connection; production still contains only the direct route.

Scenic stopping now brakes over four moving seconds and resumes gradually without changing the focus deadline. Progress stays monotonic through ETA revisions. A pure five-minute event timer is tested; live event scheduling and new event artwork remain unimplemented. [Current checkpoint and verification limits](../testing/releases/0.1.0/ROUTE_MECHANICS_CHECKPOINT.md).

[Development loops](LOOPS.md) coordinate bounded research, Rust mechanics, owner-reviewed artwork and rejected-draft cleanup within the current agent session. They do not run unattended after that session ends. The first run is bounded to its two started tasks. Subsequent feedback on its capture prompted two generated country depth drafts and a renderer correction: no mirrored ridge, independent far/middle travel and same-orientation edge overlaps. Originals and exact prompts are retained; no new art is owner-approved and no project assets were deleted.

Next work is a native depth/seam review, then the missing Lille regional brief/destination composition packet, owner selection, arrival integration and full native ride/resize/accessibility testing. The direct trip is not yet polished. Read the [artwork management and precise-editing assessment](../art/ARTWORK_TOOLING_REVIEW.md) before adding tools: the checkout currently contains flattened PNG art without layered masters. The [Octopath/Spiritfarer comparison](../art/DEPTH_LIGHTING_REVIEW.md) proposes one measured lighting scene. [Proposed improvements](../features/PROPOSED_IMPROVEMENTS.md) remain outside the roadmap, including a weather-informed authored cloud library; no encounter, upgrade, cloud-library or universe-progression runtime was added.

The [pipeline review](../reviews/2026-12-04-asset-pipeline.md) recommends proving one editable repair/export/native-review path before producing the whole Lille kit. The [cloud brief](../art/CLOUD_LIBRARY_PROPOSAL.md) records actual inspection of the Reservoir and downland studies: large sculpted painterly banks, broad warm/cool planes and deliberate empty sky. Current clouds do not meet that target.

## Previous checkpoint · 4 December 2026 · London exit

### Next

1. Build a small, optional route map with two points. Use **London** as the prototype origin and **Bellweather** as the destination. Show one connected line from the arrivals board. Keep the map schematic, easy to close and independent of the focus clock. Finish when it can be opened and closed from the board with the keyboard during a leg.
2. Run a complete native ride from the platform, through the 30-second city exit and fade, to the Bellweather arrival decision. Confirm that scenery pause holds the city and the focus countdown keeps running. Log the platform, transition and resize checks.
3. Give Bellweather a distinct destination platform using its Bath-derived architecture. Keep route choices, branches, persistence and native desktop hosting in the roadmap.

### What’s in the build

- Outside is the single playable view. A normal launch waits at the London-inspired platform for an explicit **Depart** action. Use the arrivals board or press **F2** to pin its controls.
- The London shed and approach span 4352 logical pixels. The near platform covers the rails and lower wheels, then gives way to a grass-free rail bed. Platform and rails stay registered. Shed and city artwork scroll more slowly.
- After the platform, the train spends 30 seconds of scenery motion among warm-brick London terraces and a larger railway building. The scene fades down over one second, switches at black, and fades up over one second in open country. The board and notebook remain visible. Pausing scenery holds the sequence without extending the focus leg.
- Use the slate one-coach mechanical train for crisp railway forms and the Reservoir Branch study for broad scenery and restrained brush detail. The warmer London scene is the current station application. Unused references were removed from the working tree. [Current art references](../art/references/README.md) · [London brief](../art/regions/london/ASSET_GENERATION.md#station)
- The renderer receives a read-only scene frame. The focus clock owns its deadline, and the London exit only advances during scenery motion. Keep that separation when the route map is added.

### Reproduce the checkpoint

Run `cargo run --release --locked`. Press **F3** to toggle developer controls. For fixed Windows or Linux captures, use `--no-dev --paused --scene-time POSITION --capture PATH`. Positions `0`, `12`, `60`, `89`, `90`, `91` and `100` sample the berth, bays, city, fade down, full black, fade up and open country. Diagnostic positions after the platform sample the sequence using nominal pace. Ordinary travel uses elapsed moving time.

Windows MSVC debug build and all 34 Rust tests passed, including the city timing and pause regression. Inspected native 1120 × 720 captures of the platform, shed exit, warmer city, black transition and open country. At full black, the title, notebook and arrivals board were still visible.

The two-point map is still queued. The prototype arrival decision still uses the current scene. Full native accessibility, resize, sustained performance, complete route and macOS checks remain open.

## Previous checkpoint · 3 December 2026

### Owner feedback and direction

Foreground/background look solid: preserve the painterly direction. **Clouds are rejected and are the first priority. Train is serviceable, but needs improvement next.** Overall art is not approved. Continue toward painterly scenery, a strong semi-minimal Hades-informed train, and tactile literary Disco Elysium/Hades-informed UI. “Less AI-looking” applies to every art decision.

### Accomplished

- Rust-native Iced/wgpu app with Outside and Window cameras; Window hides exterior rails/train. Temporary scene-integrated to-do list.
- Compact destination/ETA board, hover/pinned controls, custom 1–240 minute journeys and ±5-minute revisions. Arrival offers a break or continuing without one. Focus deadlines are independent of scenery and world time.
- Painted landscape/foreground, graphic modern-steam train, distance-driven wheels/rod, initial ink/paper/brass UI and embedded serif headings.
- Bounded GPU material renderer with reused textures, broad surface normals, sun/moon lighting and glazing/lamp emission. Calm/Rolling/Express vary decorative speed. Debug includes time scrub/acceleration, pace and lighting inspection; on by default, disable with `--no-dev`.
- London/Rome weather anchors, seasonal daylight, approximate lunar positions, asynchronous Open-Meteo observations, blended weather and stale/offline status. Live requests succeeded. Current weather is not a forecast under accelerated time.
- Split app/world/render modules, immutable `SceneFrame`, separate notebook data/local events and pure motion model. [Parallel contracts](PARALLEL_DEVELOPMENT.md) define ownership and shared integration files. Arrivals/debug view props remain a contained extraction.

### Research handoff

| Request | Finding / reference |
| --- | --- |
| Actual focus interventions | [Evidence report and pilot](../research/2026-12-03-focus-and-journey.md): optional breaks, low interruption and concrete next-action planning are useful candidates. No universal ideal Pomodoro duration or app-specific focus benefit established. Nature/audio/motion claims need qualification and testing. |
| Low-cost lighting / time / speed | [Technique research](../reviews/2026-12-03-time-of-day-and-speed.md), followed by [implemented material/weather approach](../reviews/2026-12-03-material-lighting.md). Reused 2D textures, analytic normals/emission and parallax avoid full 3D or hourly sprite sets. Baked painted lighting remains a limitation. |
| Modern steam | [Primary-source review](../reviews/2026-12-03-modern-steam-reference.md): functional modernization and partial streamlining can retain steam identity. Current train is fictional; improve its steam character without decorative steampunk clutter. |
| Structure / parallel work | [Current review](../reviews/2026-12-03-parallel-foundation.md). World/weather, landscape, train, UI, motion and evaluation can proceed separately once shared contracts are agreed. Train art and its UV masks belong to one work package. |

### Next at that checkpoint

1. **Cloud art:** replace the artificial/repetitive lobe appearance with composed painted masses, varied silhouettes and convincing light/shadow planes. Preserve coverage/wind/lighting controls and bounded cost. Review noon, twilight, night and rain at native scale; avoid merely softer blobs.
2. **Train:** strengthen silhouette, modern-steam identity and deliberate material planes. Update wheel/glazing/lamp anchors with any sprite change; inspect multiple wheel phases and emission masks.
3. **Cohesion:** repaint the older Window interior; refine UI feedback, contrast, hover/F2/Tab and resize behaviour. Keep the board compact. Station-specific themes remain TODO.
4. **All-day variety:** authored landscape variants/landmarks and coherent region transitions. Terrain still mirrors/repeats. Strengthen speed through near/far flow and chosen Express sections; preserve Calm/pause and avoid forced interruptions.
5. **Validation:** native macOS/Windows, sustained CPU/GPU/frame pacing, input/accessibility and suspend/recovery, then the counterbalanced focus pilot. Measure work output/errors separately from enjoyment. Trial optional next-action/resumption cues before adding speculative productivity mechanics.

### Checkpoint evidence and limits

Linux release build, formatting, warning-free Clippy and **30 tests pass**; six native captures inspected. Short samples: about **97 MiB RSS**, paused clock **0.5%**, Rolling **10.0%**, Express **10.2%** of one CPU core. These are screening results, not all-day/low-end acceptance. [Versioned results](../testing/releases/0.1.0/RESULTS.md).

Native Windows/macOS and participant testing have not run. Windows GNU cross-check is blocked locally by missing MinGW C compiler for `ring`; native CI matrix is configured. Clouds remain rejected; train needs refinement. No persistence, desktop wallpaper host, audio, progression/upgrades, route map or space travel is delivered; lore/brainstorm entries are not shipped features.

Run `cargo run --release --locked`; F3 toggles debug, F2 pins arrivals controls. Cached local checks use `CARGO_HOME=/tmp/quiet-carriage-cargo` with `--offline --locked`. Art prompts/provenance remain in `assets/art/`.

Remote design additions for optional Viceroy integration, towns and multiple recurring trains were preserved during integration. They remain later design scope, not authorization to add persistence or replace the current Rust-only/single-surface milestone. Platform test coverage retains Hyprland/KDE and later GNOME/X11.
