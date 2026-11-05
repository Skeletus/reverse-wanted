"""Summarize recorded host traces; process success is not physical acceptance."""
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
rows = []
for path in sorted(root.glob('*/summary.json')):
    summary = json.loads(path.read_text())
    trace = json.loads(path.with_name('telemetry.json').read_text())
    wall = [(r['tick'], c) for r in trace for c in r['static_contacts']
            if c['normal_impulse'] > 0 and abs(c['normal'][1]) < .5]
    first_wall = wall[0][0] if wall else None
    first_static = next((r['tick'] for r in trace
                         if any(c['normal_impulse'] > 0 for c in r['static_contacts'])), None)
    before_static = [r for r in trace if first_static is None or r['tick'] < first_static]
    before_wall = [r for r in trace if first_wall is None or r['tick'] < first_wall]
    source = [h for r in trace for h in r['impacts'] if h['id'] == summary['registration']]
    rows.append({
        **summary,
        'scenario': path.parent.name,
        'trace': str(path.with_name('telemetry.json').relative_to(root)),
        'first_static_wall_tick': first_wall,
        'first_static_body_contact_tick': first_static,
        'peak_yaw_before_any_static_body_contact': max((abs(r['angular_velocity'][1]) for r in before_static), default=0),
        'static_wall_resources': sorted(set((c['sector'], c['resource'], c['material']) for _, c in wall)),
        'peak_yaw_before_static_wall': max((abs(r['angular_velocity'][1]) for r in before_wall), default=0),
        'peak_yaw_first_10_ticks': max(abs(r['angular_velocity'][1]) for r in trace[:10]),
        'native_source_release_events': sum(h['released'] for h in source),
        'qualifying_scenario_pass': (summary['first_release_tick'] is not None
                                    and sum(h['released'] for h in source) == 1
                                    and summary['fragment_loads'] == 6
                                    and summary['source_hidden']
                                    and summary['static_triangle_count_before'] == summary['static_triangle_count_after']),
        'nonqualifying_contact_observed': bool(source) and not any(h['released'] for h in source),
        'low_speed_no_contact_is_not_gate_validation': summary['speed_kmh'] <= .36 and not source,
    })
result = {'scope': 'Recorded host original-world physics; no matched original-game parity. Later wall response is separated from initial impact.',
          'completed_summaries': len(rows), 'cases': rows}
(root / 'aggregate.json').write_text(json.dumps(result, indent=2) + '\n')
print(json.dumps({'cases': len(rows), 'qualifying_pass': sum(r['qualifying_scenario_pass'] for r in rows),
                  'nonqualifying_contact': sum(r['nonqualifying_contact_observed'] for r in rows),
                  'low_no_contact': sum(r['low_speed_no_contact_is_not_gate_validation'] for r in rows)}))
