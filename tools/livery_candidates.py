from pathlib import Path
import json,sys,struct,hashlib
from PIL import Image,ImageDraw,ImageFont
sys.path.insert(0,'tools');from huff_probe import decode;from jdlz import decode_jdlz
root=Path('analysis/m1-viewer');names=json.loads((root/'race-vinyl-names.json').read_text());keys={int(r['key'],16) for r in names if r['name'].startswith('BMWM3GTRE46_STRIPE') or any(s in r['name'] for s in ('DEBUG','PSRTEST'))}
b=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\CARS\BMWM3GTRE46\VINYLS.BIN').read_bytes();table=None

def walk(a,z):
 global table
 while a<z:
  k,n=struct.unpack_from('<II',b,a);end=a+8+n
  if k==0x33310003:table=(a+8,n)
  if k&0x80000000:walk(a+8,end)
  a=end
walk(0,len(b));images=[];records=[]
for p in range(table[0],sum(table),24):
 key,start,n,sz,_,_=struct.unpack_from('<6I',b,p)
 if key not in keys:continue
 blob=b[start:start+n];out,_=decode(blob) if blob[:4]==b'HUFF' else decode_jdlz(blob);t=out[-156:];name=t[12:36].split(b'\0')[0].decode();w,h=struct.unpack_from('<HH',t,68);paloff=struct.unpack_from('<I',t,52)[0]-struct.unpack_from('<I',t,48)[0];pal=out[paloff:paloff+1024];rgba=b''.join(bytes((pal[k*4+2],pal[k*4+1],pal[k*4],pal[k*4+3])) for k in out[:w*h]);im=Image.frombytes('RGBA',(w,h),rgba);images.append((name,key,im));
 if 'PSRTEST' in name:im.save(root/('livery-'+name+'.png'))
 records.append(dict(name=name,key=hex(key),decoded_sha256=hashlib.sha256(out).hexdigest(),alpha_extrema=im.getchannel('A').getextrema(),palette=sorted(set(tuple(pal[i:i+4]) for i in range(0,1024,4)))[:20]))
for mask in (False,True):
 selected=[r for r in images if ('_MA' in r[0])==mask];selected.sort(key=lambda x:x[0]);cw,ch=340,195;sheet=Image.new('RGB',(cw*4,ch*((len(selected)+3)//4)),(50,50,50));d=ImageDraw.Draw(sheet)
 for i,(name,key,im) in enumerate(selected):
  x=i%4*cw;y=i//4*ch;im.thumbnail((156,156));d.text((x+3,y+2),f'{name.removeprefix("BMWM3GTRE46_")} {key:08x}',fill='white');sheet.paste(im.convert('RGB'),(x+3,y+28));sheet.paste(im.getchannel('A').convert('RGB'),(x+172,y+28));d.text((x+3,y+15),'RGB                                      alpha',fill='white')
 sheet.save(root/('livery-stripe-masks.png' if mask else 'livery-stripe-designs.png'))
(root/'livery-stripe-records.json').write_text(json.dumps(records,indent=2));print(len(images),'selected textures')
