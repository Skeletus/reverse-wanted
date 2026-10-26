"""Export empirically validated JDLZ/DXT entries to a NEW workspace DDS directory.
Unsupported compression fails unless --skip-unsupported is explicitly selected.
"""
from pathlib import Path
import argparse,struct,json,re
from inspect_textures import inspect
from jdlz import decode_jdlz

def dds_header(width,height,fmt,nbytes):
 if fmt not in ('DXT1','DXT3','DXT5') or not (0<width<=16384 and 0<height<=16384): raise ValueError('unsupported DDS fields')
 expected=((width+3)//4)*((height+3)//4)*(8 if fmt=='DXT1' else 16)
 if expected!=nbytes: raise ValueError('DDS payload size mismatch')
 fields=[124,0x81007,height,width,nbytes,0,0]+[0]*11
 fields += [32,4,int.from_bytes(fmt.encode('ascii'),'little'),0,0,0,0,0]
 fields += [0x1000,0,0,0,0]
 header=b'DDS '+struct.pack('<31I',*fields)
 assert len(header)==128
 return header

def main():
 parser=argparse.ArgumentParser(description=__doc__); parser.add_argument('input',type=Path); parser.add_argument('output',type=Path)
 parser.add_argument('--skip-unsupported',action='store_true'); args=parser.parse_args()
 try:
  if args.output.exists(): raise ValueError('output directory must be new')
  result=inspect(args.input); skipped=[{'key':r['key'],'compression':r['magic']} for r in result['rows'] if 'name' not in r]
  if skipped and not args.skip_unsupported: raise ValueError('unsupported entries: '+json.dumps(skipped))
  source=args.input.read_bytes(); files=[]; prepared=[]
  for row in result['rows']:
   if 'name' not in row: continue
   if not row['layout_checks_pass']: raise ValueError('layout validation failed')
   start=row['data_offset']; decoded,_=decode_jdlz(source[start:start+row['packed_bytes']])
   pixels=decoded[:-156]; name=re.sub(r'[^A-Za-z0-9_-]','_',row['name'])+'_'+row['key']+'.dds'
   content=dds_header(row['width_candidate'],row['height_candidate'],row['format_tag'],len(pixels))+pixels
   prepared.append((name,content)); files.append({'file':name,'name':row['name'],'width':row['width_candidate'],'height':row['height_candidate'],'format':row['format_tag'],'payload_bytes':len(pixels)})
  args.output.mkdir(parents=True,exist_ok=False)
  for name,content in prepared:
   with (args.output/name).open('xb') as f: f.write(content)
  manifest={'source':result['input'],'source_sha256':result['sha256'],'exported':files,'skipped':skipped}
  (args.output/'manifest.json').write_text(json.dumps(manifest,indent=2)); print(json.dumps(manifest,indent=2))
 except (OSError,ValueError) as e: parser.exit(2,str(e)+'\n')
if __name__=='__main__': main()
