"""Summarize deterministic camera traces and annotate matched-body GPU pairs.

Original video pairs are explicitly qualitative: --pair SECOND:CAPTURE_STEM.
They do not establish synchronized controls, exact FOV, or world-space distances.
Requires Pillow; original-video extraction additionally requires OpenCV.
"""
import argparse
import csv
import hashlib
import json
import math
import statistics
from collections import defaultdict
from pathlib import Path

from PIL import Image, ImageDraw


def summarize(source):
    groups = defaultdict(list)
    with (source / 'camera.csv').open(newline='') as f:
        for row in csv.DictReader(f):
            groups[(row['scenario'], row['camera'])].append(row)
    report = {}
    for (scenario, camera), rows in groups.items():
        tail = rows[-120:]
        metrics = {}
        for field in ['speed_kmh', 'boom_horizontal_m', 'eye_height_m',
                      'vertical_fov_deg', 'car_width_px', 'car_height_px',
                      'heading_error_rad', 'look_pitch_rad']:
            values = [float(r[field]) for r in rows]
            if not all(math.isfinite(value) for value in values):
                raise ValueError(f'{scenario}/{camera}: nonfinite {field}; fixture comparison invalid')
            metrics[field] = dict(min=min(values), max=max(values),
                                  final=values[-1],
                                  final_one_second_median=statistics.median(float(r[field]) for r in tail))
        report.setdefault(scenario, {})[camera] = dict(
            fixture=rows[0]['fixture'], samples=len(rows), metrics=metrics,
            guard_samples=sum(int(r['collided']) + int(r['boundary_blocked']) for r in rows))
    return report


def tile(image, title, subtitle='', width=640):
    image = image.convert('RGB')
    image.thumbnail((width, round(width * 720 / 1280)))
    result = Image.new('RGB', (width, round(width * 720 / 1280) + 52), '#161616')
    result.paste(image, ((width - image.width) // 2, 52))
    draw = ImageDraw.Draw(result)
    draw.text((8, 7), title, fill='white')
    draw.text((8, 26), subtitle, fill='#cccccc')
    return result


def pair_image(left, right, output):
    canvas = Image.new('RGB', (left.width + right.width, max(left.height, right.height)), '#161616')
    canvas.paste(left, (0, 0))
    canvas.paste(right, (left.width, 0))
    canvas.save(output)


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('captures', type=Path)
    parser.add_argument('output', type=Path)
    parser.add_argument('--original-video', type=Path)
    parser.add_argument('--pair', action='append', default=[], metavar='SECONDS:CAPTURE_STEM')
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    report = dict(
        source=str(args.captures.resolve()), dimensions=[1280, 720],
        limitations='Projected bounds include all transformed original car vertices; Rust reference/active pairs share the identical body pose. Original-video comparisons are illustrative, not synchronized or world-space calibrated. Original FOV/distance must be verified separately from executable evidence.',
        scenarios=summarize(args.captures), gpu_pairs=[], original_video_pairs=[])
    # Representative sparse snapshots; all raw GPU pairs remain available.
    selected = ['stationary-1200', 'launch-0720', 'braking-0780',
                'turn-left-0752', 'turn-right-0752', 'recovery-1200',
                'reset-0960', 'constant-high-0360', 'lateral-left-0240',
                'heading-right-0240']
    for stem in selected:
        old = args.captures / f'{stem}-previous-host.png'
        active = args.captures / f'{stem}-active.png'
        if not old.exists() or not active.exists():
            continue
        name = f'{stem}-before-after.jpg'
        with Image.open(old) as before, Image.open(active) as after:
            pair_image(tile(before, f'{stem}: previous host camera', 'Same simulated body pose; visual-fit baseline'),
                       tile(after, f'{stem}: active camera', 'Same simulated body pose; evidence scope in ledger'),
                       args.output / name)
        report['gpu_pairs'].append(name)
    if args.original_video:
        import cv2
        video = cv2.VideoCapture(str(args.original_video))
        if not video.isOpened():
            raise RuntimeError('Cannot decode original video')
        fps = video.get(cv2.CAP_PROP_FPS)
        digest = hashlib.sha256()
        with args.original_video.open('rb') as source:
            for block in iter(lambda: source.read(1024 * 1024), b''):
                digest.update(block)
        report['original_video'] = dict(path=str(args.original_video.resolve()), sha256=digest.hexdigest(), fps=fps)
        for specification in args.pair:
            time, stem = specification.split(':', 1)
            requested = float(time)
            if requested < 0:
                raise ValueError('Video times must be nonnegative')
            frame = round(requested * fps)
            video.set(cv2.CAP_PROP_POS_FRAMES, frame)
            ok, pixels = video.read()
            if not ok:
                raise RuntimeError(f'Cannot read original at {requested}')
            path = args.captures / f'{stem}-active.png'
            name = f'original-{requested:.3f}-{stem}.jpg'
            original = Image.fromarray(cv2.cvtColor(pixels, cv2.COLOR_BGR2RGB))
            with Image.open(path) as rust:
                pair_image(tile(original, f'Original recording: {requested:.3f}s / frame{frame}',
                                'Illustrative; inputs, road grade and camera state not matched'),
                           tile(rust, f'Rust fixture: {stem}', 'No synchronized-input or exact FOV claim'),
                           args.output / name)
            report['original_video_pairs'].append(dict(requested_seconds=requested,
                frame_index=frame, rust_capture=str(path), comparison=name))
        video.release()
    elif args.pair:
        parser.error('--pair requires --original-video')
    (args.output / 'camera-comparison.json').write_text(json.dumps(report, indent=2) + '\n')
    print(json.dumps(dict(scenarios=len(report['scenarios']), gpu_pairs=len(report['gpu_pairs']),
                          original_pairs=len(report['original_video_pairs']))))


if __name__ == '__main__':
    main()
