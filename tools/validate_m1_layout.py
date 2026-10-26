"""Reproduce the M1 native-table/asset cross-check, without running the game."""
import argparse
from collections import Counter
import hashlib
import json
import math
from pathlib import Path
import struct

p = argparse.ArgumentParser(description=__doc__)
p.add_argument('game_root', type=Path)
p.add_argument('output', type=Path)
a = p.parse_args()
repo = Path(__file__).resolve().parents[1]
rea = repo / 'analysis/m1/rea'

def saved_bytes(name):
    evidence = json.loads((rea / name).read_text())['structuredContent']
    assert evidence['subject']['digest']['sha256'] == '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c'
    return bytes.fromhex(evidence['normalized_result']['bytes_hex']), evidence['evidence_id']

declaration, declaration_id = saved_bytes('022-format4-declaration.json')
mapping, mapping_id = saved_bytes('023-declaration-maps.json')
def u32(data, offset): return struct.unpack_from('<I', data, offset)[0]
fields, stride = [], 0
for i in range(16):
    typ, usage = struct.unpack_from('<II', declaration, 4+i*8)
    if typ == 8: break
    assert typ < 8 and usage < 10
    size = u32(mapping, 0x54 + typ*4)  # original VA 0x8fad7c
    fields.append(dict(offset=stride, bytes=size, game_type=typ, game_usage=usage,
                       d3d_type=u32(mapping,typ*4),
                       d3d_usage=u32(mapping,0x20+usage*4),
                       usage_index=mapping[0x48+usage]))
    stride += size
assert stride == 36

path = a.game_root / 'CARS/BMWM3GTR/GEOMETRY.BIN'
assert path.stat().st_size <= 64*1024*1024
b = path.read_bytes()
observations = json.loads((repo/'analysis/m1/geometry-observations.json').read_text())
assert hashlib.sha256(b).hexdigest() == observations['sha256'], 'asset changed: re-run source probe'
rows = observations['chunks']
meshes = []
for c in (c for c in rows if c['id'] == '0x80134100'):
    children = [x for x in rows if c['offset'] < x['offset'] < c['end'] and x['depth'] == c['depth']+1]
    def one(ident, alignment):
        xs = [x for x in children if x['id'] == ident]
        assert len(xs) == 1
        x = xs[0]
        start = (x['payload_offset']+alignment-1) & -alignment
        assert start <= x['end']
        return start, x['end']
    hp, he = one('0x00134900',16)
    assert he-hp >= 48
    mat_count, idx_count = u32(b,hp+16), u32(b,hp+44)
    mp, me = one('0x00134b02',16)
    ip, ie = one('0x00134b03',16)
    vp, ve = one('0x00134b01',128)
    assert me-mp == mat_count*104
    assert idx_count*2 <= ie-ip <= idx_count*2+3
    formats = [u32(b,mp+j*104+48) for j in range(mat_count)]
    assert formats and set(formats) == {4}
    assert (ve-vp) % stride == 0
    vertices = (ve-vp)//stride
    indices = struct.unpack_from('<'+str(idx_count)+'H',b,ip)
    assert all(index < vertices for index in indices)
    minimum, maximum = [math.inf]*3, [-math.inf]*3
    for at in range(vp,ve,stride):
        components = struct.unpack_from('<6fI2f',b,at)
        assert all(math.isfinite(v) for v in components[:6]+components[7:])
        for axis in range(3):
            minimum[axis] = min(minimum[axis],components[axis])
            maximum[axis] = max(maximum[axis],components[axis])
    meshes.append(dict(offset=c['offset'],header_offset=hp,material_offset=mp,
                       material_count=mat_count,format_ids=formats,
                       index_offset=ip,index_count=idx_count,index_max=max(indices,default=None),
                       index_unused_tail=b[ip+idx_count*2:ie].hex(),
                       vertex_offset=vp,vertex_count=vertices,vertex_bytes=ve-vp,
                       position_min=minimum,position_max=maximum))

sdk = Path(r'C:\Program Files (x86)\Windows Kits\10\Include\10.0.26100.0\shared\d3d9types.h')
result = dict(source=str(path),source_sha256=hashlib.sha256(b).hexdigest(),
              native_evidence=[declaration_id,mapping_id],format4_stride=stride,format4_fields=fields,
              sdk_reference=dict(path=str(sdk),sha256=hashlib.sha256(sdk.read_bytes()).hexdigest(),
                                 lines={'usage':712,'type':749,'index16':1444}) if sdk.exists() else None,
              totals=dict(meshes=len(meshes),vertices=sum(x['vertex_count'] for x in meshes),
                          indices=sum(x['index_count'] for x in meshes),
                          material_records=sum(x['material_count'] for x in meshes)),
              unused_index_bytes=dict(Counter(len(bytes.fromhex(x['index_unused_tail'])) for x in meshes)),
              meshes=meshes,
              limitations=['Raw stored coordinates, not assembled vehicle transforms.',
                           'No draw ranges, topology, texture bindings, LOD policy or runtime comparison.'])
a.output.write_text(json.dumps(result,indent=2),encoding='utf8')
print(json.dumps({'format4_fields':fields,'totals':result['totals'],'unused_index_bytes':result['unused_index_bytes']}))
