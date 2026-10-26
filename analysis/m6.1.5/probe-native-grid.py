"""Read-only M6.1.5 audit of original CARP CGcn category-zero references.

Offsets/layout are bound to M6.1 native evidence, not guessed road adjacency.
Produces metadata only. Other cell categories are retained as raw counts.
"""
import hashlib
import json
from pathlib import Path
import struct

ROOT = Path(__file__).resolve().parents[2]
TRACK = Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\TRACKS\L2RA.BUN')
d = TRACK.read_bytes()
u16 = lambda p: struct.unpack_from('<H', d, p)[0]
u32 = lambda p: struct.unpack_from('<I', d, p)[0]
assert hashlib.sha256(d).hexdigest() == '7973374e53aa079cd4a8ec4011dd9aa11c680ca1868311ca4f4216fbd97b008f'
entry = 0x7bb30
assert u32(entry) == 0x4347636e
assert u32(entry + 4) & 2
p = entry + u32(entry + 12)
end = p + (u32(entry + 4) >> 8)
cells = []
for i in range(u32(entry + 8)):
    counts = list(d[p + 8:p + 12])
    stop = p + 20 + 4 * sum(counts)
    assert stop <= end
    start0 = p + 20 + u16(p + 12)
    assert p + 20 <= start0 <= stop and start0 + 4 * counts[0] <= stop
    packed = [u32(start0 + 4 * j) for j in range(counts[0])]
    cells.append(dict(file_offset=p, cell_id=u16(p + 4), category_counts=counts,
                      category_zero=[dict(sector_index=x >> 16, instance_index=x & 65535) for x in packed]))
    p = stop
assert p == end
ids = sorted({x['sector_index'] for c in cells for x in c['category_zero']})
directory = json.loads((ROOT / 'analysis/m2/sector141.json').read_text())
disk = {e['section_id'] for e in directory['directory']}
grid = 0x7bb40
assert u32(grid) == 0x43477264 and u32(grid + 4) & 2
g = grid + u32(grid + 12)
report = dict(source=str(TRACK), sha256=hashlib.sha256(d).hexdigest(),
    evidence=['analysis/m6.1/ghidra-assets-grid/0x76ceb0.txt', 'analysis/m6.1/ghidra-spatial/0x783b80.txt'],
    interpretation='Observed native collision spatial-cell references; NOT road or district adjacency',
    grid=dict(file_offset=g, first_six_f32=struct.unpack_from('<6f', d, g), dimensions=struct.unpack_from('<2I', d, g+24)),
    cell_count=len(cells), category_zero_reference_count=sum(len(c['category_zero']) for c in cells),
    referenced_sector_indices=ids, referenced_indices_absent_from_disk_directory=sorted(set(ids)-disk),
    limitations=['Other categories not semantically decoded.', 'Collision table indices are not assumed equal to visual scene IDs.', 'Co-occurrence in spatial cells does not establish drivable road connections.'], cells=cells)
out = Path(__file__).with_name('native-collision-grid.json')
out.write_text(json.dumps(report, indent=2)+'\n')
print(json.dumps({k:v for k,v in report.items() if k != 'cells'}))
