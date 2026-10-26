"""Read-only original world material record audit; metadata only."""
import csv
import hashlib
import json
from pathlib import Path
import struct

out = Path(__file__).resolve().parent
source = Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\GLOBAL\ATTRIBUTES.BIN')
b = source.read_bytes()
w = lambda d, p: struct.unpack_from('<I', d, p)[0]
vs = w(b, 32)
v = b[vs:vs+w(b, 24)]
keys = set()
for row in csv.DictReader((out/'sector-inventory.tsv').open(), delimiter='\t'):
    keys.update(int(k, 16) for k in row['material_keys'].split(',') if k)
records = []
for key in sorted(keys):
    p = v.find(struct.pack('<II', key, 0xfb111fef))
    record = dict(key=f'{key:08x}', raw_scan_match_file_offset=vs+p if p >= 0 else None,
                  semantic_status='null collection; raw match is class schema' if key == 0 else
                  'missing collection' if p < 0 else 'collection with local relocated layout')
    if p >= 0:
        record.update(raw_parent_word=f'{w(v,p+8):08x}', raw_count=w(v,p+12),
                      raw_pointer_word=f'{w(v,p+28):08x}')
    records.append(record)
report = dict(source=str(source), sha256=hashlib.sha256(b).hexdigest(), records=records,
              limitation='Raw byte-pattern search is not a general VLT collection parser; zero case independently resolved by native key rejection.')
(out/'material-records.json').write_text(json.dumps(report, indent=2)+'\n')
print(f'{len(records)} keys audited')
