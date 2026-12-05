# Route progress, scenic events and artwork curation

## Direction and implementation status

Track progress between two station endpoints so a journey can reveal unique backgrounds at relevant points. Scenic events have fixed authored geography; randomness controls their appearance timing within that geography, never where they belong. They typically remain visible for **five minutes**. Much of the landscape should sit far from the railway, with slow parallax that gives the passenger time to look. Leave quiet stretches between events. A journey may contain no optional event.

This document records the direction and proposed implementation rules. Leg progress, gradual scenic stopping and a pure five-minute event clock are implemented. The general route composition and random-event scheduler are not. [Direct-trip state checks](../testing/releases/0.1.0/DIRECT_TRIP_CHECKPOINT.md) cover deadline/ETA/hold/reset integration without claiming a destination scene. The current native build has a separate finite London departure sequence. [Development helpers](../engineering/LOOPS.md) prepare bounded art tasks and curation packets; no new route art is approved by those checks. Keep presentation and domain logic Rust-native; development automation can use separate tooling.

## Progress between stations

Give each directed connection stable origin and destination IDs and a forward progress value from 0 to 1. The map marker and event schedule consume the same route progress. A return journey follows the same geography in reverse, with direction-specific placement where the view requires it. City station assets belong to their regional packet; the countryside and finite features between cities belong to the connection's INTERLUDE packet.

Proposed timing rules:

- Fit the route schedule to the chosen focus duration. Reserve departure and destination approach, then schedule quiet travel and eligible scenic events in the remaining span. Route percentages locate features; their visible lifetimes use seconds, so a five-minute event stays five minutes on a longer leg.
- The focus deadline remains authoritative for arrival. Scenic events never extend it, award time or change tasks. World time, live weather and debug pace do not select events.
- An ETA revision preserves current route position and re-times only the untravelled portion. Do not derive progress directly from `1 - remaining / total`: revising the existing timer can otherwise move the train backwards. Preserve an active event's local position and elapsed presentation time.
- Scenery pause holds the displayed scene and an active event's presentation clock while the focus countdown continues. On resume, rejoin the current journey schedule without replaying every optional event missed during the pause. Arrival takes priority if the timer expires while scenery is paused.
- Keep any event choice and consumed state in memory for this visit. Persistence and discovery archives remain separate future features.

## Five-minute scenic events

An event's default lifespan is **300 seconds of unpaused scenery presentation**, including its entrance, sustained view and departure. This is an extended scenic passage. Authored exceptions can specify another duration. Small foreground motion such as a passing post can still be brief.

Owner clarification, 4 December 2026: an event is **“only happens here”** or **“between X and Y”**. Give each event a stable ID and an exact place/landmark anchor or an authored interval on a specific directed connection. Region compatibility alone is insufficient: an event cannot move to any other meadow, town or route merely because the art fits. Within its allowed location, randomize when its appearance begins; do not randomize event geography or replace it from a generic regional pool. Fixed geographical features keep their authored placements whether or not a timed occurrence is active.

Record direction, duration, depth, asset IDs, entry/exit treatment, mutual exclusions and a quiet interval before another occurrence. A point anchor identifies the fixed feature and its authored visibility/approach window; an interval identifies the allowed stretch between X and Y. Trigger only while that location is eligible. If the remaining local window cannot accommodate the intended presentation, skip or record an interruption under the rules below; never relocate the event to a later unrelated stretch to make it fit.

Plan the timing of eligible location-bound occurrences once per leg, using a reproducible seed. Do not roll chance every frame. Each selected instance enters, holds, leaves and becomes consumed at most once per leg. Resizing, weather changes and ordinary camera changes do not reselect it. Diagnostic scrubbing can preview an event without recording a discovery.

Schedule a five-minute event only where enough time remains before the destination approach. Short legs should contain fewer optional events or none. An ETA reduction or arrival can end an event early; record that as an interrupted presentation rather than pretending it received its full review duration. Do not speed through a queue of events to catch up.

## Distant scenery and parallax

Use distant horizons, broad valleys, water, mountains or remote settlements as sustained views where the researched region supports them. Establish distance through coherent scale, overlap, atmospheric colour and restrained detail. Keep the train, rail corridor and immediate railway structures crisp against the broad painting.

Set each event's travel span and parallax deliberately so its point of interest remains readable for the intended five minutes at the reference crop. Keep it moving slowly within the wider landscape. Supporting terrain must continue behind and around the finite feature as it enters and leaves. A unique landmark has a finite placement and never wraps with repeating country tiles.

For a finite plate, cover at least the widest logical crop plus the full signed displacement during its lifespan and both edge margins. Review that coverage at Calm, Rolling and Express, including pace changes, instead of assuming that a small parallax factor guarantees sufficient viewing time. Reserve enough source coverage and bound the event's presentation movement to preserve its duration across those settings. Keep relative motion coherent for objects that touch.

Prefer one dominant scenic event at a time. Ordinary terrain, sky and weather continue around it. Use a plausible terrain reveal, occlusion or matching panel transition for entrance and departure. Events can be enjoyed without prompts, clicks or notifications.

## Artwork production and manual curation

Produce artwork by European city and named international station, with a separate connection packet for the scenery between endpoints. Follow the existing [regional research workflow](../art/regions/README.md) and [asset production guide](../art/SCENERY_ASSET_PRODUCTION.md). Research the relevant station and landscape using primary sources, preserving deliberate fictional differences in the place mapping.

The proposed automation loop prepares a bounded batch of distinct assembled studies, checks technical requirements and presents a numbered curation packet. The owner selects or revises a direction before the loop develops its coordinated layers. Generated art and automated critique remain drafts; only an explicit owner decision records approval.

For each finite scenic event, the packet must include its route range, intended five-minute lifespan, parallax depth and movement span, neighbouring ordinary terrain, exact prompts and sources. Show an isolated export, native-scale composite and a moving preview of entrance, middle and exit. A contact sheet alone cannot demonstrate sustained parallax or physical joins. Mark accelerated previews clearly and also review the actual intended pace.

## Verification for implementation

- Prove progress remains monotonic through ETA extension and reduction, and that arrival follows the focus deadline independently of scenery pause and event activity.
- Prove seeded appearance timing is reproducible, bounded and planned once per leg; the event identity and authored geography stay fixed. Test both a point/landmark anchor and an X–Y interval, rejecting starts before/after that window, on another connection or in an unsupported direction. ETA changes must not relocate an occurrence or re-roll its timing. A finite instance cannot reappear through repeated tiles or ordinary resize/pause changes.
- Verify an uninterrupted default event remains visible for 300 unpaused presentation seconds, including under variable frame rate and pace changes. Paused time does not consume that lifespan. Handle delayed updates, short legs and interrupted events without a burst of catch-up sightings.
- Inspect the full event at normal pace in the moving native scene, with both neighbouring views, narrow/wide/tall crops and different light/weather states. Confirm stable rail contact, continued terrain support, clean alpha and enough plate coverage.
- Keep the owner’s selection of an art direction separate from acceptance of its assembled scene. Record actual checks and any native or motion checks that could not be exercised.
