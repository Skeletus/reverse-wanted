"""Independent raw-asset reconciliation of PAN overlaps with native list membership."""
import csv,json,struct,sys
from pathlib import Path
from collections import Counter,defaultdict
out=Path(__file__).resolve().parent
all_hits='--all' in sys.argv
input_name='pan-road-all-intersections.tsv' if all_hits else 'pan-road-intersections.tsv'
output_stem='pan-native-all-selection' if all_hits else 'pan-native-selection'
data=Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\TRACKS\L2RA.BUN').read_bytes()
def chunks(blob):
    pos=0
    while pos<len(blob):
        ident,size=struct.unpack_from('<II',blob,pos);assert pos+8+size<=len(blob)
        yield ident,blob[pos+8:pos+8+size]
        pos+=size+8
container=next(b for i,b in chunks(data) if i==0x80034150)
tables=dict(chunks(container));polygons={}
b=tables[0x34152];pos=0
while pos<len(b):
    ident=struct.unpack_from('<H',b,pos+8)[0];n=b[pos+10]
    polygons[ident]=(struct.unpack_from('<4f',b,pos+12),[struct.unpack_from('<2f',b,pos+36+8*i) for i in range(n)])
    pos+=36+8*n
assert pos==len(b)
regions=[];b=tables[0x34153];pos=0
while pos<len(b):
    ident=struct.unpack_from('<H',b,pos+12)[0];capacity=b[pos+15];n=struct.unpack_from('<H',b,pos+16)[0]
    ids=set(struct.unpack_from('<'+str(n)+'H',b,pos+18))
    regions.append((ident,*polygons[ident],ids));pos+=20+2*capacity
assert pos==len(b)
def contains(region,x,y):
    _,(ax,ay,bx,by),points,_=region
    if not ax<=x<=bx or not ay<=y<=by:return False
    inside=False
    for (a,b),(c,d) in zip(points,points[1:]+points[:1]):
        cross=(x-a)*(d-b)-(y-b)*(c-a)
        if abs(cross)<=.0001 and min(a,c)<=x<=max(a,c) and min(b,d)<=y<=max(b,d):return True
        if (b>y)!=(d>y) and x<a+(y-b)*(c-a)/(d-b):inside=not inside
    return inside
owners=defaultdict(set)
with (out/'placement-bounds.tsv').open() as f:
    for r in csv.DictReader(f,delimiter='\t'):owners[(r['section'],r['solid'])].add(int(r['scene']))
counts=Counter();per_pan=defaultdict(Counter);examples=[]
with (out/input_name).open() as f, (out/(output_stem+'.tsv')).open('w',newline='') as dest:
    reader=csv.DictReader(f,delimiter='\t');fields=reader.fieldnames+['pan_scene_ids','selector','pan_allowed','containing_selectors','allowed_in_any_containing']
    w=csv.DictWriter(dest,fields,delimiter='\t');w.writeheader()
    for r in reader:
        x,y=float(r['x']),float(r['y']);found=[g for g in regions if contains(g,x,y)]
        ids=owners[(r['pan_section'],r['pan_name'])];assert ids
        allowed=bool(found and ids&found[0][3]);any_allowed=any(ids&g[3] for g in found)
        category='outside_linked_polygons' if not found else 'allowed' if allowed else 'excluded'
        counts[category]+=1;per_pan[r['pan_section']][category]+=1
        counts['multiple_containing']+=len(found)>1;counts['allowed_in_any_containing']+=any_allowed
        r.update(pan_scene_ids=','.join(map(str,sorted(ids))),selector=found[0][0] if found else '',pan_allowed=allowed,containing_selectors=','.join(str(g[0]) for g in found),allowed_in_any_containing=any_allowed);w.writerow(r)
        if r['road_section']=='649' and abs(x-5.6403174)<.001 or r['road_section']=='1653' and abs(x-2346.917)<.001:
            examples.append(dict(r,selected_visible_ids=sorted(found[0][3]) if found else []))
summary=dict(polygons=len(polygons),linked_regions=len(regions),counts=counts,per_pan=per_pan,examples=examples,limitations='First containing polygon uses stored list order with no prior region; any-containing count conservatively identifies prior-region ambiguity. Tests observed source PAN scene IDs, not filename-based exclusion. Does not claim original runtime camera equivalence.')
(out/(output_stem+'-summary.json')).write_text(json.dumps(summary,indent=2)+'\n')
print(json.dumps(summary,indent=2))
