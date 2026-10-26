"""Summarize reconstruction roll scenarios; never asserts original parity."""
import argparse
import csv
import json
import math
from pathlib import Path
p = argparse.ArgumentParser(description=__doc__)
p.add_argument('directory', type=Path)
p.add_argument('--output', type=Path)
a = p.parse_args()
result = {'measurement_source': 'Rust reconstruction only; actual throttle warmup, coast and full-throttle digital pulses', 'cases': {}}
for path in sorted(a.directory.glob('*.csv')):
    with path.open(newline='') as f:
        rows = list(csv.DictReader(f))
    turn = [r for r in rows if r['phase'] == 'turn']
    peak = max(rows, key=lambda r: abs(float(r['roll_rad'])))
    initial = float(rows[0]['roll_rad'])
    result['cases'][path.stem] = {
        'rows': len(rows),
        'initial_speed_kmh': float(rows[0]['speed_kmh']),
        'turn_final_speed_kmh': float(turn[-1]['speed_kmh']),
        'turn_speed_range_kmh': [min(float(r['speed_kmh']) for r in turn), max(float(r['speed_kmh']) for r in turn)],
        'turn_applied_brake_range': [min(float(r['applied_brake']) for r in turn), max(float(r['applied_brake']) for r in turn)],
        'turn_applied_throttle_range': [min(float(r['applied_throttle']) for r in turn), max(float(r['applied_throttle']) for r in turn)],
        'initial_roll_deg': math.degrees(initial),
        'peak_roll_deg': math.degrees(float(peak['roll_rad'])),
        'turn_peak_roll_deg': math.degrees(float(max(turn, key=lambda r: abs(float(r['roll_rad'])))['roll_rad'])),
        'peak_roll_time_s': float(peak['time_s']),
        'final_roll_deg': math.degrees(float(rows[-1]['roll_rad'])),
        'peak_abs_lateral_accel_mps2': max(abs(float(r['lateral_accel_mps2'])) for r in rows),
        'peak_abs_roll_omega_world_z_radps': max(abs(float(r['wz_radps'])) for r in rows),
        'max_render_quaternion_error': max(abs(float(r['render_quaternion_error'])) for r in rows),
        'min_contacts': min(int(r['contact_count']) for r in rows),
        'max_contacts': max(int(r['contact_count']) for r in rows),
        'safety_guard_ticks': sum(int(r['boundary']) + int(r['collision']) for r in rows),
        'compression_min_m': min(float(r[f'wheel{i}_compression_m']) for r in rows for i in range(4)),
        'compression_max_m': max(float(r[f'wheel{i}_compression_m']) for r in rows for i in range(4)),
        'peak_roll_compression_m': [float(peak[f'wheel{i}_compression_m']) for i in range(4)],
        'peak_roll_load_n': [float(peak[f'wheel{i}_load_n']) for i in range(4)],
    }
text = json.dumps(result, indent=2)
if a.output:
    a.output.write_text(text + '\n', encoding='utf-8')
print(text)
