"""Bounded read-only BMW selection of original SFXCTL_Shifting attributes."""
import importlib.util
import json
from pathlib import Path
import struct

spec=importlib.util.spec_from_file_location('mapping',Path(__file__).with_name('inspect_m5_audio_mapping.py'))
m=importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
data,a,v,reloc,source=m.carrier(Path('D:/NFS MW/Need for Speed Most Wanted 2005/GLOBAL/attributes.bin'))


def record(node,cls):
    needle=struct.pack('<II',node,cls)
    p=v.find(needle)
    if p<0 or v.find(needle,p+1)>=0:
        raise ValueError('Missing or ambiguous exact collection')
    count,prefix=m.word(v,p+12),m.word(v,p+24)
    fields=[]
    for off in range(p+32+prefix*4,p+32+prefix*4+count*12,12):
        fields.append(dict(key=f'{m.word(v,off):08x}',raw=m.word(v,off+4),flags=m.word(v,off+8),
            field_file=source['v_start']+off,target=reloc.get((0,off+4))))
    return dict(node=f'{node:08x}',cls=f'{cls:08x}',parent=f'{m.word(v,p+8):08x}',
        record_file=source['v_start']+p,layout=reloc[0,p+28],fields=fields)


def get(node,cls,key):
    chain=[]
    while node:
        if node in chain:
            raise ValueError('Parent cycle')
        chain.append(node)
        rec=record(node,cls)
        for field in rec['fields']:
            if field['key']==f'{key:08x}':
                return rec,field,chain
        node=int(rec['parent'],16)
    return None,None,chain


pv=0x4e085fb3
refrec,ref,refchain=get(pv,0x4a97ec8f,0x8ae8bee0)
section,offset=ref['target']
buf=a if section==1 else v
low,count,stride=struct.unpack_from('<HHI',buf,offset)
if (low,count,stride)!=(1,1,16):
    raise ValueError('BMW selection array changed')
cls,node,flags,threshold=struct.unpack_from('<IIII',buf,offset+8)
out=dict(source=source,pvehicle_node=f'{pv:08x}',selector_key='8ae8bee0',selector=ref,
    selector_source=refrec['node'],selector_parent_chain=[f'{x:08x}'for x in refchain],
    array_header=dict(low_u16=low,active_count=count,stride=stride),
    selected=dict(cls=f'{cls:08x}',node=f'{node:08x}',flags=flags,threshold_word=threshold),
    selection_evidence='4e4fd0 uses pvehicle cache+200 and layout pointer cache+208; one array element selects index0 regardless tuning threshold.',
    queried_fields={})
node_selected=node
chain=[]
while node:
    rec=record(node,cls)
    section,offset=rec['layout']
    buf=a if section==1 else v
    raw=buf[offset:offset+0x58]
    rec.update(layout_bytes=0x58,layout_hex=raw.hex(' '),layout_words=[f'{x:08x}'for x in struct.unpack('<22I',raw)])
    chain.append(rec)
    node=int(rec['parent'],16)
out['shift_parent_chain']=chain
for key,size in [(0xf040e6b0,64),(0xf2d90101,8),(0xcb89b8c8,4),(0x68da6275,64),(0x3e1a0db6,4)]:
    rec,field,parentchain=get(node_selected,cls,key)
    entry=dict(found=field is not None,parent_chain=[f'{x:08x}'for x in parentchain])
    if field:
        entry.update(field,source_node=rec['node'])
        if field['target']:
            section,offset=field['target']
            buf=a if section==1 else v
            if key in [0xf2d90101,0xf040e6b0]:
                low,count,stride_word=struct.unpack_from('<HHI',buf,offset)
                stride=stride_word & 0x7fffffff
                payload_offset=8+(8 if stride_word & 0x80000000 else 0)
                size=payload_offset+count*stride
                entry.update(array_header=dict(low_u16=low,active_count=count,stride=stride,
                    raw_stride_word=f'{stride_word:08x}',payload_offset=payload_offset,
                    evidence='453890; ev_ddffdef40d3e7b36cde9e11d753c0b02affda8cd41b2874d3370827ab5c94d15'))
            raw=buf[offset:offset+size]
        else:
            raw=struct.pack('<I',field['raw'])
        entry.update(raw_hex=raw.hex(' '),words=[f'{x:08x}'for x in struct.unpack('<'+str(len(raw)//4)+'I',raw)])
        if key in [0xf040e6b0,0x68da6275]:
            start=entry['array_header']['payload_offset'] if key==0xf040e6b0 else 0
            entry['payload_floats']=list(struct.unpack('<16f',raw[start:]))
            entry['payload_words']=[f'{x:08x}'for x in struct.unpack('<16I',raw[start:])]
        elif key==0xf2d90101:
            entry['payload_u16']=list(struct.unpack('<'+str((len(raw)-8)//2)+'H',raw[8:]))
        elif key==0xcb89b8c8:
            entry['u16_pair']=list(struct.unpack('<HH',raw))
    out['queried_fields'][f'{key:08x}']=entry

schema=[]
start=0
while True:
    p=v.find(struct.pack('<I',cls),start)
    if p<0:
        break
    start=p+4
    target=reloc.get((0,p+12))
    if not target or target[0]!=1:
        continue
    count,size=m.word(v,p+8),m.word(v,p+16)
    if not 0<count<128 or size!=0x58:
        continue
    for off in range(target[1],target[1]+count*16,16):
        key,typ,offset,stride,count,flags=struct.unpack_from('<IIHHHH',a,off)
        schema.append(dict(key=f'{key:08x}',type=f'{typ:08x}',offset=offset,stride=stride,count=count,flags=flags))
out['schema']=schema
for rec in chain:
    values=[]
    raw=bytes.fromhex(rec['layout_hex'])
    for field in schema:
        if field['flags']&2 and field['stride']==4 and field['count']==1:
            bits=m.word(raw,field['offset'])
            item=dict(field,word=f'{bits:08x}')
            if field['type']=='3c16ec5e':
                item['float']=struct.unpack('<f',struct.pack('<I',bits))[0]
            elif field['type']=='939992bb':
                item['unsigned']=bits
            values.append(item)
    rec['typed_dense']=values
rec,field,parentchain=get(pv,0x4a97ec8f,0x170d5554)
out['pvehicle_170d5554']=dict(found=field is not None,parent_chain=[f'{x:08x}'for x in parentchain])
if field:
    out['pvehicle_170d5554'].update(field,source_node=rec['node'])
out['selected_layout_words']=chain[0]['layout_words']
out['selected_typed_dense']=chain[0]['typed_dense']
Path('analysis/m5/vehicle-audio-mp3-mix-selected-shift.json').write_text(json.dumps(out,indent=2))
print(json.dumps(dict(selected=out['selected'],queried_fields=out['queried_fields'])))
