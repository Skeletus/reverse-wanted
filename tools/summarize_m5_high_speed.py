"""Summarize measured Rust high-gear traces, without fitting a speed cap."""
import argparse
import csv
import json
from pathlib import Path

p=argparse.ArgumentParser(__doc__)
p.add_argument('directory',type=Path)
a=p.parse_args()
result={
    'authority':'Controlled Rust flat strip; original-game maximum is user feedback, not matched telemetry',
    'original_comparison':{
        'source':'User confirmation, 2026-10-17',
        'settled_speed_kmh_approx':350,
        'conditions':'Flat straight, W held, nitrous off; keyboard, no handling tuning',
    },
    'gears':{},
}
for gear in [5,6]:
    rows=list(csv.DictReader((a.directory/f'gear{gear}.csv').open(newline='')))
    hold=[r for r in rows if r['phase']=='hold']
    coast=[r for r in rows if r['phase']=='coast']
    def crossing(speed):
        row=next((r for r in hold if float(r['speed_kmh'])>=speed),None)
        return None if row is None else float(row['time_s'])
    entry=dict(hold_samples=len(hold),coast_samples=len(coast),
        peak_kmh=max(float(r['speed_kmh']) for r in rows),
        final_hold_kmh=float(hold[-1]['speed_kmh']),
        hold_first_time_s=float(hold[0]['time_s']),
        crossing_times_s={str(v):crossing(v) for v in [250,280,300,320,330,340,350,360,370,380,390,400]},
        coast_final_kmh=float(coast[-1]['speed_kmh']) if coast else None,
        final_position_m=[float(rows[-1][n]) for n in ['x_m','y_m','z_m']],
        force_samples=[])
    for target in [250,300,320,350,360]:
        r=next((r for r in hold if float(r['speed_kmh'])>=target),None)
        if r:
            velocity=[float(r[n]) for n in ['velocity_x','velocity_y','velocity_z']]
            drag=[float(r[n]) for n in ['drag_fx','drag_fy','drag_fz']]
            entry['force_samples'].append(dict(target_kmh=target,time_s=float(r['time_s']),speed_kmh=float(r['speed_kmh']),
                acceleration_mps2=float(r['accel_mps2']),rpm=float(r['rpm']),
                shaft_torque_nm=float(r['shaft_torque_nm']),net_engine_torque_nm=float(r['net_engine_nm']),
                rear_longitudinal_force_n=sum(float(r[f'wheel{i}_long_force']) for i in [2,3]),
                horizontal_drag_power_w=-(velocity[0]*drag[0]+velocity[2]*drag[2])))
    t350,t360=crossing(350),crossing(360)
    entry['seconds_350_to_360']=None if t350 is None or t360 is None else t360-t350
    result['gears'][str(gear)]=entry
(a.directory/'summary.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps(result,indent=2))
