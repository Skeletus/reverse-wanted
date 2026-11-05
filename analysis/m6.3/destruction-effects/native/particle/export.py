import subprocess,sys
from pathlib import Path
root=Path.cwd();base=root/'analysis/m6.3/destruction-effects/native/particle';base.mkdir(parents=True,exist_ok=True)
java=Path('C:/Program Files/Eclipse Adoptium/jdk-25.0.4.101-hotspot/bin/java.exe');ghidra=Path('C:/Tools/Ghidra/ghidra_12.1.4_PUBLIC')
with (base/'headless.log').open('w') as log:
 subprocess.run([str(java),'-Djava.system.class.loader=ghidra.GhidraClassLoader',f'-Duser.home={base / "home"}',f'-Dapplication.settingsdir={base / "home"}','-cp',str(ghidra/'Ghidra/Framework/Utility/lib/Utility.jar'),'ghidra.Ghidra','ghidra.app.util.headless.AnalyzeHeadless',str(base),'m63-particles','-import','D:/NFS MW/Need for Speed Most Wanted 2005/speed.exe','-loader-loadLibraries','false','-noanalysis','-scriptPath',str(root/'tools'),'-postScript','M5Focused.java',str(base/'exports'),*sys.argv[1:],'-deleteProject'],stdout=log,stderr=subprocess.STDOUT,check=True)
