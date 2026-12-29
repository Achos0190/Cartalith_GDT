"""R2 T3-d: the exports' times in release, by turns, and the peak memory of one large export. usage: timing.py <root> <rounds> [time|mem]
<root>/{t_parent,t_step,t_copy}: three project copies with the parent's release library, the step's, and the parent's again (the control: what two equal
programs differ by here). Each round runs all three in turning order. A round in which a rustc ran (looked for every 3 s) is printed with `no`, does not count and is run again,
at most 3 x <rounds> in all; a round starts only when no rustc has run for 10 s (waited for at most 15 minutes in all)."""
import ctypes, os, pathlib, re, shutil, statistics as st, subprocess, sys, time
from ctypes import wintypes
ROOT, N = pathlib.Path(sys.argv[1]), int(sys.argv[2]); part = sys.argv[3] if len(sys.argv) > 3 else 'time'
GODOT = 'C:/Users/Vincent/Godot/4.8-stable/Godot_v4.8-stable_win64_console.exe'; order = ['parent', 'step', 'copy']
SCENE = '[gd_scene load_steps=2 format=3]\n\n[ext_resource type="Script" path="res://t3d_time_probe.gd" id="1"]\n\n[node name="P" type="Node"]\nscript = ExtResource("1")\n'
BUSY = []  # one entry a run: how many rustc were seen beside it
class PMC(ctypes.Structure):
    _fields_ = [('cb', wintypes.DWORD), ('faults', wintypes.DWORD)] + [(n, ctypes.c_size_t) for n in ('peak_ws', 'ws', 'a', 'b', 'c', 'd', 'page', 'peak_page')]
def children(pid):
    o = subprocess.run(['powershell', '-NoProfile', '-Command', f"(Get-CimInstance Win32_Process -Filter 'ParentProcessId={pid}').ProcessId"], capture_output=True, text=True).stdout
    return [int(x) for x in o.split()]
def count(name): return subprocess.run(['tasklist', '/FI', f'IMAGENAME eq {name}', '/NH'], capture_output=True, text=True).stdout.count(name)
def run(who, mode):
    d = ROOT / 'trun' / who; shutil.rmtree(d, ignore_errors=True); d.mkdir(parents=True); proj = ROOT / f't_{who}' / 'godot-project'
    shutil.copy(pathlib.Path(__file__).parent / 't3d_time_probe.gd', proj); (proj / 't3d_time_probe.tscn').write_text(SCENE)
    env = dict(os.environ, APPDATA=str(d), LOCALAPPDATA=str(d), CARTALITH_CONFIG_PATH=str(d / 'config.cfg'))
    # The plain executable, not the console wrapper, so that the times and the memory are the process's own.
    exe = GODOT.replace('_console', ''); log = open(d / 'log.txt', 'w'); p = subprocess.Popen([exe, '--headless', '--path', str(proj), 't3d_time_probe.tscn', '--', mode], env=env, stdout=log, stderr=subprocess.STDOUT)
    seen, end = count('rustc.exe'), time.time() + 600
    while True:
        try: rc = p.wait(3); break
        except subprocess.TimeoutExpired:
            seen += count('rustc.exe')
            if time.time() > end: p.kill(); raise
    BUSY.append(seen + count('rustc.exe'))
    c, e, k, u = (wintypes.FILETIME() for _ in range(4)); ctypes.windll.kernel32.GetProcessTimes(int(p._handle), *map(ctypes.byref, (c, e, k, u)))
    m = PMC(); m.cb = ctypes.sizeof(m); assert ctypes.windll.psapi.GetProcessMemoryInfo(int(p._handle), ctypes.byref(m), m.cb)
    text = (d / 'log.txt').read_text(encoding='utf-8', errors='replace'); t = {a: float(b) for a, b in re.findall(r'^TIME (\S+) ([\d.]+)', text, re.M)}
    assert rc == 0 and t and 'ABORT' not in text, (who, rc, text[-1500:]); shutil.rmtree(d, ignore_errors=True)
    t['processor'] = sum(((f.dwHighDateTime << 32) + f.dwLowDateTime) / 1e4 for f in (k, u)); return t, m.peak_ws, m.peak_page
if part == 'mem':
    for mode in ('mem16', 'band16'):
        for r in range(N):
            for who in order[r % 3:] + order[:r % 3]:
                t, ws, pg = run(who, mode); print(f'{mode} {r} {who:6} peak working set {ws/2**20:8.1f} MB, peak committed {pg/2**20:8.1f} MB, {t[mode]:.0f} ms', flush=True)
    sys.exit()
T = {w: [] for w in order}; waited, r = 0, 0
while len(T['parent']) < N and r < 3 * N:
    free = 0
    while free < 10 and waited < 900: free = 0 if count('rustc.exe') else free + 2; time.sleep(2); waited += 2
    got = {}; BUSY.clear()
    for who in order[r % 3:] + order[:r % 3]: got[who], _, _ = run(who, 'time')
    for who, t in got.items(): print(r, 'no ' if any(BUSY) else 'yes', f'{who:6}', ' '.join(f'{k} {v:.0f}' for k, v in t.items()), flush=True)
    if not any(BUSY): [T[w].append(got[w]) for w in order]
    r += 1
N = len(T['parent']); print(f'{N} rounds count of {r} run; waited {waited} s for other compilers')
for k in T['parent'][0]:
    b = [x[k] for x in T['parent']]; line = f'{k:10} parent {st.median(b):8.1f} ms'
    for w in ('step', 'copy'):
        v = [x[k] for x in T[w]]; q = [y / x - 1 for x, y in zip(b, v)]
        line += f' | {w} {st.median(v):8.1f} ms, by pairs median {st.median(q)*100:+.1f} %, range {min(q)*100:+.1f} to {max(q)*100:+.1f}, slower in {sum(x > 0 for x in q)} of {N}'
    print(line, flush=True)
