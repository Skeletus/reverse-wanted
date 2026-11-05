"""Bounded cone effect dependency and environmental ABK metadata probe; no playback."""
import argparse
import hashlib
import json
import struct
from pathlib import Path
from inspect_m5_audio_mapping import carrier, load_hash, word
from inspect_m5_audio_assets import bank


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--game-root', type=Path, default=Path('D:/NFS MW/Need for Speed Most Wanted 2005'))
    parser.add_argument('--output', type=Path, default=Path('analysis/m6.3/attributes/effect-dependencies.json'))
    args = parser.parse_args()
    _, a, v, rel, identity = carrier(args.game_root/'GLOBAL/attributes.bin')
    h = load_hash()
    exe = (args.game_root/'speed.exe').read_bytes()
    literal_offset = 0x8ab3a0 - 0x400000
    if exe[literal_offset:literal_offset+8] != b'Effects\0':
        raise ValueError('native Effects literal changed')

    def record(cls, key):
        needle = struct.pack('<II', key, cls)
        p = v.find(needle)
        if p < 0 or v.find(needle, p+1) >= 0:
            raise ValueError('missing/ambiguous effect record')
        count, prefix = word(v,p+12), word(v,p+24)
        if count != word(v,p+20) or word(v,p+16) != 0 or count > 256 or prefix > 256:
            raise ValueError('invalid effect record')
        row = {'class': f'{cls:08x}', 'node': f'{key:08x}', 'parent': f'{word(v,p+8):08x}',
               'record_file': identity['v_start']+p, 'record_v': p, 'fields': []}
        layout = rel.get((0,p+28))
        if layout:
            sec, at = layout
            buf = [v,a][sec]
            # Effects schema has a16-byte dense layout. Other layouts omitted.
            if cls == h('Effects'):
                row['layout'] = {'section': sec, 'offset': at, 'raw16': buf[at:at+16].hex(' '),
                                 'reference_class': f'{word(buf,at):08x}',
                                 'reference_node': f'{word(buf,at+4):08x}'}
        for q in range(p+32+4*prefix,p+32+4*prefix+12*count,12):
            fkey, value, flags = struct.unpack_from('<III',v,q)
            field = {'key': f'{fkey:08x}', 'raw_value': f'{value:08x}', 'flags': f'{flags:08x}'}
            target = rel.get((0,q+4))
            if target:
                sec, at = target; buf = [v,a][sec]
                field['target'] = {'section': sec, 'offset': at}
                if flags & 0x20000:
                    n, cap, stride = struct.unpack_from('<HHI',buf,at)
                    if n > cap or n > 1024 or stride > 1024 or at+8+n*stride > len(buf):
                        raise ValueError('bad effect field array')
                    field['array'] = {'count': n, 'stride': stride,
                        'raw': buf[at+8:at+8+n*stride].hex(' ')}
                    if stride == 4:
                        field['array']['u32'] = list(struct.unpack_from('<'+'I'*n,buf,at+8))
                elif fkey == 0xfcc8e754:
                    field['raw8'] = buf[at:at+8].hex(' ')
                    field['i16'] = list(struct.unpack_from('<4h',buf,at))
            row['fields'].append(field)
        return row

    roots, records = [], {}
    for name in ['cone_hit_car','cone_hit_world','smackable_break']:
        cls, key = h('Effects'), h(name)
        first = record(cls,key)
        roots.append({'name':name,'class':f'{cls:08x}','node':f'{key:08x}'})
        queue = [(cls,key)]
        if 'layout' in first:
            queue.append((int(first['layout']['reference_class'],16),int(first['layout']['reference_node'],16)))
        while queue:
            cls,key = queue.pop()
            if not cls or not key or (cls,key) in records:
                continue
            row = record(cls,key); records[cls,key] = row
            if int(row['parent'],16):queue.append((cls,int(row['parent'],16)))
    banks = []
    for path in sorted((args.game_root/'SOUND/IG_GLOBAL').glob('*.abk')):
        banks.append(bank(path))
    out = {'source':identity,
           'native_class_name': {'source':str(args.game_root/'speed.exe'),
               'sha256':hashlib.sha256(exe).hexdigest(), 'file_offset':literal_offset,
               'va':'008ab3a0','literal':'Effects','vlt_hash':f'{h("Effects"):08x}'},
           'effect_roots':roots, 'records':list(records.values()),
           'environmental_banks':banks,
           'limitations':['Effects is the verified class name; a sound-like event name alone does not prove audio behavior.',
              'Numeric arrays from FBFFB107 are not ABK sample indices without the native registry join.',
              'ABK census uses existing M5 metadata decoder; no controller graphs are executed and no PCM is exported.',
              'Global effect/audio registry ownership, ID-to-bank/sample mapping and original playback remain unverified.']}
    args.output.parent.mkdir(parents=True,exist_ok=True)
    args.output.write_text(json.dumps(out,indent=2)+'\n',encoding='utf-8')
    print(json.dumps({'effect_records':len(records),'banks':len(banks),'output':str(args.output)}))


if __name__ == '__main__':
    main()
