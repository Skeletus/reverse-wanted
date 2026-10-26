from pathlib import Path
import struct,json,hashlib
class Bits:
 def __init__(self,b):self.b=b;self.p=0
 def get(self,n):
  if self.p+n>len(self.b)*8:raise ValueError('truncated')
  v=0
  for _ in range(n):v=(v<<1)|((self.b[self.p//8]>>(7-self.p%8))&1);self.p+=1
  return v
 def var(self):
  if self.get(1):return self.get(2)
  n=3
  while not self.get(1):
   n+=1
   if n>24:raise ValueError('var cap')
  return self.get(n)+(1<<n)-4

def decode(blob):
 magic,ver,n,packed=struct.unpack_from('<4sIII',blob)
 assert magic==b'HUFF' and ver==0x1001
 b=Bits(blob[16:16+packed]);typ=b.get(16);sizebits=32 if typ&0x8000 else 24
 if typ&0x100:b.get(sizebits)
 outlen=b.get(sizebits);assert outlen==n
 escape=b.get(8);counts=[];used=0;code=0
 for length in range(1,17):
  c=b.var();counts.append(c);used+=c;code=code*2+c
  assert used<=256 and code<=1<<length,(counts,used,code)
  if code==1<<length:break
 else:raise ValueError('incomplete tree')
 symbols=[];seen=set();last=255
 for _ in range(used):
  skip=b.var()+1;assert skip<=256-len(seen)
  while skip:
   last=(last+1)&255
   if last not in seen:skip-=1
  seen.add(last);symbols.append(last)
 table={};code=0;at=0
 for length,c in enumerate(counts,1):
  for j in range(c):table[length,code+j]=symbols[at+j]
  at+=c;code=(code+c)*2
 out=bytearray()
 while True:
  v=0
  for length in range(1,len(counts)+1):
   v=(v<<1)|b.get(1)
   if (length,v) in table:break
  else:raise ValueError('badcode')
  sym=table[length,v]
  if sym!=escape:out.append(sym)
  else:
   run=b.var()
   if run:out.extend([out[-1]]*run)
   elif b.get(1):break
   else:out.append(b.get(8))
  assert len(out)<=n
 assert len(out)==n,(len(out),n)
 if (typ&0xfeff) in (0x32fb,0xb2fb,0x34fb,0xb4fb):
  for _ in range(2 if (typ&0xfeff) in (0x34fb,0xb4fb) else 1):
   acc=0
   for i in range(n):acc=(acc+out[i])&255;out[i]=acc
 return out,{'type':hex(typ),'counts':counts,'escape':escape,'bits_consumed':b.p,'compressed_payload':packed,'decoded_length':n,'sha256':hashlib.sha256(out).hexdigest()}
if __name__=='__main__':
 game=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\CARS\BMWM3GTR\TEXTURES.BIN').read_bytes();results=[]
 for at in (0x20900,0x1da00,0x23a80):
  out,info=decode(game[at:]);tail=out[-156:];info.update(offset=hex(at),name=tail[12:36].split(b'\0')[0].decode(),key=hex(struct.unpack_from('<I',tail,36)[0]),width=struct.unpack_from('<H',tail,68)[0],height=struct.unpack_from('<H',tail,70)[0],format=tail[144:148].decode());print(info);results.append(info)
 Path('analysis/m1-viewer/huff-validation.json').write_text(json.dumps(results,indent=2))
