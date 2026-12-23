"""The rest of the mutants of OG-11d's second form from one build: each sits behind a number that the environment variable MU names.
mutants_one_build.py <root> <older dll> <scratch> [numbers]. The sources are put back at the end, whatever happens."""
import os, pathlib, shutil, subprocess, sys
N = pathlib.Path(__file__).resolve().parents[4]
G = N / 'crates/cartalith-godot/src'
L, M = G / 'label_bridge/lake.rs', 'crate::label_bridge::mu'
EDITS = [  # file, text, text with the mutant, what it is
    (L, 'if lake_key(key).is_some_and(|(_, x, y)| spot(x, y) == spot(o.label.x, o.label.y)) {', 'if !MU(1) && lake_key(key).is_some_and(|(_, x, y)| spot(x, y) == spot(o.label.x, o.label.y)) {', 'an unmoved label keeps its old place'),
    (L, 'if let Some(n) = l.other_parts(i)', 'if !MU(2) && let Some(n) = l.other_parts(i)', 'the name of the other side is not shown'),
    (L, 'Some(&o.label.name) == was.as_ref()', '(MU(3) || Some(&o.label.name) == was.as_ref())', 'a rename takes a side named apart along'),
    (L, 'let sides: Vec<String> = parts.iter()', 'let sides: Vec<String> = parts.iter().take(if MU(4) { 0 } else { 99 })', 'Reset leaves the name on the other side'),
    (L, 'o.quiet = Some(at);', 'o.quiet = (!MU(5)).then_some(at);', 'Reset does not mark a waiting edit'),
    (L, 'if self.edit_of(key).is_some() {', 'if !MU(6) && self.edit_of(key).is_some() {', 'Reset of one side shows the name of the other'),
    (L, 'Some(l) => l.locked.get(key).copied(),', 'Some(l) => if MU(7) { self.style.locks.get(key).copied() } else { l.locked.get(key).copied() },', 'a lock is read by its stored key'),
    (G / 'regen_turn.rs', 'q.0 = self.x(q.0);', 'q.0 = if MU(8) { q.0 } else { self.x(q.0) };', 'the mark of a Reset does not turn'),
    (G / 'project_bridge.rs', 'quiet: d.quiet }', 'quiet: d.quiet.filter(|_| !MU(9)) }', 'the mark of a Reset is not read back'),
    (G / 'project_bridge.rs', 'bridge.joined_lakes = doc.joined_lakes;', 'bridge.joined_lakes = MU(10) || doc.joined_lakes;', 'an older project is counted the new way'),
    (G / 'project_bridge.rs', ' || joined_lakes).then', ' || (joined_lakes && !MU(11))).then', 'the count is saved only beside other labels'),
    (G / 'regen_bridge.rs', 'l.joined_lakes = true;', 'l.joined_lakes |= !MU(12);', 'a regenerate keeps the older count'),
    (G / 'regen_turn.rs', 'e.joined_lakes = true;', 'e.joined_lakes |= !MU(13);', 'a turn keeps the older count'),
    (G / 'label_bridge/auto.rs', 'Some(s) => b.rename_lake(key, &s),', 'Some(s) => if !MU(14) { b.rename_lake(key, &s) },', 'a rename in the app does nothing'),
    (G / 'annotation_bridge.rs', 'l.settle_lakes();', 'if !MU(15) { l.settle_lakes(); }', 'an undo is not seen on the labels'),
    (G / 'regen_bridge.rs', 'rows.extend(self.waiting_lakes());\n            return', 'if !MU(16) { rows.extend(self.waiting_lakes()); }\n            return', 'no waiting list after a turn'),
]
MUFN = '\n/// Whether mutant `n` is on.\npub(crate) fn mu(n: usize) -> bool {\n    std::env::var("MU").is_ok_and(|v| v == n.to_string())\n}\n'
root, old, out = sys.argv[1:4]
env, was = dict(os.environ), {}
def go(*a, **k): return subprocess.run(a, cwd=N, capture_output=True, text=True, encoding='utf-8', errors='replace', **k)
try:
    for p in {e[0] for e in EDITS} | {G / 'label_bridge.rs'}:
        was[p] = p.read_bytes()
    text = {p: b.decode('utf-8').replace('\r\n', '\n') for p, b in was.items()}
    for p, a, b, _ in EDITS:
        assert text[p].count(a) == 1, (text[p].count(a), a)
        text[p] = text[p].replace(a, b.replace('MU(', M + '('))
    text[G / 'label_bridge.rs'] += MUFN
    for p, t in text.items():
        p.write_text(t, encoding='utf-8', newline='\n')
    t = go('cargo', 'test', '-j', '3', '-p', 'cartalith-godot', '--lib', '--no-run', env=env)
    b = go('cargo', 'build', '-j', '3', '-p', 'cartalith-godot', env=env)
    assert t.returncode == 0 and b.returncode == 0, (t.stderr + b.stderr)[-3000:]
    exe = N / t.stderr.split('Executable unittests src\\lib.rs (')[1].split(')')[0]
    dll = pathlib.Path(out) / 'mutants.dll'
    dll.parent.mkdir(parents=True, exist_ok=True)
    shutil.copy(pathlib.Path(env['CARGO_TARGET_DIR']) / 'debug/cartalith_godot.dll', dll)
finally:
    for p, b in was.items():
        p.write_bytes(b)
        os.utime(p)
for n in [int(x) for x in sys.argv[4:]] or range(len(EDITS) + 1):
    e = {**env, 'MU': str(n)}
    r = go(str(exe), '-q', 'label_bridge::lake', env=e).stdout
    red = sorted({l.split(' --- ')[0].split('::')[-1] for l in r.splitlines() if l.endswith('--- FAILED')})
    if not red and n in (0, 10, 11, 12, 13, 14, 15, 16):
        go('sh', str(pathlib.Path(__file__).with_name('run_og11d.sh')), root, old, dll.as_posix(), out, env=e)
        log = (pathlib.Path(out) / 'check.log').read_text(encoding='utf-8', errors='replace')
        red = ['og11d_probe: ' + l.split('FAIL: ')[1][:80] for l in log.splitlines() if 'FAIL: ' in l][:1] or ([] if 'PASS' in log else ['og11d_probe stopped'])
    print(('red: ' + ', '.join(red) if red else 'GREEN') + ' | ' + (f'{n}: {EDITS[n - 1][3]}' if n else 'none on, the control'), flush=True)
