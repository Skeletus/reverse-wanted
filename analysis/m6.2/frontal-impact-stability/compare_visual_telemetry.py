"""Summarize actual GPU capture simulation traces; never infer motion from PNGs."""
import argparse
import json
import math
from pathlib import Path


def length(vector):
    return math.sqrt(sum(float(value) ** 2 for value in vector))


def summarize(directory):
    path = Path(directory)
    if (path / "INVALID-BASELINE.md").exists():
        raise ValueError(f"Invalid baseline provenance: {path}; read INVALID-BASELINE.md")
    rows = json.loads((path / "telemetry.json").read_text(encoding="utf-8"))
    if not rows:
        raise ValueError(f"Empty telemetry: {path}")
    for row in rows:
        for key in ("position", "velocity", "angular_velocity", "net_impulse", "net_angular_impulse"):
            if not all(math.isfinite(float(v)) for v in row[key]):
                raise ValueError(f"Nonfinite {key}, tick {row['tick']}: {path}")
    impact_index = next((i for i, row in enumerate(rows) if any(c["normal_impulse"] > 0 for c in row["contacts"])), None)
    if impact_index is None:
        raise ValueError(f"No impulse-bearing contact: {path}")
    impact = rows[impact_index]
    before = impact.get("integrated_velocity_before_collision")
    source = "native integrated velocity immediately before collision"
    if before is None:
        before = impact.get("velocity_before_tick")
        source = "velocity entering impact tick (pre-integration)"
    if before is None and impact_index:
        before = rows[impact_index - 1]["velocity"]
        source = "previous tick velocity (pre-integration; legacy capture)"
    start_yaw = rows[0].get("yaw_before_tick", rows[0]["yaw"] if impact_index else None)
    angles = []
    unwrapped = 0.0
    previous_yaw = start_yaw
    if previous_yaw is not None:
        for row in rows:
            unwrapped += math.remainder(row["yaw"] - previous_yaw, math.tau)
            previous_yaw = row["yaw"]
            angles.append(unwrapped)
    initial = rows[0].get("velocity_before_tick")
    point_velocities = [c["relative_velocity"] for c in impact["contacts"] if "relative_velocity" in c]
    return {
        "directory": str(path),
        "ticks": len(rows),
        "initial_speed_kmh": None if initial is None else length(initial) * 3.6,
        "impact_tick": impact["tick"],
        "incoming_impact_speed_kmh": None if before is None else length(before) * 3.6,
        "incoming_speed_measurement": source if before is not None else "unavailable",
        "first_contact_point_speeds_kmh": [length(v) * 3.6 for v in point_velocities],
        "max_yaw_deflection_degrees": None if not angles else math.degrees(max(abs(v) for v in angles)),
        "final_yaw_deflection_degrees": None if not angles else math.degrees(angles[-1]),
        "max_yaw_rate_rad_s": max(abs(row["angular_velocity"][1]) for row in rows),
        "max_world_x_speed_m_s": max(abs(row["velocity"][0]) for row in rows),
        "impact_net_impulse_ns": impact["net_impulse"],
        "impact_net_angular_impulse_nms": impact["net_angular_impulse"],
        "total_net_impulse_ns": [sum(row["net_impulse"][axis] for row in rows) for axis in range(3)],
        "total_net_angular_impulse_nms": [sum(row["net_angular_impulse"][axis] for row in rows) for axis in range(3)],
        "boundary_ticks": sum(bool(row["boundary"]) for row in rows),
        "max_penetration_m": max((c["penetration"] for row in rows for c in row["contacts"]), default=0),
        "frames": sorted(p.name for p in path.glob("*.png")),
    }


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("before")
    parser.add_argument("after")
    parser.add_argument("--output", required=True, help="Output directory for derived JSON/Markdown")
    args = parser.parse_args()
    summaries = {"before": summarize(args.before), "after": summarize(args.after)}
    output = Path(args.output)
    output.mkdir(parents=True, exist_ok=True)
    (output / "capture-telemetry-summary.json").write_text(json.dumps(summaries, indent=2) + "\n", encoding="utf-8")
    labels = [
        ("Initial speed (km/h)", "initial_speed_kmh"),
        ("Incoming impact speed (km/h)", "incoming_impact_speed_kmh"),
        ("First impulse tick", "impact_tick"),
        ("Maximum yaw deflection (degrees)", "max_yaw_deflection_degrees"),
        ("Final yaw deflection (degrees)", "final_yaw_deflection_degrees"),
        ("Maximum yaw rate (rad/s)", "max_yaw_rate_rad_s"),
        ("Maximum world X speed (m/s)", "max_world_x_speed_m_s"),
        ("Boundary ticks", "boundary_ticks"),
        ("Maximum penetration (m)", "max_penetration_m"),
    ]
    def show(value):
        return "unavailable" if value is None else f"{value:.9g}"
    lines = ["# Actual impact-capture telemetry", "", "Derived from retained simulation JSON, not estimated from screenshots.", "", "| Metric | Before | After |", "|---|---:|---:|"]
    for label, key in labels:
        lines.append(f"| {label} | {show(summaries['before'][key])} | {show(summaries['after'][key])} |")
    for name, summary in summaries.items():
        lines += ["", f"{name}: `{summary['directory']}`; incoming speed uses {summary['incoming_speed_measurement']}."]
    lines += ["", "Yaw is unwrapped relative to the initial pre-step heading. A legacy trace lacking that heading at a tick-zero impact leaves deflection unavailable. Contact-point speed includes angular motion and is retained separately from COM translation speed. The road/wall fixture is synthetic; this does not establish original-game parity."]
    (output / "CAPTURE-TELEMETRY.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
    print(json.dumps(summaries, indent=2))


if __name__ == "__main__":
    main()
