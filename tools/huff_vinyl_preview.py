from pathlib import Path
import struct,sys,json
from PIL import Image,ImageDraw
sys.path.insert(0,'tools');from huff_probe import decode;from jdlz import decode_jdlz
p=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\CARS\BMWM3GTR\VINYLS.BIN');b=p.read_bytes()
for i in range(276):
 key,start,n,sz,_,_=struct.unpack_from('<6I',b,0x97c+i*24)
 if key not in (0x57cb207c,0xbbe13e87):continue
 blob=b[start:start+n];out,_=decode(blob) if blob[:4]==b'HUFF' else decode_jdlz(blob);t=out[-156:];name=t[12:36].split(b'\0')[0].decode();w,h=struct.unpack_from('<HH',t,68);paloff=struct.unpack_from('<I',t,52)[0]-struct.unpack_from('<I',t,48)[0];pal=out[paloff:paloff+1024];rgba=b''.join(bytes((pal[k*4+2],pal[k*4+1],pal[k*4],pal[k*4+3])) for k in out[:w*h]);im=Image.frombytes('RGBA',(w,h),rgba);im.save('analysis/m1-viewer/huff-'+name+'.png');print(name,key,paloff)
