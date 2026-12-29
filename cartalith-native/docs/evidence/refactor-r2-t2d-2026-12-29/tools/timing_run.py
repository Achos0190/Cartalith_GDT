"""T2-d's times: one world after another in the parent's test program, the step's, and a copy of the parent's, in turning order.
Release: the planet world of GT-time, 2048 cells wide, 5 worlds a program. Debug (opt-level 1, as `cargo build` makes the desktop library): 1024 cells, 3 worlds.
Printed: the civilisation pass alone (wall), the whole world (wall), the program's processor time, and the digests."""
import subprocess, os, re, statistics as st, ctypes, sys
from ctypes import wintypes
D = 'C:/cw/fx08c_t2d/bin/'; os.chdir('C:/cw/fx08c/cartalith-native/crates/cartalith-godot')
def run(exe, env):
    p = subprocess.Popen([D + exe, 'device_stage_bench', '--ignored', '--nocapture', '--test-threads', '1'], env=dict(os.environ, **env), stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    o = p.communicate()[0].decode(errors='replace')
    c, e, k, u = (wintypes.FILETIME() for _ in range(4)); ctypes.windll.kernel32.GetProcessTimes(int(p._handle), *map(ctypes.byref, (c, e, k, u)))
    s = lambda f: ((f.dwHighDateTime << 32) + f.dwLowDateTime) / 1e7
    assert p.returncode == 0, o[-800:]; return o, s(k) + s(u)
order = ['parent', 'step', 'control']
for prof, env, reps in (('release', {'SNAP_REPS': '5', 'SNAP_WORLD': 'world40k'}, 5), ('dev', {'SNAP_REPS': '3', 'SNAP_WARM': '0', 'SNAP_WORLD': 'world40k', 'SNAP_GW': '1024'}, 3)):
    if len(sys.argv) > 1 and prof not in sys.argv[1:]: continue
    civ, tot, cpu, dig = {}, {}, {}, set()
    for r in range(3):
        for n in order[r:] + order[:r]:
            o, c = run(f'{n}_{prof}.exe', env)
            t = [float(x) for x in re.findall(r'TOTAL rep=\d+\s+([\d.]+)', o)]; v = [float(x) for x in re.findall(r'STAGE rep=\d+ -- civilisation\s+([\d.]+) ms', o)]
            assert len(t) == reps and len(v) == reps, o[-1500:]
            dig |= set(re.findall(r'DIGEST (terrain=\S+ civ=\S+)', o)); tot.setdefault(n, []).extend(t); civ.setdefault(n, []).extend(v); cpu.setdefault(n, []).append(c)
            print(f'{prof} {n:8}{r+1}: civilisation median {st.median(v):7.0f} ms [{min(v):.0f}..{max(v):.0f}], world {st.median(t):7.0f} ms, processor {c:6.1f} s', flush=True)
    for w, f in ((f'civilisation, wall, median of {3*reps}, ms', lambda n: st.median(civ[n])), (f'civilisation, fastest of {3*reps}, ms', lambda n: min(civ[n])), (f'world, wall, median of {3*reps}, ms', lambda n: st.median(tot[n])), ('processor, median of 3 programs, s', lambda n: st.median(cpu[n]))):
        b = f('parent'); print(f'{prof}, {w}: ' + ', '.join(f'{n} {f(n):.1f} ({(f(n)/b-1)*100:+.1f} %)' for n in order), flush=True)
    print(f'{prof} digests:', dig, flush=True)
