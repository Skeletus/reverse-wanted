"""Join all scaled original registrations and verify their exported initial body poses."""
import argparse
import csv
import json
import math
import re
import struct
from collections import Counter
from pathlib import Path


def matrix(q):
    x, y, z, w = q
    return [
        [1-2*(y*y+z*z), 2*(x*y+w*z), 2*(x*z-w*y)],
        [2*(x*y-w*z), 1-2*(z*z+x*x), 2*(y*z+w*x)],
        [2*(x*z+w*y), 2*(y*z-w*x), 1-2*(x*x+y*y)],
    ]


def quaternion(m):
    trace = sum(m[i][i] for i in range(3))
    if trace > 0:
        root = math.sqrt(trace+1)
        return [(m[1][2]-m[2][1])*.5/root, (m[2][0]-m[0][2])*.5/root,
                (m[0][1]-m[1][0])*.5/root, root*.5]
    i = max(range(3), key=lambda a: m[a][a])
    j, k = (i+1) % 3, (i+2) % 3
    root = math.sqrt(m[i][i]-m[j][j]-m[k][k]+1)
    gain = .5/root if root else 0
    q = [0.0]*4
    q[i], q[j], q[k], q[3] = root*.5, (m[i][j]+m[j][i])*gain, (m[i][k]+m[k][i])*gain, (m[j][k]-m[k][j])*gain
    return q


def transform(m, point):
    return [sum(point[i]*m[i][j] for i in range(3)) for j in range(3)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("runtime_csv", type=Path)
    parser.add_argument("runtime_log", type=Path)
    parser.add_argument("output_csv", type=Path)
    args = parser.parse_args()
    raw = Path(__file__).resolve().parents[1] / "raw"
    registrations = {row["scenery_join"]["placement_id"]: row for row in
                     json.loads((raw / "prop-placement-34027.json").read_text())
                     if row["scenery_join"].get("placement_id")}
    with args.runtime_csv.open(encoding="utf-8-sig") as src:
        runtime = {int(row["registration_offset"]): row for row in csv.DictReader(src)}
    log = args.runtime_log.read_text(encoding="utf-8-sig")
    rejected = {int(m[1], 16) for m in re.finditer(r"unsupported prop scale:[^\n]*?row=0x([a-f0-9]+)", log)}
    source_reasons = {int(m[2]): m[1] for m in re.finditer(r"^([^:\n]+): registration=(\d+)", log, re.M)}
    fields = ("row_offset", "model", "attribute", "collision", "placement", "status",
              "body_quaternion_length_squared_error", "promoted_matrix_rigid_error",
              "exported_pose_error", "exported_center_offset_error_m", "runtime_gate")
    counts = Counter()
    with (raw / "placements.csv").open() as placements, args.output_csv.open("w", newline="") as output:
        writer = csv.DictWriter(output, fields)
        writer.writeheader()
        for scene in csv.DictReader(placements):
            row = registrations.get(scene["placement_id"])
            if not row:
                continue
            linear = [int(n)/8192 for n in scene["matrix_i16_row_major"].split()]
            if max(abs(math.hypot(*linear[i:i+3])-1) for i in (0, 3, 6)) <= .001:
                continue
            m0 = matrix(row["quaternion_raw"])
            m1 = matrix(quaternion(m0))
            q2 = quaternion(m1)
            length = math.hypot(*q2)
            q = [v/length for v in q2]
            rigid = matrix(q)
            q_error = abs(length*length-1)
            matrix_error = max(abs(m1[i][j]-rigid[i][j]) for i in range(3) for j in range(3))
            offset = row["row_offset"]
            pose_error = center_error = ""
            if offset in runtime:
                prop = runtime[offset]
                assert max(q_error, matrix_error) <= .001, row
                renderer = matrix([-q[2], -q[1], -q[0], q[3]])
                pose = [struct.unpack("<f", struct.pack("<f", float(v)))[0] for v in prop["original_pose_column_major"].split()]
                pose_error = max(abs(renderer[i][j]-pose[4*i+j]) for i in range(3) for j in range(3))
                center = list(map(float, prop["local_center_renderer"].split()))
                expected_offset = transform(m0, center[::-1])[::-1]
                registration_pivot = row["position_physics"][:3][::-1]
                expected_offset = [v + registration_pivot[i] - pose[12+i] for i,v in enumerate(expected_offset)]
                stored_offset = transform(renderer, list(map(float, prop["placed_center_renderer"].split())))
                center_error = max(abs(a-b) for a,b in zip(expected_offset, stored_offset))
                assert max(pose_error, center_error) < .00001, (row, pose_error, center_error)
                status = "admitted"
            elif offset in rejected:
                assert max(q_error, matrix_error) > .001, row
                status = "nonrigid promoted pose"
            else:
                status = "unadmitted source profile or placement"
            counts[status] += 1
            writer.writerow(dict(zip(fields, (hex(offset), scene["model_name"], row["smackable_key"],
                row["collision_key"], scene["placement_id"], status, q_error, matrix_error, pose_error, center_error,
                source_reasons.get(offset, "profile or collision lookup did not produce a source")
                if status == "unadmitted source profile or placement" else status))))
    print(dict(counts))


if __name__ == "__main__":
    main()
