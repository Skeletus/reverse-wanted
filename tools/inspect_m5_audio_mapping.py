"""Read-only re-audit of installed attribute carriers and audio node references.

Writes only source identities/metadata to the requested repository report.
"""
import argparse
import ast
import hashlib
import json
from pathlib import Path
import struct


def word(data, offset):
    return struct.unpack_from('<I', data, offset)[0]


def load_hash():
    tree = ast.parse(Path(__file__).with_name('probe_bmw_assembly.py').read_text())
    ns = {'struct': struct}
    exec(compile(ast.Module(body=[n for n in tree.body if isinstance(n, ast.FunctionDef)
        and n.name == 'vlt_hash'], type_ignores=[]), 'original-vlt-hash', 'exec'), ns)
    return ns['vlt_hash']


def bin_hash(name):
    value = 0xffffffff
    for byte in name.encode('ascii'):
        value = (value*33+byte) & 0xffffffff
    return value


def carrier(path):
    data = path.read_bytes()
    a_start, v_start = word(data, 28), word(data, 32)
    a = data[a_start:a_start+word(data, 20)]
    v = data[v_start:v_start+word(data, 24)]
    relocs, chunks, cursor = {}, [], 0
    while cursor < len(v):
        total = word(v, cursor+4)
        if total < 8 or cursor+total > len(v):
            raise ValueError('Invalid VLT chunk bounds')
        tag = v[cursor:cursor+4]
        chunks.append(dict(tag=tag.decode('ascii'), offset_v=cursor, bytes=total))
        if tag == b'NrtP':
            section = None
            tail = cursor+8+((total-8)//12)*12
            if any(v[tail:cursor+total]):
                raise ValueError('Nonzero relocation trailing padding')
            for at in range(cursor+8, tail, 12):
                slot, flags, target = struct.unpack_from('<III', v, at)
                if flags & 65535 == 2:
                    section = flags >> 16
                elif flags & 65535 == 3:
                    relocs[section, slot] = (flags >> 16, target)
        cursor += total
    return data, a, v, relocs, dict(source=str(path), bytes=len(data),
        sha256=hashlib.sha256(data).hexdigest(), a_start=a_start, v_start=v_start,
        chunks=chunks)


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument('--game-root', type=Path,
        default=Path('D:/NFS MW/Need for Speed Most Wanted 2005'))
    parser.add_argument('--output', type=Path,
        default=Path('analysis/m5/vehicle-audio-mapping-carriers.json'))
    args = parser.parse_args()
    h = load_hash()
    names = ['bmwm3', 'bmwm3gtre46', 'bmwm3gtre46_1', 'bmwm3gtr', 'bmw_m3_e',
        'bmw_m3_a', 'bmw_m3_c', 'tvr_cerb', 'jag_xk_a_eng', 'jag_xk_a',
        'engineaudio', 'exhaust', 'exhaustaudio', 'turboaudio', 'pvehicle', 'default']
    files, vpaks, errors = 0, [], []
    for path in args.game_root.rglob('*'):
        if not path.is_file():
            continue
        files += 1
        try:
            with path.open('rb') as f:
                magic = f.read(8)
            if magic[:4] == b'VPAK':
                vpaks.append(path)
        except OSError as e:
            errors.append(dict(path=str(path), error=str(e)))
    reports = []
    for path in vpaks:
        with path.open('rb') as file:
            head = file.read(64)
        if word(head,4) != 1:
            raw = path.read_bytes()
            reports.append(dict(source=str(path),bytes=len(raw),version=f'{word(head,4):08x}',
                sha256=hashlib.sha256(raw).hexdigest(),header=head.hex(' '),
                unsupported_multi_container=True, pvehicle_records=[],engineaudio_records=[],named_hits=[],
                bounded_name_keys=[dict(name=name,vlt_key=f'{h(name):08x}',first_ascii=raw.find(name.encode('ascii')),
                    first_vlt_key=raw.find(struct.pack('<I',h(name))))for name in names],
                limitation='Multi-pack directory not parsed; complete raw candidate-key search does not identify virtual runtime overrides.'))
            continue
        data, a, v, reloc, report = carrier(path)
        hits = []
        for name in names:
            key = h(name)
            # Exact (node,class) entries with the original layout relocation are
            # separated from arbitrary key matches, parent links and field hashes.
            found, start = [], 0
            needle = struct.pack('<I', key)
            while True:
                p = v.find(needle, start)
                if p < 0:
                    break
                start = p+4
                found.append(dict(offset_v=p, offset_file=report['v_start']+p,
                    words=[f'{x:08x}' for x in struct.unpack_from('<8I', v, p)]
                        if p+32 <= len(v) else []))
            records = []
            for item in found:
                p = item['offset_v']
                target = reloc.get((0,p+28))
                if not target:
                    continue
                count, prefix = word(v,p+12), word(v,p+24)
                if count > 1024 or prefix > 1024 or p+32+prefix*4+count*12 > len(v):
                    continue
                fields = []
                for at in range(p+32+prefix*4,p+32+prefix*4+count*12,12):
                    link = reloc.get((0,at+4))
                    fields.append(dict(key=f'{word(v,at):08x}', raw=f'{word(v,at+4):08x}',
                        flags=f'{word(v,at+8):08x}', target=link,
                        preview_hex=(a if link[0] == 1 else v)[link[1]:link[1]+128].hex(' ')
                            if link else None))
                sec, pos = target
                section = a if sec == 1 else v
                strings = []
                for offset in range(pos,min(pos+256,len(section)-4),4):
                    link = reloc.get((sec,offset))
                    if not link:
                        continue
                    dest = a if link[0] == 1 else v
                    end = dest.find(b'\0',link[1],min(link[1]+256,len(dest)))
                    value = dest[link[1]:end] if end>=0 else b''
                    if value and all(32<=c<=126 for c in value):
                        strings.append(dict(offset=offset-pos,target=link,value=value.decode('ascii')))
                records.append(dict(offset_v=p, cls=f'{word(v,p+4):08x}',
                    parent=f'{word(v,p+8):08x}', fields=fields, layout_target=target,
                    layout_words=[f'{x:08x}' for x in struct.unpack_from('<'+str(min(64,(len(section)-pos)//4))+'I',section,pos)],
                    strings=strings))
            hits.append(dict(name=name,key=f'{key:08x}',all_key_hits=found,records=records))
        pvehicles, profiles = [], []
        def linked_string(section, slot):
            link = reloc.get((section, slot))
            if not link:
                return None
            buf = a if link[0] == 1 else v
            stop = buf.find(b'\0', link[1], min(len(buf), link[1]+256))
            if stop < 0:
                return None
            value = buf[link[1]:stop]
            return value.decode('ascii') if all(32 <= b <= 126 for b in value) else None
        for (section, slot), (target_section, layout) in reloc.items():
            p = slot-28
            if section != 0 or p < 0 or p+32 > len(v) or word(v,p+16) != 0:
                continue
            cls = word(v,p+4)
            if cls not in (0x4a97ec8f,0x50eab0e6):
                continue
            count, prefix = word(v,p+12), word(v,p+24)
            if count != word(v,p+20) or count > 256 or prefix > 256:
                continue
            fields = []
            for off in range(p+32+prefix*4,p+32+prefix*4+count*12,12):
                key, immediate, flags = struct.unpack_from('<III',v,off)
                link = reloc.get((0,off+4))
                item = dict(key=f'{key:08x}', flags=f'{flags:08x}', immediate=f'{immediate:08x}', target=link)
                if link and flags & 0xffff == 7 and flags & 0x20000:
                    buf = a if link[0] == 1 else v
                    at = link[1]
                    n,capacity,stride = struct.unpack_from('<HHI',buf,at)
                    item.update(count=n,capacity=capacity,stride=stride)
                    if n <= 64 and stride == 12:
                        item['refs'] = [dict(cls=f'{word(buf,at+8+i*12):08x}',node=f'{word(buf,at+12+i*12):08x}',
                            flags=f'{word(buf,at+16+i*12):08x}') for i in range(n)]
                fields.append(item)
            item = dict(node=f'{word(v,p):08x}', cls=f'{cls:08x}', parent=f'{word(v,p+8):08x}',
                offset_v=p, offset_file=report['v_start']+p, layout_target=[target_section,layout], fields=fields)
            if cls == 0x4a97ec8f:
                item.update(model_name=linked_string(target_section,layout+0x1c),
                    vehicle_name=linked_string(target_section,layout+0x24))
                pvehicles.append(item)
            else:
                item['strings'] = {f'{i:02x}':linked_string(target_section,layout+i) for i in [0xc,0x1c,0x2c,0x3c]}
                profiles.append(item)
        report.update(named_hits=hits,pvehicle_records=pvehicles,engineaudio_records=profiles)
        reports.append(report)
    embedded = []
    for path in (args.game_root/'GLOBAL').iterdir():
        if not path.is_file() or path.stat().st_size > 32*1024*1024:
            continue
        raw = path.read_bytes()
        found = {}
        for needle in [b'VPAK',b'NtaD',b'bmwm3gtre46_1',b'jag_xk_a_eng',b'exhaustaudio']:
            positions, start = [], 0
            while True:
                p = raw.find(needle,start)
                if p < 0:
                    break
                positions.append(p)
                start=p+1
            if positions:
                found[needle.decode('ascii')] = positions
        embedded.append(dict(source=str(path),bytes=len(raw),sha256=hashlib.sha256(raw).hexdigest(),hits=found))
    sound_metadata = []
    needles = {}
    for name in names:
        needles[name+':ascii'] = name.encode('ascii')
        needles[name+':utf16le'] = name.encode('utf-16le')
        needles[name+':vlt_le'] = struct.pack('<I',h(name))
        for text in {name,name.upper()}:
            needles[text+':bin_le'] = struct.pack('<I',bin_hash(text))
            needles[text+':bin_be'] = struct.pack('>I',bin_hash(text))
    for folder in ['ENGINE','PFDATA','FXEDIT','MIXMAPS','NISREVDATA','SHIFTING','TURBO','EVT_SYS','GLOBAL']:
        for path in sorted((args.game_root/'SOUND'/folder).rglob('*')):
            if not path.is_file():
                continue
            size = path.stat().st_size
            with path.open('rb') as f:
                # The 533MB music stream is unrelated PCM/encoded music; inspect
                # its carrier header only and preserve the negative-search bound.
                raw = f.read() if size <= 4*1024*1024 else f.read(4096)
            hits = {}
            for key, needle in needles.items():
                offsets, start = [], 0
                while True:
                    p = raw.find(needle,start)
                    if p < 0:
                        break
                    offsets.append(p)
                    start=p+1
                if offsets:
                    hits[key]=offsets
            sound_metadata.append(dict(source=str(path),bytes=size,scanned_bytes=len(raw),
                sha256=hashlib.sha256(raw).hexdigest(),hash_scope='whole file' if len(raw)==size else 'first4096bytesonly',
                header=raw[:32].hex(' '),hits=hits))
    output = dict(install=str(args.game_root.resolve()), search='First eight bytes of every regular installed file; no full unrelated file reads',
        file_count=files, read_errors=errors, vpak_count=len(vpaks), carriers=reports, bounded_global_embedded_scan=embedded,
        sound_metadata_scan=sound_metadata,
        caveat='Does not establish database runtime load order or dynamic overrides.')
    args.output.parent.mkdir(parents=True,exist_ok=True)
    args.output.write_text(json.dumps(output,indent=2),encoding='utf8')
    print(json.dumps(dict(files=files,vpaks=[str(p) for p in vpaks],errors=errors)))


if __name__ == '__main__':
    main()
