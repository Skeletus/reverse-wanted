"""Summarize native manual scenarios against bounded video observations.

Original key times and telemetry are absent. This deliberately reports observed
ordering and differences, never a latency/RPM-trajectory parity score.
"""
import argparse
import csv
import json
from pathlib import Path

p = argparse.ArgumentParser(__doc__)
p.add_argument('trace', type=Path)
p.add_argument('--video', type=Path, default=Path('analysis/m5/gameplay-video/observations.json'))
p.add_argument('--output', type=Path, required=True)
a = p.parse_args()
rows = list(csv.DictReader(a.trace.open(newline='')))
video = json.loads(a.video.read_text())
events = []
for name, event in zip(['first-second', 'second-third'], video['events']):
    request = next(r for r in rows if r['phase'] == name+'-request')
    response = [r for r in rows if r['phase'] == name+'-response']
    start = float(request['time_s'])
    # A threshold for describing the saved trace, not a simulation tuning value
    # or an inferred native clutch timing constant.
    drop = next((r for r in response if float(r['rpm']) < float(request['before_rpm'])-500), None)
    coupled = next((r for r in response if r['clutch_state']=='0'), None)
    events.append(dict(
        video_transition=event,
        rust_before_gear=int(request['before_gear']), rust_gear=int(request['gear']),
        accepted=request['accepted']=='1',
        rust_request_time_s=start,
        rust_speed_before_kmh=float(request['before_speed_kmh']),
        rust_speed_after_kmh=float(request['speed_kmh']),
        rust_rpm_before=float(request['before_rpm']), rust_rpm_request_tick=float(request['rpm']),
        rust_rpm_after_0_1s=float(response[11]['rpm']),
        rust_rpm_after_0_25s=float(response[29]['rpm']),
        rust_rpm_after_0_5s=float(response[59]['rpm']),
        rust_min_response_rpm=min(float(r['rpm']) for r in response),
        rust_time_to_500rpm_drop_s=None if drop is None else float(drop['time_s'])-start,
        rust_time_to_clutch_state0_s=None if coupled is None else float(coupled['time_s'])-start,
        rust_clutch_duration_s=float(request['clutch_duration_s']),
        rust_hud_rpm_before=float(request['before_hud_rpm']),
        rust_hud_rpm_request_tick=float(request['hud_rpm']),
        rust_hud_rpm_after_0_1s=float(response[11]['hud_rpm']),
        rust_hud_rpm_after_0_25s=float(response[29]['hud_rpm']),
        rust_hud_rpm_after_0_5s=float(response[59]['hud_rpm']),
        rust_hud_degrees_request_tick=66+min(max(float(request['hud_rpm'])/10000,0),1)*228,
        original_numeric_rpm_trajectory='unmeasured internally; sampled needle pixels are retained separately',
        latency_comparison='unavailable: original button timestamps absent',
    ))
summary = dict(
    authority='Rust controlled full-throttle flat fixture versus original sampled video; input/road/configuration not matched',
    video_sha256=video['source_sha256'], events=events,
    first_hold_gears=sorted(set(int(r['gear']) for r in rows if r['phase']=='first_limiter_hold')),
    max_suspension_compression_m=max(float(r[f'wheel{i}_compression']) for r in rows for i in range(4)),
    limitations=video['limitations']+['No numerical RPM or torque parity established','Original alternate HUD RPM interface and update cadence remain unresolved'],
)
a.output.write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
