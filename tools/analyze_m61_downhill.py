import csv,math,json
from pathlib import Path
base=Path('analysis/m6.1/completion')
rows=list(csv.DictReader((base/'original-after/original_downhill_candidate.csv').open()))
tris=list(csv.DictReader((base/'sector141-vertices.csv').open()))
def mat(r):
 x,y,z,w=[float(r[k]) for k in ('qx','qy','qz','qw')]
 return [[1-2*z*z-2*y*y,2*w*z+2*y*x,2*z*x-2*w*y],[2*y*x-2*w*z,1-2*z*z-2*x*x,2*z*y+2*w*x],[2*w*y+2*z*x,2*z*y-2*w*x,1-2*y*y-2*x*x]]
def transform(v,m):return [sum(v[i]*m[i][j] for i in range(3)) for j in range(3)]
def sub(a,b):return [x-y for x,y in zip(a,b)]
def dot(a,b):return sum(x*y for x,y in zip(a,b))
reference=.62100005+.1524
# Recover offsets from initial known contact coordinates, independent of query misses.
r=rows[0];m=mat(r);local=[]
for i in range(4):
 point=[float(r[f'w{i}_contact_{k}']) for k in ('x','y','z')]
 point[1]-=float(r[f'w{i}_signed_distance'])/float(r[f'w{i}_normal_y'])
 delta=sub(point,[float(r[k]) for k in ('px','py','pz')]);delta[1]-=reference
 local.append([dot(delta,m[j]) for j in range(3)])
def height(t,p):
 a,b,c=[[float(t[f'{v}{k}']) for k in ('x','y','z')] for v in ('a','b','c')]
 x0,z0=b[0]-a[0],b[2]-a[2];x1,z1=c[0]-a[0],c[2]-a[2];x2,z2=p[0]-a[0],p[2]-a[2]
 den=x0*z1-z0*x1
 if abs(den)<1e-7:return None
 u=(x2*z1-z2*x1)/den;v=(x0*z2-z0*x2)/den
 if u>=-1e-5 and v>=-1e-5 and u+v<=1.00001:return a[1]+u*(b[1]-a[1])+v*(c[1]-a[1])
def distance(t,p):
 pts=[[float(t[f'{v}{k}']) for k in ('x','z')] for v in ('a','b','c')];p=[p[0],p[2]];best=1e9
 for a,b in zip(pts,pts[1:]+pts[:1]):
  d=sub(b,a);q=sub(p,a);f=max(0,min(1,dot(q,d)/max(dot(d,d),1e-10)))
  best=min(best,math.dist(p,[a[j]+f*d[j] for j in range(2)]))
 return best
out=[];maxerr=0
for tick,r in enumerate(rows):
 m=mat(r);pos=[float(r[k]) for k in ('px','py','pz')]
 for i in range(4):
  v=transform(local[i],m);p=[pos[j]+v[j]+(reference if j==1 else 0) for j in range(3)]
  if r[f'w{i}_query_valid']=='1':
   maxerr=max(maxerr,abs(p[0]-float(r[f'w{i}_contact_x'])),abs(p[2]-float(r[f'w{i}_contact_z'])))
   continue
  if tick<120:continue
  candidates=[(int(t['triangle']),h) for t in tris if int(t['flags'])&8==0 and (h:=height(t,p)) is not None]
  nearest=min(tris,key=lambda t:distance(t,p))
  out.append(dict(tick=tick,time=float(r['time_s']),wheel=i,anchor=p,body=pos,candidates=candidates,nearest_triangle=int(nearest['triangle']),nearest_xz_distance=distance(nearest,p),lowest_height_above_anchor=min([h-p[1] for _,h in candidates],default=None)))
(base/'downhill-query-audit.json').write_text(json.dumps(dict(method='Offline quaternion reconstruction from known initial contacts; refheight=.62100005+.1524. XZ reconstructed valid-anchor max error reported; candidate test duplicates barycentric domain. Not native runtime telemetry.',local_offsets=local,max_valid_anchor_xz_error=maxerr,missing=out),indent=2))
print('local',local,'maxerr',maxerr,'misses',len(out))
print('empty domain',sum(not x['candidates'] for x in out),'candidate exists',sum(bool(x['candidates']) for x in out))
for i in range(4):
 print('first wheel',i,next((x for x in out if x['wheel']==i),None))
print('first with candidate',next((x for x in out if x['candidates']),None))
# Neighbor candidates explain single-sector fixture coverage, not native cache behavior.
a=json.loads((base/'downhill-query-audit.json').read_text())
neighbors={sector:list(csv.DictReader((base/f'sector{sector}-vertices.csv').open())) for sector in [143,164]}
for missing in a['missing']:
 missing['neighbor_candidates']=[dict(sector=sector,triangle=int(t['triangle']),height=h,height_above_anchor=h-missing['anchor'][1]) for sector,ts in neighbors.items() for t in ts if int(t['flags'])&8==0 and (h:=height(t,missing['anchor'])) is not None]
(base/'downhill-query-audit.json').write_text(json.dumps(a,indent=2))
print('Missing141 queries supported by neighboring decoded strips:',sum(bool(m['neighbor_candidates']) for m in a['missing']))
