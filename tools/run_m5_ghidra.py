"""Run bounded seed recovery with existing Ghidra/JDK and workspace-local settings."""
import argparse
import subprocess
from pathlib import Path

root = Path(__file__).resolve().parents[1]
parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('seeds', nargs='+')
parser.add_argument('--output', default='ghidra-components')
parser.add_argument('--project', default='m5-focused')
parser.add_argument('--script', default='M5Focused.java')
args = parser.parse_args()
for seed in args.seeds:
    if not seed.startswith('0x') or not 0x400000 <= int(seed, 16) < 0x900000:
        raise ValueError('expected explicit original executable address')
base = root / 'analysis/m5'
ghidra = Path('C:/Tools/Ghidra/ghidra_12.1.4_PUBLIC')
java = Path('C:/Program Files/Eclipse Adoptium/jdk-25.0.4.101-hotspot/bin/java.exe')
with (base / (args.output + '.log')).open('w') as log:
    subprocess.run([str(java), '-Djava.system.class.loader=ghidra.GhidraClassLoader',
        f'-Duser.home={base / "ghidra-home"}', f'-Dapplication.settingsdir={base / "ghidra-home"}',
        '-cp', str(ghidra / 'Ghidra/Framework/Utility/lib/Utility.jar'),
        'ghidra.Ghidra', 'ghidra.app.util.headless.AnalyzeHeadless', str(base), args.project,
        '-import', 'D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe', '-noanalysis',
        '-scriptPath', str(root / 'tools'), '-postScript', args.script,
        str(base / args.output), *args.seeds, '-deleteProject'], stdout=log, stderr=subprocess.STDOUT, check=True)
