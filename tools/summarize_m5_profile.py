"""Summarize CPU wall-clock traces without inferring GPU or scheduling causes."""
import argparse
import csv
import json
import math
import re
from collections import defaultdict
from pathlib import Path


def percentile(values, fraction):
    values = sorted(values)
    return values[min(len(values)-1, max(0, math.ceil(len(values)*fraction)-1))] if values else None


def stats(values):
    return {'count': len(values), 'p50_ms': percentile(values, .5),
            'p95_ms': percentile(values, .95), 'p99_ms': percentile(values, .99),
            'max_ms': max(values, default=None)}


def read_trace(path):
    rows, comments, invalid = [], [], 0
    with path.open(encoding='utf-8-sig', newline='') as source:
        def data_lines():
            for line in source:
                if line.startswith('#'):
                    comments.append(line.rstrip())
                else:
                    yield line
        for row in csv.DictReader(data_lines()):
            try:
                row['timestamp_us'] = int(row['timestamp_us'])
                row['duration_us'] = int(row['duration_us'])
                if row['duration_us'] < 0 or row['timestamp_us'] < 0 or not isinstance(row['detail'], str):
                    raise ValueError('invalid trace record')
                if row['name'] in ('frame', 'stall'):
                    values = fields(row)
                    required = {'cpu_ms', 'gap_ms', 'steps'} | ({'dropped_ms'} if row['name'] == 'frame' else set())
                    if not required.issubset(values) or not all(math.isfinite(value) and value >= 0 for value in values.values()):
                        raise ValueError('invalid frame fields')
                if row['name'] == 'profile.dropped_records' and int(row['detail']) < 0:
                    raise ValueError('invalid dropped-record count')
                rows.append(row)
            except (ValueError, TypeError, KeyError):
                invalid += 1
    match = next((re.search(r'unix_epoch_us=(\d+)', line) for line in comments
                  if 'unix_epoch_us=' in line), None)
    return rows, {'path': str(path), 'unix_epoch_us': int(match.group(1)) if match else None,
                  'comments': comments, 'invalid_records': invalid}


def fields(row):
    return {key: float(value) for key, value in
            (pair.split('=', 1) for pair in row['detail'].split(';'))}


def overlapping_spans(rows, start, end, limit=12):
    spans = []
    for row in rows:
        if not row['duration_us']:
            continue
        first = row['timestamp_us']
        last = first + row['duration_us']
        overlap = min(last, end) - max(first, start)
        if overlap > 0:
            spans.append({'name': row['name'], 'thread': row['thread'],
                          'timestamp_us': first, 'duration_ms': row['duration_us']/1000,
                          'overlap_ms': overlap/1000, 'offset_from_interval_start_ms': (first-start)/1000})
    # Spans nest; durations must not be summed as independent CPU work.
    return sorted(spans, key=lambda item: (-item['overlap_ms'], -item['duration_ms'], item['timestamp_us']))[:limit]


def stall_context(rows, frame, stall):
    end = frame['timestamp_us']
    start = end - frame['cpu_ms']*1000
    gap_start = start - frame['gap_ms']*1000
    contexts = [row for row in rows if row['name'] == 'drive.context']
    nearest = min(contexts, key=lambda row: abs(row['timestamp_us']-end), default=None)
    stream = [row for row in rows if row['name'].startswith(('stream.', 'render.sector_'))
              and row['duration_us'] == 0 and start-250000 <= row['timestamp_us'] <= end+250000]
    stream = sorted(stream, key=lambda row: abs(row['timestamp_us']-end))[:32]
    cpu_stall = frame['cpu_ms'] > 50
    result = {**stall, 'cpu_frame_interval_us': [start, end],
              'classification': 'long_cpu_frame' if cpu_stall else 'preceding_gap_only',
              'attribution': ('Overlapping wall spans identify where time was spent; nested spans are not additive.'
                              if cpu_stall else 'The current CPU frame is short. Its spans do not explain the preceding frame gap.'),
              'nearest_drive_context': ({'timestamp_us': nearest['timestamp_us'],
                                         'offset_from_frame_end_ms': (nearest['timestamp_us']-end)/1000,
                                         'detail': nearest['detail']} if nearest else None),
              'stream_event_window_us': [start-250000, end+250000],
              'nearby_stream_events': sorted(stream, key=lambda row: row['timestamp_us']),
              'overlapping_spans': overlapping_spans(rows, start, end) if cpu_stall else []}
    if frame['gap_ms'] > 100:
        result['preceding_gap_interval_us'] = [gap_start, start]
        result['preceding_gap_spans'] = overlapping_spans(rows, gap_start, start)
        result['gap_limitation'] = 'Gap includes prior frame work and event-loop waits. Correlation alone does not establish a scheduling or GPU cause.'
    return result


def summarize(traces):
    phases, all_frames, all_stalls, sources = defaultdict(list), [], [], []
    for rows, metadata in traces:
        rows = sorted(rows, key=lambda row: row['timestamp_us'])
        frames = [{**fields(row), 'timestamp_us': row['timestamp_us']} for row in rows if row['name'] == 'frame']
        for row in rows:
            if row['duration_us']:
                phases[row['name']].append(row['duration_us']/1000)
            if row['name'] == 'stall':
                # Runtime emits stall immediately after the corresponding frame.
                frame = max((frame for frame in frames if frame['timestamp_us'] <= row['timestamp_us']),
                            key=lambda frame: frame['timestamp_us'], default=None)
                stall = {'source': metadata['path'], 'timestamp_us': row['timestamp_us'], **fields(row)}
                all_stalls.append(stall_context(rows, frame, stall) if frame else {**stall, 'classification': 'missing_frame'})
        drops = [int(row['detail']) for row in rows if row['name'] == 'profile.dropped_records']
        source = {**metadata, 'records': len(rows), 'shutdown_marker_present': bool(drops),
                  'dropped_records': drops[-1] if drops else None}
        source['complete'] = bool(drops) and drops[-1] == 0 and source['invalid_records'] == 0
        sources.append(source)
        all_frames.extend(frames)
    return {'source_files': [source['path'] for source in sources], 'sources': sources,
            'complete': bool(sources) and all(source['complete'] for source in sources),
            'measurement': 'CPU wall time; acquire/present may wait on GPU or compositor. No GPU hardware timestamps, cache counters, ETW scheduling, or blocked-thread attribution.',
            'frames': stats([frame['cpu_ms'] for frame in all_frames]),
            'frame_gaps': stats([frame['gap_ms'] for frame in all_frames]),
            'phases': {key: stats(values) for key, values in sorted(phases.items())},
            'dropped_fixed_time_ms': sum(frame['dropped_ms'] for frame in all_frames),
            'stalls': all_stalls}


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument('path', type=Path)
    parser.add_argument('--out', type=Path)
    args = parser.parse_args()
    files = sorted(args.path.glob('runtime-*.csv')) if args.path.is_dir() else [args.path]
    result = summarize([read_trace(file) for file in files])
    text = json.dumps(result, indent=2)
    print(text)
    if args.out:
        args.out.write_text(text+'\n', encoding='utf-8')


if __name__ == '__main__':
    main()
