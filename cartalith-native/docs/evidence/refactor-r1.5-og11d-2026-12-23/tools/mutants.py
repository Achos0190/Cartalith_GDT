"""The mutants of OG-11d, each put in, tested, taken out. mutants.py unit | probe <root> <older dll> <scratch>  (FROM, TO: only those)
`unit`: the unit tests of cartalith-civ and cartalith-godot. `probe`: what only a whole world shows, by og11d_probe.gd on a fresh library."""
import os, pathlib, shutil, subprocess, sys
N = pathlib.Path(__file__).resolve().parents[4]
C, G = N / 'crates/cartalith-civ/src/labels.rs', N / 'crates/cartalith-godot/src'
L = G / 'label_bridge/lake.rs'
UNIT = [
    (C, '    if wrap {\n        for y in 0..gh {', '    if false {\n        for y in 0..gh {'),
    (C, '    if wrap {\n        for y in 0..gh {', '    if true {\n        for y in 0..gh {'),
    (C, 'let size = |l: &[usize]| l.iter().map(|&c| acc[c].0).sum::<usize>();', 'let size = |l: &[usize]| l.iter().map(|&c| acc[c].0).max().unwrap_or(0);'),
    (C, 'take_while(|&&c| acc[c].0 >= floor).count().max(1)', 'count()'),
    (C, 'take_while(|&&c| acc[c].0 >= floor).count().max(1)', 'take_while(|&&c| acc[c].0 >= floor).count()'),
    (C, 'lake_of.iter_mut().filter(|l| **l == b).for_each(|l| *l = a);', 'lake_of[b] = a;'),
    (L, '.is_some_and(|c| body.binary_search(&c).is_ok());\n            let home', '.is_some();\n            let home'),
    (L, '.filter(|&i| self.water[i] == 2);', ';'),
    (L, 'if !l.is_lake(key) {', 'if false {'),
    (L, 'if !c.same_spot && o.quiet', 'if o.quiet'),
    (L, 'o.quiet.is_some_and(|q| l.holds(key, q))', 'false'),
    (L, 'o.quiet.is_some_and(|q| l.holds(key, q))', 'o.quiet.is_some()'),
    (L, '((!c.same_key, !c.same_spot, !typed(key, o), c.rank)', '((!c.same_key, false, !typed(key, o), c.rank)'),
    (L, '((!c.same_key, !c.same_spot, !typed(key, o), c.rank)', '((!c.same_key, !c.same_spot, false, c.rank)'),
    (L, '((!c.same_key, !c.same_spot, c.rank), c.row, *at)', '((!c.same_key, false, c.rank), c.row, *at)'),
    (L, 'l.locked.entry(key).or_insert(at);', 'l.locked.insert(key, at);'),
    (L, 'if !typed(key, o) {\n                now', 'if true {\n                now'),
    (L, 'if !typed(key, o) {\n                now', 'if false {\n                now'),
    (L, '.is_some_and(|(_, x, y)| spot(x, y) == spot(o.label.x, o.label.y)) {', '.is_none() {'),
    (L, 'if let Some(n) = l.other_parts(i)', 'if let Some(n) = Vec::<String>::new()'),
    (L, ' && Some(&o.label.name) == was.as_ref()', ''),
    (L, 'let sides: Vec<String> = parts.iter()', 'let sides: Vec<String> = parts.iter().take(0)'),
    (L, 'o.quiet = Some(at);', 'let _ = o;'),
    (L, 'if self.edit_of(key).is_some() {\n            self.overrides.insert', 'if false {\n            self.overrides.insert'),
    (L, 'Some(l) => l.locked.get(key).copied(),', 'Some(_) => self.style.locks.get(key).copied(),'),
    (G / 'regen_turn.rs', 'q.0 = self.x(q.0);', 'let _ = q;'),
    (G / 'project_bridge.rs', 'hidden: d.hidden, quiet: d.quiet }', 'hidden: d.hidden, quiet: None }'),
]
PROBE = [
    (G / 'project_bridge.rs', 'bridge.joined_lakes = doc.joined_lakes;', ''),
    (G / 'project_bridge.rs', ' || joined_lakes).then', ').then'),
    (G / 'regen_bridge.rs', 'l.joined_lakes = true;', 'let _ = l;'),
    (G / 'regen_turn.rs', 'e.joined_lakes = true;', ''),
    (G / 'label_bridge/auto.rs', 'Some(s) => b.rename_lake(key, &s),', 'Some(_) => {}'),
    (G / 'annotation_bridge.rs', 'l.settle_lakes();', ''),
    (G / 'regen_bridge.rs', 'rows.extend(self.waiting_lakes());\n            return', 'return'),
]
env = dict(os.environ)
def tests():
    red = ''
    for crate, f in (('cartalith-civ', 'labels'), ('cartalith-godot', 'label_bridge::lake')):
        out = subprocess.run(['cargo', 'test', '-j', '3', '-q', '-p', crate, '--lib', f], cwd=N, env=env, capture_output=True, text=True, encoding='utf-8', errors='replace')
        t = out.stdout + out.stderr
        if 'could not compile' in t: return 'DOES NOT COMPILE'
        assert 'test result' in t
        red = ', '.join(sorted({l.split(' --- ')[0].split('::')[-1] for l in t.splitlines() if l.endswith('--- FAILED')}))
        if red: break
    return 'red: ' + red if red else 'GREEN'
def probe(root, old, out):
    b = subprocess.run(['cargo', 'build', '-j', '3', '-q', '-p', 'cartalith-godot'], cwd=N, env=env, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if b.returncode: return 'DOES NOT COMPILE'
    dll = pathlib.Path(out) / 'mutant.dll'; dll.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(pathlib.Path(env['CARGO_TARGET_DIR']) / 'debug/cartalith_godot.dll', dll)
    subprocess.run(['sh', str(pathlib.Path(__file__).with_name('run_og11d.sh')), root, old, dll.as_posix(), out], env=env)
    log = (pathlib.Path(out) / 'check.log').read_text(encoding='utf-8', errors='replace')
    red = [l.split('FAIL: ')[1][:70] for l in log.splitlines() if 'FAIL: ' in l]
    return f'red: {len(red)} checks, first "{red[0]}"' if red else ('GREEN' if 'PASS' in log else 'red: stopped')
for path, a, b in (UNIT if sys.argv[1] == 'unit' else PROBE)[int(os.environ.get('FROM', 0)):int(os.environ.get('TO', 99))]:
    was = path.read_bytes(); s = was.decode('utf-8'); crlf = '\r\n' in s
    s = s.replace('\r\n', '\n'); assert s.count(a) == 1, (s.count(a), a)
    try:
        s = s.replace(a, b); path.write_bytes((s.replace('\n', '\r\n') if crlf else s).encode('utf-8'))
        r = tests() if sys.argv[1] == 'unit' else probe(*sys.argv[2:5])
    finally:
        path.write_bytes(was); os.utime(path)
    print(f'{r} | {path.name}: `{a.strip().splitlines()[0]}` -> `{b.strip().splitlines()[0] if b.strip() else "(gone)"}`', flush=True)
