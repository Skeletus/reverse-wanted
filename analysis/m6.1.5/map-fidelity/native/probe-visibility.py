"""Read-only polygon/list metadata, bound to native731e70/72ca00/731870."""
import json, struct, math
from pathlib import Path
d=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\TRACKS\L2RA.BUN').read_bytes()
u16=lambda p:struct.unpack_from('<H',d,p)[0]
u32=lambda p:struct.unpack_from('<I',d,p)[0]
f2=lambda p:struct.unpack_from('<2f',d,p)
polys=[]; lists=[]
p=0x170f8+8; end=p+52876
while p<end:
 n=d[p+10]; stop=p+36+n*8
 assert 0<n<128 and stop<=end
 pts=[f2(p+36+i*8) for i in range(n)]
 assert all(math.isfinite(x) for pt in pts for x in pt)
 polys.append(dict(offset=p,id=u16(p+8),count=n,bounds_min=f2(p+12),bounds_max=f2(p+20),center=f2(p+28),points=pts))
 p=stop
assert p==end
p=0x24b28+8;end=p+46904
while p<end:
 n=d[p+15];stop=p+20+n*2
 assert n<128 and stop<=end
 count=u16(p+16)
 assert p+18+count*2<=stop
 lists.append(dict(offset=p,polygon_id=u16(p+12),byte_e=d[p+14],stride_count=n,visible_count=count,
                   visible_ids=[u16(p+18+i*2) for i in range(count)],
                   trailing_words=[u16(q) for q in range(p+18+count*2,stop,2)]))
 p=stop
assert p==end
out=dict(config_first_u32=u32(0x16dd0),polygons=polys,lists=lists,
 limitations=['visible_ids follows native731870 scenery consumer; list trailing words not yet semantically decoded',
 'point selection72ca00 uses polygon containment; this probe does not emulate native edge cases'])
Path(__file__).with_name('visibility-metadata.json').write_text(json.dumps(out,indent=2)+'\n')
print('polygons',len(polys),'lists',len(lists),'config',out['config_first_u32'])
for s in lists:
 if s['polygon_id'] in (101,141,102,191,197,198,199,297):print(s)
