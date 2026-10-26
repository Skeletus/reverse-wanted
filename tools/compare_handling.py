"""M5 trace metrics and paired comparison; never treats Rust self-replay as game parity.

CSV columns follow crates/nfsmw-vehicle/examples/handling_trace.rs. Original
captures must be converted to the same units and Y-up/-Z-forward frame first.
"""
import argparse
import csv
import json
import math
from pathlib import Path


def load(path):
    with Path(path).open(encoding="utf-8-sig", newline="") as stream:
        rows = [{k: float(v) for k, v in row.items()} for row in csv.DictReader(stream)]
    required = {"time_s", "x_m", "y_m", "z_m", "yaw_rad", "speed_mps", "steering_rad", "throttle", "brake", "steer", "handbrake", "collision", "boundary"}
    if len(rows) < 2 or any(not required <= row.keys() for row in rows):
        raise ValueError("trace needs at least two samples and all required columns")
    if any(not math.isfinite(v) for row in rows for v in row.values()):
        raise ValueError("nonfinite sample")
    if any(b["time_s"] <= a["time_s"] for a, b in zip(rows, rows[1:])):
        raise ValueError("sample times must increase strictly")
    if any(row["collision"] or row["boundary"] for row in rows):
        raise ValueError("contact/boundary contamination: repeat on an unobstructed course")
    return rows


def crossing(rows, target):
    for a, b in zip(rows, rows[1:]):
        if a["speed_mps"] < target <= b["speed_mps"]:
            u = (target - a["speed_mps"]) / (b["speed_mps"] - a["speed_mps"])
            return a["time_s"] + u * (b["time_s"] - a["time_s"]) - rows[0]["time_s"]
    return None


def metrics(rows):
    distance = 0.
    stop_distance = stop_time = None
    braking = rows[0]["brake"] > 0 and rows[0]["speed_mps"] > 0.1
    radii, yaw_rates, lateral, slip_angles = [], [], [], []
    for a, b in zip(rows, rows[1:]):
        dt = b["time_s"] - a["time_s"]
        ds = math.sqrt(sum((b[k] - a[k]) ** 2 for k in ("x_m", "y_m", "z_m")))
        distance += ds
        if braking and stop_time is None and abs(b["speed_mps"]) <= 0.1:
            stop_time = b["time_s"] - rows[0]["time_s"]
            stop_distance = distance
        # Wrapped yaw delta supports original captures with [-pi,pi] heading.
        dyaw = math.remainder(b["yaw_rad"] - a["yaw_rad"], math.tau)
        rate = dyaw / dt
        if ds / dt > 1.:
            heading = math.atan2(-(b["x_m"] - a["x_m"]), -(b["z_m"] - a["z_m"]))
            midpoint_yaw = a["yaw_rad"] + dyaw * 0.5
            slip_angles.append(abs(math.remainder(heading - midpoint_yaw, math.tau)))
        if a["time_s"] - rows[0]["time_s"] >= 3. and abs(rate) > 1e-4 and abs(b["speed_mps"]) > 1.:
            radii.append(ds / abs(dyaw))
            yaw_rates.append(rate)
            lateral.append(abs(b["speed_mps"] * rate))
    average = lambda xs: sum(xs) / len(xs) if xs else None
    onset = next((r["time_s"] for r in rows if abs(r["steer"]) > 0.01), None)
    peak = max(abs(r["steering_rad"]) for r in rows)
    response = next((r["time_s"] - onset for r in rows if onset is not None and r["time_s"] >= onset and peak > 0 and abs(r["steering_rad"]) >= peak * 0.9), None)
    return {"duration_s": rows[-1]["time_s"] - rows[0]["time_s"],
            "distance_m": distance, "initial_speed_mps": rows[0]["speed_mps"],
            "zero_to_60_kmh_s": crossing(rows, 60. / 3.6) if abs(rows[0]["speed_mps"]) < 0.1 else None,
            "zero_to_100_kmh_s": crossing(rows, 100. / 3.6) if abs(rows[0]["speed_mps"]) < 0.1 else None,
            "stop_time_s": stop_time, "stop_distance_m": stop_distance,
            "mean_path_radius_after_3s_m": average(radii),
            "mean_yaw_rate_after_3s_radps": average(yaw_rates),
            "mean_kinematic_lateral_accel_after_3s_mps2": average(lateral),
            "peak_steering_rad": peak, "time_to_90_percent_observed_peak_steering_s": response,
            "mean_abs_path_slip_angle_rad": average(slip_angles)}


def paired(reference, candidate):
    # Strict tick alignment intentionally rejects timing drift and input mismatch.
    if len(reference) != len(candidate):
        raise ValueError("paired traces must have equal sample counts; resample explicitly first")
    for a, b in zip(reference, candidate):
        if abs(a["time_s"] - b["time_s"]) > 1e-6:
            raise ValueError("paired timestamps differ")
        if any(abs(a[k] - b[k]) > 1e-6 for k in ("throttle", "brake", "steer", "handbrake")):
            raise ValueError("paired input schedules differ")
    result = {key + "_rmse": math.sqrt(sum((a[key] - b[key]) ** 2 for a, b in zip(reference, candidate)) / len(reference))
              for key in ("speed_mps", "steering_rad")}
    result['yaw_rad_rmse'] = math.sqrt(sum(math.remainder(a['yaw_rad'] - b['yaw_rad'], math.tau) ** 2
                                          for a, b in zip(reference, candidate)) / len(reference))
    result['position_m_rmse'] = math.sqrt(sum(sum((a[k] - b[k]) ** 2 for k in ('x_m', 'y_m', 'z_m'))
                                              for a, b in zip(reference, candidate)) / len(reference))
    return result


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("candidate", type=Path)
    references = parser.add_mutually_exclusive_group()
    references.add_argument("--original", type=Path)
    references.add_argument("--reference-rust", type=Path, help="prior Rust trace; never original-game evidence")
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    candidate = load(args.candidate)
    result = {"candidate": str(args.candidate), "candidate_metrics": metrics(candidate),
              "original_comparison": "not measured", "parity": "not established"}
    if args.original:
        original = load(args.original)
        result.update(original=str(args.original), original_metrics=metrics(original),
                      paired_errors=paired(original, candidate), original_comparison="paired supplied traces; provenance must be checked separately")
    if args.reference_rust:
        previous = load(args.reference_rust)
        result.update(reference_rust=str(args.reference_rust), reference_rust_metrics=metrics(previous),
                      rust_regression_errors=paired(previous, candidate),
                      comparison_authority="Rust before/after only; no original-game measurements")
    text = json.dumps(result, indent=2, allow_nan=False)
    if args.output:
        args.output.write_text(text + "\n", encoding="utf-8")
    print(text)


if __name__ == "__main__":
    main()
