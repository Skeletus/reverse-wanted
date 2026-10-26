import csv,json
from pathlib import Path
base=Path('analysis/m6.1/completion')
s=Path('tools/analyze_m61_downhill.py').read_text().split('out=[];maxerr=0')[0].replace('original-after/original_downhill_candidate.csv','original-neighbors/original_downhill_resident_neighbors.csv')
exec(s)
sets={j:list(csv.DictReader((base/f'sector{j}-vertices.csv').open())) for j in [141,143,164]}
out=[]
for tick,r in enumerate(rows):
 if tick<120:continue
 m=mat(r);pos=[float(r[k]) for k in ('px','py','pz')]
 for i in range(4):
  if r[f'w{i}_query_valid']=='1':continue
  v=transform(local[i],m);p=[pos[j]+v[j]+(reference if j==1 else 0) for j in range(3)]
  candidates=[dict(sector=sec,triangle=int(t['triangle']),height=h,height_above_anchor=h-p[1]) for sec,ts in sets.items() for t in ts if int(t['flags'])&8==0 and (h:=height(t,p)) is not None]
  out.append(dict(tick=tick,time=float(r['time_s']),wheel=i,anchor=p,candidates=candidates))
post=rows[120:];summary=dict(contact_histogram=[sum(int(r['grounded_count'])==i for r in post) for i in range(5)],missing_queries=len(out),missing_with_any_candidate=sum(bool(r['candidates']) for r in out),boundary_ticks=sum(r['boundary']=='1' for r in post),collision_ticks=sum(r['collision']=='1' for r in post),first_collision=next((r['time_s'] for r in post if r['collision']=='1'),None),missing=out)
(base/'downhill-neighbor-query-audit.json').write_text(json.dumps(summary,indent=2));print({k:v for k,v in summary.items() if k!='missing'});print(out[0])
