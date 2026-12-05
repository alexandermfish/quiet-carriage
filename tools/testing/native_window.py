"""Opt-in Hyprland 0.55+ diagnostic sizing; only a freshly launched child PID."""
import json
import subprocess
import time


def hypr(arguments):
    result = subprocess.run(['hyprctl', *arguments], capture_output=True, text=True,
                            timeout=2, check=True)
    return result.stdout


def owned_window(process):
    if process.poll() is not None:
        raise RuntimeError('preview exited before window inspection')
    matches = [c for c in json.loads(hypr(['-j', 'clients']))
               if c.get('pid') == process.pid and c.get('mapped')]
    if len(matches) > 1:
        raise RuntimeError('expected one window for the preview PID')
    if not matches:
        return None
    # Do not retain titles or information about unrelated windows.
    return {k: matches[0].get(k) for k in
            ['pid', 'size', 'floating', 'monitor', 'xwayland', 'hidden']}


def floating_size(process, size, timeout=4):
    if type(process.pid) is not int or process.pid <= 0:
        raise ValueError('invalid child PID')
    if len(size) != 2 or any(type(v) is not int for v in size):
        raise ValueError('size must be two integers')
    if not (760 <= size[0] <= 4096 and 600 <= size[1] <= 2160):
        raise ValueError('size outside diagnostic bounds')
    deadline = time.monotonic() + timeout
    before = None
    while time.monotonic() < deadline:
        before = owned_window(process)
        if before:
            break
        time.sleep(.05)
    if before is None:
        raise RuntimeError('preview window did not map before timeout')
    selector = f'pid:{process.pid}'
    # Values are validated integers; never interpolate arbitrary user Lua.
    script = (f'hl.dispatch(hl.dsp.window.float({{window="{selector}", action="on"}})); '
              f'hl.dispatch(hl.dsp.window.resize({{window="{selector}", '
              f'x={size[0]}, y={size[1]}, relative=false}}))')
    if process.poll() is not None:
        raise RuntimeError('preview exited before resize')
    response = hypr(['eval', script])
    after = None
    while time.monotonic() < deadline:
        after = owned_window(process)
        if after and after['floating'] and after['size'] == size:
            return {'adapter': 'Hyprland Lua PID-scoped float/resize',
                    'before': before, 'after': after, 'response': response.strip()}
        time.sleep(.05)
    raise RuntimeError(f'compositor did not confirm requested size: {after}; {response.strip()}')
