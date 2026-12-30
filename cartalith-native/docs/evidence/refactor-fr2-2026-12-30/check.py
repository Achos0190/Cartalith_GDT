"""Own recount of FR-2's load-bearing numbers. Reads text only. usage: python -I check.py <crates/cartalith-godot/src> [<godot-project dir>]"""
import os, re, sys

def blank(src):
    """Comments and string/char literal contents replaced by spaces; newlines kept, so offsets and lines hold."""
    out, i, n = list(src), 0, len(src)
    def wipe(a, b):
        for k in range(a, b):
            if out[k] != '\n':
                out[k] = ' '
    while i < n:
        c = src[i]
        if src.startswith('//', i):
            j = src.find('\n', i); j = n if j < 0 else j
            wipe(i, j); i = j
        elif src.startswith('/*', i):
            d, j = 1, i + 2
            while d and j < n:
                if src.startswith('/*', j): d += 1; j += 2
                elif src.startswith('*/', j): d -= 1; j += 2
                else: j += 1
            wipe(i, j); i = j
        elif (m := re.compile(r'b?r(#*)"').match(src, i)) and (i == 0 or not (src[i-1].isalnum() or src[i-1] == '_')):
            end = '"' + m.group(1)
            j = src.find(end, m.end()); wipe(m.end(), j); i = j + len(end)
        elif c == '"':
            j = i + 1
            while src[j] != '"':
                j += 2 if src[j] == '\\' else 1
            wipe(i + 1, j); i = j + 1
        elif c == "'" and (m := re.compile(r"'(\\.[^']*|[^\\'\n])'").match(src, i)):
            wipe(i + 1, m.end() - 1); i = m.end()
        else:
            i += 1
    return ''.join(out)

def close(s, i):
    """i is just past an opening brace; returns the offset just past its partner."""
    d = 1
    while d:
        d += (s[i] == '{') - (s[i] == '}')
        i += 1
    return i

root = sys.argv[1]
files = {}
for dp, _, fs in os.walk(root):
    for f in fs:
        if f.endswith('.rs'):
            p = os.path.join(dp, f)
            files[os.path.relpath(p, root).replace('\\', '/')] = blank(open(p, encoding='utf-8').read())

lib = files['lib.rs']
m = re.search(r'^struct WorldGen\s*\{', lib, re.M)
body = lib[m.end():close(lib, m.end()) - 1]
fields = dict((n, t.strip().rstrip(',')) for n, t in re.findall(r'^    (?:pub(?:\([^)]*\))?\s+)?(\w+)\s*:\s*(.+)$', body, re.M))
print('fields', len(fields))
print('Cell/RefCell fields', sum('Cell<' in t for t in fields.values()))

# methods of every `impl WorldGen`
meth = []
for fn, s in files.items():
    for im in re.finditer(r'^\s*impl\s+WorldGen\s*\{', s, re.M):
        a, b = im.end(), close(s, im.end()) - 1
        i = a
        attrs = ''
        while i < b:
            x = re.compile(r'\bfn\s+(\w+)|\{|;').search(s, i, b)
            if not x:
                break
            if x.group(0) == '{':          # a brace outside any fn (attribute args, const block)
                i = close(s, x.end()); continue
            if x.group(0) == ';':
                i = x.end(); attrs = ''; continue
            head = s[i:x.start()]
            brace = s.index('{', x.end())
            end = close(s, brace + 1)
            sig = s[x.start():brace]
            func = bool(re.search(r'#\[func\b', head))
            meth.append((fn, x.group(1), func, 'mut' if '&mut self' in sig else 'ref' if re.search(r'&self\b|\bself\b', sig) else 'none', s[brace + 1:end - 1]))
            i = end

F = [x for x in meth if x[2]]
named = lambda bod: set(re.findall(r'\bself\s*\.\s*(\w+)\b(?!\s*\()', bod)) & set(fields)
FN = [x for x in F if named(x[4])]
loc = lambda bod: sum(1 for l in bod.split('\n') if l.strip())
print('methods', len(meth), 'func', len(F), {r: sum(x[3] == r for x in F) for r in ('mut', 'ref', 'none')})
print('func naming a field', len(FN), 'code lines', sum(loc(x[4]) for x in FN), '| all func code lines', sum(loc(x[4]) for x in F))
sz = sorted(loc(x[4]) for x in F)

# the rows' fields (the files and words each row of the plan names)
ROWS = {
    'T5-b': 'civ_tools landmark_store landmark_user_names landmark_kind_overrides landmark_error landmark_refine_error name_styles',
    'T5-c': 'sculpt icons paint labels infra undo redo ledger anno_undo town_layouts town_rev town_relaying',
    'T5-e': 'asset_pack asset_library asset_store pack_epoch knowledge',
    'T5-d': 'travel_library bake bake_land urban_rules stretch_choices town_water_cache height_log route_join_ways snap_zoom',
}
rows = {w for v in ROWS.values() for w in v.split()}
assert rows <= set(fields), rows - set(fields)
godot = {n for n, t in fields.items() if re.search(r'\bGd<|\bBase<', t)}
glue = {n for n, t in fields.items() if any(g in t for g in ('bank_site::', 'city_state_bridge::', 'story_bridge::', 'context_pick_bridge::', 'regen_bridge::'))}
stay = godot | glue
assert not (stay & rows)
rest = [n for n in fields if n not in rows and n not in stay]
print('named by rows', len(rows), '| godot', len(godot), '| glue types', len(glue), '| stay', len(stay), '| named by no row', len(rest))
for n in rest:
    print('  REST', n, ':', ' '.join(fields[n].split()))

# start values
s = files['lib.rs']
raw = open(os.path.join(root, 'lib.rs'), encoding='utf-8').read()
a = s.index('fn init(base: Base<RefCounted>)')
o = s.index('Self {', s.index('{', a) + 1) + len('Self {')
e = close(s, o) - 1
depth, cur, parts, start = 0, o, [], o
for k in range(o, e):
    depth += (s[k] in '([{') - (s[k] in ')]}')
    if s[k] == ',' and not depth:
        parts.append(raw[start:k]); start = k + 1
inits = {}
for p in parts:
    p = '\n'.join(l for l in p.split('\n') if not l.strip().startswith('//')).strip()
    n, _, v = p.partition(':')
    inits[n.strip()] = v.strip() or n.strip()
print('init names', len(inits), 'missing', set(fields) - set(inits))
ZERO = re.compile(r'^(0|0\.0|false|None|Vec::new\(\)|String::new\(\)|Default::default\(\)|\[None; 15\]|[\w:]*(HashMap|BTreeMap)::new\(\)|[\w:]+::default\(\)|std::(cell::(Ref)?Cell|sync::(Arc|Mutex))::new\((0|0\.0|false|None|Vec::new\(\)|\(0, 0\)|\(0, 0, 0\.0\)|\(0, std::collections::HashMap::new\(\)\)|[\w:]*HashMap::new\(\)|[\w:]+::default\(\))\))$')
for n, v in inits.items():
    if n != 'base' and not ZERO.match(v):
        print('  INIT', n, '=', v)

strict = [x for x in F if set(re.findall(r'\bself\.(\w+)\b(?!\s*\()', x[4])) & set(fields)]
print('one-line `self.field` only:', len(strict), '| over lines only:', [x[1] for x in FN if x not in strict])

# The shell's direct engine calls (T6's row): `world_gen.<fn>(` outside engine_bridge.gd, probes left out.
if len(sys.argv) > 2:
    per = {}
    for dp, _, fs in os.walk(sys.argv[2]):
        rel = os.path.relpath(dp, sys.argv[2]).replace('\\', '/')
        if rel.startswith(('android', '.godot')):
            continue
        for f in fs:
            if not f.endswith('.gd') or f.startswith('_') or f == 'engine_bridge.gd':
                continue
            c = per.setdefault('shell' if rel.startswith('shell') else 'elsewhere', [0, 0, 0, 0])
            for l in open(os.path.join(dp, f), encoding='utf-8', errors='replace'):
                for mm in re.finditer(r'\bworld_gen\.(\w+)\(', l):
                    c[0] += 1
                    c[2 if l.strip().startswith('#') else 1 if mm.group(1) == 'has_method' else 3] += 1
    for k, (tot, hm, com, real) in sorted(per.items()):
        print('world_gen calls in', k, ': all', tot, '| has_method', hm, '| comment lines', com, '| real', real)
