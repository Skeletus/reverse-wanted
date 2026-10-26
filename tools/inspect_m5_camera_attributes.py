"""Checked, read-only original camerainfo/ECAR reference extraction.

Reuses the existing native-confirmed VLT hash function without executing the
asset-assembly probe. Array semantics remain separate from the raw asset data.
"""
import argparse
import ast
import hashlib
import json
from pathlib import Path
import struct


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--game-root', type=Path, default=Path('D:/NFS MW/Need for Speed Most Wanted 2005'))
    parser.add_argument('--output', type=Path, default=Path('analysis/m5/chase-camera-attributes.json'))
    args = parser.parse_args()
    module = ast.parse(Path(__file__).with_name('probe_bmw_assembly.py').read_text())
    namespace = {'struct': struct}
    functions = [n for n in module.body if isinstance(n, ast.FunctionDef) and n.name == 'vlt_hash']
    if len(functions) != 1:
        raise ValueError('Native hash source changed')
    exec(compile(ast.Module(body=functions, type_ignores=[]), 'native-vlt-hash', 'exec'), namespace)
    name_hash = namespace['vlt_hash']
    if name_hash('default') != 0xeec2271a or name_hash('camerainfo') != 0x93c171e4:
        raise ValueError('Native hash identity')
    source = args.game_root / 'GLOBAL/ATTRIBUTES.BIN'
    data = source.read_bytes()
    if len(data) > 64 * 1024 * 1024 or data[:8] != b'VPAK\x01\x00\x00\x00':
        raise ValueError('Unsupported VPAK')
    word = lambda blob, offset: struct.unpack_from('<I', blob, offset)[0]
    a_start, v_start = word(data, 28), word(data, 32)
    a = data[a_start:a_start+word(data, 20)]
    v = data[v_start:v_start+word(data, 24)]
    if len(a) != word(data, 20) or len(v) != word(data, 24):
        raise ValueError('VPAK section bounds')
    relocations = {}
    cursor = 0
    while cursor < len(v):
        total = word(v, cursor+4)
        if total < 8 or cursor+total > len(v):
            raise ValueError('VLT chunk bounds')
        if v[cursor:cursor+4] == b'NrtP':
            if (total-8) % 12:
                raise ValueError('Relocation stride')
            section = None
            for p in range(cursor+8, cursor+total, 12):
                slot, flags, target = struct.unpack_from('<III', v, p)
                if flags & 65535 == 2:
                    section = flags >> 16
                elif flags & 65535 == 3:
                    key = (section, slot)
                    if key in relocations:
                        raise ValueError(f'Duplicate relocation {key}')
                    relocations[key] = (flags >> 16, target)
        cursor += total

    def resolve(slot, size):
        if word(v, slot) != 0xeffecadd:
            raise ValueError('Unexpected pointer placeholder')
        target_section, target = relocations[(0, slot)]
        if target_section != 1 or target+size > len(a):
            raise ValueError('Unexpected pointer destination')
        return target

    def class_records(cls):
        records = {}
        cursor = 0
        while True:
            cursor = v.find(struct.pack('<I', cls), cursor)
            if cursor < 0:
                break
            record = cursor-4
            cursor += 4
            if record < 0 or record+32 > len(v) or word(v, record+28) != 0xeffecadd:
                continue
            count, prefix = word(v, record+12), word(v, record+24)
            if count > 1024 or prefix > 1024 or record+32+prefix*4+count*12 > len(v):
                continue
            key = word(v, record)
            if key in records:
                raise ValueError('Duplicate class record')
            fields = {}
            for p in range(record+32+prefix*4, record+32+prefix*4+count*12, 12):
                field = word(v, p)
                if field in fields:
                    raise ValueError('Duplicate record field')
                fields[field] = p
            records[key] = dict(record=record, parent=word(v, record+8), fields=fields,
                                layout=resolve(record+28, 1))
        return records

    camera_class, ecar_class = name_hash('camerainfo'), name_hash('ecar')
    cameras, cars = class_records(camera_class), class_records(ecar_class)
    known_names = {name_hash(n): n for n in ['default', 'bumper', 'hood', 'close', 'far',
        'superfar', 'drift', 'pursuit', 'bmwm3gtre46_hood', 'bmwm3gtr_hood', 'bmwm3gtr', 'bmwm3gtre46']}
    # Original schema describes nine fields in16-byte entries at the class
    # descriptor's relocated table. These hashes are preserved without guessing
    # their spelling. The runtime consumer, not asset plausibility, gives units.
    descriptor = v.find(struct.pack('<III', camera_class, 0x5c, 9))
    if descriptor < 0 or v.find(struct.pack('<III', camera_class, 0x5c, 9), descriptor+1) >= 0:
        raise ValueError('Camerainfo class descriptor identity')
    if word(v, descriptor+16) != 0x78:
        raise ValueError('Camerainfo layout size')
    schema = resolve(descriptor+12, 9*16)
    schema_fields = []
    for p in range(schema, schema+9*16, 16):
        key, value_type, offset, stride, count, flags = struct.unpack_from('<IIHHHH', a, p)
        schema_fields.append(dict(hash=f'0x{key:08x}', value_type=f'0x{value_type:08x}',
            layout_offset=f'0x{offset:02x}', stride=stride, count=count, flags=f'0x{flags:04x}'))

    def profile(key):
        rec = cameras[key]
        layout = rec['layout']
        if layout+0x78 > len(a):
            raise ValueError('Camera layout bounds')
        arrays = {}
        for offset in range(0, 0x60, 0x10):
            if struct.unpack_from('<HHI', a, layout+offset) != (2, 2, 4):
                raise ValueError('Unexpected camera float array')
            values = struct.unpack_from('<ff', a, layout+offset+8)
            arrays[f'0x{offset+8:02x}'] = dict(values=list(values),
                raw_u32=[f'0x{word(a,layout+offset+8+i*4):08x}' for i in range(2)])
        for offset in [0x64, 0x6e]:
            if struct.unpack_from('<HHI', a, layout+offset) != (2, 2, 1):
                raise ValueError('Unexpected camera byte array')
            arrays[f'0x{offset+8:02x}'] = dict(values=list(a[layout+offset+8:layout+offset+10]))
        return dict(hash=f'0x{key:08x}', name_hash_match=known_names.get(key),
            parent_hash=f"0x{rec['parent']:08x}",
            record_v=f"0x{rec['record']:x}", record_file=f"0x{v_start+rec['record']:x}",
            layout_a=f'0x{layout:x}', layout_file=f'0x{a_start+layout:x}',
            arrays=arrays, scalar_0x60_u32=f'0x{word(a,layout+0x60):08x}')

    def inherited_field(car, field):
        chain, seen = [], set()
        while car:
            if car in seen or car not in cars:
                raise ValueError('Unresolved/cyclic ECAR inheritance')
            seen.add(car)
            chain.append(f'0x{car:08x}')
            rec = cars[car]
            if field in rec['fields']:
                at = rec['fields'][field]
                target = resolve(at+4, 12)
                cls, node, unknown = struct.unpack_from('<III', a, target)
                if cls != camera_class or unknown != 0:
                    raise ValueError('Unexpected camerainfo AttribRef')
                return dict(inheritance_chain=chain, source_ecar_hash=f'0x{car:08x}',
                    field_record_v=f'0x{at:x}', attribref_a=f'0x{target:x}',
                    attribref_file=f'0x{a_start+target:x}',
                    profile=profile(node))
            car = rec['parent']
        raise ValueError('Missing inherited camera ref')

    getters = [(0,'0x467d70',0x585517f3),(1,'0x467df0',0xd74c1435),
        (2,'0x467d90',0x0c2da793),(3,'0x467dd0',0xccf03cb3),
        (4,'0x467e30',0x10204a90),(5,'0x467db0',0x4b675dc8),
        (6,'0x467e10',0xd76a6fad)]
    output = dict(source=str(source.resolve()), sha256=hashlib.sha256(data).hexdigest(),
        method='Native-confirmed VLT hash; section-qualified NrtP relocation; original ECAR parent traversal; original camerainfo schema and packed arrays checked. Hash-matched names are dictionary matches, not stored plaintext. No video-derived world-space calibration.',
        evidence='analysis/m5/chase-camera-native-chase/0x4713c0.txt; getter assembly467d70/df0/d90/dd0/e30/db0/e10; existing M1 attribute relocation/hash evidence',
        camera_class=dict(name_hash_match='camerainfo', hash=f'0x{camera_class:08x}',
            descriptor_v=f'0x{descriptor:x}', schema_a=f'0x{schema:x}',
            layout_size=0x78, schema_fields=schema_fields),
        parameter_status={
            '0x08':'Float copied to camera state+dc; semantic dependency unresolved.',
            '0x18':'Float copied to camera state+d4; semantic dependency unresolved.',
            '0x28':'Signed distance-like offset divided by positive camera state+c4, then copied to+cc. Exact upstream size factor must be recovered.',
            '0x38':'FOV angle converted through65536/360 into short camera state+d8. Confirmed downstream47cf00 scalarfilter84 ->47d3c0 half-angle projection path. Horizontal/vertical/aspect adaptation still requires explicit renderer evidence.',
            '0x48':'Float copied to camera state+d0; height-like values, exact world transformation must be recovered.',
            '0x58':'Pitch angle converted through65536/360 into short camera state+ca. Confirmed47cf00 ->45db30sin/45dbf0cos ->targetheight +=tan(pitch)*distance.',
            '0x6c':'Byte copied to camera state+e0. Recovered downstream flag enables acceleration-derived up-vector from five-frame averaged camera-response weights.',
            '0x76':'Second byte array; not read by investigated4713c0.',
            '0x60':'Scalar field, not read by investigated4713c0.'},
        array_index_rule='Index0 ordinarily; index1 iff native6bf530 returns3. This is an environment/state gate, not a speed sample index.',
        bmw={name:[dict(index=index,getter=getter,field_hash=f'0x{field:08x}',
                **inherited_field(name_hash(name),field)) for index,getter,field in getters]
                for name in ['bmwm3gtre46','bmwm3gtr']},
        fallback=profile(name_hash('default')),
        all_camera_profiles=[profile(k) for k in cameras])
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(output, indent=2)+'\n')
    print(json.dumps(dict(camera_profiles=len(cameras), ecar_records=len(cars),
        output=str(args.output), race_camera_profiles=[r['profile']['name_hash_match'] for r in output['bmw']['bmwm3gtre46']])))


if __name__ == '__main__':
    main()
