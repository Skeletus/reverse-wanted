from pathlib import Path
import json,struct,re,hashlib
root=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005'); out=Path(r'D:\Repositorios Github\reverse-most-wanted\analysis\asset-formats')
rels=['CARS/BMWM3GTR/GEOMETRY.BIN','CARS/BMWM3GTR/TEXTURES.BIN','GLOBAL/attributes.bin','GLOBAL/FE_ATTRIB.bin','TRACKS/L2RA.BUN','GLOBAL/THINSCREEN_GLOBAL.BUN']
result=[]
for rel in rels:
 b=(root/rel).read_bytes(); row={'path':rel,'size':len(b),'sha256':hashlib.sha256(b).hexdigest()}
 row['strings_first_30']=[{'offset':m.start(),'text':m.group().decode('ascii')} for m in re.finditer(rb'[ -~]{6,}',b)][:30]
 def walk(start,end,depth=0):
  arr=[]; pos=start
  while pos+8<=end:
   ident,n=struct.unpack_from('<II',b,pos); nex=pos+8+n
   if nex>end: return {'error_offset':pos,'bad_length':n,'chunks':arr}
   r={'offset':pos,'id':f'0x{ident:08X}','length':n}
   if ident&0x80000000 and n and depth<3: r['children']=walk(pos+8,nex,depth+1)
   arr.append(r); pos=nex
  return {'complete':pos==end,'chunks':arr}
 if b[:4]!=b'VPAK': row['tree']=walk(0,len(b))
 result.append(row)
(out/'representative-details.json').write_text(json.dumps(result,indent=2))
for r in result:
 print(r['path'],r['sha256']); print(json.dumps(r['strings_first_30'][:10]));
 if 'tree' in r: print(json.dumps(r['tree'])[:3000])
