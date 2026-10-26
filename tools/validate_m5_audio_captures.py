"""Inspect deterministic Rust mixer WAV/CSV captures without changing audio.

Reports signal and telemetry consistency. Spectral descriptors are not a parity
score, engine RPM estimator, or perceptual click detector.
"""
import argparse
import csv
import hashlib
import json
from pathlib import Path
import wave

import numpy as np


def read_pcm(path):
    with wave.open(str(path), "rb") as wav:
        metadata = dict(channels=wav.getnchannels(), sample_rate=wav.getframerate(), sample_width=wav.getsampwidth(), frames=wav.getnframes())
        if (metadata["channels"], metadata["sample_rate"], metadata["sample_width"]) != (2, 48000, 2):
            raise ValueError(f"Unexpected scenario WAV format: {path}: {metadata}")
        pcm = np.frombuffer(wav.readframes(metadata["frames"]), dtype="<i2").reshape(-1, 2)
    return pcm.astype(np.float64)/32768, metadata


def inspect(path):
    audio, metadata = read_pcm(path)
    telemetry = list(csv.DictReader(path.with_suffix(".csv").open(newline="")))
    if len(audio) != len(telemetry)*400:
        raise ValueError(f"WAV/120Hz telemetry sample clocks differ: {path}")
    times = np.array([float(row["time_s"]) for row in telemetry])
    if np.max(np.abs(times-(np.arange(len(times))+1)/120)) > 1e-8:
        raise ValueError(f"Unexpected telemetry time basis: {path}")
    for row in telemetry:
        if int(row["physics_collided"]) or int(row["physics_boundary"]):
            raise ValueError(f"Collision/boundary contaminates diagnostic: {path}")
    shifts = []
    previous = int(telemetry[0]["gear"])
    for row in telemetry[1:]:
        gear = int(row["gear"])
        if gear != previous:
            shifts.append(dict(seconds=float(row["time_s"]), previous=previous, selected=gear, crank_rpm=float(row["crank_rpm"]), filtered_rpm=float(row["filtered_rpm"]), mapped_rpm=float(row["mapped_rpm"]), shift_remaining=float(row["shift_remaining"]), throttle=float(row["throttle"])))
        previous = gear
    tire_active = [row for row in telemetry if any(int(row[f"voice{i}_playing"]) and float(row[f"voice{i}_gain"])>0 for i in range(7))]
    rms = float(np.sqrt(np.mean(audio*audio)))
    adjacent = np.max(np.abs(np.diff(audio, axis=0)), axis=1)
    max_index = int(np.argmax(adjacent)) if len(adjacent) else 0
    summary = dict(case=path.stem, wav_sha256=hashlib.sha256(path.read_bytes()).hexdigest(), **metadata,
        duration_seconds=len(audio)/48000, csv_rows=len(telemetry), rms_fs=rms,
        rms_dbfs=float(20*np.log10(max(rms,1e-12))), peak_fs=float(np.max(np.abs(audio))),
        full_scale_pcm_samples=int(np.count_nonzero(np.abs(audio)>=32767/32768)),
        max_adjacent_delta=float(adjacent[max_index]) if len(adjacent) else 0,
        max_adjacent_delta_seconds=(max_index+1)/48000,
        pre_saturation_clipped_samples=int(telemetry[-1]["clipped_samples"]),
        grain_rejections=int(telemetry[-1]["grain_rejections"]), invalid_commands=int(telemetry[-1]["invalid_commands"]),
        gear_transitions=shifts, tire_active_physics_rows=len(tire_active),
        tire_first_active_seconds=float(tire_active[0]["time_s"]) if tire_active else None,
        pause_rows=sum(int(row["paused"])!=0 for row in telemetry),
        reset_serials=sorted({int(row["reset_serial"]) for row in telemetry}),
        max_crank_rpm=max(float(row["crank_rpm"]) for row in telemetry),
        max_mapped_rpm=max(float(row["mapped_rpm"]) for row in telemetry),
        max_kmh=max(float(row["speed_kmh"]) for row in telemetry))
    paused_indices=[i for i,row in enumerate(telemetry) if int(row["paused"])]
    if paused_indices:
        start=paused_indices[0]*400+960
        end=(paused_indices[-1]+1)*400-960
        summary["pause_inner_peak_fs"]=float(np.max(np.abs(audio[start:end]))) if end>start else None
    summary["min_kmh"]=min(float(row["speed_kmh"]) for row in telemetry)
    return summary, audio, telemetry


def plot(path, output, audio, telemetry):
    import matplotlib
    matplotlib.use("Agg")
    import matplotlib.pyplot as plt
    mono=audio.mean(axis=1)
    times=np.array([float(row["time_s"]) for row in telemetry])
    f, axes=plt.subplots(4,1,figsize=(14,9),sharex=True)
    for column in ["crank_rpm","filtered_rpm","mapped_rpm"]:
        axes[0].plot(times,[float(row[column]) for row in telemetry],label=column)
    axes[0].legend(loc="upper left");axes[0].set_ylabel("RPM")
    axes[0].set_title(path.stem+" — Rust actual vehicle/mixer; unmatched original inputs")
    axes[1].step(times,[float(row["gear"]) for row in telemetry],label="gear")
    for i in range(7):
        axes[1].plot(times,[float(row[f"voice{i}_gain"]) for row in telemetry],label=f"tire{i} gain",alpha=.6)
    axes[1].legend(loc="upper left",ncol=4);axes[1].set_ylabel("Gear / gains")
    step=4800
    blocks=[mono[i:i+step] for i in range(0,len(mono)-step+1,step)]
    rms=np.array([np.sqrt(np.mean(x*x)) for x in blocks])
    axes[2].plot(np.arange(len(rms))*.1,20*np.log10(np.maximum(rms,1e-12)))
    axes[2].set_ylabel("Mix RMS dBFS")
    starts=list(range(0,len(mono)-2048+1,512))
    power=np.stack([np.abs(np.fft.rfft(mono[i:i+2048]*np.hanning(2048)))**2/(48000*768) for i in starts],axis=1)
    freq=np.fft.rfftfreq(2048,1/48000)
    axes[3].pcolormesh((np.asarray(starts)+1024)/48000,freq,10*np.log10(power+1e-12),shading="auto",vmin=-90,vmax=-35)
    axes[3].set_ylim(0,5000);axes[3].set_ylabel("Mix frequency Hz");axes[3].set_xlabel("Rust scenario seconds")
    f.tight_layout();f.savefig(output/(path.stem+"-signals.png"));plt.close(f)


def main():
    parser=argparse.ArgumentParser(__doc__)
    parser.add_argument("captures",type=Path)
    parser.add_argument("output",type=Path)
    args=parser.parse_args()
    args.output.mkdir(parents=True,exist_ok=True)
    paths=sorted(args.captures.glob("*.wav"))
    if not paths:raise ValueError("No completed WAV captures found")
    cases=[]
    for path in paths:
        summary,audio,telemetry=inspect(path)
        cases.append(summary)
        if path.stem in ["idle","automatic_accel_coast_brake","manual_79_128_kmh_shifts","brake_wheel_lock_handbrake","stop_pause_reset_resume"]:
            plot(path,args.output,audio,telemetry)
        print(json.dumps(summary),flush=True)
    by_name={case["case"]:case for case in cases}
    stationary_match=by_name["idle"]["wav_sha256"]==by_name["stationary_steering"]["wav_sha256"] if "idle" in by_name and "stationary_steering" in by_name else None
    (args.output/"validation.json").write_text(json.dumps(dict(cases=cases,idle_and_stationary_steering_wav_identical=stationary_match,checks="PCM16 stereo48kHz;400 sample frames per120Hz telemetry row; monotonic sample clock; collision/boundary clear",limits=["No matched original physics/audio telemetry.","Adjacent sample delta is a diagnostic, not a click verdict.","PCM endpoint counts include explicit device saturation; CSV preserves pre-saturation clipping counts.","Original video is manual throughout, so automatic scenarios have no matched automatic reference."]),indent=2)+"\n")


if __name__=="__main__":main()
