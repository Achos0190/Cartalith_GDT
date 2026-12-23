"""Census of `impl WorldGen` for the T5 review (FABLE_REVIEW.md, point 1). Reads text only, builds nothing.

Usage: python -I worldgen_census.py <crates/cartalith-godot/src> [<_func_shape_list.txt>] [<godot-project dir>]

What it counts: every method inside every `impl WorldGen { .. }` block of the crate, whether it carries `#[func]`,
its receiver, its body's line count, which of the struct's fields it names as `self.<field>`, which other methods it
calls as `self.<name>(`, and how many Godot type words stand in its signature and body.

What it cannot see, so every number is a LOWER BOUND on coupling: a field reached through a local alias
(`let s = &*self;`), a macro that names a field, a helper handed `self` whole, braces inside string literals
(they shift a block's end), and methods not indented by exactly four spaces.
"""
import collections, os, re, statistics, sys

GODOT = re.compile(r'GString|VarDictionary|Variant|Packed\w+Array|Gd<|godot::|VarArray|\bArray<|Dictionary|vdict!|varray!|to_variant|StringName|Callable|base\(\)|base_mut\(\)')
root = sys.argv[1]
lib = open(os.path.join(root, 'lib.rs'), encoding='utf-8').read()

def block_end(src, i):
    d = 1
    while d and i < len(src):
        c = src[i]
        d += (c == '{') - (c == '}')
        i += 1
    return i

m = re.search(r'^struct WorldGen\s*\{', lib, re.M)
body = lib[m.end():block_end(lib, m.end())]
fields = re.findall(r'^    (?:pub(?:\([a-z]+\))?\s+)?([a-z_0-9]+)\s*:\s*([^\n]+)', body, re.M)
names = {n for n, _ in fields}
print('fields', len(fields), '| with a Godot type', sum(1 for _, t in fields if re.search(r'Gd<|Base<|godot', t)),
      '| RefCell or Cell', sum(1 for _, t in fields if 'Cell<' in t))

M = collections.namedtuple('M', 'file name func recv lines fields calls gd_sig gd_body')
out = []
for dp, _, fs in os.walk(root):
    for f in fs:
        if not f.endswith('.rs'):
            continue
        p = os.path.join(dp, f)
        src = open(p, encoding='utf-8').read()
        for mm in re.finditer(r'^impl WorldGen\s*\{', src, re.M):
            blk = src[mm.end():block_end(src, mm.end())]
            starts = list(re.finditer(r'^    (?:pub(?:\([a-z]+\))?\s+)?(?:const\s+)?fn ([a-z_0-9]+)', blk, re.M))
            for k, x in enumerate(starts):
                end = starts[k + 1].start() if k + 1 < len(starts) else len(blk)
                # attributes and docs: the contiguous `    #[`/`    ///` lines above
                above = blk[:x.start()].split('\n')[::-1][1:]
                attrs = []
                for line in above:
                    if line.startswith('    #[') or line.startswith('    //') or line.startswith('        ') and attrs:
                        attrs.append(line)
                    else:
                        break
                text = blk[x.start():end]
                cut = re.search(r'\{\s*\n|\{\s*$', text)
                sig, bod = (text[:cut.start()], text[cut.end():]) if cut else (text, '')
                bod = re.sub(r'//[^\n]*', '', bod)
                recv = 'mut' if '&mut self' in sig else 'ref' if 'self' in sig else 'none'
                out.append(M(os.path.relpath(p, root).replace('\\', '/'), x.group(1), any(a.startswith('    #[func') for a in attrs), recv,
                             bod.count('\n'), set(re.findall(r'self\.([a-z_0-9]+)\b(?!\s*\()', bod)) & names,
                             set(re.findall(r'self\.([a-z_0-9]+)\s*\(', bod)), len(GODOT.findall(sig)), len(GODOT.findall(bod))))

F = [a for a in out if a.func]
H = [a for a in out if not a.func]
L = lambda xs: sum(a.lines for a in xs)
print('methods', len(out), '| #[func]', len(F), L(F), 'lines | helpers', len(H), L(H), 'lines')
print('#[func] receivers: &mut', sum(a.recv == 'mut' for a in F), '&self', sum(a.recv == 'ref' for a in F), 'none', sum(a.recv == 'none' for a in F))
print('#[func] naming a field directly', sum(bool(a.fields) for a in F), L([a for a in F if a.fields]), 'lines')
print('#[func] with no Godot word in signature or body', sum(a.gd_sig + a.gd_body == 0 for a in F), L([a for a in F if a.gd_sig + a.gd_body == 0]), 'lines')
print('#[func] with no Godot word in the body', sum(a.gd_body == 0 for a in F), L([a for a in F if a.gd_body == 0]), 'lines')
print('helpers with no Godot word at all', sum(a.gd_sig + a.gd_body == 0 for a in H), L([a for a in H if a.gd_sig + a.gd_body == 0]), 'lines')
print('helpers with a Godot word', sum(a.gd_sig + a.gd_body > 0 for a in H), L([a for a in H if a.gd_sig + a.gd_body > 0]), 'lines')
hn = {a.name for a in H}
print('#[func] calling a helper', sum(bool(a.calls & hn) for a in F))
sz = sorted(a.lines for a in F)
print('#[func] body lines: median', statistics.median(sz), 'p90', sz[int(len(sz) * .9)], 'max', sz[-1])
fc = collections.Counter(u for a in out for u in a.fields)
print('fields by number of methods naming them:', fc.most_common(12))
dup = [n for n, c in collections.Counter(a.name for a in F).items() if c > 1]
print('#[func] names seen twice (parse check):', dup)

# Target B: which Godot-free helpers can really move. A helper stays if it names a field that stays (a Godot type, or a
# type defined in a glue file that stays), or calls -- directly or through other helpers -- a method that stays.
STAY_MODS = ('bank_site::', 'city_state_bridge::', 'story_bridge::', 'context_pick_bridge::', 'regen_bridge::')
stay_fields = {n for n, t in fields if re.search(r'Gd<|Base<|godot', t) or any(m in t for m in STAY_MODS)}
by = {a.name: a for a in out}
movable = {a.name for a in H if a.gd_sig + a.gd_body == 0 and not (a.fields & stay_fields)}
changed = True
while changed:
    changed = False
    for n in list(movable):
        for c in by[n].calls:
            if c in by and c not in movable:      # a method of WorldGen that stays (a #[func], or a helper that stays)
                movable.discard(n); changed = True; break
print('fields that stay on WorldGen', len(stay_fields), sorted(stay_fields))
print('helpers that can move under target B (closure)', len(movable), L([by[n] for n in movable]), 'lines')

if len(sys.argv) > 2:
    # rows: class<TAB>name<TAB>receiver<TAB>nargs<TAB>verdict<TAB>reason; only the called rows count as covered
    rows = [l.rstrip('\n').split('\t') for l in open(sys.argv[2], encoding='utf-8') if l.strip() and not l.startswith('#')]
    listed = {r[1] for r in rows if r[0] == 'WorldGen' and r[4] != 'exclude'}
    fn = {a.name for a in F}
    print('shape list rows', len(listed), '| of them WorldGen #[func]s', len(listed & fn))
    print('&mut self #[func]s in the shape list', sum(a.name in listed for a in F if a.recv == 'mut'))
    print('#[func]s outside the shape list', len(fn - listed), L([a for a in F if a.name not in listed]), 'lines')
if len(sys.argv) > 3:
    words = collections.Counter()
    probe = collections.Counter()
    for dp, _, fs in os.walk(sys.argv[3]):
        if '.godot' in dp or 'android' in dp:
            continue
        for f in fs:
            if f.endswith('.gd'):
                t = open(os.path.join(dp, f), encoding='utf-8', errors='replace').read()
                ws = set(re.findall(r'\b[a-z_][a-z_0-9]+\b', t))
                (probe if f.startswith('_') else words).update(ws)
    fn = {a.name for a in F}
    shell = {n for n in fn if n in words}
    pr = {n for n in fn if n in probe}
    print('#[func] names that occur as a word in a shell script', len(shell), '| in a probe script', len(pr), '| in neither', len(fn - shell - pr))
    if len(sys.argv) > 2:
        un = [a for a in F if a.name not in listed and a.name not in pr]
        print('#[func]s in neither the shape list nor any probe', len(un), L(un), 'lines; of them &mut self', sum(a.recv == 'mut' for a in un))
