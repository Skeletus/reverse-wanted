"""Slice authored road triangles into lane centres; no world modifications."""
import csv
from pathlib import Path
base = Path(__file__).parent
triangles = []
for sector in (743,744,746,747,749,750,751):
    for r in csv.DictReader((base / f'triangles{sector}.csv').open()):
        if r['kind'].startswith('TRN_') and 'ROAD_HIGHLANDS' in r['kind']:
            triangles.append((sector,[[float(r[p+c]) for c in 'xyz'] for p in 'abc']))
route=[]
for x in range(1250,1861,5):
    segments=[]
    for sector,v in triangles:
        cut=[]
        for a,b in zip(v,v[1:]+v[:1]):
            if min(a[0],b[0]) <= x <= max(a[0],b[0]) and a[0]!=b[0]:
                t=(x-a[0])/(b[0]-a[0]);cut.append([a[j]+t*(b[j]-a[j]) for j in range(3)])
        if len(cut)==2 and abs(cut[0][2]-cut[1][2])>1e-4:
            segments.append((min(q[2] for q in cut),max(q[2] for q in cut),sector,cut))
    merged=[]
    for lo,hi,sector,cut in sorted(segments):
        if merged and lo <= merged[-1][1]+.1: merged[-1][1]=max(hi,merged[-1][1])
        else: merged.append([lo,hi])
    # North bore, containing the reported coordinate.
    if not merged: continue
    lo,hi=max(merged)
    # Keep a driving lane clear of the authored centre-line delineator posts.
    z=(lo+hi)/2+3.0
    hits=[]
    for a,b,sector,cut in segments:
        if a<=z<=b:
            v,w=cut;t=(z-v[2])/(w[2]-v[2]);hits.append((v[1]+t*(w[1]-v[1]),sector))
    if hits:
        y,sector=min(hits);route.append((x,y,z,sector))
(base/'route.tsv').write_text(''.join('\t'.join(map(str,p))+'\n' for p in reversed(route)))
print('route points',len(route),'endpoints',route[:1],route[-1:])
