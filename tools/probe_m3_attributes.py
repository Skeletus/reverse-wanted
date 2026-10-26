"""Bounded read-only VPAK BMW physics record probe. Names via native hash; scalar semantics remain unconfirmed."""
from pathlib import Path
import ast,struct,json,hashlib
src=ast.parse(Path('tools/probe_bmw_assembly.py').read_text());ns={'struct':struct}
exec(compile(ast.Module(body=[n for n in src.body if isinstance(n,ast.FunctionDef) and n.name=='vlt_hash'],type_ignores=[]),'native-vlt-hash','exec'),ns)
h=ns['vlt_hash'];source=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\GLOBAL\attributes.bin');b=source.read_bytes()
_,asz,bsz,astart,bstart=struct.unpack_from('<5I',b,16);a=b[astart:astart+asz];v=b[bstart:bstart+bsz]
assert b[:4]==b'VPAK' and len(a)==asz and len(v)==bsz
rel={};pos=0
while pos<len(v):
 tag,size=struct.unpack_from('<4sI',v,pos);assert size>=8 and pos+size<=len(v)
 if tag==b'NrtP':
  section=None
  for p in range(pos+8,pos+size,12):
   slot,flags,target=struct.unpack_from('<3I',v,p)
   if flags&65535==2:section=flags>>16
   if flags==0x10003:rel[section,slot]=target
 pos+=size
classes=['engine','transmission','brakes','chassis','tires','pvehicle','ecar'];rows=[]
for name in ['bmwm3gtr','bmwm3gtre46']:
 for cls in classes:
  needle=struct.pack('<2I',h(name),h(cls));rp=v.find(needle);assert rp>=0 and v.find(needle,rp+1)<0
  lp=rel[0,rp+28];nfields,nprefix=struct.unpack_from('<I',v,rp+12)[0],struct.unpack_from('<I',v,rp+24)[0]
  fp=rp+32+nprefix*4;fields=[]
  for p in range(fp,fp+nfields*12,12):
   key,placeholder,flags=struct.unpack_from('<3I',v,p);target=rel.get((0,p+4))
   fields.append(dict(key=hex(key),flags=hex(flags),target_a=hex(target) if target else None,hex32=a[target:target+32].hex() if target else None))
  # End at next known layout, bounded to 256 bytes; these are raw words, not claimed scalars.
  following=sorted(t for (s,p),t in rel.items() if s==0 and t>lp)
  end=min(lp+256,following[0] if following else asz)
  words=[dict(offset=hex(p-lp),u32=hex(struct.unpack_from('<I',a,p)[0]),f32=struct.unpack_from('<f',a,p)[0]) for p in range(lp,end-3,4)]
  rows.append(dict(name=name,cls=cls,class_hash=hex(h(cls)),record_file=hex(bstart+rp),layout_file=hex(astart+lp),layout_a=hex(lp),words=words,fields=fields))
out=dict(source=str(source),sha256=hashlib.sha256(b).hexdigest(),method='Reuse native-confirmed lowercase VLT hash and M1 relocation roles; names are hash matches; raw float interpretations are not semantics.',records=rows)
Path('analysis/m3/native-attribute-records.json').write_text(json.dumps(out,indent=2))
for r in rows:
 if r['name']=='bmwm3gtre46':print(r['cls'],r['layout_file'],[(w['offset'],round(w['f32'],4)) for w in r['words']])
