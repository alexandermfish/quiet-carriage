# Lightweight frontend performance contract

The previous geometric scene was reported unresponsive by the user. A short local measurement of that debug executable consumed about 100% of one CPU core. Fixing this is a release blocker; a screenshot or passing state test does not resolve it.

## Initial targets

Use a release binary at approximately 1120×720 on an integrated-GPU laptop. Record actual window size, display scale, OS, renderer/adapter, build hash and whether other compilation or heavy processes were running. These are provisional engineering targets, not measurements of Slay the Spire.

| Condition | Target |
| --- | --- |
| Paused, no input, after warm-up | Average process CPU below 1% of one logical core over 30 seconds. No animation timer. |
| Moving, Outside | Average process CPU below 10% of one logical core over 30 seconds; no sustained core saturation. |
| Memory | Stable RSS below 200 MiB after warm-up; report GPU memory separately where available. No growth trend during repeated minimize and restore cycles. |
| Interaction | View toggle, task typing/checking and pause visibly respond within 100 ms in ordinary use; no missed actions. Measure input-to-present when tooling allows, otherwise record this as an observed check rather than a numeric result. |
| Minimized/covered | Verify resource usage drops or remains modest; do not assume compositor behavior. |

Record actual results even when a target fails. A software graphics adapter is a separate environment, not evidence of hardware acceleration. Do not compare debug and release numbers as if only one rendering change caused the difference.

## Method

Warm the real native application for at least a few seconds. Sample process CPU deltas and RSS over a defined interval; CPU percent is relative to one logical core. Repeat for Outside moving and paused. Run the longer 30-second cases for release acceptance; short development samples are screening only.

Then type and toggle disposable tasks, pause/resume, minimize/restore and quit on the real window. Track failed/late input and memory growth. A state test proves data rules, not input dispatch or frame delivery. Capture Outside from the tested candidate and retain the results under its version directory.

Do not add saving, telemetry uploads or a benchmark service to perform these checks. Local process sampling and deliberate native interaction are sufficient at this stage.

## Reproducible local sampling

Use the [bounded Linux process harness](../../tools/testing/README.md#cpu-and-resident-memory) for paired offline cloud conditions. It records raw counters, binary/source identities, target verdicts and cleanup. The optional Hyprland adapter sizes only the launched preview. A successful measurement is separate from meeting the target; GPU timing/memory and interaction still need their own evidence. [4 December native resource checkpoint](releases/0.1.0/NATIVE_RESOURCE_CHECKPOINT.md).
