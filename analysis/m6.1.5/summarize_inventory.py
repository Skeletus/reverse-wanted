"""Summarize the original-asset parser output; no manually invented district map."""
import csv, hashlib, json
from collections import Counter, defaultdict
from pathlib import Path

OUT = Path(__file__).resolve().parent
ROOT = Path(r'D:\NFS MW\Need for Speed Most Wanted 2005')
def rows(name):
    with (OUT/name).open() as f:
        return list(csv.DictReader(f, delimiter='\t'))
def digest(path):
    h = hashlib.sha256()
    with path.open('rb') as f:
        while data := f.read(1024*1024):
            h.update(data)
    return h.hexdigest()

sectors = rows('sector-inventory.tsv')
placements = rows('placement-inventory.tsv')
failures = rows('decode-failures.tsv')
integer_fields = ['section','offset','bytes','scenes','placements','solids','vertices','visual_triangles','collision_triangles','convex_records']
for s in sectors:
    for k in integer_fields:
        s[k] = int(s[k])
    s['material_keys'] = s['material_keys'].split(',') if s['material_keys'] else []
    s['authoring_groups'] = s['authoring_groups'].split(',') if s['authoring_groups'] else []
    s['parser_failures'] = [x for x in failures if int(x['section'])==s['section']]
    ps = [x for x in placements if int(x['section'])==s['section']]
    s['scene_ids'] = sorted({int(x['scene']) for x in ps})
    s['bounds_original_xyz'] = ([min(float(x[k]) for x in ps) for k in ['min_x','min_y','min_z']] + [max(float(x[k]) for x in ps) for k in ['max_x','max_y','max_z']]) if ps else None
sources = [dict(path=str(p.relative_to(ROOT)), bytes=p.stat().st_size, sha256=digest(p)) for p in sorted((ROOT/'TRACKS').rglob('*')) if p.is_file()]
summary = dict(directory_entries=len(sectors), unique_ids=len({s['section'] for s in sectors}),
    scenery_sections=sum(s['scenes']>0 for s in sectors), collision_sections=sum(s['collision_triangles']>0 for s in sectors),
    solid_sections=sum(s['solids']>0 for s in sectors),
    totals={k:sum(s[k] for s in sectors) for k in integer_fields[2:]},
    material_keys=sorted({k for s in sectors for k in s['material_keys']}),
    terrain_authoring_groups=dict(Counter(g for s in sectors for g in s['authoring_groups'])),
    parser_failures=failures)
(OUT/'rockport-inventory.json').write_text(json.dumps(dict(sources=sources,summary=summary,sectors=sectors),indent=2)+'\n')
features = {}
for token in ['Camden','Rockport','Tunnel','Bridge','College','Highway','FWY']:
    observed = defaultdict(set)
    for r in placements:
        if token.lower() in r['name'].lower():
            observed[int(r['section'])].add(r['name'])
    features[token] = {str(k): sorted(v) for k,v in sorted(observed.items())}
(OUT/'authored-feature-candidates.json').write_text(json.dumps(dict(
    limitation='Authored model-name occurrences are scenario candidates, not district labels or proof of drivable road geometry. Direction signs can name distant destinations.',
    features=features), indent=2)+'\n')
print(json.dumps(summary,indent=2))
