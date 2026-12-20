import fs from 'node:fs'
import path from 'node:path'
import {createHash} from 'node:crypto'

export function files(root, dir = '') {
  const result = []
  for (const entry of fs.readdirSync(path.join(root, dir), {withFileTypes:true})) {
    const name = dir ? dir+'/'+entry.name : entry.name
    if (entry.isDirectory()) result.push(...files(root,name))
    else if (entry.isFile()) result.push(name)
    else throw Error('Unexpected link/device: '+name)
  }
  return result.sort()
}
export function hash(file) {
  const h = createHash('sha256'), b = Buffer.allocUnsafe(1024*1024), fd = fs.openSync(file,'r')
  try {
    for (let n; (n=fs.readSync(fd,b))>0;) h.update(b.subarray(0,n))
    return h.digest('hex')
  } finally { fs.closeSync(fd) }
}
export function audit(root, full=true) {
  const folders={}, types={}, sizes=new Map(), inventory=[]
  let bytes=0
  for (const name of files(root)) {
    const size = fs.statSync(path.join(root,name)).size
    const folder = name.includes('/')?name.split('/')[0]:'(root)'
    const ext = path.extname(name).toLowerCase() || '(none)'
    folders[folder]=(folders[folder]||0)+size
    types[ext]=(types[ext]||0)+size
    bytes+=size
    inventory.push({name,size})
    sizes.set(size,(sizes.get(size)||0)+1)
  }
  const groups=new Map()
  for (const item of inventory) {
    if (!full && sizes.get(item.size)===1) continue
    item.sha256=hash(path.join(root,item.name))
    if (!groups.has(item.sha256)) groups.set(item.sha256,[])
    groups.get(item.sha256).push(item)
  }
  const duplicates=[...groups.values()].filter(g=>g.length>1).map(g=>({
    redundant:g[0].size*(g.length-1),sha256:g[0].sha256,files:g.map(i=>i.name)
  })).sort((a,b)=>b.redundant-a.redundant)
  return {bytes,count:inventory.length,folders,types,largest:inventory.sort((a,b)=>b.size-a.size).slice(0,30),
    redundantBytes:duplicates.reduce((a,g)=>a+g.redundant,0),duplicates,inventory}
}
if (import.meta.main) {
  const report={checkout:audit('.',false),game:audit(process.env.NFS_MW_ROOT),environment:audit('.rockport/environment')}
  if (process.argv[2]) report.standalone=audit(process.argv[2])
  fs.mkdirSync('target/m13',{recursive:true})
  fs.writeFileSync('target/m13/before.json', JSON.stringify(report,null,2),{flag:'wx'})
  for(const [name,{count,bytes,folders,redundantBytes}] of Object.entries(report))
    console.log(name,{count,bytes,folders,redundantBytes})
}
