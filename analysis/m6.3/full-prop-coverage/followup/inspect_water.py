import json,sys,struct
from pathlib import Path
sys.path.insert(0,'tools');from inspect_m5_audio_mapping import carrier,load_hash,word
_,a,v,rel,id=carrier(Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\GLOBAL\attributes.bin'))
def rec(cls,k):
 p=v.find(struct.pack('<II',k,cls)); assert p>=0 and v.find(struct.pack('<II',k,cls),p+1)<0
 count,prefix=word(v,p+12),word(v,p+24)
 fields=[]
 for q in range(p+32+4*prefix,p+32+4*prefix+12*count,12):
  f,val,flags=struct.unpack_from('<III',v,q); target=rel.get((0,q+4));raw=b''
  if target: sec,at=target;raw=[v,a][sec][at:at+64]
  fields.append({'key':f'{f:08x}','value':f'{val:08x}','flags':f'{flags:08x}','target':target,'raw':raw.hex()})
 target=rel.get((0,p+28)); sec,at=target
 return {'class':f'{cls:08x}','key':f'{k:08x}','offset':p,'layout_target':target,'fields':fields},[v,a][sec],at
r,buf,at=rec(0xebcee74c,0x93793a27);effect_record=r;print(json.dumps(r,indent=2))
g,b,o=rec(0xaba86e60,0x898ee059)
g['raw']=b[o:o+0x88].hex();print('GROUP',g)
count=struct.unpack_from('<H',b,o+2)[0]
profiles=[]
for i in range(count):
 cls,key,unused=struct.unpack_from('<III',b,o+8+i*12)
 r,buf,at=rec(cls,key);r['raw']=buf[at:at+0x118].hex();r['floats']={f'{j:03x}':struct.unpack_from('<f',buf,at+j)[0] for j in range(0,0x110,4)};profiles.append(r)
 print(hex(key),'texture',hex(word(buf,at+0x98)),'flags',buf[at+0x110:at+0x118].hex(), 'unsupported',[(hex(q),hex(word(buf,at+q))) for q in [0xc8,0x10c,0xcc,0xf4]])
Path('analysis/m6.3/full-prop-coverage/followup/water-particle-profiles.json').write_text(json.dumps({'effect':effect_record,'group':g,'profiles':profiles},indent=2))

