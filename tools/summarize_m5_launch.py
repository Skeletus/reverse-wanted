"""Summarize Rust launch diagnostics; never infer original-game handling parity."""
import argparse
import csv
import json
import math
from pathlib import Path


def summarize(path: Path, duration: float = 3.0) -> dict:
    with path.open(newline="") as stream:
        rows = [row for row in csv.DictReader(stream) if float(row["time_s"]) <= duration]
    if not rows:
        raise ValueError(f"empty launch trace: {path}")
    required = ["time_s", "speed_mps", "rpm", "clutch_state", "launch_flags"]
    required += [f"{field}_native{i}" for i in (2, 3) for field in
                 ("slip_mps", "rolling_excess_mps", "drive_torque_nm", "grip_ratio")]
    for row in rows:
        if not all(math.isfinite(float(row[key])) for key in required):
            raise ValueError(f"nonfinite launch diagnostics: {path}")
        if row["collision"] != "0" or row["boundary"] != "0":
            raise ValueError(f"contaminated launch trace: {path}")
    spin = [row for row in rows if max(float(row[f"slip_mps_native{i}"]) for i in (2, 3)) > 0.5]
    saturated = [row for row in rows if min(float(row[f"grip_ratio_native{i}"]) for i in (2, 3)) < 1.0]
    step = float(rows[1]["time_s"]) - float(rows[0]["time_s"]) if len(rows) > 1 else 0.0
    return {
        "source": str(path), "samples": len(rows), "duration_s": float(rows[-1]["time_s"]),
        "final_speed_mps": float(rows[-1]["speed_mps"]),
        "max_rpm": max(float(row["rpm"]) for row in rows),
        "peak_positive_rear_slip_mps": max(float(row[f"slip_mps_native{i}"]) for row in rows for i in (2, 3)),
        "peak_positive_rear_rolling_excess_mps": max(float(row[f"rolling_excess_mps_native{i}"]) for row in rows for i in (2, 3)),
        "peak_rear_drive_torque_nm": max(float(row[f"drive_torque_nm_native{i}"]) for row in rows for i in (2, 3)),
        "first_rear_slip_over_native_launch_threshold_s": float(spin[0]["time_s"]) if spin else None,
        "rear_slip_over_0_5_mps_duration_s": len(spin) * step,
        "rear_saturation_duration_s": len(saturated) * step,
        "clutch_states_observed": sorted({int(row["clutch_state"]) for row in rows}),
        "launch_flags_observed": sorted({int(row["launch_flags"]) for row in rows}),
    }


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path)
    parser.add_argument("--output", type=Path)
    args = parser.parse_args()
    report = {
        "authority": "Rust-only controlled comparison; no matched original-game trace or parity claim",
        "threshold_provenance": "0.5 m/s is original 69eac0 launch trigger; no grip tuning",
        "sampling": "state before requested next input; slip is kernel pre-spin-integration field, rolling excess uses post-integration omega",
        "original_gear_efficiency": summarize(args.directory / "acceleration.csv"),
        "removed_085_approximation": summarize(args.directory / "launch_efficiency_085_historical.csv"),
    }
    text = json.dumps(report, indent=2)
    if args.output:
        args.output.write_text(text + "\n")
    print(text)


if __name__ == "__main__":
    main()
