"""Verify finite traversal evidence and summarize the retained check logs."""
import csv
import hashlib
import json
import math
import re
from pathlib import Path

base = Path(__file__).parent
results = {}
for name in ('before-lane','before-lane-reverse','after-lane','after-lane-reverse'):
    rows = list(csv.DictReader((base/name/'physical.csv').open()))
    settled = [r for r in rows if int(r['tick']) >= 120]
    positions = [tuple(float(r[c]) for c in ('x','y','z')) for r in rows]
    distances = [math.dist(a,b) for a,b in zip(positions,positions[1:])]
    result = {
        'success': 'success=true' in (base/name/'result.txt').read_text(),
        'ticks': len(rows), 'seconds': len(rows)/120,
        'start':positions[0], 'end':positions[-1],
        'path_m_from_csv':sum(distances), 'maximum_step_m':max(distances),
        'obstacle_ticks':sum(r['obstacle']=='true' for r in rows),
        'boundary_ticks':sum(r['boundary']=='true' for r in rows),
        'min_grounded_after_settle':min(int(r['grounded']) for r in settled),
        'invalid_query_samples_after_settle':sum(int(r['invalid']) for r in settled),
        'invalid_rows':[r for r in settled if int(r['invalid'])],
    }
    if name.startswith('after-'):
        assert result['success']
        assert result['obstacle_ticks']==result['boundary_ticks']==0
        assert result['min_grounded_after_settle']>=3
        assert result['maximum_step_m']<0.25, 'unexpected discontinuity'
        assert min(p[0] for p in positions)<1253 and max(p[0] for p in positions)>1857
    results[name]=result
assert results['before-lane-reverse']['invalid_rows']==results['after-lane-reverse']['invalid_rows']

editor=json.loads((base/'editor-reload/coverage.json').read_text())
assert [r['sector'] for r in editor]==[749,141,749]
assert all(not r['failed'] and r['diagnostic'] is None for r in editor)
digest=lambda f:hashlib.sha256(f.read_bytes()).hexdigest()
assert digest(base/'editor-reload/edit-0-sector-749.png')==digest(base/'editor-reload/edit-2-sector-749.png')
checks={}
for name,file in [('build','build-final.log'),('clippy','clippy-final.log'),('workspace_tests','tests-final.log'),('installed_tunnel_regression','tunnel-regression-final.log')]:
    text=(base/file).read_text()
    suites=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed; (\d+) ignored;',text)
    checks[name]={'log':file,'successful':('Finished' in text if name in ('build','clippy') else bool(suites) and 'test result: FAILED' not in text)}
    if suites:
        checks[name].update(passed=sum(int(s[0]) for s in suites),failed=sum(int(s[1]) for s in suites),ignored=sum(int(s[2]) for s in suites))
    assert checks[name]['successful'], name
walls={}
for name in ('inward','outward'):
    rows=list(csv.DictReader((base/'after-wall-control'/f'{name}-physical.csv').open()))
    walls[name]={'obstacle_ticks':sum(r['obstacle']=='true' for r in rows),'final_grounded':int(rows[-1]['grounded']),'invalid_samples':sum(int(r['invalid_queries']) for r in rows)}
    assert walls[name]['obstacle_ticks']>0 and walls[name]['final_grounded']==4
summary={'route':results,'checks':checks,'wall_controls':walls,'editor_reload':editor,'editor_revisit_image_sha256':digest(base/'editor-reload/edit-2-sector-749.png')}
(base/'verification.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(checks,indent=2))
print('Both continuous traversals, wall controls and exact-coordinate editor unload/revisit verified.')
