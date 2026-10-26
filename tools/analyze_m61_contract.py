"""Validate recorded synthetic BMW ground contracts, never original-game parity."""
import argparse
import csv
import json
import math
from pathlib import Path

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('before', type=Path)
p.add_argument('after', type=Path)
p.add_argument('output', type=Path)
a = p.parse_args()
results = {}
expected = {'flat_baseline','gentle_uphill','gentle_downhill','flat_to_slope',
    'single_wheel_curb','two_wheel_curb','road_edge_partial','level_departure_landing',
    'ramp_jump_landing','repeated_loss_recovery'}
assert {p.stem for p in a.after.glob('*.csv')} == expected, 'Missing or unexpected scenario CSV'
for path in sorted(a.after.glob('*.csv')):
    rows = list(csv.DictReader(path.open()))
    driven = rows[120:]
    checks = {}
    checks['complete_trace'] = len(rows) == 1080
    checks['finite_body'] = all(math.isfinite(float(r[k])) for r in rows for k in
        ('px','py','pz','vx','vy','vz','qx','qy','qz','qw','angular_x','angular_y','angular_z'))
    checks['no_guard'] = all(r['boundary'] == '0' and r['collision'] == '0' for r in rows)
    checks['unloaded_zero_force'] = all(
        r[f'w{i}_grounded'] != '0' or all(float(r[f'w{i}_{k}']) == 0 for k in
        ('longitudinal_force','lateral_force','normal_load')) for r in rows for i in range(4))
    checks['finite_domain_support'] = all(r[f'w{i}_query_valid'] != '0' or
        r[f'w{i}_grounded'] == '0' for r in rows for i in range(4))
    checks['finite_wheel_response'] = all(math.isfinite(float(r[f'w{i}_{k}'])) for r in rows
        for i in range(4) for k in ('compression','vertical_velocity','longitudinal_force','lateral_force','normal_load'))
    checks['finite_available_contacts'] = all(r[f'w{i}_retained_valid'] == '0' or
        all(math.isfinite(float(r[f'w{i}_{k}'])) for k in
            ('contact_x','contact_y','contact_z','normal_x','normal_y','normal_z','signed_distance'))
        for r in rows for i in range(4))
    counts = [int(r['grounded_count']) for r in driven]
    losses = sum(x == 0 and y > 0 for x,y in zip(counts[1:],counts))
    landings = sum(x > 0 and y == 0 for x,y in zip(counts[1:],counts))
    name = path.stem
    checks['traversed_feature'] = float(driven[-1]['pz']) < -43
    if name in ('level_departure_landing', 'ramp_jump_landing'):
        checks['full_airborne_then_landing'] = losses >= 1 and landings >= 1
        checks['final_second_four_wheel_recovery'] = all(c == 4 for c in counts[-120:])
    if name == 'repeated_loss_recovery':
        checks['repeated_loss_and_landing'] = losses >= 3 and landings >= 3
        checks['final_second_four_wheel_recovery'] = all(c == 4 for c in counts[-120:])
        loss_stations = [-float(r['pz']) for r, previous in zip(driven[1:],counts)
                         if int(r['grounded_count']) == 0 and previous > 0]
        checks['distinct_drop_stations'] = all(any(lo <= d < hi for d in loss_stations)
            for lo,hi in ((25,40),(55,72.5),(90,110)))
    if name == 'road_edge_partial':
        checks['partial_contact_loss'] = any(0 < c < 4 for c in counts)
    if name in ('single_wheel_curb','two_wheel_curb'):
        elevated = [sum(r[f'w{i}_grounded'] == '1' and float(r[f'w{i}_contact_y']) > .06
                        for i in range(4)) for r in driven]
        checks['curb_contact_order'] = next((n for n in elevated if n), 0) == (1 if name.startswith('single') else 2)
        wheel_order = []
        for r in driven:
            raised = [i for i in range(4) if r[f'w{i}_grounded'] == '1' and float(r[f'w{i}_contact_y']) > .06]
            if raised and (not wheel_order or raised != wheel_order[-1]):
                wheel_order.append(raised)
        checks['front_then_rear_curb'] = wheel_order[:2] == (
            [[0],[0,2]] if name.startswith('single') else [[0,1],[0,1,2,3]])
    if name in ('gentle_uphill','gentle_downhill','flat_to_slope'):
        checks['slope_normal'] = any(abs(float(r[f'w{i}_normal_z'])) > .01 for r in driven for i in range(4))
    previous = a.before / path.name
    if name == 'flat_baseline':
        checks['baseline_identical'] = previous.read_bytes() == path.read_bytes()
    results[name] = dict(checks=checks, passed=all(checks.values()), full_airborne_events=losses,
        landings=landings, contact_histogram=[counts.count(i) for i in range(5)],
        max_airborne_s=max(float(r['airborne_duration']) for r in driven),
        max_vertical_acceleration=max(abs(float(r['vertical_acceleration'])) for r in driven),
        final_position=[float(driven[-1][k]) for k in ('px','py','pz')])
a.output.write_text(json.dumps({'scope':'Synthetic contract validation only; not original-game parity',
    'results':results}, indent=2))
for name, result in results.items():
    print(name, 'PASS' if result['passed'] else 'FAIL',
          [k for k,v in result['checks'].items() if not v])
raise SystemExit(0 if results and all(r['passed'] for r in results.values()) else 1)
