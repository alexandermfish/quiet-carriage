# Development guide

The prototype is a single Rust-native Iced/wgpu window. Use stable Rust. Linux builds need the native Wayland and X11 dependencies listed in [CI](../../.github/workflows/checks.yml), including `libxkbcommon-dev` and `libwayland-dev` on Debian or Ubuntu. Windows builds use the MSVC toolchain and Windows SDK.

## Run and verify

```sh
cargo run --release --locked
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
cargo test --locked --all-targets
cargo build --release --locked
```

See the [testing index](../testing/README.md) for native acceptance and the [performance contract](../testing/PERFORMANCE.md) for measurement.

For autonomous development, use the [bounded coordinator and four workflows](LOOPS.md). The first run begins with the [focus/mechanics contract](../features/FOCUS_MECHANICS.md); artwork waits for owner curation and cleanup uses explicit rejection decisions.

## Scene diagnostics

- F3 toggles the developer panel, which is enabled by default. Launch with `--no-dev` to disable it. F2 pins the arrivals controls.
- F4 toggles the small route progress map; Esc closes it. **Stop to look** brakes decorative motion over four moving seconds; **Resume ride** eases back up while the focus countdown continues.
- `assets/routes/map.json` configures endpoint names, real-city/asset-set references and links per universe. `--map PATH --universe NUMBER --route LINK_ID` selects an authored leg at launch. [Map contract and rendering limits](../features/ROUTE_MAP.md).
- **World** controls preview time. Try `--day-hour 18 --day-rate 600` for a fast evening transition or `--day-rate 0` to freeze the sky.
- **Weather** shows observation status and preview presets. Use `--place london` or `--place rome` to select a real anchor. Use `--weather-preview rain` for a deterministic preview or `--weather-probe --place london` for a one-shot observation. Accelerating world time keeps the current observation as a snapshot. Weather data is from [Open-Meteo](https://open-meteo.com/).
- **Render** contains the motion and pace presets, material inspection and sun shafts. Use `--motion calm`, `--motion rolling` or `--motion express` to compare route motion.
- Normal launch waits at the station. Hover over the arrivals board or press F2 to reach Depart. Use `--start-journey` for an already-running diagnostic or `--paused --scene-time 67 --view outside --capture test-results/outside.png` for a repeatable open-line screenshot. Captures require a graphical desktop and exit after writing the image.

## Implementation references

- [Architecture](ARCHITECTURE.md) and [technical spec](TECHNICAL_SPEC.md)
- [Work boundaries and shared contracts](PARALLEL_DEVELOPMENT.md)
- [Implementation plan](IMPLEMENTATION_PLAN.md), [prototype checkpoint](STEP_ONE.md) and [handoff](HANDOFF.md)
