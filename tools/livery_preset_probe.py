"""Read-only evidence probe for the original race BMW career-start livery link."""
from pathlib import Path
import argparse,struct,json,hashlib
p=argparse.ArgumentParser();p.add_argument('--game-root',type=Path,default=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005'));args=p.parse_args()
b=(args.game_root/'GLOBAL/GLOBALB.BUN').read_bytes()
def native_hash(s):
 h=0xffffffff
 for c in s.encode('ascii'):h=(h*33+c)&0xffffffff
 return h
assert struct.unpack_from('<II',b,0x2401f0)==(0x30220,53792)
rows=[]
for i in range(82):
 at=0x2401f8+i*0x290;row=b[at:at+0x290]
 car=row[8:40].split(b'\0')[0].decode('ascii');name=row[40:72].split(b'\0')[0].decode('ascii');key=struct.unpack_from('<I',row,0x194)[0]
 assert car and name
 rows.append(dict(index=i,offset=hex(at),car=car,name=name,vinyl_candidate=hex(key)))
career=next(r for r in rows if r['name']=='M3GTRCAREERSTART');assert career['car']=='BMWM3GTRE46';assert int(career['vinyl_candidate'],16)==native_hash('PSRTEST')
result=dict(source=str(args.game_root/'GLOBAL/GLOBALB.BUN'),source_sha256=hashlib.sha256(b).hexdigest(),chunk_header='0x2401f0',chunk_id='0x30220',stride='0x290',native_hash_function='0x460bf0',hashes={s:hex(native_hash(s)) for s in ('PSRTEST','BMWM3GTRE46_PSRTEST','BMWM3GTRE46_PSRTEST_MASK')},rows=rows)
Path('analysis/m1-viewer/livery-preset-records.json').write_text(json.dumps(result,indent=2));print(json.dumps(career));print(result['hashes'])
