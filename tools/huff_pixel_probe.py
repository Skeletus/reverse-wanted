from pathlib import Path
from PIL import Image
import struct,io
b=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\GLOBAL\GLOBALB.BUN').read_bytes()
for ds,fs,n,base in [(0x6f6c,0x9eec,98,0xac80),(0x115a3c,0x1167d4,28,0x116c80)]:
 for i in range(n):
  t=b[ds+i*124:ds+(i+1)*124];f=struct.unpack_from('<I',b,fs+i*32+20)[0];key=struct.unpack_from('<I',t,36)[0]
  if key not in (0x4c95c6f8,0xbd1f0e0a) and f!=21:continue
  w,h=struct.unpack_from('<HH',t,68);p,pal,al,ps,top=struct.unpack_from('<5I',t,48);pix=b[base+p:base+p+top]
  if f==41:
   palette=b[base+pal:base+pal+1024];rgba=b''.join(bytes((palette[k*4+2],palette[k*4+1],palette[k*4],palette[k*4+3])) for k in pix);im=Image.frombytes('RGBA',(w,h),rgba)
  elif f==21:im=Image.frombytes('RGBA',(w,h),pix,'raw','BGRA')
  else:
   vals=[124,0x81007,h,w,len(pix),0,1]+[0]*11+[32,4,f,0,0,0,0,0,0x1000,0,0,0,0];im=Image.open(io.BytesIO(b'DDS '+struct.pack('<31I',*vals)+pix)).convert('RGBA')
  print(hex(key),t[12:36].split(b'\0')[0].decode(),w,h,[(xy,im.getpixel(xy)) for xy in [(0,0),(w//2,h//2),(w//3,h//3)]])
