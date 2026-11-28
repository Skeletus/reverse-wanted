"""Explicit-seed recovery into new evidence, without altering original assets."""
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
BASE = ROOT / 'analysis/m6.3/full-prop-coverage/native'
SEEDS = ['0x681620', '0x66b690', '0x66b730', '0x684df0', '0x697050']

def main():
    BASE.mkdir(parents=True, exist_ok=True)
    java = Path('C:/Program Files/Eclipse Adoptium/jdk-25.0.4.101-hotspot/bin/java.exe')
    ghidra = Path('C:/Tools/Ghidra/ghidra_12.1.4_PUBLIC')
    with (BASE / 'headless.log').open('w', encoding='utf-8') as log:
        subprocess.run([
            str(java), '-Djava.system.class.loader=ghidra.GhidraClassLoader',
            f'-Duser.home={BASE / "home"}', f'-Dapplication.settingsdir={BASE / "home"}',
            '-cp', str(ghidra / 'Ghidra/Framework/Utility/lib/Utility.jar'),
            'ghidra.Ghidra', 'ghidra.app.util.headless.AnalyzeHeadless', str(BASE),
            'm63-full-props', '-import', 'D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe',
            '-loader-loadLibraries', 'false', '-noanalysis', '-scriptPath', str(ROOT / 'tools'),
            '-postScript', 'M5Focused.java', str(BASE / 'exports'), *SEEDS, '-deleteProject',
        ], stdout=log, stderr=subprocess.STDOUT, check=True)

if __name__ == '__main__':
    main()
