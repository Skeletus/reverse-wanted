"""Audit PC collision mix routes against installed MXB, VLT, and executable data."""
import argparse
from collections import Counter
import hashlib
import json
from pathlib import Path
import struct

from inspect_m5_audio_mapping import carrier, word


def audit(root):
    exe = (root / 'speed.exe').read_bytes()
    digest = hashlib.sha256(exe).hexdigest()
    if digest != '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c':
        raise ValueError('The Ghidra addresses apply to a different executable')
    mxb = (root / 'SOUND/MIXMAPS/MAPOUTPUT.mxb').read_bytes()
    state = word(mxb, word(mxb, 8) + 7 * 4)
    controller = state + word(mxb, state + 8)
    routes = []
    cursor = controller + 16
    for _ in range(word(mxb, controller)):
        input_id, route, curve, *ranges = struct.unpack_from('<7I', mxb, cursor)
        assert input_id >> 24 & 15 == 1
        routes.append(dict(offset=hex(cursor), input=hex(input_id), route=hex(route),
                           curves=hex(curve >> 16), sound_speed=curve & 65535,
                           ranges=[[value & 32767, value >> 16 & 32767] for value in ranges]))
        cursor += 28
    master = state + word(mxb, state + 16)
    presets = state + word(mxb, state + 20)
    cursor = master + 16
    channels = []
    for _ in range(word(mxb, master)):
        channel_id = word(mxb, cursor)
        count = channel_id >> 16 & 255
        inputs = struct.unpack_from(f'<{count}I', mxb, cursor + 12)
        num_presets = word(mxb, presets) & 31
        outputs = struct.unpack_from(f'<{num_presets}I', mxb, presets + 4)
        channels.append(dict(channel=hex(channel_id), inputs=list(map(hex, inputs)),
                             outputs=list(map(hex, outputs))))
        presets += 4 + 4 * num_presets
        cursor += 12 + 4 * count

    _, a, v, relocs, _ = carrier(root / 'GLOBAL/attributes.bin')
    records = {(word(v, p), word(v, p+4)): p for p in range(0, len(v)-31, 4)
               if word(v, p+28) == 0xeffecadd}

    def inherited(node, cls, key):
        while node:
            p = records[node, cls]
            fields = p + 32 + word(v, p+24)*4
            for q in range(fields, fields + 12 * word(v, p+12), 12):
                if word(v, q) == key:
                    section, offset = relocs[0, q+4]
                    assert section == 1
                    return offset
            node = word(v, p+8)
        return None

    def elements(offset, stride):
        capacity, size, step = struct.unpack_from('<HHI', a, offset)
        assert size <= capacity and stride == step
        return range(offset+8, offset+8+size*stride, stride)

    def description(node):
        offset = inherited(node, 0xfbffb107, 0x09925106)
        return tuple(sorted(word(a, p+8) for p in elements(offset, 16))) if offset else ()

    used = set()
    for node, cls in records:
        if cls != 0xce70d7db:
            continue
        for key in [0xe3167336, 0xd9c6cdfd, 0x18915735, 0xd177bdaa]:
            offset = inherited(node, cls, key)
            if offset is None:
                continue
            for p in elements(offset, 32):
                effect = word(a, p+16)
                entry = records.get((effect, 0xebcee74c))
                if entry is None or (0, entry+28) not in relocs:
                    continue
                _, layout = relocs[0, entry+28]
                if word(a, layout) == 0xfbffb107 and word(a, layout+4):
                    used.add(word(a, layout+4))
    groups = Counter(description(node) for node in used)
    return dict(executable_sha256=digest, mxb_sha256=hashlib.sha256(mxb).hexdigest(),
                state_offset=hex(state), controllers=routes, channels=channels,
                cosine_table_offset='0x4f1550',
                cosine_table_sha256=hashlib.sha256(exe[0x4f1550:0x4f1550+513*4]).hexdigest(),
                distinct_audioimpact_nodes_in_prop_contact_and_release_rows=len(used),
                description_hashes={' '.join(map(hex, keys)): n for keys, n in sorted(groups.items())})


if __name__ == '__main__':
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument('game_root', type=Path)
    print(json.dumps(audit(parser.parse_args().game_root), indent=2))
