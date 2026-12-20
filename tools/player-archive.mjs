import fs from 'node:fs'
import { createHash } from 'node:crypto'
import { zstdCompressSync, zstdDecompressSync, constants, crc32 } from 'node:zlib'
import assert from 'node:assert/strict'

const sha = bytes => createHash('sha256').update(bytes).digest()
const u32 = value => { const b=Buffer.alloc(4); b.writeUInt32LE(value); return b }

// Bound decode work irrespective of carrier size. Top-level world headers get
// their own records so an inventory scan skips geometry and texture bodies.
export class Archive {
  constructor(file) {
    this.fd = fs.openSync(file,'wx')
    this.index = {size:0,blocks:[],files:{}}
    this.byHash = new Map()
    this.at = 0
    this.saved = 0
    this.write(Buffer.from('RPK1'))
  }
  write(b) {
    assert.equal(fs.writeSync(this.fd,b),b.length)
    this.at+=b.length
  }
  add(b) {
    for(let i=0;i<b.length;i+=131072){
      const raw=b.subarray(i,i+131072), digest=sha(raw).toString('hex')
      let ref=this.byHash.get(digest)
      if(!ref){
        let data=raw
        if(raw.length>=256){
          const packed=zstdCompressSync(raw,{params:{[constants.ZSTD_c_compressionLevel]:6}})
          if(packed.length<raw.length*0.95) {
            assert(zstdDecompressSync(packed).equals(raw))
            data=packed
          }
        }
        ref=[this.at,data.length]
        this.byHash.set(digest,ref)
        this.write(data)
      } else this.saved+=raw.length
      this.index.blocks.push([this.index.size,raw.length,...ref,crc32(raw)])
      this.index.size+=raw.length
    }
  }
  resource(name,b) {
    assert(!Object.hasOwn(this.index.files,name))
    this.index.files[name]=[this.index.size,b.length]
    this.add(b)
  }
  world(track,stream) {
    const sections=[]
    for(let p=0;p<track.length;){
      const end=p+8+track.readUInt32LE(p+4)
      assert(end<=track.length)
      if(track.readUInt32LE(p)===0x34110){
        assert.equal((end-p-8)%92,0)
        for(let q=p+8;q<end;q+=92)
          sections.push([track.readUInt32LE(q+20),track.readUInt32LE(q+24),track.readUInt16LE(q+8)])
      }
      p=end
    }
    assert.equal(sections.length,720)
    for(const [at,size,id] of sections.sort(([a],[b])=>a-b)){
      const end=at+size
      assert(at>=this.index.size && end<=stream.length && at%2048===0)
      assert(!Object.hasOwn(this.index.files,id))
      this.add(stream.subarray(this.index.size,at))
      this.index.files[id]=[at,size]
      for(let p=at;p<end;){
        const next=p+8+stream.readUInt32LE(p+4)
        assert(next<=end)
        this.add(stream.subarray(p,p+8))
        this.add(stream.subarray(p+8,next))
        p=next
      }
    }
    this.add(stream.subarray(this.index.size))
    assert.equal(this.index.size,stream.length)
  }
  finish(){
    const json=Buffer.from(JSON.stringify(this.index))
    assert(json.length<=16*1024*1024)
    this.write(json)
    this.write(u32(json.length))
    this.write(sha(json))
    fs.closeSync(this.fd)
    return {raw:this.index.size,stored:this.at,duplicateBytes:this.saved,blocks:this.index.blocks.length,
      resources:Object.keys(this.index.files).length,indexBytes:json.length+40}
  }
}

// These tables use the verified PC revision's existing runtime addresses.
// Its file-backed data ranges have file offset equal to VA minus 0x400000.
export function playerTables(exe) {
  assert.equal(sha(exe).toString('hex'),'80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c')
  const pieces=[Buffer.from('RPT1')]
  function table(key,n,offset=key-0x400000){
    assert(offset>=0x490000 && offset+n<=0x50e000)
    pieces.push(u32(key),u32(n),exe.subarray(offset,offset+n))
  }
  for(const key of [0x890960,0x89096c,0x8a9388,0x8aae8c,0x891608,0x8aabe0,0x8910f0,
    0x8aad98,0x8f89d8,0x8f89dc,0x891218,0x8f89d0,0x8f89d4,0x8a9500,0x89119c,0x890dc4,
    0x890cd4,0x8f8ab4,0x8ab240,0x8f8d38,0x8f8d40,0x8f8d3c,0x8f8d44,0x8f8d48,0x89551c,
    0x8967e0,0x8aabd8,0x8f8d28,0x8f8d2c,0x8f8d24,0x8aac84,0x8f8d30,0x8f8d34,0x8aacec,0x894b58,
    0x8a938c,0x8f8a90,0x8f8a94,0x8f8ab0,0x8aac78,0x896d64,0x890d60,0x8933d4,0x8f8aac,
    0x8ab238,0x8ab234,0x8ab230,0x8ab22c,0x8ab23c,0x8ab228,0x8f8fe4,0x8f8fe0]) table(key,4)
  for(const key of [0x8ee068,0x8ee07c,0x8f8ee0,...Array.from({length:7},(_,i)=>0x8f8e34+20*i)]){
    table(key,20)
    if(key!==0x8f8e34) table(exe.readUInt32LE(key-0x400000+16),key<0x8f0000?352:key===0x8f8ee0?84:24)
  }
  table(0x8ecb70,514)
  table(0x8f1550,513*4)
  table(0x4ec4e8,209*8,0x4ec4e8)
  table(0x4f03e8,6508,0x4f03e8)
  return Buffer.concat(pieces)
}
