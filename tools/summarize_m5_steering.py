"""Controlled Rust steering response; original-game measurements remain unpaired."""
import argparse,csv,json,math
from pathlib import Path

def measure(path):
    with Path(path).open(encoding='utf-8-sig',newline='') as stream:
        rows=[{k:float(v) for k,v in row.items()} for row in csv.DictReader(stream)]
    if not rows or any(not math.isfinite(v) for row in rows for v in row.values()):
        raise ValueError('empty/nonfinite steering trace')
    if any(row['collision'] or row['boundary'] for row in rows):
        raise ValueError('obstacle/boundary contaminated steering trace')
    active=[row for row in rows if abs(row['steer'])>0.01]
    if not active: raise ValueError('trace has no steering pulse')
    start=active[0]['time_s']; end=active[-1]['time_s']
    def at(t):return min(rows,key=lambda row:abs(row['time_s']-t))
    peak=max(abs(row['steering_rad']) for row in active)
    ninety=next((row['time_s']-start for row in active if abs(row['steering_rad'])>=peak*.9),None)
    initial=at(start); early=at(start+.1); quarter=at(start+.25)
    return dict(source=str(path),initial_speed_kmh=rows[0]['speed_mps']*3.6,pulse_start_s=start,pulse_last_sample_s=end,
        pulse_speed_range_kmh=[min(row['speed_mps'] for row in active)*3.6,max(row['speed_mps'] for row in active)*3.6],
        center_angle_at_100ms_deg=math.degrees(early['steering_rad']),speed_at_100ms_kmh=early['speed_mps']*3.6,
        center_angle_at_250ms_deg=math.degrees(quarter['steering_rad']),peak_center_during_input_deg=math.degrees(peak),
        time_to90_percent_observed_peak_s=ninety,yaw_change_first250ms_rad=quarter['yaw_rad']-initial['yaw_rad'],
        peak_yaw_rate_during_input_radps=max(abs(row['omega_y_radps']) for row in active))

def main():
    parser=argparse.ArgumentParser();parser.add_argument('directory',type=Path);parser.add_argument('--reference-rust',type=Path);parser.add_argument('--output',type=Path,required=True);args=parser.parse_args()
    result=dict(authority='Rust-only original-asset scenarios; no matched original-game steering measurements',
        protocol='Low/medium/high: actual throttle warmup, immediate 0.5s steering pulse, 3s trace; existing steering.csv keeps historical 1..3s pulse. Coasting speed changes are reported.',
        scenarios={name:measure(args.directory/(name+'.csv')) for name in ['steering_low','steering_medium','steering_high','steering']})
    if args.reference_rust: result['historical_rust_steering']=measure(args.reference_rust/'steering.csv')
    args.output.write_text(json.dumps(result,indent=2,allow_nan=False)+'\n',encoding='utf-8');print(json.dumps(result,indent=2))
if __name__=='__main__':main()
