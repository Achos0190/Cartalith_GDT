"""T8's move check: compares the code lines (comments, doc lines and blanks dropped, whitespace collapsed) of the two old
functions with the new drivers and `stages/*.rs`, as multisets. Prints what is only in the old text and only in the new.
Usage: move_check.py <old lib.rs> <new lib.rs> <stages dir>. A body line that was rewritten shows up on both sides."""
import collections, glob, re, sys
def body(path, name):
    t = open(path, encoding='utf-8').read().replace('\r\n', '\n').split('\n')
    a = next(i for i, l in enumerate(t) if re.match(r'(pub(\(crate\))? )?fn %s\(' % name, l))
    b = next(i for i in range(a, len(t)) if t[i] == '}')
    return t[a:b + 1]
def code(lines):
    out = []
    for l in lines:
        l = re.sub(r'\s+', ' ', l.strip())
        if l and not l.startswith('//'): out.append(l)
    return out
F = ['generate_terrain_inner', 'tectonic_substrate']
old = collections.Counter(code(sum((body(sys.argv[1], f) for f in F), [])))
new = collections.Counter(code(sum((body(sys.argv[2], f) for f in F), []) + sum((open(p, encoding='utf-8').read().split('\n') for p in sorted(glob.glob(sys.argv[3] + '/*.rs'))), [])))
for title, d in (('only in the old functions', old - new), ('only in the new code', new - old)):
    print(f'## {title}: {sum(d.values())} lines')
    for l, c in d.items(): print(f'{c} x {l[:230]}')
