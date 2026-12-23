"""Takes the FHR2 and G1 rows printed with both switches on into `AT_CURRENT` and `G1_0`, each moved row saying what it was; asserts that every 800 km row stands
and that both switches off give the pins as they are; prints per column how many rows each switch moves.  rec.py <workspace> <run dir> [-w]"""
import re, sys
W, D = sys.argv[1] + '/crates/cartalith-godot/src/', sys.argv[2] + '/'
def rows(f, tag, n):
    t = open(f, encoding='utf-8', errors='replace').read(); o = {}
    for m in re.finditer(tag + r' \((\d+), (\d+), (\d+), ((?:0x[0-9a-f]{16}(?:, )?){' + str(n) + r'})\)', t): o[tuple(map(int, m.groups()[:3]))] = re.findall('0x[0-9a-f]{16}', m[4])
    assert len(o) == 20, (f, len(o)); return o
def go(path, const, tag, cols, base):
    arms = {a: rows(f'{D}{base}_{a}.txt', tag, len(cols)) for a in ('off', 'on', 's')}
    for i, c in enumerate(cols): print(f'{const:10} {c:12}', 'moved rows of 20:', {n: sum(arms[a][k][i] != arms['off'][k][i] for k in arms['off']) for n, a in (('both', 'on'), ('largest_sea_open alone', 's'))})
    b = open(W + path, 'rb').read(); s = b.decode().replace('\r\n', '\n'); i = s.index(f'const {const}: ['); j = s.index('\n];', i); out = []
    for l in s[i:j].split('\n'):
        m = re.match(r'    \((\d+), (\d+), (\d+), ((?:0x[0-9a-f]{16}(?:, )?)+)\),(.*)$', l)
        if m:
            k = tuple(map(int, m.groups()[:3])); old = re.findall('0x[0-9a-f]{16}', m[4]); new = arms['on'][k]
            assert old == arms['off'][k] and (k[1] != 800 or new == old), (const, k)
            was = ', '.join(f'{c} was {o}' for c, o, x in zip(cols, old, new) if o != x)
            if was: l = f'    ({k[0]}, {k[1]}, {k[2]}, {", ".join(new)}), // {was} before R1.5 LC-32 and OG-11 (2026-12-23);' + m[5].replace(' //', '', 1)
        out.append(l)
    if '-w' in sys.argv: open(W + path, 'wb').write((s[:i] + '\n'.join(out) + s[j:]).replace('\n', '\r\n' if b'\r\n' in b else '\n').encode())
go('fh_r2_baseline.rs', 'AT_CURRENT', 'FHR2', ['roster', 'relations', 'belief', 'urban'], 'fh')
go('g1_baseline.rs', 'G1_0', 'G1', ['governments', 'manpower'], 'g1')
for a in ('off', 'on', 's'):
    for m in re.finditer(r'EA (?:default|sweep).*', open(f'{D}g1_{a}.txt', encoding='utf-8', errors='replace').read()): print(a, m[0].strip())
