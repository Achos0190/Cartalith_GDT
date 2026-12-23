"""C-9's measuring binary: the snapshots of the cells the collapse (S13) and the ice (S20b) take below the sea, an arm that lets the ice through the hold (C9_ICE),
and `c9.rs`. Quick profile. Restores every source in `finally`.  wire.py <workspace> <out .exe|.dll>. The .dll is the library for the pictures: the switch from the environment (C9_ON)."""
import os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]; H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
E, R, P, L, G, PA = (W + 'crates/' + x for x in ('cartalith-engine/src/lib.rs', 'cartalith-engine/src/stages/relief.rs', 'cartalith-engine/src/stages/passes.rs', 'cartalith-engine/src/stages/late.rs', 'cartalith-godot/src/lib.rs', 'cartalith-godot/src/params.rs'))
orig = {f: open(f, 'rb').read() for f in (E, R, P, L, G, PA)}
def put(f, *ps):
    t = open(f, 'rb').read().decode().replace('\r\n', '\n')
    for a, b in ps: assert t.count(a) == 1, (f, t.count(a), a); t = t.replace(a, b)
    open(f, 'wb').write(t.replace('\n', '\r\n' if b'\r\n' in orig[f] else '\n').encode())
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    if OUT.endswith('.dll'):
        put(PA, ('    p.largest_sea_open = true;\n', '    p.largest_sea_open = true;\n    p.collapse_below_sea = std::env::var("C9_ON").is_ok();\n'))
        cmd = ['cargo', 'build', '-j', '3', *Q, '-p', 'cartalith-godot']
    else:
        open(E, 'ab').write(b"/// Measuring only: (cell, height before, height after) of land taken below the sea.\npub static C9_SUNK: std::sync::Mutex<Vec<(usize, f32, f32)>> = std::sync::Mutex::new(Vec::new());\npub static C9_ICED: std::sync::Mutex<Vec<(usize, f32, f32)>> = std::sync::Mutex::new(Vec::new());\n")
        put(R, ('    let mut super_site: Option<cartalith_terrain::volcano_kinds::SuperSite> = None;\n', '    let mut super_site: Option<cartalith_terrain::volcano_kinds::SuperSite> = None;\n    let c9_was = field.to_vec();\n'),
               ('    if let (Some(before), Some(t)) = (before,', '    crate::C9_SUNK.lock().unwrap().extend((0..field.len()).filter(|&i| c9_was[i] as f64 > sea_level && field[i] as f64 <= sea_level).map(|i| (i, c9_was[i], field[i])));\n    if let (Some(before), Some(t)) = (before,'))
        put(P, ('    if here.0 && q.glacial {\n        rock.glacial(', '    let c9_was = field.clone();\n    if here.0 && q.glacial {\n        rock.glacial('),
               ('    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20b glacial"', '    crate::C9_ICED.lock().unwrap().extend((0..field.len()).filter(|&i| c9_was[i] as f64 > sea_level && field[i] as f64 <= sea_level).map(|i| (i, c9_was[i], field[i])));\n    cartalith_terrain::stage_trace!("generate_terrain_inner", "S20b glacial"'))
        put(L, ('        for (h, _) in field.iter_mut().zip(&land).filter(|(h, l)| **l && **h as f64 <= sea_level) {', '        let mut land = land;\n        if std::env::var("C9_ICE").is_ok() { for c in crate::C9_ICED.lock().unwrap().iter() { land[c.0] = false; } }\n        for (h, _) in field.iter_mut().zip(&land).filter(|(h, l)| **l && **h as f64 <= sea_level) {'))
        open(G, 'ab').write(f'\n#[cfg(test)]\n#[path = "{H}/c9.rs"]\nmod c9;\n'.encode())
        cmd = ['cargo', 'test', '-j', '3', *Q, '-p', 'cartalith-godot', '--lib', '--no-run']
    r = subprocess.run(cmd, cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:7000] or r.stderr[-2000:]); sys.exit(1)
    exe = os.environ['CARGO_TARGET_DIR'] + '/quick/cartalith_godot.dll' if OUT.endswith('.dll') else re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]
    shutil.copy2(exe if os.path.isabs(exe) else W + exe, OUT); print('built', OUT)
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
