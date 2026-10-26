"""Read-only checked BMW crank dependency extraction, matching powertrain.rs."""
import struct,json,hashlib
from pathlib import Path
b=Path('D:/NFS MW/Need for Speed Most Wanted 2005/GLOBAL/ATTRIBUTES.BIN').read_bytes()
w=lambda p:struct.unpack_from('<I',b,p)[0]
a_start=w(28);v_start=w(32);v=b[v_start:v_start+w(24)]
vw=lambda p:struct.unpack_from('<I',v,p)[0]
out={'sha256':hashlib.sha256(b).hexdigest(),'records':[]}
for cls,size in [(0xf1f5fbc7,0x60),(0xc92a0142,0x20),(0x07a7a3e5,0x84)]:
    needle=struct.pack('<II',0x4e085fb3,cls)
    record=v.find(needle)
    if record<0 or v.find(needle,record+1)>=0:raise ValueError('missing/ambiguous BMW class')
    slot=record+28
    if vw(slot)!=0xeffecadd:raise ValueError('unexpected pointer')
    cursor=0;target=None;source=None
    while cursor<len(v):
        total=vw(cursor+4)
        if total<8:raise ValueError('bad chunk')
        if v[cursor:cursor+4]==b'NrtP':
            for p in range(cursor+8,cursor+total,12):
                flags=vw(p+4)
                if flags&65535==2:source=flags>>16
                if source==0 and flags==0x10003 and vw(p)==slot:
                    if target is not None:raise ValueError('duplicate relocation')
                    target=vw(p+8)
        cursor+=total
    if target is None:raise ValueError('no layout relocation')
    at=a_start+target
    out['records'].append({'class':hex(cls),'record':hex(v_start+record),'layout':hex(at),
        'words':list(struct.unpack_from('<'+str(size//4)+'I',b,at)),
        'floats':list(struct.unpack_from('<'+str(size//4)+'f',b,at))})
print(json.dumps(out,indent=2))
