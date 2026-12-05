#!/usr/bin/env python3
"""Five actual native key views and a bounded, timestamped moving capture."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT/'tools/testing'))
import capture


def digest(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()


def main():
    parser=argparse.ArgumentParser()
    parser.add_argument('output',type=Path)
    parser.add_argument('--motion',action='store_true')
    args=parser.parse_args()
    out=args.output.resolve()
    out.relative_to(ROOT)
    out.mkdir(parents=True,exist_ok=False)
    manifest=ROOT/'assets/art/scenery/transitions/london--london-country/candidates/departure-composition/batch-001/study.json'
    binary=ROOT/'target/release/quiet-carriage'
    extra=['--departure-study',str(manifest.relative_to(ROOT))]
    evidence=dict(binary_sha256=digest(binary),study_sha256=digest(manifest),captures=[])
    if not args.motion:
        for name,position in [('01-shed',14),('02-city',36),('03-outskirts',63),('04-wall-end',81),('05-fields',118)]:
            capture.CASES[name]=(position,15,'clear',[1120,720],extra)
            result=capture.capture_case(binary,out,name,30)
            evidence['captures'].append(result)
    else:
        command=[str(binary),'--no-dev','--start-journey','--scene-time','0',
                 '--day-hour','15','--weather-preview','clear','--window-size','1120x720',
                 '--capture',str(out/'frame.png'),'--capture-frames','240',
                 '--capture-interval-ms','150','--capture-stop-distance','120',*extra]
        started=time.monotonic()
        with (out/'motion.log').open('xb') as log:
            process=subprocess.Popen(command,cwd=ROOT,stdout=log,stderr=subprocess.STDOUT,start_new_session=True)
            try:
                code=process.wait(timeout=90)
            finally:
                try:os.killpg(process.pid,signal.SIGKILL)
                except ProcessLookupError:pass
                process.wait()
        frames=[]
        for path in sorted(out.glob('frame-*.json')):
            record=json.loads(path.read_text())
            record['png']=str(path.with_suffix('.png').relative_to(ROOT))
            record['sha256']=digest(path.with_suffix('.png'))
            frames.append(record)
        assert frames and code==0
        assert all(b['elapsed_seconds']>a['elapsed_seconds'] and b['travel']>a['travel'] for a,b in zip(frames,frames[1:]))
        evidence.update(command=command,exit_code=code,wall_seconds=time.monotonic()-started,frames=frames,
                        evidence_kind='sampled actual native motion; not interpolated or full frame-rate recording')
    (out/'captures.json').write_text(json.dumps(evidence,indent=2)+'\n')
    print(json.dumps(dict(output=str(out),count=len(evidence.get('frames',evidence['captures'])),exit_code=0)))
    return 0 if all(c['status']=='CAPTURED' for c in evidence['captures']) else 1


if __name__=='__main__':
    raise SystemExit(main())
