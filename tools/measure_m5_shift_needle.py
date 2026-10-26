"""Pixel-only check of the recorded shift needle; not original engine telemetry.

Fixed ROI/pivot and angular search are specific to the inspected 1280x720 frames
at31.5..34.4s. Output needs the saved overlay reviewed, especially with road glare.
No measurement parameter is fed to the simulation.
"""
import argparse
import csv
from pathlib import Path
import cv2
import numpy as np
from PIL import Image, ImageDraw

p=argparse.ArgumentParser(__doc__)
p.add_argument('frames',type=Path)
p.add_argument('output',type=Path)
a=p.parse_args()
a.output.mkdir(parents=True,exist_ok=True)
rows=[]
tiles=[]
for file in sorted(a.frames.glob('frame-*.jpg')):
    frame=cv2.imread(str(file))
    if frame is None or frame.shape[:2]!=(720,1280):
        raise ValueError('Requires the inspected original-resolution frames')
    hsv=cv2.cvtColor(frame,cv2.COLOR_BGR2HSV)
    best=(-1,0.)
    for angle in np.arange(-70,-5,.25):
        theta=np.deg2rad(angle)
        radii=np.arange(30,88)
        score=0
        for offset in [-1,0,1]:
            xs=np.rint(1154+radii*np.cos(theta)-offset*np.sin(theta)).astype(int)
            ys=np.rint(576+radii*np.sin(theta)+offset*np.cos(theta)).astype(int)
            pixels=hsv[ys,xs]
            score+=np.count_nonzero((pixels[:,0]>=10)&(pixels[:,0]<=33)&(pixels[:,1]>85)&(pixels[:,2]>120))
        if score>best[0]:
            best=(int(score),float(angle))
    rows.append([float(file.stem[6:]),best[1],best[0]])
    tile=Image.open(file).crop((1030,460,1280,720))
    theta=np.deg2rad(best[1])
    ImageDraw.Draw(tile).line((124,116,124+95*np.cos(theta),116+95*np.sin(theta)),fill='red',width=1)
    tile.thumbnail((200,208))
    framed=Image.new('RGB',(200,232),'#111')
    framed.paste(tile,(0,24))
    ImageDraw.Draw(framed).text((2,3),file.stem[6:]+f' {best[1]:.1f}deg',fill='white')
    tiles.append(framed)
with (a.output/'original-needle-pixel-measurements.csv').open('w',newline='') as stream:
    writer=csv.writer(stream)
    writer.writerow(['recording_seconds','screen_angle_degrees','orange_pixel_score'])
    writer.writerows(rows)
sheet=Image.new('RGB',(1200,232*((len(tiles)+5)//6)),'#111')
for i,tile in enumerate(tiles):
    sheet.paste(tile,(i%6*200,i//6*232))
sheet.save(a.output/'needle-measurement-check.jpg',quality=98)
print('Pixel measurements:',len(rows),'; final sample:',rows[-1])
