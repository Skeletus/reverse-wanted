"""Retain relevant high-speed evidence before the next gameplay log overwrites it."""
import argparse
import collections
import hashlib
import json
import re
from pathlib import Path

p=argparse.ArgumentParser(__doc__)
p.add_argument('source',type=Path)
p.add_argument('output',type=Path)
a=p.parse_args()
a.output.mkdir(parents=True,exist_ok=True)
digest=hashlib.sha256()
counts=collections.Counter()
peaks={}
peak_lines={}
crossings={}
slice_file=(a.output/'high-speed-rows.log').open('wb')
with a.source.open('rb') as source:
    for raw in source:
        digest.update(raw)
        line=raw.decode('utf-8',errors='replace')
        match=re.search(r'speed_kmh=([-\d.]+),gear=(-?\d+),rpm=([-\d.]+)',line)
        if not match:
            continue
        speed,gear,rpm=float(match[1]),int(match[2]),float(match[3])
        counts[gear]+=1
        if (gear==5 and speed>=250) or (gear==6 and speed>=300):
            slice_file.write(raw)
        time_match=re.search(r'\bt=([\d.]+)',line)
        time=float(time_match[1]) if time_match else None
        for target in [300,320,350,360,380,400]:
            if speed>=target and (gear,target) not in crossings:
                crossings[(gear,target)]=dict(time_s=time,speed_kmh=speed)
        if gear in peaks and speed<=peaks[gear]['speed_kmh']:
            continue
        entry=dict(speed_kmh=speed,gear=gear,rpm=rpm,time_s=time)
        for key in ['position','throttle','brake','steer','pitch','roll','grounded','wall','boundary','transmission_mode','shift_delta','shift_accepted']:
            value=re.search(r'\b'+key+r'=([^,]+)',line)
            if value:
                entry[key]=value[1]
        for key in ['induction_spool','net_engine_torque_nm','shaft_torque_nm','effective_ratio']:
            value=re.search(key+r': ([^,}]+)',line)
            if value:
                entry[key]=float(value[1])
        peaks[gear]=entry
        peak_lines[gear]=raw
slice_file.close()
for gear,raw in peak_lines.items():
    (a.output/f'peak-gear{gear}.log').write_bytes(raw)
result=dict(source=str(a.source.resolve()),source_bytes=a.source.stat().st_size,source_sha256=digest.hexdigest(),
    authority='Existing reconstruction gameplay session; not original-game telemetry',
    counts=dict(counts),peaks=peaks,
    first_crossings=[dict(gear=key[0],target_kmh=key[1],**value) for key,value in crossings.items()])
(a.output/'summary.json').write_text(json.dumps(result,indent=2)+'\n')
print(json.dumps({'source_sha256':result['source_sha256'],'peaks':{g:p['speed_kmh'] for g,p in peaks.items()}},indent=2))
