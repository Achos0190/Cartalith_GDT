//! **Another platform, on this one** (FX-10d's check; a throwaway test module, never in the tree). These functions take the place of the C library's in the test
//! program: the linker prefers a name defined in the program to one from a library, so every `f64::sin`, `powf`, `hypot` ... of every crate and of std lands here,
//! whatever wrote the call (a macro, an alias, a dependency). Arm 0 answers as `ucrtbase.dll` does; arm 1 answers one unit in the last place beside it, up or down
//! by the answer's own last bit. Every call is counted.
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;

pub static OFF: AtomicBool = AtomicBool::new(false);
unsafe extern "system" { fn LoadLibraryA(n: *const u8) -> isize; fn GetProcAddress(m: isize, n: *const u8) -> *const core::ffi::c_void; }
fn real(name: &'static str) -> usize {
    // SAFETY: both names end in a zero byte; the library stays loaded.
    let p = unsafe { GetProcAddress(LoadLibraryA(c"ucrtbase.dll".as_ptr().cast()), name.as_ptr()) };
    assert!(!p.is_null(), "ucrtbase has no {name}");
    p as usize
}
fn beside(v: f64) -> f64 { if !OFF.load(Relaxed) || !v.is_finite() || v == 0.0 { v } else { f64::from_bits(if v.to_bits() & 1 == 0 { v.to_bits() + 1 } else { v.to_bits() - 1 }) } }
fn beside32(v: f32) -> f32 { if !OFF.load(Relaxed) || !v.is_finite() || v == 0.0 { v } else { f32::from_bits(if v.to_bits() & 1 == 0 { v.to_bits() + 1 } else { v.to_bits() - 1 }) } }

macro_rules! table { ($($n:ident $real:literal ($($a:ident),*) $t:ty, $b:ident;)*) => {
    #[allow(non_upper_case_globals)] mod count { use super::*; $(pub static $n: AtomicU64 = AtomicU64::new(0);)* }
    $(
        /// The C library's function of this name.
        #[unsafe(no_mangle)] #[inline(never)] pub extern "C" fn $n($($a: $t),*) -> $t {
            static R: OnceLock<usize> = OnceLock::new();
            count::$n.fetch_add(1, Relaxed);
            // SAFETY: the C function has this signature.
            let f: extern "C" fn($($a: $t),*) -> $t = unsafe { std::mem::transmute::<usize, extern "C" fn($($a: $t),*) -> $t>(*R.get_or_init(|| real(concat!($real, "\0")))) };
            $b(f($($a),*))
        }
    )*
    /// The calls since the last time, by name, and none left behind.
    pub fn calls() -> String { let mut v = Vec::new(); $( let c = count::$n.swap(0, Relaxed); if c > 0 { v.push(format!("{} {c}", stringify!($n))) } )* if v.is_empty() { "no call".into() } else { v.join(", ") } }
} }
table! {
    sin "sin" (x) f64, beside; cos "cos" (x) f64, beside; tan "tan" (x) f64, beside; asin "asin" (x) f64, beside; acos "acos" (x) f64, beside; atan "atan" (x) f64, beside;
    atan2 "atan2" (y, x) f64, beside; sinh "sinh" (x) f64, beside; cosh "cosh" (x) f64, beside; tanh "tanh" (x) f64, beside; exp "exp" (x) f64, beside; exp2 "exp2" (x) f64, beside;
    expm1 "expm1" (x) f64, beside; log "log" (x) f64, beside; log1p "log1p" (x) f64, beside; log2 "log2" (x) f64, beside; log10 "log10" (x) f64, beside; pow "pow" (x, y) f64, beside;
    _hypot "_hypot" (x, y) f64, beside; hypot "hypot" (x, y) f64, beside; cbrt "cbrt" (x) f64, beside;
    sinf "sinf" (x) f32, beside32; cosf "cosf" (x) f32, beside32; expf "expf" (x) f32, beside32; exp2f "exp2f" (x) f32, beside32; logf "logf" (x) f32, beside32; log2f "log2f" (x) f32, beside32;
    log10f "log10f" (x) f32, beside32; powf "powf" (x, y) f32, beside32; _hypotf "_hypotf" (x, y) f32, beside32; hypotf "hypotf" (x, y) f32, beside32; tanf "tanf" (x) f32, beside32;
    atanf "atanf" (x) f32, beside32; atan2f "atan2f" (y, x) f32, beside32; acosf "acosf" (x) f32, beside32; asinf "asinf" (x) f32, beside32; tanhf "tanhf" (x) f32, beside32; cbrtf "cbrtf" (x) f32, beside32;
}
/// Set by `PLAT_OFF=1` for a whole run of the ordinary tests: read before the first test by whoever asks first.
#[used] #[unsafe(link_section = ".CRT$XCU")] static START: extern "C" fn() = { extern "C" fn go() { if std::env::var_os("PLAT_OFF").is_some() { OFF.store(true, Relaxed) } } go };

/// The control: the program's own maths goes through here, in both arms.
#[test]
fn plat_control() {
    let x = std::hint::black_box(0.7f64);
    let was = OFF.load(Relaxed);
    let all = |o: bool| { OFF.store(o, Relaxed); [x.sin(), x.cos(), x.tan(), x.exp(), x.ln(), x.log2(), x.log10(), x.powf(x), x.hypot(x), x.atan2(x + 1.0), x.tanh(), x.exp2(), x.exp_m1(), x.acos(), x.cbrt(), f64::from((x as f32).sin()), f64::from((x as f32).powf(0.3)), f64::from((x as f32).hypot(0.4)), f64::from((x as f32).exp()), f64::from((x as f32).ln())] };
    calls();
    let (a, b) = (all(false), all(true));
    OFF.store(was, Relaxed);
    println!("PLAT|control|{} of {} answers differ|{}", a.iter().zip(&b).filter(|(a, b)| a != b).count(), a.len(), calls());
    assert!(a.iter().zip(&b).all(|(a, b)| a != b), "{a:?} {b:?}");
}
