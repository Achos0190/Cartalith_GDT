//! hash/vnoise/fbm/ridged — hand-ported for parity, not `noise-rs`
//! (`PROVENANCE.md`).
//!
//! Faithful hand-port of the reference HTML's noise section (lines
//! 2292-2295, right after `mulberry32`). `hash` is the one function here
//! that needs real care: its middle step multiplies a 32-bit value by a
//! ~1.27e9 constant using plain JS `*` (not `Math.imul`), so the product
//! can reach ~2^61 — past `f64`'s exact 53-bit integer range. JS keeps
//! this as a rounded `f64` and only wraps to 32 bits (`>>>`) afterward;
//! that rounding is real, observed behaviour baked into every world this
//! engine has ever generated, not a bug to quietly fix
//! (`cartalith-rust-conventions`: match precision, don't improve it).

/// Mirrors ECMAScript's `ToUint32`: truncate toward zero, then wrap to
/// `[0, 2^32)`. Valid for any `x` whose truncated magnitude fits in `i64`
/// (true for every value this module produces — the largest intermediate,
/// `hash`'s prod-before-second-wrap step, tops out around 2^61).
fn to_uint32(x: f64) -> u32 {
    (x as i64) as u32
}

/// `hash(x, y, s)` — reference HTML: `(x|0)*374761393+(y|0)*668265263+(s|0)*362437`
/// then two 32-bit-wrap/xor/multiply rounds, `/4294967295` (note: `2^32-1`,
/// *not* `2^32` like `mulberry32`'s divisor — easy to transpose, verified
/// against golden data).
///
/// One sign subtlety cost a golden-test failure to find: JS's `^` returns
/// a *signed* int32 (`ToInt32`), and that signed value — not its unsigned
/// bit pattern — is what feeds the following plain `*`. `h2_bits as i32`
/// below is that re-interpretation; skipping it silently flips the sign
/// of roughly half of all outputs.
pub fn hash(x: i32, y: i32, s: i32) -> f64 {
    let h0 = (x as f64) * 374761393.0 + (y as f64) * 668265263.0 + (s as f64) * 362437.0;
    let h1 = to_uint32(h0);
    let h2_bits = h1 ^ (h1 >> 13);
    let h3 = (h2_bits as i32 as f64) * 1274126177.0;
    let h4 = to_uint32(h3);
    let h5 = h4 ^ (h4 >> 16);
    (h5 as f64) / 4294967295.0
}

/// `vnoise(x, y, s)` — bilinear value noise over `hash`'s lattice, with
/// the standard 3t²-2t³ smoothstep.
pub fn vnoise(x: f64, y: f64, s: i32) -> f64 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let xi = xi as i32;
    let yi = yi as i32;
    let [a, b, c, d] = corners(xi, yi, s);
    a * (1.0 - u) * (1.0 - v) + b * u * (1.0 - v) + c * (1.0 - u) * v + d * u * v
}

/// One remembered lattice cell of [`corners`]: its key `(xi, yi, s)` and its
/// four corner hashes. `live` is false until the slot is first written, so no
/// key, however extreme, can match an empty slot.
#[derive(Clone, Copy)]
struct CornerSlot {
    live: bool,
    key: (i32, i32, i32),
    h: [f64; 4],
}

/// log2 of the slots in each thread's [`corners`] memo: 1 024 slots, 48 KiB
/// per thread that calls the noise.
///
/// **Measured** (`land_color` noise, 2026-12-20,
/// `docs/evidence/land-color-noise-2026-12-20/`): a deep-zoom tile pixel asks
/// for about 27 lookups at some 50 distinct sites (seed and octave), so the
/// first memo's 64 slots collided between sites and hit only 43-59 % of
/// lookups over the 144-tile bench; 256 slots hit 62-90 %, 1 024 hit 69-97 %,
/// and a per-site "same cell as last time" cache would hit 68-96 %, so 1 024
/// is at the working set's own ceiling. Timed against 64 on the loaded PC,
/// four builds run side by side: 256 slots 0.94, 1 024 slots 0.91, 2 048 slots
/// 0.89 of the time per tile (paired medians over 36 tile sets); 2 048 buys
/// little more for twice the memory.
const CORNER_BITS: u32 = 10;
/// [`CORNER_BITS`] as a slot count.
const CORNER_SLOTS: usize = 1 << CORNER_BITS;

thread_local! {
    /// Each thread's [`corners`] memo. Per thread, so the row-parallel tile
    /// loops never share or lock it. On the heap and built on a thread's
    /// first lookup, so a thread that never draws noise (most of Godot's)
    /// carries none of its 48 KiB.
    static CORNER_MEMO: Box<[std::cell::Cell<CornerSlot>]> =
        vec![std::cell::Cell::new(CornerSlot { live: false, key: (0, 0, 0), h: [0.0; 4] }); CORNER_SLOTS].into_boxed_slice();
}

/// The memo slot of lattice cell `(xi, yi)` at seed `s`: a multiplicative
/// mix of all three (the constants are the 32-bit golden-ratio and Murmur3
/// finaliser multipliers, chosen only to spread nearby keys), top
/// [`CORNER_BITS`] bits. Collisions are allowed -- they cost a recompute,
/// never a wrong value.
#[inline]
fn corner_slot(xi: i32, yi: i32, s: i32) -> usize {
    (((xi as u32).wrapping_mul(0x9E37_79B1) ^ (yi as u32).wrapping_mul(0x85EB_CA77) ^ (s as u32).wrapping_mul(0xC2B2_AE3D)) >> (32 - CORNER_BITS)) as usize
}

#[cfg(test)]
thread_local! {
    /// Test-only count of this thread's [`corners`] lookups and hits, so a
    /// test can pin the memo's hit rate (`memo_holds_a_deep_tile_working_set`).
    static MEMO_COUNTS: std::cell::Cell<(u64, u64)> = const { std::cell::Cell::new((0, 0)) };
}

/// **The four corner hashes of lattice cell `(xi, yi)` at seed `s`**, in
/// [`vnoise`]'s order `(xi, yi)`, `(xi+1, yi)`, `(xi, yi+1)`, `(xi+1, yi+1)`.
///
/// Why memoised (zoom fill speed, 2026-12-19): a deep-zoom tile samples its
/// noise many pixels per lattice cell -- at x64 a 256-pixel tile spans a
/// fraction of one cell of the coarser octaves -- so consecutive lookups at one
/// site keep asking for the same cell, and `hash` was most of each lookup's
/// cost. A hit returns the very `f64`s a miss computes: [`hash`] is a pure
/// function of `(x, y, s)` and the slot is keyed on all three, so the noise is
/// the same bits whether or not the memo hits (`vnoise_memo_returns_the_
/// unmemoised_bits` pins it).
///
/// Must never return a slot whose key differs from `(xi, yi, s)`, and must
/// never be keyed on less than all three: either would return another cell's
/// corners.
#[inline]
fn corners(xi: i32, yi: i32, s: i32) -> [f64; 4] {
    let slot = corner_slot(xi, yi, s);
    let compute = || [hash(xi, yi, s), hash(xi + 1, yi, s), hash(xi, yi + 1, s), hash(xi + 1, yi + 1, s)];
    CORNER_MEMO
        .try_with(|m| {
            let cell = &m[slot % CORNER_SLOTS];
            let e = cell.get();
            let hit = e.live && e.key == (xi, yi, s);
            #[cfg(test)]
            MEMO_COUNTS.with(|c| {
                let (n, h) = c.get();
                c.set((n + 1, h + hit as u64));
            });
            if hit {
                return e.h;
            }
            let h = compute();
            cell.set(CornerSlot { live: true, key: (xi, yi, s), h });
            h
        })
        // A thread being torn down has no memo left: compute, which is
        // always correct, only slower.
        .unwrap_or_else(|_| compute())
}

/// `fbm(x, y, s)` — 6-octave fractal Brownian motion over `vnoise`.
///
/// `s + o*131` is every-octave seed offset the reference computes in plain
/// JS arithmetic; `s.wrapping_add(o.wrapping_mul(131))` is the Rust
/// equivalent, and — a seed near `i32::MAX` (`OUTSTANDING_WORK.md` §2.7,
/// `GENERATION_PARAMETERS.md`) turned this from a comment into a proof —
/// it is exact reference parity, not merely an overflow guard. JS never
/// overflows here: `s`/`o*131` stay exact in `f64`, and the *only* place
/// that sum meets a bit width is `hash`'s own `(s|0)`, i.e. `ToInt32`,
/// which truncates the exact double to its low 32 bits and reinterprets
/// them signed. `wrapping_add`/`wrapping_mul` on `i32` compute exactly
/// that (mod-2^32 arithmetic, two's-complement re-sign) regardless of `o`,
/// so the wrapped `i32` this produces is bit-identical to `ToInt32(s +
/// o*131)` for every `s`, every `o` — not just ordinary seeds — where the
/// old plain `+` panicked in debug and silently produced the *same*
/// correct wrapped bits in release (the panic was the only thing wrong).
pub fn fbm(x: f64, y: f64, s: i32) -> f64 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut nrm = 0.0;
    for o in 0..6i32 {
        sum += amp * vnoise(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)));
        nrm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / nrm
}

/// `ridged(x, y, s)` — 6-octave ridged multifractal over `vnoise`. Seed
/// offset: see [`fbm`]'s doc comment — `wrapping_add`/`wrapping_mul` there
/// is proven exact reference parity, not a fallback.
pub fn ridged(x: f64, y: f64, s: i32) -> f64 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut nrm = 0.0;
    for o in 0..6i32 {
        let n = vnoise(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)));
        let n = 1.0 - (2.0 * n - 1.0).abs();
        sum += amp * n * n;
        nrm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / nrm
}

/// `ridgedFbm(x, y, oct, s)` (reference HTML line 2299) — the same ridged
/// multifractal as [`ridged`], with the octave count the caller's rather than
/// fixed at six.
///
/// The reference has exactly one function and calls it with a count; this
/// crate had transcribed only the six-octave case, which is the one the
/// terrain generator uses. The renderer's ridged-relief stage
/// (`state.viz.ridgedRelief`) asks for five, so the general form is here now.
/// [`ridged`] is deliberately **not** rewritten to delegate: it is
/// golden-verified, and re-expressing a verified loop buys nothing but a
/// chance to reassociate a float (`cartalith-rust-conventions`).
pub fn ridged_oct(x: f64, y: f64, oct: i32, s: i32) -> f64 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut nrm = 0.0;
    for o in 0..oct {
        let n = vnoise(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)));
        let n = 1.0 - (2.0 * n - 1.0).abs();
        sum += amp * n * n;
        nrm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    // The reference's own `nrm ? sum/nrm : 0` — `oct <= 0` is the only way to
    // reach it, and returning 0 there is what the reference does rather than
    // a NaN crossing into a colour channel.
    if nrm != 0.0 { sum / nrm } else { 0.0 }
}

/// `pvnoise(x, y, s, pX)` — `vnoise`'s world-wrap sibling: the x lattice
/// coordinate wraps mod `pX` so the noise tiles exactly on a cylinder
/// (used when `state.world` is set).
pub fn pvnoise(x: f64, y: f64, s: i32, p_x: i32) -> f64 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let xi = xi as i32;
    let yi = yi as i32;
    // JS `((xi%pX)+pX)%pX` — Euclidean mod, since JS `%` keeps the
    // dividend's sign (can be negative) unlike Rust's `rem_euclid` default.
    let px = ((xi % p_x) + p_x) % p_x;
    let px1 = (px + 1) % p_x;
    let a = hash(px, yi, s);
    let b = hash(px1, yi, s);
    let c = hash(px, yi + 1, s);
    let d = hash(px1, yi + 1, s);
    a * (1.0 - u) * (1.0 - v) + b * u * (1.0 - v) + c * (1.0 - u) * v + d * u * v
}

/// `pfbm(x, y, s, pX)` — `fbm` over `pvnoise`; `pX` doubles each octave
/// alongside frequency, same as the reference.
pub fn pfbm(x: f64, y: f64, s: i32, p_x: i32) -> f64 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut nrm = 0.0;
    let mut p = p_x.max(2);
    for o in 0..6i32 {
        sum += amp * pvnoise(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)), p);
        nrm += amp;
        amp *= 0.5;
        freq *= 2.0;
        p = (p * 2).max(2);
    }
    sum / nrm
}

/// `pridged(x, y, s, pX)` — `ridged` over `pvnoise`.
pub fn pridged(x: f64, y: f64, s: i32, p_x: i32) -> f64 {
    let mut amp = 0.5;
    let mut freq = 1.0;
    let mut sum = 0.0;
    let mut nrm = 0.0;
    let mut p = p_x.max(2);
    for o in 0..6i32 {
        let n = pvnoise(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)), p);
        let n = 1.0 - (2.0 * n - 1.0).abs();
        sum += amp * n * n;
        nrm += amp;
        amp *= 0.5;
        freq *= 2.0;
        p = (p * 2).max(2);
    }
    sum / nrm
}

// ===================== GPU-safe noise (GPU_LAYER_INTEGRATION_SCOPE.md milestone 1) =====================
//
// `hash`/`vnoise` above are the reference-matching CPU primitives every
// existing golden-parity test in this workspace depends on — untouched by
// what follows. `gpu_hash`/`gpu_vnoise` are a DELIBERATE REDESIGN for the
// GPU path specifically (`DECISIONS.md` §7a: "principled equivalence," not
// bit-parity, for GPU/optimized paths where JS-matching is impractical).
// The GPU-compute pilot (`GPU_COMPUTE_PILOT_SCOPE.md`, `cartalith-gpu`)
// found `hash`'s JS semantics depend on IEEE-754 *double*-precision
// rounding at an intermediate magnitude (~2^61) that `f32` cannot
// represent and that WGSL cannot even attempt (`naga` has no working
// `f64` support on this toolchain) — so no faithful GPU port of `hash`
// exists. This is a fresh function instead, chosen for a property `hash`
// never needed: every operation must be *exactly* representable and
// behave *identically* in both Rust and WGSL.
//
// Construction: single-round PCG3D (Mark Jarzynski & Marc Olano, "Hash
// Functions for GPU Rendering," Journal of Computer Graphics Techniques,
// vol. 9, no. 3, 2020, https://www.jcgt.org/published/0009/03/02/) — a
// hash designed specifically for GPU shaders, using only `u32` multiply/
// add/xor/shift. `u32` wraps on overflow by specification in both Rust
// (`wrapping_mul`/`wrapping_add`, used explicitly below so release builds
// don't panic on overflow) and WGSL (native `u32` arithmetic wraps per
// the WGSL spec) — there is no float-precision regime gap here at all,
// unlike `hash`'s JS-vs-f32 problem, because no float appears until the
// very last step (converting the final `u32` to `[0,1)`).

/// PCG3D (Jarzynski & Olano 2020): mixes three `u32` lanes together.
/// Pure wrapping-`u32` arithmetic — bit-identical in Rust and WGSL by
/// construction, since both specify `u32` overflow behaviour identically.
fn pcg3d(mut v: [u32; 3]) -> [u32; 3] {
    v[0] = v[0].wrapping_mul(1664525).wrapping_add(1013904223);
    v[1] = v[1].wrapping_mul(1664525).wrapping_add(1013904223);
    v[2] = v[2].wrapping_mul(1664525).wrapping_add(1013904223);
    v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2]));
    v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0]));
    v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1]));
    v[0] ^= v[0] >> 16;
    v[1] ^= v[1] >> 16;
    v[2] ^= v[2] >> 16;
    v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2]));
    v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0]));
    v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1]));
    v
}

/// GPU-safe hash: `(x, y, s)` reinterpreted bit-for-bit as `u32` (Rust's
/// `as u32` cast on an `i32` and WGSL's `bitcast<u32>` both do a
/// bit-pattern reinterpret, not a value-preserving conversion — the two
/// are identical by construction), mixed via [`pcg3d`], first lane
/// returned. No operation here can lose precision the way `hash`'s
/// f64-magnitude product could.
pub fn gpu_hash(x: i32, y: i32, s: i32) -> u32 {
    pcg3d([x as u32, y as u32, s as u32])[0]
}

/// `u32 -> f32` is a standard, fully-specified IEEE-754 round-to-nearest
/// conversion in both Rust (`as f32`) and WGSL (`f32(...)`) — unlike the
/// `f32 -> u32` direction the original GPU pilot hit (implementation-
/// defined/saturating for out-of-range values), converting a valid,
/// already-in-range `u32` to `f32` has no platform-dependent behaviour to
/// worry about.
fn gpu_hash_to_unit_f32(h: u32) -> f32 {
    (h as f32) / (u32::MAX as f32)
}

/// GPU-safe value noise: same bilinear-lattice-plus-smoothstep shape as
/// `vnoise`, over [`gpu_hash`] instead of `hash`. Deliberately all-`f32`
/// (not promoted to `f64` mid-computation) so this function's arithmetic
/// matches the GPU shader operation-for-operation, giving the tightest
/// achievable CPU/GPU agreement rather than introducing a second,
/// unrelated precision gap between two "GPU-safe" implementations.
pub fn gpu_vnoise(x: f32, y: f32, s: i32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let xii = xi as i32;
    let yii = yi as i32;
    let a = gpu_hash_to_unit_f32(gpu_hash(xii, yii, s));
    let b = gpu_hash_to_unit_f32(gpu_hash(xii + 1, yii, s));
    let c = gpu_hash_to_unit_f32(gpu_hash(xii, yii + 1, s));
    let d = gpu_hash_to_unit_f32(gpu_hash(xii + 1, yii + 1, s));
    a * (1.0 - u) * (1.0 - v) + b * u * (1.0 - v) + c * (1.0 - u) * v + d * u * v
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 2: 6-octave fbm over
/// [`gpu_vnoise`], same octave-combining shape as [`fbm`] (amp/freq
/// halving/doubling, `s + o*131` per-octave seed offset) but all-`f32`
/// throughout — mirrors `gpu_vnoise`'s own reasoning: matching this
/// function's arithmetic operation-for-operation against its WGSL
/// counterpart gives the tightest achievable CPU/GPU agreement, rather
/// than promoting to `f64` mid-computation and introducing a second,
/// unrelated precision gap. Not periodic itself — [`gpu_pfbm`] below is
/// the periodic sibling, for `compute_warp`'s `world=true`/`pfbm` branch.
pub fn gpu_fbm(x: f32, y: f32, s: i32) -> f32 {
    let mut amp = 0.5f32;
    let mut freq = 1.0f32;
    let mut sum = 0.0f32;
    let mut nrm = 0.0f32;
    for o in 0..6i32 {
        sum += amp * gpu_vnoise(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)));
        nrm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / nrm
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md` milestone 3: 6-octave ridged
/// multifractal over [`gpu_vnoise`], same fold-and-square transform as
/// [`ridged`] (`n = 1 - |2n-1|`, squared, amplitude-weighted) but all-`f32`
/// throughout, same reasoning as [`gpu_fbm`]. Not periodic (no `gpu_pridged`
/// sibling) — world-wrap stays out of scope, same as `gpu_fbm`.
pub fn gpu_ridged(x: f32, y: f32, s: i32) -> f32 {
    let mut amp = 0.5f32;
    let mut freq = 1.0f32;
    let mut sum = 0.0f32;
    let mut nrm = 0.0f32;
    for o in 0..6i32 {
        let n = gpu_vnoise(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)));
        let n = 1.0 - (2.0 * n - 1.0).abs();
        sum += amp * n * n;
        nrm += amp;
        amp *= 0.5;
        freq *= 2.0;
    }
    sum / nrm
}

/// `GPU_LAYER_INTEGRATION_SCOPE.md`'s deferred world-wrap slice
/// (`OUTSTANDING_WORK.md` §2.6 row "World-wrap support for the milestone
/// 1-5 kernels"): [`gpu_vnoise`]'s periodic sibling, mirroring [`pvnoise`]'s
/// own x-lattice wrap (Euclidean mod `p_x`) but over [`gpu_hash`] and
/// all-`f32`, same reasoning as [`gpu_vnoise`] itself (tightest achievable
/// CPU/GPU agreement, not JS bit-parity -- `DECISIONS.md` §7c already
/// accepts the GPU-safe noise family differing from the JS-matching one).
pub fn gpu_pvnoise(x: f32, y: f32, s: i32, p_x: i32) -> f32 {
    let xi = x.floor();
    let yi = y.floor();
    let xf = x - xi;
    let yf = y - yi;
    let u = xf * xf * (3.0 - 2.0 * xf);
    let v = yf * yf * (3.0 - 2.0 * yf);
    let xii = xi as i32;
    let yii = yi as i32;
    let p_x = p_x.max(2);
    // Euclidean mod, matching `pvnoise`'s own `((xi%pX)+pX)%pX` -- JS `%`
    // keeps the dividend's sign, and Rust's `%` on `i32` does too, so this
    // is the same two-step fixup both `pvnoise` and this function need.
    let px = ((xii % p_x) + p_x) % p_x;
    let px1 = (px + 1) % p_x;
    let a = gpu_hash_to_unit_f32(gpu_hash(px, yii, s));
    let b = gpu_hash_to_unit_f32(gpu_hash(px1, yii, s));
    let c = gpu_hash_to_unit_f32(gpu_hash(px, yii + 1, s));
    let d = gpu_hash_to_unit_f32(gpu_hash(px1, yii + 1, s));
    a * (1.0 - u) * (1.0 - v) + b * u * (1.0 - v) + c * (1.0 - u) * v + d * u * v
}

/// [`gpu_fbm`]'s periodic sibling, mirroring [`pfbm`]'s own octave/period
/// doubling (`p` doubles alongside `freq` each octave, floored at 2) over
/// [`gpu_pvnoise`] instead of [`pvnoise`].
pub fn gpu_pfbm(x: f32, y: f32, s: i32, p_x: i32) -> f32 {
    let mut amp = 0.5f32;
    let mut freq = 1.0f32;
    let mut sum = 0.0f32;
    let mut nrm = 0.0f32;
    let mut p = p_x.max(2);
    for o in 0..6i32 {
        sum += amp * gpu_pvnoise(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)), p);
        nrm += amp;
        amp *= 0.5;
        freq *= 2.0;
        p = (p * 2).max(2);
    }
    sum / nrm
}

/// Unit and shape/range tests for both noise families in this crate: the
/// JS-matching `f64` primitives (bit-for-bit golden tests live separately,
/// in `tests/golden_parity*.rs`) and the deliberately-redesigned GPU-safe
/// `f32`/PCG3D primitives, which are held to determinism/range/tiling/
/// continuity properties rather than bit-parity (`DECISIONS.md` §7c).
#[cfg(test)]
mod tests {

    /// `vnoise` with no memo: the pre-2026-12-19 body, the oracle for
    /// `vnoise_memo_returns_the_unmemoised_bits`.
    fn vnoise_unmemoised(x: f64, y: f64, s: i32) -> f64 {
        let (xi, yi) = (x.floor(), y.floor());
        let (xf, yf) = (x - xi, y - yi);
        let u = xf * xf * (3.0 - 2.0 * xf);
        let v = yf * yf * (3.0 - 2.0 * yf);
        let (xi, yi) = (xi as i32, yi as i32);
        let (a, b, c, d) = (hash(xi, yi, s), hash(xi + 1, yi, s), hash(xi, yi + 1, s), hash(xi + 1, yi + 1, s));
        a * (1.0 - u) * (1.0 - v) + b * u * (1.0 - v) + c * (1.0 - u) * v + d * u * v
    }

    /// Protects: the corner memo (zoom fill speed, 2026-12-19) never changes
    /// a noise value. Lookups that hit (many samples per cell, as a deep tile
    /// asks), lookups that alternate seeds on one cell, negative cells, and
    /// cells far apart that share a slot all return the unmemoised bits, and
    /// so do `fbm` and `ridged` built on them. Mutant: key the slot on
    /// `(xi, yi)` alone -> the alternating-seed case goes red.
    #[test]
    fn vnoise_memo_returns_the_unmemoised_bits() {
        let mut n = 0;
        for k in 0..20_000 {
            let (x, y) = (-40.0 + (k % 200) as f64 * 0.013 + (k / 200) as f64 * 1.7, 5.5 - (k / 200) as f64 * 0.031 + (k % 7) as f64 * 0.002);
            for s in [11, 23, 31, 33, 71, -5, 11 + (k % 3)] {
                assert_eq!(vnoise(x, y, s).to_bits(), vnoise_unmemoised(x, y, s).to_bits(), "k={k} s={s}");
                n += 1;
            }
        }
        // One cell at two seeds that share a slot, interleaved: the memo
        // must tell them apart by the seed in its key.
        let s2 = (12..100_000).find(|&t| corner_slot(3, -2, t) == corner_slot(3, -2, 11)).expect("a colliding seed");
        for k in 0..64 {
            let (x, y) = (3.0 + k as f64 / 64.0, -2.0 + k as f64 / 80.0);
            for s in [11, s2] {
                assert_eq!(vnoise(x, y, s).to_bits(), vnoise_unmemoised(x, y, s).to_bits(), "seed {s}");
            }
        }
        // Distant cells: the slot index wraps, so collisions are certain here.
        for k in 0..5_000 {
            let (x, y) = (k as f64 * 977.25 - 2.0e6, (k * 31 % 4093) as f64 * -613.5);
            assert_eq!(vnoise(x, y, 7).to_bits(), vnoise_unmemoised(x, y, 7).to_bits());
        }
        let fbm_ref = |x: f64, y: f64, s: i32| {
            let (mut amp, mut freq, mut sum, mut nrm) = (0.5, 1.0, 0.0, 0.0);
            for o in 0..6i32 {
                sum += amp * vnoise_unmemoised(x * freq, y * freq, s.wrapping_add(o.wrapping_mul(131)));
                nrm += amp;
                amp *= 0.5;
                freq *= 2.0;
            }
            sum / nrm
        };
        for k in 0..2_000 {
            let (x, y) = (k as f64 * 0.0123, 3.0 + k as f64 * 0.0071);
            assert_eq!(fbm(x, y, 235).to_bits(), fbm_ref(x, y, 235).to_bits());
        }
        assert!(n > 100_000);
    }

    /// Protects: the corner memo's `live` flag. An empty slot reads as key
    /// `(0, 0, 0)` with zero corners, and slot 0 is the one cell `(0, 0)` at
    /// seed 0 maps to, so without `live` the very first lookup of that cell on
    /// a thread would return four zeros. Each test thread is fresh, but this
    /// one spawns its own so the claim does not hang on the harness, and asks
    /// seed 0 near the origin first, before any other lookup can fill slot 0.
    /// Mutant: drop `e.live &&` from `corners` -> this goes red and
    /// `vnoise_memo_returns_the_unmemoised_bits` stays green (the original gap).
    #[test]
    fn vnoise_memo_empty_slot_is_not_cell_zero_at_seed_zero() {
        assert_eq!(corner_slot(0, 0, 0), 0, "slot 0 is where an empty slot's key (0, 0, 0) would match");
        std::thread::spawn(|| {
            for (x, y) in [(0.5, 0.5), (0.25, 0.75), (0.5, 0.5)] {
                assert_eq!(vnoise(x, y, 0).to_bits(), vnoise_unmemoised(x, y, 0).to_bits(), "({x}, {y})");
            }
            assert_ne!(vnoise(0.5, 0.5, 0), 0.0, "the oracle itself is not the all-zero an empty slot returns");
        })
        .join()
        .expect("fresh-thread lookups at the origin");
    }

    /// Protects: the memo's size (`CORNER_BITS`), the measured speed of the
    /// deep-zoom tiles (2026-12-20). Fifty interleaved lookup sites, each
    /// walking its own lattice slowly as a deep tile's pixels do (a new cell
    /// every 64 pixels), must hit at least 85 % of the time: every site's
    /// cell is reused, so collisions between sites and the walk's own new
    /// cells are the only misses. The pattern is deterministic, so the rate
    /// is fixed: 0.885 at 1 024 slots. Mutants (run 2026-12-20):
    /// `CORNER_BITS = 6` (the first memo's 64 slots) -> 0.507, and
    /// `CORNER_BITS = 8` -> 0.750, both red.
    #[test]
    fn memo_holds_a_deep_tile_working_set() {
        std::thread::spawn(|| {
            let seeds: Vec<i32> = (0..50).map(|k| 11 + 131 * k).collect();
            let before = MEMO_COUNTS.with(|c| c.get());
            for px in 0..4_096 {
                for (k, &s) in seeds.iter().enumerate() {
                    let x = 100.0 + k as f64 * 7.0 + px as f64 / 64.0;
                    let _ = vnoise(x, -3.25 + k as f64, s);
                }
            }
            let (n, h) = MEMO_COUNTS.with(|c| c.get());
            let rate = (h - before.1) as f64 / (n - before.0) as f64;
            assert!(rate >= 0.85, "memo hit rate {rate:.3}");
        })
        .join()
        .expect("working-set thread");
    }

    use super::*;

    /// `hash`/`fbm` are pure functions of their arguments: same call, same
    /// result, every time.
    #[test]
    fn deterministic_for_same_input() {
        // Protects: `hash`/`fbm` against any hidden non-determinism (e.g. an
        // accidental read of ambient state), which every golden-parity
        // comparison in this crate assumes cannot happen.
        assert_eq!(hash(3, -7, 42), hash(3, -7, 42));
        assert_eq!(fbm(1.5, -2.5, 42), fbm(1.5, -2.5, 42));
    }

    /// `gpu_hash`/`gpu_vnoise` are pure functions of their arguments, same as
    /// the CPU-side `hash`/`fbm` above.
    #[test]
    fn gpu_hash_deterministic_for_same_input() {
        // Protects: `gpu_hash`/`gpu_vnoise` (the GPU-safe redesign) against
        // hidden non-determinism, same reasoning as the CPU-side check above.
        assert_eq!(gpu_hash(3, -7, 42), gpu_hash(3, -7, 42));
        assert_eq!(gpu_vnoise(1.5, -2.5, 42), gpu_vnoise(1.5, -2.5, 42));
    }

    /// `gpu_fbm` is deterministic and its normalised sum stays within [0,1].
    #[test]
    fn gpu_fbm_deterministic_and_in_range() {
        // Protects: `gpu_fbm` against non-determinism and against an
        // amplitude/normalisation bug that would push its output outside the
        // [0,1] band every consumer assumes.
        let a = gpu_fbm(1.5, -2.5, 42);
        let b = gpu_fbm(1.5, -2.5, 42);
        assert_eq!(a, b);
        assert!((0.0..=1.0).contains(&a), "gpu_fbm output {a} out of [0,1]");
    }

    /// `gpu_hash_to_unit_f32` stays within its documented [0,1] inclusive
    /// range across ordinary, negative and extreme lattice coordinates.
    #[test]
    fn gpu_hash_output_range() {
        // Protects: `gpu_hash_to_unit_f32`'s divisor (u32::MAX, giving an
        // inclusive [0,1] range) against a regression toward an exclusive or
        // differently-scaled range, across ordinary, negative and extreme
        // (i32::MIN/MAX) lattice coordinates.
        // gpu_hash_to_unit_f32 divides by u32::MAX, so the theoretical
        // range is [0,1] inclusive (not the old hash's near-open [0,1)
        // via /4294967295.0 -- same divisor, same inclusive endpoint).
        for (x, y, s) in [(0, 0, 0), (100, -100, 5), (i32::MAX, i32::MIN, 1), (-1, -1, -1)] {
            let v = gpu_hash_to_unit_f32(gpu_hash(x, y, s));
            assert!((0.0..=1.0).contains(&v), "gpu_hash({x},{y},{s}) -> {v} out of [0,1]");
        }
    }

    /// `gpu_hash` is not degenerate: adjacent lattice points and seeds must
    /// not collide.
    #[test]
    fn gpu_hash_differs_from_neighbouring_cells() {
        // Protects: `gpu_hash`/`pcg3d` against degenerating into a constant
        // or a trivially-periodic function at small lattice offsets, which
        // would make it useless as a noise source despite passing every
        // determinism/range check above.
        // Not a statistical test suite -- just a sanity check this isn't
        // degenerate (e.g. accidentally constant, or trivially periodic
        // at small lattice offsets) before it's trusted as a noise source.
        let base = gpu_hash(10, 10, 1);
        let neighbours =
            [gpu_hash(11, 10, 1), gpu_hash(10, 11, 1), gpu_hash(9, 10, 1), gpu_hash(10, 9, 1), gpu_hash(10, 10, 2)];
        for n in neighbours {
            assert_ne!(base, n, "adjacent lattice points/seeds must not collide");
        }
    }

    /// `gpu_vnoise` at an exact integer lattice point must equal that
    /// corner's hash directly.
    #[test]
    fn gpu_vnoise_is_continuous_at_lattice_boundaries() {
        // Protects: `gpu_vnoise`'s bilinear corner indexing against an
        // inverted or mis-indexed corner, which a golden test alone might
        // not localise as clearly as this direct lattice-point check does.
        // At an exact integer lattice point, gpu_vnoise(x,y,s) must equal
        // gpu_hash_to_unit_f32(gpu_hash(x,y,s)) directly (u=v=0, so the
        // bilinear blend collapses to corner `a` alone) -- catches an
        // inverted or mis-indexed corner before it reaches golden testing.
        let x = 7i32;
        let y = -3i32;
        let s = 99i32;
        let expected = gpu_hash_to_unit_f32(gpu_hash(x, y, s));
        let actual = gpu_vnoise(x as f32, y as f32, s);
        assert_eq!(expected, actual, "vnoise at an exact lattice point must equal that corner's hash exactly");
    }

    /// `gpu_pvnoise` is deterministic and stays within [0,1].
    #[test]
    fn gpu_pvnoise_deterministic_and_in_range() {
        // Protects: `gpu_pvnoise` against non-determinism and an
        // out-of-[0,1] regression, same reasoning as `gpu_fbm`'s own test.
        let a = gpu_pvnoise(1.5, -2.5, 42, 3);
        let b = gpu_pvnoise(1.5, -2.5, 42, 3);
        assert_eq!(a, b);
        assert!((0.0..=1.0).contains(&a), "gpu_pvnoise output {a} out of [0,1]");
    }

    /// The whole point of `world=true`: the field must genuinely tile on a
    /// cylinder, not merely stay in range. Sampling `p_x` apart on the x
    /// axis (any y, any octave-scaled offset) must land on the same lattice
    /// column, mirroring `pvnoise`'s own `((xi%pX)+pX)%pX` wrap.
    #[test]
    fn gpu_pvnoise_tiles_at_period() {
        // Protects: `gpu_pvnoise`'s Euclidean-mod x-wrap against a
        // regression that would break the cylinder tiling `world=true`
        // depends on, tested both a period to the right and to the left.
        // f32 tolerance, not bit-parity: `x + p_x as f32` shifts which bits
        // land in the fractional part at larger magnitudes, so the two
        // evaluations aren't bit-identical even though they land on the
        // same lattice column -- the wrap itself (mod arithmetic on the
        // floored integer coordinate) is exact; only the leftover `xf`
        // carries ordinary f32 addition rounding.
        let p_x = 5;
        for x in [0.0f32, 1.3, 4.9, -2.25] {
            let a = gpu_pvnoise(x, 2.0, 7, p_x);
            let b = gpu_pvnoise(x + p_x as f32, 2.0, 7, p_x);
            let c = gpu_pvnoise(x - p_x as f32, 2.0, 7, p_x);
            assert!((a - b).abs() < 1e-5, "gpu_pvnoise must tile one period to the right at x={x}: {a} vs {b}");
            assert!((a - c).abs() < 1e-5, "gpu_pvnoise must tile one period to the left at x={x}: {a} vs {c}");
        }
    }

    /// `gpu_pfbm` is deterministic, stays within [0,1], and tiles at its
    /// base period across every octave's own doubled period.
    #[test]
    fn gpu_pfbm_deterministic_in_range_and_tiles() {
        // Protects: `gpu_pfbm` against non-determinism, an out-of-range
        // regression, and a period-doubling mistake that would desync the
        // per-octave period from the per-octave frequency.
        let p_x = 3;
        let a = gpu_pfbm(1.5, -2.5, 42, p_x);
        let b = gpu_pfbm(1.5, -2.5, 42, p_x);
        assert_eq!(a, b);
        assert!((0.0..=1.0).contains(&a), "gpu_pfbm output {a} out of [0,1]");
        // Every octave's own period doubles in lockstep with its frequency
        // (`p = (p*2).max(2)` beside `freq *= 2.0`), so the WHOLE sum tiles
        // at the base period, same as `pfbm` itself.
        let wrapped = gpu_pfbm(1.5 + p_x as f32, -2.5, 42, p_x);
        assert!((a - wrapped).abs() < 1e-4, "gpu_pfbm must tile at its base period like pfbm does: {a} vs {wrapped}");
    }

    /// `gpu_pfbm`'s output stays within the accepted "different noise, same
    /// shape" gap from the CPU-matching `pfbm`, for the same inputs.
    #[test]
    fn gpu_pfbm_matches_cpu_shape_pfbm_within_f32_gap() {
        // Protects: the GPU-safe redesign against silently diverging far
        // outside the accepted "different noise, same shape" gap from its
        // CPU-matching counterpart `pfbm` -- not a parity check.
        // Not bit-parity (DECISIONS.md §7c: the GPU-safe noise family is a
        // deliberate f32/PCG3D redesign, not a port of `hash`) -- just a
        // sanity check that the periodic GPU twin lands in the same
        // ballpark as the CPU-matching `pfbm` for the same inputs, the way
        // `gpu_fbm`'s own tests check against `fbm`.
        let (x, y, s, p_x) = (12.25, -4.5, 17, 4);
        let cpu = pfbm(x as f64, y as f64, s, p_x);
        let gpu = gpu_pfbm(x, y, s, p_x) as f64;
        assert!((cpu - gpu).abs() < 0.5, "gpu_pfbm={gpu} pfbm={cpu} diverged far more than a noise-redesign gap should");
    }

    /// `OUTSTANDING_WORK.md` §2.7 / `GENERATION_PARAMETERS.md`: a seed near
    /// `i32::MAX` used to panic every one of these functions with "attempt
    /// to add with overflow" on `s + o*131`'s sixth octave (`o=5`:
    /// `2_147_483_647 + 655` overflows `i32`) -- in a debug build (this
    /// workspace's `[profile.dev]` does not disable `overflow-checks`,
    /// `cartalith-native/Cargo.toml`), silently wrapping instead in release.
    /// `wrapping_add`/`wrapping_mul` must not panic at the top of the valid
    /// `i32` range, all the way to `i32::MAX` itself.
    #[test]
    fn octave_seed_offset_does_not_overflow_near_i32_max() {
        // Protects: every octave-combining function's `wrapping_add`/
        // `wrapping_mul` seed offset against a regression back toward plain
        // `+`/`*`, which panics in debug (and this workspace's dev profile
        // does not disable overflow-checks) at the top of the valid `i32`
        // range.
        let x = 3.25;
        let y = -7.75;
        for &s in &[i32::MAX, i32::MAX - 1, i32::MAX - 655, i32::MIN, i32::MIN + 1] {
            assert!(fbm(x, y, s).is_finite(), "fbm({s}) not finite");
            assert!(ridged(x, y, s).is_finite(), "ridged({s}) not finite");
            assert!(ridged_oct(x, y, 6, s).is_finite(), "ridged_oct({s}) not finite");
            assert!(pfbm(x, y, s, 64).is_finite(), "pfbm({s}) not finite");
            assert!(pridged(x, y, s, 64).is_finite(), "pridged({s}) not finite");
            assert!(gpu_fbm(x as f32, y as f32, s).is_finite(), "gpu_fbm({s}) not finite");
            assert!(gpu_ridged(x as f32, y as f32, s).is_finite(), "gpu_ridged({s}) not finite");
            assert!(gpu_pfbm(x as f32, y as f32, s, 64).is_finite(), "gpu_pfbm({s}) not finite");
        }
    }

    /// Mutation/regression guard for the fix above: at an ordinary seed,
    /// `s.wrapping_add(o.wrapping_mul(131))` must produce bit-for-bit the
    /// same output as the old unchecked `s + o*131` did (proven exact JS
    /// `ToInt32` parity in `fbm`'s doc comment, and re-verified directly: a
    /// scratch harness ran the pre-change `s + o*131` source and this
    /// `wrapping_add`/`wrapping_mul` source side by side at seed 42 and got
    /// identical `f64::to_bits()` for every function below). Values pinned
    /// as hex bit patterns, not decimal literals, so no reformatting can
    /// quietly round them.
    #[test]
    fn octave_seed_offset_matches_pre_fix_output_at_ordinary_seed() {
        // Protects: the overflow-safety fix above against changing output at
        // ordinary (non-extreme) seeds -- pinned bit patterns so the
        // overflow fix is proven a no-op there, not just "still finite".
        let x = 3.25;
        let y = -7.75;
        let s = 42;
        assert_eq!(fbm(x, y, s).to_bits(), 0x3fd9b0ccdc73c10e);
        assert_eq!(ridged(x, y, s).to_bits(), 0x3fd8600d8acb0874);
        assert_eq!(ridged_oct(x, y, 5, s).to_bits(), 0x3fd8c33a0ac0820e);
        assert_eq!(pfbm(x, y, s, 64).to_bits(), 0x3fd9b0ccdc73c10e);
        assert_eq!(pridged(x, y, s, 64).to_bits(), 0x3fd8600d8acb0874);
    }
}
