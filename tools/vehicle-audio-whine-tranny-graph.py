"""Bounded original CAR_TRANNY ABKC graph inventory and safe graph program generator."""
from collections import Counter
import hashlib
import json
from pathlib import Path
import re
import struct

root=Path(__file__).resolve().parents[1]
source=Path('D:/NFS MW/Need for Speed Most Wanted 2005/SOUND/ENGINE/CAR_TRANNY.abk')
bank=source.read_bytes()
module=struct.unpack_from('<I',bank,0x1c)[0]
code,data,size=struct.unpack_from('<3I',bank,module+0x28)
instructions=[]
for line in (root/'analysis/m5/vehicle-audio-whine-tranny-controller.asm.txt').read_text().splitlines():
    m=re.match(r'\s*([a-f0-9]+):\s+((?:[a-f0-9]{2}\s+)+)\s*(\w+)\s*(.*)',line)
    if not m:continue
    address,raw,name,operands=m.groups();address=int(address,16);raw=bytes.fromhex(raw)
    if bank[address:address+len(raw)]!=raw:raise ValueError('Different original instruction bytes')
    instructions.append((address,raw,name,operands))
    if name=='ret':break
base=0x18;calls=[]
for address,raw,name,operands in instructions:
    if name=='add' and operands.endswith(',%esi'):base+=int(operands.split(',')[0][1:],0)
    if name=='call':
        index=int.from_bytes(raw[1:],'little')
        calls.append(dict(file=hex(address),index=index,node_in_block=hex(base),node_words=[hex(v) for v in struct.unpack_from('<7I',bank,data+base)]))
summary=dict(source=str(source),source_sha256=hashlib.sha256(bank).hexdigest(),bytes=len(bank),module=hex(module),code=hex(code),data=hex(data),data_bytes=size,parameter_count=struct.unpack_from('<I',bank,data+0x3c)[0],players=bank[module+0x24],player_nodes=[hex(struct.unpack_from('<I',bank,module+0x3c+i*4)[0]) for i in range(bank[module+0x24])],primitive_counts=dict(Counter(row['index'] for row in calls)),instruction_counts=dict(Counter(row[2] for row in instructions)),nodes=calls)
curves=[]
for row in calls:
    if row['index']!=15:continue
    pointer=int(row['node_words'][0],16);kind=bank[pointer];count=struct.unpack_from('<H',bank,pointer+2)[0];xmin,xmax,scale=struct.unpack_from('<iif',bank,pointer+4);fmt={1:'b',2:'h'}.get(kind,'i')
    curves.append(dict(node=row['node_in_block'],file_pointer=hex(pointer),encoding=fmt,count=count,min=xmin,max=xmax,scale=scale,values=list(struct.unpack_from('<'+fmt*count,bank,pointer+16))))
summary['curves']=curves
(root/'analysis/m5/vehicle-audio-whine-tranny-graph.json').write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps({k:v for k,v in summary.items() if k not in ['nodes','curves']},indent=2));print('Curves',len(curves))
for name in sorted(set(row[2] for row in instructions)):
    print(name,sorted(set(row[3] for row in instructions if row[2]==name)))

# Same finite graph emitter already verified in the SKID pass. Check all shapes
# again against this distinct original bank; never execute the shipped x86 code.
ops=[];base=0x18;i=0
def memory_index(text):
    m=re.fullmatch(r'(-?0x[0-9a-f]+)?\(%esi\)',text)
    if not m:raise ValueError(text)
    offset=base+int(m[1] or '0',0)
    if offset%4 or not 0<=offset<size:raise ValueError(f'Outside graph{offset:x}')
    return offset//4
while i<len(instructions):
    address,raw,name,operands=instructions[i]
    if name=='cmp':
        jump,move=instructions[i+1:i+3]
        if operands!='%ecx,%eax' or jump[2] not in ['jl','jg'] or move[2:]!=('mov','%ecx,%eax') or int(jump[3],0)!=instructions[i+3][0]:raise ValueError('Unknown select emitter')
        ops.append('Op::MinA' if jump[2]=='jl' else 'Op::MaxA');i+=3;continue
    if name=='mov':
        if operands!='0x8(%esp),%esi':
            src,dst=operands.split(',')
            if dst=='%eax':ops.append(f'Op::LoadA({memory_index(src)})')
            elif dst=='%ecx':ops.append(f'Op::LoadB({memory_index(src)})')
            elif src=='%eax':ops.append(f'Op::StoreA({memory_index(dst)})')
            else:raise ValueError(operands)
    elif name=='add' and operands.endswith(',%esi'):base+=int(operands.split(',')[0][1:],0)
    elif name in ['add','sub','imul'] and operands.endswith(',%eax'):
        op=dict(add='AddA',sub='SubA',imul='MulA')[name];ops.append(f'Op::{op}({memory_index(operands.split(",")[0])})')
    elif name=='call':ops.append(f'Op::Call({int.from_bytes(raw[1:],"little")},{base//4})')
    elif name in ['push','pop'] and operands=='%esi':pass
    elif name=='add' and operands in ['$0x7c,%esp','$0x3c,%esp','$0x20,%esp']:pass
    elif name=='ret' and not operands:pass
    else:raise ValueError((address,name,operands))
    i+=1
def fnv64(data):
    h=0xcbf29ce484222325
    for b in data:h=((h^b)*0x100000001b3)&0xffffffffffffffff
    return h
exe=Path('D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe').read_bytes()
if hashlib.sha256(exe).hexdigest()!='80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c':raise ValueError('Different original executable')
sine=struct.unpack_from('<257H',exe,0x90bd38-0x400000)
text='// Generated from CAR_TRANNY.abk by tools/vehicle-audio-whine-tranny-graph.py.\n'
text+=f'const CODE_FNV64:u64=0x{fnv64(bank[code:data]):016x};\nconst DATA_FNV64:u64=0x{fnv64(bank[data:data+size]):016x};\n'
text+=f'const RESOURCE_FNV64:u64=0x{fnv64(bank[data+size:0xc00]):016x};\n'
text+='const PROGRAM:&[Op]=&[\n'+''.join(f'{op},\n' for op in ops)+'];\n'
text+='const SINE_QUARTER:[u16;257]=[\n'+','.join(map(str,sine))+'];\n'
(root/'crates/nfsmw-drive/src/audio_tranny_bank_program.rs').write_text(text)
import subprocess
subprocess.run(['rustfmt','--edition','2021',str(root/'crates/nfsmw-drive/src/audio_tranny_bank_program.rs')],check=True)
summary['graph_operations']=len(ops)
summary['code_fnv64']=f'{fnv64(bank[code:data]):016x}'
summary['template_fnv64']=f'{fnv64(bank[data:data+size]):016x}'
(root/'analysis/m5/vehicle-audio-whine-tranny-graph.json').write_text(json.dumps(summary,indent=2)+'\n')
print('Generated graph operations',len(ops))
