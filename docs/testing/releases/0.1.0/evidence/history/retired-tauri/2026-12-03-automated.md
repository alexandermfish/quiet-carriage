# Automated evidence — 3 December 2026

Candidate: uncommitted working tree based on `6aa8478760bf9b0024e71b3c7ad02f71fde8a609`. This is a local checkpoint run, not a CI or human acceptance run.

Environment: Arch Linux, kernel `7.2.11-arch1-1`, glibc `2.44`, x86_64; Hyprland/Wayland. Node `24.23.0`; Rust `1.99.0`; Tauri `2.13.0`; Vite `7.3.8`. Playwright used Chromium `159.0.8154.6` (Linux fallback browser).

## Frontend and logic

Executed `npm run check` successfully after the final Rust fixture correction:

```text
TypeScript: no errors
Vite: 11 modules transformed; production build completed
Node tests: 9 passed, 0 failed
Rust tests: 8 passed, 0 failed
Rust doc tests: 0
```

Executed `npm run test:ui` with a local Chromium installation and a localhost Vite server:

```text
editable notes survive a reload without interpreting markup: passed
native controls request minimize and quit, with active background status: passed (mocked bridge)
native startup and quit errors are visible: passed (mocked bridge)
browser preview clearly reports that native controls are unavailable: passed
scene has no interactive content: passed
failed persistence leaves typed notes visible with an honest status: passed
6 passed
```

The notepad screenshot was visually inspected at 380 × 490 pixels. Local preview artifact: `test-results/notepad.png` (ignored build/test output, not durable release evidence).

## Native checks

Linux native check and executable build passed:

```sh
cargo check --locked --manifest-path src-tauri/Cargo.toml
cargo build --features tauri/custom-protocol --locked --manifest-path src-tauri/Cargo.toml
npm run tauri -- build --debug --no-bundle
```

Local environment accommodation: Node was downloaded and SHA-256 verified under `/tmp`; Rust dependencies used `/tmp/quiet-carriage-cargo`; WebKit `2.54.4` and its missing runtime libraries were extracted under `/tmp/quiet-carriage-sysroot`. Builds used `PKG_CONFIG_PATH`, `LIBRARY_PATH` and `LD_LIBRARY_PATH` pointing into that sysroot. These paths are not product dependencies and are not required on a machine with Tauri's normal prerequisites installed.

Built artifact: `src-tauri/target/debug/quiet-carriage`, embedded frontend, debug build, approximately 240 MiB. SHA-256:

```text
97ccbc81a89e16bdf407c906dbd21cf7f50f0bc0526159355bc8dd5c04d11ca3
```

Windows cross-compilation check passed:

```sh
cargo check --locked --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-gnu
```

The Windows standard library and GNU bindings were present. Resource compilation used MinGW binutils `2.47` extracted under `/tmp`, with GNU `cpp` as its preprocessor for the generated resource file. No resource checks were disabled. A Windows executable was not linked or run; the checked Rust Windows API types passed. CI includes a native `windows-latest` check, which remains unexecuted here.

`cargo fmt --manifest-path src-tauri/Cargo.toml --check` and `git diff --check` also passed. Local documentation destinations were inspected.

## Environment-only acceptance runner

Executed:

```sh
python3 scripts/desktop_acceptance.py --inspect --report test-results/environment.json
```

Result: `NOT_TESTED`, with no human observations. The restricted tool environment could not open X11 display `:0` for `xprop`; that is recorded in [the environment snapshot](2026-12-03-environment.json), not reported as an application failure or a desktop acceptance pass.
