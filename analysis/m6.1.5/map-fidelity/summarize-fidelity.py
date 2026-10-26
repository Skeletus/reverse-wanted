"""Aggregate retained evidence; does not rerun or replace original observations."""
from pathlib import Path
import csv
import hashlib
import json
import re
import statistics
from collections import Counter

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[2]

def rows(path, delimiter=','):
    with path.open(encoding='utf-8-sig') as f:
        return list(csv.DictReader(f, delimiter=delimiter))

def write_json(name, value):
    (HERE / name).write_text(json.dumps(value, indent=2) + '\n', encoding='utf-8')

latest_audit = HERE / 'after-priority42/full-world'
audit = latest_audit if (latest_audit / 'RESULTS.txt').exists() else HERE / 'full-world'
visual = rows(audit / 'visual-decode-all-sectors.csv')
ground = rows(audit / 'ground-build-all-sectors.csv')
ground_by_id = {int(r['sector']): r for r in ground}
bounds = {int(r['section']): r for r in rows(HERE / 'sector-bounds-summary.tsv', '\t')}
coverage = json.loads((HERE / 'native/coverage-results.json').read_text(encoding='utf-8'))
unlisted = {r['disk'] for r in coverage['unreachable_disks']}
limits = rows(audit / 'instance-exclusions-and-material-limitations.tsv', '\t')
material_sectors = Counter(int(r['disk_sector']) for r in limits if 'unresolved primary' in r['diagnostic'])
exclusion_counts = Counter()
for r in limits:
    line = r['diagnostic']
    if line.startswith('race barrier omitted'):
        match = re.search(r'name=(\S+)', line)
        exclusion_counts[match.group(1) if match else 'unknown'] += 1
status = []
for r in visual:
    sid = int(r['sector'])
    g = ground_by_id[sid]
    b = bounds[sid]
    status.append(dict(
        sector=sid, visual_decode=r['status'], ground_build=g['status'],
        indexed_visual_triangles=int(r['indices']) // 3,
        original_collision_triangles=int(g['original_triangles']),
        unsupported_convex_records=int(g['convex_records']),
        original_ground_probes=int(g['probes']),
        missing_contacts=int(g['missing_contacts']),
        height_mismatches=int(g['height_mismatches']),
        material_overlap_mismatches=int(g['material_overlap_mismatches']),
        secondary_and_other_bounds_outliers=int(b['outside_025']),
        unresolved_visual_materials=material_sectors[sid],
        authored_visibility='not_listed_panorama' if sid in unlisted else 'listed',
        scope='static_original_assets; not exhaustive driving or original-game screenshot parity',
    ))
status.sort(key=lambda r: r['sector'])
with (HERE / 'sector-validation-status.csv').open('w', newline='', encoding='utf-8') as f:
    writer = csv.DictWriter(f, fieldnames=list(status[0]))
    writer.writeheader()
    writer.writerows(status)

sweeps = rows(audit / 'streaming-teleport-revisit.csv')
returns = [r for r in sweeps if r['waypoint_sector'] == '141']
memory = [int(r['process_working_set_bytes']) for r in sweeps if r['process_working_set_bytes']]
resource = dict(
    source=str(audit.relative_to(HERE)),
    checkpoints=len(sweeps), settled=sum(r['settled']=='true' for r in sweeps),
    max_resident=max(int(r['resident_sectors']) for r in sweeps),
    max_visual_source_bytes=max(int(r['visual_source_bytes']) for r in sweeps),
    median_settle_ms=statistics.median(int(r['wall_ms']) for r in sweeps),
    max_settle_ms=max(int(r['wall_ms']) for r in sweeps),
    process_working_set_min=min(memory), process_working_set_max=max(memory),
    final_loads=int(sweeps[-1]['loads']), final_unloads=int(sweeps[-1]['unloads']),
    return141=returns,
    scope='Headless CPU-prepared publication. Working set includes process memory; source bytes are not GPU allocations. Two sweeps do not prove unbounded-duration leak freedom.',
)
write_json('resource-summary.json', resource)

gpu = []
for p in sorted(p for stage in ('after-final', 'after-priority', 'after-priority42')
                for p in (HERE / stage).rglob('*-streaming.txt')):
    text = p.read_text(encoding='utf-8')
    def value(pattern):
        m = re.search(pattern, text)
        return int(m.group(1)) if m else None
    gpu.append(dict(
        capture=str(p.relative_to(HERE)),
        resident=value(r'Resident streamed sectors: (\d+)'),
        gpu_payload_bytes=value(r'Streamed GPU payload bytes.*: (\d+)'),
        pending=value(r'Pending upload sectors: (\d+)'),
        has_visibility_report=p.with_name(p.name.replace('-streaming.txt','-visibility.txt')).exists(),
    ))
write_json('gpu-final-summary.json', dict(captures=gpu, scope='Actual streamed renderer payload accounting, excludes driver allocations. Initial pose changes are diagnostic; captures are not continuous driving.'))

test_log = HERE / 'regression-priority42.log'
if not test_log.exists():
    test_log = HERE / 'regression-final.log'
log = test_log.read_text(encoding='utf-8')
tests = re.findall(r'test result: (\w+)\. (\d+) passed; (\d+) failed; (\d+) ignored', log)
test_summary = dict(passed=sum(int(t[1]) for t in tests), failed=sum(int(t[2]) for t in tests), ignored=sum(int(t[3]) for t in tests))
baseline = json.loads((HERE / 'source-before-sha256.json').read_text(encoding='utf-8'))
preserved, changed = [], []
for file, digest in baseline.items():
    p = ROOT / file
    current = hashlib.sha256(p.read_bytes()).hexdigest() if p.exists() else None
    (preserved if current == digest else changed).append(file)
write_json('source-preservation.json', dict(changed=changed, unchanged=preserved,
    scope='Compares against saved fidelity-session source baseline. Newly added files are absent from that baseline; baseline main/diagnostic harness already contained initial capture tooling.'))
summary = dict(
    audit_source=str(audit.relative_to(HERE)), regression_source=test_log.name,
    audited_spatial_sectors=len(status), visual_errors=sum(r['visual_decode']!='ok' for r in status),
    ground_build_errors=sum(r['ground_build']!='ok' for r in status),
    original_ground_probes=sum(r['original_ground_probes'] for r in status),
    missing_contacts=sum(r['missing_contacts'] for r in status),
    height_mismatches=sum(r['height_mismatches'] for r in status),
    material_overlap_mismatches=sum(r['material_overlap_mismatches'] for r in status),
    listed_spatial_packages=sum(r['authored_visibility']=='listed' for r in status),
    unlisted_panorama_packages=sorted(unlisted),
    excluded_event_barrier_instances=exclusion_counts,
    unresolved_material_sectors=dict(sorted(material_sectors.items())),
    regression=test_summary,
    limits=['Original sky section2600 remains outside605 runtime registry.', 'Parser/audit success does not establish full-map visual parity or driveability.', 'Materials and secondary bounds anomalies remain documented separately.'],
)
write_json('VALIDATION-SUMMARY.json', summary)
print(json.dumps(summary, indent=2))
