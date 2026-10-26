"""Summarize retained per-tick feature evidence; never reruns or alters a fixture."""
import csv
import hashlib
import json
import math
import sys
from pathlib import Path

here = Path(__file__).resolve().parent
directory = Path(sys.argv[1]) if len(sys.argv) > 1 else here / 'after-final' / 'features'
results = []
for path in sorted(directory.glob('*-physical.csv')):
    with path.open(encoding='utf-8', newline='') as source:
        rows = list(csv.DictReader(source))
    settled = [r for r in rows if int(r['tick']) >= 120]
    points = [tuple(float(r[k]) for k in ('x', 'y', 'z')) for r in rows]
    contact_heights = [float(r[f'w{i}_contact_y']) for r in settled for i in range(4)
                       if r[f'w{i}_contact_y'] not in ('', 'NaN', 'nan')]
    results.append(dict(
        checkpoint=path.name.removesuffix('-physical.csv'),
        ticks=len(rows),
        path_distance_m=sum(math.dist(a, b) for a, b in zip(points, points[1:])),
        horizontal_displacement_m=math.hypot(points[-1][0]-points[0][0], points[-1][2]-points[0][2]),
        initial_position=points[0], final_position=points[-1],
        invalid_wheel_queries=sum(int(r['invalid_queries']) for r in rows),
        obstacle_guard_ticks=sum(r['obstacle'] == 'true' for r in rows),
        boundary_guard_ticks=sum(r['boundary'] == 'true' for r in rows),
        stream_not_ready_ticks=sum(r['stream_ready'] != 'true' for r in rows),
        minimum_grounded_after_settle=min(int(r['grounded']) for r in settled),
        maximum_grounded_after_settle=max(int(r['grounded']) for r in settled),
        final_grounded=int(rows[-1]['grounded']),
        contact_height_range_after_settle=[min(contact_heights), max(contact_heights)],
        material_keys_after_settle=sorted({r[f'w{i}_material'] for r in settled for i in range(4)}),
    ))
report = dict(
    binary_sha256=hashlib.sha256((directory.parent / 'nfsmw-drive.exe').read_bytes()).hexdigest(),
    scope='720 normal physics ticks per placed start: 120 neutral settling, 600 throttle pulses. '
          'Headless physical publication followed by real persistent GPU initial-pose captures. '
          'Short local driving, not full-feature traversal or travel between checkpoints.',
    checkpoints=results,
)
output = directory.parent if len(sys.argv) > 1 else here
(output / 'feature-driving-summary.json').write_text(json.dumps(report, indent=2) + '\n', encoding='utf-8')
print(json.dumps(report, indent=2))
