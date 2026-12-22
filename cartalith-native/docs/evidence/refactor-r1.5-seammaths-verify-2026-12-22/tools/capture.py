"""capture.py on|off: makes js_pow write its arguments, per calling line, to C:/cw/c6b_smv/pow_args.txt (first 1500 calls of a line, then every 1009th up to 6000)."""
import sys
from pathlib import Path
F=Path('C:/cw/c6b/cartalith-native/crates/cartalith-jsmath/src/libm/pow.rs')
b=F.read_bytes(); nl=b'\r\n' if b'\r\n' in b[:2000] else b'\n'
A=b'pub fn js_pow(x: f64, y: f64) -> f64 {'+nl
I=nl.join(b'''#[track_caller]
pub fn js_pow(x: f64, y: f64) -> f64 {
    // js_pow(NaN, 12345) turns the platform's pow on for the rest of the run, js_pow(NaN, 54321) off again.
    static STD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
    if x.is_nan() && (y == 12345.0 || y == 54321.0) { STD.store(y == 12345.0, std::sync::atomic::Ordering::SeqCst); return 0.0 }
    if STD.load(std::sync::atomic::Ordering::Relaxed) { return x.powf(y) }
    smv_note(x, y, std::panic::Location::caller());
'''.split(b'\n'))
T=nl.join(b'''
/// smv capture
fn smv_note(x: f64, y: f64, at: &'static std::panic::Location<'static>) {
    use std::io::Write;
    use std::{cell::RefCell, collections::HashMap, sync::Mutex};
    static OUT: Mutex<Option<(std::fs::File, HashMap<(&'static str, u32), (u64, u64)>)>> = Mutex::new(None);
    thread_local!(static SKIP: RefCell<HashMap<(&'static str, u32), u64>> = RefCell::new(HashMap::new()));
    let key = (at.file(), at.line());
    let n = SKIP.with(|s| { let mut s = s.borrow_mut(); let c = s.entry(key).or_insert(0); *c += 1; *c });
    if n > 1500 && n % 1009 != 0 { return }
    let mut g = OUT.lock().unwrap();
    let (f, seen) = g.get_or_insert_with(|| (std::fs::OpenOptions::new().append(true).create(true).open("C:/cw/c6b_smv/pow_args.txt").unwrap(), HashMap::new()));
    let c = seen.entry(key).or_insert((0, 0));
    c.0 += 1;
    if c.0 > 6000 { return }
    writeln!(f, "{}:{} {:016x} {:016x} {:016x} {:016x}", key.0.replace('\\\\', "/"), key.1, x.to_bits(), y.to_bits(), ieee754_pow(x, y).to_bits(), x.powf(y).to_bits()).unwrap();
}
'''.split(b'\n'))
if sys.argv[1]=='on':
    assert b.count(A)==1; Path('C:/cw/c6b_smv/pow.orig').write_bytes(b); F.write_bytes(b.replace(A,I)+T)
else: F.write_bytes(Path('C:/cw/c6b_smv/pow.orig').read_bytes())
