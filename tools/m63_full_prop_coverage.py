"""Reproducible, conservative original-resource/support join; installation is read-only.

Run with --refresh to rerun the scenery, collision and attribute decoders. Coverage
is evidence accounting, never a claim that every scenery mesh is an ordinary prop.
Unknown values deliberately remain null rather than false or 'static'.
"""
import argparse
import collections
import csv
import hashlib
import json
import math
from pathlib import Path
import re
import struct
import subprocess
import sys
import tempfile
from inspect_vpak import inspect as inspect_vpak

REPO = Path(__file__).resolve().parents[1]
SUBSYSTEMS = ('discovered', 'placement_decoded', 'render_ready', 'rendered', 'correctly_placed',
              'collision_enabled', 'physically_implemented', 'destructible',
              'audio_enabled', 'particle_enabled', 'streaming_safe', 'validated')


def read_csv(path):
    with path.open(encoding='utf-8-sig', newline='') as stream:
        return list(csv.DictReader(stream))


def read_json(path):
    return json.loads(path.read_text(encoding='utf-8-sig'))


def digest(path):
    with path.open('rb') as stream:
        return hashlib.file_digest(stream, 'sha256').hexdigest()


def identity(row):
    keys = ','.join(f'{int(k, 16):08x}' for k in row['solid_keys'].split())
    tail = ','.join(f'{int(row[k], 16):08x}' for k in
                    ('model_raw_3c', 'model_raw_40', 'model_raw_44'))
    return f"nfsmw-scenery/{row['model_name'].encode().hex()}/{keys}/{tail}"


def verify_runtime_registration(runtime, original):
    join = original['scenery_join']
    if join.get('status') != 'exact handle-table identity':
        raise ValueError('runtime support has no exact scenery join')
    for field, value in (('scene_id', join['scene_id']),
                         ('placement_index', join['placement_index']),
                         ('scenery_handle', original['scenery_handle']),
                         ('registration_index', original['ordinal'])):
        if int(runtime[field]) != value:
            raise ValueError(f'runtime placement identity mismatch at {original["row_offset"]}: {field}')
    if runtime['model_name'] != join['model_name']:
        raise ValueError(f'runtime model mismatch at {original["row_offset"]}')
    for field, expected in (('solid_key', join['solid_keys'].split()[0]),
                            ('collision_key', original['collision_key']),
                            ('attribute_key', original['smackable_key'])):
        if int(runtime[field], 16) != int(expected, 16):
            raise ValueError(f'runtime resource identity mismatch at {original["row_offset"]}: {field}')


def resolve_collision_tables(root, records):
    by_source = collections.defaultdict(list)
    for row in records:
        by_source[row['source']].append(row)
    for source, rows in by_source.items():
        data = (root / source).read_bytes()
        tables = []
        pos = 0
        while pos < len(data):
            tag, size = struct.unpack_from('<II', data, pos)
            end = pos + 8 + size
            if end > len(data):
                raise ValueError(f'truncated {source} container at {pos}')
            if tag == 0x8003b900:
                tables.append((pos, end))
            pos = end
        for row in rows:
            offset = row['chunk_offset']
            owners = [pos for pos, end in tables if pos + 8 <= offset < end]
            if len(owners) != 1:
                raise ValueError(f'collision table unresolved at {source}:{offset}')
            row['table_offset'] = owners[0]
    keys = collections.defaultdict(list)
    for row in records:
        keys[row['key']].append(row)
    for variants in keys.values():
        same_table = len({(r['source'], r['table_offset']) for r in variants}) == 1
        first = min(variants, key=lambda r: r['chunk_offset'])
        for row in variants:
            row['selected_in_registry'] = (row is first) if same_table else None


def scenery_handles(track, rows, registrations):
    """Join the whole native handle table, including scenery without a 34027 body."""
    by_scene = collections.defaultdict(list)
    for row in rows:
        by_scene[int(row['scene_id']), int(row['placement_ordinal'])].append(row['placement_id'])
    registered = collections.defaultdict(list)
    for record in registrations:
        registered[record['scenery_handle']].append(record['row_offset'])
    table = None
    group_chunk = None
    cursor = 0
    while cursor < len(track):
        tag, size = struct.unpack_from('<II', track, cursor)
        start = cursor + 8
        cursor = start + size
        if cursor > len(track):
            raise ValueError('truncated global track chunk')
        if tag == 0x34108:
            if table is not None or size % 6:
                raise ValueError('duplicate or truncated global scenery handle table')
            table = (start, cursor)
        elif tag == 0x34109:
            if group_chunk is not None:
                raise ValueError('duplicate global scenery group chunk')
            group_chunk = (start, cursor)
    if table is None:
        raise ValueError('missing global scenery handle table')
    start, end = table
    handles = []
    for index, (scene, ordinal, flags, byte5) in enumerate(struct.iter_unpack('<hhBB', track[start:end])):
        candidates = by_scene.get((scene, ordinal), [])
        handles.append(dict(handle=index, source_offset=start + 6 * index, scene_id=scene,
                            placement_ordinal=ordinal, flags=flags, raw_byte_5=byte5,
                            placement_candidates=candidates, registration_offsets=registered[index],
                            group_offsets=[]))
    groups = []
    if group_chunk:
        pos, end = group_chunk
        while pos < end:
            if pos + 20 > end:
                raise ValueError('truncated global scenery group header')
            key, group_id, count = struct.unpack_from('<IHh', track, pos + 8)
            next_group = pos + ((23 + 2 * count) & ~3)
            if count < 0 or next_group > end:
                raise ValueError('invalid global scenery group length')
            members = struct.unpack_from(f'<{count}H', track, pos + 20)
            for index in members:
                if index >= len(handles):
                    raise ValueError('scenery group references absent handle')
                handles[index]['group_offsets'].append(pos)
            groups.append(dict(source_offset=pos, key=f'0x{key:08x}', group_id=group_id,
                               physical_registration_count=sum(len(handles[i]['registration_offsets'])
                                                               for i in members),
                               handles=members))
            pos = next_group
    return handles, groups


def has_nonunit_basis(row):
    matrix = [int(v) / 8192 for v in row['matrix_i16_row_major'].split()]
    return any(abs(math.hypot(*matrix[i:i + 3]) - 1) > 0.001 for i in (0, 3, 6))


def match_gameplay_group_names(path, groups):
    """Record exact named VPAK occurrences; '*' is retained, activation semantics unknown."""
    by_key = collections.defaultdict(list)
    for group in groups:
        group['gameplay_name_references'] = []
        by_key[int(group['key'], 16)].append(group)
    data = path.read_bytes()
    pattern = re.compile(rb'(?:^|\x00)(\*?)([A-Za-z0-9_]{3,})(?=\x00)')
    for row in inspect_vpak(path)['rows']:
        for span in ('A', 'B'):
            start, end = row[span]['offset'], row[span]['end']
            for match in pattern.finditer(data[start:end]):
                key = 0xffffffff
                for byte in match[2]:
                    key = ((key * 33) + byte) & 0xffffffff
                for group in by_key.get(key, []):
                    group['gameplay_name_references'].append(dict(
                        entry=row['name'], span=span, file_offset=start + match.start(1),
                        original_string=(match[1] + match[2]).decode('ascii'),
                        hashed_name=match[2].decode('ascii')))


def runtime_gate_diagnostics(log_text, registrations, admitted):
    """Keep only runtime rejection messages which identify a unique original placement."""
    by_offset = {r['row_offset']: r for r in registrations}
    by_scene = {(int(r['disk_owner']), r['scenery_join'].get('scene_id'),
                 r['scenery_join'].get('placement_index')): r for r in registrations}
    output = {}
    for line in log_text.splitlines():
        match = re.search(r'\bregistration=(\d+)\b', line)
        if match:
            record = by_offset.get(int(match[1]))
        else:
            match = re.search(r'\bdisk=(\d+) scene=(\d+) instance=(\d+)\b', line)
            record = by_scene.get(tuple(map(int, match.groups()))) if match else None
        if record and (int(record['disk_owner']), record['row_offset']) not in admitted:
            output[record['row_offset']] = line.strip()
    return output


def write_json(path, value):
    stream = tempfile.NamedTemporaryFile(dir=path.parent, prefix=path.name + '.', suffix='.tmp',
                                         mode='w', encoding='utf-8', newline='\n', delete=False)
    fresh = Path(stream.name)
    try:
        with stream:
            json.dump(value, stream, ensure_ascii=True, separators=(',', ':'), allow_nan=False)
            stream.write('\n')
        fresh.replace(path)
    finally:
        fresh.unlink(missing_ok=True)


def verify_reports(inventory, placement_report):
    """Independent referential-integrity check on serialized deliverables."""
    archetypes = inventory['archetypes']
    placements = placement_report['placements']
    identifiers = [a['archetype_id'] for a in archetypes]
    if len(set(identifiers)) != len(identifiers):
        raise ValueError('duplicate archetype ID')
    counts = collections.Counter(p['archetype_id'] for p in placements)
    if set(counts) - set(identifiers):
        raise ValueError('placement references missing archetype')
    for archetype in archetypes:
        if counts[archetype['archetype_id']] != archetype['original_placement_count']:
            raise ValueError('archetype placement conservation failed')
    placement_ids = [p['placement_id'] for p in placements]
    placement_id_set = set(placement_ids)
    if len(placement_id_set) != len(placement_ids):
        raise ValueError('duplicate placement ID')
    for placement in placements:
        coverage = placement['coverage']
        if any(v is not None and type(v) is not bool for v in coverage.values()):
            raise ValueError('coverage must be Boolean or null')
        if coverage.get('rendered') is True and coverage.get('render_ready') is not True:
            raise ValueError('rendered without decoded geometry')
    for registration in placement_report['physical_registrations']:
        join = registration['scenery_join']
        if join.get('status') == 'exact handle-table identity' and join.get('placement_id') not in placement_id_set:
            raise ValueError('exact registration join references absent placement')
    summary = inventory.get('summary')
    if summary is not None:
        if summary != placement_report.get('summary'):
            raise ValueError('inventory and placement summaries disagree')
        if summary['scenery_archetype_identities'] != len(archetypes) or summary['scenery_placements'] != len(placements):
            raise ValueError('summary population count disagrees')
        for key, metric in summary['subsystems'].items():
            if metric['verified_true'] != sum(p['coverage'][key] is True for p in placements):
                raise ValueError(f'summary coverage count disagrees: {key}')
        registrations = placement_report['physical_registrations']
        if 'scenery_groups' in placement_report:
            handles = placement_report['scenery_handles']
            membership = collections.defaultdict(list)
            for group in placement_report['scenery_groups']:
                for index in group['handles']:
                    if index < 0 or index >= len(handles):
                        raise ValueError('group handle is outside inventory')
                    membership[index].append(group['source_offset'])
            by_handle = collections.defaultdict(list)
            for record in registrations:
                by_handle[record['scenery_handle']].append(record['row_offset'])
            for i, handle in enumerate(handles):
                if (i != handle['handle'] or membership[i] != handle['group_offsets']
                        or by_handle[i] != handle['registration_offsets']
                        or set(handle['placement_candidates']) - placement_id_set):
                    raise ValueError('scenery handle membership disagrees')
        registered_ids = {r['scenery_join']['placement_id'] for r in registrations
                          if r['scenery_join'].get('status') == 'exact handle-table identity'}
        members = collections.Counter(p['archetype_id'] for p in placements
                                      if p['placement_id'] in registered_ids)
        if 'registered_model_identities' in summary:
            for a in archetypes:
                if a['registered_placement_count'] != members[a['archetype_id']]:
                    raise ValueError('registered model placement count disagrees')
            if summary['registered_model_identities']['discovered'] != len(members):
                raise ValueError('registered model identity count disagrees')
            admission = collections.Counter(
                'all_registered_placements_admitted' if a['coverage_counts']['physically_implemented'] == members[a['archetype_id']]
                else 'some_registered_placements_admitted' if a['coverage_counts']['physically_implemented'] > 0
                else 'no_registered_placements_admitted' for a in archetypes if members[a['archetype_id']])
            for key, value in summary['registered_model_identities'].items():
                if key != 'discovered' and admission[key] != value:
                    raise ValueError('registered model admission count disagrees')
        original_pairs = collections.Counter((r['smackable_key'], r['collision_key']) for r in registrations)
        recorded_pairs = {(p['attribute_key'], p['collision_key']): p['registration_count']
                          for p in inventory['registered_attribute_collision_pairs']}
        if original_pairs != recorded_pairs or len(registrations) != summary['physical_registration_rows']:
            raise ValueError('registered pair population disagrees')
    return {'archetypes': len(archetypes), 'placements': len(placements), 'integrity': 'passed'}


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--game-root', type=Path, default=Path('D:/NFS MW/Need for Speed Most Wanted 2005'))
    parser.add_argument('--output-dir', type=Path, default=REPO / 'analysis/m6.3/full-prop-coverage')
    parser.add_argument('--refresh', action='store_true')
    parser.add_argument('--verify', action='store_true', help='Verify serialized reports without regenerating them')
    parser.add_argument('--runtime-support', type=Path,
                        help='Use a supplied m63_props CSV instead of exporting the current build')
    parser.add_argument('--runtime-diagnostics', type=Path,
                        help='Stderr from the same m63_props run as --runtime-support')
    args = parser.parse_args()
    root, out = args.game_root.resolve(), args.output_dir.resolve()
    if out == root or root in out.parents:
        raise ValueError('output must be outside original installation')
    if args.verify:
        result = verify_reports(read_json(out / 'ORIGINAL-INVENTORY.json'),
                                read_json(out / 'PLACEMENT-COVERAGE.json'))
        write_json(out / 'AUDIT-INTEGRITY.json', result)
        print(json.dumps(result))
        return
    raw = out / 'raw'
    raw.mkdir(parents=True, exist_ok=True)
    if args.refresh:
        # The Rust census deliberately refuses replacement of existing outputs.
        # Use a fresh output directory per independent discovery run.
        subprocess.run(['cargo', 'run', '-p', 'nfsmw-formats', '--example', 'm63_inventory',
                        '--offline', '--', str(root), str(raw)], cwd=REPO, check=True)
        subprocess.run([sys.executable, str(REPO / 'tools/m63_collision_inventory.py'),
                        '--game-root', str(root), '--output-dir', str(raw)], check=True)
        subprocess.run([sys.executable, str(REPO / 'tools/m63_attributes.py'),
                        '--game-root', str(root), '--output', str(raw / 'attributes.json')],
                       cwd=REPO, check=True)
    census = read_json(raw / 'summary.json')
    scan = read_json(raw / 'collision-chunk-summary.json')
    sources = []
    for source in scan['source_files']:
        path = root / source['source']
        actual = digest(path)
        if actual != source['sha256']:
            raise ValueError(f"stale discovery evidence: {source['source']}")
        sources.append({**source, 'installed_sha256_verified': True})
    attributes = read_json(raw / 'attributes.json')
    if digest(root / 'GLOBAL/attributes.bin') != attributes['source']['sha256']:
        raise ValueError('stale attribute evidence')
    rows = read_csv(raw / 'placements.csv')
    row_by_id = {row['placement_id']: row for row in rows}
    archetypes = read_csv(raw / 'archetypes.csv')
    registrations = read_json(raw / 'prop-placement-34027.json')
    handles, scenery_groups = scenery_handles((root / 'TRACKS/L2RA.BUN').read_bytes(), rows, registrations)
    match_gameplay_group_names(root / 'GLOBAL/gameplay.bin', scenery_groups)
    handles_by_placement = collections.defaultdict(list)
    for handle in handles:
        candidates = handle['placement_candidates']
        if len(candidates) == 1:
            handles_by_placement[candidates[0]].append(handle)
    collisions = read_json(raw / 'collision-models.json')
    resolve_collision_tables(root, collisions)
    models = collections.defaultdict(list)
    for model in collisions:
        models[model.get('key')].append(model)
    attrs = collections.defaultdict(list)
    for attr in attributes['records']:
        attrs['0x' + attr['key']].append(attr)
    supported_path = args.runtime_support.resolve() if args.runtime_support else out / 'runtime-support-current.csv'
    runtime_log = ''
    if args.runtime_support is None:
        with tempfile.NamedTemporaryFile(dir=out, prefix='runtime-support-', suffix='.csv',
                                         delete=False) as output:
            fresh = Path(output.name)
        try:
            with fresh.open('wb') as output:
                export = subprocess.run(['cargo', 'run', '--offline', '-p', 'rockport-assets', '--example',
                                         'm63_props', '--', str(root)], cwd=REPO, stdout=output,
                                        stderr=subprocess.PIPE, text=True, errors='replace')
                runtime_log = export.stderr
                if export.returncode:
                    sys.stderr.write(runtime_log)
                    export.check_returncode()
            fresh.replace(supported_path)
            (out / 'runtime-support-current.log').write_text(runtime_log, encoding='utf-8')
        finally:
            fresh.unlink(missing_ok=True)
    support = read_csv(supported_path)
    if args.runtime_diagnostics:
        if not args.runtime_support:
            parser.error('--runtime-diagnostics requires --runtime-support')
        data = args.runtime_diagnostics.read_bytes()
        runtime_log = data.decode('utf-16' if data.startswith((b'\xff\xfe', b'\xfe\xff')) else 'utf-8-sig')
    support_by_registration = {(int(r['disk_section']), int(r['registration_offset'])): r for r in support}
    if len(support_by_registration) != len(support):
        raise ValueError('duplicate runtime registration identity')
    reg_by_identity = {(int(r['disk_owner']), r['row_offset']): r for r in registrations}
    gate_diagnostics = runtime_gate_diagnostics(runtime_log, registrations, support_by_registration)
    for registration in registrations:
        diagnostic = gate_diagnostics.get(registration['row_offset'])
        if diagnostic:
            registration['runtime_diagnostic'] = diagnostic
    for key, runtime in support_by_registration.items():
        original = reg_by_identity.get(key)
        if original is None:
            raise ValueError(f'runtime support has no original registration: {key}')
        verify_runtime_registration(runtime, original)
    render_path = out / 'render-ready.csv'
    render_rows = read_csv(render_path) if render_path.exists() else []
    render_ready = {(str(r['disk_section']), int(r['scene_id']), int(r['placement_index']))
                    for r in render_rows}
    by_placement = collections.defaultdict(list)
    for reg in registrations:
        join = reg['scenery_join']
        if join.get('status') == 'exact handle-table identity':
            by_placement[join['placement_id']].append(reg)
    placements = []
    by_archetype = collections.defaultdict(list)
    unresolved = []
    for row in rows:
        aid = identity(row)
        regs = by_placement.get(row['placement_id'], [])
        admitted = [support_by_registration[(int(r['disk_owner']), r['row_offset'])]
                    for r in regs if (int(r['disk_owner']), r['row_offset']) in support_by_registration]
        coverage = dict.fromkeys(SUBSYSTEMS)
        coverage.update(discovered=True, placement_decoded=True,
                        render_ready=True if (row['disk_section'], int(row['scene_id']),
                                              int(row['placement_ordinal'])) in render_ready else None,
                        physically_implemented=True if admitted else None,
                        collision_enabled=True if admitted else None)
        storefront_support = any(r['destruction_behavior'] ==
                                 'original_storefront_sequence_six_fragments_partial_effects'
                                 for r in admitted)
        coin_support = any(r['destruction_behavior'] == 'original_hitcoin1_release' for r in admitted)
        wood_support = any(r['destruction_behavior'] == 'original_impact_sound_no_bound_fragments' for r in admitted)
        wood_fragments = any(r['destruction_behavior'].startswith('original_wood_impact_') for r in admitted)
        guarded_support = any(r['destruction_behavior'] == 'original_sequence_no_bound_actions' for r in admitted)
        impact_support = any(r['destruction_behavior'].startswith('original_impact_sequence_') for r in admitted)
        detach_support = any(r['destruction_behavior'].startswith('original_detach_sequence_') for r in admitted)
        fixed_support = any(r['destruction_behavior'] == 'original_fixed_no_sequence' for r in admitted)
        glass_support = any(r['destruction_behavior'].startswith('original_glass_sequence_') for r in admitted)
        barrel_support = any(r['destruction_behavior'].startswith('original_barrel_sequence_') for r in admitted)
        chevron_support = any(r['destruction_behavior'] ==
                              'original_chevron_sequence_three_fragments_partial_effects' for r in admitted)
        post_support = any(r['destruction_behavior'] ==
                           'original_metal_post_release_no_bound_fragments' for r in admitted)
        post_fragments = any(re.fullmatch(r'original_metal_post_release_[1-9]\d*_bound_fragments',
                                          r['destruction_behavior'])
                             for r in admitted)
        drum_support = any(r['destruction_behavior'] == 'no_hierarchy_bound_fragments' for r in admitted)
        oil_controller_support = any(
            a.get('layout_raw', {}).get('words', [])[:5] ==
            ['22f93294', 'e6df6c51', '9b351a25', '00000000', '00000000']
            and a['layout_raw']['float_at_18'] == 0
            for r in admitted for a in attrs['0x' + r['attribute_key']])
        # This export proves admission, not a rendered frame, matching world pose,
        # runtime effects, streaming transition or original-game validation.
        placement = dict(placement_id=row['placement_id'], archetype_id=aid,
                         source=row['source_asset'], sector=row['disk_section'],
                         scene_id=int(row['scene_id']), ordinal=int(row['placement_ordinal']),
                         container_offset=int(row['container_offset']),
                         translation_native=list(map(float, row['translation_native'].split())),
                         matrix_i16_row_major=list(map(int, row['matrix_i16_row_major'].split())),
                         matrix_scale='1/8192',
                         bounds_native=[list(map(float, row[key].split())) for key in
                                        ('bounds_min_native', 'bounds_max_native')],
                         flags=row['placement_flags'], raw_word_1c=row['placement_raw_1c'],
                         player_view_gate=row['player_view_flag_gate'] == 'true',
                         scenery_handles=[h['handle'] for h in handles_by_placement[row['placement_id']]],
                         registrations=[r['row_offset'] for r in regs], coverage=coverage,
                         implementation_known={
                             'destruction': True if storefront_support or barrel_support or chevron_support or post_fragments or impact_support or glass_support or detach_support or wood_fragments else None,
                             'wood_impact_fragments': True if wood_fragments else None,
                             'fixed_no_sequence': True if fixed_support else None,
                             'detach_fragment_sequence': True if detach_support else None,
                             'impact_fragment_sequence': True if impact_support else None,
                             'wood_impact_sound': True if wood_support else None,
                             'coin_release': True if coin_support else None,
                             'guarded_source_behavior': True if guarded_support else None,
                             'glass_shard_sequence': True if glass_support else None,
                             'storefront_sequence': True if storefront_support else None,
                             'chevron_sequence': True if chevron_support else None,
                             'metal_post_release_without_bound_fragments': True if post_support else None,
                             'metal_post_release_with_bound_fragments': True if post_fragments else None,
                             'oil_drum_without_bound_fragments': True if drum_support else None,
                             'unpinned_oil_controller_bmw_contact': True if oil_controller_support else None,
                             'mapped_shatter_audio': True if storefront_support else None,
                             'fragment_particle_subset': True if storefront_support else None,
                             'barrel_detach_sequence': True if barrel_support else None,
                             'water_particle_group': True if barrel_support else None,
                             'barrel_bmw_impact_and_release_audio': True if barrel_support else None,
                             'complete_effect_fidelity': None})
        placements.append(placement)
        by_archetype[aid].append(placement)
    known_ids = {p['placement_id'] for p in placements}
    for reg in registrations:
        if reg['scenery_join'].get('placement_id') not in known_ids:
            unresolved.append(reg)
    catalog = []
    resource_path = out / 'DESTRUCTION-RESOURCES.json'
    resources = read_json(resource_path) if resource_path.exists() and resource_path.stat().st_size else {}
    sequences = {entry['key']: resource for resource in resources.get('sequences', [])
                 for entry in resource['entries'] if entry['tag'].startswith('694e')}
    hierarchies = {r['root_solid_key']: r for r in resources.get('hierarchies', [])}
    for row in archetypes:
        aid = identity(row)
        members = by_archetype[aid]
        member_regs = [r for p in members for r in by_placement.get(p['placement_id'], [])]
        attr_keys = sorted({r['smackable_key'] for r in member_regs})
        collision_keys = sorted({r['collision_key'] for r in member_regs})
        admitted = [support_by_registration[(int(r['disk_owner']), r['row_offset'])]
                    for r in member_regs if (int(r['disk_owner']), r['row_offset']) in support_by_registration]
        missing_collisions = [k for k in collision_keys if k not in models]
        missing_attributes = [k for k in attr_keys if k not in attrs]
        blockers = ['original_taxonomy_unresolved', 'per_placement_render_validation_missing',
                    'matched_original_measurements_missing']
        if member_regs and len(admitted) < len(member_regs):
            blockers.append('registered_physics_not_admitted_for_all_registration_rows')
        if missing_collisions:
            blockers.append('collision_resource_unresolved')
        if missing_attributes:
            blockers.append('attribute_resource_unresolved')
        entry = dict(archetype_id=aid, original_model_name=row['model_name'],
                     original_solid_keys=row['solid_keys'].split(),
                     raw_model_tail={k: row[k] for k in ('model_raw_38_values', 'model_raw_3c',
                                                        'model_raw_40', 'model_raw_44')},
                     original_placement_count=int(row['placements']),
                     registered_placement_count=sum(bool(p['registrations']) for p in members),
                     group_member_placements=sum(bool(p['scenery_handles']) for p in members),
                     original_group_offsets=sorted({offset for p in members
                                                    for h in handles_by_placement[p['placement_id']]
                                                    for offset in h['group_offsets']}),
                     sectors=sorted({p['sector'] for p in members}),
                     sources=sorted({p['source'] for p in members}),
                     original_taxonomy=None, physical_classification=None,
                     physics_applicability='original_smackable_registration' if member_regs else 'unresolved_not_assumed_interactive',
                     attribute_keys=attr_keys, collision_keys=collision_keys,
                     unresolved_collision_keys=missing_collisions,
                     unresolved_attribute_keys=missing_attributes,
                     render_geometry={'solid_keys': row['solid_keys'].split(), 'decode_status': None},
                     materials=None, mass=None, inertia=None, response_parameters=None,
                     movable=None, breakable=None, destruction=None, debris=None,
                     audio=None, particles=None, animation=None, reset_lifecycle=None,
                     runtime_support_records=admitted,
                     coverage_counts={key: sum(p['coverage'][key] is True for p in members)
                                      for key in SUBSYSTEMS},
                     blockers=blockers,
                     evidence_confidence={'identity_and_transform': 'decoded_original_records',
                                          'behavior': 'unknown_except_explicit_runtime_support_records'})
        parameter_records = [
            {'attribute_key': key, 'mass': attr['layout_raw']['float_at_14'],
             'contact_release': attr['layout_raw']['float_at_18'],
             'response_bytes': attr['layout_raw']['bytes_at_1c'],
             'sequence_key': '0x' + attr['layout_raw']['words'][2],
             'source_file_offset': attr['record_file_offset']}
            for key in attr_keys for attr in attrs[key] if 'layout_raw' in attr]
        entry['original_parameter_records'] = parameter_records
        sequence_keys = sorted({r['sequence_key'][2:] for r in parameter_records
                                if int(r['sequence_key'], 16) != 0})
        entry['sequence_resources'] = [
            {'key': key, 'decoded': key in sequences,
             'file_offset': sequences[key]['file_offset'] if key in sequences else None,
             'resource_index': 'DESTRUCTION-RESOURCES.json',
             'execution_support': 'resource_specific_only; decoding is not execution'}
            for key in sequence_keys]
        entry['part_hierarchy_resources'] = [
            {'root_solid_key': key, 'file_offset': hierarchies[key]['file_offset'],
             'parts': hierarchies[key]['parts'],
             'classification': 'original parts; not automatically destruction debris'}
            for key in sorted({k[2:] for k in row['solid_keys'].split()}) if key in hierarchies]
        ready = entry['coverage_counts']['render_ready']
        entry['render_geometry']['decode_status'] = (
            'cpu_draw_constructed_for_all_placements' if members and ready == len(members)
            else 'cpu_draw_constructed_for_some_placements' if ready else None)
        masses = {r['mass'] for r in parameter_records}
        if len(masses) == 1:
            entry['mass'] = next(iter(masses))
        if parameter_records:
            entry['response_parameters'] = parameter_records
        if admitted:
            # Preserve recovered values for supported placements without claiming
            # that unadmitted variants share their physical behavior.
            entry['supported_placement_physics'] = {
                field: sorted({r[field] for r in admitted}) for field in
                ('classification', 'mass', 'gravity_y', 'inertia_renderer',
                 'half_extents_renderer', 'local_center_renderer', 'collision_representation', 'destruction_behavior', 'effect_refs')}
        catalog.append(entry)
    assert len({a['archetype_id'] for a in catalog}) == len(catalog)
    assert len(known_ids) == len(placements) == census['placements']
    assert sum(a['original_placement_count'] for a in catalog) == len(placements)
    assert sum(len(v) for v in by_archetype.values()) == len(placements)
    pairs = collections.defaultdict(list)
    for reg in registrations:
        pairs[(reg['smackable_key'], reg['collision_key'])].append(reg)
    physical = [dict(attribute_key=a, collision_key=c, registration_count=len(rs),
                     model_names=sorted({r['scenery_join'].get('model_name', '') for r in rs}),
                     attribute_records=attrs.get(a, []), collision_resources=models.get(c, []),
                     classification=None)
                for (a, c), rs in sorted(pairs.items())]
    cone_layout = attrs['0x390ca828'][0]['layout_raw']['words']
    for pair in physical:
        regs = pairs[(pair['attribute_key'], pair['collision_key'])]
        admitted = sum((int(r['disk_owner']), r['row_offset']) in support_by_registration for r in regs)
        pair['admitted_placements'] = admitted
        pair['unsupported_or_unverified_placements'] = len(regs) - admitted
        pair['status'] = 'all_placements_admitted' if admitted == len(regs) else 'partially_admitted' if admitted else 'not_admitted'
        blockers = []
        if not pair['attribute_records']:
            blockers.append('attribute_resource_missing_from_decoded_vpak')
        if not pair['collision_resources']:
            blockers.append('collision_key_absent_from_488_bounded_resources')
        pair['collision_record_counts'] = sorted({m.get('count', 0) for m in pair['collision_resources']})
        pair['placement_gate_diagnostics'] = {}
        pair['runtime_gate_counts'] = dict(collections.Counter(
            r['runtime_diagnostic'].split(':', 1)[0] for r in regs if 'runtime_diagnostic' in r))
        if admitted != len(regs):
            if not admitted and any(n != 1 for n in pair['collision_record_counts']):
                blockers.append('compound_collision_outside_verified_resource_contracts')
            for attr in pair['attribute_records']:
                layout = attr.get('layout_raw')
                if not layout:
                    blockers.append('smackable_layout_not_decoded')
                    continue
                pair['original_mass'] = layout['float_at_14']
                pair['original_contact_release'] = layout['float_at_18']
                pair['original_response_bytes'] = layout['bytes_at_1c']
                pair['original_sequence_key'] = '0x' + layout['words'][2]
                if not admitted and layout['float_at_18'] != 0:
                    blockers.append('pin_release_profile_outside_generic_adapter')
                if not admitted and layout['words'][:5] != cone_layout[:5] and any(int(w, 16) for w in layout['words'][:5]):
                    blockers.append('sequence_or_owner_layout_differs_from_generic_adapter')
                response = layout['bytes_at_1c']
                if not admitted and (any(value not in (0, 1) for value in response[:2]) or response[2:] != [0, 0]):
                    blockers.append('response_lifecycle_profile_differs_from_generic_adapter')
            if admitted:
                missing = [r for r in regs if (int(r['disk_owner']), r['row_offset']) not in support_by_registration]
                reasons = collections.Counter()
                for reg in missing:
                    join = reg['scenery_join']
                    row = row_by_id.get(join.get('placement_id'))
                    if 'runtime_diagnostic' in reg:
                        reasons[reg['runtime_diagnostic'].split(':', 1)[0]] += 1
                    elif int(reg['flags'], 16) & 0x40000:
                        reasons['registration_outside_ordinary_load_mask'] += 1
                    elif join.get('flags', 0) & 0x10:
                        reasons['hidden_scenery_handle'] += 1
                    elif row and has_nonunit_basis(row):
                        reasons['original_nonunit_placement_basis'] += 1
                    else:
                        reasons['placement_gate_requires_diagnosis'] += 1
                pair['placement_gate_diagnostics'] = dict(reasons)
                blockers.extend(reasons)
            if not blockers:
                blockers.append('shape_or_inherited_body_profile_gate_requires_diagnosis')
        primary_gates = pair['runtime_gate_counts']
        if primary_gates and sum(primary_gates.values()) == len(regs) - admitted:
            blockers = list(primary_gates)
        pair['implementation_blockers'] = sorted(set(blockers))
        pair['fidelity_blockers'] = ['matched_original_measurements_missing',
                                    'original_taxonomy_and_scripted_exclusions_unresolved']
    scanned = {s['source'] for s in sources}
    files = [dict(source=p.relative_to(root).as_posix(), bytes=p.stat().st_size,
                  content_scan='bounded_chunk_scan' if p.relative_to(root).as_posix() in scanned
                  else 'not_scanned_relevance_unresolved')
             for p in sorted(root.rglob('*')) if p.is_file()]
    counts = {key: {'verified_true': sum(p['coverage'][key] is True for p in placements),
                    'unknown': sum(p['coverage'][key] is None for p in placements),
                    'denominator_all_scenery_placements': len(placements)} for key in SUBSYSTEMS}
    for metric in counts.values():
        metric['verified_percent'] = round(metric['verified_true'] * 100 / len(placements), 6)
    registered_ids = {r['scenery_join'].get('placement_id') for r in registrations}
    registered_members = [p for p in placements if p['placement_id'] in registered_ids]
    registered_coverage = {key: {'verified_true': sum(p['coverage'][key] is True for p in registered_members),
                               'denominator_registered_placements': len(registered_members)}
                          for key in SUBSYSTEMS}
    for metric in registered_coverage.values():
        metric['verified_percent'] = round(metric['verified_true'] * 100 / len(registered_members), 6) if registered_members else None
    placed_archetypes = [a for a in catalog if a['original_placement_count'] > 0]
    archetype_coverage = {
        key: {'any_placement_verified': sum(a['coverage_counts'][key] > 0 for a in placed_archetypes),
              'all_placements_verified': sum(a['coverage_counts'][key] == a['original_placement_count']
                                            for a in placed_archetypes),
              'denominator_placed_scenery_identities': len(placed_archetypes)}
        for key in SUBSYSTEMS}
    for metric in archetype_coverage.values():
        metric['all_placements_verified_percent'] = round(metric['all_placements_verified'] * 100 / len(placed_archetypes), 6) if placed_archetypes else None
    summary = dict(scenery_archetype_identities=len(catalog), scenery_placements=len(placements),
                   original_environmental_prop_taxonomy_count=None,
                   physical_registration_rows=len(registrations),
                   attribute_collision_pairs=len(pairs),
                   unique_registered_attribute_keys=len({a for a, _ in pairs}),
                   unresolved_registration_placement_joins=len(unresolved),
                   bounded_collision_resources=len(collisions),
                   bounded_collision_keys=len(models), decoded_attribute_records=len(attributes['records']),
                   unsupported_chunk_parse_regions=len(scan['parse_coverage_failures']),
                   generic_parser_rejection_interpretation='Wrong outer chunk parser, not missing resources or six unsupported formats; see FORMAT-BOUNDARIES.json for format-aware follow-up.',
                   admitted_runtime_placements=len(support), subsystems=counts,
                   registered_placement_subsystems=registered_coverage,
                   scenery_identity_subsystems=archetype_coverage,
                   registered_pairs_with_admitted_placements=sum(p['admitted_placements'] > 0 for p in physical),
                   registered_pairs_all_placements_admitted=sum(p['admitted_placements'] == p['registration_count'] for p in physical),
                   render_ready_export_rows=len(render_rows),
                   unresolved_collision_keys=sorted({k for a in catalog for k in a['unresolved_collision_keys']}),
                   unresolved_attribute_keys=sorted({k for a in catalog for k in a['unresolved_attribute_keys']}),
                   complete_original_coverage=False)
    registered_models = [a for a in catalog if a['registered_placement_count']]
    by_admission = collections.Counter()
    for model in registered_models:
        admitted_count = model['coverage_counts']['physically_implemented']
        count = model['registered_placement_count']
        by_admission['all' if admitted_count == count else 'some' if admitted_count else 'none'] += 1
    summary['registered_model_identities'] = {
        'discovered': len(registered_models),
        'all_registered_placements_admitted': by_admission['all'],
        'some_registered_placements_admitted': by_admission['some'],
        'no_registered_placements_admitted': by_admission['none'],
    }
    summary['scenery_handles'] = {
        'total': len(handles),
        'unique_placement_joins': sum(len(h['placement_candidates']) == 1 for h in handles),
        'without_physical_registration': sum(not h['registration_offsets'] for h in handles),
        'authored_groups': len(scenery_groups),
        'handles_in_one_authored_group': sum(len(h['group_offsets']) == 1 for h in handles),
        'model_identities_with_group_membership': sum(bool(a['original_group_offsets']) for a in catalog),
        'grouped_model_identities_without_any_physical_registration': sum(
            bool(a['original_group_offsets']) and not a['registered_placement_count'] for a in catalog),
        'groups_with_gameplay_name_matches': sum(bool(g['gameplay_name_references']) for g in scenery_groups),
        'groups_with_unprefixed_gameplay_name_matches': sum(
            any(r['original_string'] == r['hashed_name'] for r in g['gameplay_name_references'])
            for g in scenery_groups),
        'groups_with_physical_registrations': [
            {'group_id': g['group_id'], 'key': g['key'], 'handles': len(g['handles']),
             'registrations': g['physical_registration_count']}
            for g in scenery_groups if g['physical_registration_count']],
        'native_evidence': [
            'analysis/m6.1.5/map-fidelity/native/visibility-registration/0x728c00.txt',
            'analysis/m6.1.5/map-fidelity/native/NATIVE-FINDINGS.md',
            'analysis/m6.2/native/activation/0x72c5c0.txt',
            'analysis/m6.2/native/activation/0x723d30.txt'],
    }
    storefront_members = [p for p in placements if p['implementation_known']['storefront_sequence'] is True]
    storefront_pairs = {(r['attribute_key'], r['collision_key']) for r in support
                        if r['destruction_behavior'] == 'original_storefront_sequence_six_fragments_partial_effects'}
    barrel_members = [p for p in placements if p['implementation_known']['barrel_detach_sequence'] is True]
    barrel_pairs = {(r['attribute_key'], r['collision_key']) for r in support
                    if r['destruction_behavior'].startswith('original_barrel_sequence_')}
    summary['implementation_known'] = {
        'purpose': 'Implementation evidence is distinct from complete subsystem validation and matched original parity.',
        'physics': {'placements': len(support), 'registered_pairs': sum(p['admitted_placements'] > 0 for p in physical),
                    'percent_of_registered_pairs': round(sum(p['admitted_placements'] > 0 for p in physical) * 100 / len(physical), 6)},
        'storefront_destruction_audio_particle_subset': {
            'placements': len(storefront_members), 'registered_pairs': len(storefront_pairs),
            'percent_of_registered_placements': round(len(storefront_members) * 100 / len(registrations), 6),
            'percent_of_registered_pairs': round(len(storefront_pairs) * 100 / len(physical), 6),
            'destruction': 'original sequence and six original fragments',
            'audio': 'mapped original glass shatter',
            'particles': 'supported original fragment particle subset; source-marker and fourth-emitter limits remain',
            'evidence': ['crates/rockport-assets/src/destruction.rs',
                         'crates/rockport-runtime/src/prop_effect_dispatch.rs',
                         'analysis/m6.3/destruction-effects/README.md', str(supported_path)],
            'complete_original_effect_coverage': None}}
    summary['implementation_known']['barrel_sequence_and_water_particles'] = {
        'placements': len(barrel_members), 'registered_pairs': len(barrel_pairs),
        'percent_of_registered_placements': round(len(barrel_members) * 100 / len(registrations), 6),
        'percent_of_registered_pairs': round(len(barrel_pairs) * 100 / len(physical), 6),
        'physics': 'original bounds fallback, pin release, child box masks and fragment terrain point lists on host solver',
        'sequence': 'original eight actions; crash has two bound fragments; water part actions are native missing-hierarchy no-ops',
        'particles': 'original waterbarrel_sm1 four emitters and textures; recovered acceleration branch, shared bounded host scheduler',
        'impact_audio': 'original BMW carbody material consumer and layered registry/bank samples',
        'release_audio': 'original waterbarrel_sm1 sound reference and bank samples',
        'world_fragment_material_audio': None, 'complete_original_fidelity': None,
        'evidence': ['BARREL-COLLISION.md', 'BARREL-SEQUENCE-EVIDENCE.md', 'followup/WATER-PARTICLES.md', 'BARREL-AUDIO.md', str(supported_path)]}
    compound = [r for r in support if r.get('collision_representation') == 'original_masked_child_boxes_and_terrain_probes']
    summary['implementation_known']['compound_movable_contacts'] = {
        'placements': len(compound),
        'registered_pairs': len({(r['attribute_key'], r['collision_key']) for r in compound}),
        'mechanism': 'original immediate-child boxes with separate dynamic/world masks and decoded body-local terrain probes; not a root-box replacement',
        'evidence': ['followup/TIRE-PILE-ADMISSION.md', str(supported_path)],
        'complete_original_fidelity': None}
    summary['original_impact_event'] = {
        'key': '4867478b', 'name': 'IMPACT_1',
        'native_evidence': 'analysis/m6.3/destruction-effects/PARTICLE-NATIVE.md',
        'dispatch_evidence': ['6772c0', '669e30', '669d70'],
        'analyzed_executable_sha256': '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c',
        'installed_executable_sha256': digest(root / 'speed.exe') if (root / 'speed.exe').is_file() else None,
        'event_table_first_entry_va': '00905d28', 'contact_speed_threshold_va': '0089096c',
        'status': 'native contact dispatch recovered; original gameplay timing not measured',
        'programs': [
            {'key': key, 'sequence_file_offset': sequences[key]['file_offset'],
             'source_name': next(bytes(e['payload']).rstrip(b'\0').decode('ascii')
                                 for e in sequences[key]['entries'] if e['tag'] == '694e0000'),
             'resource_tag_63530001': next(bytes(e['payload']).rstrip(b'\0').decode('ascii')
                                           for e in sequences[key]['entries'] if e['tag'] == '63530001'),
             'transition_tag': '65540001',
             'action_lists': [{'tag': actions['tag'], 'types': [a['type'] for a in actions['actions']]}
                              for actions in sequences[key]['action_lists']]}
            for key in ('8baf9651', 'b06e3aa2') if key in sequences and any(
                e['tag'] == '65540001' and bytes(e['payload']) == struct.pack(
                    '<5I', 1, 0, 0x4867478b, 0x819df67c, 0x65410000)
                for e in sequences[key]['entries'])]
    }
    for behavior, field in [('wood_impact_sound', 'wood_impact_sound'),
                            ('coin_release', 'coin_release'),
                            ('guarded_source_behavior', 'guarded_source_behavior'),
                            ('impact_fragment_sequence', 'impact_fragment_sequence'),
                            ('detach_fragment_sequence', 'detach_fragment_sequence'),
                            ('wood_impact_fragments', 'wood_impact_fragments'),
                            ('fixed_no_sequence', 'fixed_no_sequence'),
                            ('glass_shard_sequence', 'glass_shard_sequence'),
                            ('chevron_three_fragment_sequence', 'chevron_sequence'),
                            ('metal_post_release_without_bound_fragments', 'metal_post_release_without_bound_fragments'),
                            ('metal_post_release_with_bound_fragments', 'metal_post_release_with_bound_fragments'),
                            ('oil_drum_without_bound_fragments', 'oil_drum_without_bound_fragments'),
                            ('unpinned_oil_controller_bmw_contact', 'unpinned_oil_controller_bmw_contact')]:
        implemented = [p for p in placements if p['implementation_known'][field]]
        registered_pairs = {(r['smackable_key'], r['collision_key']) for p in implemented
                            for r in by_placement[p['placement_id']]}
        summary['implementation_known'][behavior] = dict(placements=len(implemented),
                                                         registered_pairs=len(registered_pairs),
                                                         complete_original_fidelity=None)
    common = dict(schema_version=1, summary=summary,
                  scope='All L2RA/STREAML2RA scenery records, 0x34027 registrations and bounded GLOBAL .bin/.bun scan. Not a proven exhaustive environmental taxonomy.',
                  identity_rule='name UTF8 hex + four solid keys + raw3c/40/44; original variant identity, not inferred physical taxonomy',
                  coverage_rule='null means unproven, never nonexistent or visual-only; no subsystem inherits success from another',
                  source_files=sources,
                  runtime_support_export={'path': str(supported_path),
                                          'sha256': digest(supported_path) if supported_path.exists() else None},
                  render_ready_export={'path': str(render_path),
                                       'sha256': digest(render_path) if render_path.exists() else None})
    write_json(out / 'ORIGINAL-INVENTORY.json', {**common, 'archetypes': catalog,
               'registered_attribute_collision_pairs': physical,
               'attribute_schemas': attributes['schemas'],
               'all_decoded_attribute_records': attributes['records'],
               'all_bounded_collision_resources': collisions,
               'parse_failures': scan['parse_coverage_failures'], 'installed_file_roster': files,
               'unscanned_boundary': ['Collision registry scan covers all installed raw files and successfully decoded JDLZ/HUFF wrappers; other codecs and unrelated payload semantics remain unclassified. See collision-registry/installed-carriers.tsv.',
                                    'No geometry/material decode success is inferred from a solid key.',
                                    'Unregistered scenery includes terrain, buildings, decorative and scripted objects; exclusion taxonomy is unresolved.']})
    write_json(out / 'PLACEMENT-COVERAGE.json', {**common, 'placements': placements,
               'scenery_handles': handles,
               'scenery_groups': scenery_groups,
               'physical_registrations': registrations, 'unresolved_registrations': unresolved})
    write_json(out / 'COVERAGE-SUMMARY.json', summary)
    lines = ['# Original resource coverage audit', '',
             'This is a conservative census and support join, not full milestone acceptance.', '',
             f"- Scenery identities: {len(catalog):,}; placements: {len(placements):,}.",
             f"- Physical registrations: {len(registrations):,}; attribute/collision pairs: {len(pairs)}.",
             f"- Registered model identities: {len(registered_models)}. Physics admission covers all registered placements of {by_admission['all']}, some placements of {by_admission['some']}, and zero placements of {by_admission['none']}.",
             f"- Native scenery handles: {len(handles):,}. {summary['scenery_handles']['without_physical_registration']:,} have no physical registration. Their behavior requires evidence from another consumer.",
             f"- Authored scenery groups: {len(scenery_groups)}. {summary['scenery_handles']['handles_in_one_authored_group']:,} handles belong to one group. The group record identifies a flag-control path; the event that enables each group remains unresolved.",
             f"- Gameplay VPAK contains matching names for {summary['scenery_handles']['groups_with_gameplay_name_matches']} groups. The report retains entry names, source offsets, and literal '*' prefixes; reference strings alone do not establish activation timing.",
             f"- Unresolved registration-to-scenery joins: {len(unresolved)}.",
             f"- Bounded collision resources: {len(collisions)}; distinct keys: {len(models)}.",
             f"- Generic chunk-parser rejection regions: {len(scan['parse_coverage_failures'])}; format-aware follow-up accounts for the outer carriers (FORMAT-BOUNDARIES.md).",
             f"- Runtime-admitted placements in supplied export: {len(support)}.", '',
             '| Subsystem | Verified placements | Percent of all scenery | Unknown |',
             '| --- | ---: | ---: | ---: |']
    for name, metric in counts.items():
        lines.append(f"| {name} | {metric['verified_true']} | {metric['verified_percent']}% | {metric['unknown']} |")
    lines += ['', 'Zero verified is not evidence of zero runtime support. Rendering, effects and streaming require their own measurements.',
              'The all-scenery denominator includes roads, terrain and buildings; it must not be described as the final prop completion percentage.', '',
              'Every archetype carries explicit blocker codes. All physical pairs preserve attribute and collision records, including unknown semantics.',
              'PLACEMENT-COVERAGE.json preserves all transforms, ownership, visibility flags and complete physical registration evidence.', '']
    if summary['original_impact_event']['programs']:
        lines += ['## Impact-triggered programs', '',
                  'The original traffic cable light and hydrant transition tables contain IMPACT_1 (4867478b). The cable light references sprkdir_lg1, and the hydrant references fountain1. Native routines 6772c0, 669e30, and 669d70 gate impact notification by contact and active sequence. The original scheduling of these two programs during a BMW collision still requires measurement. See ../destruction-effects/PARTICLE-NATIVE.md and DESTRUCTION-RESOURCES.json.', '']
    lines += ['## Known implementation subset', '',
              f"Physics admission covers {len(support):,} placements and {summary['implementation_known']['physics']['registered_pairs']}/{len(physical)} registered resource pairs ({summary['implementation_known']['physics']['percent_of_registered_pairs']}%).",
              f"Existing storefront implementation covers {len(storefront_members)} placements / {len(storefront_pairs)} registered pair: original six-fragment destruction, mapped glass-shatter audio and a supported original fragment-particle subset.",
              f"Barrel detach sequences and original water emitters cover {len(barrel_members)} placements / {len(barrel_pairs)} pairs; CrashBarrel binds two fragments, WaterBarrel part actions are native no-ops. BMW impact/release audio is mapped; world/fragment material audio and matched native fidelity remain unresolved.",
              'These implemented paths are retained explicitly in implementation_known. Complete effect coverage, streaming fidelity and original-game parity remain unverified; the validation columns above must not be read as absent implementation.', '']
    lines += ['## Registered placement denominator', '',
              'Registrations are the native object-loading population, not a proven exclusion of scripted Pursuit Breakers.', '',
              '| Subsystem | Verified registrations | Percent |', '| --- | ---: | ---: |']
    for name, metric in registered_coverage.items():
        lines.append(f"| {name} | {metric['verified_true']} | {metric['verified_percent']}% |")
    lines += ['', '`render_ready` proves CPU scene assembly only. `rendered` remains unknown without observed GPU evidence.',
              'Chunk framing failures include attributes.bin, which is separately recovered by the VPAK attribute decoder; six failures are not six wholly undecoded files.', '']
    lines += ['## Scenery identity denominator', '',
              'All placements must have subsystem evidence for an identity to count in the final column. Unplaced identities are excluded from this denominator.', '',
              '| Subsystem | Any placement verified | All placements verified | Percent of placed identities |',
              '| --- | ---: | ---: | ---: |']
    for name, metric in archetype_coverage.items():
        lines.append(f"| {name} | {metric['any_placement_verified']} | {metric['all_placements_verified']} | {metric['all_placements_verified_percent']}% |")
    (out / 'COVERAGE-REPORT.md').write_text('\n'.join(lines), encoding='utf-8')
    gap_lines = ['# Registered resource-pair gaps', '',
                 'Each row is an exact original attribute/collision pair. Admission is not fidelity completion.',
                 'Blockers are conservative resource-profile facts; the remaining gate is explicitly unresolved when no exact diagnosis is available.', '',
                 '| Attribute | Collision | Original registrations | Admitted | Collision records | Implementation blockers |',
                 '| --- | --- | ---: | ---: | --- | --- |']
    for pair in physical:
        gap_lines.append(f"| `{pair['attribute_key']}` | `{pair['collision_key']}` | {pair['registration_count']} | {pair['admitted_placements']} | {pair['collision_record_counts']} | {', '.join(pair['implementation_blockers']) or 'No admission gap; fidelity remains unvalidated'} |")
    (out / 'REGISTERED-RESOURCE-GAPS.md').write_text('\n'.join(gap_lines) + '\n', encoding='utf-8')
    print(json.dumps(summary, indent=2))


if __name__ == '__main__':
    main()
