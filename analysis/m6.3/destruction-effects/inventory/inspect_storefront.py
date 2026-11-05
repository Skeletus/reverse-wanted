"""Bounded installed storefront part resources; no native action semantics invented."""
import struct,json,hashlib
from pathlib import Path
ROOT=Path('D:/NFS MW/Need for Speed Most Wanted 2005');OUT=Path(__file__).parent
with (ROOT/'TRACKS/STREAML2RA.BUN').open('rb') as f:f.seek(0x9503000);b=f.read(0x42c80)
def chunks(s,e):
 p=s
 while p<e:
  k,n=struct.unpack_from('<II',b,p);end=p+8+n;assert end<=e;yield k,p+8,end;p=end
solids=[]
for t,s,e in chunks(0,len(b)):
 if t!=0x80134000:continue
 for k,ss,ee in chunks(s,e):
  if k!=0x80134010:continue
  header=next((a+15)&~15 for x,a,z in chunks(ss,ee) if x==0x134011);key=struct.unpack_from('<I',b,header+16)[0]
  if key!=0x94cdab18 and not 0xb9585380<=key<=0xb9585386:continue
  name=b[header+160:b.index(0,header+160)].decode();data=[];materials=[];names=[]
  for x,a,z in chunks(ss,ee):
   if x!=0x80134100:continue
   for y,c,d in chunks(a,z):
    if y==0x134b01:data.append(b[(c+127)&~127:d])
    if y==0x134b02:
     raw=b[(c+15)&~15:d];assert len(raw)%104==0;materials=[raw[q:q+104]for q in range(0,len(raw),104)]
    if y==0x134c02:names.append(b[c:d].split(b'\0')[0].decode())
  fm=[]
  for m in materials:
   fmt=struct.unpack_from('<I',m,48)[0]
   if not fm or fm[-1]!=fmt:fm.append(fmt)
  assert len(data)==len(fm)
  pts=[]
  for raw,fmt in zip(data,fm):
   assert fmt in (0,1,3,4,5,6)
   stride=60 if fmt in (1,3) else 36
   assert len(raw)%stride==0
   pts += [struct.unpack_from('<3f',raw,q)for q in range(0,len(raw),stride)]
  solids.append({'key':f'{key:08x}','name':name,'header_file_offset':0x9503000+header,'solid_file_offset':0x9503000+ss-8,'solid_bytes':ee-ss+8,'materials':names,'vertices':len(pts),'raw_vertex_bounds_min':[min(p[i]for p in pts)for i in range(3)],'raw_vertex_bounds_max':[max(p[i]for p in pts)for i in range(3)],'header_raw_hex':b[header:header+160].hex()})
base=OUT.parents[3]
models=json.loads((base/'analysis/m6.3/inventory/collision-models.json').read_text())
model=next(m for m in models if m['key']=='0xb49b5a9f');collisions=[]
for i,s in enumerate(model['records_raw_hex']):
 r=bytes.fromhex(s);signed=struct.unpack('<24h',r)
 collisions.append({'record':i,'source_offset':model['header_offset']+16+i*48,'raw_hex':s,'quaternion_i16':signed[:4],'translation_i16':signed[4:7],'flags':f'{signed[7]&65535:04x}','half_extents_i16':signed[8:11],'byte16':r[22],'byte17':r[23],'center_i16':signed[12:15],'child_link_i16':signed[15],'part_marker':f'{struct.unpack_from("<I",r,40)[0]:08x}'})
report={'source':'TRACKS/STREAML2RA.BUN','geometry_sector':2268,'stream_offset':0x9503000,'stream_bytes':len(b),'section_sha256':hashlib.sha256(b).hexdigest(),'solids':solids,'source_collision_model':model,'collision_records':collisions,'limits':['Collision numeric fields retained per existing shape offsets; native688660 floors decoded half-extents at .025 before inertia. Full physics admission remains separate.','Vertex positions are raw model coordinates; no guessed fragment transform or velocity.','This resource evidence alone does not establish destruction eligibility or runtime support.']}
attrs=json.loads((base/'analysis/m6.3/attributes/inventory.json').read_text())['records']
lookup={r['key']:r for r in attrs if r['class']['key']=='ce70d7db'}
r=lookup['fe7c4618'];chain=[];fields={}
while r:
 chain.append(r['key'])
 for field in r['fields']:fields.setdefault(field['key'],field)
 r=lookup.get(r['parent']['key'])
report['glass_fragment_attribute']={'source':lookup['fe7c4618'],'inheritance':chain,'inherited_fields':fields,'mass':lookup['fe7c4618']['layout_raw']['float_at_14'],'vehicle_unaffected':bool(lookup['fe7c4618']['layout_raw']['bytes_at_1c'][0]),'contact_release_threshold':lookup['fe7c4618']['layout_raw']['float_at_18'],'inertia_multiplier':list(struct.unpack('<3f',bytes.fromhex(fields['fb19212f']['target']['raw_preview_hex'])[:12])),'simple_body_selector':fields['ee0011e3']['immediate'],'limits':'The contact-release scalar is not a proved fracture trigger; fragment flags and native motion constructor remain separately required.'}
(OUT/'storefront-contract.json').write_text(json.dumps(report,indent=2)+'\n',encoding='utf-8')
print(json.dumps([{k:r[k]for k in ['key','name','vertices','raw_vertex_bounds_min','raw_vertex_bounds_max']}for r in solids],indent=2))
