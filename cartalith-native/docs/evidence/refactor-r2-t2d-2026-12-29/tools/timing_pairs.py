"""T2-d's release times again, in short turns: one planet world a program, parent, step and a copy of the parent in a rotating order, so that load from
other work falls on all three alike. Each round gives step/parent and control/parent; printed are the median ratio and how many rounds were slower."""
import subprocess, os, re, statistics as st, ctypes, sys
from ctypes import wintypes
D = 'C:/cw/fx08c_t2d/bin/'; os.chdir('C:/cw/fx08c/cartalith-native/crates/cartalith-godot'); N = int(sys.argv[1]); order = ['parent', 'step', 'control']
env = dict(os.environ, SNAP_REPS='2', SNAP_WORLD='world40k')
def run(n):
    p = subprocess.Popen([D + n + '_release.exe', 'device_stage_bench', '--ignored', '--nocapture', '--test-threads', '1'], env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
    o = p.communicate()[0].decode(errors='replace'); c, e, k, u = (wintypes.FILETIME() for _ in range(4)); ctypes.windll.kernel32.GetProcessTimes(int(p._handle), *map(ctypes.byref, (c, e, k, u)))
    assert p.returncode == 0, o[-800:]
    civ = min(float(x) for x in re.findall(r'STAGE rep=\d+ -- civilisation\s+([\d.]+) ms', o)); tot = min(float(x) for x in re.findall(r'TOTAL rep=\d+\s+([\d.]+)', o))
    return dict(civ=civ, other=tot - civ, world=tot, cpu=sum(((f.dwHighDateTime << 32) + f.dwLowDateTime) / 1e7 for f in (k, u)))
R = []
for r in range(N):
    R.append({n: run(n) for n in order[r % 3:] + order[:r % 3]}); print(r + 1, ' '.join(f'{n} civ {R[-1][n]["civ"]:.0f} world {R[-1][n]["world"]:.0f} cpu {R[-1][n]["cpu"]:.1f};' for n in order), flush=True)
for m in ('civ', 'other', 'world', 'cpu'):
    for n in ('step', 'control'):
        q = [x[n][m] / x['parent'][m] - 1 for x in R]; print(f'{m:6}{n:8} to parent: median {st.median(q)*100:+.2f} %, middle half {st.quantiles(q, n=4)[0]*100:+.2f}..{st.quantiles(q, n=4)[2]*100:+.2f} %, slower in {sum(x > 0 for x in q)} of {N}; medians {st.median(x[n][m] for x in R):.1f} / {st.median(x["parent"][m] for x in R):.1f}', flush=True)
