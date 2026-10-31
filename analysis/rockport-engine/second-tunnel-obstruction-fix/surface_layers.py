"""Independent vertical intersections of original, transformed asset triangles."""
import csv
from pathlib import Path
b=Path(__file__).parent
with (b/'original-surface-layers.csv').open('w',newline='') as out:
    w=csv.writer(out);w.writerow(['sample','sector','kind','instance','model','triangle','x','height','z'])
    for sector in (944,1053):
        for r in csv.DictReader((b/f'triangles{sector}.csv').open()):
            a,c,d=[[float(r[p+j]) for j in 'xyz'] for p in 'abc']
            denominator=(c[2]-d[2])*(a[0]-d[0])+(d[0]-c[0])*(a[2]-d[2])
            if abs(denominator)<1e-8:continue
            for name,x,z in [('reported',151.33,-2030.25),('visual-overlap',97.09797,-2070.44)]:
                u=((c[2]-d[2])*(x-d[0])+(d[0]-c[0])*(z-d[2]))/denominator
                v=((d[2]-a[2])*(x-d[0])+(a[0]-d[0])*(z-d[2]))/denominator
                q=1-u-v
                if min(u,v,q)>=-1e-5:
                    w.writerow([name,sector,r['kind'],r['instance'],r['model'],r['triangle'],x,u*a[1]+v*c[1]+q*d[1],z])
print((b/'original-surface-layers.csv').read_text())
