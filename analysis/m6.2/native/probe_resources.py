"""Read-only original resource census, bounded by directory/chunk/CARP lengths."""
from pathlib import Path
import struct, json, collections, math

root = Path(r"D:\NFS MW\Need for Speed Most Wanted 2005")
out = Path(__file__).resolve().parent
u32 = lambda d,o: struct.unpack_from('<I',d,o)[0]
def chunks(d):
    p=0
    while p<len(d):
        tag,size=struct.unpack_from('<II',d,p); end=p+8+size
        assert end<=len(d)
        yield tag,p,d[p+8:end]
        p=end
track=(root/'TRACKS/L2RA.BUN').read_bytes()
directory=next(d for tag,p,d in chunks(track) if tag==0x34110)
records=[]
groups=collections.Counter()
with (root/'TRACKS/STREAML2RA.BUN').open('rb') as f:
    for p in [-1,*range(0,len(directory),92)]:
        if p == -1:
            sector=-1; start=0; data=track
        else:
            sector=struct.unpack_from('<H',directory,p+8)[0]
            start,size=struct.unpack_from('<II',directory,p+20)
            f.seek(start); data=f.read(size)
        for tag,offset,chunk in chunks(data):
            if tag not in [0x3b800,0x3b801]: continue
            pad=(-start-offset-8)%16
            if u32(chunk,pad)!=0x43415250: pad+=16
            d=chunk[pad:]; assert u32(d,0)==0x43415250
            for n in range(u32(d,4)>>5):
                group=u32(d,12)*16+n*16
                groups[hex(u32(d,group))]+=1
                first=group+16*u32(d,group+12)
                for i in range(u32(d,group+8)):
                    entry=first+i*16
                    if u32(d,entry)!=0x636f0000:continue
                    if u32(d,entry+8)==0: continue
                    flags=u32(d,entry+4); assert flags&2, (sector,hex(flags),u32(d,entry+8))
                    pos=entry+u32(d,entry+12); count=u32(d,entry+8); length=flags>>8
                    assert count*112<=length and pos+length<=len(d)
                    for j in range(count):
                        raw=d[pos+j*112:pos+(j+1)*112]
                        records.append(dict(sector=sector,index=j,position=struct.unpack_from('<3f',raw),
                            radius=struct.unpack_from('<f',raw,12)[0],half_extents=struct.unpack_from('<3f',raw,16),
                            word1c=hex(u32(raw,28)),bytes20_2f=raw[32:48].hex(),matrix=struct.unpack_from('<16f',raw,48)))
b=(root/'GLOBAL/GLOBALB.BUN').read_bytes()
base=0x2340b0
bmw=[]
for i in range(10):
    r=b[base+i*48:base+(i+1)*48]
    bmw.append(dict(index=i,rotation_i16=struct.unpack_from('<4h',r),translation_i16=struct.unpack_from('<3h',r,8),
                    flags=hex(struct.unpack_from('<H',r,14)[0]),half_extents_i16=struct.unpack_from('<3h',r,16),
                    child_count=r[22],first_child=struct.unpack_from('<h',r,30)[0],word20=hex(u32(r,32)),material=hex(u32(r,36)),word28=hex(u32(r,40)),word2c=hex(u32(r,44))))
(out/'co-records.json').write_text(json.dumps(records,indent=2))
(out/'bmw-shape-records.json').write_text(json.dumps(bmw,indent=2))
summary=dict(co_records=len(records),co_sectors=len(set(r['sector'] for r in records)),
    status=collections.Counter(r['bytes20_2f'][:2] for r in records),groups=groups)
(out/'co-summary.json').write_text(json.dumps(summary,indent=2))
print(json.dumps(summary,indent=2))
