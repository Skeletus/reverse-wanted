"""Bounded raw CAR_TRANNY bank Ghidra cross-check with explicit import-index stubs."""
import hashlib
import json
from pathlib import Path
import subprocess

root=Path(__file__).resolve().parents[1]
base=root/'analysis/m5'
source=Path('D:/NFS MW/Need for Speed Most Wanted 2005/SOUND/ENGINE/CAR_TRANNY.abk')
bank=source.read_bytes()
digest=hashlib.sha256(bank).hexdigest()
if digest!='fce5bd8ed3ef4ab7d14c52610cd59901f00d6000d87050ef6c10631eca4f8d6c':raise ValueError('Different original CAR_TRANNY bank')
graph=json.loads((base/'vehicle-audio-whine-tranny-graph.json').read_text())
out=base/'vehicle-audio-whine-tranny-ghidra'
out.mkdir(exist_ok=True)
manifest=out/'import-index-sites.csv'
manifest.write_text('# Original bank callsite offset,index; analyst stubs are not original targets\n'+''.join(f'{int(n["file"],16):x},{n["index"]}\n' for n in graph['nodes']))
(out/'source.json').write_text(json.dumps(dict(source=str(source),sha256=digest,bytes=len(bank),original_executable_sha256='80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c',primitive_table='0x90bc40',native_relocator='0x81ab36',entry='0xa4',calls=39,method='Raw x86-32 import, in-memory analyst stubs replace import indices only; original installation read-only',limit='Actual native primitives independently exported in vehicle-audio-skid-primitives. Stub addresses are analysis aids, not original call targets.'),indent=2)+'\n')
ghidra=Path('C:/Tools/Ghidra/ghidra_12.1.4_PUBLIC')
java=Path('C:/Program Files/Eclipse Adoptium/jdk-25.0.4.101-hotspot/bin/java.exe')
with (base/'vehicle-audio-whine-tranny-ghidra.log').open('w') as log:
    subprocess.run([str(java),'-Djava.system.class.loader=ghidra.GhidraClassLoader',f'-Duser.home={base/"ghidra-home"}',f'-Dapplication.settingsdir={base/"ghidra-home"}','-cp',str(ghidra/'Ghidra/Framework/Utility/lib/Utility.jar'),'ghidra.Ghidra','ghidra.app.util.headless.AnalyzeHeadless',str(base),'m5-whine-tranny','-import',str(source),'-loader','BinaryLoader','-processor','x86:LE:32:default','-noanalysis','-scriptPath',str(root/'tools'),'-postScript','M5WhineTranny.java',str(out),str(manifest),'-deleteProject'],stdout=log,stderr=subprocess.STDOUT,check=True)
