"""Summarize comparable M6.3 desktop runs, restricting samples to the measured frame window."""
import argparse
import csv
import json
import math
import statistics
from collections import defaultdict
from pathlib import Path


def percentiles(values):
    ordered = sorted(values)
    return {f"p{p}": round(ordered[math.ceil(len(ordered) * p / 100) - 1], 3)
            for p in (50, 95, 99)}


def summarize(path, count):
    durations = defaultdict(list)
    frames = []
    residency = []
    last_resources = None
    dropped = None
    run_info = json.loads((path / "start.json").read_text(encoding="utf-8-sig"))
    trace_path = (path / f"runtime-{run_info['pid']}.csv" if "pid" in run_info
                  else max(path.glob("runtime-*.csv"), key=lambda file: file.stat().st_size))
    with trace_path.open() as trace:
        epoch = int(next(trace).split("=")[1].split(";")[0]) / 1e6
        for record in csv.DictReader(trace):
            stamp = int(record["timestamp_us"])
            name = record["name"]
            if name == "render.resources":
                last_resources = record["detail"]
            elif name == "profile.dropped_records":
                dropped = int(record["detail"])
            elif name == "frame":
                residency.append(last_resources)
                fields = dict(item.split("=") for item in record["detail"].split(";"))
                frames.append((stamp, float(fields["gap_ms"]), float(fields["cpu_ms"])))
            elif name in {"drive.step", "frame.scene_updates", "render.draw_encode"}:
                durations[name].append((stamp, int(record["duration_us"]) / 1000))
    if len(frames) < count:
        raise ValueError(f"{path} has only {len(frames)} frames")
    total = len(frames)
    frames = frames[-count:]
    first, last = frames[0][0], frames[-1][0]
    result = {"total_frames": total, "frames": count, "dropped_trace_records": dropped,
              "resident_resource_states": sorted(set(residency[-count:])), "frame_interval_ms": percentiles([r[1] for r in frames]),
              "frame_work_wall_ms": percentiles([r[2] for r in frames])}
    for key, series in durations.items():
        selected = [ms for stamp, ms in series if first <= stamp <= last]
        if selected:
            result[key + "_ms"] = percentiles(selected)
    samples = [json.loads(line) for line in (path / "samples.jsonl").read_text(
        encoding="utf-8-sig").splitlines()]
    origin = run_info["epoch_s"]
    samples = [s for s in samples if epoch + first / 1e6 <= origin + s["elapsed_s"] <= epoch + last / 1e6]
    if len(samples) >= 2:
        cores = (samples[-1]["cpu_s"] - samples[0]["cpu_s"]) / (
            samples[-1]["elapsed_s"] - samples[0]["elapsed_s"])
        result["cpu_core_equivalents"] = round(cores, 3)
        result["estimated_cpu_ms_per_frame"] = round(cores * statistics.mean(r[1] for r in frames), 2)
        result["median_rss_MiB"] = round(statistics.median(s["rss"] for s in samples) / 2**20, 1)
        gpu = [s["gpu_3d_percent"] for s in samples if "gpu_3d_percent" in s]
        if gpu:
            result["mean_gpu_3d_percent"] = round(statistics.mean(gpu), 1)
        result["samples"] = len(samples)
    return result


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directories", nargs="+", type=Path)
    parser.add_argument("--frames", type=int, default=300)
    args = parser.parse_args()
    print(json.dumps({p.name: summarize(p, args.frames) for p in args.directories}, indent=2))
