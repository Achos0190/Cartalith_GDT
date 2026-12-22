"""C-1's peak memory, before and after. Alternates the release test binaries (old new new old ...), one world a process.
  peak.py <pairs> <label>=<bench exe>,<coast exe> <label>=<bench exe>,<coast exe> [world ...]
Worlds: bench (GT-bench's, 2 048 cells wide, terrain and civilisation), bench4096 (the same world 4 096 wide),
region3200 (3 200 km causal belt) and world40k (the wrapped planet), terrain only. Prints each run, then median [min..max] in MiB, and the digests seen."""
import ctypes, ctypes.wintypes as w, os, re, statistics as st, subprocess, sys
class PMC(ctypes.Structure):
    _fields_ = [('cb', w.DWORD), ('faults', w.DWORD)] + [(n, ctypes.c_size_t) for n in ('peak_ws', 'ws', 'a', 'b', 'c', 'd', 'pagefile', 'peak_commit')]
def run(exe, name, env):
    p = subprocess.Popen([exe, name, '--ignored', '--nocapture', '--test-threads', '1'], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         env={**os.environ, **env}, cwd='C:/cw/t8/cartalith-native/crates/cartalith-godot', text=True, encoding='utf-8', errors='replace')
    out = p.communicate()[0]; assert p.returncode == 0, out[-2000:]
    m = PMC(); m.cb = ctypes.sizeof(m); f = ctypes.windll.psapi.GetProcessMemoryInfo; f.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD]
    assert f(int(p._handle), ctypes.byref(m), m.cb)
    return out, m.peak_ws / 2**20, m.peak_commit / 2**20
W = {'bench': (0, 'device_stage_bench', {'SNAP_REPS': '1', 'SNAP_WARM': '0'}),
     'bench4096': (0, 'device_stage_bench', {'SNAP_REPS': '1', 'SNAP_WARM': '0', 'SNAP_GW': '4096'}),
     'region3200': (1, 'measure_coast_detail', {'COAST_ARMS': 'c9', 'COAST_WORLDS': 'region3200', 'COAST_SEEDS': '12345'}),
     'world40k': (1, 'measure_coast_detail', {'COAST_ARMS': 'c9', 'COAST_WORLDS': 'world40k', 'COAST_SEEDS': '12345'})}
pairs = int(sys.argv[1]); sides = [(a.split('=')[0], a.split('=')[1].split(',')) for a in sys.argv[2:] if '=' in a]
for world in [a for a in sys.argv[2:] if '=' not in a] or list(W):
    k, test, env = W[world]; R = {n: [] for n, _ in sides}; D = set()
    for i in range(pairs):
        for n, exes in (sides if i % 2 == 0 else sides[::-1]):
            o, ws, cm = run(exes[k], test, env); R[n].append((ws, cm))
            d = re.search(r'DIGEST \S+ \S+|height digest \S+', o).group(0); D.add(d)
            print(world, i, n, f'working set {ws:.1f} commit {cm:.1f}', d, flush=True)
    for n in R:
        for j, q in enumerate(('working set', 'commit')):
            v = [r[j] for r in R[n]]; print(f'= {world:10} {n:6} peak {q:11} {st.median(v):8.1f} [{min(v):.1f}..{max(v):.1f}] MiB n={len(v)}')
    print(f'= {world:10} digests seen: {sorted(D)}', flush=True)
