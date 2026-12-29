"""T3-d's mutants, in an exported copy of the step's commit. usage: mutants.py <copy's cartalith-native> <target dir> [step|parent [numbers]]
Each: one literal that stands once in its file is changed, the tests that should see it run, the file is put back. The control runs before and after.
With `parent` the copy is of 19cc72c1a: the files stand in cartalith-godot there. Numbers: only those run (from 0).
A test program that runs for longer than LIMIT s hangs: that is red too; only the tree of the cargo started here is stopped."""
import os, pathlib, subprocess, sys
R = pathlib.Path(sys.argv[1]); PAR = sys.argv[3:4] == ['parent']; ONLY = [int(x) for x in sys.argv[4:]]; LIMIT = 90; env = dict(os.environ, CARGO_TARGET_DIR=sys.argv[2], CARGO_BUILD_JOBS='3'); env.pop('CARTALITH_CONFIG_PATH', None)
RE, GO = 'crates/cartalith-render/src/', 'crates/cartalith-godot/src/'; own = GO if PAR else RE; crate = 'cartalith-godot' if PAR else 'cartalith-render'
LIB = ['-p', crate, '--lib', '--', 'export_', 'atlas_fields']; ROCK = ['-p', 'cartalith-godot', '--lib', '--', 'rock_column']
LAY = ['-p', 'cartalith-engine', '--test', 'layering']; BAN = ['-p', 'cartalith-jsmath', '--test', 'std_maths_ban']; AF = GO + 'export_raster.rs' if PAR else RE + 'atlas_fields.rs'
M = [ # name, file, old, new, tests
 ('atlas: the forced lakes are not handed to the water', AF, 'gw, gh, sea, world, forced, ws.volcanoes', 'gw, gh, sea, world, None, ws.volcanoes', LIB),
 ('atlas: the older rock whatever the civilisation stood on', AF, 'civ_lithology(ws, sea, p.peak_m, rock_column)', 'civ_lithology(ws, sea, p.peak_m, false)', ROCK),
 ("atlas: the rebuilt river network, never the map's", AF, 'map_width_km, civ.map_rivers, map_net.as_ref()', 'map_width_km, false, map_net.as_ref()', LIB),
 ('session: a cancel does not wait for the thread that still renders', own + 'export_session.rs', 'return Err(STOPPING.into());', 'let _ = STOPPING;', LIB),
 ('session: the panic of the closer reads otherwise', own + 'export_session.rs', '"the export closer panicked"', '"the closer panicked"', LIB),
 ('tiles: the manifest gives the wrong tile width', own + 'export_raster_core.rs', 'tile_w: TILE_SIZE.min(w)', 'tile_w: TILE_SIZE', LIB),
 ("an export's fans under no look: none", own + 'export_raster_core.rs', 'let fans = if geom.is_some() { src.fans_under(own) }', 'let fans = if false { src.fans_under(own) }', LIB),
 ('a second copy of the session comes back to cartalith-godot', 'COPY', RE + 'export_session.rs', GO + 'export_session.rs', LAY),
 ('an export codec comes back to cartalith-godot', 'crates/cartalith-godot/Cargo.toml', '[dependencies]\n', '[dependencies]\ntiff = { version = "0.11.3", default-features = false, features = ["deflate"] }\n', LAY),
 ('the maths ban looks for the file in its old place', 'crates/cartalith-jsmath/tests/std_maths_ban.rs', '"cartalith-render/src/export_raster_core.rs"', '"cartalith-godot/src/export_raster_core.rs"', BAN),
]
def test(args):
    b = subprocess.run(['cargo', 'test', '-q', '--no-run', *(args[:args.index('--')] if '--' in args else args)], cwd=R, env=env, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if b.returncode: return 'BUILD_ERROR ' + next((l for l in b.stderr.splitlines() if l.startswith('error')), '')
    p = subprocess.Popen(['cargo', 'test', '-q', *args], cwd=R, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding='utf-8', errors='replace')
    try: o, _ = p.communicate(None, LIMIT)
    except subprocess.TimeoutExpired: subprocess.run(['taskkill', '/T', '/F', '/PID', str(p.pid)], capture_output=True); p.communicate(); return f'red   hangs (no end in {LIMIT} s; the control needs 5)'
    if 'could not compile' in o or 'error: failed to' in o: return 'BUILD_ERROR ' + next((l for l in o.splitlines() if l.startswith('error')), '')
    r = [l for l in o.splitlines() if l.startswith('test result')]; red = [l.split(' --- ')[0].strip() for l in o.splitlines() if l.endswith('--- FAILED')]
    assert r, o[-1500:]; return ('red   ' + ', '.join(red)) if p.returncode else 'SURVIVED ' + r[0]
def control(when):
    for a in ([LIB] if PAR else [LIB, ROCK, LAY, BAN]):
        r = test(a); print('control', when, ' '.join(a), r, flush=True); assert r.startswith('SURVIVED') and ' 0 passed' not in r
control('before')
for i, (name, f, a, b, t) in enumerate(M):
    if ONLY and i not in ONLY: continue
    if f == 'COPY':
        (R / b).write_bytes((R / a).read_bytes())
        try: print(f'{name}: {test(t)}', flush=True)
        finally: (R / b).unlink()
        continue
    p = R / f; old = p.read_bytes(); t0 = old.replace(b'\r\n', b'\n'); assert t0.count(a.encode()) == 1, (name, t0.count(a.encode()))
    try: p.write_bytes(t0.replace(a.encode(), b.encode())); print(f'{name}: {test(t)}', flush=True)
    finally: p.write_bytes(old)
control('after')
