# macOS foundation scope — 3 December 2026

Candidate: subsequent uncommitted working tree on base commit `6aa8478760bf9b0024e71b3c7ad02f71fde8a609`. Earlier [checkpoint](2026-12-03-automated.md) and [title-update](2026-12-03-lore-and-title.md) records are retained as history.

macOS is now a 0.1.0 release target. Added an AppKit desktop-level scene adapter, macOS Dock reopen handling, foreground desktop-Space visibility, a native Mac CI job and Apple Silicon/Intel compile targets. The release plan adds MAC-01 through MAC-05 and includes macOS participants in user testing. The expanding/divine journey-cycle idea was recorded only as a brainstorm proposal.

## Checks actually run

| Check | Result and scope |
| --- | --- |
| `npm run check` | PASS: TypeScript/Vite, 9 JavaScript logic tests and 8 Rust lifecycle tests on Linux. |
| `npm run test:ui` | PASS: 6 Chromium browser UI tests on Linux. |
| `cargo build --features tauri/custom-protocol --locked --manifest-path src-tauri/Cargo.toml --offline` | PASS: Linux executable with embedded frontend. Mac-only code is excluded by target configuration. |
| `cargo check --locked --manifest-path src-tauri/Cargo.toml --target x86_64-pc-windows-gnu --offline` | PASS: Windows cross-check; Mac-only code is excluded. |
| Rust formatting, whitespace and local documentation links | PASS. |
| Acceptance runner `--inspect` | PASS as an environment-collection tool, with verdict `NOT_TESTED`. No desktop observations entered. |
| macOS native compilation | NOT_TESTED. No Mac/macOS SDK available here. Native CI is configured but not executed in this task. |
| macOS runtime and user testing | NOT_TESTED. No Mac session or participants available. |

Local build accommodations are the same as the original checkpoint: temporary Node/WebKit/MinGW installations under `/tmp` and a temporary Cargo home. Apple binding sources were fetched and the selected method/type signatures inspected. Source inspection, formatting and dependency resolution are not a macOS compilation pass. No Apple checks were disabled or simulated as successful.

Current Linux artifact: `src-tauri/target/debug/quiet-carriage`. SHA-256:

```text
e51eafdf2f4fa97b37f77e9e57abab5638f13b455e9a80dc3e4f359a27a6e31f
```

The macOS adapter initially covers the primary display and ordinary desktop Spaces. Monitor-layout changes, Mission Control presentation, Finder icon layering, hide/reopen, Cmd+Q and crash cleanup require the native acceptance cases before release. macOS compatibility is a required release gate, not a delivered compatibility claim.
