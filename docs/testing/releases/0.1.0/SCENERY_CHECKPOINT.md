# Superseded scenery-only checkpoint results

Recorded 3 December 2026. **Internal checkpoint; release acceptance incomplete.** Commands, native captures and process sampling: Codex. Owner art evaluation, formal user sessions and release decision remain pending.

The starting train now uses a longer, lower partially cased modern-steam design following [primary-source research](../../../reviews/2026-12-03-modern-steam-reference.md). This is fictional art, not a production 5AT replica. Steam → electric → maglev remains [brainstorming](../../../lore/BRAINSTORM.md).

The foreground was revised after owner feedback: the flat lawn panel is gone and the inside camera excludes the near track. The sunset image informs a later time-of-day state; daytime remains bright. “Look less AI-generated” is a standing directive for every art decision in [AGENTS.md](../../../../AGENTS.md). Art approval is still pending.

This candidate fixes fractional tile-boundary gaps and simplifies the landscape art. A separate [review](../../../reviews/2026-12-03-seams-and-art-pass.md) records the distinction between geometric seams, obvious mirrored features and the proposed next visual checkpoint.

## Candidate

Uncommitted Rust implementation on base `6aa8478760bf9b0024e71b3c7ad02f71fde8a609`; that commit alone does not identify this code. Release executable SHA-256: `6f89ab79177dc619e974571a974401e24f9f2d8c6627dc2a143faac69b95d16c`. Binary size: 25,404,032 bytes. The [candidate manifest](evidence/candidate.json) records source/asset checksums and the exact binary. No commit, package or platform release was produced.

Linux 7.2.11-arch1-1 x86_64, Hyprland/Wayland desktop, Rust/Cargo 1.99. Host GPU inventory: Intel UHD Graphics 620 (WHL GT2), Mesa 26.2.5-arch1.1. The app opened `/dev/dri/card1` and `/dev/dri/renderD128`; adapter selection was not separately traced. Captures are 931×987 physical pixels: the tiling compositor chose that geometry rather than the requested 1120×720. Scale, monitor layout and native Wayland versus XWayland protocol were not independently recorded.

## Automated and rendering evidence

| Check | Result | Evidence and limit |
| --- | --- | --- |
| Release build | PASS | `cargo build --release --offline --locked`. |
| Format and lint | PASS | `cargo fmt --all -- --check`; warning-free Clippy across all targets. |
| Rust tests | PASS, 7 | Task input/completion; camera/motion independence; pause/resume; bounded PNGs, transparent window and opaque foreground lower edge; horizontal mirroring; scrolling wrap continuity; gap-free coverage at fractional viewport scales. These are not native input tests. |
| Windows compilation | PASS | `cargo check --offline --locked --target x86_64-pc-windows-gnu`. No Windows linking or runtime evidence. |
| VIEW-01 rendering | PASS | [Outside native capture](evidence/outside-bright-linux.png), visually inspected: upright partially cased blue modern-steam engine and rectangular white/blue coaches, bright landscape, proportional art, a finished foliage bank through the lower edge and readable controls. |
| Window rendering portion of VIEW-02 | PASS | [Window native capture](evidence/window-bright-linux.png), visually inspected: contemporary interior and landscape through real transparent opening, with rails/verge completely absent. Camera switching via native input remains untested. |
| Native seam/wrap captures | PASS for inspected positions | [Seven fixed positions](evidence/seam-captures-linux.json): each layer join mid-screen, Outside/Window and before/after verge wrap. In a 390×70 opaque foreground region away from UI, all 27,300 pixels matched the expected one-pixel left shift exactly. This does not establish full-scene perceptual invisibility or sustained motion comfort. |
| Source/structure cleanup | PASS | Six Rust source files, only five consumed PNG layers, no project JS/TS, HTML/CSS or Python source. Local links/whitespace checked. Historical evidence separated. |

[Raw command output](evidence/automated-checks-linux.json) retains every exit status. Commands used `CARGO_HOME=/tmp/quiet-carriage-cargo` for cached dependencies; this is a local environment detail, not a product requirement. Captures used `target/release/quiet-carriage --view outside|window --paused --scene-time SECONDS --capture PATH`; each process exited successfully.

## Performance scope

Resource sampling was not repeated for this art/seam candidate. [Prior measurements](evidence/history/before-seam-fix/performance-linux.json) belong to the earlier binary: moving CPU was 9.33–9.53% of one core with roughly 130 MiB RSS. A paused run averaged 5.33%, while an unchanged standalone retest measured zero at process tick resolution. External input was not isolated/logged and the difference remains unresolved. These historical numbers do not establish this candidate's budgets. The native capture checks above establish rendering and the sampled wrap continuity only.

Follow [the performance contract](../../PERFORMANCE.md) for a new resource/interaction acceptance run. No new responsiveness, idle-use or long-run stability claim is made by this pass.

## Remaining acceptance

| Case | Status and reason |
| --- | --- |
| VIEW-02 interactive camera switches | NOT_TESTED natively; shared-state rules pass Rust tests. |
| FLOW-01 continuous motion and comfort | Wrap/coverage math and fixed native join/wrap captures pass; sustained visual observation remains NOT_TESTED. CPU activity does not prove smoothness. |
| FLOW-02 pause/resume input | Timing rules pass; native control delivery remains NOT_TESTED. |
| TASK-01/02 typing, label/box clicks, long text/list comfort | NOT_TESTED natively; underlying task rules pass. |
| NATIVE-01 window lifecycle, scale, focus, minimize/restore | NOT_TESTED beyond launch/render/capture/diagnostic exit. |
| ACCESS-01 keyboard and assistive technology | NOT_TESTED. |
| PERF-01 interaction latency, minimized behavior, long use and repeated camera switching | NOT_TESTED on this candidate; the prior inconsistent paused result remains unresolved. |
| Native Windows and macOS execution | NOT_TESTED; configured CI is not an executed native run. |
| Formal user sessions | NOT_TESTED; zero recruited participants. [Owner feedback and protocol](USER_TESTING.md) distinguish ongoing art feedback. |
| Installer, upgrades, saved-state recovery | NOT_APPLICABLE: no distribution package or persistence. |
| Desktop wallpaper hosting | Outside current implementation; still an ordinary window. |

The scene is available for owner evaluation. These checks do not accept a multiplatform release, establish input-to-present latency or settle subjective art direction. Follow [PLAN](PLAN.md) and the [shared gates](../../README.md) before a release claim. Earlier [notepad](evidence/history/2026-12-03-rust-notepad-checkpoint.md), [webview](evidence/history/retired-tauri/README.md), painted and coarse-pixel evidence is superseded.
