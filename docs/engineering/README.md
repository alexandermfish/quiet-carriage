# Development guide

The prototype is a single Rust-native Iced/wgpu window. Start with the [project map](ARCHITECTURE.md) for module responsibilities and how the runtime, assets and development tools connect. Use stable Rust. Linux builds need the native Wayland and X11 dependencies listed in [CI](../../.github/workflows/checks.yml), including `libxkbcommon-dev` and `libwayland-dev` on Debian or Ubuntu. Windows builds use the MSVC toolchain and Windows SDK.

## Run and verify

```sh
cargo run --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --release --locked
```

See the [testing index](../testing/README.md) for native acceptance and the [performance contract](../testing/PERFORMANCE.md) for measurement.

Use the checks relevant to the changed behaviour and complete required integration/release gates. Documentation-only changes need content and local-link checks rather than a Rust rebuild. After passing, repeat checks only for new changes, failures or unresolved concerns.

For autonomous development, use the [bounded coordinator and four workflows](LOOPS.md). Ordinary bounded edits do not require a loop ledger. The first run begins with the [focus/mechanics contract](../features/FOCUS_MECHANICS.md); artwork waits for owner curation and cleanup uses explicit rejection decisions.

## Scene diagnostics

Painted clouds use three bank depths plus a continuous deep ceiling near full coverage.
`--cloud-cover 50` and `--cloud-cover 100` make exact offline comparisons. Tune their compiled
layout and inspect provenance in the [shared cloud package](../../assets/art/weather/clouds/README.md).
Local 1440p enlargement and guarded tile export are available through the
[asset tool](../../tools/assets/README.md#local-upscale-and-bounded-export).

- F3 toggles the developer panel, which is enabled by default. Launch with `--no-dev` to disable it. F2 pins the arrivals controls.
- F4 toggles the small route progress map; Esc closes it. **Stop to look** brakes decorative motion over four moving seconds; **Resume ride** eases back up while the focus countdown continues.
- `assets/routes/map.json` configures endpoint names, real-city/asset-set references and links per universe. `--map PATH --universe NUMBER --route LINK_ID` selects an authored leg at launch. [Map contract and rendering limits](../features/ROUTE_MAP.md).
- `--assets-manifest PATH` selects a repository-relative production TOML packet for the downland far/middle roles. Normal startup reads their local default packet when present, otherwise embedded art. Invalid explicit or present default input fails before the window opens. No hot reload or arbitrary route art switching. [Asset contract](../art/ASSET_MANIFEST.md#first-native-binding).
- **World** controls preview time. Try `--day-hour 18 --day-rate 600` for a fast evening transition or `--day-rate 0` to freeze the sky.
- **Weather** shows observation status and preview presets. Use `--place london` or `--place rome` to select a real anchor. Use `--weather-preview rain` for a deterministic preview or `--weather-probe --place london` for a one-shot observation. Accelerating world time keeps the current observation as a snapshot. Weather data is from [Open-Meteo](https://open-meteo.com/).
- **Render** contains motion/pace presets, material inspection and sun shafts. Default is Express at 2.4×. Use `--motion calm`, `--motion rolling` or `--motion express` to compare feel; the panel offers 1.2×/2.4×/3.2× pace. These controls do not accelerate the focus clock. The train's larger, slow horizontal drift follows integrated movement and holds at stops. Sparse close grass passes use the same travel input and stop with it.
- Normal launch waits at the station. Hover over the arrivals board or press F2 to reach Depart. Use `--start-journey` for an already-running diagnostic or `--paused --scene-time 67 --view outside --capture test-results/outside.png` for a repeatable open-line screenshot. Captures require a graphical desktop and exit after writing the image.
- `--window-size 1120x720` requests a diagnostic logical size (760–4096 wide, 600–2160 high). The compositor may override it; physical screenshot dimensions also depend on display scaling. Defaults remain 1120×720.
- For serial captures with timeouts, process cleanup and source/binary/binding hashes, run `python3 tools/testing/capture.py test-results/screenshots/NEW-RUN`. It uses the release binary and Pillow from the existing loop-tool requirements. Add `--case minimum --case wide --case tall` for requested crop probes, or select named station/country/join/evening/map cases. Output directories must be new; each capture exits. Inspect the PNGs and `captures.json`: a captured image or matching size does not establish motion, input, performance or artwork acceptance. [Native checkpoint](../testing/releases/0.1.0/NATIVE_CAPTURE_CHECKPOINT.md).
- On Hyprland 0.55+, add `--hyprland-float` to the capture tool to float/size only its launched preview PID. This enabled actual 2560×1440 native buffers on the current 1080p desktop; it does not prove physical 1440p display presentation.
- Measure CPU/RSS without capture overhead with `python3 tools/testing/resources.py test-results/performance/NEW-RUN --hyprland-float` (omit the flag on other desktops). Three bounded conditions warm up and sample serially, then close. See [diagnostic tool contracts](../../tools/testing/README.md) and the [native resource checkpoint](../testing/releases/0.1.0/NATIVE_RESOURCE_CHECKPOINT.md).

## Implementation references

- [Architecture](ARCHITECTURE.md) and [technical spec](TECHNICAL_SPEC.md)
- [Work boundaries and shared contracts](PARALLEL_DEVELOPMENT.md)
- [Implementation plan](IMPLEMENTATION_PLAN.md), [prototype checkpoint](STEP_ONE.md) and [handoff](HANDOFF.md)
