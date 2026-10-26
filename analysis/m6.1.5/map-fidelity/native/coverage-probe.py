"""Independent native visibility coverage; original assets read-only."""
import sys,json,struct,mmap,csv,math
from pathlib import Path
ROOT=Path(__file__).resolve().parents[4]
sys.path.insert(0,str(ROOT/'tools'))
from probe_m2_sectors import chunks
OUT=Path(__file__).parent
meta=json.loads((OUT/'visibility-metadata.json').read_text())
polys={p['id']:p for p in meta['polygons']}
lists=meta['lists']
for r in lists:r['polygon']=polys[r['polygon_id']]
def contains(p,xy):
 x,y=xy
 if any(xy[i]<p['bounds_min'][i] or xy[i]>p['bounds_max'][i] for i in range(2)):return False
 inside=False
 pts=p['points']
 for a,b in zip(pts,pts[1:]+pts[:1]):
  if (a[1]>y)!=(b[1]>y) and x<a[0]+(y-a[1])*(b[0]-a[0])/(b[1]-a[1]):inside=not inside
 return inside
def distance(p,xy):
 best=1e20
 pts=p['points']
 for a,b in zip(pts,pts[1:]+pts[:1]):
  d=[b[i]-a[i] for i in range(2)];v=[xy[i]-a[i] for i in range(2)]
  n=sum(z*z for z in d);t=max(0,min(1,sum(v[i]*d[i] for i in range(2))/n)) if n else 0
  best=min(best,math.hypot(*(v[i]-t*d[i] for i in range(2))))
 return best
game=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\TRACKS')
d=(game/'L2RA.BUN').read_bytes();p,_,size=next(c for c in chunks(d) if c[1]==0x34110)
disks={};owners={}
with (game/'STREAML2RA.BUN').open('rb') as f,mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ) as world:
 for row in range(p+8,p+8+size,92):
  w=struct.unpack_from('<23I',d,row);disk=w[2]&65535;start,length=w[5:7];scenes=[]
  for sp,ident,sz in chunks(world,start,start+length):
   if ident!=0x80034100:continue
   sid=None;placements=0;names=[]
   for q,ci,cs in chunks(world,sp+8,sp+8+sz):
    if ci==0x34101:sid=struct.unpack_from('<I',world,((q+8+15)&~15)+12)[0]
    if ci==0x34103:placements=(q+8+cs-((q+8+15)&~15))//64
    if ci==0x34102:names=[world[z:z+24].split(b'\0')[0].decode('ascii') for z in range(q+8,q+8+cs,72)]
   assert sid is not None
   scenes.append(dict(scene_id=sid,placements=placements,offset=sp,model_names=names))
   owners.setdefault(sid,[]).append(disk)
  disks[disk]=dict(offset=start,bytes=length,scenes=scenes)
visible={i for r in lists for i in r['visible_ids']}
global_scenes={i for i in owners if 2600<=i<2700}
reachable={disk for sid in visible|global_scenes for disk in owners.get(sid,[])}
registered={disk for disk,v in disks.items() if v['scenes']}
report=dict(directory_count=len(disks),registered_scenery_disks=len(registered),unique_scene_ids=len(owners),
 listed_scene_ids=len(visible),reachable_scenery_disks=len(reachable),
 unmapped_list_ids=sorted(visible-owners.keys()),unreachable_disks=[dict(disk=i,**disks[i]) for i in sorted(registered-reachable)],
 resource_only_disks=[dict(disk=i,**disks[i]) for i in sorted(disks.keys()-registered)],
 scene_owners=owners,sources={})
report['current_registered_count_excluding_sky2600']=len(registered-{2600})
report['current_reachable_count_excluding_sky2600']=len(reachable-{2600})
report['unmapped_with_resource_disk']=[i for i in sorted(visible-owners.keys()) if i in disks and not disks[i]['scenes']]
report['unmapped_without_directory_disk']=[i for i in sorted(visible-owners.keys()) if i not in disks]
paths=[ROOT/'analysis/m6.1.5/ground-candidates.tsv',*sorted((ROOT/'analysis/m6.1.5/visual-connectivity').glob('road-route*.tsv'))]
primary=[p for p in polys.values() if 1<=p['id']//100<=20 and 1<=p['id']%100<meta['config_first_u32']]
for path in paths:
 lines=path.read_text().splitlines();points=[]
 if path.name=='ground-candidates.tsv':
  for r in csv.DictReader(lines,delimiter='\t'):points.append((int(r['section']),[float(r[k]) for k in ['viewer_x','viewer_y','viewer_z']]))
 else:
  for l in lines:
   if not l.strip() or l.startswith('#'):continue
   v=l.split();points.append((int(v[3]),list(map(float,v[:3]))))
 issues=[];overlaps=[];missingown=[];fallbacks=[];covered=0;previous=None
 for index,(disk,pos) in enumerate(points):
  xy=[pos[0],-pos[2]];hits=[r for r in lists if contains(r['polygon'],xy)]
  selected=next((r for r in hits if r['polygon_id']==previous),hits[0] if hits else None)
  if not selected:
   nearest=min(primary,key=lambda p:(0 if contains(p,xy) else distance(p,xy),p['id']))
   dist=0 if contains(nearest,xy) else distance(nearest,xy)
   if dist<0.1:selected=next((r for r in lists if r['polygon_id']==nearest['id']),None)
   if selected:fallbacks.append(dict(index=index,disk=disk,position=pos,region=selected['polygon_id'],distance=dist))
  rec=dict(index=index,disk=disk,position=pos,regions=[r['polygon_id'] for r in hits])
  if len(hits)>1:overlaps.append(rec)
  if selected:
   covered+=1;previous=selected['polygon_id'];own={s['scene_id'] for s in disks[disk]['scenes']}
   if not own.intersection(selected['visible_ids']):missingown.append(dict(**rec,selected=previous,own_scenes=sorted(own)))
  else:issues.append(rec);previous=None
 report['sources'][path.name]=dict(points=len(points),covered=covered,uncovered=issues,overlap=overlaps,own_scene_unlisted=missingown,nearest_fallback=fallbacks)
(OUT/'coverage-results.json').write_text(json.dumps(report,indent=2)+'\n')
print({k:v for k,v in report.items() if isinstance(v,int)})
print('unmapped',report['unmapped_list_ids'],'unreachable',[x['disk'] for x in report['unreachable_disks']])
for k,v in report['sources'].items():print(k,{a:(len(b) if isinstance(b,list) else b) for a,b in v.items()})
