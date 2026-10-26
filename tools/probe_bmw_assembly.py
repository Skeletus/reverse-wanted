"""Read-only BMW assembly observations, never inferred transforms applied."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import struct

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('game_root', type=Path)
p.add_argument('output', type=Path)
a = p.parse_args()
source = a.game_root / 'CARS/BMWM3GTR/GEOMETRY.BIN'
b = source.read_bytes()
assert len(b) < 64 * 1024 * 1024

def walk(start, end, depth=0):
    assert depth <= 10
    while start < end:
        assert start + 8 <= end
        ident, size = struct.unpack_from('<II', b, start)
        stop = start + 8 + size
        assert stop <= end
        yield dict(offset=start, payload=start+8, end=stop, ident=ident, depth=depth)
        if ident & 0x80000000:
            yield from walk(start+8, stop, depth+1)
        start = stop

rows = list(walk(0, len(b)))
solids = []
triangles = {}
for s in (x for x in rows if x['ident'] == 0x80134010):
    children = [x for x in rows if s['offset'] < x['offset'] < s['end']]
    header = next(x for x in children if x['ident'] == 0x134011)
    hp = (header['payload'] + 15) & ~15
    name = b[hp+160:header['end']].split(b'\0')[0].decode('ascii')
    if not name.endswith('_A'):
        continue
    vertex = next(x for x in children if x['ident'] == 0x134b01)
    points = [struct.unpack_from('<3f', b, off) for off in range((vertex['payload']+127)&~127, vertex['end'], 36)]
    mesh_header = next(x for x in children if x['ident'] == 0x134900)
    mhp = (mesh_header['payload']+15)&~15
    index_count = struct.unpack_from('<I', b, mhp+44)[0]
    index_chunk = next(x for x in children if x['ident'] == 0x134b03)
    ip = (index_chunk['payload']+15)&~15
    assert ip + index_count*2 <= index_chunk['end'] and index_count % 3 == 0
    indices = struct.unpack_from('<'+str(index_count)+'H', b, ip)
    assert all(i < len(points) for i in indices)
    triangles[name] = [tuple(points[i] for i in indices[q:q+3]) for q in range(0, index_count, 3)]
    material_bounds = []
    if name.endswith('FRONT_TIRE_A'):
        mc = next(x for x in children if x['ident'] == 0x134b02)
        names = [b[x['payload']:x['end']].split(b'\0')[0].decode('ascii') for x in children if x['ident'] == 0x134c02]
        cursor = 0
        vp = (vertex['payload']+127)&~127
        for i, off in enumerate(range((mc['payload']+15)&~15, mc['end'], 104)):
            count = struct.unpack_from('<I', b, off+60)[0]
            assert cursor+count <= len(points)
            values = [struct.unpack_from('<6f', b, vp+36*j) for j in range(cursor, cursor+count)]
            material_bounds.append(dict(name=names[i], vertex_count=count,
                                        bounds_min=[min(v[j] for v in values) for j in range(3)],
                                        bounds_max=[max(v[j] for v in values) for j in range(3)],
                                        mean_normal_y=sum(v[4] for v in values)/count))
            cursor += count
    markers = []
    for c in (x for x in children if x['ident'] == 0x13401a):
        first = (c['payload']+15)&~15
        assert (c['end']-first) % 80 == 0
        for off in range(first, c['end'], 80):
            markers.append(dict(file_offset=off, key=f'0x{struct.unpack_from("<I", b, off)[0]:08x}',
                                unknown12=b[off+4:off+16].hex(), matrix=list(struct.unpack_from('<16f', b, off+16))))
    solids.append(dict(name=name, offset=s['offset'], header_offset=hp, vertex_count=len(points),
                       bounds_min=[min(v[i] for v in points) for i in range(3)],
                       bounds_max=[max(v[i] for v in points) for i in range(3)],
                       raw_header_matrix=list(struct.unpack_from('<16f', b, hp+64)), markers=markers,
                       tire_material_bounds=material_bounds))

def canonical_triangle(t):
    return tuple(sorted(tuple(round(f, 7) for f in p) for p in t))
base_triangles = Counter(canonical_triangle(t) for t in triangles['BMWM3GTR_BASE_A'])
window_comparison = []
combined_windows = Counter()
for name, tris in triangles.items():
    if 'KIT00' in name and 'WINDOW_A' in name:
        current = Counter(canonical_triangle(t) for t in tris)
        combined_windows += current
        window_comparison.append(dict(name=name, triangles=len(tris), matching_base=sum((current & base_triangles).values())))
overlap = dict(method='Triangle position multiset, vertex order ignored, rounded to seven decimal places',
               base_triangles=sum(base_triangles.values()), individual_window_triangles=sum(combined_windows.values()),
               matched_triangles=sum((base_triangles & combined_windows).values()), windows=window_comparison)
result = dict(source=str(source), sha256=hashlib.sha256(b).hexdigest(), solids=solids, base_window_overlap=overlap,
              native_record_framing=dict(function='0x5070e0', evidence='ev_d92de46ffed39f18a0d07dfba0062641e1f2c1b534e7aec77b9768f8ab5dd8c5',
                                         chunk='0x0013401a', alignment=16, stride=80),
              limitations=['+0x40 header field semantics are unresolved; not applied to already coherent stored positions.',
                           'Marker key and matrix interpretations are empirical; marker consumer not yet traced.',
                           'A suffix selection is a viewer policy pending native LOD selection proof.',
                           'Tire and brake positions are local to each wheel; anchors not present among these markers.'])
a.output.parent.mkdir(parents=True, exist_ok=True)
a.output.write_text(json.dumps(result, indent=2), encoding='utf8')
print(json.dumps({'a_solids':len(solids), 'marker_count':sum(len(x['markers']) for x in solids)}))

# Native 0x4549b0 lowercases names; 0x454a0a initializes EAX to abcdef00;
# 0x4517c0 implements this unsigned 32-bit recurrence.
def vlt_hash(name):
    data = name.lower().encode('ascii')
    if not data:
        return 0
    mask = 0xffffffff
    def mix(x, y, z):
        x = ((x-y-z)&mask) ^ (z>>13)
        y = ((y-z-x)&mask) ^ ((x<<8)&mask)
        z = ((z-x-y)&mask) ^ (y>>13)
        x = ((x-y-z)&mask) ^ (z>>12)
        y = ((y-z-x)&mask) ^ ((x<<16)&mask)
        z = ((z-x-y)&mask) ^ (y>>5)
        x = ((x-y-z)&mask) ^ (z>>3)
        y = ((y-z-x)&mask) ^ ((x<<10)&mask)
        z = ((z-x-y)&mask) ^ (y>>15)
        return x, y, z
    x = y = 0x9e3779b9
    z = 0xabcdef00
    pos = 0
    while len(data)-pos >= 12:
        aa, bb, cc = struct.unpack_from('<3I', data, pos)
        x, y, z = mix((x+aa)&mask, (y+bb)&mask, (z+cc)&mask)
        pos += 12
    z = (z+len(data))&mask
    for i, v in enumerate(data[pos:]):
        if i < 4:
            x = (x+(v << (8*i)))&mask
        elif i < 8:
            y = (y+(v << (8*(i-4))))&mask
        else:
            z = (z+(v << (8*(i-7))))&mask
    return mix(x, y, z)[2]

assert vlt_hash('default') == 0xeec2271a
assert vlt_hash('BMWM3GTR') == 0xcd88083f
attributes_path = a.game_root / 'GLOBAL/attributes.bin'
attributes = attributes_path.read_bytes()
assert len(attributes) < 64*1024*1024
assert attributes[:4] == b'VPAK'
entry_count = struct.unpack_from('<I', attributes, 4)[0]
assert entry_count == 1
_, a_size, b_size, a_start, b_start = struct.unpack_from('<5I', attributes, 16)
assert a_start+a_size <= len(attributes) and b_start+b_size <= len(attributes)
part_a = attributes[a_start:a_start+a_size]
part_b = attributes[b_start:b_start+b_size]
needle = struct.pack('<2I', vlt_hash('bmwm3gtr'), 0xa5b543b7)
record = part_b.find(needle)
assert record >= 0 and part_b.find(needle, record+1) == -1
source_slot = record+0x1c
assert struct.unpack_from('<I', part_b, source_slot)[0] == 0xeffecadd
relocations = []
relocation_map = {}
pos = 0
while pos < len(part_b):
    tag, total = struct.unpack_from('<4sI', part_b, pos)
    assert total >= 8 and pos+total <= len(part_b)
    if tag == b'NrtP':
        assert (total-8) % 12 == 0
        source_section = None
        for off in range(pos+8, pos+total, 12):
            slot, flags, target = struct.unpack_from('<3I', part_b, off)
            if flags & 0xffff == 2:
                source_section = flags >> 16
                assert source_section in (0, 1)
            if source_section == 0 and flags == 0x10003:
                assert slot not in relocation_map
                relocation_map[slot] = target
            if source_section == 0 and slot == source_slot and flags & 0xffff == 3:
                relocations.append(dict(file_offset=b_start+off, source_b_offset=slot, flags=flags, target_a_offset=target))
    pos += total
assert len(relocations) == 1 and relocations[0]['flags'] == 0x10003
layout = relocations[0]['target_a_offset']
assert layout+0x11d <= len(part_a)
vectors = [list(struct.unpack_from('<4f', part_a, layout+0x10+i*16)) for i in range(4)]
vehicle_details = []
for vehicle in ['bmwm3gtr', 'bmwm3gtre46']:
    identity = struct.pack('<2I', vlt_hash(vehicle), 0xa5b543b7)
    rp = part_b.find(identity)
    assert rp >= 0 and part_b.find(identity, rp+1) == -1
    lp = relocation_map[rp+0x1c]
    assert lp+0x50 <= len(part_a)
    nfields = struct.unpack_from('<I', part_b, rp+0xc)[0]
    nprefix = struct.unpack_from('<I', part_b, rp+0x18)[0]
    fp = rp+0x20+nprefix*4
    assert nfields < 100 and fp+nfields*12 <= len(part_b)
    matching_fields = []
    for pos in range(fp, fp+nfields*12, 12):
        field, placeholder, flags = struct.unpack_from('<3I', part_b, pos)
        if field == 0x8d5beb72:
            assert placeholder == 0xeffecadd and flags == 0x20002
            target = relocation_map[pos+4]
            assert target+16 <= len(part_a)
            array_header, stride = struct.unpack_from('<2I', part_a, target)
            assert array_header == 0x20002 and stride == 4
            matching_fields.append(dict(field_file_offset=b_start+pos, array_file_offset=a_start+target,
                                         raw_field_flags=hex(flags), array_header=hex(array_header), stride=stride,
                                         axle_z_offsets=list(struct.unpack_from('<2f', part_a, target+8))))
    assert len(matching_fields) == 1
    raw_vectors = [list(struct.unpack_from('<4f', part_a, lp+0x10+i*16)) for i in range(4)]
    posed = [[*v[:2], v[2]+matching_fields[0]['axle_z_offsets'][i>>1]] for i,v in enumerate(raw_vectors)]
    vehicle_details.append(dict(name=vehicle, hash=hex(vlt_hash(vehicle)), record_file_offset=b_start+rp,
                                layout_file_offset=a_start+lp, raw_vectors=raw_vectors, field=matching_fields[0],
                                frontend_wheel_positions=posed))
attribute_result = dict(source=str(attributes_path), sha256=hashlib.sha256(attributes).hexdigest(),
                       name='bmwm3gtr', name_hash=hex(vlt_hash('bmwm3gtr')), class_hash='0xa5b543b7',
                       vpak_a_offset=a_start, vpak_b_offset=b_start,
                       record_file_offset=b_start+record, layout_file_offset=a_start+layout,
                       relocation=relocations[0], four_float4=vectors,
                       vehicles=vehicle_details,
                       layout_bytes=part_a[layout:layout+0x11d].hex(),
                       limitations=['Relocation tuple roles are empirically cross-validated, not a complete VLT parser.',
                                    'Full physics and dynamic suspension remain outside this frontend static-pose extraction.'],
                       evidence=['ev_50c8346ba9f234aa908fefd16502edb123e2ebb715194643681704420dfc4b92',
                                 'ev_7b8689e0ea5df972c2366a1bd8cbe6a3218fc32476c04242413788aa8c51830b',
                                 'ev_010b6a8de3acfc6d946563309bbbcfa4a92415b48728eaae8a0556f4dd61ffe2',
                                 'ev_e10ac64da844bc9018e740ddacf66b788e0bd6195ceab5afc3a1aa5c252f46c8',
                                 'ev_1c2b0d4b7d00130c0402f1b3e8be1b53be19b26b607ddebf6436b15322f5dfc3',
                                 'ev_3b378f1c15f168fad39a81621df32193047da2e8de99e097acfefe1f18540607'])
a.output.with_name('assembly-attributes.json').write_text(json.dumps(attribute_result, indent=2), encoding='utf8')
print(json.dumps({'bmw_attribute_record':hex(b_start+record), 'layout_file_offset':hex(a_start+layout), 'wheel_vectors':vectors}))
