from PIL import Image
from pathlib import Path
im=Image.open('analysis/m1-viewer/livery-BMWM3GTRE46_PSRTEST.png');mask=Image.open('analysis/m1-viewer/livery-BMWM3GTRE46_PSRTEST_MAS.png');print(im.size)
for pt in ((0,0),(64,64),(128,64),(256,64),(128,128),(256,256),(384,384),(64,384),(240,128),(320,64),(448,192)):
 print(pt,im.getpixel(pt),mask.getpixel(pt))
from collections import Counter
print(Counter(im.getdata()).most_common(5));print(Counter(mask.getdata()).most_common(5))
for color in [(23,48,106,101),(241,242,245,100)]:
 for y in range(512):
  found=False
  for x in range(512):
   if im.getpixel((x,y))==color and mask.getpixel((x,y))[0]==255:print('colorfirst',color,(x,y));found=True;break
  if found:break
