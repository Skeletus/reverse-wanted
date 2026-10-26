"""Inspect generic LE chunk framing without extracting or modifying assets.
High-bit IDs and payload meanings are not interpreted.
"""
from pathlib import Path
import argparse, collections, json, struct

def inspect(path, total_size=False, max_chunks=1000000, preview=20):
    size=path.stat().st_size; pos=0; count=0; rows=[]; ids=collections.Counter()
    result={'input':str(path.resolve()),'file_bytes':size,'length_mode':'total' if total_size else 'payload'}
    with path.open('rb') as handle:
        while pos+8<=size and count<max_chunks:
            handle.seek(pos); raw=handle.read(8)
            if len(raw)<8: result['error']='file changed or truncated during inspection'; break
            ident,length=struct.unpack('<II',raw); end=pos+length+(0 if total_size else 8)
            if end<pos+8 or end>size:
                result['error']={'offset':pos,'id':f'0x{ident:08X}','size_field':length}; break
            if len(rows)<preview:
                rows.append({'offset':pos,'id':f'0x{ident:08X}',
                    'fourcc':''.join(chr(c) if 32<=c<127 else '.' for c in raw[:4]),'size_field':length,'end':end})
            count+=1; ids[f'0x{ident:08X}']+=1; pos=end
    result.update(valid=pos==size and size>0,stopped_at=pos,chunk_count=count,first=rows,ids=dict(ids))
    if count==max_chunks and pos<size: result['error']='chunk limit reached'
    return result

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('input',type=Path)
    parser.add_argument('--total-size',action='store_true',help='media FOURCC framing includes the 8-byte header')
    parser.add_argument('--max-chunks',type=int,default=1000000)
    parser.add_argument('--preview',type=int,default=20)
    args=parser.parse_args()
    if args.max_chunks<1 or args.preview<0: parser.error('invalid limit')
    try: result=inspect(args.input,args.total_size,args.max_chunks,args.preview)
    except OSError as error: parser.exit(2,f'error: {error}\n')
    print(json.dumps(result,indent=2))
    return 0 if result['valid'] else 1
if __name__=='__main__': raise SystemExit(main())
