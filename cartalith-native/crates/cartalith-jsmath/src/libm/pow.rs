//! `Math.pow`, `Math.tan` and `Math.log2` as V8 computes them: the three
//! functions [`super`] did not have (`REFACTOR_PLAN.md` FX-10b/c, 2026-12-22).
//!
//! **Why:** one seed must give one world on every device (Ruling LE). `f64::powf`,
//! `f64::tan` and `f64::log2` call the platform's C library, which is another
//! implementation on Windows than on Android. These use only `+ - * /`, `sqrt` and
//! integer operations, which IEEE-754 fixes to the last bit everywhere.
//!
//! **Source:** FreeBSD msun `e_pow.c`, `k_tan.c` and `e_log2.c`, the descendants of
//! the Sun FDLIBM that V8's `src/base/ieee754.cc` ports, taken from their Rust port
//! in the `libm` crate 0.2.16 (MIT). Their notice, which must stay:
//!
//! > Copyright (C) 1993, 2004 by Sun Microsystems, Inc. All rights reserved.
//! > Permission to use, copy, modify, and distribute this software is freely
//! > granted, provided that this notice is preserved.
//!
//! **Must never** be simplified: the word splits keep partial products exact, and
//! the order of the sums is the result. Constants are the C's own digits.

use super::{hi_word, rem_pio2, HUGE_ARG_HI};

/// FDLIBM `SET_LOW_WORD`: `x` with its low 32 bits replaced.
fn set_low_word(x: f64, lo: u32) -> f64 {
    f64::from_bits((x.to_bits() & 0xffff_ffff_0000_0000) | u64::from(lo))
}

/// FDLIBM `SET_HIGH_WORD`: `x` with its high 32 bits replaced.
fn set_high_word(x: f64, hi: u32) -> f64 {
    f64::from_bits((x.to_bits() & 0x0000_0000_ffff_ffff) | (u64::from(hi) << 32))
}

/// `Math.pow(x, y)`.
///
/// **Which `Math.pow`.** V8 has its own port and, since the flag `--use-std-math-pow` is on
/// by default, normally calls the platform's `pow` instead, so the default answer of
/// `node` is itself not the same on every device. This is V8's own port: it equals
/// `node --no-use-std-math-pow` (v26.15.1) on 500 484 of 500 484 arguments. Against the
/// default `node` on Windows it differs by a last bit on about 10 % of arguments, and
/// after rounding to `f32` on none of 4 million.
///
/// Two answers are JavaScript's and not C's, both read off `node`: a NaN exponent
/// gives NaN even for base 1, and `(+-1) ** (+-Infinity)` is NaN.
pub fn js_pow(x: f64, y: f64) -> f64 {
    if y.is_nan() || (x.abs() == 1.0 && y.is_infinite()) {
        return f64::NAN;
    }
    ieee754_pow(x, y)
}

/// FDLIBM `__ieee754_pow`: `log2(x)` in two pieces, times `y`, then `2^` of that.
/// Not public: it answers 1 where JavaScript answers NaN (see [`js_pow`]).
#[allow(clippy::excessive_precision, clippy::approx_constant, clippy::eq_op, clippy::needless_late_init)]
fn ieee754_pow(x: f64, y: f64) -> f64 {
    const BP: [f64; 2] = [1.0, 1.5]; // fdlibm e_pow.c
    const DP_H: [f64; 2] = [0.0, 5.84962487220764160156e-01]; // fdlibm e_pow.c 0x3fe2b803_40000000
    const DP_L: [f64; 2] = [0.0, 1.35003920212974897128e-08]; // fdlibm e_pow.c 0x3E4CFDEB, 0x43CFD006
    const TWO53: f64 = 9007199254740992.0; // fdlibm e_pow.c 0x43400000_00000000
    const HUGE: f64 = 1.0e300; // fdlibm e_pow.c
    const TINY: f64 = 1.0e-300; // fdlibm e_pow.c
    // poly coefs for (3/2)*(log(x)-2s-2/3*s**3:
    const L1: f64 = 5.99999999999994648725e-01; // fdlibm e_pow.c 0x3fe33333_33333303
    const L2: f64 = 4.28571428578550184252e-01; // fdlibm e_pow.c 0x3fdb6db6_db6fabff
    const L3: f64 = 3.33333329818377432918e-01; // fdlibm e_pow.c 0x3fd55555_518f264d
    const L4: f64 = 2.72728123808534006489e-01; // fdlibm e_pow.c 0x3fd17460_a91d4101
    const L5: f64 = 2.30660745775561754067e-01; // fdlibm e_pow.c 0x3fcd864a_93c9db65
    const L6: f64 = 2.06975017800338417784e-01; // fdlibm e_pow.c 0x3fca7e28_4a454eef
    const P1: f64 = 1.66666666666666019037e-01; // fdlibm e_pow.c 0x3fc55555_5555553e
    const P2: f64 = -2.77777777770155933842e-03; // fdlibm e_pow.c 0xbf66c16c_16bebd93
    const P3: f64 = 6.61375632143793436117e-05; // fdlibm e_pow.c 0x3f11566a_af25de2c
    const P4: f64 = -1.65339022054652515390e-06; // fdlibm e_pow.c 0xbebbbd41_c5d26bf1
    const P5: f64 = 4.13813679705723846039e-08; // fdlibm e_pow.c 0x3e663769_72bea4d0
    const LG2: f64 = 6.93147180559945286227e-01; // fdlibm e_pow.c 0x3fe62e42_fefa39ef
    const LG2_H: f64 = 6.93147182464599609375e-01; // fdlibm e_pow.c 0x3fe62e43_00000000
    const LG2_L: f64 = -1.90465429995776804525e-09; // fdlibm e_pow.c 0xbe205c61_0ca86c39
    const OVT: f64 = 8.0085662595372944372e-017; // fdlibm e_pow.c -(1024-log2(ovfl+.5ulp))
    const CP: f64 = 9.61796693925975554329e-01; // fdlibm e_pow.c 0x3feec709_dc3a03fd =2/(3ln2)
    const CP_H: f64 = 9.61796700954437255859e-01; // fdlibm e_pow.c 0x3feec709_e0000000 =(float)cp
    const CP_L: f64 = -7.02846165095275826516e-09; // fdlibm e_pow.c 0xbe3e2fe0_145b01f5 =tail of cp_h
    const IVLN2: f64 = 1.44269504088896338700e+00; // fdlibm e_pow.c 0x3ff71547_652b82fe =1/ln2
    const IVLN2_H: f64 = 1.44269502162933349609e+00; // fdlibm e_pow.c 0x3ff71547_60000000 =24b 1/ln2
    const IVLN2_L: f64 = 1.92596299112661746887e-08; // fdlibm e_pow.c 0x3e54ae0b_f85ddf44 =1/ln2 tail

    let t1: f64;
    let t2: f64;

    let (hx, lx): (i32, u32) = ((x.to_bits() >> 32) as i32, x.to_bits() as u32);
    let (hy, ly): (i32, u32) = ((y.to_bits() >> 32) as i32, y.to_bits() as u32);

    let mut ix: i32 = hx & 0x7fffffff_i32;
    let iy: i32 = hy & 0x7fffffff_i32;

    /* x**0 = 1, even if x is NaN */
    if ((iy as u32) | ly) == 0 {
        return 1.0;
    }

    /* 1**y = 1, even if y is NaN */
    if hx == 0x3ff00000 && lx == 0 {
        return 1.0;
    }

    /* NaN if either arg is NaN */
    if ix > 0x7ff00000
        || (ix == 0x7ff00000 && lx != 0)
        || iy > 0x7ff00000
        || (iy == 0x7ff00000 && ly != 0)
    {
        return x + y;
    }

    /* determine if y is an odd int when x < 0
     * yisint = 0       ... y is not an integer
     * yisint = 1       ... y is an odd int
     * yisint = 2       ... y is an even int
     */
    let mut yisint: i32 = 0;
    let mut k: i32;
    let mut j: i32;
    if hx < 0 {
        if iy >= 0x43400000 {
            yisint = 2; /* even integer y */
        } else if iy >= 0x3ff00000 {
            k = (iy >> 20) - 0x3ff; /* exponent */

            if k > 20 {
                j = (ly >> (52 - k)) as i32;

                if (j << (52 - k)) == (ly as i32) {
                    yisint = 2 - (j & 1);
                }
            } else if ly == 0 {
                j = iy >> (20 - k);

                if (j << (20 - k)) == iy {
                    yisint = 2 - (j & 1);
                }
            }
        }
    }

    if ly == 0 {
        /* special value of y */
        if iy == 0x7ff00000 {
            /* y is +-inf */

            return if ((ix - 0x3ff00000) | (lx as i32)) == 0 {
                /* (-1)**+-inf is 1 */
                1.0
            } else if ix >= 0x3ff00000 {
                /* (|x|>1)**+-inf = inf,0 */
                if hy >= 0 { y } else { 0.0 }
            } else {
                /* (|x|<1)**+-inf = 0,inf */
                if hy >= 0 { 0.0 } else { -y }
            };
        }

        if iy == 0x3ff00000 {
            /* y is +-1 */
            return if hy >= 0 { x } else { 1.0 / x };
        }

        if hy == 0x40000000 {
            /* y is 2 */
            return x * x;
        }

        if hy == 0x3fe00000 {
            /* y is 0.5 */
            if hx >= 0 {
                /* x >= +0 */
                return x.sqrt();
            }
        }
    }

    let mut ax: f64 = x.abs();
    if lx == 0 {
        /* special value of x */
        if ix == 0x7ff00000 || ix == 0 || ix == 0x3ff00000 {
            /* x is +-0,+-inf,+-1 */
            let mut z: f64 = ax;

            if hy < 0 {
                /* z = (1/|x|) */
                z = 1.0 / z;
            }

            if hx < 0 {
                if ((ix - 0x3ff00000) | yisint) == 0 {
                    z = (z - z) / (z - z); /* (-1)**non-int is NaN */
                } else if yisint == 1 {
                    z = -z; /* (x<0)**odd = -(|x|**odd) */
                }
            }

            return z;
        }
    }

    let mut s: f64 = 1.0; /* sign of result */
    if hx < 0 {
        if yisint == 0 {
            /* (x<0)**(non-int) is NaN */
            return (x - x) / (x - x);
        }

        if yisint == 1 {
            /* (x<0)**(odd int) */
            s = -1.0;
        }
    }

    /* |y| is HUGE */
    if iy > 0x41e00000 {
        /* if |y| > 2**31 */
        if iy > 0x43f00000 {
            /* if |y| > 2**64, must o/uflow */
            if ix <= 0x3fefffff {
                return if hy < 0 { HUGE * HUGE } else { TINY * TINY };
            }

            if ix >= 0x3ff00000 {
                return if hy > 0 { HUGE * HUGE } else { TINY * TINY };
            }
        }

        /* over/underflow if x is not close to one */
        if ix < 0x3fefffff {
            return if hy < 0 {
                s * HUGE * HUGE
            } else {
                s * TINY * TINY
            };
        }
        if ix > 0x3ff00000 {
            return if hy > 0 {
                s * HUGE * HUGE
            } else {
                s * TINY * TINY
            };
        }

        /* now |1-x| is TINY <= 2**-20, suffice to compute
        log(x) by x-x^2/2+x^3/3-x^4/4 */
        let t: f64 = ax - 1.0; /* t has 20 trailing zeros */
        let w: f64 = (t * t) * (0.5 - t * (0.3333333333333333333333 - t * 0.25));
        let u: f64 = IVLN2_H * t; /* ivln2_h has 21 sig. bits */
        let v: f64 = t * IVLN2_L - w * IVLN2;
        t1 = set_low_word(u + v, 0);
        t2 = v - (t1 - u);
    } else {
        // double ss,s2,s_h,s_l,t_h,t_l;
        let mut n: i32 = 0;

        if ix < 0x00100000 {
            /* take care subnormal number */
            ax *= TWO53;
            n -= 53;
            ix = hi_word(ax) as i32;
        }

        n += (ix >> 20) - 0x3ff;
        j = ix & 0x000fffff;

        /* determine interval */
        let k: i32;
        ix = j | 0x3ff00000; /* normalize ix */
        if j <= 0x3988E {
            /* |x|<sqrt(3/2) */
            k = 0;
        } else if j < 0xBB67A {
            /* |x|<sqrt(3)   */
            k = 1;
        } else {
            k = 0;
            n += 1;
            ix -= 0x00100000;
        }
        ax = set_high_word(ax, ix as u32);

        /* compute ss = s_h+s_l = (x-1)/(x+1) or (x-1.5)/(x+1.5) */
        let u: f64 = ax - BP[k as usize]; /* bp[0]=1.0, bp[1]=1.5 */
        let v: f64 = 1.0 / (ax + BP[k as usize]);
        let ss: f64 = u * v;
        let s_h = set_low_word(ss, 0);

        /* t_h=ax+bp[k] High */
        let t_h: f64 = set_high_word(
            0.0,
            ((ix as u32 >> 1) | 0x20000000) + 0x00080000 + ((k as u32) << 18),
        );
        let t_l: f64 = ax - (t_h - BP[k as usize]);
        let s_l: f64 = v * ((u - s_h * t_h) - s_h * t_l);

        /* compute log(ax) */
        let s2: f64 = ss * ss;
        let mut r: f64 = s2 * s2 * (L1 + s2 * (L2 + s2 * (L3 + s2 * (L4 + s2 * (L5 + s2 * L6)))));
        r += s_l * (s_h + ss);
        let s2: f64 = s_h * s_h;
        let t_h: f64 = set_low_word(3.0 + s2 + r, 0);
        let t_l: f64 = r - ((t_h - 3.0) - s2);

        /* u+v = ss*(1+...) */
        let u: f64 = s_h * t_h;
        let v: f64 = s_l * t_h + t_l * ss;

        /* 2/(3log2)*(ss+...) */
        let p_h: f64 = set_low_word(u + v, 0);
        let p_l = v - (p_h - u);
        let z_h: f64 = CP_H * p_h; /* cp_h+cp_l = 2/(3*log2) */
        let z_l: f64 = CP_L * p_h + p_l * CP + DP_L[k as usize];

        /* log2(ax) = (ss+..)*2/(3*log2) = n + dp_h + z_h + z_l */
        let t: f64 = n as f64;
        t1 = set_low_word(((z_h + z_l) + DP_H[k as usize]) + t, 0);
        t2 = z_l - (((t1 - t) - DP_H[k as usize]) - z_h);
    }

    /* split up y into y1+y2 and compute (y1+y2)*(t1+t2) */
    let y1: f64 = set_low_word(y, 0);
    let p_l: f64 = (y - y1) * t1 + y * t2;
    let mut p_h: f64 = y1 * t1;
    let z: f64 = p_l + p_h;
    let mut j: i32 = (z.to_bits() >> 32) as i32;
    let i: i32 = z.to_bits() as i32;

    if j >= 0x40900000 {
        /* z >= 1024 */
        if (j - 0x40900000) | i != 0 {
            /* if z > 1024 */
            return s * HUGE * HUGE; /* overflow */
        }

        if p_l + OVT > z - p_h {
            return s * HUGE * HUGE; /* overflow */
        }
    } else if (j & 0x7fffffff) >= 0x4090cc00 {
        /* z <= -1075 */
        if (((j as u32) - 0xc090cc00) | (i as u32)) != 0 {
            /* z < -1075 */
            return s * TINY * TINY; /* underflow */
        }

        if p_l <= z - p_h {
            return s * TINY * TINY; /* underflow */
        }
    }

    /* compute 2**(p_h+p_l) */
    let i: i32 = j & 0x7fffffff_i32;
    k = (i >> 20) - 0x3ff;
    let mut n: i32 = 0;

    if i > 0x3fe00000 {
        /* if |z| > 0.5, set n = [z+0.5] */
        n = j + (0x00100000 >> (k + 1));
        k = ((n & 0x7fffffff) >> 20) - 0x3ff; /* new k for n */
        let t: f64 = set_high_word(0.0, (n & !(0x000fffff >> k)) as u32);
        n = ((n & 0x000fffff) | 0x00100000) >> (20 - k);
        if j < 0 {
            n = -n;
        }
        p_h -= t;
    }

    let t: f64 = set_low_word(p_l + p_h, 0);
    let u: f64 = t * LG2_H;
    let v: f64 = (p_l - (t - p_h)) * LG2 + t * LG2_L;
    let mut z: f64 = u + v;
    let w: f64 = v - (z - u);
    let t: f64 = z * z;
    let t1: f64 = z - t * (P1 + t * (P2 + t * (P3 + t * (P4 + t * P5))));
    // V8's own bracket: FDLIBM has `(z*t1)/(t1-2) - (w+z*w)`. V8's port divides by the whole
    // difference, and only that form equals it (the C's form differs on 4 % of arguments).
    let r: f64 = (z * t1) / ((t1 - 2.0) - (w + z * w));
    z = 1.0 - (r - z);
    j = hi_word(z) as i32;
    j += n << 20;

    if (j >> 20) <= 0 {
        /* subnormal output: `scalbn(z, n)`, with one rounding (the first product is exact) */
        z = z * f64::from_bits(((n + 54 + 1023) as u64) << 52) * f64::from_bits(((1023 - 54) as u64) << 52);
    } else {
        z = set_high_word(z, j as u32);
    }

    s * z
}

/// `Math.tan(x)`.
///
/// Like [`super::js_sin`], it hands `|x| >= 2^19 * pi/2` to the platform, because the
/// Payne-Hanek reduction is not ported (see [`rem_pio2`]); no angle here gets there.
#[allow(clippy::eq_op)]
pub fn js_tan(x: f64) -> f64 {
    let ix = hi_word(x) & 0x7fff_ffff;
    if ix <= 0x3fe9_21fb {
        // |x| < 2^-28: tan(x) == x.
        return if ix < 0x3e30_0000 { x } else { kernel_tan(x, 0.0, 0) };
    }
    if ix >= 0x7ff0_0000 {
        return x - x; // tan(Inf) and tan(NaN) are NaN
    }
    if ix > HUGE_ARG_HI {
        return x.tan();
    }
    let mut y = [0.0f64; 2];
    let n = rem_pio2(x, &mut y);
    kernel_tan(y[0], y[1], n & 1)
}

/// FDLIBM `__kernel_tan`: `tan(x + y)` for `|x| <= pi/4`, or `-1 / tan(x + y)` when
/// `odd` is 1. Not public: it is only correct inside that interval.
#[allow(clippy::excessive_precision, clippy::approx_constant)]
fn kernel_tan(mut x: f64, mut y: f64, odd: i32) -> f64 {
    // fdlibm k_tan.c T: the odd minimax polynomial of tan on [0, 0.67434]
    const T: [f64; 13] = [
        3.33333333333334091986e-01,  /* 3FD55555, 55555563 */
        1.33333333333201242699e-01,  /* 3FC11111, 1110FE7A */
        5.39682539762260521377e-02,  /* 3FABA1BA, 1BB341FE */
        2.18694882948595424599e-02,  /* 3F9664F4, 8406D637 */
        8.86323982359930005737e-03,  /* 3F8226E3, E96E8493 */
        3.59207910759131235356e-03,  /* 3F6D6D22, C9560328 */
        1.45620945432529025516e-03,  /* 3F57DBC8, FEE08315 */
        5.88041240820264096874e-04,  /* 3F4344D8, F2F26501 */
        2.46463134818469906812e-04,  /* 3F3026F7, 1A8D1068 */
        7.81794442939557092300e-05,  /* 3F147E88, A03792A6 */
        7.14072491382608190305e-05,  /* 3F12B80F, 32F0A7E9 */
        -1.85586374855275456654e-05, /* BEF375CB, DB605373 */
        2.59073051863633712884e-05,  /* 3EFB2A70, 74BF7AD4 */
    ];
    const PIO4: f64 = 7.85398163397448278999e-01; // fdlibm k_tan.c pio4: high half of pi/4
    const PIO4_LO: f64 = 3.06161699786838301793e-17; // fdlibm k_tan.c pio4lo: low half of pi/4
    let hx = hi_word(x);
    let big = (hx & 0x7fffffff) >= 0x3FE59428; /* |x| >= 0.6744 */
    if big {
        let sign = hx >> 31;
        if sign != 0 {
            x = -x;
            y = -y;
        }
        x = (PIO4 - x) + (PIO4_LO - y);
        y = 0.0;
    }
    let z = x * x;
    let w = z * z;
    /*
     * Break x^5*(T[1]+x^2*T[2]+...) into
     * x^5(T[1]+x^4*T[3]+...+x^20*T[11]) +
     * x^5(x^2*(T[2]+x^4*T[4]+...+x^22*[T12]))
     */
    let r = T[1] + w * (T[3] + w * (T[5] + w * (T[7] + w * (T[9] + w * T[11]))));
    let v = z * (T[2] + w * (T[4] + w * (T[6] + w * (T[8] + w * (T[10] + w * T[12])))));
    let s = z * x;
    let r = y + z * (s * (r + v) + y) + s * T[0];
    let w = x + r;
    if big {
        let sign = hx >> 31;
        let s = 1.0 - 2.0 * odd as f64;
        let v = s - 2.0 * (x + (r - w * w / (w + s)));
        return if sign != 0 { -v } else { v };
    }
    if odd == 0 {
        return w;
    }
    /* -1.0/(x+r) has up to 2ulp error, so compute it accurately */
    let w0 = set_low_word(w, 0);
    let v = r - (w0 - x); /* w0+v = r+x */
    let a = -1.0 / w;
    let a0 = set_low_word(a, 0);
    a0 + a * (1.0 + a0 * w0 + a0 * v)
}

/// `Math.log2(x)`: FDLIBM's `log` kernel, scaled by a two-part `1 / ln 2` so that a
/// power of two gives its exact exponent.
#[allow(clippy::excessive_precision, clippy::eq_op, clippy::needless_late_init)]
pub fn js_log2(mut x: f64) -> f64 {
    const IVLN2HI: f64 = 1.44269504072144627571e+00; // fdlibm e_log2.c 0x3ff71547, 0x65200000
    const IVLN2LO: f64 = 1.67517131648865118353e-10; // fdlibm e_log2.c 0x3de705fc, 0x2eefa200
    const LG1: f64 = 6.666666666666735130e-01; // fdlibm e_log2.c 3FE55555 55555593
    const LG2: f64 = 3.999999999940941908e-01; // fdlibm e_log2.c 3FD99999 9997FA04
    const LG3: f64 = 2.857142874366239149e-01; // fdlibm e_log2.c 3FD24924 94229359
    const LG4: f64 = 2.222219843214978396e-01; // fdlibm e_log2.c 3FCC71C5 1D8E78AF
    const LG5: f64 = 1.818357216161805012e-01; // fdlibm e_log2.c 3FC74664 96CB03DE
    const LG6: f64 = 1.531383769920937332e-01; // fdlibm e_log2.c 3FC39A09 D078C69F
    const LG7: f64 = 1.479819860511658591e-01; // fdlibm e_log2.c 3FC2F112 DF3E5244
    let x1p54 = f64::from_bits(0x4350000000000000); // 0x1p54 === 2 ^ 54

    let mut ui: u64 = x.to_bits();
    let hfsq: f64;
    let f: f64;
    let s: f64;
    let z: f64;
    let r: f64;
    let mut w: f64;
    let t1: f64;
    let t2: f64;
    let y: f64;
    let mut hi: f64;
    let lo: f64;
    let mut val_hi: f64;
    let mut val_lo: f64;
    let mut hx: u32;
    let mut k: i32;

    hx = (ui >> 32) as u32;
    k = 0;
    if hx < 0x00100000 || (hx >> 31) > 0 {
        if ui << 1 == 0 {
            return -1.0 / (x * x); /* log(+-0)=-inf */
        }
        if (hx >> 31) > 0 {
            return (x - x) / 0.0; /* log(-#) = NaN */
        }
        /* subnormal number, scale x up */
        k -= 54;
        x *= x1p54;
        ui = x.to_bits();
        hx = (ui >> 32) as u32;
    } else if hx >= 0x7ff00000 {
        return x;
    } else if hx == 0x3ff00000 && ui << 32 == 0 {
        return 0.;
    }

    /* reduce x into [sqrt(2)/2, sqrt(2)] */
    hx += 0x3ff00000 - 0x3fe6a09e;
    k += (hx >> 20) as i32 - 0x3ff;
    hx = (hx & 0x000fffff) + 0x3fe6a09e;
    ui = ((hx as u64) << 32) | (ui & 0xffffffff);
    x = f64::from_bits(ui);

    f = x - 1.0;
    hfsq = 0.5 * f * f;
    s = f / (2.0 + f);
    z = s * s;
    w = z * z;
    t1 = w * (LG2 + w * (LG4 + w * LG6));
    t2 = z * (LG1 + w * (LG3 + w * (LG5 + w * LG7)));
    r = t2 + t1;

    /* hi+lo = f - hfsq + s*(hfsq+R) ~ log(1+f) */
    hi = f - hfsq;
    ui = hi.to_bits();
    ui &= (-1i64 as u64) << 32;
    hi = f64::from_bits(ui);
    lo = f - hi - hfsq + s * (hfsq + r);

    val_hi = hi * IVLN2HI;
    val_lo = (lo + hi) * IVLN2LO + lo * IVLN2HI;

    /* spadd(val_hi, val_lo, y), except for not using double_t: */
    y = k.into();
    w = y + val_hi;
    val_lo += (y - w) + val_hi;
    val_hi = w;

    val_lo + val_hi
}

/// What V8 answers, read off `node --no-use-std-math-pow` v26.15.1 by the evidence folder's
/// `cap.js` (`refactor-r1.5-fx10bc-2026-12-22/`), as bit patterns: every branch, both
/// zeros, the infinities, NaN, and arguments our own sites pass.
#[cfg(test)]
mod tests {
    use super::*;

    const POW: &[(u64, u64, u64)] = &[
        (0x0000000000000000, 0x0000000000000000, 0x3ff0000000000000),
        (0x7ff8000000000000, 0x0000000000000000, 0x3ff0000000000000),
        (0x3ff0000000000000, 0x7ff8000000000000, 0x7ff8000000000000),
        (0x7ff8000000000000, 0x3ff0000000000000, 0x7ff8000000000000),
        (0x4000000000000000, 0x7ff8000000000000, 0x7ff8000000000000),
        (0x3ff0000000000000, 0x7ff0000000000000, 0xfff8000000000000),
        (0xbff0000000000000, 0x7ff0000000000000, 0xfff8000000000000),
        (0xbff0000000000000, 0xfff0000000000000, 0xfff8000000000000),
        (0x4000000000000000, 0x7ff0000000000000, 0x7ff0000000000000),
        (0x4000000000000000, 0xfff0000000000000, 0x0000000000000000),
        (0x3fe0000000000000, 0x7ff0000000000000, 0x0000000000000000),
        (0x3fe0000000000000, 0xfff0000000000000, 0x7ff0000000000000),
        (0x0000000000000000, 0x4008000000000000, 0x0000000000000000),
        (0x8000000000000000, 0x4008000000000000, 0x8000000000000000),
        (0x8000000000000000, 0xc008000000000000, 0xfff0000000000000),
        (0x8000000000000000, 0x4000000000000000, 0x0000000000000000),
        (0x0000000000000000, 0xc000000000000000, 0x7ff0000000000000),
        (0x7ff0000000000000, 0x4000000000000000, 0x7ff0000000000000),
        (0x7ff0000000000000, 0xc000000000000000, 0x0000000000000000),
        (0xfff0000000000000, 0x4008000000000000, 0xfff0000000000000),
        (0xfff0000000000000, 0xc008000000000000, 0x8000000000000000),
        (0xc020000000000000, 0x3fd5555555555555, 0x7ff0000000000001),
        (0xc000000000000000, 0x4008000000000000, 0xc020000000000000),
        (0xc000000000000000, 0xc000000000000000, 0x3fd0000000000000),
        (0xc004000000000000, 0x4010000000000000, 0x4043880000000000),
        (0x401c000000000000, 0x3ff0000000000000, 0x401c000000000000),
        (0x401c000000000000, 0xbff0000000000000, 0x3fc2492492492492),
        (0x4008000000000000, 0x4000000000000000, 0x4022000000000000),
        (0x4000000000000000, 0x3fe0000000000000, 0x3ff6a09e667f3bcd),
        (0x4000000000000000, 0xbfe0000000000000, 0x3fe6a09e667f3bcc),
        (0x4024000000000000, 0xbff0000000000000, 0x3fb999999999999a),
        (0x4024000000000000, 0x4008000000000000, 0x408f400000000000),
        (0x4024000000000000, 0x3fd3441355475a32, 0x4000000002ae194e),
        (0x3fec444444444444, 0x3fd999999999999a, 0x3fee736cc57b71de),
        (0x400c4395810624dd, 0x3fd999999999999a, 0x3ffa820e30dec8c6),
        (0x4028e66666666666, 0x3fd999999999999a, 0x4005ef9ea8069316),
        (0x3fe0000000000000, 0xbfd0000000000000, 0x3ff306fe0a31b715),
        (0x3ff5555555555555, 0x3fd0000000000000, 0x3ff131703da7272b),
        (0x3ffb333333333333, 0xbfe6147ae147ae14, 0x3fe6306aa647752c),
        (0x400c000000000000, 0x3fe8000000000000, 0x40047899844a5bde),
        (0x4089000000000000, 0x3fe8000000000000, 0x4062cd926bea3668),
        (0x4029000000000000, 0x3fe5555555555555, 0x40158b5a51868c62),
        (0x4045000000000000, 0x3fd999999999999a, 0x4011d6aba2ffe7e8),
        (0x3fedc28f5c28f5c3, 0x401c000000000000, 0x3fe341222f277ee8),
        (0x4000000000000000, 0xc00d99999999999a, 0x3fb3b2c47bff8328),
        (0x3ff6666666666666, 0x3ffe666666666666, 0x3ffe52875538b66e),
        (0x412e848000000000, 0x3fdccccccccccccd, 0x407f52fee8b01d8a),
        (0x0000000000000001, 0x3fe0000000000000, 0x1e60000000000000),
        (0x000012688b70e62b, 0x3feccccccccccccd, 0x060226ed86db32d4),
        (0x7e37e43c8800759c, 0x3ff199999999999a, 0x7ff0000000000000),
        (0x01a56e1fc2f8f359, 0x3ff3333333333333, 0x0000000000000000),
        (0x16687e92154ef7ac, 0x3ff999999999999a, 0x00000000000007e8),
        (0x3ff000001ad7f29b, 0x4202a05f20000000, 0x7ff0000000000000),
        (0x3fefffffca501acb, 0xc202a05f20000000, 0x7ff0000000000000),
        (0x3ff8000000000000, 0x41edcd6500000000, 0x7ff0000000000000),
        (0x3fe0000000000000, 0x4415af1d78b58c40, 0x0000000000000000),
        (0x3ff3988e1409212f, 0x400a666666666666, 0x3fff3cb1e38d3f67),
        (0x3ffbb67ae8584caa, 0x400a666666666666, 0x40188214631cca2a),
        (0x4000000000000000, 0x4090000000000000, 0x7ff0000000000000),
        (0x4000000000000000, 0xc090c80000000000, 0x0000000000000001),
        (0x4000000000000000, 0xc090cc0000000000, 0x0000000000000000),
        (0x3ffaa487cdae6e1f, 0x3fe5555555555555, 0x3ff67a6201be0767),
        (0x3ff567b56c22ff17, 0x3fdccccccccccccd, 0x3ff23d292be51ad4),
        (0x4000fd121d485e28, 0x4008000000000000, 0x402327160ead52b4),
        (0x4024000000000000, 0x401cc6bc97f039c0, 0x416dd1f11fce40ef),
        (0x402331c5ff478060, 0x4040000000000000, 0x46752a95394cd978),
    ];
    const TAN: &[(u64, u64)] = &[
        (0x0000000000000000, 0x0000000000000000),
        (0x8000000000000000, 0x8000000000000000),
        (0x01a56e1fc2f8f359, 0x01a56e1fc2f8f359),
        (0x3e112e0be826d695, 0x3e112e0be826d695),
        (0x3e3fc862d3e17360, 0x3e3fc862d3e17360),
        (0xbe401b2b29a4692b, 0xbe401b2b29a4692b),
        (0x3ee4f8b588e368f1, 0x3ee4f8b588e6698e),
        (0x3fb999999999999a, 0x3fb9af8877430b80),
        (0xbfb999999999999a, 0xbfb9af8877430b80),
        (0x3fd3333333333333, 0x3fd3cc2a44e29998),
        (0x3fe0000000000000, 0x3fe17b4f5bf3474a),
        (0x3fe570a3d70a3d71, 0x3fe95a256d527983),
        (0x3fe594af4f0d844d, 0x3fe995054ea00c37),
        (0x3fe594317acc4ef9, 0x3fe9943711dc2cea),
        (0x3fe5c28f5c28f5c3, 0x3fe9e08dd1f8d294),
        (0x3fe8000000000000, 0x3fedcfa36110eeec),
        (0x3fe921fb54442d18, 0x3fefffffffffffff),
        (0xbfe921fb54442d18, 0xbfefffffffffffff),
        (0x3fe921fb54442d19, 0x3ff0000000000001),
        (0x3fe999999999999a, 0x3ff079664793b60b),
        (0x3ff0000000000000, 0x3ff8eb245cbee3a6),
        (0xbff0000000000000, 0xbff8eb245cbee3a6),
        (0x3ff3333333333333, 0x400493c43acb164d),
        (0x3ff8000000000000, 0x402c33ed50b88777),
        (0x3ff91eb851eb851f, 0x40939f0ff737e7f3),
        (0x3ff921fb54442d18, 0x434d02967c31cdb5),
        (0xbff921fb54442d18, 0xc34d02967c31cdb5),
        (0x3ff921fb54442d19, 0xc33617a15494767a),
        (0x3ff999999999999a, 0xc0411dc3a1f73bea),
        (0x4000000000000000, 0xc0017af62e0950f8),
        (0x4002d97c7f3321d3, 0xbfeffffffffffffa),
        (0x4004000000000000, 0xbfe7e79b4e00bb15),
        (0x4008000000000000, 0xbfc23ef71254b86f),
        (0x400921fb54442d18, 0xbca1a62633145c07),
        (0xc00921fb54442d18, 0x3ca1a62633145c07),
        (0x400999999999999a, 0x3fadf048f9266060),
        (0x4010000000000000, 0x3ff2866f9be4de14),
        (0x4012d97c7f3321d2, 0x4333570efd768923),
        (0x4014000000000000, 0xc00b0b4b739bbb07),
        (0x401921fb54442d18, 0xbcb1a62633145c07),
        (0x4024000000000000, 0x3fe4bf5f34be3782),
        (0xc024000000000000, 0xbfe4bf5f34be3782),
        (0x4036000000000000, 0x3f8220d129b73ef8),
        (0x4059000000000000, 0xbfe2ca74d62b5d38),
        (0x4076300000000000, 0x3eff9bd030bacc16),
        (0x408f400000000000, 0x3ff786729f34311a),
        (0x40c81cd6c8b43958, 0xbfefba5836323a4e),
        (0x40f86a0000000000, 0xbfa250a9d503313d),
        (0xc1255cc000000000, 0x3fd05cab5cb34814),
        (0x412921fa00000000, 0xbfe91238517e869a),
        (0x7ff0000000000000, 0xfff8000000000000),
        (0xfff0000000000000, 0xfff8000000000000),
        (0x7ff8000000000000, 0x7ff8000000000000),
        (0x3fb657184ae74487, 0x3fb665a8349d55e1),
        (0x3fe2b5bdf1ee7c97, 0x3fe52e2aa0e0f697),
        (0x3fe657184ae74487, 0x3fead9e7783fbf1d),
        (0x3ff3d3b25c13a66b, 0x40073bd2e9a270df),
        (0x3ff8da7e39bae2a4, 0x404ca51d76749ab0),
    ];
    const LOG2: &[(u64, u64)] = &[
        (0x0000000000000000, 0xfff0000000000000),
        (0x8000000000000000, 0xfff0000000000000),
        (0xbff0000000000000, 0x7ff0000000000001),
        (0x7ff0000000000000, 0x7ff0000000000000),
        (0xfff0000000000000, 0x7ff0000000000001),
        (0x7ff8000000000000, 0x7ff8000000000000),
        (0x3ff0000000000000, 0x0000000000000000),
        (0x4000000000000000, 0x3ff0000000000000),
        (0x4010000000000000, 0x4000000000000000),
        (0x4020000000000000, 0x4008000000000000),
        (0x4090000000000000, 0x4024000000000000),
        (0x3fe0000000000000, 0xbff0000000000000),
        (0x3fd0000000000000, 0xc000000000000000),
        (0x0010000000000000, 0xc08ff00000000000),
        (0x0000000000000001, 0xc090c80000000000),
        (0x000012688b70e62b, 0xc0901730dabca5f6),
        (0x7fefffffffffffff, 0x4090000000000000),
        (0x4008000000000000, 0x3ff95c01a39fbd68),
        (0x4014000000000000, 0x4002934f0979a371),
        (0x4018000000000000, 0x4004ae00d1cfdeb4),
        (0x401c000000000000, 0x400675767f54042d),
        (0x4022000000000000, 0x40095c01a39fbd68),
        (0x4024000000000000, 0x400a934f0979a371),
        (0x4028000000000000, 0x400cae00d1cfdeb4),
        (0x402e000000000000, 0x400f414fdb498226),
        (0x4031000000000000, 0x4010598fdbeb244c),
        (0x403f000000000000, 0x4013d118d66c4d4e),
        (0x4040800000000000, 0x40142d75a6eb1dfb),
        (0x4045800000000000, 0x4015b47ebf73882a),
        (0x4059000000000000, 0x401a934f0979a371),
        (0x408f400000000000, 0x4023ee7b471b3a95),
        (0x408ff80000000000, 0x4023ff473eabb5a5),
        (0x4090040000000000, 0x402400b89329ba20),
        (0x40b0000000000000, 0x4028000000000000),
        (0x40efffe000000000, 0x402ffffd1d55a205),
        (0x40f0001000000000, 0x403000017153bda9),
        (0x3fb999999999999a, 0xc00a934f0979a371),
        (0x3fd3333333333333, 0xbffbca9c6f53897b),
        (0x3fe6666666666666, 0xbfe0776228967d13),
        (0x3fe6a09e65dc27df, 0xbfe00000014cb96b),
        (0x3fe6a09e667f3bcc, 0xbfe0000000000001),
        (0x3fe6a09e667f3bce, 0xbfdffffffffffffa),
        (0x3ff6a09e667f3bcc, 0x3fdffffffffffffe),
        (0x3ff6a09e667f3bcd, 0x3fe0000000000001),
        (0x3ff6a09e667f3bce, 0x3fe0000000000003),
        (0x3fefffffffffffff, 0xbca71547652b82fe),
        (0x3ff0000000000001, 0x3cb71547652b82fd),
        (0x3ff004189374bc6a, 0x3f57a013faca698f),
        (0x3feff7ced916872b, 0xbf57a6210ffb7151),
        (0x3ff8000000000000, 0x3fe2b803473f7ad1),
        (0x3eb0c6f7a0b5ed8d, 0xc033ee7b471b3a95),
        (0x40c81cd6c8b43958, 0x402b2ef5b86e63d0),
        (0x40e3916000000000, 0x402e94b14302ef47),
    ];

    /// Bit equality, with every NaN equal to every other.
    fn same(got: f64, want: u64) -> bool {
        got.to_bits() == want || (got.is_nan() && f64::from_bits(want).is_nan())
    }

    /// Protects one world per device: a changed constant, bracket or branch in a helper
    /// moves a bit of some row.
    #[test]
    fn golden_js_pow_tan_and_log2_equal_v8_bit_for_bit() {
        for &(x, y, want) in POW {
            let (x, y) = (f64::from_bits(x), f64::from_bits(y));
            assert!(same(js_pow(x, y), want), "pow({x:e}, {y:e}) = {:e}, V8 {:e}", js_pow(x, y), f64::from_bits(want));
        }
        for &(x, want) in TAN {
            let x = f64::from_bits(x);
            assert!(same(js_tan(x), want), "tan({x:e}) = {:e}, V8 {:e}", js_tan(x), f64::from_bits(want));
        }
        for &(x, want) in LOG2 {
            let x = f64::from_bits(x);
            assert!(same(js_log2(x), want), "log2({x:e}) = {:e}, V8 {:e}", js_log2(x), f64::from_bits(want));
        }
    }
}
