"""Summarize independent geometry evidence; thresholds are diagnostics, not fixes."""
import csv, json
from collections import Counter,defaultdict
from pathlib import Path
out=Path(__file__).resolve().parent
def read(name):
    with (out/name).open() as f:return list(csv.DictReader(f,delimiter='\t'))
def write(name,rows):
    if not rows:return
    with (out/name).open('w',newline='') as f:
        w=csv.DictWriter(f,fieldnames=list(rows[0]),delimiter='\t');w.writeheader();w.writerows(rows)
p=read('placement-bounds.tsv')
terrain=[r for r in p if r['solid'].startswith('TRN_')]
bad=sorted([r for r in terrain if float(r['outside_authored_bounds'])>.25],key=lambda r:-float(r['outside_authored_bounds']))
write('terrain-bounds-outliers.tsv',bad)
secondary=[r for r in p if not r['solid'].startswith('TRN_') and float(r['outside_authored_bounds'])>.25]
for r in secondary:
    r['identity_zero_transform']=str(r['matrix']=='[8192, 0, 0, 0, 8192, 0, 0, 0, 8192]' and r['translation']=='[0.0, 0.0, 0.0]')
    r['bounds_center_displacement']=str(sum(((float(r['actual_min_'+axis])+float(r['actual_max_'+axis])-float(r['auth_min_'+axis])-float(r['auth_max_'+axis]))/2)**2 for axis in ['x','y','z'])**.5)
secondary.sort(key=lambda r:-float(r['outside_authored_bounds']))
write('secondary-bounds-outliers.tsv',secondary)
(out/'secondary-bounds-summary.json').write_text(json.dumps(dict(count=len(secondary),
    flags=Counter(r['flags'] for r in secondary),prefixes=Counter(r['solid'].split('_')[0] for r in secondary),
    identity_zero=Counter(r['identity_zero_transform'] for r in secondary)),indent=2)+'\n')
pan=read('pan-road-intersections.tsv')
pan.sort(key=lambda r:-float(r['delta_z']))
write('pan-road-highest.tsv',pan[:100])
res=read('collision-visual-residuals.tsv')
matched=[r for r in res if r['abs_residual']]
by_material=defaultdict(Counter)
for r in res:
    c=by_material[r['material']];c['samples']+=1
    if not r['abs_residual']:c['no_named_road_at_xy']+=1;continue
    d=float(r['abs_residual']);c['within_025' if d<=.25 else 'within_1' if d<=1 else 'over_1']+=1
write('collision-visual-largest-residuals.tsv',sorted(matched,key=lambda r:-float(r['abs_residual']))[:100])
summary=dict(placement_count=len(p),terrain_placements=len(terrain),terrain_outside_authored_aabb_025=len(bad),terrain_outside_authored_aabb_2=sum(float(r['outside_authored_bounds'])>2 for r in terrain),
    bounds_outliers_by_solid=Counter(r['solid'] for r in bad),
    pan_above_road_triangle_centroids=len(pan),pan_above_road_by_section=Counter(r['pan_section'] for r in pan),
    collision_samples=len(res),collision_matched_named_road=len(matched),collision_by_material=by_material,
    limitation='Static geometry comparisons are not native runtime rendering parity. PAN above a road establishes overlapping stored surfaces; native LOD/visibility activation still requires executable evidence. Collision samples include non-road surfaces, and nearest-height matching does not establish wheel contact priority.')
(out/'geometry-summary.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
