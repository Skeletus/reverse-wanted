"""Read-only, bounded geometry observations; no inferred mesh layouts."""
import hashlib
import json
from pathlib import Path
import struct
import sys

root = Path(sys.argv[1])
out = Path(sys.argv[2])
data = (root / 'CARS/BMWM3GTR/GEOMETRY.BIN').read_bytes()
exe = (root / 'speed.exe').read_bytes()
pe = struct.unpack_from('<I', exe, 0x3c)[0]
count = struct.unpack_from('<H', exe, pe + 6)[0]
opt_size = struct.unpack_from('<H', exe, pe + 20)[0]
base = struct.unpack_from('<I', exe, pe + 24 + 28)[0]
sections = []
for i in range(count):
    p = pe + 24 + opt_size + i * 40
    vs, va, rs, rp = struct.unpack_from('<IIII', exe, p + 8)
    sections.append((rp, rs, base + va))

rows = []
def walk(start, end, depth=0):
    if depth > 10:
        raise ValueError('nesting limit')
    pos = start
    while pos < end:
        if end-pos < 8:
            raise ValueError(f'truncated header {pos:x}')
        ident, n = struct.unpack_from('<II', data, pos)
        stop = pos + 8 + n
        if stop > end:
            raise ValueError(f'chunk outside parent {pos:x}')
        row = dict(offset=pos, payload_offset=pos+8, end=stop,
                   id=f'0x{ident:08x}', size=n, depth=depth)
        row['first_64_bytes'] = data[pos+8:min(stop,pos+72)].hex(' ')
        rows.append(row)
        if ident & 0x80000000:
            walk(pos+8, stop, depth+1)
        pos = stop
walk(0,len(data))
matches = {}
for ident in sorted({int(r['id'],16) for r in rows if int(r['id'],16)}):
    needle = struct.pack('<I',ident)
    offsets = []
    pos = exe.find(needle)
    while pos >= 0:
        address = next((va+pos-rp for rp,rs,va in sections if rp<=pos<rp+rs),None)
        offsets.append(dict(file_offset=pos,address=None if address is None else hex(address)))
        pos = exe.find(needle,pos+1)
    matches[f'0x{ident:08x}'] = offsets
result = dict(source=str(root/'CARS/BMWM3GTR/GEOMETRY.BIN'),
              sha256=hashlib.sha256(data).hexdigest(),size=len(data),
              chunks=rows,executable_sha256=hashlib.sha256(exe).hexdigest(),
              literal_byte_matches=matches,
              limitations=['Literal byte matches are candidates, not proven code references.',
                           'Payload fields are uninterpreted bytes.'])
out.write_text(json.dumps(result,indent=2),encoding='utf8')
print(json.dumps({'chunks':len(rows),'ids':{key:len(value) for key,value in matches.items()}}))
for row in rows[:28]:
    print(row['depth'],hex(row['offset']),row['id'],row['size'],row['first_64_bytes'])
print(json.dumps(matches,indent=2))
