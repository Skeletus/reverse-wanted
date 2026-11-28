"""Measure promoted registration bases and the narrowphase identity-local box basis."""
import csv
import itertools
import json
import math
import re
import struct
from collections import Counter
from pathlib import Path
import audit

ROOT = Path(__file__).resolve().parent
PAIRS = list(itertools.combinations(range(3), 2))

def f32(value):
    return struct.unpack('<f', struct.pack('<f', value))[0]


def raw_matrix(quat):
    return [[f32(x) for x in row] for row in audit.matrix(quat)]


def raw_quaternion(mat):
    return [f32(x) for x in audit.quaternion(mat)]


def basis_metrics(matrix):
    lengths = [math.hypot(*axis) for axis in matrix]
    # Dot products in double distinguish a true zero from a rounded diagnostic.
    cosine = max(abs(sum(x * y for x, y in zip(matrix[i], matrix[j])) /
                     (lengths[i] * lengths[j])) for i, j in PAIRS)
    return lengths, cosine


def identity_local_dynamic_box(resource):
    parts = [bytes.fromhex(row) for row in resource['records_raw_hex']]
    root = parts[0]
    start = struct.unpack_from('<h', root, 30)[0]
    count = root[22]
    children = parts[start:start+count] if count else []
    assert len(children) == count
    # 672050 attempts immediate children, then root; 66a890 excludes child flag 0x20.
    selected = [part for part in children if not part[14] & 0x20 and part[14] & 0x1e]
    if not selected and not root[14] & 0x1e:
        return 'body bounds fallback'
    for part in selected or [root]:
        if part[14] & 0x45 == 0x44 and struct.unpack_from('<4h', part) == (0, 0, 0, 32767):
            return 'identity-local dynamic primitive'
    raise ValueError(f"no verified identity-local dynamic box for {resource['key']}")


def main():
    source = ROOT.parent / 'raw/prop-placement-34027.json'
    log = (ROOT.parent / 'runtime-support-current.log').read_text(encoding='utf-8-sig')
    rejected = {int(x, 16) for x in re.findall(r'unsupported prop scale:[^\n]+?row=0x([0-9a-f]+)', log)}
    rows = json.loads(source.read_text(encoding='utf-8-sig'))
    resources = {}
    for item in json.loads((ROOT.parent / 'raw/collision-models.json').read_text(encoding='utf-8-sig')):
        # This installed track has one collision table. 6870e0 keeps the first header.
        if item['source'] == 'TRACKS/L2RA.BUN':
            resources.setdefault(item['key'], item)
    seen = set()
    counts = Counter()
    with (ROOT / 'nonrigid-contact.csv').open('w', encoding='utf-8', newline='') as output:
        writer = csv.writer(output)
        writer.writerow(['row_offset', 'model', 'placement', 'attribute', 'collision',
                         'body_basis_x', 'body_basis_y', 'body_basis_z', 'body_max_axis_abs_cosine',
                         'body_quaternion_length_squared', 'identity_local_box_basis_x',
                         'identity_local_box_basis_y', 'identity_local_box_basis_z',
                         'identity_local_box_max_axis_abs_cosine', 'shape_source'])
        for row in rows:
            offset = row['row_offset']
            if offset not in rejected:
                continue
            assert offset not in seen
            seen.add(offset)
            promoted = raw_matrix(raw_quaternion(raw_matrix(row['quaternion_raw'])))
            body_q = raw_quaternion(promoted)
            identity_box = raw_matrix(body_q)
            lengths, cosine = basis_metrics(promoted)
            contact_lengths, contact_cosine = basis_metrics(identity_box)
            scene = row['scenery_join']
            writer.writerow([hex(offset), scene['model_name'], scene['placement_id'],
                             row['smackable_key'], row['collision_key'], *lengths, cosine,
                             sum(q*q for q in body_q), *contact_lengths, contact_cosine,
                             identity_local_dynamic_box(resources[row['collision_key']])])
            counts[cosine == 0, max(lengths) == min(lengths)] += 1
    assert seen == rejected
    print(f'{len(seen)} rejected; (orthogonal, uniform): {dict(counts)}')


if __name__ == '__main__':
    main()
