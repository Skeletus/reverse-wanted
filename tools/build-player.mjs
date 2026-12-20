import assert from 'node:assert/strict'
import fs from 'node:fs'
import path from 'node:path'
import { execFileSync } from 'node:child_process'
import { files, hash } from './storage-audit.mjs'
import { Archive, playerTables } from './player-archive.mjs'
import { verifyPlayer } from './verify-player.mjs'

const game=process.env.NFS_MW_ROOT
const run=process.argv[2] || 'release'
assert(/^[a-zA-Z0-9_-]+$/.test(run))
const out=path.resolve('target/m13',run)
const dir=path.join(out,'Rockport')
const inputs=JSON.parse(fs.readFileSync('tools/player-inputs.json'))
const report={version:1,archives:{},aliases:{},folders:{},sourceBytes:0}
const manifest={version:1,files:{}}
const write=(name,data)=>fs.writeFileSync(path.join(out,name),JSON.stringify(data,null,2)+'\n')
function dest(name){
  assert(!name.split('/').some(x=>x==='..'||!x))
  const file=path.join(dir,name)
  fs.mkdirSync(path.dirname(file),{recursive:true})
  return file
}
function copy(src,name,digest){
  const file=dest(name)
  fs.copyFileSync(src,file,fs.constants.COPYFILE_EXCL)
  if(digest)assert.equal(hash(file),digest,name)
}
function archive(name,make){
  const pack=new Archive(dest(name))
  make(pack)
  report.archives[name]=pack.finish()
  console.log(name,report.archives[name])
}
function validate(file,expected){
  const digest=hash(file)
  assert.equal(digest,expected,file)
  report.sourceBytes+=fs.statSync(file).size
}
assert(game && fs.existsSync(game),'Set NFS_MW_ROOT')
assert(!fs.existsSync(out),'Choose a fresh release name')
fs.mkdirSync(dir,{recursive:true})
const ffmpeg=path.dirname(process.env.ROCKPORT_FFMPEG)
const vgm=path.dirname(process.env.ROCKPORT_VGMSTREAM)
const bins=JSON.parse(fs.readFileSync('tools/player-decoders.json'))
for(const [name,digest] of Object.entries(bins)){
  const base=name.startsWith('ffmpeg/')?ffmpeg:vgm
  const file=path.basename(name)
  copy(path.join(base,file),'bin/'+file,digest)
}
for(const [name,digest] of Object.entries(inputs.game)) validate(path.join(game,name),digest)
for(const [name,digest] of Object.entries(inputs.environment)) validate(path.join('.rockport/environment',name),digest)
const read=name=>fs.readFileSync(path.join(game,name))
const stream='TRACKS/STREAML2RA.BUN'
const resources=JSON.parse(execFileSync('cargo',['run','--locked','--offline','--release','-p','rockport-assets',
  '--example','player_check','--',game,'--index'],{maxBuffer:16<<20,stdio:['ignore','pipe','inherit']}))
report.shared={solids:Object.keys(resources.solids).length,textures:Object.keys(resources.textures).length}
archive('data/'+stream,p=>{
  p.index.resources=resources
  p.world(read('TRACKS/L2RA.BUN'),read(stream))
})
archive('data/CARS/vehicles.rpk',p=>{
  for(const name of Object.keys(inputs.game)) if(name.startsWith('CARS/')) p.resource(name.slice(5).toUpperCase(),read(name))
})
fs.writeFileSync(dest('data/GLOBAL/player.tbl'),playerTables(read('speed.exe')))
for(const [name,digest] of Object.entries(inputs.game)){
  if(name===stream || name.startsWith('CARS/') || name==='speed.exe') continue
  // The existing language resolver uses the English file for missing variants.
  const fallback=name.replace(/_spanish_pal\.vp6$/,'_english_pal.vp6')
  if(name!==fallback && inputs.game[fallback]===digest){
    report.aliases[name]=fallback
    continue
  }
  copy(path.join(game,name),'data/'+name,digest)
}
for(const [name,digest] of Object.entries(inputs.environment)){
  const src=path.join('.rockport/environment',name),target='.rockport/environment/'+name
  if(name.endsWith('.rgba')) archive(target,p=>p.resource(name,fs.readFileSync(src)))
  else copy(src,target,digest)
}
for(const folder of ['','facades/','surfaces/']){
  const meta=JSON.parse(fs.readFileSync('.rockport/environment/'+folder+'manifest.json'))
  assert(meta.validated && meta.size===2048)
  for(const [name,digest] of Object.entries(meta.files)) assert.equal(inputs.environment[folder+name],digest)
}
execFileSync('cargo',['build','--profile','production','--features','standalone','--locked','--offline','-p','rockport-game'],{stdio:'inherit'})
copy('target/production/rockport-game.exe','rockport-game.exe')
fs.mkdirSync(path.join(out,'symbols'))
fs.copyFileSync('target/production/rockport_game.pdb',path.join(out,'symbols/rockport_game.pdb'))
for(const name of files(dir)) {
  manifest.files[name]=hash(path.join(dir,name))
}
fs.writeFileSync(dest('manifest.json'),JSON.stringify(manifest,null,2)+'\n')
execFileSync(path.join(dir,'rockport-game.exe'),['--verify-install'],{cwd:dir,windowsHide:true})
verifyPlayer(dir)
// File integrity cannot prove that the extracted numeric tables cover physics.
// Exercise a real drive and career transitions before emitting a download.
const env={...process.env,NFS_MW_ROOT:path.join(dir,'data'),NFSMW_GAME_ROOT:path.join(dir,'data'),
  ROCKPORT_FFMPEG:path.join(dir,'bin/ffmpeg.exe'),ROCKPORT_VGMSTREAM:path.join(dir,'bin/vgmstream-cli.exe'),
  ROCKPORT_PROFILE_DIR:path.join(out,'test-profiles')}
execFileSync('cargo',['test','--release','--locked','--offline','-p','rockport-game','--bin','rockport-game',
  '--','installed_standalone_navigation','--ignored','--test-threads=1'],{stdio:'inherit',env})
for(const name of files(dir)){
  const folder=name.startsWith('data/')?name.split('/')[1]:name.split('/')[0]
  report.folders[folder]=(report.folders[folder]||0)+fs.statSync(path.join(dir,name)).size
}
report.installedBytes=Object.values(report.folders).reduce((a,b)=>a+b,0)
report.fileCount=Object.keys(manifest.files).length+1
write('sizes.json',report)
console.log('Installed bytes', report.installedBytes)
execFileSync('pwsh',['-NoProfile','-File','tools/player-zip.ps1',out],{stdio:'inherit'})
const zip=path.join(out,'Rockport.zip')
report.downloadBytes=fs.statSync(zip).size
report.sha256=hash(zip)
write('sizes.json',report)
console.log('Download bytes',report.downloadBytes,report.sha256)
