"""Read only known initialized M5 globals from an explicitly selected original PID.

No input injection, process-memory writes, patching, debugger attachment or game
state manipulation. This is a parameter snapshot, not a driving comparison.
"""
import argparse
import ctypes
from ctypes import wintypes
import hashlib
import json
import math
from pathlib import Path
import time

parser = argparse.ArgumentParser(description=__doc__)
parser.add_argument('pid', type=int)
parser.add_argument('--output', type=Path, required=True)
parser.add_argument('--samples', type=int, choices=range(1, 5), default=4)
args = parser.parse_args()
kernel = ctypes.WinDLL('kernel32', use_last_error=True)
kernel.OpenProcess.argtypes = [wintypes.DWORD, wintypes.BOOL, wintypes.DWORD]
kernel.OpenProcess.restype = wintypes.HANDLE
kernel.ReadProcessMemory.argtypes = [wintypes.HANDLE, ctypes.c_void_p, ctypes.c_void_p, ctypes.c_size_t, ctypes.POINTER(ctypes.c_size_t)]
kernel.ReadProcessMemory.restype = wintypes.BOOL
kernel.QueryFullProcessImageNameW.argtypes = [wintypes.HANDLE, wintypes.DWORD, wintypes.LPWSTR, ctypes.POINTER(wintypes.DWORD)]
kernel.QueryFullProcessImageNameW.restype = wintypes.BOOL
kernel.CloseHandle.argtypes = [wintypes.HANDLE]
handle = kernel.OpenProcess(0x1010, False, args.pid)
if not handle:
    raise ctypes.WinError(ctypes.get_last_error())


def read(address, size):
    data = ctypes.create_string_buffer(size)
    actual = ctypes.c_size_t()
    if not kernel.ReadProcessMemory(handle, address, data, size, ctypes.byref(actual)) or actual.value != size:
        raise ctypes.WinError(ctypes.get_last_error())
    return bytes(data)


try:
    size = wintypes.DWORD(32768)
    path = ctypes.create_unicode_buffer(size.value)
    if not kernel.QueryFullProcessImageNameW(handle, 0, path, ctypes.byref(size)):
        raise ctypes.WinError(ctypes.get_last_error())
    exe = Path(path.value)
    digest = hashlib.sha256(exe.read_bytes()).hexdigest()
    if digest != '80774c2e5d619b4f120b48d4462896fd504c263399d203a238769cffde1d253c':
        raise ValueError('PID does not match analyzed original executable')
    if read(0x400000, 2) != b'MZ':
        raise ValueError('original fixed image base not mapped; do not guess addresses')
    snapshots = []
    import struct
    for sample in range(args.samples):
        pointer = struct.unpack('<I', read(0x8f8aa8, 4))[0]
        if not 0x400000 <= pointer < 0x7fffffff:
            raise ValueError('unreadable tire multiplier pointer')
        values = []
        curve_pointer, curve_count = struct.unpack('<2I', read(0x938210, 8))
        if not 0x400000 <= curve_pointer < 0x7fffffff or not 1 <= curve_count <= 256:
            raise ValueError('invalid native correction curve metadata')
        for address, length in [(0x8f8aa8, 4), (pointer, 16), (0x938298, 4),
                                (0x9377d8, 24), (0x8f8a90, 40), (0x9885e0, 4),
                                (0x988e84, 4), (0x988e18, 4),
                                (0x9377f4, 8), (0x938210, 64), (0x9205e0, 16),
                                (curve_pointer, curve_count * 8)]:
            raw = read(address, length)
            values.append(dict(address=hex(address), raw_hex=raw.hex(),
                               signed_words=list(struct.unpack('<'+'i'*(length//4), raw)),
                               floats=[v if math.isfinite(v) else None for v in struct.unpack('<'+'f'*(length//4), raw)]))
        snapshots.append(dict(timestamp_unix=time.time(), values=values))
        if sample + 1 < args.samples: time.sleep(1)
    result = dict(pid=args.pid, executable=str(exe), sha256=digest,
                  authority='read-only runtime memory; no driving inputs or handling comparison', snapshots=snapshots)
    args.output.write_text(json.dumps(result, indent=2, allow_nan=False) + '\n', encoding='utf-8')
    print(json.dumps(dict(pid=args.pid, output=str(args.output), tire_pointer=hex(pointer))))
finally:
    kernel.CloseHandle(handle)
