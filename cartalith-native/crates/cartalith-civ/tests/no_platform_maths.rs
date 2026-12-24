//! **A guard that counts, not one that reads** (`REFACTOR_PLAN.md` FX-10d; the checker's proposal in
//! `refactor-r1.5-fx10d-verify-2026-12-23/README.md` section 6, built from its `tools/plat.rs`).
//!
//! `cartalith-jsmath/tests/std_maths_ban.rs` reads source text, so a new `f64::sin` inside a function already on its
//! allow list gets past it. This test asks the running program instead: it makes one small world with the app's own
//! settings and expects **zero** calls of the C library's `sin`, `cos`, `exp`, `pow`, `hypot` and the rest. One seed must
//! give one world on every device (Ruling LE); a call of the platform's maths is a place where Windows and Android part.
//!
//! **How the calls are seen.** This test program itself defines the C library's functions under their own names. The
//! linker takes a name the program defines before one from a library, so every `f64::sin`, `powf`, `hypot` ... of every
//! crate linked in, std included, whatever wrote the call (a macro, an alias, a dependency, a raw identifier), lands in
//! the definitions below. Each counts itself and then calls the real function in `ucrtbase.dll`, so the answers are unchanged.
//!
//! **Why this is its own file.** The definitions replace the library's for the whole *process*. An integration-test file
//! is a binary of its own, so no other test of this crate, or of any other, is hooked; this file holds one test that
//! takes the counts, so nothing else in its process can add to them either. Do not put a second `#[test]` here.
//!
//! **Windows only** (`ucrtbase.dll` is looked up by name). On other platforms the file is empty and the text guard is
//! the only one; a Linux or Android form would look the real function up with `dlsym(RTLD_NEXT, ..)`, which was not built.
//!
//! **What it covers:** `generate_terrain` with the app's `params::defaults()` (terrain, tectonics, climate, hydrology,
//! erosion, noise, geology, the CPU paths of the engine) and the first stages of the civilisation layer that are plain
//! public functions (slope, rock, soil, water access). **What it does not:** the rest of the civilisation layer (settlement
//! sites, roads, sea lanes, town plans) is assembled inside `cartalith-godot`, a library that only builds as a `cdylib` and
//! cannot be linked into a test file; the world digests there are guarded by the text scan alone. Shaders are not covered.
//!
//! **Must never:** pass because nothing was counted. [`the_counter_sees_the_platform_maths`] runs first inside the test and
//! fails when the definitions are not the ones the program uses.
#![cfg(windows)]

use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::sync::OnceLock;

/// `params.rs`, the app's own settings (`params::defaults`), compiled in as `civ_it` does.
#[path = "../../cartalith-godot/src/params.rs"]
#[allow(dead_code)]
mod params;

unsafe extern "system" {
    fn LoadLibraryA(name: *const u8) -> isize;
    fn GetProcAddress(module: isize, name: *const u8) -> *const core::ffi::c_void;
}

/// The address of the real function `name` (a zero-terminated name) in `ucrtbase.dll`.
fn real(name: &'static str) -> usize {
    // SAFETY: both names end in a zero byte; the library stays loaded for the life of the process.
    let p = unsafe { GetProcAddress(LoadLibraryA(c"ucrtbase.dll".as_ptr().cast()), name.as_ptr()) };
    assert!(!p.is_null(), "ucrtbase has no {name}");
    p as usize
}

/// Defines, for each C function of the list: a counter, and the function itself, which counts and forwards. The list is
/// the C library's `<math.h>` functions that Rust's `f64`/`f32` methods compile to (the banned set of `std_maths_ban.rs`,
/// plus the `_hypot` spelling of MSVC and the `f32` forms); `fmod`, `floor`, `sqrt` and the like are exact and not listed.
macro_rules! table { ($($n:ident $real:literal ($($a:ident),*) $t:ty;)*) => {
    #[allow(non_upper_case_globals)] mod count { use super::*; $(pub static $n: AtomicU64 = AtomicU64::new(0);)* }
    $(
        /// The C library's function of this name: count the call, then answer as the library does.
        #[unsafe(no_mangle)] #[inline(never)] pub extern "C" fn $n($($a: $t),*) -> $t {
            static R: OnceLock<usize> = OnceLock::new();
            count::$n.fetch_add(1, Relaxed);
            // SAFETY: the C function of this name has exactly this signature.
            let f: extern "C" fn($($a: $t),*) -> $t = unsafe { std::mem::transmute::<usize, extern "C" fn($($a: $t),*) -> $t>(*R.get_or_init(|| real(concat!($real, "\0")))) };
            f($($a),*)
        }
    )*
    /// The calls since the last time, as `(name, count)`; the counters go back to zero.
    fn take_calls() -> Vec<(&'static str, u64)> {
        let mut v = Vec::new();
        $( let c = count::$n.swap(0, Relaxed); if c > 0 { v.push((stringify!($n), c)) } )*
        v
    }
} }
table! {
    sin "sin" (x) f64; cos "cos" (x) f64; tan "tan" (x) f64; asin "asin" (x) f64; acos "acos" (x) f64; atan "atan" (x) f64;
    atan2 "atan2" (y, x) f64; sinh "sinh" (x) f64; cosh "cosh" (x) f64; tanh "tanh" (x) f64; exp "exp" (x) f64; exp2 "exp2" (x) f64;
    expm1 "expm1" (x) f64; log "log" (x) f64; log1p "log1p" (x) f64; log2 "log2" (x) f64; log10 "log10" (x) f64; pow "pow" (x, y) f64;
    _hypot "_hypot" (x, y) f64; hypot "hypot" (x, y) f64; cbrt "cbrt" (x) f64;
    sinf "sinf" (x) f32; cosf "cosf" (x) f32; expf "expf" (x) f32; exp2f "exp2f" (x) f32; logf "logf" (x) f32; log2f "log2f" (x) f32;
    log10f "log10f" (x) f32; powf "powf" (x, y) f32; _hypotf "_hypotf" (x, y) f32; hypotf "hypotf" (x, y) f32; tanf "tanf" (x) f32;
    atanf "atanf" (x) f32; atan2f "atan2f" (y, x) f32; acosf "acosf" (x) f32; asinf "asinf" (x) f32; tanhf "tanhf" (x) f32; cbrtf "cbrtf" (x) f32;
}

/// **The control**: the definitions above are the ones the program uses. Several kinds of call written the ordinary way
/// must each be counted; if the linker had taken the library's functions instead (a toolchain change, an inlined
/// intrinsic) every later count would be a vacuous zero. Checked on `f64` and `f32`, methods and `powf`/`hypot`.
fn the_counter_sees_the_platform_maths() {
    take_calls();
    let x = std::hint::black_box(0.7f64);
    let y = std::hint::black_box(0.7f32);
    // The answers go through `black_box`: LLVM knows `sin`, `exp` and `pow` have no side effect and deletes a call whose answer is unused.
    std::hint::black_box((x.sin(), x.cos(), x.exp(), x.ln(), x.powf(x), x.hypot(x), x.atan2(x + 1.0), x.tanh(), y.sin(), y.powf(y), y.exp()));
    let seen = take_calls();
    for want in ["sin", "cos", "exp", "log", "pow", "atan2", "tanh", "sinf", "powf", "expf"] {
        assert!(seen.iter().any(|(n, _)| *n == want), "the counter never saw `{want}`: {seen:?}; the test would pass on a world that calls it");
    }
    assert!(seen.iter().any(|(n, _)| n.contains("hypot")), "the counter never saw hypot: {seen:?}");
}

/// A world made with the app's settings calls the platform's maths **zero** times.
///
/// Protects: Ruling LE's one-seed-one-world (FX-10b/c/d). Fails on any `f64::sin`/`exp`/`powf`/`hypot`... reached from
/// `generate_terrain` or the civilisation stages below, however it is spelled, including a new call inside a function that
/// `std_maths_ban.rs` allows by name (the way the text scan is blind to). 256 x 164 cells at 800 km is small enough to run
/// in seconds and large enough to reach tectonics, erosion, rivers, climate and rock.
#[test]
fn a_world_calls_no_platform_maths() {
    the_counter_sees_the_platform_maths();
    let (gw, gh) = (256usize, 164usize);
    let mut p = params::defaults();
    p.gw = gw;
    p.gh = gh;
    p.tect.seed = 483_920;
    p.map_width_km = 800.0;
    p.use_gpu = false;
    cartalith_engine::resolve_peak(&mut p);
    let ws = cartalith_engine::generate_terrain(&p);
    let after_terrain = take_calls();

    // The civilisation layer's plain public stages, on this world (the order `compute_civilisation` takes them in).
    let soil_slope = cartalith_civ::build_slope_field(&ws.field, gw, gh, p.world);
    let lith = cartalith_civ::civ_lithology(&ws, ws.sea_level, p.peak_m, false);
    let soil = cartalith_civ::build_soil_fertility(&lith, &ws.temperature, &ws.rainfall, &soil_slope, &ws.age_field);
    let thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, p.map_width_km);
    let access = cartalith_civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, ws.sea_level, thresh, p.world);
    let raw = cartalith_civ::build_raw_slope_field(&ws.field, gw, gh, p.world);
    let after_civ = take_calls();

    // The stages ran on a real world: land and rivers exist, and the civ rasters are the grid's size.
    assert!(ws.field.iter().any(|&h| f64::from(h) > ws.sea_level), "the world has no land: the test measured nothing");
    assert!(ws.river_mask.as_ref().is_some_and(|m| m.iter().any(|&c| c != 0)), "the world has no river: hydrology did not run");
    assert!([soil.len(), access.len(), raw.len(), lith.len()].iter().all(|&n| n == gw * gh));

    assert!(after_terrain.is_empty(), "generate_terrain called the platform's maths (name, calls): {after_terrain:?}");
    assert!(after_civ.is_empty(), "the civilisation stages called the platform's maths (name, calls): {after_civ:?}");
}
