"""Summarize matching before/after road_transition TSV replays."""
import csv
import gzip
import math
import re
import sys
from collections import defaultdict

VEC = r"Vec3\(([^,]+), ([^,]+), ([^)]+)\)"
CONTACT = re.compile(
    r"normal_impulse: ([^,]+).*?linear_impulse: " + VEC
    + r".*?position_correction: " + VEC + r".*?triangle_id: (\d+)"
)


def vector(value):
    return tuple(map(float, re.fullmatch(VEC, value).groups()))


def load(path):
    cases = defaultdict(list)
    opener = gzip.open if path.endswith(".gz") else open
    with opener(path, "rt", newline="") as stream:
        for row in csv.DictReader(stream, delimiter="\t"):
            cases[row["sector"], row["triangle"], row["speed_kmh"]].append(row)
    return cases


def summarize(rows):
    contacts = [match for row in rows for match in CONTACT.findall(row["contacts"])]
    speeds = [math.hypot(*vector(row["velocity"])[::2]) * 3.6 for row in rows]
    start, direction, finish = (vector(rows[index][key]) for index, key in (
        (0, "start"), (0, "direction"), (-1, "position")
    ))
    return (
        len(contacts),
        sum(int(c[-1]) >> 31 for c in contacts),
        max((float(c[0]) for c in contacts), default=0.),
        max((math.hypot(float(c[1]), float(c[3])) for c in contacts), default=0.),
        max((math.hypot(*map(float, c[4:7])) for c in contacts), default=0.),
        min(speeds),
        max(abs(vector(row["omega"])[1]) for row in rows),
        sum((end - begin) * axis for begin, end, axis in zip(start, finish, direction)),
    )


before, after = map(load, sys.argv[1:])
assert before.keys() == after.keys()
print("sector,triangle,kmh,phase,contacts,wall_contacts,peak_normal_Ns,"
      "peak_horizontal_Ns,peak_correction_m,min_kmh,peak_yaw_rad_s,progress_m")
for key, baseline in before.items():
    current = after[key]
    assert len(baseline) == len(current)
    for phase, rows in (("before", baseline), ("after", current)):
        result = summarize(rows)
        print(",".join((*key, phase, *(f"{value:.7g}" for value in result))))
    if all(row["contacts"] == "[]" for row in baseline + current):
        assert baseline == current, key
        print(f"Identical no-contact trace {key}", file=sys.stderr)
