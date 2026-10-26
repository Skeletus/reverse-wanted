"""Read-only BMW/shared-TVR powertrain and audio-attribute comparison."""
import importlib.util
import json
from pathlib import Path
import struct

spec = importlib.util.spec_from_file_location('mapping_helpers', Path(__file__).with_name('inspect_m5_audio_mapping.py'))
m = importlib.util.module_from_spec(spec)
spec.loader.exec_module(m)
root = Path('D:/NFS MW/Need for Speed Most Wanted 2005')
data, a, v, relocation, source = m.carrier(root/'GLOBAL/attributes.bin')
word = m.word
classes = dict(pvehicle=0x4a97ec8f, engine=0xf1f5fbc7, transmission=0x07a7a3e5, engineaudio=0x50eab0e6)


def f32(bits):
    return struct.unpack('<f',struct.pack('<I',bits))[0]


schemas = {}
for name, cls in classes.items():
    hits = []
    start = 0
    while True:
        p = v.find(struct.pack('<I',cls),start)
        if p < 0:
            break
        start = p+4
        link = relocation.get((0,p+12))
        if not link or link[0] != 1:
            continue
        n, size = word(v,p+8),word(v,p+16)
        if not (0<n<256 and 0<size<4096):
            continue
        fields = []
        for at in range(link[1],link[1]+n*16,16):
            key, typ, off, stride, count, flags = struct.unpack_from('<IIHHHH',a,at)
            fields.append(dict(key=f'{key:08x}',type=f'{typ:08x}',offset=off,stride=stride,count=count,flags=flags))
        hits.append(dict(cls=f'{cls:08x}',record_v=p,record_file=source['v_start']+p,layout_bytes=size,fields=fields))
    if len(hits) != 1:
        raise ValueError(('missing/ambiguous schema',name,hits))
    schemas[name] = hits[0]

records = {}
for (section,slot), link in relocation.items():
    p = slot-28
    if section != 0 or p<0 or p+32>len(v) or word(v,p+16) != 0:
        continue
    cls = word(v,p+4)
    if cls not in classes.values():
        continue
    count,prefix = word(v,p+12),word(v,p+24)
    if count != word(v,p+20) or count>256 or prefix>256:
        continue
    fields = {}
    for at in range(p+32+prefix*4,p+32+prefix*4+count*12,12):
        key, immediate,flags = struct.unpack_from('<III',v,at)
        fields[key] = dict(offset_v=at,offset_file=source['v_start']+at,raw=immediate,flags=flags,
            target=relocation.get((0,at+4)))
    item = dict(node=word(v,p),cls=cls,parent=word(v,p+8),record_file=source['v_start']+p,
        layout_target=link,fields=fields)
    if (cls,item['node']) in records:
        raise ValueError('duplicate class/node record')
    records[cls,item['node']] = item


def inherited(cls,node,key):
    chain=[]
    while node:
        if node in chain:
            raise ValueError('parent cycle')
        chain.append(node)
        rec = records[cls,node]
        if key in rec['fields']:
            return rec,rec['fields'][key],chain
        node=rec['parent']
    return None,None,chain


def field_bytes(item,size):
    if item['target']:
        section,off=item['target']
        buf=a if section==1 else v
        value=buf[off:off+size]
        if len(value)!=size:
            raise ValueError('field payload bounds')
        return value
    if size>4:
        raise ValueError('unrelocated long field')
    return struct.pack('<I',item['raw'])[:size]


def array(item, value_type=None):
    raw=field_bytes(item,8)
    low,high,stride=struct.unpack('<HHI',raw)
    if not (0<stride<=64 and high<=low<=256):
        raise ValueError(('array bounds',low,high,stride))
    payload=field_bytes(item,8+high*stride)[8:]
    result=dict(header_low_u16=low,header_high_u16=high,element_stride=stride,
        active_count_high_u16=high,bytes_hex=payload.hex(' '))
    if stride==12:
        result['refs']=[dict(cls=f'{word(payload,i*12):08x}',node=f'{word(payload,i*12+4):08x}',flags=f'{word(payload,i*12+8):08x}')for i in range(high)]
    elif stride==4:
        result['words']=[f'{x:08x}'for x in struct.unpack('<'+str(high)+'I',payload)]
        if value_type=='3c16ec5e':
            result['floats']=list(struct.unpack('<'+str(high)+'f',payload))
    return result


def refs(node,cls):
    rec,item,chain=inherited(classes['pvehicle'],node,cls)
    return dict(source_node=f'{rec["node"]:08x}',field_file=item['offset_file'],parent_chain=[f'{n:08x}'for n in chain],
        **array(item))if item else dict(missing=True,parent_chain=[f'{n:08x}'for n in chain])


def string_at(section,slot):
    target=relocation.get((section,slot))
    if not target:
        return None
    buf=a if target[0]==1 else v
    stop=buf.find(b'\0',target[1],target[1]+256)
    return buf[target[1]:stop].decode('ascii')if stop>=0 else None


def dense(rec,off):
    section,layout=rec['layout_target']
    return word(a if section==1 else v,layout+off)


def normalize_sparse(class_name,node):
    cls=classes[class_name]
    output=[]
    for schema in schemas[class_name]['fields']:
        # Dense fields have original flag bit1 and are stored in their fully
        # emitted collection layout. Sparse fields require parent traversal.
        if schema['flags']&2:
            continue
        rec,item,chain=inherited(cls,node,int(schema['key'],16))
        result=dict(schema,found=item is not None,parent_chain=[f'{n:08x}'for n in chain])
        if item:
            result.update(source_node=f'{rec["node"]:08x}',field_file=item['offset_file'],
                local_flags=f'{item["flags"]:08x}',target=item['target'])
            if schema['flags']&1:
                result['value']=array(item,schema['type'])
            else:
                raw=field_bytes(item,schema['stride']*schema['count'])
                result['raw_hex']=raw.hex(' ')
                if len(raw)%4==0:
                    result['words']=[f'{x:08x}'for x in struct.unpack('<'+str(len(raw)//4)+'I',raw)]
                    if schema['type'] in ['3c16ec5e','a1e54784']:
                        result['floats']=list(struct.unpack('<'+str(len(raw)//4)+'f',raw))
                    if schema['type']=='939992bb':
                        result['unsigned']=list(struct.unpack('<'+str(len(raw)//4)+'I',raw))
        output.append(result)
    return output


def dense_fields(class_name,node):
    rec=records[classes[class_name],node]
    section,pos=rec['layout_target']
    buf=a if section==1 else v
    output=[]
    for schema in schemas[class_name]['fields']:
        if not schema['flags']&2:
            continue
        item=dict(schema)
        offset=pos+schema['offset']
        if schema['flags']&1:
            item['value']=array(dict(target=[section,offset]),schema['type'])
        else:
            raw=buf[offset:offset+schema['stride']*schema['count']]
            item['raw_hex']=raw.hex(' ')
            if schema['type']=='3c16ec5e' and len(raw)==4:
                item['float']=struct.unpack('<f',raw)[0]
            elif schema['type']=='939992bb' and len(raw)==4:
                item['unsigned']=word(raw,0)
        output.append(item)
    return output


def engine(node):
    rec=records[classes['engine'],node]
    result=dict(node=f'{node:08x}',record_file=rec['record_file'],layout_target=rec['layout_target'])
    result.update(idle_rpm=f32(dense(rec,0x5c)),torque_curve_domain_upper_rpm=f32(dense(rec,0x54)),
        limiter_rpm=f32(dense(rec,0x58)),rotational_scale=f32(dense(rec,0x50)),
        dense_fields=dense_fields('engine',node),sparse_inherited=normalize_sparse('engine',node))
    return result


def transmission(node):
    rec=records[classes['transmission'],node]
    section,pos=rec['layout_target']
    ar=array(dict(target=[section,pos]),'3c16ec5e')
    return dict(node=f'{node:08x}',record_file=rec['record_file'],layout_target=rec['layout_target'],
        ratio_array=ar,reverse_ratio=ar['floats'][0],neutral_ratio=ar['floats'][1],
        forward_ratios=ar['floats'][2:],final_drive=f32(dense(rec,0x80)),
        dense_fields=dense_fields('transmission',node),sparse_inherited=normalize_sparse('transmission',node))


def audio(node):
    rec=records[classes['engineaudio'],node]
    section,pos=rec['layout_target']
    dense_values=[]
    for field in schemas['engineaudio']['fields']:
        if not field['flags']&2:
            continue
        if field['stride']==4 and field['count']==1 and field['type'] in ['3c16ec5e','939992bb','5763da41']:
            bits=dense(rec,field['offset'])
            value=dict(field,word=f'{bits:08x}')
            if field['type']=='3c16ec5e':
                value['float']=f32(bits)
            else:
                value['unsigned']=bits
            dense_values.append(value)
    return dict(node=f'{node:08x}',record_file=rec['record_file'],layout_target=rec['layout_target'],
        strings={f'{off:02x}':string_at(section,pos+off)for off in [0xc,0x1c,0x2c,0x3c]},
        audio_rpm_min=f32(dense(rec,0x98)),audio_rpm_max=f32(dense(rec,0x9c)),
        dense_scalars=dense_values,layout_words=[f'{dense(rec,i):08x}'for i in range(0,0xa4,4)],
        sparse_inherited=normalize_sparse('engineaudio',node))


vehicles=[]
for (cls,node),rec in records.items():
    if cls!=classes['pvehicle']:
        continue
    section,pos=rec['layout_target']
    ar=refs(node,classes['engineaudio'])
    vehicles.append(dict(node=f'{node:08x}',model_name=string_at(section,pos+0x1c),vehicle_name=string_at(section,pos+0x24),
        parent=f'{rec["parent"]:08x}',engineaudio=ar))
shared=[]
for owner in vehicles:
    if not any(ref['node']=='799fb9ea'for ref in owner['engineaudio'].get('refs',[])):
        continue
    node=int(owner['node'],16)
    en,tra=refs(node,classes['engine']),refs(node,classes['transmission'])
    owner.update(engine_refs=en,transmission_refs=tra,
        engines=[engine(int(ref['node'],16))for ref in en.get('refs',[])],
        transmissions=[transmission(int(ref['node'],16))for ref in tra.get('refs',[])],
        sparse_pvehicle=normalize_sparse('pvehicle',node),dense_pvehicle=dense_fields('pvehicle',node))
    shared.append(owner)
h=m.load_hash()
profiles=[audio(h(name))for name in ['tvr_cerb','bmw_m3_e','bmw_m3_c','bmw_m3_a','default']]
for profile in profiles:
    profile['pvehicle_array_owners']=[dict(node=owner['node'],vehicle_name=owner['vehicle_name'],model_name=owner['model_name'],
        array_index=index)for owner in vehicles for index,ref in enumerate(owner['engineaudio'].get('refs',[]))
        if ref['node']==profile['node']]
asset_spec=importlib.util.spec_from_file_location('audio_asset_helpers',Path(__file__).with_name('inspect_m5_audio_assets.py'))
asset_helpers=importlib.util.module_from_spec(asset_spec)
asset_spec.loader.exec_module(asset_helpers)
assets=[]
filenames=sorted({value for profile in profiles for offset,value in profile['strings'].items()if offset!='3c' and value})
for filename in filenames:
    path=root/'SOUND/ENGINE'/filename
    if filename.lower().endswith('.gin'):
        item=asset_helpers.gin(path)
        for key in ['rpm_to_sample_positions','cycle_to_sample_positions']:
            item.pop(key)
        assets.append(item)
    else:
        item=asset_helpers.bank(path)
        item.pop('modules')
        assets.append(item)
out=dict(source=source,schemas=schemas,vehicles=vehicles,shared_tvr_cerb_owners=shared,
    actual_tvr_named_model_vehicles=[x for x in vehicles if any('tvr'in (x.get(k)or'').lower() or 'cerbera'in (x.get(k)or'').lower()for k in ['model_name','vehicle_name'])],
    selected_audio_comparisons=profiles,selected_sound_assets=assets,
    limits=['Dense layout scalars follow emitted original layouts; sparse fields traverse original parents.',
        'Array header highu16 is original active count; lowu16 is retained capacity/storage field.',
        'Physical tuning-index selection and runtime attribute mutation are outside this static audit.',
        'Shared engineaudio name does not create a retail TVR vehicle or establish TVR physical ratios.'])
path=Path('analysis/m5/vehicle-audio-transformation-assets.json')
path.write_text(json.dumps(out,indent=2),encoding='utf8')
print(json.dumps(dict(owners=[(x['node'],x['vehicle_name'])for x in shared],tvr_vehicles=out['actual_tvr_named_model_vehicles'])))
