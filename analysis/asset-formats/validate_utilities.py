from pathlib import Path
import sys,struct,json,subprocess,tempfile
base=Path(__file__).resolve().parents[2]
sys.path.insert(0,str(base/'tools'))
from jdlz import decode_jdlz
from inspect_chunks import inspect
root=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005')
checks=[]
for packed,plain in [('GLOBAL/gameplay.lzc','GLOBAL/gameplay.bin'),('GLOBAL/GlobalB.lzc','GLOBAL/GLOBALB.BUN'),('GLOBAL/InGameB.lzc','GLOBAL/InGameB.bun')]:
 data=(root/packed).read_bytes(); decoded,_=decode_jdlz(data)
 assert decoded==(root/plain).read_bytes(); checks.append('byte-identical: '+packed)
for label,data,cap in [('empty',b'',1024),('bad magic',b'NOPE'+bytes(12),1024),('truncated payload',b'JDLZ'+bytes([2,16,0,0])+struct.pack('<II',3,20),1024),('output cap',b'JDLZ'+bytes([2,16,0,0])+struct.pack('<II',5000,16),1024),('bad backreference',b'JDLZ'+bytes([2,16,0,0])+struct.pack('<II',3,20)+bytes([1,1,0,0]),1024)]:
 try: decode_jdlz(data,cap)
 except ValueError: checks.append('reject: '+label)
 else: raise AssertionError(label)
assert inspect(root/'CARS/BMWM3GTR/GEOMETRY.BIN')['valid']; checks.append('geometry chunk EOF')
assert inspect(root/'MOVIES/ealogo_english_pal.vp6',True)['valid']; checks.append('media chunk EOF')
if True:
 p=base/'analysis/asset-formats/utility-fixtures'; p.mkdir(exist_ok=True); output=p/'decoded.bin'; output.unlink(missing_ok=True)
 cmd=[sys.executable,str(base/'tools/jdlz.py'),str(root/'GLOBAL/InGameB.lzc'),'--output',str(output),'--compare',str(root/'GLOBAL/InGameB.bun')]
 r=subprocess.run(cmd,capture_output=True,text=True); assert r.returncode==0,r.stderr
 assert output.read_bytes()==(root/'GLOBAL/InGameB.bun').read_bytes(); checks.append('CLI explicit output equals cleartext')
 before=output.read_bytes(); r=subprocess.run(cmd,capture_output=True,text=True)
 assert r.returncode==2 and output.read_bytes()==before; checks.append('CLI overwrite refused')
 malformed=p/'malformed.bin'; malformed.write_bytes(struct.pack('<II',0x80134000,0xffffffff))
 assert not inspect(malformed)['valid']; checks.append('chunk out-of-bounds rejected'); output.unlink(); malformed.unlink()
print(json.dumps({'passed':len(checks),'checks':checks},indent=2))
(base/'analysis/asset-formats/utility-validation.json').write_text(json.dumps({'passed':len(checks),'checks':checks},indent=2))

