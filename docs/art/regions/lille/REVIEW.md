# Lille brief review packet · 4 December 2026

**Research/layout only. Zero generation calls. Awaiting owner.** No station art, scene acceptance or fictional rename has been approved.

Review the [source-backed profile](city.toml), [production brief](ASSET_GENERATION.md) and [12 planned asset IDs](assets.toml). The proposed kit distinguishes quiet low land and three overlapping middle silhouettes from a finite urban/station passage. Near/rear canopy and platform share physical supports and travel; no terrain crossfade is proposed. It prepares a return composition without adding a reverse playable route.

Owner choices, all pending:

1. Keep/revise the contemporary glass/concrete wave-roof identity and restrained urban approach.
2. Keep/revise a compressed side-on platform composition, with its fictional adjustments explicitly recorded, rather than claiming a surveyed reconstruction.
3. Review a later blockout using the smaller shared train/rail framing and choose the platform side/near canopy relationship before export production.

Evidence from this task:

- PASS: all affected TOML parses; every existing place mapping resolves to its city profile; Lille's reused playable ID/profile/manifest reference agree. No map topology or runtime data changed.
- PASS: `python3 tools/assets/validate.py docs/art/regions/lille/assets.toml docs/art/regions/interludes/london-lille/assets.toml`. All 12 Lille entries are planned/unusable; no fake exports, dimensions, hashes or approvals were added. Strict usable mode rejects that planned packet.
- PASS: relative file links in changed regional/mapping documents resolve; `git diff --check` passes.
- Inspected actual official SNCF plan, page 1 (dated June 2012), and the municipal Euralille guide's roof/tower photographs on PDF page 12. Downloaded originals, SHA-256, rendered inspection pages, source URLs and zero-generation accounting are retained under `test-results/loops/asset-pipeline-pass-2026-12-04/lille-production-brief/attempt-1/`.
- Research limits: metropolitan diagnostic text was accessible through the web tool; its screenshot failed and direct PDF download returned HTTP 403. Eurostar's search extract was accessible but its page fetch failed; no detailed rules were inferred from it. Sources and limits are recorded in the profile/brief. Municipal exterior photographs do not establish an exact platform-side elevation.
- NOT_TESTED: Lille exports, native assembly, moving joins, arrival, both directions, lighting/crops and performance. No Lille assets exist or are loaded. The owner requested the game closed; it has stayed closed. Rust checks last passed on the immediately preceding binding candidate (49 tests, formatting, Clippy and release); this task changes documentation/design TOML only, so those are prior evidence, not claimed as a rerun.

Next after owner direction: a bounded registered blockout/composition task, then one editable repair/export/native-review experiment before commissioning a complete kit. No bulk generation, new editor, new route, progression, persistence, cleanup or roadmap implementation was performed. The independent cloud study can proceed while this brief awaits its owner decision.
