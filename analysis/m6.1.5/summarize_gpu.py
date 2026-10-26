from pathlib import Path
import csv,json,re
base=Path(__file__).resolve().parent
rows=[]
for p in sorted((base/'gpu-streaming-final').glob('*-streaming.txt')):
 text=p.read_text()
 def number(label):
  m=re.search(re.escape(label)+r': (\d+)',text)
  return int(m[1]) if m else None
 rows.append({'checkpoint':p.name.removesuffix('-streaming.txt'),'resident_sectors':number('Resident streamed sectors'),'gpu_payload_bytes':number('Streamed GPU payload bytes (excluding allocation overhead)'),'pending_sectors':number('Pending upload sectors'),'pending_cpu_gpu_bytes':number('Pending GPU plus CPU reserved bytes'),'sector_ids':re.search(r'Sector IDs: (.*)',text)[1]})
log=(base/'gpu-streaming-final/driving-streaming-telemetry.log').read_text()
latencies=[float(x) for x in re.findall(r'ready_ms=([\d.]+)',log)]
errors=re.findall(r'stream_error=Some\((.*?)\),bytes=',log)
summary={'gpu_checkpoints':rows,'gpu_ready_ms':latencies,'peak_gpu_payload_bytes':max((r['gpu_payload_bytes'] for r in rows),default=0),'peak_resident_sectors':max((r['resident_sectors'] for r in rows),default=0),'sticky_asset_errors':sorted(set(errors)),'notes':'Real one-renderer GPU publication, eviction and revisit. Teleport checkpoints, not physical interdistrict driving. Sticky asset errors retained; entire diagnostic returns failure when any occurred. Payload excludes driver allocation overhead.'}
(base/'GPU-RESULTS.json').write_text(json.dumps(summary,indent=2),encoding='utf-8')
print(json.dumps(summary,indent=2))
