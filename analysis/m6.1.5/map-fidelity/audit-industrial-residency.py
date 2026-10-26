"""Independent original-metadata diagnosis of priority starvation at elevated road."""
import csv,json,struct,math,re
from pathlib import Path
from collections import defaultdict
out=Path('analysis/m6.1.5/map-fidelity')
data=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\TRACKS\L2RA.BUN').read_bytes()
def chunks(blob):
 pos=0
 while pos<len(blob):
  ident,size=struct.unpack_from('<II',blob,pos);yield ident,blob[pos+8:pos+8+size];pos+=8+size
container=next(b for i,b in chunks(data) if i==0x80034150);tables=dict(chunks(container));polys={};b=tables[0x34152];pos=0
while pos<len(b):
 ident=struct.unpack_from('<H',b,pos+8)[0];n=b[pos+10];polys[ident]=[struct.unpack_from('<2f',b,pos+36+8*i) for i in range(n)];pos+=36+8*n
regions={};b=tables[0x34153];pos=0
while pos<len(b):
 ident=struct.unpack_from('<H',b,pos+12)[0];cap=b[pos+15];n=struct.unpack_from('<H',b,pos+16)[0];regions[ident]=sorted(set(v for v in struct.unpack_from('<'+str(n)+'H',b,pos+18) if v<32768));pos+=20+cap*2
def distance(poly,q):
 inside=False;best=math.inf;x,y=q
 for (a,b),(c,d) in zip(poly,poly[1:]+poly[:1]):
  if (b>y)!=(d>y) and x<a+(y-b)*(c-a)/(d-b):inside=not inside
  dx,dy=c-a,d-b;l=dx*dx+dy*dy;t=max(0,min(1,((x-a)*dx+(y-b)*dy)/l)) if l else 0
  best=min(best,math.hypot(x-a-t*dx,y-b-t*dy))
 return 0 if inside else best
rows=list(csv.DictReader(open(out/'placement-bounds.tsv',encoding='utf-8-sig'),delimiter='\t'));owners=defaultdict(set);bydisk=defaultdict(list)
for r in rows:owners[int(r['scene'])].add(int(r['section']));bydisk[int(r['section'])].append(r)
assert len(set((r['section'],r['scene']) for r in rows))==947
q=(2253.4583,931.2083);contain=[i for i in regions if distance(polys[i],q)==0];assert len(contain)==1
selected=regions[contain[0]];visible=set().union(*(owners[s] for s in selected));regionowners=set().union(*(owners[i] for i in regions));sizes={int(r['sector']):int(r['source_payload_bytes']) for r in csv.DictReader(open(out/'full-world/visual-decode-all-sectors.csv')) if r['status']=='ok'}
text=(out/'after-final/features/industrial-elevated-streaming.txt').read_text();resident=json.loads(re.search('Sector IDs: (.*)',text)[1]);records=[]
for disk,ps in bydisk.items():
 trn=[r for r in ps if r['model'].startswith('TRN_')]; chosen=trn or ps
 lo=[min(float(r['auth_min_'+a]) for r in chosen) for a in ['x','y']];hi=[max(float(r['auth_max_'+a]) for r in chosen) for a in ['x','y']];bboxdist=math.hypot(*[max(lo[j]-q[j],q[j]-hi[j],0) for j in range(2)])
 linked=[i for i in regions if disk in owners[i]]; d=min((distance(polys[i],q) for i in linked),default=None)
 records.append(dict(disk=disk,visible=disk in visible,resident=disk in resident,is_region_owner=disk in regionowners,package_aabb_distance=bboxdist,nearest_region_polygon_distance=d,region_ids=linked,visible_scene_ids=[s for s in selected if disk in owners[s]],source_payload_bytes=sizes.get(disk),placement_count=len(ps),terrain_placements=len(trn)))
records.sort(key=lambda r:(r['nearest_region_polygon_distance'] if r['nearest_region_polygon_distance'] is not None else r['package_aabb_distance'],r['disk']))
result=dict(point_original_xy=q,containing_regions=contain,selected_scene_ids=selected,selected_scenes_without_owner=[s for s in selected if not owners[s]],visible_disks=sorted(visible),visible_streamable_disks=sorted(visible-{2600}),visible_streamable_count=len(visible-{2600}),visible_streamable_payload_bytes=sum(sizes.get(i,0) for i in visible-{2600}),resident_disks=resident,resident_payload_bytes=301082856,visible_missing_disks=sorted(visible-set(resident)-{2600}),resident_not_visible=sorted(set(resident)-visible),records=records,scope='Original raw visibility polygons/lists and original placement metadata for all947scenery ownership pairs. Source payload totals reuse full-world static decode counts, not Vulkan allocation or total process RSS. GPU snapshot is existing after-final/features capture. No production changes.')
(out/'industrial-residency-audit.json').write_text(json.dumps(result,indent=2),encoding='utf-8')
print(json.dumps({k:v for k,v in result.items() if k!='records'},indent=2))
print('RESIDENT OR VISIBLE DETAIL')
for r in records:
 if r['resident'] or r['visible']:print(r)
