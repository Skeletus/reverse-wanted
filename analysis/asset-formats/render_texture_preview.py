from pathlib import Path
from PIL import Image,ImageDraw,ImageFont
import json
root=Path(__file__).parent/'texture-preview'; manifest=json.loads((root/'manifest.json').read_text())
cellw,cellh=380,330
sheet=Image.new('RGB',(cellw*3,cellh*3+70),(24,29,36)); draw=ImageDraw.Draw(sheet)
font=ImageFont.truetype('C:/Windows/Fonts/arial.ttf',18); title=ImageFont.truetype('C:/Windows/Fonts/arialbd.ttf',25)
draw.text((20,16),'BMW M3 GTR | decoded texture evidence',font=title,fill='white')
verified=[]
for i,row in enumerate(manifest['exported']):
 path=root/row['file']; im=Image.open(path); im.load(); assert im.size==(row['width'],row['height'])
 verified.append({'file':row['file'],'decoded_size':im.size,'mode':im.mode})
 im=im.convert('RGBA'); im.thumbnail((280,260))
 if row['width']<128: im=im.resize((256,256),Image.Resampling.NEAREST)
 x=(i%3)*cellw+16; y=(i//3)*cellh+70
 draw.text((x,y),row['name'].removeprefix('BMWM3GTR_'),font=font,fill='white')
 draw.text((x,y+24),f"{row['width']} x {row['height']} | {row['format']}",font=font,fill=(160,183,207))
 bg=Image.new('RGBA',im.size,(72,72,72,255)); bg.alpha_composite(im); sheet.paste(bg.convert('RGB'),(x,y+52))
draw.text((cellw+16,2*cellh+110),'3 HUFF entries unresolved',font=title,fill=(241,193,105))
draw.text((cellw+16,2*cellh+150),'Source pixels decoded; no generative edits.',font=font,fill='white')
sheet.save(root/'contact-sheet.png'); (root/'pillow-validation.json').write_text(json.dumps(verified,indent=2))
print('Pillow decoded all 7 DDS assets; contact-sheet.png saved')
