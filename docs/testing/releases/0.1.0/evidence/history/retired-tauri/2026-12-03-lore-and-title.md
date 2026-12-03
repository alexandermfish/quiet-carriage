# Lore and title update — 3 December 2026

Candidate: subsequent uncommitted working tree on base commit `6aa8478760bf9b0024e71b3c7ad02f71fde8a609`. The original [checkpoint evidence](2026-12-03-automated.md) remains a historical record of the earlier build.

The product title is now **A Quiet Carriage** across the app, current documentation, native window metadata, acceptance-runner lookup and UI control selectors. The new lore document establishes long-term world direction; residency, consequential upgrades and the expanded map are not implemented by this update. The app identifier and note-storage key are stable so existing local notes remain associated with the app.

Checks run after the rename:

| Check | Result |
| --- | --- |
| `npm run check` | PASS: frontend build, 9 JavaScript tests and 8 Rust tests. |
| `npm run test:ui` | PASS: 6 browser tests against the final branding. |
| `npm run tauri -- build --debug --no-bundle` | PASS: final Linux executable with embedded frontend. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-gnu` | PASS: final Windows cross-compilation check. |
| Rust formatting, whitespace, local documentation destinations and current-name search | PASS. |

The native build used the same temporary toolchain/runtime accommodations as the original checkpoint. The final two string changes to the footer and background-window title were followed by another UI run, Linux executable build and Windows check. No gameplay or persistence logic changed.

Current local artifact: `src-tauri/target/debug/quiet-carriage`. SHA-256:

```text
c0cc884f77848dabadac676384544b3fab2a672473df13bdbbb59ce71da5bb9e
```

Target-desktop runtime acceptance and user testing remain `NOT_TESTED`; the release decision is unchanged.
