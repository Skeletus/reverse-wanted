"""Retain bounded byte evidence for PAN instances and worst transform outliers."""
import csv,json,struct
from pathlib import Path
out=Path(__file__).resolve().parent
with (out/'placement-bounds.tsv').open() as f: rows=list(csv.DictReader(f,delimiter='\t'))
selected=[r for r in rows if r['solid'].startswith('PAN_')]
selected+=sorted([r for r in rows if r['solid'].startswith('TRN_')],key=lambda r:-float(r['outside_authored_bounds']))[:20]
selected+=sorted(rows,key=lambda r:-float(r['outside_authored_bounds']))[:20]
results=[]
with Path(r'D:\NFS MW\Need for Speed Most Wanted 2005\TRACKS\STREAML2RA.BUN').open('rb') as f:
    for r in selected:
        scene=int(r['scene_offset']);f.seek(scene);kind,size=struct.unpack('<II',f.read(8));assert kind==0x80034100
        position=scene+8;end=position+size
        while position<end:
            f.seek(position);kind,size=struct.unpack('<II',f.read(8))
            if kind==0x34103:
                at=(position+8+15)&~15;at+=int(r['instance'])*64
                f.seek(at);record=f.read(64)
                results.append(dict(section=int(r['section']),scene=int(r['scene']),instance=int(r['instance']),model=r['model'],solid=r['solid'],solid_key=r['selected_key'],solid_offset=int(r['solid_offset']),placement_offset=at,placement_record_hex=record.hex(),flags=r['flags'],outside_authored_bounds=float(r['outside_authored_bounds']),coordinates='stored visual original XYZ; viewer [X,Z,-Y]'))
                break
            position+=size+8
(out/'placement-byte-evidence.json').write_text(json.dumps(results,indent=2)+'\n')
print(f'{len(results)} bounded original placement records retained')
