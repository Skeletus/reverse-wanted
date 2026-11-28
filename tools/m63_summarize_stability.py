"""Summarize durable M6.3 process, frame and physics traces without inventing GPU timings."""
import argparse
import csv
import datetime
import json
import math
import re
from pathlib import Path
import statistics


def distribution(values):
    if not values:
        return None
    values.sort()
    return dict(count=len(values), mean=statistics.mean(values),
                p95=values[math.ceil(len(values) * .95) - 1],
                p99=values[math.ceil(len(values) * .99) - 1], maximum=values[-1])


def summarize_process(path):
    records = [json.loads(line) for line in path.read_text(encoding="utf-8").splitlines()]
    samples = [row for row in records if row["event"] == "sample"]
    exits = [row for row in records if row["event"] == "exit"]
    result = dict(command=records[0]["command"],
                  exit=exits[-1] if exits else None,
                  samples=len(samples))
    for key in ["WorkingSet64", "PeakWorkingSet64", "PrivateMemorySize64"]:
        result[key] = max((row[key] for row in samples), default=None)
    if len(samples) >= 2:
        elapsed = samples[-1]["elapsed_s"] - samples[0]["elapsed_s"]
        result["average_logical_cores"] = (
            samples[-1]["CPU"] - samples[0]["CPU"]) / elapsed if elapsed else None
        tail = samples[len(samples) * 2 // 3:]
        result["private_bytes_first_last"] = [samples[0]["PrivateMemorySize64"], samples[-1]["PrivateMemorySize64"]]
        result["private_bytes_last_third_range"] = [min(row["PrivateMemorySize64"] for row in tail),
                                                    max(row["PrivateMemorySize64"] for row in tail)]
        minute = [row for row in samples if row["elapsed_s"] >= samples[-1]["elapsed_s"] - 60]
        result["private_bytes_last_minute_range"] = [min(row["PrivateMemorySize64"] for row in minute),
                                                    max(row["PrivateMemorySize64"] for row in minute)]
        result["private_bytes_last_minute_delta"] = minute[-1]["PrivateMemorySize64"] - minute[0]["PrivateMemorySize64"]
    frames, work, ticks = [], [], []
    positions = []
    steps = 0
    dropped_ms = 0.
    high_water = {}
    gpu_known = {}
    dropped = None
    last_frame_epoch = None
    for profile in path.parent.glob("runtime-*.csv"):
        with profile.open(encoding="utf-8") as source:
            header = next(source)
            epoch = int(re.search(r"unix_epoch_us=(\d+)", header)[1]) / 1e6
            for row in csv.DictReader(source):
                if row["name"] == "drive.step":
                    ticks.append(float(row["duration_us"]) / 1000)
                if row["name"] == "frame":
                    last_frame_epoch = epoch + float(row["timestamp_us"]) / 1e6
                    fields = dict(field.split("=", 1) for field in row["detail"].split(";"))
                    frames.append(float(fields["gap_ms"]))
                    work.append(float(fields["cpu_ms"]))
                    steps += int(fields["steps"])
                    dropped_ms += float(fields["dropped_ms"])
                if row["name"] == "drive.context":
                    match = re.search(r"position=Vec3\(([^)]*)\)", row["detail"])
                    if match:
                        positions.append(tuple(float(value) for value in match[1].split(",")))
                if row["name"] == "props.tick":
                    fields = dict(field.split("=", 1) for field in row["detail"].split(";"))
                    for key in ["bodies", "awake", "candidates", "hits", "impacts",
                                "world_contacts", "fragments", "particles",
                                "contact_shapes", "world_shapes", "pending_updates", "effect_requests"]:
                        if key in fields:
                            high_water[key] = max(high_water.get(key, 0), int(fields[key]))
                if row["name"] == "profile.dropped_records":
                    dropped = int(row["detail"])
                if row["name"] == "render.resources":
                    fields = dict(field.split("=", 1) for field in row["detail"].split(";"))
                    for key, value in fields.items():
                        gpu_known[key] = max(gpu_known.get(key, 0), int(value))
    result.update(frame_intervals_ms=distribution(frames), frame_work_ms=distribution(work),
                  physics_ticks_ms=distribution(ticks), physics_high_water=high_water,
                  gpu_known_high_water=gpu_known, dropped_profile_records=dropped,
                  frame_reported_steps=steps, simulated_seconds=steps / 120,
                  discarded_frame_time_ms=dropped_ms)
    if positions:
        result["sampled_path_m"] = sum(math.dist(a, b) for a, b in zip(positions, positions[1:]))
        result["sampled_position_bounds"] = [[min(p[axis] for p in positions), max(p[axis] for p in positions)]
                                             for axis in range(3)]
    if last_frame_epoch is not None:
        active = [row for row in samples if datetime.datetime.fromisoformat(row["utc"]).timestamp() <= last_frame_epoch]
        if active:
            minute = [row for row in active if row["elapsed_s"] >= active[-1]["elapsed_s"] - 60]
            result["active_last_minute_private_bytes"] = dict(
                minimum=min(row["PrivateMemorySize64"] for row in minute),
                maximum=max(row["PrivateMemorySize64"] for row in minute),
                delta=minute[-1]["PrivateMemorySize64"] - minute[0]["PrivateMemorySize64"])
    return result


def summarize_stress(path):
    cases = {}
    with path.open(encoding="utf-8") as source:
        for line in source:
            row = json.loads(line)
            name = row["case"]
            case = cases.setdefault(name, dict(ticks=[], peak={}))
            if "tick_us" not in row:
                case["checkpoint"] = row
                continue
            case["ticks"].append(row["tick_us"] / 1000)
            for key in ["bodies", "awake", "candidates", "hits", "contacts", "world_contacts", "contacted", "contact_archetypes"]:
                if key in row:
                    case["peak"][key] = max(case["peak"].get(key, 0), row[key])
    for case in cases.values():
        case["ticks_ms"] = distribution(case.pop("ticks"))
    return cases


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    args = parser.parse_args()
    report = dict(processes={}, stress={}, limitations=[
        "Working set and private bytes are sampled process values, not allocation attribution.",
        "Frame work is CPU-side wall time. GPU residency and GPU timestamps were not measured.",
        "Concurrent compilation or other host load can affect wall-clock percentiles.",
        "A missing exit record indicates incomplete evidence, not a successful run."])
    for path in sorted(args.directory.rglob("process.jsonl")):
        report["processes"][str(path.parent.relative_to(args.directory))] = summarize_process(path)
    for path in sorted(args.directory.rglob("ticks.jsonl")):
        report["stress"][str(path.parent.relative_to(args.directory))] = summarize_stress(path)
    (args.directory / "MEASUREMENTS.json").write_text(json.dumps(report, indent=2) + "\n", encoding="utf-8")


if __name__ == "__main__":
    main()
