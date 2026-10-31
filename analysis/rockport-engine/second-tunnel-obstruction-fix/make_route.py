"""Lane samples from original Highway 4 road triangles, not replacement geometry."""
import csv
import sys
from pathlib import Path
b=Path(__file__).parent
triangles=[]
upper='--upper' in sys.argv
for sector in (944,1053):
    for r in csv.DictReader((b/f'triangles{sector}.csv').open()):
        if r['kind'].startswith('TRN_') and ('ROAD_HIGHWAY4_01' if upper else 'ROAD_HIGHWAY4_XX') in r['kind']:
            triangles.append((sector,[[float(r[p+c]) for c in 'xyz'] for p in 'abc']))
route=[]
for x in (range(-235,-119,2) if upper else range(-110,461,5)):
    cuts=[]
    for sector,v in triangles:
        points=[]
        for a,c in zip(v,v[1:]+v[:1]):
            if min(a[0],c[0])<=x<=max(a[0],c[0]) and a[0]!=c[0]:
                t=(x-a[0])/(c[0]-a[0]);points.append([a[j]+t*(c[j]-a[j]) for j in range(3)])
        if len(points)==2 and abs(points[0][2]-points[1][2])>.0001:
            cuts.append((min(p[2] for p in points),max(p[2] for p in points),sector,points))
    merged=[]
    for lo,hi,sector,points in sorted(cuts):
        if merged and lo<=merged[-1][1]+.1:merged[-1][1]=max(merged[-1][1],hi)
        else:merged.append([lo,hi])
    if not merged:continue
    lo,hi=max(merged)
    # Follow a traffic lane five metres from the outside authored road edge.
    # Median openings intermittently merge carriageway intervals; their centre
    # would jump across the original delineator posts.
    z=hi-5
    for a,c,sector,points in cuts:
        if a<=z<=c:
            v,w=points;t=(z-v[2])/(w[2]-v[2]);y=v[1]+t*(w[1]-v[1]);route.append((x,y,z,sector));break
(b/('upper-route.tsv' if upper else 'route.tsv')).write_text(''.join('\t'.join(map(str,p))+'\n' for p in route))
print(len(route),'points',route[0],route[-1])
print('near reported:',[p for p in route if 145<=p[0]<=155])
