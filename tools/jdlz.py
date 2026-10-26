"""Read-only JDLZ inspection or decode to an explicit new output file.
Algorithm empirically validated against three installed compressed/plain pairs.
"""
from pathlib import Path
import argparse, struct, hashlib, json

def decode_jdlz(src, max_output=64*1024*1024):
    if len(src)<16 or src[:4]!=b'JDLZ' or src[4:8]!=bytes([2,16,0,0]):
        raise ValueError('unsupported or truncated JDLZ header')
    expected, compressed=struct.unpack_from('<II',src,8)
    if expected>max_output or compressed>len(src) or compressed<16:
        raise ValueError('invalid sizes or output cap exceeded')
    pos=16; dest=bytearray(); flags1=flags2=1
    def byte():
        nonlocal pos
        if pos>=compressed: raise ValueError('truncated stream')
        value=src[pos]; pos+=1; return value
    while len(dest)<expected:
        if flags1==1: flags1=byte()|0x100
        if flags2==1: flags2=byte()|0x100
        if flags1&1:
            a=byte(); b=byte()
            if flags2&1: length=((a&0xf0)<<4)+b+3; distance=(a&0xf)+1
            else: length=(a&0x1f)+3; distance=((a&0xe0)<<3)+b+17
            flags2>>=1
            if distance>len(dest) or len(dest)+length>expected:
                raise ValueError('invalid back reference')
            for _ in range(length): dest.append(dest[-distance])
        else: dest.append(byte())
        flags1>>=1
    return bytes(dest),pos

def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('input',type=Path)
    parser.add_argument('--output',type=Path,help='explicit NEW file; existing files are never overwritten')
    parser.add_argument('--compare',type=Path,help='read-only byte comparison with known cleartext')
    parser.add_argument('--max-output',type=int,default=64*1024*1024,help='maximum decoded bytes')
    args=parser.parse_args()
    try:
        if args.max_output<0: raise ValueError('max-output must be nonnegative')
        if args.output and args.output.exists(): raise ValueError('output already exists')
        data=args.input.read_bytes(); decoded,consumed=decode_jdlz(data,args.max_output)
        result={'input':str(args.input.resolve()),'decoded_bytes':len(decoded),'consumed_bytes':consumed,
                'input_bytes':len(data),'decoded_sha256':hashlib.sha256(decoded).hexdigest()}
        if args.compare: result['equal']=decoded==args.compare.read_bytes()
        if args.output:
            with args.output.open('xb') as handle: handle.write(decoded)
            result['output']=str(args.output.resolve())
        print(json.dumps(result,indent=2))
        if result.get('equal') is False: return 1
        return 0
    except (OSError,ValueError) as error:
        parser.exit(2,f'error: {error}\n')
if __name__=='__main__': raise SystemExit(main())
