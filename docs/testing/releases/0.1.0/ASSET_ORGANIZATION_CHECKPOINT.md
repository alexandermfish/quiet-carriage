# London asset organisation checkpoint · 4 December 2026

Scope: the authorised London-first file migration and removal of fictional-city counterpart mapping. No artwork generation, repainting, owner promotion, route changes or weather implementation. Pre-existing dirty work was retained.

## Delivered

- [London package](../../../../assets/art/scenery/london/README.md): five station exports, one city export, flattened source paintings, exact prompts, candidate convention and review index.
- [London-country package](../../../../assets/art/scenery/london-country/README.md): existing Downland depth exports/source record and grassy track. The production manifest moved here with unchanged owner, IDs, registration and draft status.
- [Shared transition package](../../../../assets/art/scenery/transitions/london--london-country/README.md): the complete existing departure composition study, editable SVG, diagnostic exports, old revision, crop plans and review evidence. It remains opt-in blockout art.
- [Relocation record](../../../../assets/art/migrations/2026-12-04-london-layout/relocations.json): 71 moved files, old/new paths and hashes. Image, vector and video bytes were preserved. Current path metadata/navigation changed; historical prompt text, pinned JSON and capture receipts remain traceable. London's regional inventory retains authority. Cross-package catalogue consolidation is not part of this move.
- [Places and weather](../../../lore/PLACES.md): London itself is the setting. Removed `docs/lore/city-map.toml` and replaced `CITY_MAPPING.md`; updated AGENTS, regional workflow, active scenery/lore/roadmap guidance and future loop-plan context. The existing route already names London and Lille, so route IDs and graph/schema did not change. Earlier invented-place ideas survive only as historical brainstorms.

## Verification

| Check | Result |
| --- | --- |
| Locked offline all-targets Clippy | PASS, warnings denied. Used the existing `/tmp/quiet-carriage-cargo` dependency cache. |
| Rust tests | PASS, 72 tests, including manifest/embedded fallback, registration and relocated study loading. |
| Locked offline release build | PASS. Binary SHA-256 `06b97353cf649ba15a55054cd7b1254563a89161eb702e630075d0027065d201`. |
| Asset tooling | PASS, 20 manifest tests, 2 departure-export tests, 6 capture tests and 29 loop/quality tests. |
| Current manifests | PASS, London and London–Lille inventories plus relocated Downland production packet. Inventories remain inventories; Downland remains draft. |
| Before/after native captures | PASS, all pixels identical in station, city-edge, country and opt-in study views. Same positions, hour 15 and clear preset. |
| Capture coverage | Requested 1120×720; actual 931×987 for every frame. Native 1440p/wide crops, motion, live input and performance were not retested for relocation. |

Capture records live in `test-results/screenshots/2026-12-04-asset-layout-before-native/` and `2026-12-04-asset-layout-after-native/`. An initial sandboxed capture attempt could not connect to Wayland; the authorised desktop retry succeeded, and every capture process exited. The before binary was `af2913f6493ae9a8eaa06f0ee163f517c0cf77bf1d7ad01f5a887951bed68513`. The after record matches the rebuilt release binary above.

The default city boundary is still visually unfinished. Pixel equality verifies that this move preserves rendering; it does not resolve the existing art failure, approve the blockout or prove the planned day/night cloud library. Shared train/style references and cloud batches retain their old locations for later package migration.
