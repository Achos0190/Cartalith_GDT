"""FX-10d's check: ways round the guard, each put into the engine for a moment, compiled (`cargo check`), and shown to the guard's test. Restored in a finally."""
import os,re,subprocess
from pathlib import Path
R=Path('C:/cw/t8/cartalith-native'); P=R/'crates/cartalith-terrain/src/crater_age.rs'; env=dict(os.environ,CARGO_TARGET_DIR='C:/cw/t8-target')
W=[('control: a plain call','pub fn zz(x: f64) -> f64 { x.sin() }'),
 ('the name written raw: x.r#sin()','pub fn zz(x: f64) -> f64 { x.r#sin() }'),
 ('the C function declared and called: extern "C" { fn sin }','#[allow(unsafe_code)] pub fn zz(x: f64) -> f64 { unsafe extern "C" { fn sin(x: f64) -> f64; } unsafe { sin(x) } }'),
 ('a byte string that ends in a backslash hides what follows','pub fn zz(x: f64) -> f64 { let _ = br#"\\"#; let y = x.sin(); let _ = "z"; y }'),
 ('a new call inside a function that is allowed (render.rs)',None)]
for n,t in W:
    p=P if t else R/'crates/cartalith-godot/src/render.rs'; raw=p.read_bytes()
    try:
        s=raw.decode().replace('\r\n','\n')
        if t: s+='\n'+t+'\n'
        else:
            a='fn delta('; assert s.count(a)>=1; i=s.index('{',s.index(a)); s=s[:i+1]+' let _zz = 1.0f64.exp();'+s[i+1:]
        p.write_bytes((s.replace('\n','\r\n') if b'\r\n' in raw[:4000] else s).encode())
        c=subprocess.run(['cargo','check','-j','3','-p','cartalith-terrain' if t else 'cartalith-godot'],cwd=R,capture_output=True,text=True,encoding='utf-8',errors='replace',env=env)
        g=subprocess.run(['cargo','test','-j','3','-p','cartalith-jsmath','--test','std_maths_ban'],cwd=R,capture_output=True,text=True,encoding='utf-8',errors='replace',env=env)
        m=re.search(r'test result: (\w+)',g.stdout); print(('compiles' if c.returncode==0 else 'NO BUILD').ljust(9),('SEEN' if m and m[1]=='FAILED' else 'NOT SEEN').ljust(9),n,flush=True)
        if c.returncode: print(re.findall(r'error[^\n]*\n[^\n]*',c.stderr)[:2])
    finally: p.write_bytes(raw)
