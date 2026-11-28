"""Resolve script opcodes observed in L2RA through the installed executable's event registry."""
import collections
import hashlib
import json
import re
import struct
import subprocess
import sys
from pathlib import Path

def recover(exe, resources):
    data = exe.read_bytes()
    digest = hashlib.sha256(data).hexdigest()
    if digest != '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c':
        raise ValueError("registry addresses require the verified PC executable")
    # On this image the .text/.rdata/.data raw offsets equal their RVAs.
    address_base = 0x400000
    def word(va):
        return struct.unpack_from('<I', data, va-address_base)[0]

    def find_vtables(factory):
        queue = [(factory, [factory])]
        seen = set()
        results = {}
        while queue:
            address, path = queue.pop(0)
            if address in seen or len(path) > 3:
                continue
            seen.add(address)
            disasm = subprocess.check_output([
                'objdump', '-d', '-Mintel', f'--start-address={address}',
                f'--stop-address={address+480}', str(exe)], text=True)
            for line in disasm.splitlines():
                match = re.search(r'^\s*([\da-f]+):.*\t(mov|call|jmp|ret|int3)\s*(.*)$', line)
                if not match:
                    continue
                site, opcode, operands = match.groups()
                if opcode in ('int3','ret'):
                    break
                if opcode == 'mov':
                    store = re.fullmatch(r'DWORD PTR \[[a-z]+\],0x([\da-f]+)', operands.strip())
                    if not store:
                        continue
                    table = int(store[1],16)
                    if not 0x8a6600 < table < 0x8a8000:
                        continue
                    getter = word(table+4) - address_base
                    if not 0 <= getter < len(data)-6 or data[getter] != 0xb8 or data[getter+5] != 0xc3:
                        continue
                    literal = struct.unpack_from('<I',data,getter+1)[0]
                    name = data[literal-address_base:literal-address_base+64].split(b'\0',1)[0]
                    if re.fullmatch(rb'E[A-Za-z0-9_]{3,60}',name):
                        results[table] = dict(name=name.decode(), vtable=hex(table), consumer=hex(word(table)),
                                              name_getter=hex(getter+address_base), name_address=hex(literal), vtable_store=site, factory_path=[hex(v) for v in path])
                if opcode in ('call','jmp') and operands.startswith('0x'):
                    target = int(operands.strip(),16)
                    if 0x620000 <= target < 0x646000:
                        queue.append((target,path+[target]))
                if opcode == 'jmp':
                    break
            if results:
                break
        return list(results.values())

    counts = collections.Counter(a['type'] for s in resources['sequences']
                                 for group in s['action_lists'] for a in group['actions'])
    rows = []
    for key, count in sorted(counts.items()):
        # 633720 searches a binary tree stored in breadth-first order.
        i=0
        while i < 161 and word(0x8a5418+i*4) != int(key,16):
            i=i*2+1+int(word(0x8a5418+i*4)<int(key,16))
        if i >=161:
            raise ValueError(f'absent event key {key}')
        factory=word(0x8f5f40+i*4)
        rows.append(dict(action=key, instances=count, registry_index=i, factory=hex(factory),
                         observed_vtables=find_vtables(factory)))
    return dict(executable_sha256=digest, sequence_count=len(resources['sequences']), actions=rows)

if __name__=='__main__':
    base=Path(__file__).resolve().parent
    result=recover(Path(sys.argv[1]),json.loads((base/'DESTRUCTION-RESOURCES.json').read_text()))
    (base/'ACTION-REGISTRY.json').write_text(json.dumps(result,indent=2)+'\n')
