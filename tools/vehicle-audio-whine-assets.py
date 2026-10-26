"""Read-only BMW induction and auxiliary audio mapping audit; no PCM export."""
import hashlib
import importlib.util
import json
from pathlib import Path
import struct

here = Path(__file__).resolve().parent
def module(name, filename):
    spec = importlib.util.spec_from_file_location(name, here/filename)
    out = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(out)
    return out
m = module('mapping', 'inspect_m5_audio_mapping.py')
assets = module('audio_metadata', 'inspect_m5_audio_assets.py')
root = Path('D:/NFS MW/Need for Speed Most Wanted 2005')
data, a, v, rel, provenance = m.carrier(root/'GLOBAL/attributes.bin')
h, w = m.load_hash(), m.word
names = ['pvehicle','induction','turbo','turboaudio','engineaudio','engine',
         'transmission','inductionaudio','supercharger','superchargeraudio','turbosfx']
keys = {h(s):s for s in names}
keys[0xff77f451]='unnamed_class_ff77f451' # Native engineaudio+30 AttrRef.

def raw(link, size):
    section, p = link
    buf = a if section == 1 else v
    if p < 0 or p+size > len(buf):
        raise ValueError('payload outside source section')
    return buf[p:p+size]

schemas = {}
for key, name in keys.items():
    candidates, start = [], 0
    while True:
        p = v.find(struct.pack('<I', key), start)
        if p < 0:
            break
        start = p+4
        link = rel.get((0,p+12))
        if not link or link[0] != 1 or p+20 > len(v):
            continue
        n, size = w(v,p+8), w(v,p+16)
        if not 0<n<256 or not 0<size<4096:
            continue
        fields = []
        for i in range(n):
            field, typ, off, stride, count, flags = struct.unpack('<IIHHHH',raw((1,link[1]+i*16),16))
            fields.append(dict(key=f'{field:08x}',known_name=keys.get(field),type=f'{typ:08x}',
                               offset=off,stride=stride,count=count,flags=flags))
        candidates.append(dict(cls=f'{key:08x}',source_name_hash=name,record_v=p,
                               layout_bytes=size,fields=fields))
    if len(candidates)>1:
        raise ValueError(('ambiguous schema',name))
    if candidates:
        schemas[key]=candidates[0]

records = {}
for (sec, slot), link in rel.items():
    p = slot-28
    if sec != 0 or p<0 or p+32>len(v) or w(v,p+16)!=0:
        continue
    cls = w(v,p+4)
    if cls not in schemas:
        continue
    count, prefix = w(v,p+12), w(v,p+24)
    if count != w(v,p+20) or count>256 or prefix>256:
        continue
    fields={}
    for at in range(p+32+prefix*4,p+32+prefix*4+count*12,12):
        key, value, flags=struct.unpack_from('<III',v,at)
        fields[key]=dict(raw=value,flags=flags,target=rel.get((0,at+4)),source_file=provenance['v_start']+at)
    key=(cls,w(v,p))
    if key in records:
        raise ValueError('duplicate collection')
    records[key]=dict(cls=cls,node=key[1],parent=w(v,p+8),layout=link,fields=fields,
                      source_file=provenance['v_start']+p)

def inherited(cls,node,key):
    chain=[]
    while node:
        if node in chain:
            raise ValueError('inheritance cycle')
        chain.append(node)
        rec=records[cls,node]
        if key in rec['fields']:
            return rec,rec['fields'][key],chain
        node=rec['parent']
    return None,None,chain

def text(link):
    value=raw(link,min(256,len(a if link[0]==1 else v)-link[1])).split(b'\0')[0]
    return value.decode('ascii') if value and all(32<=b<127 for b in value) else None

def describe(cls,node):
    rec=records[cls,node]
    schema=schemas[cls]
    out=dict(cls=f'{cls:08x}',class_name=keys[cls],node=f'{node:08x}',
             parent=f'{rec["parent"]:08x}',source_file=rec['source_file'],
             layout=rec['layout'],layout_hex=raw(rec['layout'],schema['layout_bytes']).hex(' '),fields=[])
    sec,pos=rec['layout']
    out['strings']=[dict(offset=i,text=text(rel[sec,pos+i]))for i in range(0,schema['layout_bytes']-3,4)
                    if (sec,pos+i) in rel and text(rel[sec,pos+i])]
    for field in schema['fields']:
        f=dict(field)
        if field['flags']&2:
            item=dict(raw=0,flags=field['flags'],target=(sec,pos+field['offset']))
            source,chain=rec,[node]
        else:
            source,item,chain=inherited(cls,node,int(field['key'],16))
        f.update(found=item is not None,parent_chain=[f'{x:08x}'for x in chain])
        if item:
            f.update(source_node=f'{source["node"]:08x}')
            if field['flags']&1:
                if not item['target']:
                    raise ValueError('array lacks relocation')
                low,high,stride=struct.unpack('<HHI',raw(item['target'],8))
                header=16 if stride&0x80000000 else 8
                stride &= 0x7fffffff
                if not 0<stride<4096 or not high<=low<=4096:
                    raise ValueError('bad original array')
                payload=raw((item['target'][0],item['target'][1]+header),high*stride)
                f.update(capacity=low,count=high,stride=stride,payload_offset=header,payload_hex=payload.hex(' '))
                if stride==12:
                    f['refs']=[dict(cls=f'{x:08x}',node=f'{y:08x}',flags=z) for x,y,z in struct.iter_unpack('<III',payload)]
                elif stride==16 and field['type']=='5fde6463':
                    f['refs']=[dict(cls=f'{x:08x}',node=f'{y:08x}',flags=z,threshold=q)
                               for x,y,z,q in struct.iter_unpack('<IIII',payload)]
                elif stride==4:
                    f['words']=[f'{x:08x}'for (x,) in struct.iter_unpack('<I',payload)]
                    if field['type']=='3c16ec5e':
                        f['floats']=[x for (x,) in struct.iter_unpack('<f',payload)]
            else:
                size=field['stride']*field['count']
                payload=raw(item['target'],size)if item['target'] else struct.pack('<I',item['raw'])[:size]
                f['payload_hex']=payload.hex(' ')
                if field['type']=='2b936eb7' and size==12:
                    x,y,z=struct.unpack('<III',payload)
                    f['refs']=[dict(cls=f'{x:08x}',node=f'{y:08x}',flags=z)]
                if size==4:
                    f['word']=f'{w(payload,0):08x}'
                    if field['type']=='3c16ec5e':
                        f['float']=struct.unpack('<f',payload)[0]
                    elif field['type']=='939992bb':
                        f['uint']=w(payload,0)
        out['fields'].append(f)
    return out

bmw=describe(h('pvehicle'),h('bmwm3gtre46'))
ref_nodes={}
for field in bmw['fields']:
    for ref in field.get('refs',[]):
        cls,node=int(ref['cls'],16),int(ref['node'],16)
        if (cls,node)in records:
            ref_nodes[cls,node]=describe(cls,node)
profiles=[describe(cls,node) for cls,node in records if cls in [h('induction'),h('turboaudio'),h('turbosfx')]]
secondary=describe(0xff77f451,0x996d51cf)
banks=[]
for p in sorted((root/'SOUND/TURBO').glob('*.abk')):
    banks.append(assets.bank(p))
owners=[]
for cls,node in records:
    if cls!=h('pvehicle'):
        continue
    rec=records[cls,node]
    selected,item,chain=inherited(cls,node,0x0e9bfb66)
    sec,pos=rec['layout']
    row=dict(node=f'{node:08x}',parent=f'{rec["parent"]:08x}',
             model=text(rel[sec,pos+0x1c])if(sec,pos+0x1c)in rel else None,
             selector_source=f'{selected["node"]:08x}'if selected else None,
             parent_chain=[f'{n:08x}'for n in chain])
    if item:
        low,count,stride=struct.unpack('<HHI',raw(item['target'],8))
        start=16 if stride&0x80000000 else 8
        if stride&0x7fffffff!=16:
            raise ValueError('unexpected original turbo selector stride')
        payload=raw((item['target'][0],item['target'][1]+start),count*16)
        row['refs']=[dict(cls=f'{x:08x}',node=f'{y:08x}',flags=z,threshold=q)
                     for x,y,z,q in struct.iter_unpack('<IIII',payload)]
    owners.append(row)
out=dict(provenance=provenance,names={s:f'{h(s):08x}'for s in names},
         schemas={keys[k]:value for k,value in schemas.items()},
         collection_counts={keys[k]:sum(cls==k for cls,node in records)for k in schemas},
         bmw=bmw,referenced_nodes=list(ref_nodes.values()),all_induction_audio_nodes=profiles,
         turbo_bank_inventory=banks,pvehicle_turbosfx_selectors=owners,
         selected_engine_bank=assets.bank(root/'SOUND/ENGINE/CAR_66_ENG_MB_EE.abk'),
         selected_transmission_bank=assets.bank(root/'SOUND/ENGINE/CAR_TRANNY.abk'),
         reverse_whine_bank=assets.bank(root/'SOUND/ENGINE/CAR_WHINE_00.abk'),
         selected_secondary_engineaudio=secondary,
         scope='Static installed VPAK1 inheritance and exact refs; native/runtime selection and audibility require separate evidence.')
dest=Path('analysis/m5/vehicle-audio-whine-assets.json')
dest.write_text(json.dumps(out,indent=2)+'\n')
print(dest)
print(out['names'])
print(out['collection_counts'])
for f in bmw['fields']:
    if f.get('refs') and f.get('known_name'):
        print(f['known_name'],f['refs'])
