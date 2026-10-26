"""Extract shipped chase-camera interpolation descriptors, without naming unresolved fields."""
import hashlib
import json
import struct
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
EXE = Path('D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe')
EXPECTED = '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c'


def main():
    blob = EXE.read_bytes()
    digest = hashlib.sha256(blob).hexdigest()
    if digest != EXPECTED:
        raise ValueError('Executable identity differs from the recovered camera evidence')
    pe = struct.unpack_from('<I', blob, 0x3c)[0]
    sections = struct.unpack_from('<H', blob, pe + 6)[0]
    optional_size = struct.unpack_from('<H', blob, pe + 20)[0]
    mappings = []
    for index in range(sections):
        section = pe + 24 + optional_size + index * 40
        size, rva, raw_size, raw = struct.unpack_from('<4I', blob, section + 8)
        mappings.append((0x400000 + rva, raw_size, raw))

    def offset(va):
        for start, size, raw in mappings:
            if start <= va < start + size:
                return raw + va - start
        raise ValueError(f'Address outside file-backed PE sections: {va:#x}')

    profiles = []
    for mode in range(7):
        descriptor = 0x8ee040 + mode * 20
        count, low, high, scale, pointer = struct.unpack_from('<IfffI', blob, offset(descriptor))
        profiles.append({
            'index': mode, 'descriptor_va': hex(descriptor), 'count': count,
            'min': low, 'max': high, 'scale': scale, 'keyframes_va': hex(pointer),
            'keyframes': [{
                'va': hex(pointer + key * 176),
                'fields_by_byte_offset': {
                    hex(field * 4): value for field, value in enumerate(
                        struct.unpack_from('<44f', blob, offset(pointer + key * 176)))
                },
            } for key in range(count)],
        })
    output = {
        'executable': str(EXE), 'sha256': digest,
        'provenance': 'Exact PE file-backed floats; descriptor consumption in 0x47d3c0 -> 0x46f2b0. Unnamed fields retain byte offsets.',
        'speed_normalizer_va': '0x895078',
        'speed_normalizer': struct.unpack_from('<f', blob, offset(0x895078))[0],
        'atan_table_va': '0x8ecb70',
        'atan_table': list(struct.unpack_from('<258H', blob, offset(0x8ecb70))),
        'sine_float_bits': {
            hex(va): hex(struct.unpack_from('<I', blob, offset(va))[0])
            for va in [0x8941f4, 0x894204, 0x894208, 0x89420c, 0x894210,
                       0x894214, 0x894218, 0x89421c, 0x891654]
        },
        'response_curve_va': '0x8ede54',
        'response_curve': list(struct.unpack_from('<5f', blob, offset(0x8ede54))),
        'distance_stretch_curve_va': '0x8ee0cc',
        'distance_stretch_curve_pairs': [
            list(struct.unpack_from('<2f', blob, offset(0x8ee0cc + index * 8)))
            for index in range(5)
        ],
        'heading_weight_curve_va': '0x8ee02c',
        'heading_weight_curve_pairs': [
            list(struct.unpack_from('<2f', blob, offset(0x8ee02c + index * 8)))
            for index in range(2)
        ],
        'profiles': profiles,
    }
    destination = ROOT / 'analysis/m5/chase-camera-native-parameters.json'
    destination.write_text(json.dumps(output, indent=2) + '\n')
    print(destination)


if __name__ == '__main__':
    main()
