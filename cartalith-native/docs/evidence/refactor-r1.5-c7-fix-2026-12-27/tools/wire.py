"""The harness binary of C-7's fix (the check's wire.py, for K9 and K10): puts c7f.rs and its looks into the stages in, builds, and writes every source back in `finally`.
wire.py <exe out>   CARGO_TARGET_DIR must be set; no other cargo run on this tree."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.path.abspath(H + '/../../../..').replace('\\', '/'); C = R + '/crates/'
GOD, ENG, RELIEF, TAIL, KINDS, YOUNG = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-engine/src/lib.rs', C + 'cartalith-engine/src/stages/relief.rs', C + 'cartalith-engine/src/tails.rs', C + 'cartalith-terrain/src/volcano_kinds.rs', C + 'cartalith-terrain/src/young_cones.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, ENG, RELIEF, TAIL, KINDS, YOUNG)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b, n=1): assert cur[f].count(a) == n, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(ENG, 'pub mod staleness;\n', '''pub mod staleness;
pub static SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());
/// Bit 4: K7's ground replaced by GROUND, the land of the world that never had them. Bit 3: the young cones never stamped, on the sea level, top and curve of the world before it (EARLY, CURVE, FORCE).
pub static VAR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
pub static FORCE: std::sync::Mutex<(f64, f32)> = std::sync::Mutex::new((0.0, 0.0));
pub static EARLY: std::sync::Mutex<Option<f64>> = std::sync::Mutex::new(None);
pub static CURVE: std::sync::Mutex<Option<LandCurve>> = std::sync::Mutex::new(None);
pub static GROUND: std::sync::Mutex<Vec<f32>> = std::sync::Mutex::new(Vec::new());
pub(crate) fn var(b: u32) -> bool { VAR.load(std::sync::atomic::Ordering::Relaxed) & b != 0 }
pub(crate) fn see(k: &'static str, v: &[f32]) { SEEN.lock().unwrap().push((k, v.to_vec())); }
''')
sub(ENG, '    let mut volcano_trace = relief::volcanism(p, volc_count, &stress, &plate_id, &plates, &mut field, &mut volcanic_field);\n', '''    see("s8 in", &field);
    see("top", &[0.0]);
    let mut volcano_trace = relief::volcanism(p, volc_count, &stress, &plate_id, &plates, &mut field, &mut volcanic_field);
    see("s8 out", &field);
    if var(8) && let Some(t) = volcano_trace.as_mut() {
        // S8 again by the table's old rows alone: the young ones' height off the raw field (a top so high that it squeezes nothing), the marks taken anew.
        let s = cartalith_terrain::young_cones::Stamped { gw: p.gw, gh: p.gh, wrap: p.world && p.seam_fit, cell_km: p.map_width_km / p.gw as f64, top: 1e4, model: relief::edifice_model(p, || p.sea_level) };
        let rows = cartalith_terrain::young_cones::held_back(&t.edifices, None, &s);
        cartalith_terrain::young_cones::take_off(&mut field, &t.edifices, &rows, &s);
        // A summit crater already, so that S13 does not re-profile a cone that is not there.
        for &k in &rows { if t.edifices[k].kind == Some(cartalith_terrain::EdificeKind::Strato) { t.edifices[k].crater.get_or_insert((0.0135, 0.03)); } }
        volcanic_field.fill(0.0);
        for (k, e) in t.edifices.iter().enumerate().filter(|(k, _)| !rows.contains(k)) {
            if e.kind == Some(cartalith_terrain::EdificeKind::Cinder) && cartalith_terrain::cinder_floor_culled(s.cell_km) { continue; }
            let _ = k;
            for y in ((e.cy - e.r) as i64).max(0)..=((e.cy + e.r) as i64).min(p.gh as i64 - 1) { for at in (e.cx - e.r) as i64..=(e.cx + e.r) as i64 {
                let x = if s.wrap { at.rem_euclid(p.gw as i64) } else if at >= 0 && at < p.gw as i64 { at } else { continue };
                let t = (at as f64 - e.cx).hypot(y as f64 - e.cy) / e.r;
                if t <= 1.0 { let i = y as usize * p.gw + x as usize; volcanic_field[i] = volcanic_field[i].max(((1.0 - t) * (1.0 - e.age)) as f32); }
            } }
        }
    }
''')
sub(ENG, '    let raw_land = relief::land_before_ceiling(', '    let clock = std::time::Instant::now();\n    let raw_land = relief::land_before_ceiling(')
sub(ENG, '    let (world_top, early_sea) = relief::ceiling(p, &sea, &mut field);\n', '    see("k9 ms", &[clock.elapsed().as_secs_f32() * 1e3]);\n    see("ceiling in", &field);\n    let (world_top, early_sea) = relief::ceiling(p, &sea, &mut field);\n')
sub(ENG, '    let young_ground =\n', '    let clock = std::time::Instant::now();\n    let young_ground =\n')
K10 = '        relief::ground_under_young(p, sea_level, early_sea, world_top, raw_land, land_curve, volcano_trace.as_ref(), super_site.as_ref(), &field);\n'
sub(ENG, K10, K10 + '    see("k10 ms", &[clock.elapsed().as_secs_f32() * 1e3]);\n')
sub(ENG, '    let sea_level = relief::settle_sea_level(p, &sea, early_sea, &field);\n', '''    let sea_level = relief::settle_sea_level(p, &sea, early_sea, &field);
    let (sea_level, world_top) = if var(8) { *FORCE.lock().unwrap() } else { *FORCE.lock().unwrap() = (sea_level, world_top); (sea_level, world_top) };
    see("remap in", &field);
''')
sub(ENG, '    let (super_site, caldera_floors) = relief::old_volcano_kinds(\n', '    see("remap out", &field);\n    let (super_site, caldera_floors) = relief::old_volcano_kinds(\n')
sub(RELIEF, '    let world_top = under_top(p, early_sea, field);\n', '    let early_sea = if crate::var(8) { *crate::EARLY.lock().unwrap() } else { *crate::EARLY.lock().unwrap() = early_sea; early_sea };\n    let world_top = under_top(p, early_sea, field);\n')
sub(RELIEF, '        let fit = LandFit::Own { refit_free: p.hypsometry_kq && belt_drawn };\n', '        let fit = if crate::var(8) { LandFit::As(*crate::CURVE.lock().unwrap()) } else { LandFit::Own { refit_free: p.hypsometry_kq && belt_drawn } };\n')
sub(RELIEF, '    drop(belt_weight);\n', '    if !crate::var(8) { *crate::CURVE.lock().unwrap() = land_curve; }\n    drop(belt_weight);\n')
a = cur[TAIL].index('pub(crate) fn tail_causal('); head, body = cur[TAIL][:a], cur[TAIL][a:]
def tail(x, y):
    global body
    assert body.count(x) == 1, (body.count(x), x); body = body.replace(x, y)
K7 = '    let young = late::young_cones_off(p, s.world_top, s.young_ground, s.volcanic_field, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);\n'
tail(K7, '    crate::see("k7 in", &st.field);\n    let clock = std::time::Instant::now();\n' + K7 + '''    crate::see("k7 ms", &[clock.elapsed().as_secs_f32() * 1e3]);
    if crate::var(16) { st.field.copy_from_slice(&crate::GROUND.lock().unwrap()); }
    crate::see("k7 out", &st.field);
    crate::see("rows", &young.as_ref().map_or(vec![], |y| y.rows.iter().map(|&k| k as f32).collect::<Vec<_>>()));
    crate::see("rock", &young.as_ref().map_or(vec![], |y| y.rock.iter().map(|c| c.0 as f32).collect::<Vec<_>>()));
    crate::see("rain", &st.rainfall);
''')
tail('    passes::glacial_pass(\n', '    crate::see("ice in", &st.field);\n    passes::glacial_pass(\n')
tail('    // Its own flow, over the surface it is about to cut', '    crate::see("ice out", &st.field);\n    // Its own flow, over the surface it is about to cut')
K8 = '    late::young_cones_on(p, s.world_top, young, st.volcanoes.as_ref(), &mut st.geology, &mut st.field);\n'
tail(K8, '    crate::see("k8 in", &st.field);\n    let clock = std::time::Instant::now();\n' + K8 + '    crate::see("k8 ms", &[clock.elapsed().as_secs_f32() * 1e3]);\n' + '    crate::see("k8 out", &st.field);\n')
tail('    let open_sea = late::open_sea(', '    crate::see("pits", &st.field);\n    let open_sea = late::open_sea(')
tail('    late::supervolcano_row(', '    crate::see("breach", &st.field);\n    late::supervolcano_row(')
tail('    let vents = late::vent_ground(', '    crate::see("kinds", &st.field);\n    let vents = late::vent_ground(')
tail('    late::coast_hold(', '    crate::see("hold in", &st.field);\n    late::coast_hold(')
tail("    // Today's rivers, on the finished land", "    crate::see(\"hold out\", &st.field);\n    // Today's rivers, on the finished land")
cur[TAIL] = head + body
# V_FILL=<k>: a valley filled by up to k thicknesses (the shipped rule is 1; 0 is none).
sub(YOUNG, '            let valley = (shoulders.at(i) - g).min(add);\n', '            let valley = (shoulders.at(i) - g).min(add * fill);\n')
sub(YOUNG, '    for &k in which {\n        let e = &rows[k];\n        let shoulders', '    let fill = std::env::var("V_FILL").map_or(1.0, |v| v.parse().unwrap());\n    for &k in which {\n        let e = &rows[k];\n        let shoulders')
D = 'if want_dome && std::env::var_os("V_DOME").is_some() { println!("DOMESITE|{:.1},{:.1}|r {:.2} yr {:.0}|site {:.1},{:.1}|{}", p.cx, p.cy, p.r, p.years.unwrap_or(-1.0), sx, sy, '
sub(KINDS, '                tally(&mut rep, if in_grid(sx, sy, clear_r + 1.0) { MaarRefusal::SeaAtCentre } else { MaarRefusal::Edge });\n', '                ' + D + 'if in_grid(sx, sy, clear_r + 1.0) { "sea at centre" } else { "map edge" }); }\n                tally(&mut rep, if in_grid(sx, sy, clear_r + 1.0) { MaarRefusal::SeaAtCentre } else { MaarRefusal::Edge });\n')
sub(KINDS, '            if let Some(r) = bad {\n                tally(&mut rep, r);\n', '            ' + D + 'match bad { None => "taken", Some(MaarRefusal::RiverInCrater) => "river", Some(MaarRefusal::SeaInCrater) => "sea", Some(MaarRefusal::Summit) => "summit", _ => "other" }); }\n            if let Some(r) = bad {\n                tally(&mut rep, r);\n')
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/c7f.rs"]\nmod c7f;\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items():
        open(f, 'wb').write(b); assert open(f, 'rb').read() == b
