"""The checker's scratch library: the app's own, with the five switches read from V_ON (l h c f s) when a set of parameters is made and when a look is read, and, where V_CONES is set
("x,y,r;..." in cells), living stratocones there in place of the world's volcanoes when the crater rule builds its mask. dll.py <dll out>   CARGO_TARGET_DIR must be set."""
import os, shutil, subprocess, sys
R = 'C:/cw/sea/cartalith-native'; F, G = R + '/crates/cartalith-godot/src/params.rs', R + '/crates/cartalith-godot/src/lib.rs'
raw = {f: open(f, 'rb').read() for f in (F, G)}; cur = dict(raw)
def after(f, a, b): assert cur[f].count(a) == 1, (f, a, cur[f].count(a)); cur[f] = cur[f].replace(a, a + b)
after(F, b'    let mut p = WorldParams::defaults(0, 0, 0);', b"\r\n    let on = |k: char| std::env::var(\"V_ON\").is_ok_and(|v| v.contains(k));\r\n    (p.volc.height_limit, p.civ.crater_keep_out, p.volc.lava_course) = (on('h'), on('c'), on('l'));\r\n    p.sea_floor_earth = on('f');")
after(G, b'lake_inflow_fill: self.params.lake_inflow_fill, ..base };', b"\r\n        a.lava_style = f64::from(u8::from(std::env::var(\"V_ON\").is_ok_and(|v| v.contains('s'))));")
after(G, b'    let volcanoes = ws.volcanoes.as_deref()?;', b'''
    let set: Option<Vec<cartalith_terrain::PlacedEdifice>> = std::env::var("V_CONES").ok().filter(|v| !v.is_empty()).map(|v| v.split(';').map(|c| { let n: Vec<f64> = c.split(',').map(|x| x.parse().unwrap()).collect();
        cartalith_terrain::PlacedEdifice { setting: cartalith_terrain::VolcanicSetting::Arc, cx: n[0], cy: n[1], r: n[2], h: 0.1, kind: Some(cartalith_terrain::EdificeKind::Strato), age: 0.0, years: Some(20.0), crater: Some((0.1, 0.25)), rift_bearing: None } }).collect());
    if set.is_some() { eprintln!("V_CONES read, {} cones", set.as_ref().unwrap().len()); }
    let volcanoes = set.as_deref().unwrap_or(volcanoes);''')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
if "--cut" in sys.argv:  # both untested wires cut: the screen asks only for Satellite relief, a recovery run bars nothing
    a, b = b"if !appearance.reads_volcanoes() {\r\n            return None;", b"if appearance.volcano_look <= 0.0 {\r\n            return None;"; assert cur[G].count(a) == 1; cur[G] = cur[G].replace(a, b)
    a = b"let barred = (found_on && self.params.civ.crater_keep_out)"; assert cur[G].count(a) == 1; cur[G] = cur[G].replace(a, b"let barred = (found_on && false)")
try:
    for f, b in cur.items(): open(f, 'wb').write(b)
    r = subprocess.run(['cargo', 'build', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print(r.stderr[-5000:]); sys.exit(1)
    shutil.copy2(os.environ['CARGO_TARGET_DIR'] + '/quick/cartalith_godot.dll', sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in raw.items(): open(f, 'wb').write(b); assert open(f, 'rb').read() == b
