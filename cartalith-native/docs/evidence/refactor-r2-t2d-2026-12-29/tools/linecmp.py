"""Second way of reading a move: every line that left against every line that came, after the path respelling and without indentation; what is left over is printed, with comment lines and their next code line checked in order."""
import subprocess, sys, re, collections
a, b = sys.argv[1], sys.argv[2]; T = 'C:/cw/fx08c'
g = lambda *x: subprocess.run(['git', '-C', T, *x], capture_output=True).stdout.decode('utf-8').replace('\r\n', '\n')
def norm(l):
    l = l.strip()
    if l.startswith('//'): return l
    for x, y in [(r'\bcartalith_civ::', 'crate::'), (r'\bsea_live_bridge::water_bodies_at', 'crate::water::water_bodies_at'), (r'\brender::LakeBalanceInputs', 'crate::water::LakeBalanceInputs'), (r'\bciv_roster_bridge::', 'faction_roster::'), (r'\bcartalith_engine::params::defaults', 'crate::params::defaults')]: l = re.sub(x, y, l)
    return re.sub(r'^pub(\(\w+\))? ', '', l)
out, into = [], []
for l in g('diff', '-U0', '--no-renames', a, b, '--', '*.rs').split('\n'):
    if l[:3] in ('---', '+++'): continue
    if l[:1] == '-' and l[1:].strip(): out.append(norm(l[1:]))
    if l[:1] == '+' and l[1:].strip(): into.append(norm(l[1:]))
A, B = collections.Counter(out), collections.Counter(into)
print(len(out), 'lines left,', len(into), 'came'); print('--- left only'); [print(n, l[:200]) for l, n in (A - B).items()]; print('--- came only'); [print(n, l[:200]) for l, n in (B - A).items()]
