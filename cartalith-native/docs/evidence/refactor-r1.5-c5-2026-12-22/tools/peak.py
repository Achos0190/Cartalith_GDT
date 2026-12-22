"""C-5's peak memory: one world a process, the ageing off and on in turn (`c5_time`'s C5_ARM).
Run: python -I peak.py <volcano_appearance exe> <pairs> <world tag> ..."""
import ctypes
import ctypes.wintypes as w
import os
import statistics as st
import subprocess
import sys


class PMC(ctypes.Structure):
    _fields_ = [("cb", w.DWORD), ("faults", w.DWORD)] + [(n, ctypes.c_size_t) for n in ("peak_ws", "ws", "a", "b", "c", "d", "pagefile", "peak_commit")]


def peak(exe, world, arm):
    p = subprocess.Popen([exe, "c5_time", "--ignored", "--nocapture"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         env={**os.environ, "C5_WORLDS": world, "C5_ARM": arm, "C5_REPS": "1"}, text=True)
    out = p.communicate()[0]
    assert p.returncode == 0 and "C5T" in out, out[-1500:]
    m = PMC()
    m.cb = ctypes.sizeof(m)
    f = ctypes.windll.psapi.GetProcessMemoryInfo
    f.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD]
    assert f(int(p._handle), ctypes.byref(m), m.cb)
    return m.peak_ws / 2**20


exe, pairs = sys.argv[1], int(sys.argv[2])
for world in sys.argv[3:]:
    r = {"off": [], "on": []}
    for i in range(pairs):
        for arm in (("off", "on") if i % 2 == 0 else ("on", "off")):
            r[arm].append(peak(exe, world, arm))
    for arm, v in r.items():
        print(f"{world} {arm:<3} peak working set {st.median(v):.1f} [{min(v):.1f}..{max(v):.1f}] MiB n={len(v)}", flush=True)
