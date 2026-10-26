from pathlib import Path
import struct,sys,json
from PIL import Image,ImageDraw
sys.path.insert(0,'tools');from huff_probe import decode
b=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\GLOBAL\GLOBALB.BUN').read_bytes()
def dds(w,h,tag,pix):
 vals=[124,0x81007,h,w,len(pix),0,1]+[0]*11+[32,4,struct.unpack('<I',tag)[0],0,0,0,0,0,0x1000,0,0,0,0]
 return b'DDS '+struct.pack('<31I',*vals)+pix
import io
ims=[]
for i in (14,37,49,79,85):
 t=b[0x6f6c+124*i:0x6f6c+124*(i+1)];s=b[0x9eec+32*i:0x9eec+32*(i+1)];name=t[12:36].split(b'\0')[0].decode();w,h=struct.unpack_from('<HH',t,68);p,pal,allsize,palsize,n=struct.unpack_from('<5I',t,48);pix=b[0xac80+p:0xac80+p+n]
 if s[20:24] in (b'DXT1',b'DXT3'):
  im=Image.open(io.BytesIO(dds(w,h,s[20:24],pix))).convert('RGBA')
 else:
  palette=b[0xac80+pal:0xac80+pal+1024];rgba=b''.join(bytes((palette[k*4+2],palette[k*4+1],palette[k*4],palette[k*4+3])) for k in pix);im=Image.frombytes('RGBA',(w,h),rgba)
 im.thumbnail((256,256));ims.append((name,im))
car=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\CARS\BMWM3GTR\TEXTURES.BIN').read_bytes()
for off in (0x20900,0x1da00,0x23a80):
 out,_=decode(car[off:]);t=out[-156:];w,h=struct.unpack_from('<HH',t,68);name=t[12:36].split(b'\0')[0].decode();im=Image.open(io.BytesIO(dds(w,h,t[144:148],out[:-156]))).convert('RGBA');ims.append((name+' '+hex(off),im))
sheet=Image.new('RGB',(900,600),(50,50,50));d=ImageDraw.Draw(sheet)
for i,(name,im) in enumerate(ims):
 x=(i%3)*300;y=(i//3)*200;im.thumbnail((290,168));d.text((x+5,y+5),name,fill='white');sheet.paste(im,(x+5,y+26),im)
sheet.save('analysis/m1-viewer/huff-global-preview.png')
