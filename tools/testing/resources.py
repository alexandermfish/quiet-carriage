#!/usr/bin/env python3
"""Bounded Linux CPU/RSS measurement of a launched native release; no screenshot overhead."""
import argparse
import json
import math
import os
from pathlib import Path
import platform
import signal
import subprocess
import time

from capture import ROOT, digest, identities
from native_window import floating_size, owned_window

CASES = {'paused-full': ['--paused', '--cloud-cover', '100'],
         'moving-half': ['--start-journey', '--cloud-cover', '50'],
         'moving-full': ['--start-journey', '--cloud-cover', '100']}


def parse_stat(text, ticks, page_size):
    # comm may contain spaces and ')'; fields after its final ')' begin at field 3.
    fields = text.rsplit(')', 1)[1].split()
    if len(fields) < 22 or fields[0] in ('Z', 'X'):
        raise ValueError('missing or exited process counters')
    return {'cpu_seconds': (int(fields[11]) + int(fields[12])) / ticks,
            'rss_mib': int(fields[21]) * page_size / (1024 * 1024),
            'start_ticks': int(fields[19])}


def sample(process):
    if process.poll() is not None:
        raise RuntimeError(f'preview exited early ({process.returncode})')
    result = parse_stat(Path(f'/proc/{process.pid}/stat').read_text(),
                        os.sysconf('SC_CLK_TCK'), os.sysconf('SC_PAGE_SIZE'))
    result['monotonic_seconds'] = time.monotonic()
    return result


def summarize(samples, cpu_limit):
    if len(samples) < 2:
        raise ValueError('at least two samples required')
    first, last = samples[0], samples[-1]
    if any(s['start_ticks'] != first['start_ticks'] for s in samples):
        raise ValueError('process identity changed during measurement')
    elapsed = last['monotonic_seconds'] - first['monotonic_seconds']
    cpu_delta = last['cpu_seconds'] - first['cpu_seconds']
    if elapsed <= 0 or cpu_delta < 0:
        raise ValueError('non-monotonic measurement')
    cpu = 100 * cpu_delta / elapsed
    rss = [s['rss_mib'] for s in samples]
    return {'seconds': elapsed, 'cpu_percent_one_core': cpu,
            'rss_initial_mib': rss[0], 'rss_final_mib': rss[-1],
            'rss_min_mib': min(rss), 'rss_max_mib': max(rss),
            'rss_delta_mib': rss[-1] - rss[0],
            'cpu_target_percent': cpu_limit, 'cpu_target': 'PASS' if cpu < cpu_limit else 'FAIL',
            'rss_target_mib': 200, 'rss_target': 'PASS' if max(rss) < 200 else 'FAIL'}


def stop(process):
    # The child was started in its own session. Clean its group even on errors.
    try:
        os.killpg(process.pid, signal.SIGTERM)
    except ProcessLookupError:
        pass
    try:
        process.wait(timeout=2)
    except subprocess.TimeoutExpired:
        pass
    try:
        os.killpg(process.pid, signal.SIGKILL)
    except ProcessLookupError:
        pass
    process.wait(timeout=2)


def measure(binary, output, name, warmup=5, seconds=30, interval=1, float_window=False):
    if not all(math.isfinite(v) and v > 0 for v in (warmup, seconds, interval)):
        raise ValueError('measurement durations must be finite and positive')
    if warmup > 30 or seconds > 120 or not .01 <= interval <= seconds:
        raise ValueError('measurement durations outside bounds')
    if any((output / f'{name}.{ext}').exists() for ext in ('log', 'json')):
        raise FileExistsError(f'measurement output already exists: {name}')
    command = [str(binary), '--no-dev', '--scene-time', '200', '--day-hour', '15',
               '--weather-preview', 'clear', '--window-size', '1120x720', *CASES[name]]
    result = {'case': name, 'command': command, 'cwd': str(ROOT), 'status': 'NOT_TESTED',
              'warmup_seconds': warmup, 'requested_seconds': seconds,
              'requested_logical_size': [1120, 720], 'samples': [],
              'started_utc': time.strftime('%Y-%m-%dT%H:%M:%SZ', time.gmtime())}
    process = None
    started = time.monotonic()
    try:
        with (output / f'{name}.log').open('xb') as log:
            process = subprocess.Popen(command, cwd=ROOT, stdout=log, stderr=subprocess.STDOUT,
                                       start_new_session=True)
            result['pid'] = process.pid
            if float_window:
                result['window_setup'] = floating_size(process, [1120, 720])
            # No capture/readback/PNG encoding or compilation inside the interval.
            try:
                process.wait(timeout=warmup)
            except subprocess.TimeoutExpired:
                pass
            else:
                raise RuntimeError(f'preview exited during warmup ({process.returncode})')
            result['samples'].append(sample(process))
            deadline = time.monotonic() + seconds
            while time.monotonic() < deadline:
                time.sleep(min(interval, max(0, deadline - time.monotonic())))
                result['samples'].append(sample(process))
            result['measurement'] = summarize(result['samples'], 1 if name.startswith('paused') else 10)
            if float_window:
                result['window_after'] = owned_window(process)
                result['window_size_stable'] = (result['window_after'] is not None
                    and result['window_after']['size'] == result['window_setup']['after']['size'])
            result['status'] = 'MEASURED'
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        result['error'] = str(error)
    finally:
        if process:
            stop(process)
            result['returncode_after_cleanup'] = process.returncode
        result['child_reaped'] = process is None or process.poll() is not None
        result['total_seconds'] = time.monotonic() - started
        (output / f'{name}.json').write_text(json.dumps(result, indent=2) + '\n')
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('output', type=Path, help='new evidence directory')
    parser.add_argument('--binary', type=Path, default=ROOT / 'target/release/quiet-carriage')
    parser.add_argument('--case', choices=CASES, action='append')
    parser.add_argument('--seconds', type=float, default=30)
    parser.add_argument('--warmup', type=float, default=5)
    parser.add_argument('--hyprland-float', action='store_true', help='size only this preview PID on Hyprland 0.55+')
    args = parser.parse_args()
    if platform.system() != 'Linux':
        parser.error('Linux /proc required')
    if not (math.isfinite(args.seconds) and 1 <= args.seconds <= 120
            and math.isfinite(args.warmup) and 1 <= args.warmup <= 30):
        parser.error('seconds must be 1–120 and warmup 1–30')
    cases = args.case or list(CASES)
    if len(cases) != len(set(cases)):
        parser.error('duplicate case')
    binary = args.binary.resolve(strict=True)
    output = args.output.resolve()
    evidence = {'schema': 1, 'binary': str(binary), 'binary_sha256': digest(binary),
                'platform': platform.platform(),
                'tool_sha256': {p.name: digest(p) for p in [Path(__file__), Path(__file__).with_name('native_window.py'), Path(__file__).with_name('capture.py')]},
                'desktop': {k: os.environ.get(k) for k in ['XDG_SESSION_TYPE', 'XDG_CURRENT_DESKTOP', 'WAYLAND_DISPLAY']},
                'source_and_binding_sha256': identities(ROOT, ROOT / 'assets/art/scenery/london-country/production/assets.toml'),
                'limitations': ['CPU is percent of one logical core; RSS includes resident mapped memory, not GPU allocation',
                                'GPU adapter/timing/memory, interaction, minimize/restore and full ride NOT_TESTED',
                                'Short samples below 30 seconds are screening only; no performance acceptance',
                                'CPU/RSS targets are reported independently of successful measurement',
                                'Process terminated by harness; not a native close/exit test'], 'conditions': []}
    output.mkdir(parents=True, exist_ok=False)
    try:
        for name in cases:
            result = measure(binary, output, name, args.warmup, args.seconds, float_window=args.hyprland_float)
            evidence['conditions'].append(result)
            print(json.dumps({k: result[k] for k in ['case', 'status', 'measurement', 'error'] if k in result}), flush=True)
    finally:
        (output / 'resources.json').write_text(json.dumps(evidence, indent=2) + '\n')
    return 0 if all(c['status'] == 'MEASURED' for c in evidence['conditions']) else 1


if __name__ == '__main__':
    raise SystemExit(main())
