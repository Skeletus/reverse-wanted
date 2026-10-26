from pathlib import Path
import json,struct,collections,hashlib,re
root=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005')
out=Path(r'D:\Repositorios Github\reverse-most-wanted\analysis\asset-formats')
def walk(p, include_header=False, limit=100000):
 size=p.stat().st_size; pos=0; rows=[]; counts=collections.Counter()
 with p.open('rb') as f:
  while pos+8<=size and len(rows)<limit:
   f.seek(pos); raw=f.read(8); ident,n=struct.unpack('<II',raw); end=pos+n+(0 if include_header else 8)
   if end<=pos or end>size: return {'valid':False,'stopped_at':pos,'bad_id':hex(ident),'bad_size':n,'count':len(rows),'first':rows[:20]}
   rows.append({'offset':pos,'id':f'0x{ident:08X}','fourcc':''.join(chr(x) if 32<=x<127 else '.' for x in raw[:4]),'size_field':n,'size_includes_header':include_header,'end':end}); counts[f'0x{ident:08X}']+=1; pos=end
 return {'valid':pos==size,'stopped_at':pos,'count':len(rows),'first':rows[:20],'ids':dict(counts)}
results=[]
for p in root.rglob('*'):
 if p.is_file() and p.suffix.lower() in ['.bin','.bun'] and p.stat().st_size>0:
  results.append({'path':str(p.relative_to(root)), 'size':p.stat().st_size,**walk(p)})
(out/'chunk-walks.json').write_text(json.dumps(results,indent=2))
print('Whole-file LE id+payload-length validation:',len(results),sum(r['valid'] for r in results))
for name in ['CARS\\BMWM3GTR\\GEOMETRY.BIN','CARS\\BMWM3GTR\\TEXTURES.BIN','TRACKS\\L2RA.BUN','TRACKS\\STREAML2RA.BUN','GLOBAL\\GLOBALB.BUN','GLOBAL\\DEMO_GLOBAL.BUN']:
 r=next(r for r in results if r['path']==name); print(json.dumps(r))
media=[]
for rel in ['MOVIES\\ealogo_english_pal.vp6','MOVIES\\attract_movie_english_pal.vp6','SOUND\\SPEECH\\copspeech.big','SOUND\\STREAMS\\NISAudio.big']:
 p=root/rel; media.append({'path':rel,'size':p.stat().st_size,**walk(p,True)})
(out/'media-chunk-walks.json').write_text(json.dumps(media,indent=2)); print(json.dumps(media,indent=2))
compressed=[]
for p in root.rglob('*.lzc'):
 b=p.read_bytes(); a,c=struct.unpack_from('<II',b,8); compressed.append({'path':str(p.relative_to(root)),'sha256':hashlib.sha256(b).hexdigest(),'header_hex':b[:16].hex(' '),'declared_output_size':a,'declared_compressed_size':c,'actual_size':len(b)})
(out/'compressed-headers.json').write_text(json.dumps(compressed,indent=2))

