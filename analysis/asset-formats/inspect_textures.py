"""Bounded empirical parser for compressed texture records in sampled NFSMW TPK chunks.
Only JDLZ entries are decoded; HUFF and other encodings remain explicit unknowns.
"""
from pathlib import Path
import sys,struct,json,argparse,hashlib
sys.path.insert(0,str(Path(__file__).resolve().parents[2]/'tools'))
from jdlz import decode_jdlz

def inspect(path,max_input=64*1024*1024):
 if path.stat().st_size>max_input: raise ValueError('input cap exceeded')
 data=path.read_bytes(); chunks={}
 def walk(start,end,depth):
  if depth>5: raise ValueError('nesting cap exceeded')
  pos=start
  while pos+8<=end:
   ident,n=struct.unpack_from('<II',data,pos); nxt=pos+8+n
   if nxt>end: raise ValueError('chunk outside parent')
   chunks.setdefault(ident,[]).append((pos+8,n))
   if ident&0x80000000 and n: walk(pos+8,nxt,depth+1)
   pos=nxt
  if pos!=end: raise ValueError('partial chunk header')
 walk(0,len(data),0)
 indexes=chunks.get(0x33310002,[]); directories=chunks.get(0x33310003,[])
 if len(indexes)!=1 or len(directories)!=1: raise ValueError('requires one indexed compressed texture pack')
 off,n=indexes[0]
 if n%8: raise ValueError('unexpected index stride')
 index=[struct.unpack_from('<II',data,p) for p in range(off,off+n,8)]
 off,n=directories[0]
 if n%24 or len(index)*24!=n: raise ValueError('unexpected directory stride')
 ranges=chunks.get(0x33320002,[]); rows=[]
 for i,pos in enumerate(range(off,off+n,24)):
  key,start,packed_len,decoded_len,flags,unknown=struct.unpack_from('<6I',data,pos)
  if index[i]!=(key,0): raise ValueError('index/directory mismatch')
  if not any(a<=start and start+packed_len<=a+z for a,z in ranges): raise ValueError('entry outside data chunk')
  blob=data[start:start+packed_len]; row={'record_offset':pos,'key':f'0x{key:08X}','data_offset':start,'packed_bytes':packed_len,'declared_decoded_bytes':decoded_len,'flags':flags,'unknown':unknown,'magic':blob[:4].decode('ascii','replace')}
  if blob[:4]==b'JDLZ':
   decoded,used=decode_jdlz(blob)
   if len(decoded)!=decoded_len or len(decoded)<156: raise ValueError('decoded size mismatch')
   tail=decoded[-156:]; pixel_bytes=len(decoded)-156
   name=tail[12:36].split(b'\0',1)[0].decode('ascii')
   repeat_key=struct.unpack_from('<I',tail,36)[0]
   width,height=struct.unpack_from('<HH',tail,68)
   pixel_len1=struct.unpack_from('<I',tail,56)[0]; pixel_len2=struct.unpack_from('<I',tail,64)[0]
   fmt=tail[144:148].decode('ascii','replace'); block_bytes={'DXT1':8,'DXT3':16,'DXT5':16}.get(fmt)
   expected=((width+3)//4)*((height+3)//4)*block_bytes if block_bytes else None
   valid=repeat_key==key and pixel_len1==pixel_len2==pixel_bytes==expected and width>0 and height>0
   row.update(name=name,width_candidate=width,height_candidate=height,format_tag=fmt,pixel_bytes=pixel_bytes,
              size_field_0x38=pixel_len1,size_field_0x40=pixel_len2,expected_single_level_dxt_bytes=expected,
              repeated_key_matches=repeat_key==key,layout_checks_pass=valid,decoded_sha256=hashlib.sha256(decoded).hexdigest(),
              metadata_decoded_offset=pixel_bytes,metadata_hex=tail.hex(' '),compressed_consumed=used)
  else: row['limitation']='compression not decoded; texture name/dimensions/format unknown'
  rows.append(row)
 return {'input':str(path.resolve()),'sha256':hashlib.sha256(data).hexdigest(),'rows':rows}
if __name__=='__main__':
 parser=argparse.ArgumentParser(description=__doc__); parser.add_argument('input',type=Path); args=parser.parse_args()
 try: print(json.dumps(inspect(args.input),indent=2))
 except (ValueError,OSError,UnicodeError) as e: parser.exit(2,str(e)+'\n')

