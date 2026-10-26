"""Build exact original-geometry feature checkpoints; no source geometry edits."""
exec(open('analysis/m6.1.5/map-fidelity/select-feature-checkpoints.py',encoding='utf-8-sig').read().split('queries=')[0])
candidates=json.loads((p/'feature-candidates.json').read_text(encoding='utf-8'))
checks=[]
for label in ['college-tunnel','industrial-elevated']:
 r=next(r for r in candidates if r['label']==label);checks.append((label,r['sector'],r['viewer_road_point'],r['yaw']))
bridge=next(t for t in c if t['section']=='1876' and t['triangle']=='656')
checks.insert(1,('lighthouse-bridge-deck',1876,bridge['center'],4.974188368183839))
x,z=1967.1666666666667,597.4166666666666
layers=sorted(hits(cg,x,z),key=lambda v:v[0])
checks.extend([('southwest-upper-road',548,[x,layers[-1][0],z],2.705260340591211),('southwest-lower-road',548,[x,layers[0][0],z],.3490658503988659)])
def meta(t):
 return {k:t[k] for k in t if k not in ['v','up','center','den']}|{'vertices_viewer':t['v']}
records=[]
for label,sector,q,yaw in checks:
 length,hs=corridor(q,yaw);assert length==25
 ch=hits(cg,q[0],q[2]);vh=hits(vg,q[0],q[2]);matches=[{'height':h,'delta_to_checkpoint_road':h-q[1],**meta(t)} for h,t in vh]
 support=min(ch,key=lambda ht:abs(ht[0]-q[1]));assert abs(support[0]-q[1])<.02
 records.append(dict(label=label,requested_sector=sector,viewer_road_point=q,viewer_spawn=[q[0],q[1]+1,q[2]],yaw_radians=yaw,collision_support={'height':support[0],**meta(support[1])},all_original_collision_layers=[{'height':h,**meta(t)} for h,t in ch],all_selected_visual_layers=matches,static_corridor={'forward_m':length,'width_m':4.8,'height_range': [min(hs),max(hs)],'sample_offsets_lateral':[-2.4,-1.2,0,1.2,2.4],'sample_offsets_longitudinal':list(range(-3,26,2))}))
placements=list(csv.DictReader(open(p/'placement-bounds.tsv',encoding='utf-8'),delimiter='\t'))
bridge_context=[r for r in placements if r['section']=='1876' and any(s in r['solid'] for s in ['DRAWBRIDGE','BRIDGESEAM'])]
result=dict(scope='Original decoded collision and indexed visual geometry; checkpoint selection is a static audit, not completed vehicle driving or screenshot parity.',coordinate_system='Viewer[x,height,z]; original visual[x,y,height] maps to[x,height,-y]. Spawn is exactly1m above original collision support.',method='Collision grid includes all decoded flag-8-clear support triangles. Horizontal ray barycentrics require finite non-degenerate triangles and up-normal magnitude>=0.65. Candidate support up-normal>=0.9. The sampled corridor requires original collision within4m of starting road height at every sample; this does not prove continuous interior coverage or obstacle clearance. Actual existing finite-contact/vehicle/GPU harness must validate.',feature_classification={'college-tunnel':'Named original tunnel road matches collision, with separately retained tunnel-shell ceiling above road at identical horizontal position.','lighthouse-bridge-deck':'Original road deck and collision lie between authored BRIDGESEAM bounds and DRAWBRIDGE support structures; classification uses structural geometry references, not a direction sign.','industrial-elevated':'Original road in section221 is4.775m above independently placed overpass shell261. Shell is not treated as the wheel-contact surface.','southwest-upper-road and southwest-lower-road':'Exact same horizontal point contains three original collision and visual roads at103.30,113.26,121.86m. Two clearance-supported starting heights are selected for driving. Middle road is retained in evidence but has insufficient straight5m-wide sampled corridor at that exact point, so it is not used as a driving start.'},bridge_structural_placements=bridge_context,checkpoints=records)
(p/'feature-evidence.json').write_text(json.dumps(result,indent=2),encoding='utf-8')
with open(p/'feature-checkpoints.tsv','w',encoding='utf-8',newline='') as f:
 f.write('# label sector viewer_x viewer_y viewer_z yaw_radians (tab separated)\n')
 for r in records:f.write('\t'.join(map(str,[r['label'],r['requested_sector'],*r['viewer_spawn'],r['yaw_radians']]))+'\n')
print((p/'feature-checkpoints.tsv').read_text(encoding='utf-8'))
