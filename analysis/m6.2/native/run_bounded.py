"""Workspace-private persistent Ghidra import; explicit seed recovery, no autoanalysis."""
import argparse
import subprocess
from pathlib import Path

p = argparse.ArgumentParser()
p.add_argument("output")
p.add_argument("seeds", nargs="+")
a = p.parse_args()
root = Path(__file__).resolve().parents[3]
base = Path(__file__).resolve().parent
for seed in a.seeds:
    assert seed.startswith("0x") and 0x400000 <= int(seed,16) < 0x900000
java = Path("C:/Program Files/Eclipse Adoptium/jdk-25.0.4.101-hotspot/bin/java.exe")
ghidra = Path("C:/Tools/Ghidra/ghidra_12.1.4_PUBLIC")
selection = ["-process", "speed.exe"] if (base / "m62-bounded.gpr").exists() else ["-import", "D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe"]
with (base / (a.output + ".log")).open("w") as log:
    subprocess.run([str(java), "-Djava.system.class.loader=ghidra.GhidraClassLoader",
        f"-Duser.home={root / 'analysis/m5/ghidra-home'}", f"-Dapplication.settingsdir={root / 'analysis/m5/ghidra-home'}",
        "-cp",str(ghidra / "Ghidra/Framework/Utility/lib/Utility.jar"),"ghidra.Ghidra",
        "ghidra.app.util.headless.AnalyzeHeadless",str(base),"m62-bounded",*selection,"-noanalysis",
        "-scriptPath",str(root / "tools"),"-postScript","M5Focused.java",str(base / a.output),*a.seeds],
        stdout=log,stderr=subprocess.STDOUT,check=True)
