"""Empirical VPAK directory reader for the supplied NFSMW attribute files.

Two payload spans per record are reported as A/B; their semantics are not assumed.
No extraction, modification, or execution occurs.
"""
import argparse
import hashlib
import json
import struct
from pathlib import Path


def inspect(path):
    if path.stat().st_size > 64*1024*1024:
        raise ValueError('input exceeds 64 MiB inspection cap')
    data = path.read_bytes()
    if len(data)<16 or data[:4]!=b'VPAK':
        raise ValueError('not a VPAK header')
    count, names_offset, names_size = struct.unpack_from('<III',data,4)
    if 16+count*20>names_offset or names_offset+names_size>len(data):
        raise ValueError('directory or name table outside file')
    names = data[names_offset:names_offset+names_size]
    rows = []
    spans = []
    for i in range(count):
        entry = 16+i*20
        name_offset, a_size, b_size, a_offset, b_offset = struct.unpack_from('<5I',data,entry)
        if name_offset>=len(names):
            raise ValueError('name outside string table')
        end=names.find(b'\0',name_offset)
        if end<0:
            raise ValueError('unterminated name')
        name=names[name_offset:end].decode('ascii')
        row={'index':i, 'entry_file_offset':entry, 'name':name, 'name_table_offset':name_offset}
        for label, off, size in [('A',a_offset,a_size),('B',b_offset,b_size)]:
            if off<names_offset+names_size or off+size>len(data):
                raise ValueError(f'{name} {label} payload outside bounds')
            payload=data[off:off+size]
            row[label]={'offset':off,'size':size,'end':off+size,
                        'header_hex':payload[:32].hex(' '),'sha256':hashlib.sha256(payload).hexdigest()}
            if label == 'B':
                cursor=0
                chunks=[]
                while cursor+8<=size:
                    tag=payload[cursor:cursor+4]
                    total=struct.unpack_from('<I',payload,cursor+4)[0]
                    if total<8 or cursor+total>size:
                        break
                    chunks.append({'offset_in_B':cursor,'tag_hex':tag.hex(' '),
                                   'tag_ascii':tag.decode('ascii','replace'),'total_bytes':total})
                    cursor+=total
                row[label]['chunk_framing']={'exact_end':cursor==size,'stopped_at':cursor,'chunks':chunks}
            spans.append((off,off+size,i,label))
        rows.append(row)
    spans.sort()
    overlaps=[{'left':list(a),'right':list(b)} for a,b in zip(spans,spans[1:]) if a[1]>b[0]]
    return {'input':str(path.resolve()),'sha256':hashlib.sha256(data).hexdigest(),'size':len(data),
            'count':count,'names_offset':names_offset,'names_size':names_size,'rows':rows,
            'overlaps':overlaps,'limitations':['Empirical directory layout; payload A/B semantics, record schema and hashes not interpreted.']}


if __name__=='__main__':
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('input',type=Path)
    parser.add_argument('--output',type=Path)
    args=parser.parse_args()
    try:
        result=inspect(args.input)
        if args.output:
            args.output.write_text(json.dumps(result,indent=2),encoding='utf8')
            print(json.dumps({k:v for k,v in result.items() if k!='rows'},indent=2))
        else:
            print(json.dumps(result,indent=2))
    except (ValueError,OSError,UnicodeError) as error:
        parser.exit(2,str(error)+'\n')
