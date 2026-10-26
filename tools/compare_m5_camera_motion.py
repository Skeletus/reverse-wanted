"""Verify projection selection preserves every non-projection camera CSV signal."""
import argparse
import csv
import json
from pathlib import Path

p = argparse.ArgumentParser(__doc__)
p.add_argument('original', type=Path)
p.add_argument('recording', type=Path)
p.add_argument('--output', type=Path, required=True)
a = p.parse_args()
projection = {'vertical_fov_deg', 'car_left_px', 'car_top_px', 'car_right_px',
              'car_bottom_px', 'car_width_px', 'car_height_px'}
with a.original.open(newline='') as f, a.recording.open(newline='') as g:
    left, right = csv.DictReader(f), csv.DictReader(g)
    if left.fieldnames != right.fieldnames:
        raise ValueError('Camera trace schemas differ')
    columns = [c for c in left.fieldnames if c not in projection]
    count = 0
    while True:
        before, after = next(left, None), next(right, None)
        if before is None or after is None:
            if before != after:
                raise ValueError('Camera trace sample counts differ')
            break
        for field in columns:
            if before[field] != after[field]:
                raise ValueError(f'Non-projection difference at sample {count}, {field}: '
                                 f'{before[field]} != {after[field]}')
        count += 1
report = dict(samples=count, identical_non_projection_columns=columns,
              excluded_projection_columns=sorted(projection), passed=True,
              authority='Deterministic Rust traces; no original-game motion parity claim')
a.output.write_text(json.dumps(report, indent=2) + '\n')
print(json.dumps(dict(samples=count, identical_columns=len(columns), passed=True)))
