#!/usr/bin/env python3
"""Measure a local edit to the vector master, never an AI repaint or raster edit."""
import json
from pathlib import Path
import xml.etree.ElementTree as ET
from PIL import Image
from export import PACKET, ROOT, digest, render


def trial():
    before = PACKET / 'source/master-before-wall-return.svg'
    after = PACKET / 'source/master.svg'
    out = PACKET / 'repair-proof'
    out.mkdir(exist_ok=True)
    before_nodes = {e.get('id'): ET.tostring(e) for e in ET.parse(before).iter()
                    if e.get('id') and e.tag.endswith('path')}
    after_nodes = {e.get('id'): ET.tostring(e) for e in ET.parse(after).iter()
                   if e.get('id') and e.tag.endswith('path')}
    changed_nodes = [key for key in before_nodes if before_nodes[key] != after_nodes[key]]
    assert changed_nodes == ['wall-return'], changed_nodes
    for name, source in [('before', before), ('after', after)]:
        render(source, 'middle', -2000, -600, 12000, 1100, out / f'{name}-whole.png')
        render(source, 'middle', 4780, -80, 240, 160, out / f'{name}-detail.png')
    a = Image.open(out / 'before-whole.png').convert('RGBA')
    b = Image.open(out / 'after-whole.png').convert('RGBA')
    roi = [6868, 580, 6950, 620]  # Source SVG x + 2000, y + 600; inclusive left/top, exclusive right/bottom.
    changed = outside = 0
    for index, (left, right) in enumerate(zip(a.get_flattened_data(), b.get_flattened_data())):
        if left == right:
            continue
        changed += 1
        x, y = index % a.width, index // a.width
        outside += not (roi[0] <= x < roi[2] and roi[1] <= y < roi[3])
    assert changed > 0 and outside == 0, (changed, outside)
    result = dict(method='Deterministic SVG node edit + rsvg rasterization; vector capability only',
                  changed_node_ids=changed_nodes, roi_pixels=roi, changed_pixels=changed,
                  changed_pixels_outside_roi=outside, compared_pixels=a.width*a.height,
                  raster_painting_preservation='NOT_TESTED; no layered painting editor connected',
                  hashes={str(p.relative_to(ROOT)):digest(p) for p in [before, after, *sorted(out.glob('*.png'))]})
    (out / 'measurements.json').write_text(json.dumps(result, indent=2)+'\n')
    print(json.dumps({k:v for k,v in result.items() if k != 'hashes'},indent=2))


if __name__ == '__main__':
    trial()
