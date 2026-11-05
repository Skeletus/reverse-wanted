import csv
import json
from pathlib import Path

root = Path(__file__).resolve().parent
output = root / "after/feature-regression"
results = []
for path in sorted(output.glob("*-physical.csv")):
    with path.open() as stream:
        rows = list(csv.DictReader(stream))
    settled = [r for r in rows if int(r["tick"]) >= 120]
    before = root.parent / "feature-regression" / path.name
    with before.open() as stream:
        baseline_rows = list(csv.DictReader(stream))
    physical_diff = next((int(a["tick"]) for a, b in zip(rows, baseline_rows)
                          if any(a[k] != b[k] for k in a if k != "stream_ready")), None)
    results.append({
        "feature": path.stem, "ticks": len(rows),
        "post_settle_invalid": sum(int(r["invalid_queries"]) for r in settled),
        "post_settle_boundaries": sum(r["boundary"] == "true" for r in settled),
        "post_settle_contacts": sum(r["obstacle"] == "true" for r in settled),
        "post_settle_not_stream_ready": sum(r["stream_ready"] != "true" for r in settled),
        "final_grounded": int(rows[-1]["grounded"]),
        "prior_m62_trace_byte_equal": before.exists() and before.read_bytes() == path.read_bytes(),
        "first_physical_difference_tick": physical_diff,
        "prior_post_settle_not_stream_ready": sum(r["stream_ready"] != "true" for r in baseline_rows[120:]),
        "first_120_contact_ticks": [int(r["tick"]) for r in rows[:120] if r["obstacle"] == "true"],
    })
(output / "summary.json").write_text(json.dumps(results, indent=2) + "\n")
print(json.dumps(results, indent=2))
assert len(results) == 5 and all(r["ticks"] == 720 for r in results)
# ready() also requires every wanted visual package to finish its asynchronous
# upload. It is not a collision-support availability predicate; report it rather
# than incorrectly rejecting ordinary prefetching as a physics failure.
assert all(r["post_settle_invalid"] == r["post_settle_boundaries"] == r["post_settle_contacts"] == 0 for r in results)
