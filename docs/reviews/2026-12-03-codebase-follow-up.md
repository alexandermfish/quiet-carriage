# Codebase follow-up

3 December 2026, uncommitted prototype. Assessment: the project is still appropriately small and sensibly divided. One Cargo package, three direct dependencies and native Rust presentation/state do not need another framework or service layer. The new pure journey module prevents render timing from becoming focus timing; notebook and board presentation are separate from both the scenery renderer and the clock.

The current implementation has nine Rust source files. Fourteen tests cover meaningful state and rendering geometry boundaries. Format, Clippy, Linux release build and Windows compilation pass; see the [versioned results](../testing/releases/0.1.0/RESULTS.md) for exact evidence and runtime limits.

## Concrete debt

- Asset placement still relies on alpha-derived anchors and rendering constants. Use explicit alignment metadata when replacing the train; do not add another adapter hierarchy now.
- `scenery.rs` selects whole-pixel scale from viewport width, so crossing a scale boundary changes apparent speed. Choose a stable logical viewport/scale policy before claiming consistent speed across displays.
- Every picture currently allocates a mirrored copy, including train/window images that never use it. Avoid those unused allocations before expanding art sets for time of day.
- Screenshot write failure is logged but the capture process can exit successfully. Capture checks must verify output existence/decoding; propagate failure status when hardening the diagnostic harness.
- Application-state tests load all artwork. Pure journey tests do not; retain that separation as test coverage grows.
- Native input, accessibility, minimized/long-run resource use and Mac/Windows runtime remain unverified. Short CPU samples do not resolve the earlier inconsistent idle observation.
- Most implementation files are still untracked. A reviewed checkpoint commit is the next repository hygiene step; this pass does not commit or publish them.

Keep renderer work bounded: a small material/lighting prototype and measured comparison, followed by art decisions. The current module split supports replacing train art and board appearance without rewriting clock logic. Time-of-day and station themeability remain TODOs, not implied capabilities.
