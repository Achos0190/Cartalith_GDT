"""Time and peak memory of the two orders: one world a process, the orders alternating (old new new old ...), on `measure.py`'s release binary.
  peak_c2.py <exe> <runs> <world>[:noice]...
Per run: wall time of generation, civilisation and both (off the CTT line), the process's CPU time (all threads; what a busy machine moves
least), and its peak working set and commit. Then per world and order median [min..max], and the ratio of the medians. The memory holds
the measuring probes too: up to five extra grids of this harness, the same in both orders."""
import ctypes, ctypes.wintypes as w, os, re, statistics as st, subprocess, sys
class PMC(ctypes.Structure):
    _fields_ = [('cb', w.DWORD), ('faults', w.DWORD)] + [(n, ctypes.c_size_t) for n in ('peak_ws', 'ws', 'a', 'b', 'c', 'd', 'pagefile', 'peak_commit')]
def run(exe, env):
    p = subprocess.Popen([exe, 'causal_measure::causal_time', '--exact', '--ignored', '--nocapture', '--test-threads', '1'], stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env={**os.environ, **env}, text=True, encoding='utf-8', errors='replace')
    out = p.communicate()[0]; assert p.returncode == 0, out[-2000:]
    h = int(p._handle); m = PMC(); m.cb = ctypes.sizeof(m); f = ctypes.windll.psapi.GetProcessMemoryInfo; f.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD]; assert f(h, ctypes.byref(m), m.cb)
    t = [w.FILETIME() for _ in range(4)]; g = ctypes.windll.kernel32.GetProcessTimes; g.argtypes = [w.HANDLE] + [ctypes.c_void_p] * 4; assert g(h, *map(ctypes.byref, t))
    cpu = sum((x.dwHighDateTime << 32 | x.dwLowDateTime) for x in t[2:]) / 1e7
    a, b, c = map(int, re.search(r'terrain_ms=(\d+)\|civ_ms=(\d+)\|total_ms=(\d+)', out).groups()); return a / 1e3, b / 1e3, c / 1e3, cpu, m.peak_ws / 2**20, m.peak_commit / 2**20
K = ('terrain s', 'civ s', 'total s', 'CPU s', 'working set MiB', 'commit MiB')
for a in sys.argv[3:]:
    t, *ice = a.split(':'); R = {'before': [], 'after': []}
    for i in range(int(sys.argv[2])):
        for arm in (('before', 'after') if i % 2 == 0 else ('after', 'before')):
            R[arm].append(run(sys.argv[1], {'CM_WORLDS': t, 'CM_ARM': arm, **({'CM_NOICE': '1'} if ice else {})})); print(a, i, arm, *(f'{x:.2f}' for x in R[arm][-1]), flush=True)
    for k, n in enumerate(K):
        v = {x: [r[k] for r in R[x]] for x in R}; q = {x: f'{st.median(v[x]):.2f} [{min(v[x]):.2f}..{max(v[x]):.2f}]' for x in v}
        print(f'= {a:16} {n:15} {q["before"]} -> {q["after"]}  x{st.median(v["after"]) / st.median(v["before"]):.3f}', flush=True)
