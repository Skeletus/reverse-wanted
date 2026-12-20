import fs from 'node:fs'
import path from 'node:path'
import { createHash } from 'node:crypto'
import { crc32, zstdDecompressSync } from 'node:zlib'
import assert from 'node:assert/strict'
import { files, hash } from './storage-audit.mjs'
import inputs from './player-inputs.json' with {type:'json'}
import codecs from './player-decoders.json' with {type:'json'}

// Independent audit of the finished folder, including every byte in the logical
// track, zero-length vehicle placeholders and the non-BC material fallback.
function openArchive(file) {
  const data=fs.readFileSync(file)
  assert.equal(data.toString('ascii',0,4),'RPK1')
  const n=data.readUInt32LE(data.length-36)
  const raw=data.subarray(-36-n,-36)
  assert(createHash('sha256').update(raw).digest().equals(data.subarray(-32)))
  const index=JSON.parse(raw)
  const logical=Buffer.allocUnsafe(index.size)
  let cursor=0
  for(const [at,length,offset,stored,check] of index.blocks){
    assert.equal(cursor,at)
    const page=data.subarray(offset,offset+stored)
    const decoded=stored===length?page:zstdDecompressSync(page,{maxOutputLength:length})
    assert.equal(decoded.length,length)
    assert.equal(crc32(decoded),check)
    cursor+=decoded.copy(logical,at)
  }
  assert.equal(cursor,index.size)
  return {logical,index}
}
const digest=b=>createHash('sha256').update(b).digest('hex')
export function verifyPlayer(dir){
  const file=name=>path.join(dir,name)
  const expected=new Set(['manifest.json','rockport-game.exe','data/GLOBAL/player.tbl','data/CARS/vehicles.rpk'])
  const {logical,index}=openArchive(file('data/CARS/vehicles.rpk'))
  for(const [name,sha] of Object.entries(inputs.game)){
    if(name==='speed.exe') continue
    if(name.startsWith('CARS/')){
      const [pos,n]=index.files[name.slice(5).toUpperCase()]
      assert.equal(digest(logical.subarray(pos,pos+n)),sha,name)
      continue
    }
    const english=name.replace(/_spanish_pal\.vp6$/,'_english_pal.vp6')
    if(english!==name && inputs.game[english]===sha) continue
    expected.add('data/'+name)
    const src=file('data/'+name)
    if(name==='TRACKS/STREAML2RA.BUN'){
      const world=openArchive(src)
      assert.equal(digest(world.logical),sha)
      assert.equal(Object.keys(world.index.files).length,720)
      assert(Object.keys(world.index.resources.solids).length>0)
      assert(Object.keys(world.index.resources.textures).length>0)
    }else assert.equal(hash(src),sha,name)
  }
  for(const [name,sha] of Object.entries(inputs.environment)){
    const relative='.rockport/environment/'+name
    expected.add(relative)
    assert.equal(name.endsWith('.rgba')?digest(openArchive(file(relative)).logical):hash(file(relative)),sha,name)
  }
  for(const [name,sha] of Object.entries(codecs)){
    const relative='bin/'+path.basename(name)
    expected.add(relative)
    assert.equal(hash(file(relative)),sha,name)
  }
  assert.deepEqual(files(dir),[...expected].sort())
  console.log('Verified all logical resources and player file allowlist')
}
if(import.meta.main)verifyPlayer(process.argv[2])
