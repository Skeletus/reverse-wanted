"""Decode entire supplied MP3 and compare whole-mix descriptors with Rust audio.

No original RPM/gear/throttle labels or harmonic order are inferred. The MP3 is
never installed as a runtime asset. Uses the already installed Windows decoder.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import wave

import numpy as np
from measure_m5_audio_video import C, Guid, com, check


def decode(source):
    print("Opening supplied recording with Media Foundation", flush=True)
    ole = C.OleDLL("ole32")
    ole.CoInitializeEx(None, 0)
    mf = C.WinDLL("mfplat")
    rw = C.WinDLL("mfreadwrite")
    check(mf.MFStartup(0x20070, 0), "MFStartup")
    reader, media, actual = C.c_void_p(), C.c_void_p(), C.c_void_p()
    rw.MFCreateSourceReaderFromURL.argtypes = [C.c_wchar_p, C.c_void_p, C.POINTER(C.c_void_p)]
    check(rw.MFCreateSourceReaderFromURL(str(source.resolve()), None, C.byref(reader)), "open source")
    print("Source reader opened", flush=True)
    check(com(reader, 4, C.c_long, [C.c_uint, C.c_int], 0xfffffffe, 0), "disable streams")
    check(com(reader, 4, C.c_long, [C.c_uint, C.c_int], 0xfffffffd, 1), "enable audio")
    check(mf.MFCreateMediaType(C.byref(media)), "create media type")
    major = Guid("48eba18e-f8c9-4687-bf11-0a74c9f96a8f")
    subtype = Guid("f7e34c9a-42e8-4714-b74b-cb29d72c35e5")
    audio = Guid("73647561-0000-0010-8000-00aa00389b71")
    pcm = Guid("00000001-0000-0010-8000-00aa00389b71")
    for key, value in [(major, audio), (subtype, pcm)]:
        check(com(media, 24, C.c_long, [C.POINTER(Guid), C.POINTER(Guid)], C.byref(key), C.byref(value)), "set GUID")
    check(com(reader, 7, C.c_long, [C.c_uint, C.c_void_p, C.c_void_p], 0xfffffffd, None, media), "select PCM")
    print("PCM audio selected", flush=True)
    check(com(reader, 6, C.c_long, [C.c_uint, C.POINTER(C.c_void_p)], 0xfffffffd, C.byref(actual)), "current type")
    metadata = {}
    for name, key in [("channels", "37e48bf5-645e-4c5b-89de-ada9e29b696a"), ("sample_rate", "5faeeae7-0290-4c31-9e8a-c534f68d9dba"), ("bits_per_sample", "f2deb57f-40fa-4764-aa33-ed4f2d1ff669")]:
        result = C.c_uint()
        check(com(actual, 7, C.c_long, [C.POINTER(Guid), C.POINTER(C.c_uint)], C.byref(Guid(key)), C.byref(result)), name)
        metadata[name] = result.value
    pieces, timestamps = [], []
    try:
        while True:
            stream, flags, timestamp, sample = C.c_uint(), C.c_uint(), C.c_longlong(), C.c_void_p()
            check(com(reader, 9, C.c_long, [C.c_uint, C.c_uint, C.POINTER(C.c_uint), C.POINTER(C.c_uint), C.POINTER(C.c_longlong), C.POINTER(C.c_void_p)], 0xfffffffd, 0, C.byref(stream), C.byref(flags), C.byref(timestamp), C.byref(sample)), "read sample")
            if sample.value:
                buffer = C.c_void_p()
                check(com(sample, 41, C.c_long, [C.POINTER(C.c_void_p)], C.byref(buffer)), "contiguous buffer")
                data, capacity, length = C.c_void_p(), C.c_uint(), C.c_uint()
                check(com(buffer, 3, C.c_long, [C.POINTER(C.c_void_p), C.POINTER(C.c_uint), C.POINTER(C.c_uint)], C.byref(data), C.byref(capacity), C.byref(length)), "lock")
                pieces.append(C.string_at(data, length.value))
                timestamps.append(timestamp.value)
                if len(pieces) % 1000 == 0:
                    print(f"Decoded through {timestamp.value/1e7:.2f}s", flush=True)
                com(buffer, 4, C.c_long, [])
                com(buffer, 2, C.c_uint, [])
                com(sample, 2, C.c_uint, [])
            if flags.value & 2:
                break
    finally:
        for obj in (actual, media, reader):
            com(obj, 2, C.c_uint, [])
        mf.MFShutdown()
        ole.CoUninitialize()
    frame_size = metadata["channels"] * metadata["bits_per_sample"] // 8
    expected_frames = 0
    max_timestamp_error = 0
    for stamp, piece in zip(timestamps, pieces):
        max_timestamp_error = max(max_timestamp_error, abs(stamp-round(expected_frames*1e7/metadata["sample_rate"])))
        expected_frames += len(piece)//frame_size
    # MP3 source timestamps can include encoder/packet offsets. Preserve every
    # decoded PCM sample without inserting/dropping samples; record exact audit.
    metadata["buffer_timestamps_100ns"] = timestamps
    metadata["buffer_pcm_frames"] = [len(piece)//frame_size for piece in pieces]
    metadata["timestamp_note"] = "Decoded PCM concatenated unchanged; timestamp deviation retained, no inferred gap repair or encoder-delay removal"
    metadata.update(decoder="Windows Media Foundation installed audio decoder", first_sample_100ns=timestamps[0], last_sample_100ns=timestamps[-1], packets=len(pieces), max_pcm_timestamp_error_100ns=max_timestamp_error)
    if metadata["bits_per_sample"] != 16:
        raise ValueError(f"Expected PCM16, received {metadata}")
    return np.frombuffer(b"".join(pieces), dtype="<i2").reshape(-1, metadata["channels"]), metadata


def mpeg_header(data):
    start=0
    tag=None
    if data[:3]==b"ID3":
        size=0
        for b in data[6:10]:size=(size<<7)|(b&127)
        start=10+size+(10 if data[5]&16 else 0)
        tag=dict(version=list(data[3:5]),flags=data[5],payload_bytes=size)
    for offset in range(start,min(len(data)-4,start+65536)):
        h=int.from_bytes(data[offset:offset+4],"big")
        version=(h>>19)&3;layer=(h>>17)&3;bitrate=(h>>12)&15;rate=(h>>10)&3
        if h>>21!=2047 or version==1 or layer!=1 or bitrate in [0,15] or rate==3:continue
        rates=[44100,48000,32000]
        sr=rates[rate]//({3:1,2:2,0:4}[version])
        br=([0,32,40,48,56,64,80,96,112,128,160,192,224,256,320] if version==3 else [0,8,16,24,32,40,48,56,64,80,96,112,128,144,160])[bitrate]
        return dict(id3=tag,first_frame_offset=offset,version={3:"MPEG1",2:"MPEG2",0:"MPEG2.5"}[version],layer="III",first_frame_bitrate_kbps=br,sample_rate=sr,channel_mode=(h>>6)&3,warning="First frame only: not an assertion of constant bitrate, source mixer configuration or game encoding")
    raise ValueError("No bounded MPEG layerIII header found")


def loadwav(path):
    with wave.open(str(path),"rb")as w:
        rate=w.getframerate();channels=w.getnchannels()
        if w.getsampwidth()!=2:raise ValueError("Expected PCM16")
        return np.frombuffer(w.readframes(w.getnframes()),dtype="<i2").reshape(-1,channels).astype(float)/32768,rate


def psd(pcm,rate):
    mono=pcm.mean(axis=1);n=4096;hop=1024;win=np.hanning(n)
    starts=np.arange(0,len(mono)-n+1,hop)
    power=np.stack([np.abs(np.fft.rfft(mono[s:s+n]*win))**2/(rate*np.sum(win*win))for s in starts],axis=1)
    power[1:-1]*=2
    return (starts+n/2)/rate,np.fft.rfftfreq(n,1/rate),power


def descriptors(pcm,rate):
    _,f,p=psd(pcm,rate);avg=p.mean(axis=1);df=f[1]-f[0]
    bands={f"{lo}-{hi}":float(avg[(f>=lo)&(f<hi)].sum()*df)for lo,hi in [(20,250),(250,1000),(1000,4000),(4000,10000),(10000,min(20000,rate/2))]}
    peaks=np.where((avg[1:-1]>avg[:-2])&(avg[1:-1]>=avg[2:]))[0]+1
    peaks=sorted([i for i in peaks if 40<=f[i]<=10000],key=lambda i:avg[i],reverse=True)[:10]
    total=sum(bands.values())
    return dict(seconds=len(pcm)/rate,sample_rate=rate,channels=pcm.shape[1],rms_dbfs=float(20*np.log10(max(np.sqrt(np.mean(pcm*pcm)),1e-12))),peak=float(np.abs(pcm).max()),full_scale_pcm_samples=int(np.count_nonzero(np.abs(pcm)>=32767/32768)),band_power_fs2=bands,band_fraction={k:(v/total if total>0 else 0)for k,v in bands.items()},strong_mix_peaks_hz=[float(f[i])for i in peaks],warning="Mix local spectral maxima, not inferred fundamental/RPM/gear/whine identity")


def main():
    ap=argparse.ArgumentParser(__doc__);ap.add_argument("source",type=Path);ap.add_argument("rust",type=Path);ap.add_argument("output",type=Path);args=ap.parse_args()
    data=args.source.read_bytes();digest=hashlib.sha256(data).hexdigest()
    if digest!="7278afe8044c7441cdcc0cef4ea37340702826d9a5f17d5b903692233042a991":
        raise ValueError("This reference annotation applies only to the supplied MP3")
    args.output.mkdir(parents=True,exist_ok=True)
    raw,meta=decode(args.source)
    out=args.output/"reference-full.wav"
    with wave.open(str(out),"wb")as w:
        w.setnchannels(meta["channels"]);w.setsampwidth(2);w.setframerate(meta["sample_rate"]);w.writeframes(raw.tobytes())
    pcm=raw.astype(float)/32768;rate=meta["sample_rate"]
    meta.update(source=str(args.source.resolve()),source_bytes=len(data),source_sha256=digest,mpeg=mpeg_header(data),pcm_file=str(out.resolve()),pcm_sha256=hashlib.sha256(out.read_bytes()).hexdigest(),sample_frames=len(pcm),duration_seconds=len(pcm)/rate,listening_status="Entire file decoded and measured. No audio-listening tool available; no subjective full listening verdict claimed.")
    (args.output/"metadata.json").write_text(json.dumps(meta,indent=2)+"\n")
    print(json.dumps(meta,indent=2),flush=True)
    overall=descriptors(pcm,rate);windows=[]
    for start in np.arange(0,len(pcm)/rate,5):
        end=min(start+5,len(pcm)/rate)
        if end-start<.1:continue
        segment=pcm[round(start*rate):round(end*rate)]
        path=args.output/f"reference-{start:06.2f}-{end:06.2f}.wav"
        with wave.open(str(path),"wb")as w:
            w.setnchannels(meta["channels"]);w.setsampwidth(2);w.setframerate(rate);w.writeframes(raw[round(start*rate):round(end*rate)].tobytes())
        windows.append(dict(start=float(start),end=float(end),file=path.name,**descriptors(segment,rate)))
    rust={}
    for path in sorted(args.rust.glob("*.wav")):
        r,rr=loadwav(path);rust[path.stem]=descriptors(r,rr)
    if len(rust)!=11:raise ValueError("Requires complete11 Rust cases")
    # Log100ms whole-mix descriptors without assigning driving events.
    rows=[]
    for s in range(0,len(pcm)-round(rate*.1)+1,round(rate*.1)):
        d=descriptors(pcm[s:s+round(rate*.1)],rate)
        rows.append([s/rate,d["rms_dbfs"],d["peak"],*d["band_fraction"].values()])
    with(args.output/"features-100ms.csv").open("w",newline="")as f:
        w=csv.writer(f);w.writerow(["seconds","rms_dbfs","peak","fraction20_250","fraction250_1000","fraction1000_4000","fraction4000_10000","fraction10000_20000"]);w.writerows(rows)
    report=dict(metadata=meta,reference=overall,windows=windows,rust=rust,limits=["MP3 is lossy and may have encoder delay, filtering, normalization, edits and background audio; provenance, vehicle configuration and source gain not independently verified.","No HUD/RPM/gear/throttle/contact telemetry accompanies MP3. No timestamp is labelled idle, shift, limiter or downshift from spectral shape alone.","Native rate retained; FFT4096/hop1024 PSD normalized by actual sample rate; different source sample rates imply slightly different frequency-bin spacing.","No waveform normalization, time warping, runtime asset use or physical changes.","Selection/decoding/RPM/blend/mixing/shift-condition diagnosis requires independent native and asset evidence."])
    for window in windows:
        ranked=sorted(rust,key=lambda k:sum((window["band_fraction"][b]-rust[k]["band_fraction"][b])**2 for b in window["band_fraction"]))
        window["nearest_broadband_shapes"]=ranked[:3]
        window["nearest_shape_limit"]="Five relative-power bands only; not matched RPM/load/gear, not a sound-identity/parity score, no waveform normalization."
    (args.output/"analysis.json").write_text(json.dumps(report,indent=2)+"\n")
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    buckets=np.array_split(pcm,2000)
    times=np.linspace(0,len(pcm)/rate,len(buckets))
    fig,ax=plt.subplots(2,1,figsize=(17,5),sharex=True)
    for channel in range(pcm.shape[1]):
        ax[channel].fill_between(times,[x[:,channel].min()for x in buckets],[x[:,channel].max()for x in buckets],linewidth=.3)
        ax[channel].set(ylabel=f"Channel{channel+1} PCM",ylim=(-1,1))
    ax[-1].set_xlabel("Decoded MP3 seconds")
    fig.suptitle("Entire MP3 min/max waveform envelope — all PCM retained, no amplitude normalization")
    fig.tight_layout();fig.savefig(args.output/"waveform.png",dpi=140);plt.close(fig)
    t,f,p=psd(pcm,rate)
    fig,ax=plt.subplots(3,1,figsize=(17,11),sharex=True,gridspec_kw={"height_ratios":[1,3,1]})
    trace=np.asarray(rows);ax[0].plot(trace[:,0],trace[:,1]);ax[0].set(ylabel="Mix RMS dBFS",ylim=(-80,0))
    mesh=ax[1].pcolormesh(t,f,10*np.log10(p+1e-15),vmin=-100,vmax=-35,shading="auto",cmap="viridis");ax[1].set(ylabel="Mix Hz",ylim=(0,10000))
    for i,label in enumerate(["20–250","250–1000","1–4k","4–10k","10–20k"]):ax[2].plot(trace[:,0],trace[:,i+3],label=label)
    ax[2].set(ylabel="Relative band power",xlabel="MP3 decoded seconds",ylim=(0,1));ax[2].legend(ncol=5)
    fig.suptitle("Entire supplied MP3 — unchanged amplitude; signal measurements, no inferred RPM/gear events")
    fig.subplots_adjust(left=.07,right=.90,top=.93,bottom=.08,hspace=.15);cb=fig.add_axes([.92,.32,.015,.45]);fig.colorbar(mesh,cax=cb,label="PSD dBFS/Hz")
    fig.savefig(args.output/"full-reference.png",dpi=140);plt.close(fig)
    fig,ax=plt.subplots(1,2,figsize=(16,5))
    for label,a,sr,color in [("MP3 entire reference",pcm,rate,"black"),("Rust manual8s",*loadwav(args.rust/"manual_79_128_kmh_shifts.wav"),"#b11a1a"),("Rust idle3s",*loadwav(args.rust/"idle.wav"),"#2877b2")]:
        _,freq,power=psd(a,sr);avg=power.mean(axis=1);ax[0].plot(freq,10*np.log10(avg+1e-15),label=label,color=color)
    ax[0].set(xlim=(20,10000),ylim=(-100,-25),xlabel="Whole mix Hz",ylabel="Mean PSD dBFS/Hz");ax[0].legend()
    labels=["MP3"]+list(rust);values=[overall["rms_dbfs"]]+[r["rms_dbfs"]for r in rust.values()]
    ax[1].barh(labels,values);ax[1].set(xlim=(-50,0),xlabel="Whole mix RMS dBFS")
    fig.suptitle("Unmatched whole-mix descriptors — no source gain/input/state calibration or parity score");fig.tight_layout();fig.savefig(args.output/"rust-baseline-comparison.png",dpi=140);plt.close(fig)
    print("Complete reference analysis and baseline comparison written",flush=True)


if __name__=="__main__":main()
