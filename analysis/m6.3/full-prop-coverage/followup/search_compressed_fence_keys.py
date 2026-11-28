from pathlib import Path
import sys, json, hashlib,struct
sys.path.insert(0,str(Path.cwd()/'tools'))
from jdlz import decode_jdlz
root=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005')
rows=[]
for p in sorted(root.rglob('*.lzc')):
 data=p.read_bytes(); r={'source':str(p.relative_to(root)),'bytes':len(data),'magic':data[:16].hex()}
 if data[:4]==b'JDLZ':
  try:
   decoded,consumed=decode_jdlz(data); r.update(decoded_bytes=len(decoded),consumed=consumed,sha256=hashlib.sha256(decoded).hexdigest(),key_hits=[])
   for k in [0xbab2fd8b,0x1c194c84]:
    needle=struct.pack('<I',k); at=decoded.find(needle)
    while at>=0: r['key_hits'].append({'key':f'{k:08x}','offset':at}); at=decoded.find(needle,at+1)
  except Exception as e: r['error']=str(e)
 else: r['status']='not whole-file JDLZ; raw file covered separately'
 rows.append(r)
Path('analysis/m6.3/full-prop-coverage/followup/fence-compressed-search.json').write_text(json.dumps(rows,indent=2))
print(json.dumps(rows,indent=2))
