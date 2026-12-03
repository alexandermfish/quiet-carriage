# Project review — 3 December 2026

The current structure fits this prototype: one Cargo package, six Rust source files, one native window, five image layers and three direct dependencies. Keep that scale until the train experience has been evaluated. The main structural defects were obsolete assets and inaccurate documentation, rather than a need for more crates or architectural layers.

## Source and responsibilities

`main.rs` parses a few diagnostic/startup options. `app.rs` owns temporary tasks, camera and motion state, window lifecycle and screenshot output. `ui/mod.rs` builds controls. `ui/art.rs` decodes embedded PNGs once, prepares horizontal variants and derives sprite anchors. `ui/scenery.rs` composes the moving scene. `lib.rs` connects these modules. The [architecture map](../engineering/ARCHITECTURE.md) describes the boundaries.

There is no second frontend, local server, JS/TS build chain, webview bridge, save format, recovery journal or platform wallpaper adapter. The former webview implementation was removed. There is no runnable fallback product outside the Rust executable. Browser-target entries in a cross-platform dependency lockfile do not constitute an application browser build.

State tests live next to the rules they exercise. Renderer tests cover a real orientation regression and tile-wrap continuity. Moving these into a separate test crate would add ceremony without a useful boundary. Do not introduce service/repository traits, an event bus, a workspace or adapters for hypothetical platforms at this stage.

One modest coupling remains: the app owns the artwork handles and screenshot lifecycle. That is reasonable for one window. If multiple windows or scene sets appear, revisit ownership then. The screenshot option is a local inspection aid, not a persistence subsystem.

## Problems addressed

| Finding | Action and consequence |
| --- | --- |
| The software-drawn scene was reported unresponsive and saturated a CPU core in a short debug sample. | Replaced per-frame illustration with stable wgpu image textures; cached unchanged canvas geometry. Measure the release binary before making resource claims. |
| Applying negative image scale inverted image rows in a native capture. | Prepare horizontal pixel variants once; added a regression test verifying columns reverse while rows remain upright. |
| Repeating tiles could change orientation visibly at a boundary. | Advance copy parity with the travel offset; test continuity of the surviving copy. |
| Generated sprites have different transparent margins. | Derive train wheel contact and track opacity anchors from alpha rather than carrying dimensions from a discarded asset. |
| Superseded assets and prompt files made the active art ambiguous. | Keep only the five consumed layers and their prompt/provenance documents under `assets/art/`. Discarded source art remains outside the runtime repository. |
| Old review/results described tiny-skia, lamps, three tests and obsolete captures as current. | Replace current claims; group retained prior evidence under `evidence/history/` and explicitly identify the current candidate in results. |
| Notes, future narrative and current features could be confused. | Keep agreed fiction in lore, open concepts in brainstorm, experience direction in the roadmap and implemented contracts in the technical spec. |

The direct dependency set is Iced for UI/rendering, Tokio for its executor and capture delay, and PNG for embedded image decoding and diagnostic output. Iced default features are disabled; the native GPU/image/canvas/window-system features are explicit. Embedded Noto Sans retains its license. Cargo.lock and `--locked` make dependency resolution reproducible. A short direct list does not imply a tiny transitive graph or executable.

## Repository and release records

Shared testing policy belongs in `docs/testing/`; version-specific plans, user sessions, results and evidence belong in `releases/<semantic-version>/`. This avoids duplicating policy while tying observations to a candidate. History is retained separately and never counted as current acceptance. Avoid checking in build outputs, dependency caches, raw private user recordings or every discarded art variant. `target/` is ignored.

CI defines formatting, tests, warning-free Clippy and release builds on Linux, Windows and macOS. Configuration is not a completed run. Local Windows cross-checking establishes Rust compilation, not Windows linking or native behavior; native Mac evidence is still required.

## Remaining risks and next work

The [current results](../testing/releases/0.1.0/RESULTS.md) separate actual commands, captures and process measurements from missing evidence. Six tests establish application rules and asset invariants. They do not establish pointer/keyboard delivery, visual smoothness, long-list comfort, screen-reader support, sleep/wake or multi-monitor behavior. Those remain native acceptance and user-testing work. Art direction remains subject to the owner's evaluation.

The task card is deliberately small and the minimum requested window is 760×600. Long text, enlarged fonts and compositor-controlled geometry need observation on real displays. The temporary list has no deletion/reordering, so indexed toggles are currently stable; introduce item identities when either operation becomes real. No current code needs a database or save migration.

The owner’s standing art-quality directive is now in root `AGENTS.md` and the art-direction document. It applies to every visual decision and requires native-scale review rather than accepting generation success as art approval.

The next hosting experiment should keep platform behavior outside presentation. Establish focus, ownership, partial-startup cleanup and quit contracts on each named desktop before changing user wallpaper settings. A separate floating notepad is no longer required. Keep the current ordinary window usable while testing that integration. Saving, progression, map systems and session blocking should enter only with their own explicit feature scope and acceptance cases.
