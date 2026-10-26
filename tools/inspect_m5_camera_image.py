"""Read SHA-bound camera image words and raw pointer candidates; no execution.

Byte matches are not decoded cross-references. Bounded Ghidra must establish
instruction ownership and call semantics before a candidate is evidence of use.
"""
import argparse
import hashlib
import json
import struct
from pathlib import Path

p = argparse.ArgumentParser(__doc__)
p.add_argument('addresses', nargs='+', type=lambda x: int(x, 0))
p.add_argument('--words', type=int, default=16)
p.add_argument('--output', type=Path, required=True)
p.add_argument('--references-only', action='store_true')
a = p.parse_args()
exe = Path('D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe')
data = exe.read_bytes()
digest = hashlib.sha256(data).hexdigest()
assert digest == '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c'
pe = struct.unpack_from('<I', data, 0x3c)[0]
coff = pe + 4
opt = coff + 20
base = struct.unpack_from('<I', data, opt + 28)[0]
sections = []
for i in range(struct.unpack_from('<H', data, coff + 2)[0]):
    n = opt + struct.unpack_from('<H', data, coff + 16)[0] + 40 * i
    vs, rva, rawsize, offset = struct.unpack_from('<4I', data, n + 8)
    sections.append((rva + base, offset, rawsize))

def read(va, size):
    for start, offset, length in sections:
        if start <= va and va + size <= start + length:
            return data[offset + va - start:offset + va - start + size]
    raise ValueError(f'Unmapped source bytes at {va:x}')

rows = []
for va in a.addresses:
    raw = b'' if a.references_only else read(va, a.words * 4)
    refs = []
    for start, offset, length in sections:
        cursor = offset
        needle = struct.pack('<I', va)
        while (hit := data.find(needle, cursor, offset + length)) >= 0:
            refs.append(hex(start + hit - offset))
            cursor = hit + 1
    rows.append(dict(address=hex(va), raw_hex=raw.hex(),
                     words=[hex(x) for x in struct.unpack('<' + 'I' * (len(raw)//4), raw)],
                     floats=[repr(x) for x in struct.unpack('<' + 'f' * (len(raw)//4), raw)],
                     raw_pointer_candidates=refs))
a.output.write_text(json.dumps(dict(sha256=digest, authority=__doc__, rows=rows), indent=2) + '\n')
