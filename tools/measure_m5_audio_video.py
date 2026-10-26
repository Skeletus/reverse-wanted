"""Decode the supplied MP4's audio with Windows Media Foundation and measure it.

Uses the installed OS AAC decoder; no downloaded tools, game writes, or inferred
engine RPM. Features describe the complete recorded mix, including music/UI.
"""
import argparse
import ctypes as C
import hashlib
import json
from pathlib import Path
import uuid
import wave
import struct

import numpy as np


def inspect_container(source):
    """Read MP4 box boundaries; do not search unrelated mdat payload for tags."""
    with source.open("rb") as handle:
        limit = source.stat().st_size
        offset = 0
        moov = None
        while offset < limit:
            handle.seek(offset)
            size, tag = struct.unpack(">I4s", handle.read(8))
            header = 8
            if size == 1:
                size = struct.unpack(">Q", handle.read(8))[0]
                header = 16
            if size == 0:
                size = limit-offset
            if size < header or offset+size > limit:
                raise ValueError("Malformed MP4 top-level box")
            if tag == b"moov":
                moov = handle.read(size-header)
            offset += size
    if moov is None:
        raise ValueError("Missing MP4 moov box")

    def boxes(data):
        offset = 0
        while offset < len(data):
            size, tag = struct.unpack(">I4s", data[offset:offset+8])
            if size < 8 or offset+size > len(data):
                raise ValueError("Malformed MP4 child box")
            yield tag, data[offset+8:offset+size]
            offset += size

    def descendants(data):
        for tag, payload in boxes(data):
            yield tag, payload
            if tag in (b"trak", b"mdia", b"minf", b"stbl"):
                yield from descendants(payload)

    for tag, track in boxes(moov):
        if tag != b"trak":
            continue
        children = list(descendants(track))
        if not any(tag == b"hdlr" and value[8:12] == b"soun" for tag, value in children):
            continue
        stsd = next(value for tag, value in children if tag == b"stsd")
        entries = list(boxes(stsd[8:]))
        if len(entries) != 1 or entries[0][0] != b"mp4a":
            raise ValueError("Unexpected recorded audio sample description")
        entry = entries[0][1]
        esds = next(value for tag, value in boxes(entry[28:]) if tag == b"esds")
        return dict(sample_entry="mp4a", channels=int.from_bytes(entry[16:18], "big"), sample_size_bits=int.from_bytes(entry[18:20], "big"), sample_rate=int.from_bytes(entry[24:28], "big")/65536, esds_hex=esds.hex(), limitation="mp4a/ESDS describe recorded mix encoding, not original game sample encoding")
    raise ValueError("No audio track in supplied recording")


class Guid(C.Structure):
    _fields_ = [("bytes", C.c_ubyte * 16)]

    def __init__(self, text):
        super().__init__()
        self.bytes[:] = uuid.UUID(text).bytes_le


def com(obj, slot, restype, args, *values):
    vtable = C.cast(obj, C.POINTER(C.POINTER(C.c_void_p))).contents
    method = C.WINFUNCTYPE(restype, C.c_void_p, *args)(vtable[slot])
    return method(obj, *values)


def check(result, operation):
    if result < 0:
        raise OSError(f"{operation}: HRESULT 0x{result & 0xffffffff:08x}")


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
    if max_timestamp_error > 10:
        raise ValueError(f"Noncontiguous audio timestamps: {max_timestamp_error} x100ns")
    metadata.update(decoder="Windows Media Foundation installed audio decoder", first_sample_100ns=timestamps[0], last_sample_100ns=timestamps[-1], packets=len(pieces), max_pcm_timestamp_error_100ns=max_timestamp_error)
    if metadata["bits_per_sample"] != 16:
        raise ValueError(f"Expected PCM16, received {metadata}")
    return np.frombuffer(b"".join(pieces), dtype="<i2").reshape(-1, metadata["channels"]), metadata


CLIPS = [
    ("spawn-launch", 26, 36),
    ("early-turn-brake", 36, 44),
    ("high-speed", 123, 136),
    ("road-bend", 150, 155),
    ("late-stop-restart", 274, 283),
]

WINDOWS = [
    ("pre-spawn", 26, 26.7), ("first-idle-candidate", 27, 27.5),
    ("launch", 28, 31), ("manual-shift-1-before", 32, 32.3),
    ("manual-shift-1-after", 32.5, 32.8),
    ("manual-shift-2-before", 33.6, 33.9),
    ("manual-shift-2-after", 34.1, 34.4), ("high-speed", 123, 136),
    ("early-turn-brake", 37, 43), ("stop-candidate", 277, 278),
]


def main():
    parser = argparse.ArgumentParser(__doc__)
    parser.add_argument("source", type=Path)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    print("Hashing supplied recording", flush=True)
    source_hash = hashlib.sha256()
    with args.source.open("rb") as handle:
        for chunk in iter(lambda: handle.read(1024 * 1024), b""):
            source_hash.update(chunk)
    digest = source_hash.hexdigest()
    if digest != "04cf05f9a613f525165af122560e360d3b3e593bef2c7421bc1b68b05b4c8a8a":
        raise ValueError("This annotation set applies only to the supplied recording")
    args.output.mkdir(parents=True, exist_ok=True)
    pcm, metadata = decode(args.source)
    print("PCM decoded; measuring complete mix", flush=True)
    rate = metadata["sample_rate"]
    metadata.update(source=str(args.source.resolve()), source_sha256=digest, container=inspect_container(args.source), sample_frames=len(pcm), duration_seconds=len(pcm)/rate, peak=float(np.max(np.abs(pcm.astype(np.int32)))) / 32768, clipping_samples=int(np.count_nonzero(np.abs(pcm.astype(np.int32)) >= 32767)), original_transmission="manual throughout; Q downshift / E upshift, user confirmed", limitations=["Recorded mix includes environmental/UI sounds and encoding artifacts; music isolation is not established.", "Spectral peaks are not engine RPM or isolated engine harmonics.", "Video does not include synchronized keyboard/physics telemetry."])
    clips = []
    for name, start, end in CLIPS:
        path = args.output / f"{name}-{start:03}-{end:03}.wav"
        segment = pcm[round(start*rate):round(end*rate)]
        with wave.open(str(path), "wb") as wav:
            wav.setnchannels(metadata["channels"])
            wav.setsampwidth(2)
            wav.setframerate(rate)
            wav.writeframes(segment.tobytes())
        clips.append(dict(file=path.name, start=start, end=end, sha256=hashlib.sha256(path.read_bytes()).hexdigest()))
    mono = pcm.astype(np.float64).mean(axis=1) / 32768
    rows = []
    for frame, offset in enumerate(range(0, len(mono)-round(.1*rate)+1, round(.1*rate))):
        x = mono[offset:offset+round(.1*rate)]
        power = np.abs(np.fft.rfft(x * np.hanning(len(x))))**2
        f = np.fft.rfftfreq(len(x), 1/rate)
        total = power.sum()
        bands = [float(power[(f >= a) & (f < b)].sum() / total) if total > 0 else 0 for a, b in [(20, 250), (250, 1000), (1000, 4000), (4000, rate/2)]]
        rows.append([frame*.1, float(np.sqrt(np.mean(x*x))), float(np.max(np.abs(x))), float(np.sum(f*power)/total) if total > 0 else 0, *bands])
    np.savetxt(args.output / "mix-features-100ms.csv", rows, delimiter=",", header="seconds,rms_fs,peak_fs,spectral_centroid_hz,power20_250,power250_1000,power1000_4000,power4000_nyquist", comments="")
    summaries = []
    for label, start, end in WINDOWS:
        selected = np.asarray([row for row in rows if start <= row[0] < end])
        summaries.append(dict(label=label, start=start, end=end, rms_dbfs=float(20*np.log10(np.sqrt(np.mean(selected[:, 1]**2)))), centroid_hz=float(np.mean(selected[:, 3])), power1k_4k=float(np.mean(selected[:, 6]))))
    (args.output / "mix-window-summary.json").write_text(json.dumps(summaries, indent=2)+"\n")
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    for name, start, end in CLIPS:
        x = mono[round(start*rate):round(end*rate):2]
        starts = range(0, len(x)-2048+1, 512)
        power = np.stack([np.abs(np.fft.rfft(x[i:i+2048]*np.hanning(2048)))**2 / ((rate/2)*768) for i in starts], axis=1)
        f = np.fft.rfftfreq(2048, 2/rate)
        t = (np.asarray(list(starts))+1024)/(rate/2)
        fig, axes = plt.subplots(2, 1, figsize=(14, 6), sharex=True, gridspec_kw={"height_ratios": [1, 3]})
        subset = np.array([row for row in rows if start <= row[0] <= end])
        axes[0].plot(subset[:, 0], 20*np.log10(np.maximum(subset[:, 1], 1e-8)))
        axes[0].set_ylabel("Mix RMS dBFS")
        axes[1].pcolormesh(start+t, f, 10*np.log10(power+1e-12), shading="auto", vmin=-90, vmax=-35)
        axes[1].set_ylim(0, 5000)
        axes[1].set_ylabel("Mix frequency Hz")
        axes[1].set_xlabel("Original recording seconds")
        axes[0].set_title(name + " — complete recorded mix; no RPM calibration")
        fig.tight_layout()
        fig.savefig(args.output / (name + "-spectrogram.png"))
        plt.close(fig)
    (args.output / "evidence.json").write_text(json.dumps(dict(metadata=metadata, clips=clips), indent=2)+"\n")
    print(json.dumps(metadata, indent=2))


if __name__ == "__main__":
    main()
