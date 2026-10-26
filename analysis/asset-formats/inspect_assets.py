from pathlib import Path
import json,struct,collections,hashlib
root=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005')
out=Path(r'D:\Repositorios Github\reverse-most-wanted\analysis\asset-formats')
files=sorted(p for p in root.rglob('*') if p.is_file())
inv=[{'path':str(p.relative_to(root)), 'size':p.stat().st_size} for p in files]
(out/'inventory.json').write_text(json.dumps(inv,indent=2))
ext=collections.Counter(p.suffix.lower() for p in files)
dirs={d:{'files':sum(p.relative_to(root).parts[0]==d for p in files),'bytes':sum(p.stat().st_size for p in files if p.relative_to(root).parts[0]==d)} for d in sorted(p.name for p in root.iterdir() if p.is_dir())}
summary={'root':str(root),'files':len(files),'bytes':sum(x['size'] for x in inv),'extensions':dict(ext.most_common()),'directories':dirs}
(out/'inventory-summary.json').write_text(json.dumps(summary,indent=2))
selected=[]
for d in ['GLOBAL','CARS','TRACKS','FRONTEND','SOUND','MOVIES','LANGUAGES','NIS']:
 group=[p for p in files if p.relative_to(root).parts[0]==d]
 if d=='GLOBAL': selected+=group
 elif d=='CARS': selected += [p for p in group if p.parent.name=='BMWM3GTR']
 elif d=='SOUND':
  for suffix in sorted(set(p.suffix.lower() for p in group)):
   selected += [p for p in group if p.suffix.lower()==suffix][:2]
 else:
  for suffix in sorted(set(p.suffix.lower() for p in group)):
   selected += [p for p in group if p.suffix.lower()==suffix][:2]
samples=[]
for p in selected:
 with p.open('rb') as f: b=f.read(256)
 samples.append({'path':str(p.relative_to(root)),'size':p.stat().st_size,'offset':0,'hex':b.hex(' '),'ascii':''.join(chr(x) if 32<=x<127 else '.' for x in b),'u32le_first16':list(struct.unpack('<'+'I'*(min(len(b),64)//4),b[:min(len(b),64)//4*4]))})
(out/'headers.json').write_text(json.dumps(samples,indent=2))
print(json.dumps(summary,indent=2))
for s in samples: print(s['path'],s['size'],s['hex'][:95],s['ascii'][:80])
