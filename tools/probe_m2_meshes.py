"""Read-only bounded track mesh/TPK inventory. Keeps source offsets; no guessed decoding."""
import argparse,collections,json,mmap,struct
from pathlib import Path
p=argparse.ArgumentParser();p.add_argument('game_root',type=Path);p.add_argument('output',type=Path);p.add_argument('--start',type=lambda x:int(x,0),default=0);p.add_argument('--end',type=lambda x:int(x,0),default=None);a=p.parse_args()
source=a.game_root/'TRACKS/STREAML2RA.BUN'
f=source.open('rb');b=mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ)
def chunks(s,e):
 while s<e:
  assert s+8<=e
  ident,n=struct.unpack_from('<II',b,s);z=s+8+n;assert z<=e
  yield ident,s,z
  s=z
def walk(s,e):
 for ident,p,z in chunks(s,e):
  yield ident,p,z
  if ident&0x80000000: yield from walk(p+8,z)
def u(p):return struct.unpack_from('<I',b,p)[0]
def aligned(p,n):return (p+8+n-1)&-n
out={'source':str(source),'start':a.start,'end':a.end or len(b),'packages':[],'textures':[]};formats=collections.Counter();streams=collections.Counter()
for ident,pa,pe in chunks(a.start,a.end or len(b)):
 if ident==0x80134000:
  pkg={'offset':pa,'end':pe,'solids':[]};out['packages'].append(pkg)
  for ident,sa,se in chunks(pa+8,pe):
   if ident!=0x80134010:continue
   sr=list(walk(sa+8,se));h=next(x for x in sr if x[0]==0x134011);hp=aligned(h[1],16)
   so={'offset':sa,'end':se,'key':f'{u(hp+16):08x}','name':b[hp+160:h[2]].split(b'\0')[0].decode('ascii'),'header_hex':b[hp:h[2]].hex(),'vertices':[],'materials':[],'texture_keys':[]};pkg['solids'].append(so)
   for id,cp,ce in sr:
    if id==0x134012:so['texture_keys']=[f'{u(q):08x}' for q in range(cp+8,ce,8)]
    if id==0x134900:
     mh=aligned(cp,16);so['mesh_header_hex']=b[mh:ce].hex();so['index_count']=u(mh+44)
    if id==0x134b01:so['vertices'].append({'offset':aligned(cp,128),'bytes':ce-aligned(cp,128)})
    if id==0x134b03:so['index_offset']=aligned(cp,16)
    if id==0x134b02:
     for q in range(aligned(cp,16),ce,104):
      fmt=u(q+48);formats[fmt]+=1;so['materials'].append({'offset':q,'format':fmt,'hex':b[q:q+104].hex()})
   streams[len(so['vertices'])]+=1
 elif ident==0xb3300000:
  rows=list(walk(pa+8,pe));out['textures'].append({'offset':pa,'end':pe,'chunks':[{'id':hex(i),'offset':p,'size':e-p-8} for i,p,e in rows]})
out['format_counts']=dict(formats);out['stream_counts']=dict(streams)
a.output.write_text(json.dumps(out,indent=2));print(json.dumps({'packages':len(out['packages']),'solids':sum(len(p['solids']) for p in out['packages']),'textures':len(out['textures']),'formats':dict(formats),'streams':dict(streams)}))
