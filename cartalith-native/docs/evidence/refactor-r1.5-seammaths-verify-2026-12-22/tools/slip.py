"""Tries to slip a platform maths call past `std_maths_ban.rs`: each form is appended to a real source file, the guard test run, the file put back."""
import subprocess,re,sys
from pathlib import Path
C=Path('crates'); F=C/'cartalith-climate/src/lib.rs'
T=[
 ('plain method',F,'pub fn smv(x: f64) -> f64 { x.sin() }'),
 ('method after a line break',F,'pub fn smv(x: f64) -> f64 {\n    x\n        .exp()\n}'),
 ('path form as a value',F,'pub fn smv(v: &[f64]) -> Vec<f64> { v.iter().copied().map(f64::cos).collect() }'),
 ('qualified path <f64>::sin',F,'pub fn smv(x: f64) -> f64 { <f64>::sin(x) }'),
 ('space before the bracket',F,'#[rustfmt::skip]\npub fn smv(x: f64) -> f64 { x.sin () }'),
 ('space inside the path',F,'#[rustfmt::skip]\npub fn smv(x: f64) -> f64 { f64 :: sin(x) }'),
 ('a type alias',F,'type R = f64;\npub fn smv(x: f64) -> f64 { R::sin(x) }'),
 ('name on the line after the path',F,'#[rustfmt::skip]\npub fn smv(x: f64) -> f64 { f64::\n    sin(x) }'),
 ('comment between dot and name',F,'pub fn smv(x: f64) -> f64 { x./* */sin() }'),
 ('gamma, a libm call not on the list',F,'pub fn smv(x: f64) -> f64 { x.rem_euclid(1.0).asinh() }'),
 ('sin behind a macro',F,'macro_rules! smv_m { ($f:ident, $x:expr) => { $x.$f() } }\npub fn smv(x: f64) -> f64 { smv_m!(sin, x) }'),
 ('after #[cfg(test)] on a field',F,'pub struct Smv {\n    pub a: f64,\n    #[cfg(test)]\n    pub b: f64,\n}\npub fn smv(x: f64) -> f64 { x.sin() }\npub fn smv2(x: f64) -> f64 { x.cos() }'),
 ('after #[cfg(test)] on a match arm or const list',F,'#[cfg(test)]\nconst SMV: [f64; 2] =\n    [1.0,\n     2.0];\npub fn smv(x: f64) -> f64 { x.sin() }'),
 ('inside cfg(not(test))',F,'#[cfg(not(test))]\npub fn smv(x: f64) -> f64 { x.sin() }'),
 ('a second function with an allowed name',C/'cartalith-civ/src/way_audit.rs','pub mod smv { pub fn near(x: f64) -> f64 { x.sin() } }'),
 ('a new file called x_tests.rs that is not a test',C/'cartalith-climate/src/smv_tests.rs','pub fn smv(x: f64) -> f64 { x.sin() }'),
 ('libm by crate path',F,'pub fn smv(x: f64) -> f64 { cartalith_jsmath::js_exp(x) }\npub mod libm { pub fn sin(x: f64) -> f64 { x } }\npub fn smv2(x: f64) -> f64 { libm::sin(x) }'),
 ('a helper in an unguarded crate: control, must pass',F,'pub fn smv(x: f64) -> f64 { cartalith_jsmath::js_sin(x) }'),
]
for name,f,s in T:
    raw=f.read_bytes() if f.exists() else None
    try:
        nl=b'\r\n' if raw and b'\r\n' in raw[:3000] else b'\n'
        f.write_bytes((raw or b'')+nl+s.encode().replace(b'\n',nl)+nl)
        r=subprocess.run(['cargo','test','-q','-j','3','-p','cartalith-jsmath','--test','std_maths_ban'],capture_output=True,text=True,encoding='utf-8',errors='replace')
        o=r.stdout+r.stderr; assert 'test result:' in o,o[-800:]
        print('CAUGHT ' if 'FAILED' in o else 'PASSED ',name,'|',' '.join(re.findall(r'std `\w+`',o)[:4]),flush=True)
    finally:
        if raw is None: f.unlink()
        else: f.write_bytes(raw)
