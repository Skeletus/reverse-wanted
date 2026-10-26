"""Selected original BMW sources: narrowband measurements, not timbre labels.

Rust helper exports actual selected GIN and CAR66 decoded f32 sources. Only the
newly native-bound CAR_TRANNY bank is decoded here with the already verified
SSE floating EA-XA model; no unrelated assets or alternate car sounds exported.
"""
import hashlib
import json
from pathlib import Path
import struct
import numpy as np
from inspect_m5_audio_assets import bank as inspect_bank

root=Path(__file__).resolve().parents[1]
game=Path('D:/NFS MW/Need for Speed Most Wanted 2005')
dest=root/'analysis/m5/vehicle-audio-whine-sources'
exe=(game/'speed.exe').read_bytes()
assert hashlib.sha256(exe).hexdigest()=='80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c'
coefs0=struct.unpack_from('<4f',exe,0x90cdb8-0x400000)
coefs1=struct.unpack_from('<4f',exe,0x90cdc8-0x400000)
residuals=struct.unpack_from('<256f',exe,0x90cdd8-0x400000)
assert coefs0==(0,.9375,1.796875,1.53125)
assert coefs1==(0,0,-.8125,-.859375)
path=game/'SOUND/ENGINE/CAR_TRANNY.abk'
meta=inspect_bank(path)
data=path.read_bytes()
for sample in meta['samples']:
    at=sample['sample_data_offset']
    pcm=[]
    h1=h2=np.float32(0)
    while len(pcm)<sample['samples']:
        info=data[at]
        if info==0xee:
            h1,h2=(np.float32(x)for x in struct.unpack_from('>2h',data,at+1))
            pcm.extend(struct.unpack_from('>28h',data,at+5))
            at+=61
        else:
            pred,shift=info>>4,info&15
            assert pred<4
            for value in data[at+1:at+15]:
                for nibble in (value>>4,value&15):
                    value=np.float32(np.float32(np.float32(h1*coefs0[pred])+residuals[shift*16+nibble])
                                     +np.float32(h2*coefs1[pred]))
                    h2,h1=h1,value
                    pcm.append(value)
            at+=15
    normalized=(np.asarray(pcm[:sample['samples']],dtype=np.float32)/np.float32(32768)).astype('<f4')
    normalized.tofile(dest/f'car-tranny-{sample["index"]}-{sample["sample_rate"]}.f32')

rows=[]
for path in sorted(dest.glob('*.f32')):
    rate=int(path.stem.rsplit('-',1)[1])
    source=np.fromfile(path,dtype='<f4').astype(np.float64)
    assert np.isfinite(source).all()
    x=source-np.mean(source)
    window=np.hanning(len(x))
    psd=np.abs(np.fft.rfft(x*window))**2
    hz=np.fft.rfftfreq(len(x),1/rate)
    candidates=np.flatnonzero((psd[1:-1]>psd[:-2])&(psd[1:-1]>=psd[2:]))+1
    candidates=candidates[hz[candidates]>=80]
    peaks=[]
    for i in candidates[np.argsort(psd[candidates])[::-1]]:
        if any(abs(float(hz[i])-p['hz'])<15 for p in peaks):
            continue
        neighborhood=psd[max(1,i-12):min(len(psd),i+13)]
        peaks.append(dict(hz=float(hz[i]),local_peak_above_median_db=float(10*np.log10(psd[i]/max(1e-30,np.median(neighborhood)))),
                          narrow_bin_fraction=float(np.sum(psd[max(1,i-2):i+3])/np.sum(psd[hz>=20]))))
        if len(peaks)==20:
            break
    bands={f'{low}-{high}Hz':float(np.sum(psd[(hz>=low)&(hz<high)])/np.sum(psd[hz>=20]))
           for low,high in [(20,250),(250,1000),(1000,4000),(4000,10000),(10000,rate/2+1)]}
    # Fixed2048-sample windows: observations of ramp source, not synthesizedRPM.
    n=2048
    frames=[]
    for start in range(0,len(x)-n+1,n//2):
        p=np.abs(np.fft.rfft(x[start:start+n]*np.hanning(n)))**2
        f=np.fft.rfftfreq(n,1/rate)
        k=np.flatnonzero((f>=400)&(f<=7000))
        i=int(k[np.argmax(p[k])])
        frames.append(dict(time_seconds=(start+n/2)/rate,dominant_400_7000_hz=float(f[i]),
                           bin_fraction=float(p[i]/max(1e-30,np.sum(p[k])))))
    rows.append(dict(name=path.stem,sample_rate=rate,samples=len(source),
                     decoded_f32_sha256=hashlib.sha256(path.read_bytes()).hexdigest(),
                     rms=float(np.sqrt(np.mean(source*source))),peak=float(np.max(np.abs(source))),
                     whole_source_band_energy_fractions=bands,dominant_peaks=peaks,short_time_dominant=frames))
out=dict(source_exe_sha256=hashlib.sha256(exe).hexdigest(),tranny_bank=meta,
         method='Fullsource Hann-window FFT and2048sample/50%overlap dominant400..7000Hz; source playback pitch/gain is not applied.',
         limitations='A source narrowband component is not proof of audible runtimeactivation. GIN sweeps require nativegrainselection andtransposition; harmonicorder andindependentwhine identity are not inferred.',
         sources=rows)
(root/'analysis/m5/vehicle-audio-whine-source-spectrum.json').write_text(json.dumps(out,indent=2)+'\n')
for row in rows:
    print(row['name'], 'rms',round(row['rms'],4),'toppeaks',[(round(p['hz'],1),round(p['narrow_bin_fraction']*100,2))for p in row['dominant_peaks'][:5]])
