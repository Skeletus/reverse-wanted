"""Read PE metadata/imports/ASCII strings without loading or executing an image."""
import argparse
import hashlib
import json
import re
import struct
from pathlib import Path


def inspect(path):
    data = path.read_bytes()
    def u16(p): return struct.unpack_from('<H', data, p)[0]
    def u32(p): return struct.unpack_from('<I', data, p)[0]
    def cstr(p):
        end = data.find(b'\0', p)
        return data[p:end if end >= 0 else len(data)].decode('ascii', 'replace')
    if data[:2] != b'MZ': raise ValueError('not MZ')
    pe = u32(0x3c)
    if data[pe:pe+4] != b'PE\0\0': raise ValueError('not PE')
    coff = pe+4
    opt = coff+20
    if u16(opt) != 0x10b: raise ValueError('this reader expects PE32')
    image_base = u32(opt+28)
    sections = []
    for i in range(u16(coff+2)):
        p = opt+u16(coff+16)+40*i
        sections.append(dict(name=data[p:p+8].rstrip(b'\0').decode('ascii', 'replace'),
            virtual_size=u32(p+8), rva=u32(p+12), raw_size=u32(p+16),
            raw_offset=u32(p+20), characteristics=hex(u32(p+36))))
    def offset(rva):
        for s in sections:
            if s['rva'] <= rva < s['rva']+s['raw_size']:
                return s['raw_offset']+rva-s['rva']
        if rva < u32(opt+60): return rva
        raise ValueError(f'RVA {rva:x} has no file-backed mapping')
    def va_for_offset(p):
        for s in sections:
            if s['raw_offset'] <= p < s['raw_offset']+s['raw_size']:
                return hex(image_base+s['rva']+p-s['raw_offset'])
        return None
    imports = []
    import_rva, import_size = struct.unpack_from('<II', data, opt+104)
    if import_rva:
        p = offset(import_rva)
        for _ in range(4096):
            original, timestamp, chain, name, thunk = struct.unpack_from('<IIIII', data, p)
            if not any((original,timestamp,chain,name,thunk)): break
            functions = []
            q = offset(original or thunk)
            for n in range(65536):
                value = u32(q+4*n)
                if not value: break
                functions.append(dict(name=f'ordinal:{value & 0xffff}' if value & 0x80000000 else cstr(offset(value)+2),
                    iat_va=hex(image_base+thunk+4*n)))
            imports.append(dict(dll=cstr(offset(name)), functions=functions))
            p += 20
    debug = []
    debug_rva, debug_size = struct.unpack_from('<II', data, opt+96+6*8)
    if debug_rva:
        debug_offset = offset(debug_rva)
        for i in range(debug_size//28):
            p = debug_offset+i*28
            kind, size, address, raw = struct.unpack_from('<IIII', data, p+12)
            row = dict(type=kind, size=size, rva=hex(address), file_offset=raw)
            if kind == 2 and data[raw:raw+4] == b'RSDS' and size >= 24:
                import uuid
                row.update(format='RSDS', guid=str(uuid.UUID(bytes_le=data[raw+4:raw+20])),
                           age=u32(raw+20), pdb_path=cstr(raw+24))
            debug.append(row)
    resources = []
    resource_rva, resource_size = struct.unpack_from('<II', data, opt+96+2*8)
    if resource_rva:
        resource_base = offset(resource_rva)
        def walk_resources(relative, labels, ancestors):
            if relative in ancestors or len(labels)>4:
                raise ValueError('invalid resource directory recursion')
            p = resource_base+relative
            count = u16(p+12)+u16(p+14)
            for i in range(count):
                key, child = struct.unpack_from('<II', data, p+16+8*i)
                if key & 0x80000000:
                    q=resource_base+(key & 0x7fffffff)
                    name=data[q+2:q+2+2*u16(q)].decode('utf-16le')
                else: name=key
                route=labels+[name]
                if child & 0x80000000:
                    walk_resources(child & 0x7fffffff, route, ancestors|{relative})
                else:
                    rva,size,codepage,reserved=struct.unpack_from('<IIII',data,resource_base+child)
                    resources.append(dict(path=route,rva=hex(rva),file_offset=offset(rva),size=size,codepage=codepage))
        walk_resources(0, [], set())
    strings = [dict(file_offset=m.start(), va=va_for_offset(m.start()), text=m.group().decode('ascii'))
               for m in re.finditer(rb'[\x20-\x7e]{5,}', data)]
    return dict(path=str(path), size=len(data), sha256=hashlib.sha256(data).hexdigest(),
        machine=hex(u16(coff)), coff_timestamp_raw=u32(coff+4), image_base=hex(image_base),
        entry_point=hex(image_base+u32(opt+16)), subsystem=u16(opt+68),
        characteristics=hex(u16(coff+18)), sections=sections, imports=imports, debug=debug, resources=resources,
        ascii_strings=strings, limitations=['Static PE32 imports and printable ASCII only; no execution, delay-import parsing, RTTI recovery, or version certification.'])


if __name__ == '__main__':
    parser=argparse.ArgumentParser()
    parser.add_argument('input', type=Path)
    parser.add_argument('output', type=Path)
    args=parser.parse_args()
    result=inspect(args.input)
    args.output.parent.mkdir(parents=True, exist_ok=True)
    args.output.write_text(json.dumps(result, indent=2), encoding='utf-8')
    print(json.dumps({k:v for k,v in result.items() if k not in ('ascii_strings','imports','resources')}, indent=2))
    print(json.dumps({'imports': {x['dll']:len(x['functions']) for x in result['imports']}, 'ascii_strings':len(result['ascii_strings'])}))
    print(json.dumps({'resources':result['resources']}))
