# Native diagnostics

These are local developer tools around the Rust release binary. They do not
supply a frontend, service, artwork approval or gameplay persistence.
Use new output directories; retain failed runs as evidence.

## Sized captures

```sh
python3 tools/testing/capture.py test-results/screenshots/NEW-RUN \
  --case cloud-half --case cloud-full-wide --hyprland-float
```

The optional `--hyprland-float` adapter supports Hyprland 0.55+ Lua dispatch.
It waits for the **launched child PID's single mapped window**, floats that
window and requests the case's dimensions. It never falls back to the active
window, alters global window rules, or retains other applications' titles.
Both the before/after compositor geometry and actual screenshot pixels are
recorded. Other desktops omit the flag and retain ordinary size requests.
Failure to confirm geometry fails that capture and still reaps the preview.

The adapter follows the official [Hyprland dispatcher contract](https://wiki.hypr.land/0.55.0/configuring/basics/dispatchers/)
for explicit PID selectors, `hl.dispatch`, floating and absolute resize.
Verified here on Hyprland 0.56.2. A large buffer can extend beyond a physical
monitor: a native 2560×1440 PNG on a 1920×1080 display proves that render crop,
not full-screen 1440p monitor presentation or physical display sharpness.

Cases include standard, minimum, tall, full-cloud and half-cloud 1440p,
wide city edge, terrain join and passing grass. Inspect every selected PNG.
A size match is explicitly **SIZE_MATCH_ONLY**, never scene acceptance.
Each process exits after capture; timeouts or setup failures kill only its
process group. [Scene review criteria](../../docs/art/SCENERY_ASSET_PRODUCTION.md#review-in-the-native-scene).

## CPU and resident memory

```sh
python3 tools/testing/resources.py test-results/performance/NEW-RUN \
  --hyprland-float
```

Defaults: five seconds of warmup, then 30 seconds sampled once per second,
serially for paused/full cloud, moving/half cloud and moving/full cloud.
`--case moving-full --seconds 60` repeats a specific condition. Measurement
is bounded to 120 seconds per case and 30 seconds warmup. No screenshots,
PNG encoding or compiler run belongs inside the sampling interval. Close
other heavy work, leave the window visible, and report interruptions.

Linux `/proc/<pid>/stat` supplies user+system CPU and resident pages.
CPU percentage is relative to **one logical core**, and can exceed 100%.
Raw counters, monotonic times, process start identity and RSS samples are
retained. The harness separates successful measurement from the provisional
CPU/RSS target verdicts: CLI exit 0 means measured, not performance accepted.
Early exit, missing counters or window setup failure are NOT_TESTED, never
zero-CPU passes. Samples shorter than 30 seconds are screening only.
The harness terminates and reaps its own process group even on interruption;
that cleanup is not evidence for native Quit or Ctrl+Q behavior.

RSS is not GPU allocation. This tool does not measure GPU frame time,
input latency, minimized behavior, long-term growth or user experience.
Record actual adapter and monitor evidence separately; do not infer a
hardware-GPU pass from a low process CPU value. Follow the
[performance contract](../../docs/testing/PERFORMANCE.md).

## Harness tests

```sh
python3 -m unittest discover -s tools/testing/tests -v
```

Fixtures exercise actual child cleanup, early exit, timeout, interruption,
stale outputs, process identity/counter parsing, CPU denominator, explicit
window selection and refused resize. They do not stand in for a native run.
