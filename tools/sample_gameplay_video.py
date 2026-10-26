"""Read-only, timestamped OpenCV extraction of a supplied gameplay recording."""
import argparse
import hashlib
import json
from pathlib import Path

import cv2
from PIL import Image, ImageDraw

p = argparse.ArgumentParser(__doc__)
p.add_argument('source', type=Path)
p.add_argument('output', type=Path)
p.add_argument('--interval', type=float, default=10)
p.add_argument('--start', type=float, default=0)
p.add_argument('--end', type=float)
p.add_argument('--width', type=int, default=960)
a = p.parse_args()
if a.interval <= 0 or a.width <= 0 or a.start < 0 or (a.end is not None and a.end <= a.start):
    p.error('Use a positive interval/width and an ordered nonnegative time range')
cap = cv2.VideoCapture(str(a.source))
if not cap.isOpened():
    raise RuntimeError('Cannot decode supplied video')
fps = cap.get(cv2.CAP_PROP_FPS)
count = int(cap.get(cv2.CAP_PROP_FRAME_COUNT))
if fps <= 0 or count <= 0 or a.start >= count/fps:
    raise RuntimeError('Invalid frame metadata or start beyond video')
digest = hashlib.sha256()
with a.source.open('rb') as source_file:
    for block in iter(lambda: source_file.read(1024*1024), b''):
        digest.update(block)
metadata = dict(source=str(a.source.resolve()), bytes=a.source.stat().st_size,
    sha256=digest.hexdigest(),
    fps=fps, frames=count, duration_seconds=count/fps,
    width=int(cap.get(cv2.CAP_PROP_FRAME_WIDTH)), height=int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT)),
    decoder=cap.getBackendName(), timestamp_policy='seek nearest frame by index; retain reported position; no original simulation telemetry')
a.output.mkdir(parents=True, exist_ok=True)
records = []
thumbs = []
t = a.start
end = min(a.end if a.end is not None else count/fps, count/fps)
while t < end:
    frame_index = round(t*fps)
    cap.set(cv2.CAP_PROP_POS_FRAMES, frame_index)
    ok, frame = cap.read()
    if not ok:
        raise RuntimeError(f'Decode failed at {t}')
    name = f'frame-{t:010.3f}.jpg'
    h,w = frame.shape[:2]
    frame = cv2.resize(frame, (a.width, round(h*a.width/w)))
    cv2.imwrite(str(a.output/name), frame, [cv2.IMWRITE_JPEG_QUALITY, 94])
    records.append(dict(requested_seconds=t, frame_index=frame_index, reported_msec=cap.get(cv2.CAP_PROP_POS_MSEC),file=name))
    im = Image.fromarray(cv2.cvtColor(frame, cv2.COLOR_BGR2RGB)); im.thumbnail((320,180))
    tile = Image.new('RGB',(320,204),'#151515'); tile.paste(im,(0,24)); ImageDraw.Draw(tile).text((5,5),f'{t:.3f}s / frame {frame_index}',fill='white')
    thumbs.append(tile)
    t = round(t+a.interval,6)
cap.release()
(a.output/'metadata.json').write_text(json.dumps(metadata,indent=2)+'\n')
(a.output/'frames.json').write_text(json.dumps(records,indent=2)+'\n')
for i in range(0,len(thumbs),24):
    batch=thumbs[i:i+24]; sheet=Image.new('RGB',(1280,204*((len(batch)+3)//4)),'#151515')
    for j,tile in enumerate(batch): sheet.paste(tile,((j%4)*320,(j//4)*204))
    sheet.save(a.output/f'contact-sheet-{i//24:02}.jpg',quality=94)
print(json.dumps(dict(**metadata,samples=len(records))))
