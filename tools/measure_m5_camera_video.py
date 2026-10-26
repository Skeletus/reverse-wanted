"""Extract declared original-video camera sequences and reproduce manual pixel annotations.

The rectangles below are visual measurements, not automatic vehicle segmentation,
camera calibration, or executable parameters. No video pixels are used to fit physics.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path

import cv2
from PIL import Image, ImageDraw


SEQUENCES = {
    "launch": [27 + i * .5 for i in range(17)],
    "shifts": [31.9, 32.3, 32.4, 32.5, 32.8, 33.9, 34, 34.1],
    "corner-recovery": [37 + i * .5 for i in range(13)],
    "high-speed": list(range(123, 137)),
    "road-bend-a": list(range(150, 155)),
    "road-bend-b": list(range(161, 166)),
    "alternating-side-views": [54 + i * .5 for i in range(13)],
    "crest-candidate": [68, 68.5, 69, 69.5, 70, 70.5, 71],
    "stop-recovery": [275 + i * .5 for i in range(11)],
}

# Extent of visible car body/wheels/wing; exclude shadow, brake glow and blur halo.
# x0,y0,x1,y1 in the original 1280x720 image. Values are approximate.
# A clipped extent is a lower bound, not the complete car's projected height.
ANNOTATIONS = [
    (27, [454, 421, 834, 720], 0, 5, True, "brake lamps; initial spawn framing"),
    (31, [484, 410, 780, 646], 64, 5, False, "nearly rear-facing; rising road"),
    (34, [518, 407, 790, 609], 128, 5, False, "nearly rear-facing; gear 3 now displayed"),
    (39, [479, 421, 1073, 720], 52, 10, True, "braking/corner; HUD partly overlays wing extent"),
    (40, [454, 440, 1142, 720], 48, 10, True, "strong side visibility; HUD occlusion; width incomparable to rear view"),
    (43, [515, 408, 767, 600], 122, 5, False, "rear framing recovered; downhill road"),
    (125, [505, 401, 777, 610], 315, 12, False, "motion blur; rear-facing; uncertain silhouette edge"),
    (130, [512, 406, 814, 637], 338, 12, False, "motion blur; rear-facing; uncertain silhouette edge"),
    (134, [502, 402, 805, 628], 345, 12, False, "tunnel; motion blur; not a confirmed maximum-speed plateau"),
    (277, [406, 429, 894, 720], 0, 7, True, "zero HUD; changing camera/framing; bumper clipped"),
    (278, [444, 421, 855, 720], 0, 7, True, "zero HUD; brake lamps; bumper at lower edge"),
    (280, [504, 411, 844, 670], 19, 7, False, "low speed; rear-facing; offset right"),
]


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    digest = hashlib.sha256()
    with args.source.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            digest.update(chunk)
    cap = cv2.VideoCapture(str(args.source))
    if not cap.isOpened():
        raise RuntimeError("Cannot decode supplied source")
    width = int(cap.get(cv2.CAP_PROP_FRAME_WIDTH))
    height = int(cap.get(cv2.CAP_PROP_FRAME_HEIGHT))
    fps = cap.get(cv2.CAP_PROP_FPS)
    if (width, height) != (1280, 720):
        raise RuntimeError("Manual annotations apply only to the inspected 1280x720 source")
    if digest.hexdigest() != "04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a":
        raise RuntimeError("Source differs from the manually inspected recording")
    args.output.mkdir(parents=True, exist_ok=True)
    (args.output / "frames").mkdir(exist_ok=True)
    (args.output / "annotated").mkdir(exist_ok=True)
    metadata = dict(source=str(args.source.resolve()), sha256=digest.hexdigest(),
                    bytes=args.source.stat().st_size, width=width, height=height,
                    fps=fps, frame_count=int(cap.get(cv2.CAP_PROP_FRAME_COUNT)),
                    decoder=cap.getBackendName(),
                    method="frame-index seek; manual silhouette annotations; no camera calibration")
    frames = {}
    records = []
    times = sorted(set(t for sequence in SEQUENCES.values() for t in sequence) |
                   {t for t, *_ in ANNOTATIONS})
    for t in times:
        index = round(t * fps)
        cap.set(cv2.CAP_PROP_POS_FRAMES, index)
        ok, pixels = cap.read()
        if not ok:
            raise RuntimeError(f"Decode failed at frame {index}")
        name = f"frame-{t:010.3f}.jpg"
        cv2.imwrite(str(args.output / "frames" / name), pixels,
                    [cv2.IMWRITE_JPEG_QUALITY, 95])
        frames[t] = Image.fromarray(cv2.cvtColor(pixels, cv2.COLOR_BGR2RGB))
        records.append(dict(requested_seconds=t, frame_index=index,
                            reported_msec=cap.get(cv2.CAP_PROP_POS_MSEC), file=f"frames/{name}"))
    cap.release()
    for label, selected in SEQUENCES.items():
        for page in range(0, len(selected), 16):
            batch = selected[page:page + 16]
            sheet = Image.new("RGB", (1280, 210 * ((len(batch) + 3) // 4)), "#161616")
            for i, t in enumerate(batch):
                tile = frames[t].resize((320, 180))
                x, y = (i % 4) * 320, (i // 4) * 210
                sheet.paste(tile, (x, y + 30))
                ImageDraw.Draw(sheet).text((x + 5, y + 5), f"{label} | {t:.3f}s", fill="white")
            sheet.save(args.output / f"{label}-{page // 16:02}.jpg", quality=95)
    measurements = []
    for t, bbox, speed, uncertainty, clipped, note in ANNOTATIONS:
        x0, y0, x1, y1 = bbox
        row = dict(seconds=t, frame_index=round(t * fps), hud_speed_kmh=speed,
                   x0=x0, y0=y0, x1=x1, y1=y1,
                   width_px=x1 - x0, visible_height_px=y1 - y0,
                   center_x_fraction=(x0 + x1) / (2 * width),
                   visible_center_y_fraction=(y0 + y1) / (2 * height),
                   width_fraction=(x1 - x0) / width,
                   visible_height_fraction=(y1 - y0) / height,
                   edge_uncertainty_px=uncertainty, bottom_clipped=clipped, note=note)
        measurements.append(row)
        annotated = frames[t].copy()
        draw = ImageDraw.Draw(annotated)
        draw.rectangle(bbox, outline="#00ffff", width=3)
        draw.line((width / 2, 0, width / 2, height), fill="#ffcc00", width=1)
        draw.rectangle((0, 0, width, 28), fill="black")
        draw.text((8, 8), f"{t:.3f}s | manual extent {x1-x0}x{y1-y0}px | edge +/-{uncertainty}px | clipped={clipped}", fill="white")
        annotated.save(args.output / "annotated" / f"frame-{t:010.3f}.jpg", quality=95)
    measured_sheet = Image.new("RGB", (1280, 210 * ((len(measurements) + 3) // 4)), "#161616")
    for i, row in enumerate(measurements):
        t = row["seconds"]
        name = args.output / "annotated" / f"frame-{t:010.3f}.jpg"
        with Image.open(name) as annotated:
            x, y = (i % 4) * 320, (i // 4) * 210
            measured_sheet.paste(annotated.resize((320, 180)), (x, y + 30))
        label = f'{t:g}s | HUD {row["hud_speed_kmh"]} | width {row["width_px"]}px'
        ImageDraw.Draw(measured_sheet).text((x + 4, y + 7), label, fill="white")
    measured_sheet.save(args.output / "screen-scale-contact.jpg", quality=95)
    with (args.output / "screen-measurements.csv").open("w", newline="", encoding="utf-8") as handle:
        writer = csv.DictWriter(handle, fieldnames=list(measurements[0]))
        writer.writeheader()
        writer.writerows(measurements)
    result = dict(metadata=metadata, sequences=SEQUENCES, frames=records,
                  annotations=measurements,
                  limits=["No key/pedal/camera-mode timestamps", "HUD speed is rounded and sampled",
                          "No exact world-space distance or FOV inferred",
                          "A bounding rectangle changes with heading, pitch, damage, occlusion and blur",
                          "No source executable or vehicle attribute hash established by the video",
                          "30fps capture does not establish native camera update cadence"])
    (args.output / "evidence.json").write_text(json.dumps(result, indent=2) + "\n", encoding="utf-8")
    print(json.dumps(dict(samples=len(records), annotations=len(measurements), **metadata)))


if __name__ == "__main__":
    main()

