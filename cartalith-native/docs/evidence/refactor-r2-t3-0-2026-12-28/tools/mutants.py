"""T3-0: the tests that read source text still read the code they guarded, now that parts of it stand in other files. Each mutant changes one place, the
named tests must turn red, and the file is put back. Then a control. usage: python -I mutants.py > mutants.txt, with CARGO_TARGET_DIR set"""
import re, subprocess, sys, pathlib
W = pathlib.Path(__file__).resolve().parents[4]
S = 'crates/cartalith-godot/src/'
E, C, R = S + 'export_raster.rs', S + 'export_raster_core.rs', S + 'river_stroke_core.rs'
LIB = ['-p', 'cartalith-godot', '--lib', '--']
BAN = ['-p', 'cartalith-jsmath', '--test', 'std_maths_ban']
LOOK = 'the_export_methods_never_reread_the_sessions_look'
M = [  # what, file, old, new, cargo test's arguments, the test that must turn red
 ('the WorldGen impl hands the fans the session look', E, 'self.export_river_fans(a)\n', 'let _ = a;\n        self.export_river_fans(&self.appearance())\n', LIB + [LOOK], LOOK),
 ('export_render_with shades under the session look', E, 'let shade = self.valley_shade_field(&appearance);', 'let shade = self.valley_shade_field(&self.appearance());', LIB + [LOOK], LOOK),
 ('export_snapshot_inputs shades under the session look', E, 'i.shade = self.valley_shade_field(&a);', 'i.shade = self.valley_shade_field(&self.appearance());', LIB + [LOOK], LOOK),
 ('export_render_with leaves the volcano colours out', E, '            ctx = ctx.with_volcanoes(vi);\n', '            let _ = vi;\n', LIB + ['the_screen_and_the_direct_export_attach_it'], 'the_screen_and_the_direct_export_attach_it'),
 ('the data maps choose their rock by something else', E, 'cartalith_civ::civ_lithology(ws, sea, p.peak_m, rock_column);', 'cartalith_civ::civ_lithology(ws, sea, p.peak_m, rock_column || p.world);', LIB + ['the_app_hands_on_the_rock'], 'the_app_hands_on_the_rock_of_its_open_civilisation'),
 ('a moved body asks for the drawn rock', C, 'let origin = |b: f64, c: f64|', 'let build_lithology = |x: f64| x;\n                let _ = build_lithology(1.0);\n                let origin = |b: f64, c: f64|', LIB + ['nothing_else_chooses'], 'nothing_else_chooses_a_civilisations_rock'),
 ('a moved body of the stroke calls the standard library\'s exp', R, 'let am = river_visibility(p.rank, px_per_cell);', 'let am = river_visibility(p.rank, px_per_cell) * 0.0f32.exp();', BAN, None),
 ('a moved body of the export calls the standard library\'s exp', C, 'let origin = |b: f64, c: f64|', 'let _ = 0.0f64.exp();\n                let origin = |b: f64, c: f64|', BAN, None),
 ('a band places its rivers one pixel off (moved test, moved body)', C, 'let at = (origin(r.bx, r.cx), origin(r.by, r.cy));', 'let at = (origin(r.bx, r.cx), origin(r.by, r.cy).saturating_sub(1));', LIB + ['band_identity_tests'], 'export_raster_core::band_identity_tests'),
 ('the stroke\'s floor is two pixels (moved test, moved body)', R, '(p.width_cells * k).max(MIN_STROKE_PX)', '(p.width_cells * k).max(MIN_STROKE_PX * 2.0)', LIB + ['river_stroke_core::tests'], 'river_stroke_core::tests'),
]
def test(args):
    p = subprocess.run(['cargo', 'test', *args], cwd=W, capture_output=True)
    t = (p.stdout + p.stderr).decode('utf-8', 'replace')
    if re.search(r'^error', t, re.M) and 'test result' not in t: raise SystemExit('does not compile:\n' + '\n'.join(re.findall(r'^error.*(?:\n.*){6}', t, re.M)[:3]))
    return sorted(set(re.findall(r'^test (\S+) \.\.\. FAILED', t, re.M))), re.findall(r'test result: .*?;.*?;', t)
bad = 0
for what, f, old, new, args, red in M:
    p = W / f; src = p.read_bytes(); eol = b'\r\n' if b'\r\n' in src else b'\n'
    o, n = (x.encode().replace(b'\n', eol) for x in (old, new))
    assert src.count(o) == 1, (what, src.count(o))
    try:
        p.write_bytes(src.replace(o, n)); fails, res = test(args)
    finally:
        p.write_bytes(src)
    ok = bool(fails) and (red is None or any(red in x for x in fails)); bad += not ok
    print(('RED   ' if ok else 'ALIVE ') + what + ' | ' + f.rsplit('/', 1)[1] + ' | ' + ', '.join(fails[:4]) + (f' and {len(fails) - 4} more' if len(fails) > 4 else ''), flush=True)
for args in (LIB + [LOOK, 'the_screen_and_the_direct_export_attach_it', 'the_app_hands_on', 'nothing_else_chooses', 'band_identity_tests', 'river_stroke_core::tests'], BAN):
    fails, res = test(args); bad += bool(fails); print('control', res, fails)
sys.exit(bad)
