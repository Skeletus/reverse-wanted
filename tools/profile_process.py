"""Bounded, read-only Windows process counters; no injection or elevated ETW.

CPU counters are cumulative seconds, IO counters cumulative bytes/operations.
Thread CPU is a JSON object keyed by Windows TID. Neither cache misses nor
context switches/wait reasons are measured; CPU inactivity alone is not proof
of a particular wait. Align UTC timestamps with the runtime's frame/event CSV.
"""
import argparse
import csv
import ctypes
from ctypes import wintypes as w
from datetime import datetime, timezone
import json
from pathlib import Path
import sys
import time


class MemoryCounters(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("PageFaultCount", w.DWORD)] + [
        (name, ctypes.c_size_t) for name in (
            "PeakWorkingSetSize", "WorkingSetSize", "QuotaPeakPagedPoolUsage",
            "QuotaPagedPoolUsage", "QuotaPeakNonPagedPoolUsage",
            "QuotaNonPagedPoolUsage", "PagefileUsage", "PeakPagefileUsage",
            "PrivateUsage")]


class IoCounters(ctypes.Structure):
    _fields_ = [(name, ctypes.c_ulonglong) for name in (
        "ReadOperationCount", "WriteOperationCount", "OtherOperationCount",
        "ReadTransferCount", "WriteTransferCount", "OtherTransferCount")]


class ThreadEntry(ctypes.Structure):
    _fields_ = [("dwSize", w.DWORD), ("cntUsage", w.DWORD),
                ("th32ThreadID", w.DWORD), ("th32OwnerProcessID", w.DWORD),
                ("tpBasePri", w.LONG), ("tpDeltaPri", w.LONG),
                ("dwFlags", w.DWORD)]


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("pid", type=int)
    parser.add_argument("--duration", type=float, default=60.)
    parser.add_argument("--interval", type=float, default=.1)
    parser.add_argument("--output", type=Path, required=True)
    parser.add_argument("--no-thread-cpu", action="store_true")
    parser.add_argument("--thread-interval", type=float, default=2.,
                        help="Toolhelp refresh interval (global enumeration is expensive)")
    args = parser.parse_args()
    if sys.platform != "win32":
        parser.error("Windows only")
    if not 0 < args.duration <= 3600 or not .02 <= args.interval <= 10 or args.thread_interval < .1:
        parser.error("duration must be (0, 3600] seconds; interval [0.02, 10]")
    k = ctypes.WinDLL("kernel32", use_last_error=True)
    psapi = ctypes.WinDLL("psapi", use_last_error=True)
    k.OpenProcess.argtypes = [w.DWORD, w.BOOL, w.DWORD]
    k.OpenProcess.restype = w.HANDLE
    k.OpenThread.argtypes = [w.DWORD, w.BOOL, w.DWORD]
    k.OpenThread.restype = w.HANDLE
    k.CloseHandle.argtypes = [w.HANDLE]
    k.CloseHandle.restype = w.BOOL
    times_args = [w.HANDLE] + [ctypes.POINTER(w.FILETIME)] * 4
    k.GetProcessTimes.argtypes = times_args
    k.GetProcessTimes.restype = w.BOOL
    k.GetThreadTimes.argtypes = times_args
    k.GetThreadTimes.restype = w.BOOL
    k.GetProcessIoCounters.argtypes = [w.HANDLE, ctypes.POINTER(IoCounters)]
    k.GetProcessIoCounters.restype = w.BOOL
    k.CreateToolhelp32Snapshot.argtypes = [w.DWORD, w.DWORD]
    k.CreateToolhelp32Snapshot.restype = w.HANDLE
    for name in ("Thread32First", "Thread32Next"):
        getattr(k, name).argtypes = [w.HANDLE, ctypes.POINTER(ThreadEntry)]
        getattr(k, name).restype = w.BOOL
    psapi.GetProcessMemoryInfo.argtypes = [w.HANDLE, ctypes.POINTER(MemoryCounters), w.DWORD]
    psapi.GetProcessMemoryInfo.restype = w.BOOL
    handle = k.OpenProcess(0x1000 | 0x0010, False, args.pid)
    if not handle:
        raise ctypes.WinError(ctypes.get_last_error())

    def cpu_times(h, fn):
        values = [w.FILETIME() for _ in range(4)]
        if not fn(h, *[ctypes.byref(v) for v in values]):
            return None
        return tuple(((v.dwHighDateTime << 32) | v.dwLowDateTime) / 1e7
                     for v in values[2:])  # kernel, user

    def threads():
        snapshot = k.CreateToolhelp32Snapshot(4, 0)
        if snapshot == ctypes.c_void_p(-1).value:
            return 0, {}, "snapshot_failed"
        count, result = 0, {}
        try:
            entry = ThreadEntry()
            entry.dwSize = ctypes.sizeof(entry)
            ok = k.Thread32First(snapshot, ctypes.byref(entry))
            while ok:
                if entry.th32OwnerProcessID == args.pid:
                    count += 1
                    if not args.no_thread_cpu:
                        thread = k.OpenThread(0x0800, False, entry.th32ThreadID)
                        if thread:
                            try:
                                cpu = cpu_times(thread, k.GetThreadTimes)
                                if cpu is not None:
                                    result[str(entry.th32ThreadID)] = {"kernel_s": cpu[0], "user_s": cpu[1]}
                            finally:
                                k.CloseHandle(thread)
                ok = k.Thread32Next(snapshot, ctypes.byref(entry))
        finally:
            k.CloseHandle(snapshot)
        return count, result, "ok"

    columns = ["utc", "monotonic_ns", "elapsed_s", "pid", "working_set_bytes",
               "private_bytes", "page_faults", "kernel_s", "user_s",
               "io_read_bytes", "io_write_bytes", "io_read_operations",
               "thread_count", "thread_cpu_json", "thread_snapshot_status",
               "thread_sample_age_s", "sample_cost_ms", "cache_misses_status", "wait_reasons_status"]
    args.output.parent.mkdir(parents=True, exist_ok=True)
    start = time.perf_counter()
    next_sample = start
    samples = 0
    thread_sample_time = float("-inf")
    count, thread_cpu, status = 0, {}, "not_sampled"
    try:
        with args.output.open("w", newline="", encoding="utf-8") as f:
            writer = csv.DictWriter(f, fieldnames=columns)
            writer.writeheader()
            while time.perf_counter() - start < args.duration:
                now = time.perf_counter()
                utc = datetime.now(timezone.utc).isoformat()
                monotonic_ns = time.perf_counter_ns()
                mem = MemoryCounters()
                mem.cb = ctypes.sizeof(mem)
                io = IoCounters()
                cpu = cpu_times(handle, k.GetProcessTimes)
                if cpu is None or not psapi.GetProcessMemoryInfo(handle, ctypes.byref(mem), mem.cb):
                    break  # process exited or became inaccessible
                io_ok = k.GetProcessIoCounters(handle, ctypes.byref(io))
                if now - thread_sample_time >= args.thread_interval:
                    count, thread_cpu, status = threads()
                    thread_sample_time = now
                writer.writerow(dict(zip(columns, [
                    utc, monotonic_ns,
                    now - start, args.pid, mem.WorkingSetSize, mem.PrivateUsage,
                    mem.PageFaultCount, cpu[0], cpu[1],
                    io.ReadTransferCount if io_ok else "", io.WriteTransferCount if io_ok else "",
                    io.ReadOperationCount if io_ok else "", count,
                    json.dumps(thread_cpu, separators=(",", ":")), status,
                    now - thread_sample_time,
                    (time.perf_counter() - now) * 1000, "not_measured", "not_measured"])))
                f.flush()
                samples += 1
                next_sample += args.interval
                time.sleep(max(0, next_sample - time.perf_counter()))
    finally:
        k.CloseHandle(handle)
    print(json.dumps({"pid": args.pid, "samples": samples, "output": str(args.output)}))


if __name__ == "__main__":
    main()
