"""Read-only M6.3 attribute inventory. Raw fields do not imply physical semantics."""
import argparse
import json
import re
import struct
from pathlib import Path
from inspect_m5_audio_mapping import carrier, load_hash, word


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--game-root', type=Path, default=Path('D:/NFS MW/Need for Speed Most Wanted 2005'))
    parser.add_argument('--output', type=Path, default=Path('analysis/m6.3/attributes/inventory.json'))
    args = parser.parse_args()
    data, a, v, rel, identity = carrier(args.game_root / 'GLOBAL/attributes.bin')
    h = load_hash()
    names = {}
    for match in re.finditer(rb'[A-Za-z_][A-Za-z0-9_]{2,}', a):
        name = match.group().decode('ascii')
        names.setdefault(h(name), set()).add(name)
    # Established class names, not guesses for unknown attribute names.
    names.setdefault(h('rigidbodyspecs'), set()).add('rigidbodyspecs')

    def label(key):
        return {'key': f'{key:08x}', 'candidate_names': sorted(names.get(key, []))}

    def link_value(target, length=32):
        if target is None:
            return None
        section, offset = target
        buf = [v, a][section]
        return {'section': section, 'offset': offset,
                'file_offset': [identity['v_start'], identity['a_start']][section] + offset,
                'raw_preview_hex': buf[offset:offset + length].hex(' ')}

    # Relocated record layout slots, validated against the retained record shape.
    records = []
    class_keys = {h('smackable'), h('rigidbodyspecs')}
    effect_names = {'cone_hit_car', 'cone_hit_world', 'smackable_break', 'smackable_hit_car',
                   'smackable_hit_world', 'chlkfence_hit_car', 'chlkfence_hit_world',
                   'mtl_fence_hit_car', 'mtl_fence_hit_world'}
    effect_keys = {h(n) for n in effect_names}
    for (section, slot), target in sorted(rel.items()):
        p = slot - 28
        if section != 0 or p < 0 or p + 32 > len(v):
            continue
        key, cls, parent, count, zero, count2, prefix, placeholder = struct.unpack_from('<8I', v, p)
        if cls not in class_keys and key not in effect_keys:
            continue
        if zero != 0 or count != count2 or count > 256 or prefix > 256 or placeholder != 0xeffecadd:
            continue
        start = p + 32 + prefix * 4
        if start + count * 12 > len(v):
            raise ValueError('record fields outside VLT')
        fields = []
        for off in range(start, start + count * 12, 12):
            fkey, immediate, flags = struct.unpack_from('<III', v, off)
            target_field = rel.get((0, off + 4))
            field = {**label(fkey), 'immediate': f'{immediate:08x}', 'flags': f'{flags:08x}',
                     'target': link_value(target_field, 64)}
            if target_field and flags & 0x20000:
                sec, at = target_field
                buf = [v, a][sec]
                n, capacity, stride = struct.unpack_from('<HHI', buf, at)
                if n > capacity or n > 1024 or stride > 1024 or at+8+n*stride > len(buf):
                    raise ValueError('array field outside carrier')
                array = {'count': n, 'capacity': capacity, 'stride': stride,
                         'raw_hex': buf[at+8:at+8+n*stride].hex(' ')}
                if stride == 32:
                    array['rows'] = [{'reference_0_class': label(word(buf, at+8+i*stride)),
                                     'reference_0_node': label(word(buf, at+12+i*stride)),
                                     'reference_1_class': label(word(buf, at+20+i*stride)),
                                     'reference_1_node': label(word(buf, at+24+i*stride)),
                                     'raw_float_18': struct.unpack_from('<f',buf,at+32+i*stride)[0],
                                     'raw_float_1c': struct.unpack_from('<f',buf,at+36+i*stride)[0]}
                                    for i in range(n)]
                field['array'] = array
            fields.append(field)
        layout_size = 32 if cls == h('smackable') else 156 if cls == h('rigidbodyspecs') else 16
        row = {**label(key), 'class': label(cls), 'parent': label(parent),
               'record_v_offset': p, 'record_file_offset': identity['v_start'] + p,
               'layout': link_value(target, layout_size), 'fields': fields}
        if cls == h('smackable'):
            sec, at = target
            buf = [v, a][sec]
            row['layout_raw'] = {'words': [f'{word(buf, at+i):08x}' for i in range(0, 32, 4)],
                'float_at_14': struct.unpack_from('<f', buf, at+20)[0],
                'float_at_18': struct.unpack_from('<f', buf, at+24)[0],
                'bytes_at_1c': list(buf[at+28:at+32])}
        records.append(row)
    # Exact schema location from matching class header and its relocated table.
    schemas = []
    for cls in sorted(class_keys | {0xebcee74c}):
        needle = struct.pack('<I', cls)
        for p in range(0, len(v)-32, 4):
            if v[p:p+4] != needle or (0, p+12) not in rel:
                continue
            count = word(v, p+8)
            if not 0 < count < 256:
                continue
            sec, at = rel[0, p+12]
            buf = [v, a][sec]
            if at + count*16 > len(buf):
                raise ValueError('class schema outside carrier')
            fields = []
            for offset in range(at, at+count*16, 16):
                key, ty, layout_offset, size, raw_0c, flags = struct.unpack_from('<IIHHHH', buf, offset)
                fields.append({**label(key), 'type': label(ty), 'layout_offset': layout_offset,
                               'size': size, 'raw_u16_0c': raw_0c, 'flags': f'{flags:04x}'})
            schemas.append({'class': label(cls), 'record_v_offset': p, 'fields': fields})
    report = {'source': identity, 'method': 'VPAK relocated records and schema tables; candidate names are original A-section printable strings with matching VLT hash.',
              'limitations': ['Name matches alone do not prove behavior or placement ownership.',
                  'Raw layout values and schema offsets require native consumers for semantic interpretation.',
                  'No audio playback, effect resource decoding, runtime observation, or original-world placement join is established.'],
              'schemas': schemas, 'records': records}
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(report, indent=2), encoding='utf-8')
    print(json.dumps({'records': len(records), 'smackable_records': sum(r['class']['key']==f'{h("smackable"):08x}' for r in records), 'schemas': len(schemas), 'output': str(args.output)}))


if __name__ == '__main__':
    main()
