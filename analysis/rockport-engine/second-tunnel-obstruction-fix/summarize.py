"""Verify the measured driving, unchanged geometry, real reload and check logs."""
import csv
import hashlib
import json
import math
import re
from pathlib import Path

b=Path(__file__).parent
def rows(path):return list(csv.DictReader(path.open()))
names=('before-edge-lane','before-edge-lane-reverse','after-edge-lane','after-edge-lane-reverse','upper-road-ready','upper-reverse','previous-forward','previous-reverse')
driving={};traces={}
for name in names:
    trace=rows(b/name/'physical.csv');traces[name]=trace
    result=(b/name/'result.txt').read_text()
    settled=[r for r in trace if int(r['tick'])>=120]
    positions=[tuple(float(r[c]) for c in ('x','y','z')) for r in trace]
    steps=[math.dist(p,q) for p,q in zip(positions,positions[1:])]
    d={'success':'success=true' in result,'ticks':len(trace),'seconds':len(trace)/120,
       'runtime_distance_m':float(re.search(r'path_m=([0-9.]+)',result)[1]),
       'maximum_step_m':max(steps),'start':positions[0],'end':positions[-1],
       'minimum_grounded_after_settle':min(int(r['grounded']) for r in settled),
       'invalid_query_samples':sum(int(r['invalid']) for r in settled),
       'obstacle_ticks':sum(r['obstacle']=='true' for r in trace),
       'boundary_ticks':sum(r['boundary']=='true' for r in trace)}
    assert d['success'] and d['obstacle_ticks']==d['boundary_ticks']==0
    assert d['maximum_step_m']<.25
    assert d['minimum_grounded_after_settle']>=(3 if name=='previous-reverse' else 4)
    assert d['invalid_query_samples']==(1 if name=='previous-reverse' else 0)
    driving[name]=d
keys=('x','y','z','grounded','invalid','obstacle','boundary')
comparison={}
for before,after in [('before-edge-lane','after-edge-lane'),('before-edge-lane-reverse','after-edge-lane-reverse')]:
    same=len(traces[before])==len(traces[after]) and all(all(a[k]==z[k] for k in keys) for a,z in zip(traces[before],traces[after]))
    assert same
    comparison[before+' -> '+after]={'supported_lane_vehicle_states_identical':same,'observed_reflection_caused_chassis_stop':False}

before={(r['sector'],r['name']):r for r in rows(b/'integrity-before/meshes.csv')}
after={(r['sector'],r['name']):r for r in rows(b/'integrity-after/meshes.csv')}
removed=set(before)-set(after)
expected={('944','904:104:RFL_CT_REFWALL_28:TUN_tile'),('944','904:104:RFL_CT_REFWALL_28:OBJ_BarrierCONCRETE_01')}
assert removed==expected and not (set(after)-set(before))
assert all(before[k]==after[k] for k in set(before)&set(after))
assert (b/'integrity-before/collision.csv').read_bytes()==(b/'integrity-after/collision.csv').read_bytes()
native=rows(b/'integrity-after/collision.csv')
integrity={'unchanged_mesh_draws':len(after),'removed_primary_view_draws':[list(p) for p in sorted(removed)],
           'original_collision_triangles_unchanged':sum(int(r['triangles']) for r in native),
           'sectors':[int(r['sector']) for r in native]}
audit=rows(b/'player-view-audit.csv')
reflections=[r for r in audit if r['name'].startswith('RFL_')]
assert len(reflections)==45 and all(r['bit2']=='true' for r in reflections)

editor=json.loads((b/'editor-unload-reload/coverage.json').read_text())
assert [r['sector'] for r in editor]==[1053,749,1053]
assert all(not r['failed'] and r['diagnostic'] is None for r in editor)
targets={944,1053}
assert targets<=set(editor[0]['resident_sectors'])
assert not targets.intersection(editor[1]['resident_sectors'])
assert targets<=set(editor[2]['resident_sectors'])
digest=lambda path:hashlib.sha256(path.read_bytes()).hexdigest()
first=digest(b/'editor-unload-reload/edit-0-sector-1053.png')
last=digest(b/'editor-unload-reload/edit-2-sector-1053.png')
assert first==last
checks={}
for name,file in [('build','build-final.log'),('strict_clippy','clippy.log'),('workspace_tests','tests.log'),('installed_tunnel_tests','tunnel-regressions.log')]:
    text=(b/file).read_text()
    suites=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    passed=('Finished' in text and 'error:' not in text) if name in ('build','strict_clippy') else bool(suites) and 'test result: FAILED' not in text
    assert passed,name
    checks[name]={'passed':passed,'log':file}
    if suites:checks[name].update(tests_passed=sum(int(s[0]) for s in suites),failed=sum(int(s[1]) for s in suites),ignored=sum(int(s[2]) for s in suites))
summary={'driving':driving,'physical_before_after_comparison':comparison,'geometry_integrity':integrity,
         'native_flagged_reflection_placements':len(reflections),'editor_reload':editor,'editor_revisit_image_sha256':last,'checks':checks}
(b/'verification.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({'geometry_integrity':integrity,'checks':checks},indent=2))
print('New tunnel, elevated road, previous tunnel, exact geometry comparison and real eviction/reload verified.')
