"""The check's binaries; the sources are put back byte for byte in `finally`.  wire.py on|base <exe out>   base: the engine of 602401a29, c4v_same alone"""
import os, re, shutil, subprocess, sys
H = os.path.dirname(os.path.abspath(__file__)).replace('\\', '/'); R = os.path.abspath(H + '/../../../..').replace('\\', '/'); C = R + '/crates/'
what, out = sys.argv[1:3]
GOD, CO, EN, RE = C + 'cartalith-godot/src/lib.rs', C + 'cartalith-terrain/src/country.rs', C + 'cartalith-engine/src/lib.rs', C + 'cartalith-engine/src/stages/relief.rs'
orig = {f: open(f, 'rb').read() for f in (GOD, CO, EN, RE)}; cur = {f: b.decode().replace('\r\n', '\n') for f, b in orig.items()}
def sub(f, a, b): assert cur[f].count(a) == 1, (f, cur[f].count(a), a); cur[f] = cur[f].replace(a, b)
t = open(H + '/c4v.rs', encoding='utf-8').read(); src = 'C:/cw/c4v_run/c4v_' + what + '.rs'
if what == 'base':
    t = t[:t.index('\nfn q(v')]
    for f in (EN, RE): cur[f] = subprocess.run(['git', 'show', '602401a29:' + f.split('/cw/c5/')[1]], cwd='C:/cw/c5', capture_output=True, check=True).stdout.decode().replace('\r\n', '\n')
else:
    sub(CO, '    let low = low_ground(field, c);\n    let floor', '    let before = field.to_vec();\n    let low = low_ground(field, c);\n    let floor')
    sub(CO, '    cut.iter_mut().zip(&lost).for_each(|(c, &l)| *c += l);\n', '    cut.iter_mut().zip(&lost).for_each(|(c, &l)| *c += l);\n    *SEEN.lock().unwrap() = Some(Seen { before, after: field.to_vec(), zone: c.zone.to_vec(), rock: rock.rock(&gone, &open), sea: c.sea, mpu: c.peak_m / (1.0 - c.sea) });\n')
    sub(CO, '\n#[cfg(test)]\nmod tests {', '\n/// Measuring only.\npub struct Seen { pub before: Vec<f32>, pub after: Vec<f32>, pub zone: Vec<u8>, pub rock: Vec<u8>, pub sea: f64, pub mpu: f64 }\n/// Measuring only.\npub static SEEN: std::sync::Mutex<Option<Seen>> = std::sync::Mutex::new(None);\n\n#[cfg(test)]\nmod tests {')
open(src, 'w', encoding='utf-8', newline='\n').write(t)
sub(GOD, '#[cfg(test)]\nmod rock_column_tests;\n', f'#[cfg(test)]\nmod rock_column_tests;\n#[cfg(test)]\n#[allow(warnings)]\n#[path = "{src}"]\nmod c4v;\n')
Q = [x for k in ('inherits="release"', 'lto=false', 'codegen-units=16') for x in ('--config', 'profile.quick.' + k)] + ['--profile', 'quick']
try:
    for f, s in cur.items(): open(f, 'wb').write(s.encode())
    r = subprocess.run(['cargo', 'test', '--no-run', '--lib', '-j', '3', *Q, '-p', 'cartalith-godot'], cwd=R, capture_output=True, text=True, encoding='utf-8', errors='replace')
    if r.returncode: print('\n'.join(re.findall(r'(?ms)^error.*?(?=\n\n)', r.stderr))[:6000]); sys.exit(1)
    shutil.copy2(re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1] if ':' in re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1] else R + '/' + re.search(r'Executable.*\((.*?\.exe)\)', r.stderr)[1], out); print('built', out)
finally:
    for f, b in orig.items(): open(f, 'wb').write(b)
