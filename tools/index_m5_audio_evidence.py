"""Index retained audio exports; never promote rejected seeds or derived code."""
import hashlib
import json
import re
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / "analysis/m5"
SOURCE = Path("D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe")
SHA = "80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c"
assert hashlib.sha256(SOURCE.read_bytes()).hexdigest() == SHA
rows = []
for folder in sorted(BASE.glob("vehicle-audio-*")):
    if not folder.is_dir():
        continue
    for path in sorted(folder.glob("0x*.txt")):
        content = path.read_text(encoding="utf-8")
        source_bound = f"SHA256: {SHA}" in content
        rejected = path.stem.lower() in {"0x4e1ba0", "0x4e1600", "0x4e1300", "0x81a156"}
        original = source_bound and "vehicle-audio-skid-bank" != folder.name
        entry = re.search(r"Entry: ([0-9a-fA-Fx]+)", content)
        rows.append(dict(
            path=path.relative_to(ROOT).as_posix(),
            sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
            entry=entry.group(1) if entry else path.stem,
            kind="original-static-export" if original else "derived-or-unbound-export",
            accepted=original and not rejected,
            limitation=("Rejected middle-of-function seed; retained for audit only."
                        if rejected else "Static analysis does not establish runtime execution."
                        if original else "Analyst bank/import reconstruction; consult skid evidence ledger.")))
out = dict(source_path=str(SOURCE), source_sha256=SHA,
           scope="Address-named bounded exports; metadata, curves, raw assembly and asset hashes remain in component ledgers.",
           exports=rows)
(BASE / "vehicle-audio-evidence-index.json").write_text(json.dumps(out, indent=2)+"\n", encoding="utf-8")
print(f'{len(rows)} indexed exports; {sum(row["accepted"] for row in rows)} accepted original entries')
