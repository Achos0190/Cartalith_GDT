"""T3-0: compare the two folders that live.sh wrote. Every file byte for byte; the probe's logs without their times. usage: live_cmp.py <out>"""
import hashlib, pathlib, re, sys
root = pathlib.Path(sys.argv[1]); sub = 'appdata/Godot/app_userdata/Cartalith gate'
def files(side):
    b = root / side / sub
    return {str(p.relative_to(b)).replace('\\', '/'): p for d in ('_exportoptions_probe', 't30_live') for p in (b / d).rglob('*') if p.is_file()}
a, b = files('parent'), files('step')
sha = lambda p: hashlib.sha256(p.read_bytes()).hexdigest()
bad = sorted(set(a) ^ set(b)); total = 0; whole = hashlib.sha256()
for k in sorted(set(a) & set(b)):
    x, y = sha(a[k]), sha(b[k]); n = a[k].stat().st_size; total += n; whole.update((k + x).encode())
    if x != y: bad.append(k)
    if n > 0: print(f'{"equal" if x == y else "DIFFERS"} {x[:16]} {n:>11} {k}')
    else: bad.append(k + ' is empty'); print('EMPTY', k)
clean = lambda s: [re.sub(r'\d+(\.\d+)? ?(ms|s)\b|(parent|step)', '#', l) for l in s.splitlines() if 'cartalith-gen]' not in l and 'scratch:' not in l]
for f in ('_exportoptions_probe.log', 't30_live_probe.log'):
    x, y = (clean((root / s / f).read_text(encoding='utf-8', errors='replace')) for s in ('parent', 'step'))
    d = [(i, j) for i, j in zip(x, y) if i != j]; print(f, len(x), 'and', len(y), 'lines,', len(d), 'differ'); [print('   ', i, '|', j) for i, j in d[:8]]
print(f'{len(a)} files on the parent, {len(b)} on the step, {total} bytes, digest {whole.hexdigest()[:16]}: {"ALL EQUAL" if not bad and a else "NOT EQUAL " + str(bad)}')
sys.exit(bool(bad) or not a)
