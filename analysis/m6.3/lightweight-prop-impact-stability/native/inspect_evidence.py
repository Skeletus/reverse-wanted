"""Re-read exact native coupling evidence; never write the game installation."""
import hashlib
import json
import struct
import ast
import sys
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[4]
GAME = Path('D:/NFS MW/Need for Speed Most Wanted 2005')
OUTPUT = Path(__file__).resolve().parent
exe = (GAME / 'speed.exe').read_bytes()
attrs = (GAME / 'GLOBAL/attributes.bin').read_bytes()
inventory = json.loads((ROOT / 'analysis/m6.3/attributes/inventory.json').read_text())
assert hashlib.sha256(attrs).hexdigest() == inventory['source']['sha256']
assert hashlib.sha256(exe).hexdigest() == '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c'
pe = struct.unpack_from('<I', exe, 0x3c)[0]
image_base = struct.unpack_from('<I', exe, pe + 24 + 28)[0]
sections = []
section_start = pe + 24 + struct.unpack_from('<H', exe, pe + 20)[0]
for i in range(struct.unpack_from('<H', exe, pe + 6)[0]):
    at = section_start + 40 * i
    virtual_size, rva, raw_size, raw_offset = struct.unpack_from('<4I', exe, at + 8)
    sections.append((rva, max(virtual_size, raw_size), raw_offset))

def original_va(address, length):
    rva = address - image_base
    for start, size, raw in sections:
        if start <= rva and rva + length <= start + size:
            return exe[raw + rva - start:raw + rva - start + length]
    raise ValueError('VA not mapped')

records = []
for r in inventory['records']:
    if r['class']['candidate_names'] != ['rigidbodyspecs']:
        continue
    if not set(r['candidate_names']).intersection({'racers', 'smackable'}):
        continue
    offset = r['layout']['file_offset']
    fields = {}
    for name, at, count in [('world_collision_inertia_scale', 0x20, 3),
                            ('body_pair_collision_inertia_scale', 0x30, 3),
                            ('optional_collision_mass_factor', 0x3c, 1)]:
        fields[name] = {'layout_offset': hex(at), 'file_offset': hex(offset + at),
                        'values': list(struct.unpack_from('<' + 'f' * count, attrs, offset + at)),
                        'bits': [f'{x:08x}' for x in struct.unpack_from('<' + 'I' * count, attrs, offset + at)]}
    records.append({'identity': r['key'], 'names': r['candidate_names'],
                    'layout_file_offset': hex(offset), 'fields': fields})
schema = next(s for s in inventory['schemas'] if s['class']['candidate_names'] == ['rigidbodyspecs'])
result = {
    'source_executable_sha256': hashlib.sha256(exe).hexdigest(),
    'source_attributes_sha256': hashlib.sha256(attrs).hexdigest(),
    'evidence_type': 'read-only source bytes with retained matching Ghidra consumers; not runtime measurement',
    'primary_callback_slots': [
        {'vtable': hex(vtable), 'slot': hex(slot),
         'target': hex(struct.unpack('<I', original_va(vtable + slot, 4))[0])}
        for vtable in [0x8ac448, 0x8a98d0, 0x8ac938] for slot in [0x34, 0x38]
    ],
    'records': records,
    'schema_fields_at_relevant_offsets': [f for f in schema['fields'] if f['layout_offset'] in [0x20, 0x30, 0x3c]],
    'consumer_chain': ['0x698650 calls both primary+0x38 at 0x69897e/0x69899f',
                       '0x6982a0 copies spec+0x30/34/38 to packet+0xbc/c0/c4',
                       '0x698aa9 invokes 0x488f70 with 32 iterations',
                       '0x48901d..0x48905a and 0x48908f..0x4890cc multiply packet inertia by scales',
                       '0x486bd0 reciprocates scaled diagonal and rotates to world inverse inertia',
                       '0x486da0 applies normal and tangent dv and domega',
                       '0x698bda..0x698c1c / 0x698c52..0x698c98 commit both body velocities when not fixed'],
    'limitations': ['No matched original-game impact measurement.',
                    'Original 32-pass momentum/friction solver differs from the host analytic impulse solver.',
                    'Derived RBVehicle hook implements source-flag-gated one-way response; unrelated vehicle gameplay branches are not reconstructed.']
}
# Component descriptors preserve uppercase; the common inventory helper lowercases names.
sys.path.insert(0, str(ROOT / 'tools'))
from inspect_m5_audio_mapping import carrier
hash_tree = ast.parse((ROOT / 'tools/probe_bmw_assembly.py').read_text().replace('name.lower()', 'name'))
hash_ns = {'struct': struct}
exec(compile(ast.Module(body=[n for n in hash_tree.body if isinstance(n, ast.FunctionDef) and n.name == 'vlt_hash'], type_ignores=[]), 'case-sensitive-native-hash', 'exec'), hash_ns)
h = hash_ns['vlt_hash']
data, a, v, reloc, identity = carrier(GAME / 'GLOBAL/attributes.bin')
key = h('bmwm3gtre46')
chain = []
while key:
    at = v.find(struct.pack('<II', key, h('pvehicle')))
    assert at >= 0
    words = struct.unpack_from('<8I', v, at)
    item = {'node': hex(key), 'record_v_offset': hex(at)}
    for i in range(words[3]):
        field = at + 32 + words[6]*4 + i*12
        if struct.unpack_from('<I', v, field)[0] == h('BEHAVIOR_MECHANIC_RIGIDBODY'):
            section, target = reloc[0, field+4]
            component = struct.unpack_from('<I', [v,a][section], target+8)[0]
            assert component == h('RBVehicle')
            item['rigidbody_component'] = {'field_key': hex(h('BEHAVIOR_MECHANIC_RIGIDBODY')), 'field_v_offset': hex(field), 'target_section': section, 'target_offset': hex(target), 'component': hex(component), 'name': 'RBVehicle'}
    chain.append(item)
    key = words[2]
assert any('rigidbody_component' in item for item in chain)
result['bmw_body_selection'] = chain
result['current_placement_binding'] = 'All 284 supported original registrations use smackable/cone 390ca828, including XO_RWPilon visual; separate pylon collection is corroboration only.'
result['smackable_response_flag_schema'] = [f for sc in inventory['schemas'] if sc['class']['candidate_names'] == ['smackable'] for f in sc['fields'] if f['key'] == '1f989f01']
result['supported_prop_flags'] = [
    {'names': r['candidate_names'], 'key': r['key'], 'parent': r['parent'], 'layout_file_offset': hex(r['layout']['file_offset']),
     'response_flag_1c': attrs[r['layout']['file_offset']+0x1c], 'release_threshold_18': struct.unpack_from('<f', attrs,r['layout']['file_offset']+0x18)[0]}
    for r in inventory['records'] if r['class']['candidate_names'] == ['smackable'] and set(r['candidate_names']).intersection({'cone','pylon'})]
result['interface_slots'] = [{'vtable': hex(t), 'slot': hex(o), 'target': hex(struct.unpack('<I', original_va(t+o,4))[0])} for t,o in [(0x8a9818,0x10),(0x8a9730,0x34),(0x8aa638,4),(0x8aa638,0x44),(0x8a9770,0x60)]]
result['smackable_spec_permanent_pin_byte_fd'] = attrs[0x105b0+0xfd]
result['vehicle_specialization'] = {
    'factory': '0x887fe0 registers RBVehicle / 0x3109b00f -> 0x6b9490 -> constructor 0x6b7ad0',
    'vtable_install': '0x6b7b4b writes primary 0x8ac938; slot+0x38 = 0x69abf0',
    'base_hook': '0x69ac08 calls 0x6982a0 first',
    'guard': 'other kind == 2, other 0x698270 pinned query false, attribute 0x1f989f01 exists and true',
    'effect': '0x69ae1f writes OWN vehicle collision packet+0xc8=1 and +0xcc=0',
    'kind_binding': '0x688660 passes 2 to 0x6883e0; owner+0x5c read by 0x686a30, copied to body+0x108 in 0x6b59f0, read by 0x670e10',
    'solver': '0x488f70 retains both initial v and omega; fixed side excludes its mass from reduced mass and skips its velocity updates; 0x698650 skips fixed-side writeback',
    'tail': '0x69ae30 positive mass override requires packet not fixed; 0x69aec0 applies COM offset but cannot unpin vehicle'
}
for start,end in [(0x69abf0,0x69af06),(0x696180,0x696250),(0x698270,0x698291),(0x887fe0,0x888011),(0x6b9490,0x6b9590),(0x6b7ad0,0x6b7c59),(0x688660,0x6887c0),(0x6883e0,0x688520),(0x686a30,0x686a50),(0x670e10,0x670e20),(0x6b5bd0,0x6b5c20),(0x887990,0x8879c2),(0x4519d0,0x4519fe),(0x5cc240,0x5cc26e)]:
    dis = subprocess.run(['C:/msys64/ucrt64/bin/objdump.exe','-d','-Mintel',f'--start-address={hex(start)}',f'--stop-address={hex(end)}',str(GAME/'speed.exe')],capture_output=True,text=True,check=True)
    (OUTPUT/f'{start:08x}.asm.txt').write_text('Source SHA256: '+result['source_executable_sha256']+'\nBounded fresh read-only objdump; interpreted with retained Ghidra exports.\n'+dis.stdout)
(OUTPUT / 'native-coupling-evidence.json').write_text(json.dumps(result, indent=2) + '\n')
print(json.dumps(result, indent=2))
