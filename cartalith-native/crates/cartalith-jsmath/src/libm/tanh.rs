//! `Math.tanh` as V8 computes it (`REFACTOR_PLAN.md` FX-10d, 2026-12-23), for the soft limit on the detail between the
//! grid's cells (`cartalith_terrain::amplify::soft_cap`), from which cut-out regions are made.
//!
//! **Why:** as [`super::pow`]: one seed, one world on every device (Ruling LE). Only `+ - * /` and integer operations.
//!
//! **Source:** FreeBSD msun `s_expm1.c` (from its Rust port in the `libm` crate 0.2.16, MIT) and the Sun FDLIBM `s_tanh.c`
//! branches that V8's `src/base/ieee754.cc` ports. Their notice, which must stay:
//!
//! > Copyright (C) 1993 by Sun Microsystems, Inc. All rights reserved.
//! > Permission to use, copy, modify, and distribute this software is freely
//! > granted, provided that this notice is preserved.
//!
//! **Must never** be simplified: the order of the sums is the result.

/// `Math.tanh(x)`: `1 - 2 / (expm1(2|x|) + 2)` from 1 up, `-t / (t + 2)` with `t = expm1(-2|x|)` below, 1 from 22 up. Odd, NaN
/// for NaN. Equal to `node` v26.15.1 on every argument of `tools/tanh.js` (FX-10d's evidence, which has the count).
pub fn js_tanh(x: f64) -> f64 {
    let a = x.abs();
    // 2^-28 and 22: fdlibm s_tanh.c's own limits.
    if x.is_nan() || a < 3.725290298461914e-9 {
        return x;
    }
    let z = if a >= 22.0 {
        1.0
    } else if a >= 1.0 {
        1.0 - 2.0 / (expm1(2.0 * a) + 2.0)
    } else {
        let t = expm1(-2.0 * a);
        -t / (t + 2.0)
    };
    if x < 0.0 { -z } else { z }
}

/// FDLIBM `expm1`: `e^x - 1` without losing the digits of a small `x`. Not public: only [`js_tanh`] has a use for it.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
fn expm1(mut x: f64) -> f64 {
    const O_THRESHOLD: f64 = 7.09782712893383973096e+02; // fdlibm s_expm1.c 0x40862E42, 0xFEFA39EF
    const LN2_HI: f64 = 6.93147180369123816490e-01; // fdlibm s_expm1.c 0x3fe62e42, 0xfee00000
    const LN2_LO: f64 = 1.90821492927058770002e-10; // fdlibm s_expm1.c 0x3dea39ef, 0x35793c76
    const INVLN2: f64 = 1.44269504088896338700e+00; // fdlibm s_expm1.c 0x3ff71547, 0x652b82fe
    const Q1: f64 = -3.33333333333331316428e-02; // fdlibm s_expm1.c BFA11111 111110F4
    const Q2: f64 = 1.58730158725481460165e-03; // fdlibm s_expm1.c 3F5A01A0 19FE5585
    const Q3: f64 = -7.93650757867487942473e-05; // fdlibm s_expm1.c BF14CE19 9EAADBB7
    const Q4: f64 = 4.00821782732936239552e-06; // fdlibm s_expm1.c 3ED0CFCA 86E65239
    const Q5: f64 = -2.01099218183624371326e-07; // fdlibm s_expm1.c BE8AFDB7 6E09C32D

    let hi: f64;
    let lo: f64;
    let k: i32;
    let c: f64;
    let mut t: f64;
    let mut y: f64;

    let mut ui = x.to_bits();
    let hx = ((ui >> 32) & 0x7fffffff) as u32;
    let sign = (ui >> 63) as i32;

    /* filter out huge and non-finite argument */
    if hx >= 0x4043687A {
        /* if |x|>=56*ln2 */
        if x.is_nan() {
            return x;
        }
        if sign != 0 {
            return -1.0;
        }
        if x > O_THRESHOLD {
            x *= f64::from_bits(0x7fe0000000000000);
            return x;
        }
    }

    /* argument reduction */
    if hx > 0x3fd62e42 {
        /* if  |x| > 0.5 ln2 */
        if hx < 0x3FF0A2B2 {
            /* and |x| < 1.5 ln2 */
            if sign == 0 {
                hi = x - LN2_HI;
                lo = LN2_LO;
                k = 1;
            } else {
                hi = x + LN2_HI;
                lo = -LN2_LO;
                k = -1;
            }
        } else {
            k = (INVLN2 * x + if sign != 0 { -0.5 } else { 0.5 }) as i32;
            t = k as f64;
            hi = x - t * LN2_HI; /* t*ln2_hi is exact here */
            lo = t * LN2_LO;
        }
        x = hi - lo;
        c = (hi - x) - lo;
    } else if hx < 0x3c900000 {
        /* |x| < 2**-54, return x */
        return x;
    } else {
        c = 0.0;
        k = 0;
    }

    /* x is now in primary range */
    let hfx = 0.5 * x;
    let hxs = x * hfx;
    let r1 = 1.0 + hxs * (Q1 + hxs * (Q2 + hxs * (Q3 + hxs * (Q4 + hxs * Q5))));
    t = 3.0 - r1 * hfx;
    let mut e = hxs * ((r1 - t) / (6.0 - x * t));
    if k == 0 {
        /* c is 0 */
        return x - (x * e - hxs);
    }
    e = x * (e - c) - c;
    e -= hxs;
    /* exp(x) ~ 2^k (x_reduced - e + 1) */
    if k == -1 {
        return 0.5 * (x - e) - 0.5;
    }
    if k == 1 {
        if x < -0.25 {
            return -2.0 * (e - (x + 0.5));
        }
        return 1.0 + 2.0 * (x - e);
    }
    ui = ((0x3ff + k) as u64) << 52; /* 2^k */
    let twopk = f64::from_bits(ui);
    if !(0..=56).contains(&k) {
        /* suffice to return exp(x)-1 */
        y = x - e + 1.0;
        if k == 1024 {
            y = y * 2.0 * f64::from_bits(0x7fe0000000000000);
        } else {
            y = y * twopk;
        }
        return y - 1.0;
    }
    ui = ((0x3ff - k) as u64) << 52; /* 2^-k */
    let uf = f64::from_bits(ui);
    if k < 20 {
        y = (x - e + (1.0 - uf)) * twopk;
    } else {
        y = (x - (e + uf) + 1.0) * twopk;
    }
    y
}

#[cfg(test)]
mod tests {
    use super::js_tanh;

    /// Protects: V8's own answers, one or more in each branch of [`js_tanh`] and of `expm1` (read off `node` v26.15.1, `tools/tanh.js`).
    /// MUTATION: `>= 1.0` to `>= 2.0` (the other formula between 1 and 2), or any digit of `Q1`, is red.
    #[test]
    fn golden_js_tanh() {
        const T: &[(f64, u64)] = &[
            (0.0, 0x0000000000000000),
            (1e-9, 0x3e112e0be826d695),
            (0.0001, 0x3f1a36e2e9a4f663),
            (0.1, 0x3fb983d7795f413a),
            (0.17, 0x3fc58d8296a405bc),
            (0.2554, 0x3fcfff9b3e30a278),
            (0.3, 0x3fd2a4dda7d914fa),
            (0.45, 0x3fdb0064af70e0ba),
            (0.52, 0x3fde92a312640003),
            (0.6, 0x3fe12f8292d2ccfc),
            (0.77, 0x3fe4b3a5640eeeb8),
            (0.95, 0x3fe7ac4d816b6c0c),
            (1.0, 0x3fe85efab514f394),
            (1.1, 0x3fe99db01fde2405),
            (1.37, 0x3fec1e3f17389c1c),
            (1.9, 0x3fee997f4c3bcd48),
            (2.5, 0x3fef9258260a71c2),
            (4.3, 0x3feffcfbf24c0955),
            (7.7, 0x3fefffff23d39f08),
            (12.9, 0x3feffffffffe48e2),
            (19.6, 0x3ff0000000000000),
            (21.9, 0x3ff0000000000000),
            (22.0, 0x3ff0000000000000),
            (400.0, 0x3ff0000000000000),
            (f64::INFINITY, 0x3ff0000000000000),
        ];
        for &(x, bits) in T {
            assert_eq!(js_tanh(x).to_bits(), bits, "tanh({x:e})");
            assert_eq!(js_tanh(-x).to_bits(), bits ^ (1 << 63), "tanh(-{x:e})");
        }
        assert!(js_tanh(f64::NAN).is_nan());
        assert_eq!(js_tanh(-0.0).to_bits(), (-0.0f64).to_bits());
    }
}
