"""M5 CAR_TRANNY additive integration preservation checks; no subjective parity claim."""
from pathlib import Path
import csv,hashlib,json
ROOT=Path(__file__).resolve().parents[1]
a=ROOT/'analysis/m5/vehicle-audio-whine-stems'
b=ROOT/'analysis/m5/vehicle-audio-whine-after'
rows=[]
for p in sorted(a.glob('*.csv')):
 if p.name=='summary.csv':continue
 before=list(csv.DictReader(p.open()));after=list(csv.DictReader((b/p.name).open()))
 keys=[k for k in before[0] if k not in ['pcm_peak','clipped_samples']]
 assert len(before)==len(after)
 changes=[k for k in keys if any(x[k]!=y[k] for x,y in zip(before,after))]
 stems=[]
 for stem in ['gin_acceleration','gin_deceleration','car66','tires']:
  old=a/(p.stem+'-stems')/(stem+'.wav'); new=b/(p.stem+'-stems')/(stem+'.wav')
  stems.append({'name':stem,'identical':old.read_bytes()==new.read_bytes(),'sha256':hashlib.sha256(new.read_bytes()).hexdigest()})
 rows.append({'scenario':p.stem,'ticks':len(before),'checked_columns':len(keys),'changed_existing_columns':changes,'existing_stems':stems})
 assert not changes, (p.name,changes)
 assert all(s['identical'] for s in stems),p.name
baseline=json.loads((ROOT/'analysis/m5/vehicle-audio-whine-baseline-sources.json').read_text())
changed=[]
for entry in baseline:
 p=ROOT/entry['path']
 if p.suffix=='.rs' and hashlib.sha256(p.read_bytes()).hexdigest()!=entry['sha256']:changed.append(entry['path'])
allowed=['audio.rs','audio_mix.rs','audio_scenarios.rs','audio_assets.rs','main.rs']
assert all(Path(p).name in allowed for p in changed),changed
summary_before=list(csv.DictReader((a/'summary.csv').open()));summary_after=list(csv.DictReader((b/'summary.csv').open()))
output={'assertions_passed':True,'scenarios':rows,'changed_preexisting_rust_files':changed,
 'total_ticks':sum(r['ticks'] for r in rows),'summary_before':summary_before,'summary_after':summary_after,
 'limitations':'Same Rust fixture and inputs; unchanged stems/telemetry prove preservation, not original-game audible parity.'}
(ROOT/'analysis/m5/vehicle-audio-whine-preservation.json').write_text(json.dumps(output,indent=2)+'\n')
print(f"PASS {len(rows)} scenarios; {output['total_ticks']} ticks; existing four stems bit-identical; all existing non-PCM columns unchanged")

# Rebuilt shipping binary must reproduce the exact captured output/commands.
final=ROOT/'analysis/m5/vehicle-audio-whine-final-recapture'
reproduced=[]
for before in sorted(b.rglob('*')):
 if before.suffix in ['.csv','.wav']:
  relative=before.relative_to(b); actual=final/relative
  assert actual.read_bytes()==before.read_bytes(),str(relative)
  reproduced.append(str(relative))
roll=[]
for original in sorted((ROOT/'analysis/m5/body-roll-scenarios').glob('*.csv')):
 actual=ROOT/'analysis/m5/vehicle-audio-whine-roll'/original.name
 assert original.read_bytes()==actual.read_bytes(),original.name
 roll.append(original.name)
assert len(roll)==12
import re
checks={}
for file in ['vehicle-audio-whine-tests.log','vehicle-audio-whine-installed-tests.log']:
 text=(ROOT/'analysis/m5'/file).read_text(encoding='utf-8-sig')
 results=re.findall(r'test result: ok\. (\d+) passed; (\d+) failed;',text)
 assert results and 'test result: FAILED' not in text
 checks[file]=sum(int(passed)for passed,failed in results)
source_inventory=json.loads((ROOT/'analysis/m5/vehicle-audio-transformation-source-recheck.json').read_text())
for item in source_inventory['files']:
 assert hashlib.sha256(Path(item['source']).read_bytes()).hexdigest()==item['sha256'],item['source']
tranny=Path('D:/NFS MW/Need for Speed Most Wanted 2005/SOUND/ENGINE/CAR_TRANNY.abk')
assert hashlib.sha256(tranny.read_bytes()).hexdigest()=='fce5bd8ed3ef4ab7d14c52610cd59901f00d6000d87050ef6c10631eca4f8d6c'
output.update(final_binary_capture_files_identical=reproduced,unchanged_body_roll_scenarios=roll,tests_passed=checks,original_sources_unchanged=True)
(ROOT/'analysis/m5/vehicle-audio-whine-preservation.json').write_text(json.dumps(output,indent=2)+'\n')
print(f"PASS {len(reproduced)} final capture files; 12 body-roll CSVs identical; {sum(checks.values())} regression tests; installed source hashes unchanged")
