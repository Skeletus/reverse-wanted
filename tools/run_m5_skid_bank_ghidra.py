"""Bounded ABKC controller recovery with explicit analyst-only import stubs."""
import hashlib
import json
from pathlib import Path
import re
import subprocess

root = Path(__file__).resolve().parents[1]
base = root / 'analysis/m5'
source = Path('D:/NFS MW/Need for Speed Most Wanted 2005/SOUND/SKIDS/SKID_BIG_MB.abk')
bank = source.read_bytes()
assembly = (base/'vehicle-audio-assets-skid-controller.asm.txt').read_text()
calls = [(int(a,16),int.from_bytes(bytes.fromhex(b), 'little')) for a,b in re.findall(r'^\s*([0-9a-f]+):\s+e8\s+((?:[0-9a-f]{2}\s+){4})', assembly,re.M)]
if not calls or any(bank[a] != 0xe8 or int.from_bytes(bank[a+1:a+5], 'little') != index or index>35 for a,index in calls):
    raise ValueError('Disassembly import sites differ from bank')
out = base/'vehicle-audio-skid-bank'
out.mkdir(exist_ok=True)
manifest = out/'import-index-sites.csv'
manifest.write_text('# original file offset, original import index; not rel32\n'+''.join(f'{a:x},{i}\n' for a,i in calls))
(out/'source.json').write_text(json.dumps(dict(source=str(source),sha256=hashlib.sha256(bank).hexdigest(),bytes=len(bank),entry_file_offset='0xb4',code_end_exclusive='0xc30',method='Raw x86-32 import. Ghidra in-memory E8 indices replaced with analyst stubs; original installation untouched.',limitation='Stub one-node-pointer cdecl signatures initially inferred from pushESI, later verified by source-bound original primitives table90bc40 and loader81ab36. Patched targets are not native executable evidence.',calls=len(calls)),indent=2)+'\n')
ghidra = Path('C:/Tools/Ghidra/ghidra_12.1.4_PUBLIC')
java = Path('C:/Program Files/Eclipse Adoptium/jdk-25.0.4.101-hotspot/bin/java.exe')
with (base/'vehicle-audio-skid-bank.log').open('w') as log:
    subprocess.run([str(java),'-Djava.system.class.loader=ghidra.GhidraClassLoader',f'-Duser.home={base / "ghidra-home"}',f'-Dapplication.settingsdir={base / "ghidra-home"}','-cp',str(ghidra/'Ghidra/Framework/Utility/lib/Utility.jar'),'ghidra.Ghidra','ghidra.app.util.headless.AnalyzeHeadless',str(base),'m5-skid-bank','-import',str(source),'-loader','BinaryLoader','-processor','x86:LE:32:default','-noanalysis','-scriptPath',str(root/'tools'),'-postScript','M5SkidBank.java',str(out),str(manifest),'-deleteProject'],stdout=log,stderr=subprocess.STDOUT,check=True)
