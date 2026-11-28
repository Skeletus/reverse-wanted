from pathlib import Path
import json, mmap, struct, collections
root=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005')
keys=[0xbab2fd8b,0x1c194c84]
rows=[]; files=[]
for p in sorted(root.rglob('*')):
 if not p.is_file() or p.suffix.lower() not in ('.big','.tpk','.dat','.dyn','.csi','.evt','.mxb','.idx','.db','.asi','.dll','.256'): continue
 files.append({'path':str(p.relative_to(root)),'bytes':p.stat().st_size})
 if not p.stat().st_size: continue
 with p.open('rb') as f, mmap.mmap(f.fileno(),0,access=mmap.ACCESS_READ) as m:
  for k in keys:
   needle=struct.pack('<I',k); at=m.find(needle)
   while at>=0:
    rows.append({'source':str(p.relative_to(root)),'key':f'{k:08x}','offset':at,'preceding_16':m[max(0,at-16):at].hex(),'following_64':m[at:at+64].hex()})
    at=m.find(needle,at+1)
out={'boundary':'Raw little-endian key search, not inferred resource definitions; additional installed .big/.tpk/.dat/.dyn/.csi/.evt/.mxb/.idx/.db/.asi/.dll/.256 files','files':files,'hits':rows}
Path('analysis/m6.3/full-prop-coverage/followup/fence-extra-key-search.json').write_text(json.dumps(out,indent=2))
print(len(files),'files',sum(x['bytes'] for x in files),'bytes',len(rows),'hits')
print(json.dumps(rows,indent=2))

