"""Compare retained integer bank decoding with source-backed SDK SSE EA-XA.

Read only the configured CAR66 bank and SHA-bound speed.exe tables. No fitted
DSP, runtime sample substitution, original code execution or physics change.
"""
import hashlib
import json
from pathlib import Path
import struct

import numpy as np
from inspect_m5_audio_assets import bank as inspect_bank

ROOT = Path(__file__).resolve().parents[1]
GAME = Path('D:/NFS MW/Need for Speed Most Wanted 2005')
exe = (GAME/'speed.exe').read_bytes()
sha = hashlib.sha256(exe).hexdigest()
assert sha == '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c'
path = GAME/'SOUND/ENGINE/CAR_66_ENG_MB_EE.abk'
data = path.read_bytes()
meta = inspect_bank(path)
coefs0 = struct.unpack_from('<4f', exe, 0x90cdb8-0x400000)
coefs1 = struct.unpack_from('<4f', exe, 0x90cdc8-0x400000)
residuals = struct.unpack_from('<256f', exe, 0x90cdd8-0x400000)
assert coefs0 == (0, .9375, 1.796875, 1.53125)
assert coefs1 == (0, 0, -.8125, -.859375)
rows = []
for sample in meta['samples']:
    at = sample['sample_data_offset']
    floating, integer = [], []
    hf1 = hf2 = np.float32(0)
    hi1 = hi2 = 0
    frames = pcm_frames = 0
    while len(integer) < sample['samples']:
        frames += 1
        info = data[at]
        if info == 0xee:
            pcm_frames += 1
            hi1, hi2 = struct.unpack_from('>2h', data, at+1)
            hf1, hf2 = np.float32(hi1), np.float32(hi2)
            values = struct.unpack_from('>28h', data, at+5)
            floating.extend(values)
            integer.extend(values)
            at += 61
        else:
            pred, shift = info >> 4, info & 15
            assert pred < 4
            for value in data[at+1:at+15]:
                for nibble in (value >> 4, value & 15):
                    residual = residuals[shift*16+nibble]
                    # MULSS/ADDSS sequence828d60..828db8: round every operation.
                    result = np.float32(np.float32(np.float32(hf1*coefs0[pred])+residual)
                                        + np.float32(hf2*coefs1[pred]))
                    hf2, hf1 = hf1, result
                    signed = nibble if nibble < 8 else nibble-16
                    ri = (signed << 20) >> shift
                    old = max(-32768, min(32767, (ri + int(coefs0[pred]*256)*hi1
                                                  + int(coefs1[pred]*256)*hi2) >> 8))
                    hi2, hi1 = hi1, old
                    floating.append(float(result))
                    integer.append(old)
            at += 15
    f = np.asarray(floating[:sample['samples']], dtype=np.float32)
    i = np.asarray(integer[:sample['samples']], dtype=np.float32)
    difference = f.astype(np.float64)-i.astype(np.float64)
    normalized = (f / np.float32(32768)).astype('<f4')
    fnv = 0xcbf29ce484222325
    for byte in normalized.tobytes():
        fnv = ((fnv ^ byte) * 0x100000001b3) & 0xffffffffffffffff
    rows.append(dict(index=sample['index'], samples=len(i), frames=frames,
                     pcm_frames=pcm_frames, unequal_samples=int(np.count_nonzero(difference)),
                     max_abs_difference_pcm_units=float(np.max(np.abs(difference))),
                     rms_difference_pcm_units=float(np.sqrt(np.mean(difference**2))),
                     native_peak_pcm_units=float(np.max(np.abs(f))),
                     old_peak_pcm_units=float(np.max(np.abs(i))),
                     normalized_pcm_fnv64=f'{fnv:016x}',
                     float_pcm_sha256=hashlib.sha256(f.tobytes()).hexdigest()))
out = dict(source_executable_sha256=sha, bank_path=str(path), bank_sha256=hashlib.sha256(data).hexdigest(),
           method='Offline SSE scalar operation model from828ce9; no original instructions executed.',
           coefficients0=coefs0, coefficients1=coefs1, residual_table=residuals, samples=rows,
           limitation='Decoder correctness does not establish a match to the unmatched reference MP3.')
(ROOT/'analysis/m5/vehicle-audio-mp3-decoder-probe.json').write_text(json.dumps(out, indent=2)+'\n', encoding='utf-8')
print(json.dumps(rows, indent=2))
