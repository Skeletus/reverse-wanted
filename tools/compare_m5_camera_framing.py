"""Summarize same-body camera lift fixtures and assemble before/after captures."""
import argparse
import csv
import json
from collections import defaultdict
from pathlib import Path
from PIL import Image
from compare_m5_camera import tile, pair_image

p = argparse.ArgumentParser(__doc__)
p.add_argument('captures', type=Path)
p.add_argument('output', type=Path)
a = p.parse_args()
a.output.mkdir(parents=True, exist_ok=True)
rows = defaultdict(dict)
with (a.captures / 'framing.csv').open(newline='') as f:
    for row in csv.DictReader(f):
        rows[(row['scenario'], row['time_s'])][row['camera']] = row
groups = defaultdict(list)
for (scenario, time), pair in rows.items():
    before, after = pair['before'], pair['after']
    for field in ['grade_deg', 'speed_mps', 'horizontal_boom',
                  'fov_deg', 'up_x', 'up_y', 'up_z']:
        assert before[field] == after[field], (scenario, time, field)
    assert abs(float(after['eye_height']) - float(before['eye_height']) - .25) < 3e-5
    assert abs(float(after['target_height']) - float(before['target_height']) + .25) < 3e-5
    groups[scenario].append((float(time), before, after))
report = dict(scope='Synthetic camera inputs and tangent plane; not original-game or physics replay',
              paired_samples=len(rows), invariants='horizontal boom, FOV, world up, speed, grade unchanged',
              scenarios={})
fields = ['eye_height', 'target_height', 'down_pitch_deg', 'horizontal_boom',
          'center_x', 'center_y', 'width', 'height']
for scenario, samples in groups.items():
    samples.sort()
    _, before, after = min(samples, key=lambda s: abs(s[0] - 3.))
    report['scenarios'][scenario] = dict(
        at_3s={field: dict(before=float(before[field]), after=float(after[field])) for field in fields},
        max_added_pitch_degrees=max(float(y['down_pitch_deg'])-float(x['down_pitch_deg']) for _, x,y in samples),
        max_width_change_screen_fraction=max(abs(float(y['width'])-float(x['width'])) for _,x,y in samples))
    def clipping(row):
        top = float(row['center_y']) - float(row['height']) / 2
        bottom = float(row['center_y']) + float(row['height']) / 2
        return max(0., -top, bottom - 1.) * 720
    report['scenarios'][scenario]['max_vertical_clipping_px'] = {
        label: max(clipping(sample[index]) for sample in samples)
        for label,index in [('before',1),('after',2)]}
    assert report['scenarios'][scenario]['max_vertical_clipping_px']['after'] < .01
    for tick in ([0,60,90,120,180] if scenario.startswith('flat-') else [90]):
        left = a.captures / f'{scenario}-{tick:03}-before.png'
        right = a.captures / f'{scenario}-{tick:03}-after.png'
        if left.exists() and right.exists():
            with Image.open(left) as x, Image.open(right) as y:
                pair_image(tile(x, f'{scenario} / {tick/30:g}s: BEFORE', 'Native reconstruction, no framing adjustment'),
                           tile(y, f'{scenario} / {tick/30:g}s: AFTER', '+0.25 m eye / -0.25 m target; same horizontal boom and FOV'),
                           a.output / f'{scenario}-{tick:03}.jpg')
(a.output / 'summary.json').write_text(json.dumps(report, indent=2)+'\n')
print(json.dumps(dict(paired_samples=len(rows), scenarios=len(groups), passed=True)))
