import csv,json,math,collections
from pathlib import Path
p=Path('analysis/m6.1.5/map-fidelity')
def read(name):
 r=list(csv.DictReader(open(p/name,encoding='utf-8-sig'),delimiter='\t'))
 for t in r:
  t['v']=json.loads(t.pop('vertices')); a,b,c=t['v']; ux,uy,uz=[b[i]-a[i] for i in range(3)];vx,vy,vz=[c[i]-a[i] for i in range(3)];n=[uy*vz-uz*vy,uz*vx-ux*vz,ux*vy-uy*vx];t['up']=abs(n[1])/max(1e-9,math.sqrt(sum(x*x for x in n)));t['center']=[sum(v[i] for v in t['v'])/3 for i in range(3)];t['den']=(b[0]-a[0])*(c[2]-a[2])-(b[2]-a[2])*(c[0]-a[0])
 return r
def grid(ts):
 g=collections.defaultdict(list)
 for t in ts:
  if t['up']<.65:continue
  for x in range(math.floor(min(v[0] for v in t['v'])/25),math.floor(max(v[0] for v in t['v'])/25)+1):
   for z in range(math.floor(min(v[2] for v in t['v'])/25),math.floor(max(v[2] for v in t['v'])/25)+1):g[x,z].append(t)
 return g
def hits(g,x,z):
 out=[]
 for t in g.get((math.floor(x/25),math.floor(z/25)),[]):
  a,b,c=t['v'];den=t['den']
  if abs(den)<1e-7:continue
  u=((x-a[0])*(c[2]-a[2])-(z-a[2])*(c[0]-a[0]))/den;v=((b[0]-a[0])*(z-a[2])-(b[2]-a[2])*(x-a[0]))/den
  if u>=-1e-5 and v>=-1e-5 and u+v<=1.00001:out.append((a[1]+u*(b[1]-a[1])+v*(c[1]-a[1]),t))
 return out
c=read('feature-collision-triangles.tsv');v=read('feature-visual-triangles.tsv');cg=grid(c);vg=grid(v)
# Score straight corridors using original collision triangles at three cross-road sample offsets.
def corridor(q,yaw):
 x,y,z=q; dx,dz=-math.sin(yaw),-math.cos(yaw);hs=[];minimum=100
 for along in range(-3,26,2):
  for side in [-2.4,-1.2,0,1.2,2.4]:
   xx=x+dx*along+dz*side;zz=z+dz*along-dx*side
   hh=[h for h,_ in hits(cg,xx,zz) if abs(h-y)<4]
   if not hh:return along-2,hs
   h=min(hh,key=lambda h:abs(h-y));hs.append(h)
 return 25,hs
queries=[('college-tunnel', '417','TUNNEL'),('lighthouse-bridge','1876','BRIDGE'),('fishing-bridge','1746','BRIDGE'),('industrial-elevated','261','OVERPASS'),('southwest-multilevel','548','OVERPASS')]
results=[]
for label,sector,word in queries:
 cand=[]
 for t in c:
  if t['up']<.9:continue
  q=t['center'];vh=hits(vg,q[0],q[2]);feature=[(h,r) for h,r in vh if r['section']==sector and word in r['name'] and abs(h-q[1])<(6 if word=='OVERPASS' else .15)]
  near=[(h,r) for h,r in vh if (('ROAD' in r['name']) or (word=='BRIDGE' and 'BRIDGESEAM' in r['name'])) and abs(h-q[1])<.15]
  if not feature:continue
  if not near:continue
  layers=sorted(set(round(h,3) for h,_ in hits(cg,q[0],q[2])))
  stacked=any(abs(h-q[1])>3 for h in layers)
  roof=any(h-q[1]>3 and 'TUNNEL' in r['name'] for h,r in vh)
  # Try original triangle's longest edge and regular directions to maximize longitudinal support.
  dirs=[i*math.pi/36 for i in range(72)]
  for yaw in dirs:
   length,hs=corridor(q,yaw)
   score=length+(20 if label.endswith('multilevel') and stacked else 0)+(20 if label.endswith('tunnel') and roof else 0)
   cand.append((score,length,t,yaw,near,layers,roof,hs,feature))
   if length==25:break
  if cand and cand[-1][0]>= (45 if label.endswith(("multilevel","tunnel")) else 25):break
 cand.sort(key=lambda x:x[0],reverse=True)
 print(label,'candidates',len(cand))
 if not cand:continue
 a=cand[0];score,length,t,yaw,near,layers,roof,hs,feature=a;q=t['center']
 record=dict(label=label,sector=int(sector),viewer_road_point=q,viewer_spawn=[q[0],q[1]+1,q[2]],yaw=yaw,collision_section=int(t['section']),collision_triangle=int(t['triangle']),collision_material=t['material'],collision_vertices=t['v'],road_visual_matches=[{k:r[k] for k in ['section','scene','instance','name','solid_offset','triangle']}|{'height':h} for h,r in near],road_material_layers_at_xy=layers,feature_structure_matches=[{k:r[k] for k in ['section','scene','instance','name','solid_offset','triangle']}|{'height':h} for h,r in feature],tunnel_ceiling_observed=roof,corridor_checked_forward_m=length,corridor_height_range=[min(hs),max(hs)] if hs else None)
 results.append(record);print(json.dumps(record,indent=2))
(p/'feature-candidates.json').write_text(json.dumps(results,indent=2),encoding='utf-8')
