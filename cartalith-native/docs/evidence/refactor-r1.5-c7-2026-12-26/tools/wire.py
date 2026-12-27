"""C-7's harness binary: c7w.rs and a look into K7, K8 and the ice put in, built, and every source written back in `finally`.   wire.py <exe out>   CARGO_TARGET_DIR must be set."""
import os, re, shutil, subprocess, sys
assert os.environ.get('CARGO_TARGET_DIR')
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = (os.environ.get('C7_ROOT') or os.path.abspath(H + '/../../../..')).replace('\\', '/'); C = R + '/crates/'
GOD, ENG, LATE, PASS = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-engine/src/lib.rs', C + 'cartalith-engine/src/stages/late.rs', C + 'cartalith-engine/src/stages/passes.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, ENG, LATE, PASS)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
sub(ENG, 'pub mod staleness;\n', 'pub mod staleness;\npub static SEEN: std::sync::Mutex<Vec<(&str, Vec<f32>)>> = std::sync::Mutex::new(Vec::new());\npub(crate) fn see(k: &\'static str, v: &[f32]) { SEEN.lock().unwrap().push((k, v.to_vec())); }\n')
sub(LATE, '    let s = stamped(p, world_top);\n', '    let clock = std::time::Instant::now();\n    let s = stamped(p, world_top);\n')
sub(LATE, '    young_cones::take_off(field, table, &rows, &s);\n', '    let t = clock.elapsed();\n    crate::see("rows", &rows.iter().map(|&k| k as f32).collect::<Vec<_>>());\n    crate::see("rock", &rock.iter().map(|c| c.0 as f32).collect::<Vec<_>>());\n    crate::see("k7 in", field);\n    let clock = std::time::Instant::now();\n    young_cones::take_off(field, table, &rows, &s);\n    let t = t + clock.elapsed();\n    crate::see("k7 out", field);\n')
sub(LATE, '    Some(YoungCones { rows, rock })\n', '    *MS.lock().unwrap() = t.as_secs_f32() * 1e3;\n    Some(YoungCones { rows, rock })\n')
sub(LATE, '    let ground: Vec<f32> = young.rock.iter()', '    crate::see("k8 in", field);\n    let clock = std::time::Instant::now();\n    let ground: Vec<f32> = young.rock.iter()')
sub(LATE, '    young_cones::lay_down(field, table, &young.rows, &stamped(p, world_top));\n', '    young_cones::lay_down(field, table, &young.rows, &stamped(p, world_top));\n    crate::see("ms", &[*MS.lock().unwrap(), clock.elapsed().as_secs_f32() * 1e3]);\n    crate::see("k8 out", field);\n')
sub(LATE, '/// **K7, the young cones off**', 'static MS: std::sync::Mutex<f32> = std::sync::Mutex::new(0.0);\n/// **K7, the young cones off**')
sub(LATE, '        cartalith_terrain::volcano_kinds::late_kinds(which,', '        crate::see("k2", &chan.map_or(vec![], |c| c.iter().map(|&v| f32::from(v)).collect::<Vec<_>>()));\n        let r = cartalith_terrain::volcano_kinds::late_kinds(which,')
sub(LATE, 'm_per_unit, world_top);\n    }\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23b', 'm_per_unit, world_top);\n        crate::see("late", &[r.domes as f32, r.refused_site as f32]);\n    }\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S23b')
sub(PASS, '    if here.0 && q.glacial {\n        rock.glacial(geology, resistance_field, field, temperature, gw, gh, sea_level, world, p);\n    }\n', '    if here.0 && q.glacial {\n        crate::see("ice in", field);\n        rock.glacial(geology, resistance_field, field, temperature, gw, gh, sea_level, world, p);\n        crate::see("ice out", field);\n    }\n')
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{H}/c7w.rs"]\nmod c7w;\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    e = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]; shutil.copy2(e if ':' in e else R + '/' + e, sys.argv[1]); print('built', sys.argv[1])
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
