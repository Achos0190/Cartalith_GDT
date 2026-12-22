"""T8's before/after timing and peak memory. Runs an old and a new release test binary alternately (old new new old ...),
so a drifting machine load falls on both. Two measurements:
  bench <old godot lib exe> <new> <pairs>  GT-bench's world, 3 timed repetitions a process: terrain and TOTAL.
  peak  <old coast_detail exe> <new> <pairs>  one 3 200 km causal-belt world, terrain only: peak working set and commit.
Prints every run, then median [min..max] per side."""
import ctypes, ctypes.wintypes as w, os, re, statistics as st, subprocess, sys
class PMC(ctypes.Structure):
    _fields_ = [('cb', w.DWORD), ('faults', w.DWORD)] + [(n, ctypes.c_size_t) for n in ('peak_ws', 'ws', 'a', 'b', 'c', 'd', 'pagefile', 'peak_commit')]
def run(exe, args, env):
    p = subprocess.Popen([exe] + args, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env={**os.environ, **env}, cwd=CWD, text=True, encoding='utf-8', errors='replace')
    out = p.communicate()[0]
    m = PMC(); m.cb = ctypes.sizeof(m)
    f = ctypes.windll.psapi.GetProcessMemoryInfo; f.argtypes = [w.HANDLE, ctypes.c_void_p, w.DWORD]
    assert f(int(p._handle), ctypes.byref(m), m.cb)
    return out, m.peak_ws / 2**20, m.peak_commit / 2**20
CWD = 'C:/cw/t8/cartalith-native/crates/cartalith-godot'
mode, old, new, pairs = sys.argv[1], sys.argv[2], sys.argv[3], int(sys.argv[4])
R = {'old': [], 'new': []}
for i in range(pairs):
    for side in (('old', 'new') if i % 2 == 0 else ('new', 'old')):
        exe = {'old': old, 'new': new}[side]
        if mode == 'bench':
            o, ws, cm = run(exe, ['device_stage_bench', '--ignored', '--nocapture', '--test-threads', '1'], {'SNAP_REPS': '3'})
            v = {k: [float(x) for x in re.findall(pat, o)] for k, pat in (('terrain', r'terrain total\s+([\d.]+) ms'), ('total', r'TOTAL rep=\d+ ([\d.]+) ms'))}
            R[side].append(v)
            print(i, side, v, re.search(r'DIGEST \S+ \S+', o).group(0), flush=True)
        else:
            o, ws, cm = run(exe, ['measure_coast_detail', '--ignored', '--nocapture', '--test-threads', '1'], {'COAST_ARMS': 'c9', 'COAST_WORLDS': 'region3200', 'COAST_SEEDS': '12345'})
            l = next(x for x in o.splitlines() if 'COAST region' in x)
            R[side].append((ws, cm)); print(i, side, f'peak working set {ws:.1f} MiB, commit {cm:.1f} MiB |', l.strip()[-70:], flush=True)
def show(name, f):
    for s in ('old', 'new'):
        v = sum((f(x) for x in R[s]), [])
        print(f'{name:22} {s}: {st.median(v):8.1f} [{min(v):.1f}..{max(v):.1f}] n={len(v)}')
if mode == 'bench':
    show('terrain total ms', lambda x: x['terrain'])
    show('TOTAL ms', lambda x: x['total'])
else:
    show('peak working set MiB', lambda x: [x[0]])
    show('peak commit MiB', lambda x: [x[1]])
