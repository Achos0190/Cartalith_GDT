"""C-9 verifier, item 5: patch `glacial_pass` to print what the ice itself takes below the sea, wire `c9v_common` + `c9v_ice`, build, restore both files in `finally`.
usage: wire_ice.py <workspace> <out.exe>"""
import os, re, shutil, subprocess, sys
W, OUT = sys.argv[1] + '/', sys.argv[2]
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/')
G, P = W + 'crates/cartalith-godot/src/lib.rs', W + 'crates/cartalith-engine/src/stages/passes.rs'
og, op = open(G, 'rb').read(), open(P, 'rb').read()
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    s = op.decode('utf-8'); nl = '\r\n' if '\r\n' in s else '\n'
    a = '    if here.0 && q.glacial {' + nl + '        rock.glacial(geology, resistance_field, field, temperature, gw, gh, sea_level, world, p);' + nl + '    }'
    assert s.count(a) == 1
    b = ('    let c9v_was = field.to_vec();' + nl + a + nl +
         '    if here.0 && q.glacial {' + nl +
         '        let m = p.peak_m / (1.0 - sea_level);' + nl +
         '        let took: Vec<f64> = (0..field.len()).filter(|&i| f64::from(c9v_was[i]) > sea_level && f64::from(field[i]) <= sea_level).map(|i| (sea_level - f64::from(field[i])) * m).collect();' + nl +
         '        let low = (0..field.len()).filter(|&i| field[i] < c9v_was[i]).count();' + nl +
         '        let landlow = (0..field.len()).filter(|&i| f64::from(c9v_was[i]) > sea_level && field[i] < c9v_was[i]).count();' + nl +
         '        eprintln!("C9V|ICEPASS|land cells lowered {landlow}|any cell lowered {low}|land taken to or under the sea {}|deepest below the sea {:.1} m", took.len(), took.iter().cloned().fold(0.0, f64::max));' + nl +
         '    }')
    open(P, 'wb').write(s.replace(a, b).encode('utf-8'))
    add = ''.join(f'\n#[cfg(test)]\n#[path = "{H}/{m}.rs"]\nmod {m};\n' for m in ['c9v_common', 'c9v_ice'])
    open(G, 'ab').write(add.encode())
    r = subprocess.run(['cargo', 'test', '-j', '3', *Q, '-p', 'cartalith-godot', '--lib', '--no-run'], cwd=W, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print(r.stderr[-3000:]); sys.exit(1)
    exe = re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1]
    shutil.copy2(exe if os.path.isabs(exe) else W + exe, OUT); print('built', OUT)
finally:
    open(G, 'wb').write(og); open(P, 'wb').write(op)
