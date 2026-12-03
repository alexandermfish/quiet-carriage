# Project review: parallel foundation and new visual direction

The prototype is now suitable for several bounded work packages in parallel. It remains a single Rust-native application. No web runtime, local server or new persistence layer is needed.

## What changed

`src/app/` separates startup/options, dispatch, debug/world actions and capture. `src/environment/` separates provider I/O, validated/blended weather, solar/lunar calculation and generated cloud layout. GPU setup and short sky/cloud/train/material shaders are separate files. `src/scene.rs` adds an immutable scene snapshot, removing renderer dependencies on mutable app/world state. `src/motion.rs` isolates decorative route rhythm, while notebook data and UI now have their own modules and local events.

The owner’s new painterly direction supersedes earlier pixel-art rules in AGENTS and the art spec. New generated draft landscape/train layers use painted forms and a stronger inked train silhouette. Real native UI uses paper/ink/brass tokens and an embedded serif heading face. Three motion profiles alter decorative pace without changing the independent focus deadline. Research and proposed empirical evaluation are recorded separately from implementation claims.

## Remaining coupling and risks

- Arrivals/debug UI still consumes the coordinator. Extract small view props when the next person works there; the renderer and notebook already demonstrate the boundary. Do not invent a generalized plugin framework to fix two small panels.
- Train image geometry and material masks are one work package. The generated variant moved vertically despite the prompt; normalized axle, glazing and lamp anchors were revised. Future swaps require the same review.
- Shared UI tokens, scene contract, Cargo files and root dispatch remain integration-owned files. Concurrent work requires explicit ownership, branches/worktrees and coordinated contract changes, not merely smaller files.
- Procedural clouds remain an art prototype; they are not finished painted cloud assets. Landscape still mirrors/repeats, although clouds vary by world cycle. More regions, landmarks and route-authored transitions are the next source of genuine visual variety.
- Window interior still uses the older asset. Theme treatment is an initial pass, not a full Disco Elysium/Hades-quality UI production claim.
- Runtime weather adds HTTPS dependencies. The local Windows GNU cross-check is blocked by missing MinGW C compiler for `ring`; native Windows/macOS need CI/runtime testing. This is separate from Rust source checks passing on Linux.
- Thirty-hertz redraw is bounded but not a proven low-end hardware budget. Measure sustained CPU/GPU/frame pacing on target machines before making lightweight/performance claims.

## Recommended independent next packages

Use [the ownership/contracts guide](../engineering/PARALLEL_DEVELOPMENT.md): landscape/interior art; train mechanisms/art; world/weather; route sensation; notes/arrivals usability; focus pilot; platform/resource testing. Keep the core contract stable while those packages proceed. The [focus report](../research/2026-12-03-focus-and-journey.md) recommends preserving optional breaks and low interruption, then testing motion and planning cues rather than adding speculative productivity mechanics.
