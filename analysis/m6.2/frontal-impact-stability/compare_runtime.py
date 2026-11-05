"""Summarize retained full-BMW traces; this is not an original-fidelity oracle."""
import csv
import json
import math
import re
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parent


def load(label):
    folder = ROOT / label / ("runtime-verified" if label == "before" else "runtime")
    if (folder / "INVALID-BASELINE.md").exists():
        raise RuntimeError(f"Invalid baseline: {folder}")
    with (folder / "summary.tsv").open() as stream:
        rows = list(csv.DictReader(stream, delimiter="\t"))
    exact = defaultdict(lambda: [0.0, 0.0, 0.0])
    headings = {}
    net_heading = defaultdict(float)
    normal_speed = {}
    initial_headings = {"oblique_left": math.pi/4, "oblique_right": -math.pi/4,
                        "side_left": math.pi/2, "side_right": -math.pi/2}
    # The pre-fix instrumented solver already recorded the actual r x deltaJ.
    # Use this rather than the older summary's post-tick COM approximation.
    with (folder / "telemetry.tsv").open() as stream:
        next(stream)
        for line in stream:
            fields = line.split("\t")
            name = fields[0]
            if fields[7].strip() != "[]" and name not in normal_speed:
                velocity = re.search(r"Vec3\(([^)]+)\)", fields[4])
                normal_speed[name] = abs(float(velocity.group(1).split(",")[2]))
            x, y, z, w = json.loads(fields[3])
            # Native orientation has the fixed pi-Y visual basis conversion.
            yaw = math.atan2(2*(x*z+w*y), 1-2*(x*x+y*y))-math.pi
            previous = headings.get(name, initial_headings.get(name, 0.0))
            net_heading[name] += math.atan2(math.sin(yaw-previous), math.cos(yaw-previous))
            headings[name] = yaw
            for match in re.findall(r"angular_impulse: Vec3\(([^)]+)\)", fields[7]):
                for axis, value in enumerate(map(float, match.split(","))):
                    exact[fields[0]][axis] += value
    for row in rows:
        row["angular_impulse_exact"] = exact[row["case"]]
        row["heading_degrees"] = math.degrees(net_heading[row["case"]])
        row["wall_normal_speed_after_first_contact"] = normal_speed.get(row["case"])
    return rows


if __name__ == "__main__":
    data = {label: load(label) for label in ("before", "after")}
    (ROOT / "runtime-comparison.json").write_text(json.dumps(data, indent=2) + "\n")
    lines = [
        "# Complete BMW / synthetic flat-road and wall results",
        "",
        "Initial speed is declared; post-contact speed is total speed immediately after the first contact tick. Heading is unwrapped across the retained native quaternion trace, including the fixed visual pi-Y basis. Exact angular impulse sums solve-time r × deltaJ, not post-tick lever arms. Results are measurements, not original-game tolerances.",
        "",
        "| Case | Initial km/h | Before/after first-contact speed m/s | After wall-normal speed m/s | Before/after peak yaw rad/s | Before/after final heading degrees | After normal impulse Ns | After net yaw impulse Nms | After max penetration mm | After final speed m/s |",
        "|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|",
    ]
    old = {row["case"]: row for row in data["before"]}
    for row in data["after"]:
        baseline = old[row["case"]]
        pair = lambda key: f"{float(baseline[key]):.6g} / {float(row[key]):.6g}"
        lines.append(f"| {row['case']} | {float(row['speed_before'])*3.6:.3f} | {pair('speed_after_first_contact')} | {row['wall_normal_speed_after_first_contact']:.6g} | {pair('max_yaw')} | {pair('heading_degrees')} | {float(row['normal_impulse']):.6g} | {row['angular_impulse_exact'][1]:.6g} | {float(row['max_penetration'])*1000:.6g} | {float(row['final_speed']):.6g} |")
    (ROOT / "RUNTIME-MATRIX.md").write_text("\n".join(lines) + "\n", encoding="utf-8")
