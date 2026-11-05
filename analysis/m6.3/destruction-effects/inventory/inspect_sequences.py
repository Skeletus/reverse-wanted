"""Read-only sequence CARP inventory and exact original placement candidate joins."""
import csv,hashlib,json,re,struct,sys
from pathlib import Path
BASE=Path(__file__).resolve().parents[4]
sys.path.insert(0,str(BASE/'tools'))
from inspect_m5_audio_mapping import carrier,load_hash
ROOT=Path('D:/NFS MW/Need for Speed Most Wanted 2005');OUT=Path(__file__).parent
b=(ROOT/'TRACKS/L2RA.BUN').read_bytes()
_,a,v,rel,identity=carrier(ROOT/'GLOBAL/attributes.bin');h=load_hash()
names={}
for m in re.finditer(rb'[A-Za-z_][A-Za-z0-9_]{2,}',a):
 s=m.group().decode();names.setdefault(h(s),set()).add(s)
attrs=json.loads((BASE/'analysis/m6.3/attributes/inventory.json').read_text())['records']
attrs={r['key']:r for r in attrs if r['class']['key']=='ce70d7db'}
placements=json.loads((BASE/'analysis/m6.3/inventory/prop-placement-34027.json').read_text())
sequences=[]
hierarchies=[]
def walk(s,e):
 p=s
 while p+8<=e:
  tag,n=struct.unpack_from('<II',b,p);stop=p+8+n
  if stop>e:raise ValueError('chunk outside parent')
  if tag==0x3410c:
   key,cnt=struct.unpack_from('<II',b,p+8)
   assert n==8+cnt*16
   parts=[]
   for i in range(cnt):
    at=p+16+i*16;marker,solid,zero,packed=struct.unpack_from('<4I',b,at)
    parts.append({'index':i,'file_offset':at,'marker_key':f'{marker:08x}','solid_key':f'{solid:08x}','raw_word8':zero,'raw_hierarchy_word':f'{packed:08x}'})
   hierarchies.append({'source':'TRACKS/L2RA.BUN','chunk_file_offset':p,'root_solid_key':f'{key:08x}','parts':parts})
  if tag==0x3b811:
   base=(p+23)&~15
   if b[base:base+4]!=b'PRAC':base+=16
   assert b[base:base+4]==b'PRAC'
   magic,flags,count,table=struct.unpack_from('<4I',b,base)
   assert flags==0x1a and base+table*16+count*16<=stop
   entries=[]
   for i in range(count):
    at=base+table*16+i*16;kind,f,key,offset=struct.unpack_from('<4I',b,at);start=at+offset;size=f>>8
    assert f&2 and base<=start<=start+size<=stop
    raw=b[start:start+size]
    row={'tag':f'{kind:08x}','key':f'{key:08x}','descriptor_file_offset':at,'payload_file_offset':start,'payload_bytes':size,'raw_hex':raw.hex()}
    if kind==0x53747273 or kind>>16 in (0x6353,0x694e):row['strings']=[x.decode('ascii') for x in raw.split(b'\0') if x]
    if kind>>16==0x656c:
     cnt=struct.unpack_from('<I',raw)[0];assert 16+16*cnt<=size
     row['action_records']=[]
     for j in range(cnt):
      d=16+j*16;t,length,offset,z=struct.unpack_from('<4I',raw,d);r=d+offset
      assert z==0 and 0<=r<=r+length<=size
      words=struct.unpack_from('<'+'I'*(length//4),raw,r)
      row['action_records'].append({'descriptor_file_offset':start+d,'payload_file_offset':start+r,'type':f'{t:08x}','byte_count':length,'words':[f'{w:08x}' for w in words],'hash_matched_attribute_names':{str(k):sorted(names[w]) for k,w in enumerate(words) if w in names}})
    entries.append(row)
   seqname=next((r for r in entries if int(r['tag'],16)>>16==0x694e),None)
   sequences.append({'source':'TRACKS/L2RA.BUN','chunk_file_offset':p,'chunk_bytes':n,'carp_file_offset':base,'name':seqname['strings'][0] if seqname else None,'name_hash':seqname['key'] if seqname else None,'entries':entries})
  if tag&0x80000000:walk(p+8,stop)
  p=stop
walk(0,len(b))
selected=['glass','storefront','wood_slat_fence','picket_fence','chlink_fnc','mediummetalpost','crate']
candidates=[]
for name in selected:
 r=next(r for r in attrs.values() if name in r['candidate_names'])
 key=r['key'];rows=[p for p in placements if p['smackable_key']=='0x'+key]
 seqkey=r['layout_raw']['words'][2];seq=[s for s in sequences if s['name_hash']==seqkey]
 candidates.append({'archetype':name,'attribute_key':key,'classification':'candidate_not_accepted_destructible','implementation_support':'none_for_destruction','source_attribute':r,'placement_count':len(rows),'sequences':[{k:s[k] for k in ['name','name_hash','chunk_file_offset','chunk_bytes']} for s in seq],'placements':rows,'missing_acceptance_dependencies':['native transition and action consumer','fragment model/marker lookup','audio/emitter resolution','reset lifecycle']})
report={'source':{'file':'TRACKS/L2RA.BUN','bytes':len(b),'sha256':hashlib.sha256(b).hexdigest()},'attribute_source':identity,'scope':'All bounded 3b811 CARP sequences in L2RA; chosen exact34027 candidates. No name-based behavior classification.','sequence_count':len(sequences),'sequences':sequences}
(OUT/'hierarchies.json').write_text(json.dumps({'source':report['source'],'hierarchies':hierarchies},indent=2)+'\n',encoding='utf-8')
(OUT/'sequences.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
status='investigation_only'
support_path=OUT/'runtime-support.json'
if support_path.exists():
 support=json.loads(support_path.read_text(encoding='utf-8'))
 for candidate in candidates:
  if candidate['attribute_key']==support['source_attribute']:
   assert {r['row_offset'] for r in candidate['placements']}=={r['stable_registration_offset'] for r in support['placements']}
   candidate['classification']='verified_breakable'
   candidate['implementation_support']='enabled_bounded_storefront_runtime'
   candidate['runtime_support_inventory']='runtime-support.json'
   candidate['missing_acceptance_dependencies']=['Full native fragment collision category/narrowphase parity is unresolved','Additional source effect branches and full native effect/audio policies remain scoped in milestone fidelity gaps','Matched original-game measurement is unavailable']
   status='candidate_inventory_with_verified_storefront_runtime'
(OUT/'candidates.json').write_text(json.dumps({'status':status,'candidates':candidates},indent=2)+'\n',encoding='utf-8')
print(json.dumps({'sequences':len(sequences),'candidates':[(r['archetype'],r['placement_count'],r['sequences']) for r in candidates]},indent=2))
