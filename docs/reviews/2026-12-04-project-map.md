# Project map and instruction review

4 December 2026. The owner requested a high-level explanation of the project and application of the preceding suggestions for reducing unnecessary agent context and work.

## Assessment

The current code has useful boundaries between focus deadlines, decorative movement, world time, asynchronous weather and rendering. Keep the single Rust package and immutable scene snapshot. The Python tools support development and evidence collection; they are not another application backend or a self-running agent service.

The principal integration gap is the continuous trip. Route names and topology are configurable, but London/country presentation and destination arrival artwork are not a complete general route renderer. Finite scenic-event timing exists without a complete discovery system. Arrival/debug widgets also still read application state directly. These are implementation limits, not reasons to add another framework during this documentation task.

The old architecture page described four/five textures, an active Window camera, coasting at pending arrival decisions and obsolete pace values. Current source instead supports a variable texture set, Outside only, held arrival decisions and 1.2×/2.4×/3.2× developer paces. The refreshed [project map](../engineering/ARCHITECTURE.md) explains the current modules and boundaries, including asset binding, authored composition, capture tooling and development loops.

## Changes

- Reduced root `AGENTS.md` from 810 to 516 whitespace-delimited words (about 36%). This is a text-size comparison, not a measured token or billing reduction.
- Moved the full city procedure to the [regional workflow](../art/regions/README.md#city-asset-workflow), retaining real place IDs, primary research, both directions, inventories, provenance and moving-scene checks.
- Added bounded task scope, selective reading, reuse of existing context and proportionate verification. Required integration/release checks and human art/testing checkpoints remain.
- Put area navigation before checkpoint references in the [documentation index](../README.md). Kept lasting guidance in existing area documents and the root README unchanged.

## Verification scope

Reviewed the current working-tree entry points, application dispatch/subscriptions, journey/route code, scene contract, art loading, material upload path, tool entry points and CI configuration. Existing unit tests informed the description but were not executed for this documentation-only change. This is a structural review, not a complete bug, performance or release audit.

Validation passed: all 103 local Markdown targets/anchors across the six edited documents resolve, and the scoped `git diff --check` reports no whitespace errors. The moved city requirements were compared with the pre-edit working copy. No runtime, artwork, automation or task-ledger changes are part of this review; native acceptance and owner art decisions remain separate work.
