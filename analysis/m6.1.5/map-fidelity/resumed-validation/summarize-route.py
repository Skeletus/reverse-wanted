"""Summarize the retained route telemetry and external process samples."""
import csv,json,re,sys
from pathlib import Path
root=Path(sys.argv[1])
text=(root/"route-check.txt").read_text(encoding="utf-8")
lines=text.splitlines()
r=list(csv.DictReader((root/"process-memory.csv").open(encoding="utf-8-sig")))
values=lambda pattern: list(map(int,re.findall(pattern,text)))
result={
 "outcome":[l.split(",native_forces")[0] for l in lines if l.startswith(("PASS ","FAIL "))],
 "per_tick_ground":[l for l in lines if l.startswith("Per-tick ground")],
 "invalid_query_events":[l for l in lines if l.startswith("Invalid wheel query:")],
 "sampled_wall_seconds":float(r[-1]["seconds"]),
 "peak_working_set_bytes":max(int(x["working_set_bytes"])for x in r),
 "last_working_set_bytes":int(r[-1]["working_set_bytes"]),
 "peak_private_bytes":max(int(x["private_memory_bytes"])for x in r),
 "last_private_bytes":int(r[-1]["private_memory_bytes"]),
 "peak_handles":max(int(x["handles"])for x in r),
 "peak_source_payload_bytes":max(values(r",bytes=(\d+)")),
 "peak_resident":max(values(r"resident=(\d+)")),
 "obstacle_guard_ticks":max(values(r"collision_steps=(\d+)")),
 "boundary_guard_ticks":max(values(r"boundary_steps=(\d+)")),
 "last_loads":values(r",loads=(\d+)")[-1],
 "last_unloads":values(r",unloads=(\d+)")[-1],
 "stream_error_samples":sum("stream_error=None" not in l for l in lines if "stream_error=" in l),
}
(root/"measurements.json").write_text(json.dumps(result,indent=2)+"\n",encoding="utf-8")
print(json.dumps(result,indent=2))
