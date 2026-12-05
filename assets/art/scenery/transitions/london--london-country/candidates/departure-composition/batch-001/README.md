# London departure composition study

**Blockout / composition guide, not final painted art.** One continuous editable place replaces the idea of independently invented city and country panels. The active game still uses its existing art unless this packet is explicitly selected.

- `source/master.svg`: named layers and individual structure IDs; x increases towards country, y=0 is railhead. Source extent x−2000…10000, y−600…500. Edit this file, then export; generated scripts are not the source of truth.
- `planes/`: each entire registered depth is rasterized once. `exports/`: twelve finite padded tiles cut from those plane samples. One source pixel of neighbour padding is excluded from each placed world rectangle. No mirrored repeats, dissolve, temporal city clip or random placement.
- `study.json`: exact source/export hashes, geometry, depth travel and camera. This diagnostic format does not confer production-manifest status or art approval.
- `crop-plans-1440/`: five native-resolution **2560×1440 planning diagrams**, actual train source, UI occupied rectangles. These are not screenshots or finished paintings.
- `repair-proof/`: before/after vector wall-end trial, exact protected-pixel measurement and tile checks. This proves deterministic SVG repair, not raster painting or AI precision.
- `source/master-before-wall-return.svg`: preserved repair input. `exports-r0/` and `study-r0.json` retain the initial smaller diagnostic revision; their stale paths/hashes are historical evidence, not an alternate loadable manifest.

Run from the repository root:

```sh
python3 tools/assets/departure/export.py
./target/release/quiet-carriage --departure-study assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001/study.json --start-journey --no-dev --weather-preview clear
```

The diagnostic's reviewed travel span is 0…120. It is finite and deliberately has no automatic handoff or repeat beyond that span; exit after reviewing it. Normal launch does not select this packet. To inspect a held composition, replace `--start-journey` with `--paused --scene-time 63`. The ordinary controls and focus clock are unchanged.

Five key positions: 14 shed end,36 brick backs,63 smaller buildings,81 wall/hedge handoff,118 fields. Middle structures, wall, hedge and earth share49.28 world pixels per travel unit and0.8 camera scale. The far ridge uses8.0 at that same scale. Real train and track retain their runtime transforms. The local wall return has a complete end embedded under a hedge; the ground exists behind it throughout.

The current flat palette and geometric silhouettes are placeholders. The full-screen production target is native **2560×1440 minimum**, with extra coverage for crop, parallax and overlaps, not a small generation enlarged after export. This SVG can render at arbitrary resolution, but the 1× diagnostic tiles are not production raster assets. Twelve tiles add105,705,600 decoded bytes before GPU copies/overhead; this is a bounded review tool, not a performance-approved streaming solution.
