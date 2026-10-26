"""Reconcile existing decoded placement evidence into a bounded Rosewood manifest.

This performs no new proprietary format interpretation and extracts no assets.
District membership is an explicitly inferred reconstruction policy, not a
recovered original-game district table. See analysis/m4/region-findings.md.
"""
import argparse
from collections import defaultdict
import hashlib
import json
from pathlib import Path


def union(rows):
    return [min(r['bounds'][i] for r in rows) for i in range(3)] + [
        max(r['bounds'][i] for r in rows) for i in range(3, 6)]


def build(placements_path, directory_path):
    source = placements_path.read_bytes()
    placements = json.loads(source)
    directory = json.loads(directory_path.read_bytes())
    entries = {e['section_id']: e for e in directory['directory']}
    by_section = defaultdict(list)
    for r in placements:
        by_section[r['section']].append(r)
    records = []
    for section, rows in sorted(by_section.items()):
        ct = [r for r in rows if r['name'].startswith('TRN_CT_')]
        if not ct:
            continue
        roads = [r for r in ct if r['name'].startswith('TRN_CT_Road')]
        other = [r for r in rows if r['name'].startswith(('TRN_TC_', 'TRN_CP_'))]
        included = not other or bool(roads)
        policy = 'core' if not other else ('boundary' if roads else 'excluded_adjacent_props_only')
        entry = entries[section]
        bounds = union(rows)
        records.append(dict(section_id=section, included=included, policy=policy,
            confidence='inferred-district; observed-placement-bounds',
            bounds_original_xyz=bounds,
            bounds_viewer_xyz=[bounds[0], bounds[2], -bounds[4], bounds[3], bounds[5], -bounds[1]],
            ct_bounds_original_xyz=union(ct),
            ct_road_bounds_original_xyz=union(roads) if roads else None,
            ct_road_placements=len(roads), ct_placements=len(ct),
            ct_model_names=sorted({r['name'] for r in ct}),
            adjacent_model_names=sorted({r['name'] for r in other}),
            stream_offset=entry['stream_offset'], stream_bytes=entry['stream_bytes']))
    included_ids = [r['section_id'] for r in records if r['included']]
    included_roads = [r for r in placements if r['section'] in included_ids and r['name'].startswith('TRN_CT_Road')]
    road_records = [r for r in records if r['included'] and r['ct_road_placements']]
    edges = []
    for i, a in enumerate(road_records):
        aa = a['ct_road_bounds_original_xyz']
        for b in road_records[i+1:]:
            bb = b['ct_road_bounds_original_xyz']
            gap2 = sum(max(aa[k]-bb[k+3], bb[k]-aa[k+3], 0)**2 for k in range(2))
            if gap2 <= 30**2:
                edges.append([a['section_id'], b['section_id']])
    graph = defaultdict(set)
    for a, b in edges:
        graph[a].add(b)
        graph[b].add(a)
    remaining = {r['section_id'] for r in road_records}
    components = []
    while remaining:
        stack = [min(remaining)]
        found = set(stack)
        remaining -= found
        while stack:
            adjacent = graph[stack.pop()] & remaining
            found |= adjacent
            remaining -= adjacent
            stack.extend(adjacent)
        components.append(sorted(found))
    landmarks = [r for r in placements if r['section'] in included_ids and
                 r['name'].startswith(('XS_RW_RosewoodCollege', 'XS_RW_HighlanderStadium', 'XS_RW_StadiumInterchang'))]
    return dict(region='Rosewood', membership_status='inferred; not original district table',
        sources={'placements': str(placements_path), 'placements_sha256': hashlib.sha256(source).hexdigest(),
            'directory': str(directory_path), 'track_sha256': directory['track_sha256'],
            'stream_sha256': directory['stream_sha256']},
        coordinate_conversion='original [x,y,z] -> viewer [x,z,-y]',
        spawn_viewer=[373.0, 168.0, -2468.0], spawn_yaw=0.54, spawn_section=141,
        included_ids=included_ids,
        excluded_ids=[r['section_id'] for r in records if not r['included']],
        ct_road_bounds_original_xyz=union(included_roads),
        road_aabb_proximity={'max_xy_gap': 30, 'edges': edges, 'components': components,
            'limitation': 'Spatial consistency only: overlapping envelopes do not establish triangle continuity or driveability.'},
        landmarks=landmarks, sectors=records)


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument('--placements', type=Path, default=Path('analysis/m2/location-context.json'))
    p.add_argument('--directory', type=Path, default=Path('analysis/m2/sector141.json'))
    p.add_argument('--output', type=Path, default=Path('analysis/m4'))
    args = p.parse_args()
    data = build(args.placements, args.directory)
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output/'rosewood-region.json').write_text(json.dumps(data, indent=2)+'\n', encoding='utf-8')
    lines = ['# section_id\tmin_x\tmin_y\tmin_z\tmax_x\tmax_y\tmax_z\tpolicy; viewer coordinates']
    for r in data['sectors']:
        if r['included']:
            lines.append('\t'.join([str(r['section_id'])] + [format(v, '.9g') for v in r['bounds_viewer_xyz']] + [r['policy']]))
    (args.output/'rosewood-sectors.tsv').write_text('\n'.join(lines)+'\n', encoding='utf-8')
    print(json.dumps({'included': len(data['included_ids']), 'excluded': data['excluded_ids'],
        'ct_road_bounds_original_xyz': data['ct_road_bounds_original_xyz']}))


if __name__ == '__main__':
    main()
