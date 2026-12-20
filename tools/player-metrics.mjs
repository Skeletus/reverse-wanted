import fs from 'node:fs'
import assert from 'node:assert/strict'
const base='target/m13/'
function stats(a){
  a.sort((x,y)=>x-y)
  const avg=a.reduce((v,x)=>v+x,0)/a.length
  return {count:a.length,avg,median:a[Math.floor(a.length/2)],p95:a[Math.floor(a.length*.95)],
    p99:a[Math.floor(a.length*.99)],max:a.at(-1)}
}
function frames(name){
  const dir=base+name+'-trace/'
  const data=fs.readFileSync(dir+fs.readdirSync(dir).find(f=>f.endsWith('.csv')),'utf8')
  const metrics={}
  let first, last, ready=0
  for(const line of data.split('\n')){
    const [time,,key,us,detail]=line.split(',')
    if(key==='render.sector_ready') ready++
    if(!['game.gap_ms','game.frame','stream.worker.load','render.gpu_ms','stream.initialize','assets.disk_read'].includes(key)) continue
    if(key==='game.gap_ms'){ first??=+time; last=+time }
    const ms=key.endsWith('_ms')?Number(detail.split('"')[1]):Number(us)/1000
    ;(metrics[key]??=[]).push([Number(time),ms])
  }
  const samples=fs.readFileSync(base+name+'-samples.csv','utf8').trim().replaceAll('"','').split(/\r?\n/).slice(1).map(s=>s.split(',').map(Number))
  const result={firstDriveSeconds:first/1e6,ready,elapsedSeconds:samples.at(-1)[0],cpuSeconds:samples.at(-1)[1],
    peakWorkingMiB:Math.max(...samples.map(s=>s[2]))/1048576,peakGpuPercent:Math.max(...samples.map(s=>s[4])),peakDeviceMiB:Math.max(...samples.map(s=>s[5]))}
  for(const [key,rows] of Object.entries(metrics)){
    const a=rows.filter(([t])=>key!=='game.frame'||(t>=first&&t<=last)).map(r=>r[1])
    result[key]=stats(a)
    if(key==='game.gap_ms'){
      result.fps=1000/result[key].avg
      result.low1=1000/stats(a.slice(-Math.max(1,Math.round(a.length/100)))).avg
      result.over25=a.filter(t=>t>25).length
    }
  }
  return result
}
const summary={}
for(const name of process.argv.slice(2)) summary[name]=frames(name)
const sectors=name=>fs.readFileSync(base+name+'.log','utf8').trim().split(/\r?\n/).filter(l=>/^(sector |parts |car |stream )/.test(l))
const before=sectors('loose-final'),after=sectors('verified/world')
const strip=rows=>rows.map(l=>l.startsWith('sector ')?l.slice(0,l.lastIndexOf(' ')):l)
assert.deepEqual(strip(before),strip(after))
const parts=after.filter(row=>row.startsWith('parts '))
assert.equal(parts.length,32)
summary.catalog=['store','backroom','upgrades'].reduce((o,k,i)=>{
  o[k]=parts.reduce((total,row)=>total+Number(row.split(' ')[2+i]),0)
  return o
},{})
for(const [name,rows] of Object.entries({before,after})){
  const timings=rows.filter(l=>l.startsWith('sector ')).map(l=>+l.split(' ').at(-1))
  assert.equal(timings.length,605)
  summary[name]=stats(timings)
}
fs.writeFileSync(base+'metrics.json',JSON.stringify(summary,null,2)+'\n')
console.log(summary)
