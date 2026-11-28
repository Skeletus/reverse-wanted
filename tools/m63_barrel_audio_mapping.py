"""Read-only barrel Effects -> registry ordinal -> original ABK sample audit."""
import hashlib
import json
from pathlib import Path
import struct
from inspect_m5_audio_mapping import carrier, word
from inspect_m5_audio_assets import bank


def main():
    root = Path('D:/NFS MW/Need for Speed Most Wanted 2005')
    _, a, v, rel, identity = carrier(root / 'GLOBAL/attributes.bin')

    def record(node, cls):
        needle = struct.pack('<II', node, cls)
        p = v.find(needle)
        if p < 0 or v.find(needle, p + 1) >= 0:
            raise ValueError('missing/ambiguous original attribute')
        return p

    def field(node, cls, key):
        seen = set()
        while node and node not in seen:
            seen.add(node)
            p = record(node, cls)
            n, prefix = word(v, p + 12), word(v, p + 24)
            for q in range(p + 32 + prefix * 4, p + 32 + prefix * 4 + n * 12, 12):
                if word(v, q) == key:
                    sec, at = rel[(0, q + 4)]
                    return [v, a][sec], at, node
            node = word(v, p + 8)
        raise ValueError(f'original inherited field {key:08x} absent')

    p = record(0xda138b06, 0xebcee74c)
    sec, at = rel[0, p + 28]
    assert sec == 1 and struct.unpack_from('<II', a, at) == (0xfbffb107, 0xab800960)
    arrays = []
    for key in [0xc15856df, 0xdadb5580]:
        data, at, owner = field(0xab800960, 0xfbffb107, key)
        n, cap, stride = struct.unpack_from('<HHI', data, at)
        assert n == cap == 3 and stride == 4
        arrays.append(list(struct.unpack_from('<3I', data, at + 8)))
    gain_data, gain_at, gain_owner = field(0xab800960, 0xfbffb107, 0xfcc8e754)
    gains = list(struct.unpack_from('<4h', gain_data, gain_at))
    curve_data, curve_at, curve_owner = field(0xda138b06, 0xebcee74c, 0x15e6552f)
    curve = list(struct.unpack_from('<4f', curve_data, curve_at))
    release_data, release_at, _ = field(0xffa56fee, 0xfbffb107, 0xc15856df)
    assert struct.unpack_from('<HHI', release_data, release_at) == (3, 3, 4)
    release_ordinals = list(struct.unpack_from('<3I', release_data, release_at + 8))
    release_curve_data, release_curve_at, _ = field(0x93793a27, 0xebcee74c, 0x15e6552f)
    release_curve = list(struct.unpack_from('<4f', release_curve_data, release_curve_at))
    b = (root / 'GLOBAL/InGameB.bun').read_bytes()

    def chunks(start, end):
        while start < end:
            key, length = struct.unpack_from('<II', b, start)
            stop = start + 8 + length
            if stop > end:
                raise ValueError('chunk bounds')
            yield key, start + 8, stop
            start = stop

    registry = []
    counts = [0, 0, 0]
    for key, start, end in chunks(0, len(b)):
        if key != 0x8003b500:
            continue
        rows = iter(chunks(start, end))
        for tag, p, stop in rows:
            assert tag == 0x3b502 and stop - p == 20
            category, n = b[p + 8:p + 10]
            itag, ip, iend = next(rows)
            assert itag == 0x3b503 and iend - ip == n * 16
            ordinal = counts[category]
            counts[category] += 1
            if category == 0 and ordinal in sum(arrays, []) + release_ordinals:
                items = [list(struct.unpack_from('<8H', b, q)) for q in range(ip, iend, 16)]
                registry.append(dict(ordinal=ordinal, category=category, file_offset=p - 8,
                                     raw_header=b[p:stop].hex(), items=items))
    assert counts == [608, 90, 22] and len(registry) == 9
    metadata = bank(root / 'SOUND/IG_GLOBAL/Stich_Collision_MB.abk')
    table = metadata['modules'][0]['sound_tables'][0]['entries']
    samples = {r['index']: r for r in metadata['samples']}
    for r in registry:
        mapped = []
        for item in r['items']:
            assert item[0] >> 8 == 0
            selector = item[0] & 255
            sample_index = table[selector]['bank_sample_or_stream_offset']
            assert sample_index == selector + 1
            mapped.append(dict(selector=selector, embedded_bnkl_index=sample_index,
                               sample=samples[sample_index]))
        r['sample_mapping'] = mapped
    result = dict(effect='da138b06', stitch_node='ab800960', class_key='fbffb107',
                  intensity_arrays=arrays, inherited_gain_q15=gains,
                  gain_owner=f'{gain_owner:08x}', strength_curve=curve,
                  strength_curve_owner=f'{curve_owner:08x}', registry=registry,
                  release=dict(effect='93793a27', sound='ffa56fee', ordinals=release_ordinals, strength_curve=release_curve),
                  registry_counts=counts,
                  sources=[identity, dict(source='GLOBAL/InGameB.bun', bytes=len(b),
                                          sha256=hashlib.sha256(b).hexdigest()),
                           {k: metadata[k] for k in ['source', 'bytes', 'sha256']}],
                  native_evidence=['4c3e80', '4c42f0', '45d380', '4ad8a0', '69baf0', '6a7bd0', '488f70', '68a540'],
                  limitations=['Runtime reconstructs BMW carbody contact and waterbarrel_sm1 sequence; world/prop contact dispatch separate.',
                               'Original global RNG, spatial controls and scheduler are not matched.'])
    out = Path('analysis/m6.3/full-prop-coverage/barrel-audio/MAPPING.json')
    out.parent.mkdir(parents=True, exist_ok=True)
    out.write_text(json.dumps(result, indent=2) + '\n', encoding='utf-8')
    print(json.dumps({k: result[k] for k in ['intensity_arrays', 'inherited_gain_q15', 'strength_curve']}))


if __name__ == '__main__':
    main()
