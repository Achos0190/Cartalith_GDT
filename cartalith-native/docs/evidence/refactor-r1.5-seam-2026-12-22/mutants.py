"""The seam fixes' mutants: exact literal, one occurrence, bytes restored in `finally` and hash checked; the control is green first.
  mutants.py <crates dir>      (CARGO_TARGET_DIR set; run with no other build of this tree)"""
import hashlib, re, subprocess, sys
R = sys.argv[1] + '/'
INF, TID, CIV, TOOLS, TER = 'cartalith-terrain/src/infer.rs', 'cartalith-climate/src/tides.rs', 'cartalith-civ/src/lib.rs', 'cartalith-civ/src/tools.rs', 'cartalith-terrain/src/lib.rs'
T = {'terrain': ['-p', 'cartalith-terrain', '--lib', 'infer'], 'climate': ['-p', 'cartalith-climate', '--lib', 'tides'], 'civ': ['-p', 'cartalith-civ', '--lib', 'seam'],
     'village': ['-p', 'cartalith-civ', '--test', 'civ_it', 'village_connect'], 'godot': ['-p', 'cartalith-godot', '--lib', 'never_leaves_its_row']}
M = [
 ('RX-07 one pair of passes, not repeated', INF, 'if !wrap || !fell {', 'if true || !fell {', 'terrain'),
 ('RX-07 no way west across the seam', INF, 'wrap.then(|| w - 1)', 'None', 'terrain'),
 ('RX-07 a map that does not wrap wraps', INF, 'wrap.then_some(0)', 'Some(0)', 'civ'),
 ('RX-07 the tide ignores its flag', TID, 'chamfer_dist(&land, gw, gh, p.wrap)', 'chamfer_dist(&land, gw, gh, false)', 'climate'),
 ('RX-07 copper ignores its flag', CIV, 'chamfer_dist(&cu_src, gw, gh, wrap)', 'chamfer_dist(&cu_src, gw, gh, false)', 'civ'),
 ('RX-07 water access ignores its flag', CIV, 'let d = chamfer_dist(&src, gw, gh, wrap);', 'let d = chamfer_dist(&src, gw, gh, false);', 'civ'),
 ('RX-07 ocean distance ignores its flag', CIV, '    chamfer_dist(&src, gw, gh, wrap)\n}', '    chamfer_dist(&src, gw, gh, false)\n}', 'civ'),
 ('RX-08 no slope west across the seam', CIV, '        } else if wrap {\n            field[i + gw - 1] as f64', '        } else if false {\n            field[i + gw - 1] as f64', 'civ'),
 ('RX-08 no slope east across the seam', CIV, '        } else if wrap {\n            field[i + 1 - gw] as f64', '        } else if false {\n            field[i + 1 - gw] as f64', 'civ'),
 ('RX-08 the land route grid ignores its flag', TOOLS, 'g.rh, ctx.sea, ctx.wrap_slope)', 'g.rh, ctx.sea, false)', 'civ'),
 ('RX-08 the golden path wraps with the world', TOOLS, 'g.rh, ctx.sea, ctx.wrap_slope)', 'g.rh, ctx.sea, ctx.world)', 'village'),
 ('FU-01 rem_euclid again', TER, '((fx % ww as f64) + ww as f64) % ww as f64', 'fx.rem_euclid(ww as f64)', 'godot'),
]
def run(k):
    r = subprocess.run(['cargo', 'test', '-q', '-j', '3', *T[k]], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    n = re.search(r'(\d+) passed; (\d+) failed', r.stdout)
    if not n: return 'BUILD_ERROR ' + '\n'.join(re.findall(r'(?m)^error.*', r.stderr)[:3])
    assert int(n[1]) + int(n[2]) > 0, k
    return sorted(set(re.findall(r"(?m)^thread '([^']+)'", r.stdout + r.stderr))) if int(n[2]) else []
for k in T:
    c = run(k); print('control', k, c, flush=True); assert c == []
for name, f, old, new, k in M:
    b = open(R + f, 'rb').read(); t = b.decode().replace('\r\n', '\n'); assert t.count(old) == 1, (name, t.count(old))
    try:
        open(R + f, 'wb').write(t.replace(old, new).encode()); r = run(k)
    finally: open(R + f, 'wb').write(b)
    assert hashlib.sha256(open(R + f, 'rb').read()).digest() == hashlib.sha256(b).digest()
    print('SURVIVED' if r == [] else 'KILLED' if isinstance(r, list) else r, '|', name, '|', r, flush=True)
