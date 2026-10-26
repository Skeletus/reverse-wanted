"""Index bounded vehicle-audio evidence without reopening the executable."""
import hashlib
import json
from pathlib import Path

root = Path(__file__).resolve().parents[1]
base = root / 'analysis/m5'
source = Path('D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe')
sha = hashlib.sha256(source.read_bytes()).hexdigest()
assert sha == '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c'
rows = []
for folder in sorted(base.glob('vehicle-audio-native-*')):
    if not folder.is_dir():
        continue
    for path in sorted(folder.glob('0x*.txt')):
        text = path.read_text()
        assert f'SHA256: {sha}' in text
        rejected = path.stem.lower() == '0x4e1ba0'
        rows.append(dict(path=path.relative_to(root).as_posix(),
                         sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                         original_entry=path.stem,
                         accepted=not rejected,
                         limitation=('Rejected middle-of-function seed; no independent routine claim.'
                                     if rejected else 'Static explicit-seed recovery, not runtime execution.')))
out = dict(source_path=str(source), source_sha256=sha,
           method='REA identity/open; focused search timed out at300s; standalone Ghidra noanalysis explicit seeds.',
           rea_closed=True, exports=rows)
(base / 'vehicle-audio-native-evidence-index.json').write_text(json.dumps(out, indent=2) + '\n')
print(f'{len(rows)} source-bound exports, {sum(x["accepted"] for x in rows)} accepted; SHA {sha}')
