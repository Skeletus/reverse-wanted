import sys,json,mmap,math
from pathlib import Path
sys.path.insert(0,'tools')
from probe_m2_sectors import chunks,scenery
root=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005')
d=json.load(open('analysis/m2/sector141.json'))
rows=[]
with (root/'TRACKS/STREAML2RA.BUN').open('rb') as f,mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ) as b:
 for e in d['directory']:
  for off,kind,n in chunks(b,e['stream_offset'],e['stream_offset']+e['stream_bytes']):
   if kind!=0x80034100:continue
   s=scenery(b,off,n)
   for p in s['placements']:
    name=s['models'][p['model_index']]['name']; a=p['bounds']; x=(a[0]+a[3])/2;y=(a[1]+a[4])/2
    if name.startswith('TRN_') or any(t in name.upper() for t in ['STADIUM','COLLEGE','GOLF','BUSSTAT']):rows.append(dict(name=name,x=x,y=y,section=e['section_id'],bounds=a))
Path('analysis/m2/location-context.json').write_text(json.dumps(rows,indent=2))
near=sorted(rows,key=lambda r:(r['x']-360)**2+(r['y']-2490)**2)
for r in near[:25]:print(r['section'],r['name'],round(r['x']),round(r['y']))
print('LANDMARKS')
for r in rows:
 if any(t in r['name'].upper() for t in ['STADIUM','COLLEGE','GOLF','BUSSTAT']): print(r['section'],r['name'],round(r['x']),round(r['y']))
