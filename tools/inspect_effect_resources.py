"""Inventory names and printable labels inside the executable's named FX resources."""
import argparse
import hashlib
import json
import re
from pathlib import Path
from inspect_pe import inspect

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('input', type=Path)
parser.add_argument('output', type=Path)
args = parser.parse_args()
pe = inspect(args.input)
data = args.input.read_bytes()
rows = []
for resource in pe['resources']:
    route = resource['path']
    if route[0] != 10 or not isinstance(route[1], str) or not route[1].endswith('_FX'):
        continue
    start, size = resource['file_offset'], resource['size']
    if start+size > len(data):
        raise ValueError('resource extends outside executable')
    payload = data[start:start+size]
    rows.append({**resource, 'sha256': hashlib.sha256(payload).hexdigest(),
        'header_hex': payload[:16].hex(' '),
        'ascii_labels': [{'offset_in_resource': m.start(), 'text': m.group().decode('ascii')}
                         for m in re.finditer(rb'[A-Za-z_][A-Za-z0-9_ ]{4,}', payload)]})
result = {'source': str(args.input), 'source_sha256': pe['sha256'], 'count': len(rows),
          'resources': rows,
          'limitations': ['Labels may include compiler text or incidental byte sequences; no effect bytecode or shader instructions decoded.']}
args.output.write_text(json.dumps(result, indent=2), encoding='utf8')
print(json.dumps({'count': len(rows), 'payload_bytes': sum(x['size'] for x in rows),
                  'headers': sorted(set(x['header_hex'] for x in rows))}, indent=2))
