# Proposed improvements for review

Captured 4 December 2026. These are candidates for a later roadmap review, not approved milestones or instructions for the development loops to implement them. Keep the current work on the configurable map and one polished **London → Lille** trip. Promote individual proposals only after an explicit owner decision.

## A quiet, useful railway map

Extend the small progress diagram into a legible station network with a clear “you are here” marker. Show the current leg, next stop and available connections before adding decorative complexity. The [map-file contract](ROUTE_MAP.md) already separates names, real-city mappings, links, universe topology and asset-set references. Later layouts and event markers should use those stable IDs.

Some stations could carry subtle markers for an upgrade opportunity, a crew encounter or something strange. Markers describe opportunities; they do not require immediate attention. Reaching a station can make an encounter eligible, while opening it remains the player's choice. Ordinary arrivals and breaks continue without reading or dismissing it.

Before implementation, specify arrival versus passing-through triggers, prerequisites such as universe/earlier discovery/installed equipment, repeat rules, and how pending encounters survive leaving the app. Keep eligibility, presentation and applying a chosen outcome separate. Test that delayed ticks, ETA changes and reopening a panel cannot grant the same outcome twice. No event registry, rewards or encounter queue is implemented yet.

## Very passive travel, brief engagement

Aim for long stretches where watching or interacting is unnecessary, with occasional short, worthwhile choices at stops. An upgrade offer or strange finding should be easy to read, defer or leave. Avoid surprise modals, notification sounds, expiring rewards, streak pressure and a growing queue of chores. A missed sighting can leave a quiet record for later, once an archive is designed.

Separate scenic sightings from station encounters. A distant scenic event normally lasts **five minutes of unpaused presentation**; an upgrade offer need not vanish after five minutes. The [scenery timing direction](ROUTE_TIMELINE.md) covers distant parallax, finite landmarks and quiet intervals. Interaction frequency and reading length need a small prototype and focus/usability review, rather than a new reward system now.

## A universe that expands between stops

Later universe iterations could replace a direct connection with two or more legs through a new city. The current map loader supports explicit topology snapshots and rejects a link removed from the selected universe. Future progression still needs a design: when the universe changes, what the traveller remembers, what becomes visible, and where a saved journey resumes. Change topology at a station, never underneath a travelling train.

## Animation refinement loop

After the direct trip works, use the [planned animation workflow](../../tools/loops/workflows/animation.md) to refine departure, cruise, braking, standstill and resumption. Give the train weight through coordinated speed, wheels, rods and rail contact. Preserve exact asset revisions and anchors; compare native clips before and after. Avoid arbitrary shaking or bobbing as a substitute for convincing movement.

## Weather-informed cloud library

Replace the current procedural cloud silhouettes with selection from an eventually large, curated library of authored cloud assets. This is a proposal for runtime asset selection, not per-frame image generation. Record asset provenance, clean alpha, cloud family, visual coverage, altitude/depth and compatible weather. Build a small coherent approved set first to validate the system before expanding its variety.

Use the route's real-world region/weather anchor to select eligible cloud families and coverage, with regional/seasonal variation where supported by the weather data. Keep selection stable for a sustained interval, avoid obvious duplicates, and blend changes as weather transitions. Wind can move the selected layers coherently. Clear skies may use no cloud sprite; overcast should form a convincing broad cloud layer instead of multiplying small fair-weather shapes.

Separate selection/layout from cloud artwork and keep it deterministic for diagnostic captures. Network refreshes, scenic pause, focus deadlines and future universe changes retain their separate contracts. Specify missing-library/offline fallback, light/weather integration and reduced-motion behavior before implementation. The current procedural clouds remain in the build and remain rejected; this proposal has not been added to the roadmap or started as a new asset-production task.

## Asset management and curation

Evaluate a dedicated asset catalogue once the direct route reveals concrete library needs. It should show thumbnails and native-scale previews, stable IDs, source/export revisions, exact prompts and provenance, owner decisions, masks/registration and live consumers. Reuse regional `assets.toml` manifests; keep mechanics independent of image filenames. A manifest edit should eventually allow a validated asset set to be swapped without rebuilding route behavior.

The existing development helpers prepare contact/join sheets and dry-run cleanup of explicitly owner-rejected drafts. They are not yet a visual asset manager. Any future catalogue should preserve pending/revised/accepted art and its provenance, and make deletion dependencies reviewable before applying cleanup.

The [artwork tooling review](../art/ARTWORK_TOOLING_REVIEW.md) assesses the current gaps, generation precision, layered masters, tool options and a small trial before selecting more tooling.

The [depth/lighting review](../art/DEPTH_LIGHTING_REVIEW.md) compares Octopath Traveler-style staging with Spiritfarer's art/effects approach and proposes one measured native scene. Richer lighting, shadow geometry and particle effects remain candidates, not added roadmap commitments.

## Suggested review order

1. Finish and inspect the direct London → Lille trip, including its destination, seams, repetition and stopping feel.
2. Review animation refinement and asset tooling against issues found in that trip.
3. Prototype one optional station encounter and assess whether it creates unwanted checking.
4. Review a larger map, upgrade consequences and universe progression with a persistence contract.

This order is a proposal, not a change to the roadmap or the current run's task budget.
