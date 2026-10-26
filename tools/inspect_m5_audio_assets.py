"""Bounded, read-only original vehicle audio inventory and VPAK references.

Does not choose BMW audio by filename: preserves default pvehicle references,
separately named BMW engineaudio records, and their actual relocated strings.
Does not export original PCM. Runtime audio selection remains a native-code task.
"""
import argparse
import ast
import hashlib
import json
from pathlib import Path
import struct


def word(data, offset):
    if offset < 0 or offset + 4 > len(data):
        raise ValueError('Audio metadata offset outside input')
    return struct.unpack_from('<I', data, offset)[0]


def identity(path):
    data = path.read_bytes()
    return data, dict(source=str(path.resolve()), bytes=len(data),
                      sha256=hashlib.sha256(data).hexdigest())


def gin(path):
    data, result = identity(path)
    if data[:8] != b'Gnsu20\0\0':
        raise ValueError('Unsupported GIN header')
    count_a, count_b, samples, rate = struct.unpack_from('<4I', data, 16)
    start = 32 + (count_a + count_b + 2) * 4
    size = ((samples + 31) // 32) * 19
    if start + size > len(data) or count_a > 65536 or count_b > 65536:
        raise ValueError('Invalid GIN table/sample bounds')
    a = list(struct.unpack_from('<' + str(count_a + 1) + 'I', data, 32))
    b = list(struct.unpack_from('<' + str(count_b + 1) + 'I', data, 32 + (count_a + 1) * 4))
    result.update(magic='Gnsu20', encoding='EA-XAS v0', channels=1,
                  min_rpm=struct.unpack_from('<f', data, 8)[0],
                  max_rpm=struct.unpack_from('<f', data, 12)[0],
                  sample_rate=rate, samples=samples, duration_seconds=samples/rate,
                  sample_data_offset=start, compressed_sample_bytes=size,
                  rpm_to_sample_positions=a, cycle_to_sample_positions=b,
                  rpm_map_direction='increasing' if a[-1] >= a[0] else 'decreasing',
                  ordinary_pcm_loop=None,
                  note='Native Ginsu synthesizer selects grains from both seek maps; whole-ramp looping is not native playback.')
    return result


def bank(path):
    data, result = identity(path)
    if data[:4] != b'ABKC':
        raise ValueError('Unsupported ABK')
    start = word(data, 32)
    if data[start:start+6] != b'BNKl\x05\0':
        raise ValueError('Unsupported embedded BNKl')
    count = struct.unpack_from('<H', data, start+6)[0]
    entries = []
    for index in range(count):
        entry = start + 20 + index * 4
        offset = word(data, entry)
        if not offset:
            continue
        header = entry + offset
        if data[header:header+4] != b'PT\0\0':
            raise ValueError('Unsupported PT platform')
        cursor, patches = header+4, {}
        for _ in range(128):
            tag = data[cursor]
            cursor += 1
            if tag == 255:
                break
            if tag in (252, 253):
                continue
            size = data[cursor]
            cursor += 1
            if size > 4:
                raise ValueError('Unsupported extended patch')
            patches[tag] = int.from_bytes(data[cursor:cursor+size], 'big')
            cursor += size
        else:
            raise ValueError('PT header not terminated')
        rate, samples = patches.get(0x84, 22050), patches[0x85]
        entries.append(dict(index=index, header_file_offset=header,
            sample_rate=rate, channels=patches.get(0x82, 1),
            platform=0, version=patches.get(0x80),
            codec2=patches.get(0xa0, 10), encoding='EA-XA version2 with PCM escape blocks',
            samples=samples, duration_seconds=samples/rate,
            sample_data_offset=start + patches[0x88],
            loop_half_open=[patches.get(0x86, 0), patches[0x87]+1] if 0x87 in patches else None,
            patches={f'0x{k:02x}': v for k, v in patches.items()}))
    modules = []
    cursor = word(data, 28)
    module_count = struct.unpack_from('<H', data, 10)[0]
    for index in range(module_count):
        players = data[cursor+0x24]
        controllers = data[cursor+0x27]
        module_data = word(data, cursor+0x2c)
        tables = []
        for player in range(players):
            relative = word(data, cursor+0x3c+player*4)
            table = word(data, module_data+relative+4)
            count = word(data, table)
            if count > 4096 or table+4+count*12 > len(data):
                raise ValueError('ABKC sound table bounds')
            tables.append(dict(player_index=player, player_relative=relative,
                table_file_offset=table,
                entries=[dict(type=data[table+4+i*12], priority=data[table+5+i*12],
                    bank_sample_or_stream_offset=word(data, table+8+i*12),
                    loop_stream_offset=word(data, table+12+i*12)) for i in range(count)]))
        modules.append(dict(index=index, table_file_offset=cursor, module_data_offset=module_data,
            players=players, class_controllers=controllers, sound_tables=tables))
        cursor += 0x3c+(players+controllers)*4
    result.update(container='ABKC + embedded BNKl v5', bank_offset=start,
                  samples=entries, modules=modules,
                  controller_semantics='Unresolved here; raw sound tables do not prove event selection.')
    return result


def attributes(path):
    data, result = identity(path)
    if data[:8] != b'VPAK\x01\0\0\0':
        raise ValueError('Unsupported VPAK')
    a_start, v_start = word(data, 28), word(data, 32)
    a = data[a_start:a_start+word(data, 20)]
    v = data[v_start:v_start+word(data, 24)]
    reloc, cursor = {}, 0
    while cursor < len(v):
        total = word(v, cursor+4)
        if total < 8 or cursor+total > len(v):
            raise ValueError('VLT chunk bounds')
        if v[cursor:cursor+4] == b'NrtP':
            section = None
            for p in range(cursor+8, cursor+total, 12):
                slot, flags, target = struct.unpack_from('<III', v, p)
                if flags & 65535 == 2:
                    section = flags >> 16
                elif flags & 65535 == 3:
                    reloc[section, slot] = (flags >> 16, target)
        cursor += total
    module = ast.parse(Path(__file__).with_name('probe_bmw_assembly.py').read_text())
    namespace = {'struct': struct}
    exec(compile(ast.Module(body=[n for n in module.body if isinstance(n, ast.FunctionDef)
        and n.name == 'vlt_hash'], type_ignores=[]), 'native-vlt-hash', 'exec'), namespace)
    h = namespace['vlt_hash']

    def record(node, cls):
        p = v.find(struct.pack('<II', node, cls))
        if p < 0 or v.find(struct.pack('<II', node, cls), p+1) >= 0:
            raise ValueError('Missing/ambiguous vehicle audio record')
        sec, layout = reloc[0, p+28]
        if sec != 1:
            raise ValueError('Unexpected layout section')
        fields = []
        count, prefix = word(v, p+12), word(v, p+24)
        for at in range(p+32+prefix*4, p+32+prefix*4+count*12, 12):
            target = reloc.get((0, at+4))
            fields.append(dict(hash=f'0x{word(v,at):08x}', immediate=f'0x{word(v,at+4):08x}',
                target_a=target[1] if target and target[0] == 1 else None,
                target_preview_hex=a[target[1]:target[1]+64].hex(' ') if target and target[0] == 1 else None,
                target_preview_f32=[repr(x) for x in struct.unpack_from('<16f', a, target[1])]
                    if target and target[0] == 1 else None,
                preview_note='64-byte lookahead; actual field size must be read from schema, not inferred from preview.'))
        return dict(node=f'0x{node:08x}', cls=f'0x{cls:08x}', record_v=p,
                    record_file=v_start+p, layout_a=layout, layout_file=a_start+layout,
                    fields=fields)
    pvehicles = []
    for name in ['bmwm3gtre46', 'bmwm3gtr']:
        rec = record(h(name), 0x4a97ec8f)
        field = next(f for f in rec['fields'] if f['hash'] == '0x50eab0e6')
        target = field['target_a']
        count, capacity, stride = struct.unpack_from('<HHI', a, target)
        if (count, capacity, stride) != (1, 1, 12):
            raise ValueError('Unexpected BMW engineaudio ref array')
        refs = list(struct.unpack_from('<III', a, target+8))
        rec.update(name=name, engine_audio_array_a=target,
                   engine_audio_refs=[f'0x{x:08x}' for x in refs])
        pvehicles.append(rec)
    engine_records = []
    def inherited_scalar(node, field, cls=0x50eab0e6):
        seen = set()
        while node and node not in seen:
            seen.add(node)
            rec = record(node, cls)
            matches = [f for f in rec['fields'] if f['hash'] == f'0x{field:08x}']
            if matches:
                item = matches[0]
                value = word(a, item['target_a']) if item['target_a'] is not None else int(item['immediate'], 16)
                return dict(source_node=f'0x{node:08x}', u32=f'0x{value:08x}',
                    f32_interpretation=repr(struct.unpack('<f', struct.pack('<I', value))[0]))
            node = word(v, rec['record_v']+8)
        raise ValueError('Missing/cyclic inherited audio scalar')
    for name in ['tvr_cerb', 'bmw_m3_e', 'bmw_m3_c', 'bmw_m3_a']:
        rec = record(h(name), 0x50eab0e6)
        layout = rec['layout_a']
        strings = {}
        for relative in [0xc, 0x1c, 0x2c, 0x3c]:
            sec, target = reloc[1, layout+relative]
            if sec != 1:
                raise ValueError('Unexpected string relocation section')
            end = a.find(b'\0', target)
            if end < 0:
                raise ValueError('Unterminated relocated engine audio string')
            strings[f'0x{relative:02x}'] = dict(value=a[target:end].decode('ascii'),
                target_a=target, target_file=a_start+target)
        rec.update(name=name, relocated_strings=strings,
                   layout_words=[f'0x{x:08x}' for x in struct.unpack_from('<41I', a, layout)],
                   layout_f32_interpretation=[dict(offset=f'0x{i*4:02x}', value=repr(value))
                       for i, value in enumerate(struct.unpack_from('<41f', a, layout))],
                   resolved_sparse_fields={f'0x{field:08x}': inherited_scalar(h(name), field)
                       for field in [0x38afe02e, 0xe3836473]})
        engine_records.append(rec)
    schema_record = v.find(struct.pack('<III', 0x50eab0e6, 0x62, 0x28))
    if schema_record < 0:
        raise ValueError('Missing original engineaudio schema')
    schema_section, schema = reloc[0, schema_record+12]
    if schema_section != 1:
        raise ValueError('Unsupported engineaudio schema section')
    schema_fields = []
    for offset in range(schema, schema+40*16, 16):
        key, typ, layout, stride, count, flags = struct.unpack_from('<IIHHHH', a, offset)
        schema_fields.append(dict(hash=f'0x{key:08x}', value_type=f'0x{typ:08x}',
            layout_offset=f'0x{layout:02x}', stride=stride, count=count, flags=f'0x{flags:04x}'))
    result.update(pvehicles=pvehicles, engine_audio_records=engine_records,
        fallback_surface_audio=dict(node='0x90a4d09a', cls='0xfb111fef', field='0xd377b339',
            record=record(0x90a4d09a, 0xfb111fef),
            resolved_value=inherited_scalar(0x90a4d09a, 0xd377b339, 0xfb111fef),
            limitation='Same existing physics fallback material; per-triangle original road-material identity remains a host adapter.'),
        engine_audio_schema=dict(record_v=schema_record, table_a=schema,
                                 layout_bytes=word(v, schema_record+16), fields=schema_fields),
        selection_warning='Both BMW pvehicle arrays have one element referencing tvr_cerb. Verified executable init4c9cb0→selector4d5a90→arraycount4d21f0→4d5a10 clampsindex tocount−1=0→cache214. Ordinary BMW selection is therefore tvr_cerb. Globals914618/914620 are dynamic resource-selection array data/count, not a proven debug override. The owner-specific first-resident-key substitution at4b9cd0 is not emulated; its active key in the recording was not observed.')
    return result


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--game-root', type=Path,
        default=Path('D:/NFS MW/Need for Speed Most Wanted 2005'))
    parser.add_argument('--output', type=Path, default=Path('analysis/m5/vehicle-audio-assets.json'))
    args = parser.parse_args()
    sound = args.game_root / 'SOUND'
    mapping = attributes(args.game_root / 'GLOBAL/ATTRIBUTES.BIN')
    engine_names = sorted({ref['value'] for r in mapping['engine_audio_records']
        for off, ref in r['relocated_strings'].items() if off != '0x3c'})
    engine_assets = [gin(sound/'ENGINE'/name) if name.lower().endswith('.gin')
        else bank(sound/'ENGINE'/name) for name in engine_names]
    skid_assets = [bank(path) for path in sorted((sound/'SKIDS').glob('*.abk'))]
    inventory = [dict(relative=str(path.relative_to(args.game_root)), bytes=path.stat().st_size)
        for directory in ['ENGINE', 'SKIDS', 'SHIFTING', 'TURBO', 'NOS', 'IG_GLOBAL', 'EVT_SYS']
        for path in sorted((sound/directory).glob('*')) if path.is_file()]
    result = dict(attributes=mapping, relevant_assets=engine_assets+skid_assets,
        directory_inventory=inventory,
        format_sources=['https://github.com/vgmstream/vgmstream/blob/master/src/meta/gin.c',
            'https://github.com/vgmstream/vgmstream/blob/master/src/coding/ea_xas_decoder.c',
            'https://github.com/vgmstream/vgmstream/blob/master/src/meta/ea_schl.c',
            'https://github.com/vgmstream/vgmstream/blob/master/src/meta/ea_schl_abk.c',
            'https://github.com/vgmstream/vgmstream/blob/master/src/coding/ea_xa_decoder.c'],
        limitations=['Asset framing is verified against original bytes and public compatible-decoder sources.',
            'No original audio asset modified; no unrelated sample export.',
            'No static asset inventory proves runtime event activation, vehicle selection, gain, pitch, or mixing.'])
    args.output.write_text(json.dumps(result, indent=2)+'\n', encoding='utf8')
    print(json.dumps(dict(output=str(args.output), inventory_files=len(inventory),
        detailed_assets=len(result['relevant_assets']), attribute_sha256=mapping['sha256'])))


if __name__ == '__main__':
    main()
