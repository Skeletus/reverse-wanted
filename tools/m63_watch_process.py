"""Capture a Rockport process without killing it when it stops responding."""
import argparse
import datetime
import json
import os
from pathlib import Path
import subprocess
import time


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--sample-only", action="store_true", help="Sample the process without recording per-frame engine traces")
    parser.add_argument("output", type=Path)
    parser.add_argument("executable", type=Path)
    parser.add_argument("arguments", nargs=argparse.REMAINDER)
    args = parser.parse_args()
    if os.name != "nt":
        parser.error("the process sampler requires Windows")
    args.output.mkdir()
    output = args.output.resolve()
    env = dict(os.environ, RUST_BACKTRACE="full")
    if args.sample_only:
        env.pop("NFS_MW_PROFILE_DIR", None)
    else:
        env["NFS_MW_PROFILE_DIR"] = str(output)
    with (
        (output / "stdout.log").open("wb", buffering=0) as stdout,
        (output / "stderr.log").open("wb", buffering=0) as stderr,
        (output / "process.jsonl").open("w", encoding="utf-8", buffering=1) as trace,
    ):
        def record(**fields):
            trace.write(json.dumps(dict(utc=datetime.datetime.now(
                datetime.timezone.utc).isoformat(), **fields)) + "\n")

        command = [str(args.executable.resolve()), *args.arguments]
        child = subprocess.Popen(command, env=env, stdout=stdout, stderr=stderr)
        record(event="start", pid=child.pid, command=command)
        query = (
            f"$p=Get-Process -Id {child.pid} -ErrorAction SilentlyContinue;"
            "if ($p) {$p | Select-Object CPU,WorkingSet64,PeakWorkingSet64,"
            "PrivateMemorySize64,Responding | ConvertTo-Json -Compress}"
        )
        start = time.monotonic()
        while child.poll() is None:
            sample = subprocess.run(
                ["powershell.exe", "-NoProfile", "-Command", query],
                capture_output=True, text=True, check=False,
                creationflags=subprocess.CREATE_NO_WINDOW,
            )
            if sample.returncode == 0 and sample.stdout.strip():
                record(event="sample", elapsed_s=time.monotonic() - start,
                       **json.loads(sample.stdout))
            elif sample.returncode and child.poll() is None:
                record(event="sample_error", stderr=sample.stderr.strip())
            time.sleep(0.5)
        code = child.returncode
        record(event="exit", code=code, windows_status=f"0x{code & 0xffffffff:08x}")
        return code


if __name__ == "__main__":
    raise SystemExit(main())
