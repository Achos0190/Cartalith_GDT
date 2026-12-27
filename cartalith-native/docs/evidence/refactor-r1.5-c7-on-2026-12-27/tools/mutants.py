"""C-7 on: one mutant a place of the switch-on; each must turn a test red.  mut_on.py   CARGO_TARGET_DIR must be set; no other cargo run on this tree.
The literal must occur once; the file's bytes are written back in `finally`. Prints `red` with the tests that failed, or SURVIVED."""
import os, re, subprocess
assert os.environ.get('CARGO_TARGET_DIR'); C = 'C:/cw/c5/cartalith-native/crates/cartalith-godot/src/'; P, X = C + 'params.rs', C + 'param_catalogue.rs'
K = '"volc.young_after_ice"'
M = [('the app default off', P, 'p.volc.young_after_ice = true;', 'p.volc.young_after_ice = false;'),
     ('not in R15_FIXES', P, re.compile(r'(pub const R15_FIXES[^\n]*), ' + re.escape(K)), r'\1'),
     ('offered', P, re.compile(r'(pub const NOT_OFFERED[^\n]*), ' + re.escape(K)), r'\1'),
     ('not in EXCLUDED', X, K, '"volc.nothing"'),
     ('the setter writes nothing', P, 'p.volc.young_after_ice = v != 0.0', '{ let _ = (p, v); }')]
for name, f, a, b in [('control', P, None, None)] + M:
    orig = open(f, 'rb').read(); s = orig.decode()
    try:
        if a is not None:
            n = len(a.findall(s)) if isinstance(a, re.Pattern) else s.count(a); assert n == 1, (name, n)
            open(f, 'wb').write((a.sub(b, s) if isinstance(a, re.Pattern) else s.replace(a, b)).encode())
        o = subprocess.run('cargo test -j 3 -p cartalith-godot --no-fail-fast --test params_mapping --test params_it --test resave_gate'.split(), cwd='C:/cw/c5/cartalith-native', capture_output=True, text=True, encoding='utf-8', errors='replace')
        t = o.stdout + o.stderr; red = sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED', t, re.M)))
        print(f'{name}: ' + ('does not build ' + ' '.join(re.findall(r'^error[^\n]*', t, re.M)[:2]) if 'could not compile' in t else 'red: ' + ', '.join(red) if red else 'green' if name == 'control' and not o.returncode else 'SURVIVED'), flush=True)
    finally: open(f, 'wb').write(orig)
