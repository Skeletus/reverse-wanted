"""Retain hash-bound M5 constants and a focused Ghidra evidence index, read-only inputs."""
import hashlib
import json
import re
import struct
from pathlib import Path

root = Path(__file__).resolve().parents[1]
base = root / 'analysis/m5'
exe = Path('D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe')
image = exe.read_bytes()
digest = hashlib.sha256(image).hexdigest()
if digest != '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c':
    raise ValueError('original executable identity changed; do not reuse addresses')
pe = struct.unpack_from('<I', image, 0x3c)[0]
count, optional_size = struct.unpack_from('<H', image, pe + 6)[0], struct.unpack_from('<H', image, pe + 20)[0]
image_base = struct.unpack_from('<I', image, pe + 24 + 28)[0]
sections = []
for i in range(count):
    at = pe + 24 + optional_size + i * 40
    virtual_size, rva, raw_size, raw = struct.unpack_from('<4I', image, at + 8)
    sections.append((rva, raw_size, raw))


def offset(address, length):
    rva = address - image_base
    matches = [raw + rva - start for start, size, raw in sections if start <= rva and rva + length <= start + size]
    if len(matches) != 1 or matches[0] + length > len(image):
        raise ValueError('ambiguous/non-file-backed address')
    return matches[0]


addresses = [0x890968, 0x89096c, 0x8933d4, 0x8910f0, 0x8a938c,
             0x8f8a90, 0x8f8a94, 0x8f8ab0, 0x8f8fe0, 0x8f8fe4,
             0x8aabd8, 0x8aabd4, 0x8ab230, 0x8ab234, 0x8ab238,
             0x8ab22c, 0x8aabe0, 0x8ab23c, 0x8a0dbc, 0x89095c,
             0x8aae8c, 0x8a9388]
constants = []
for address in addresses:
    at = offset(address, 4)
    word = struct.unpack_from('<I', image, at)[0]
    constants.append(dict(address=hex(address), file_offset=hex(at), u32=hex(word),
                          f32=struct.unpack_from('<f', image, at)[0]))
vtables = []
for address in [0x8ab758, 0x8abb48, 0x8ab750, 0x8abb40]:
    at = offset(address, 28)
    vtables.append(dict(address=hex(address), file_offset=hex(at),
                        words=[hex(x) for x in struct.unpack_from('<7I', image, at)]))
index = []
camera_exports = [file for file in base.glob('chase-camera-*/0x*.txt')
                  if not file.parent.name.startswith('chase-camera-widescreen')]
for file in sorted([*base.glob('ghidra*/*.txt'), *camera_exports]):
    text = file.read_text(encoding='utf-8')
    if f'SHA256: {digest}' not in text:
        raise ValueError(f'wrong target in {file}')
    pseudocode, assembly = text.split('ASSEMBLY AND REFERENCES', 1)
    entry = re.search(r'Entry: (\w+)', text)[1]
    calls = re.findall(r'UNCONDITIONAL_CALL -> ([0-9a-f]+)', assembly)
    index.append(dict(file=str(file.relative_to(root)).replace('\\', '/'),
                      sha256=hashlib.sha256(file.read_bytes()).hexdigest(),
                      entry=entry,
                      body=re.search(r'Body: (.+)', text)[1],
                      direct_callees=sorted(set('0x' + x for x in calls)),
                      decompilation_status=('exploratory_crossed_tail_jumps_not_authoritative' if file.parent.name == 'ghidra-hud-sequences' else
                                            'rejected_double_this_signature' if file.parent.name == 'ghidra-wheel-typed' else
                                            'rejected_candidate_entry' if file.parent.name == 'chase-camera-native-seeds' or entry in ['006868a0', '006884f0', '006f7de0', '006f8800', '006a9800'] else
                                            'failed' if 'Decompile failed:' in pseudocode else
                                            'invalid_seed' if 'Bad instruction' in pseudocode else
                                            'pseudocode_with_unresolved_types_and_calls'),
                      method='explicit Ghidra seeds; no whole-program auto-analysis; indirect calls unresolved'))
attributes = Path('D:/NFS MW/Need for Speed Most Wanted 2005/GLOBAL/attributes.bin')
attribute_hash = hashlib.sha256(attributes.read_bytes()).hexdigest()
previous = json.loads((root / 'analysis/m3/native-attribute-records.json').read_text())
if previous['sha256'] != attribute_hash:
    raise ValueError('BMW attribute evidence no longer matches installed assets')
result = dict(executable=str(exe), sha256=digest, attributes_sha256=attribute_hash,
              authority='shipped artifact, static read-only; initialized runtime snapshot indexed separately; no original driving measurements',
              constants=constants, vtables=vtables, focused_functions=index,
              bmw_records=[r for r in previous['records'] if r['name'] == 'bmwm3gtre46'])
result['runtime_parameter_snapshots'] = []
patch_evidence = base / 'chase-camera-widescreen-evidence.json'
if patch_evidence.exists():
    patch = json.loads(patch_evidence.read_text())
    result['separate_camera_projection_artifact'] = dict(
        file=str(patch_evidence.relative_to(root)).replace('\\', '/'),
        evidence_sha256=hashlib.sha256(patch_evidence.read_bytes()).hexdigest(),
        target=patch['target'], target_sha256=patch['sha256'],
        authority='Separate installed ASI; not original speed.exe code or original driving parity')
for runtime_file in sorted(base.glob('runtime*.json')):
    runtime = json.loads(runtime_file.read_text(encoding='utf-8'))
    if runtime.get('sha256') != digest:
        raise ValueError('runtime snapshot belongs to another executable')
    result['runtime_parameter_snapshots'].append(dict(
        file=str(runtime_file.relative_to(root)).replace('\\', '/'),
        sha256=hashlib.sha256(runtime_file.read_bytes()).hexdigest(),
        samples=len(runtime['snapshots']), authority=runtime['authority'],
        limits='initialized session; no driving state, inputs, force traces or parity measurement'))
(base / 'evidence-index.json').write_text(json.dumps(result, indent=2, allow_nan=False) + '\n', encoding='utf-8')
print(json.dumps(dict(target=digest, focused_exports=len(index), constants=len(constants),
                      attributes=attribute_hash)))
