"""OG-7's timing of C-2, for a QUIET machine. The two orders as two shipped-code binaries of the same test (`device_stage_bench`), one process a
run, the binaries alternating (r0 old new, new old r0, ...), so a drift of the machine falls on both alike.

  python -I quiet_time.py [runs, default 7] [--force]

Binaries, in C:/cw/c2v: r0.exe (R0's own), old.exe (this branch, switch off), new.exe (the same with switch_on.patch). They differ from the
committed code by one line of the bench: SNAP_NOICE=1 turns the ice off (r0.exe has not got it, so it sits that world out).
It first measures the machine for 5 s and refuses to start above 8 % CPU, or while a cargo, rustc or Godot runs, because the lane's own numbers were spoilt that way
(--force overrides). Every process prints one untimed warm-up and then two timed repetitions; about 25 minutes for 7 runs.
Judged by OG-7: the new TOTAL median against 1.10 x the greatest R0 TOTAL (old's where R0 has none), and against the old median."""
import ctypes, os, re, statistics as st, subprocess, sys, time
D = 'C:/cw/c2v/'; ARMS = ('r0', 'old', 'new')
WORLDS = {'region 800 km (bench world)': {}, 'planet 40 075 km': {'SNAP_WORLD': '1'}, 'region 800 km, ice off': {'SNAP_NOICE': '1'}}
RUNS = next((int(a) for a in sys.argv[1:] if a.isdigit()), 7)

def cpu(sec):
    def t():
        a = [ctypes.c_ulonglong() for _ in range(3)]; ctypes.windll.kernel32.GetSystemTimes(*map(ctypes.byref, a)); return [x.value for x in a]
    a = t(); time.sleep(sec); b = t(); idle, kern, user = (y - x for x, y in zip(a, b)); return 100 * (1 - idle / max(1, kern + user))

busy = [n for n in ('cargo.exe', 'rustc.exe', 'Godot') if n.lower() in subprocess.run(['tasklist'], capture_output=True, text=True).stdout.lower()]
load = cpu(5); print(f'machine: {load:.1f} % CPU over 5 s; running: {busy or "no build, no Godot"}', flush=True)
if (load > 8 or busy) and '--force' not in sys.argv: sys.exit('NOT QUIET: nothing was timed. Start it again when no other lane builds.')

def run(arm, env):
    r = subprocess.run([D + arm + '.exe', 'device_stage_bench', '--ignored', '--nocapture', '--test-threads', '1'], capture_output=True, text=True, encoding='utf-8', errors='replace',
                       env={**{k: v for k, v in os.environ.items() if not k.startswith('SNAP_')}, 'SNAP_REPS': '2', 'SNAP_WARM': '1', **env})
    assert r.returncode == 0, r.stdout[-1500:] + r.stderr[-1500:]
    total = [float(x) for x in re.findall(r'TOTAL rep=\d+ ([\d.]+) ms', r.stdout)]; assert len(total) == 2, r.stdout[-1500:]
    stage = {}
    for n, v in re.findall(r'STAGE rep=\d+ +(?:\d+|--) (.+?)\s+([\d.]+) ms', r.stdout): stage.setdefault(n.strip(), []).append(float(v))
    return total, stage, re.search(r'DIGEST.*', r.stdout)[0]

def line(v): return f'{st.median(v):8.0f} [{min(v):.0f}..{max(v):.0f}] n={len(v)}'
for name, env in WORLDS.items():
    arms = [a for a in ARMS if not ('SNAP_NOICE' in env and a == 'r0')]
    T = {a: [] for a in arms}; S = {a: {} for a in arms}; dig = {}
    for i in range(RUNS):
        for a in arms if i % 2 == 0 else arms[::-1]:
            t, s, dig[a] = run(a, env); T[a] += t
            for k, v in s.items(): S[a].setdefault(k, []).extend(v)
    print(f'\n== {name}')
    for a in arms: print(f'  {a:4} TOTAL ms {line(T[a])}   {dig[a][:70]}')
    for k in S['new']: print(f'      {k:24} old {line(S["old"].get(k, [float("nan")]))}   new {line(S["new"][k])}')
    base = 'r0' if 'r0' in arms else 'old'; lim = 1.10 * max(T[base]); m = st.median(T['new'])
    print(f'  new / old medians {m / st.median(T["old"]):.3f};  OG-7: new median {m:.0f} against 1.10 x the greatest {base} {lim:.0f}: {"WITHIN" if m <= lim else "OVER: back to the owner"}', flush=True)
print(f'\nmachine after: {cpu(5):.1f} % CPU')
