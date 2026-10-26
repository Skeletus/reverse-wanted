"""Read-only closure checks between streamed vertices and scenery world bounds."""
import argparse,json,mmap,struct
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('game_root',type=Path);p.add_argument('output',type=Path);a=p.parse_args()
r=Path(__file__).resolve().parents[1]/'analysis/m2'
g=json.loads((r/'mesh-global2400.json').read_text());s=json.loads((r/'mesh-sector141.json').read_text());scene=json.loads((r/'sector141.json').read_text())
solids={x['key']:x for p in g['packages']+s['packages'] for x in p['solids']}
f=(a.game_root/'TRACKS/STREAML2RA.BUN').open('rb');b=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ)
rows=[]
for scenery in scene['scenery']:
 for placement in scenery['placements']:
  model=scenery['models'][placement['model_index']];solid=solids[model['keys'][0]]
  types=[]
  for m in solid['materials']:
   if not types or types[-1]!=m['format']:types.append(m['format'])
  assert len(types)==len(solid['vertices'])
  vertices=[]
  for v,ty in zip(solid['vertices'],types):
   stride=60 if ty in (1,3) else 36
   vertices.extend(struct.unpack_from('<3f',b,q) for q in range(v['offset'],v['offset']+v['bytes'],stride))
  errors=[];bounds=[]
  for transpose in (False,True):
   m=placement['matrix_i16'];t=placement['translation'];vv=[[t[c]+sum(v[k]*m[(c*3+k) if transpose else (k*3+c)]/8192 for k in range(3)) for c in range(3)]for v in vertices]
   bound=[min(v[c] for v in vv) for c in range(3)]+[max(v[c] for v in vv) for c in range(3)]
   bounds.append(bound);errors.append(max(abs(x-y) for x,y in zip(bound,placement['bounds'])))
  rows.append(dict(placement_offset=placement['offset'],solid=solid['name'],key=solid['key'],vertex_bounds_row_matrix=bounds[0],stored_bounds=placement['bounds'],row_max_error=errors[0],transposed_max_error=errors[1]))
a.output.write_text(json.dumps({'checks':rows,'maximum_row_error':max(x['row_max_error'] for x in rows),'maximum_transposed_error':max(x['transposed_max_error'] for x in rows)},indent=2));print(len(rows),'placements, maximum row-matrix error',max(x['row_max_error'] for x in rows))
