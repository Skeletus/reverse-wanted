"""Bounded JDLZ decoding probe; validates output against installed cleartext pairs."""
from pathlib import Path
import struct,hashlib,json
ROOT=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005')
OUT=Path(r'D:\Repositorios Github\reverse-most-wanted\analysis\asset-formats')
def decode_jdlz(src,max_output=64*1024*1024):
 if len(src)<16 or src[:4]!=b'JDLZ' or src[4:8]!=bytes([2,16,0,0]): raise ValueError('unsupported header')
 expected,compressed=struct.unpack_from('<II',src,8)
 if expected>max_output or compressed>len(src) or compressed<16: raise ValueError('invalid sizes')
 pos=16; dest=bytearray(); flags1=flags2=1
 def byte():
  nonlocal pos
  if pos>=compressed: raise ValueError('truncated stream')
  x=src[pos]; pos+=1; return x
 while len(dest)<expected:
  if flags1==1: flags1=byte()|0x100
  if flags2==1: flags2=byte()|0x100
  if flags1&1:
   a=byte(); b=byte()
   if flags2&1: length=((a&0xf0)<<4)+b+3; distance=(a&0xf)+1
   else: length=(a&0x1f)+3; distance=((a&0xe0)<<3)+b+17
   flags2>>=1
   if distance>len(dest) or len(dest)+length>expected: raise ValueError('invalid reference')
   for _ in range(length): dest.append(dest[-distance])
  else: dest.append(byte())
  flags1>>=1
 return bytes(dest),pos
if __name__=='__main__':
 rows=[]
 for packed,plain in [('GLOBAL/gameplay.lzc','GLOBAL/gameplay.bin'),('GLOBAL/GlobalB.lzc','GLOBAL/GLOBALB.BUN'),('GLOBAL/InGameB.lzc','GLOBAL/InGameB.bun'),('FRONTEND/FrontB.lzc',None)]:
  src=(ROOT/packed).read_bytes(); row={'packed':packed,'packed_sha256':hashlib.sha256(src).hexdigest(),'comparison':plain}
  try:
   decoded,used=decode_jdlz(src); row.update(decoded_size=len(decoded),consumed=used,compressed_size=len(src),decoded_sha256=hashlib.sha256(decoded).hexdigest(),decoded_header_hex=decoded[:32].hex(' '))
   if plain: row['byte_identical_to_installed_cleartext']=decoded==(ROOT/plain).read_bytes()
  except Exception as e: row['error']=str(e)
  rows.append(row)
 (OUT/'jdlz-validation.json').write_text(json.dumps(rows,indent=2)); print(json.dumps(rows,indent=2))


