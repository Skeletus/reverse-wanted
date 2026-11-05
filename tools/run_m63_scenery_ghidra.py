"""Recover explicit scenery seeds in an isolated analysis project; input read-only."""
import subprocess
import sys
from pathlib import Path

root = Path(__file__).resolve().parents[1]
base = root / 'analysis/m6.3/native-scenery'
base.mkdir(parents=True, exist_ok=True)
seeds = sys.argv[1:]
if not seeds or any(not s.startswith('0x') or not 0x400000 <= int(s, 16) < 0x900000 for s in seeds):
    raise ValueError('explicit executable seeds required')
java = Path('C:/Program Files/Eclipse Adoptium/jdk-25.0.4.101-hotspot/bin/java.exe')
ghidra = Path('C:/Tools/Ghidra/ghidra_12.1.4_PUBLIC')
with (base / 'headless.log').open('w') as log:
    subprocess.run([
        str(java), '-Djava.system.class.loader=ghidra.GhidraClassLoader',
        f'-Duser.home={base / "home"}', f'-Dapplication.settingsdir={base / "home"}',
        '-cp', str(ghidra / 'Ghidra/Framework/Utility/lib/Utility.jar'),
        'ghidra.Ghidra', 'ghidra.app.util.headless.AnalyzeHeadless', str(base),
        'm63-scenery', '-import', 'D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe',
        '-loader-loadLibraries', 'false', '-noanalysis', '-scriptPath', str(root / 'tools'), '-postScript',
        'M5Focused.java', str(base / 'exports'), *seeds, '-deleteProject',
    ], stdout=log, stderr=subprocess.STDOUT, check=True)
