//! Golden parity for the multi-ridge belt port (owner, 2026-12-13: "Pull in the multiridge belts";
//! `RC_ENGINE_CHANGES.md` §6b), against the DCC line's own file, `reference/Cartalith v2.71 DCC
//! test.html` (Ruling AP).
//!
//! - **§6b.1, the tracer** (`trace_boundaries` with `crossing_number`): six masks shaped to reach the
//!   code — the slope-1/2 staircase §6b.1 names (the raw count makes 22 junctions of it, the crossing
//!   number none), a Y with one true junction, a ring with no node (the loop pass), and three
//!   nearest-seed plate maps whose boundary band is up to two cells thick, as `boundaryMask` is. Each
//!   is pinned against **both** references on the same mask: v2.71's `traceBoundaries` for the switch
//!   on, v2.10's for the switch off, so neither arm can drift into the other.
//!
//!   **One deliberate divergence from v2.71** (a §7p change, 2026-12-13): when its loop pass meets an
//!   open chain (the walk ends on a node), the port walks back from the start too and joins the halves,
//!   where v2.71 re-walks the same path from every cell it left behind (on the 800 km Earth-like world,
//!   seed 12345: 666 such polylines, 11.0 points per skeleton cell). The expected values for the switch
//!   on are v2.71's own source with that one line patched (the capture's `LOOP_PATCH`, asserted to
//!   match once); on the three synthetic masks the patch changes nothing (`v271_same`), so there they
//!   are unpatched v2.71 bit for bit; on the plate maps it does (on `voronoi_plates`, 70 -> 33
//!   polylines).
//!
//! - **§6b.2, the thrust-sheet belt** (`build_orogeny_field` with `thrust_sheets`, then `smooth_orogeny`):
//!   one 8-connected margin on a 72 x 54 grid as a collision belt at widthK 1, at the half-belt's 8-cell
//!   floor (widthK 1/16), at its 0.30 cap (widthK 4) and with a negative seed; the same margin as the four
//!   other types (their profiles are unchanged, but the switch puts the whole field on V8's libm); and a
//!   large belt (blurR 18) on 200 x 140. `orogenyWidthScaleK` and `orogenBeltHalfWidth` on their own tables.
//!
//! Every expected value comes from `cartalith-native/tools/orogeny_v236_capture.js`, which slices the
//! functions by name out of the frozen files and runs them under Node; none is computed by the code
//! under test. The capture refuses to emit unless its shape gates pass (non-empty traces, fewer
//! junctions under the crossing number on the 14-plate map); the tests below assert non-emptiness
//! again on this side.

#[path = "fixtures/orogeny_v236_fixture.rs"]
mod fixture;

use cartalith_terrain::{
    build_orogeny_field, orogen_belt_half_width, orogeny_width_scale_k, smooth_orogeny, trace_boundaries, BoundaryGraph, BoundaryPolyline,
    OrogenyParams,
};
use fixture::{OroCase, Poly, TraceCase, HALF_BELT, ORO_CASES, TRACE_CASES, WIDTH_K};

/// The mask as the `u8` raster `trace_boundaries` takes.
fn mask(c: &TraceCase) -> Vec<u8> {
    let m: Vec<u8> = c.mask.bytes().map(|b| b - b'0').collect();
    assert_eq!(m.len(), c.w * c.h, "{}: mask length", c.name);
    m
}

/// Compares a traced graph with a reference's, exactly: nodes, then each polyline's points, length,
/// closed flag and curvature (`_polyMeta`, `js_hypot`/`js_atan2`).
fn assert_graph(name: &str, arm: &str, got: &BoundaryGraph, nodes: &[(usize, usize)], polys: &[Poly]) {
    assert!(!polys.is_empty(), "{name} {arm}: the reference traced nothing; the fixture is vacuous");
    assert_eq!(got.nodes, nodes, "{name} {arm}: nodes");
    assert_eq!(got.polylines.len(), polys.len(), "{name} {arm}: polyline count");
    for (k, (g, w)) in got.polylines.iter().zip(polys).enumerate() {
        assert_eq!(g.pts, w.pts, "{name} {arm}: polyline {k} points");
        assert_eq!(g.length.to_bits(), w.length.to_bits(), "{name} {arm}: polyline {k} length {} vs {}", g.length, w.length);
        assert_eq!(g.closed, w.closed, "{name} {arm}: polyline {k} closed");
        assert_eq!(g.curvature.to_bits(), w.curvature.to_bits(), "{name} {arm}: polyline {k} curvature {} vs {}", g.curvature, w.curvature);
    }
}

/// Protects: `trace_boundaries(.., true)` is v2.71's `traceBoundaries` (the crossing-number branch
/// count, the forward-first walk, the claimed same-group cell, the `2*(W+H)` cap) with the port's one
/// loop-pass patch, on every mask.
#[test]
fn the_crossing_number_tracer_is_v271s() {
    assert_eq!(TRACE_CASES.len(), 6, "every captured mask is checked");
    for c in TRACE_CASES {
        let g = trace_boundaries(&mask(c), c.w, c.h, true);
        assert_graph(c.name, "v2.71", &g, c.nodes_v271, c.polys_v271);
    }
}

/// Protects: `trace_boundaries(.., false)` stays v2.10's `traceBoundaries` (the raw neighbour
/// count), the parity path `WorldParams::defaults` and older saves take.
#[test]
fn the_raw_count_tracer_is_still_v210s() {
    for c in TRACE_CASES {
        let g = trace_boundaries(&mask(c), c.w, c.h, false);
        assert_graph(c.name, "v2.10", &g, c.nodes_v210, c.polys_v210);
    }
}

/// Protects: the fixtures reach the difference §6b.1 is about, so the two tests above cannot both
/// pass on one shared tracer: the staircase is one chain under the crossing number and many
/// junctions under the raw count, and the 14-plate map loses most of its false junctions. Also that
/// the synthetic masks are unpatched v2.71 and the plate maps reach the loop-pass patch.
#[test]
fn the_fixtures_separate_the_two_predicates() {
    let by = |n: &str| TRACE_CASES.iter().find(|c| c.name == n).expect("case");
    for n in ["staircase", "y_junction", "ring"] {
        assert!(by(n).v271_same, "{n}: the loop-pass patch must leave unpatched v2.71 untouched here");
    }
    for n in ["voronoi_small", "voronoi_back", "voronoi_plates"] {
        let c = by(n);
        let pts: usize = c.polys_v271.iter().map(|p| p.pts.len()).sum();
        assert!(!c.v271_same && pts < c.v271_raw.1, "{n}: the patch must reach this mask and shorten v2.71's {} points to {pts}", c.v271_raw.1);
    }
    let st = by("staircase");
    assert_eq!((st.nodes_v271.len(), st.polys_v271.len()), (0, 1), "v2.71: one chain, no junction");
    assert!(st.nodes_v210.len() >= 10, "v2.10 cuts the staircase at many false junctions");
    let vp = by("voronoi_plates");
    assert!(vp.nodes_v271.len() * 5 < vp.nodes_v210.len(), "v2.71 {} vs v2.10 {} junctions", vp.nodes_v271.len(), vp.nodes_v210.len());
}

/// The capture's synthetic inputs (`fields` in `orogeny_v236_capture.js`), rebuilt the same way: each
/// value computed in f64 and stored as f32, as the reference's `Float32Array` stores it.
fn fields(w: usize, h: usize) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let (mut stress, mut crust, mut shear) = (vec![0f32; w * h], vec![0f32; w * h], vec![0f32; w * h]);
    for y in 0..h {
        for x in 0..w {
            let i = y * w + x;
            stress[i] = (0.25 + ((x * 7 + y * 13) % 17) as f64 / 40.0) as f32;
            crust[i] = ((y as f64 * 4.0 - x as f64 * 3.0 - 8.0) / 64.0) as f32;
            shear[i] = ((((x * 5 + y * 3) % 11) as f64 - 5.0) / 50.0) as f32;
        }
    }
    (stress, crust, shear)
}

/// FNV-1a over the little-endian bytes of each f32, the capture's `fnv`.
fn fnv(v: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for x in v {
        for b in x.to_le_bytes() {
            h ^= b as u64;
            h = h.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    h
}

/// Builds one captured belt case through the port, with the v2.36 switch on.
fn belt(c: &OroCase) -> (Vec<f32>, Vec<f32>) {
    let (stress, crust, shear) = fields(c.w, c.h);
    let pl = BoundaryPolyline { pts: c.pts.to_vec(), length: 0.0, closed: false, curvature: 0.0, kind: c.kind };
    let p = OrogenyParams {
        blur_r: c.blur_r,
        seed: c.seed,
        shear: Some(&shear),
        fold_k: c.fold_k,
        trench_k: c.trench_k,
        fault_block_k: c.fault_block_k,
        width_k: c.width_k,
        thrust_sheets: true,
    };
    let raw = build_orogeny_field(&[pl], &stress, &crust, c.w, c.h, &p);
    let smooth = smooth_orogeny(&raw, c.w, c.h, c.blur_r, false);
    (raw, smooth)
}

/// Protects: with `thrust_sheets` on, `build_orogeny_field` and `smooth_orogeny` are v2.71's
/// `buildOrogenyField` / `smoothOrogeny` to the bit on every captured case: the four-sheet collision
/// stack at widthK 1, at the half-belt floor (1/16) and at its cap (4), with a negative seed, on a
/// large belt, and the four other margin types under V8's libm. One case carries whole fields so a
/// mismatch can be located; every case is pinned by FNV over both fields and every 97th raw cell.
#[test]
fn the_thrust_sheet_belt_is_v271s() {
    assert_eq!(ORO_CASES.len(), 9, "every captured case is checked");
    for c in ORO_CASES {
        let (raw, smooth) = belt(c);
        assert!(raw.iter().any(|&v| v != 0.0), "{}: the port stamped nothing", c.name);
        assert!(!c.samples.is_empty(), "{}: the fixture carries no samples", c.name);
        if !c.raw.is_empty() {
            for (i, (a, b)) in raw.iter().zip(c.raw).enumerate() {
                assert_eq!(a.to_bits(), b.to_bits(), "{} raw cell {i} ({}, {}): {a} vs {b}", c.name, i % c.w, i / c.w);
            }
            for (i, (a, b)) in smooth.iter().zip(c.smooth).enumerate() {
                assert_eq!(a.to_bits(), b.to_bits(), "{} smooth cell {i}: {a} vs {b}", c.name);
            }
        }
        for &(i, v) in c.samples {
            assert_eq!(raw[i].to_bits(), v.to_bits(), "{} sample {i}: {} vs {v}", c.name, raw[i]);
        }
        assert_eq!(fnv(&raw), c.raw_fnv, "{}: raw field hash", c.name);
        assert_eq!(fnv(&smooth), c.smooth_fnv, "{}: smoothed field hash", c.name);
    }
}

/// Protects: `orogeny_width_scale_k` and `orogen_belt_half_width` are v2.71's
/// `orogenyWidthScaleK` / `orogenBeltHalfWidth` on their tables: 800 km is exactly 1, a missing or
/// negative width reads as 800, both clamps (1/16 at 12 800 km and beyond, 16 at 50 km), the
/// half-width's 8-cell floor, its 0.30 cap, the floor yielding to the cap on a tiny grid, and a
/// `widthK` of 0 reading as 1.
#[test]
fn the_belt_width_helpers_are_v271s() {
    assert!(WIDTH_K.len() >= 8 && HALF_BELT.len() >= 8, "the tables are populated");
    for &(km, k) in WIDTH_K {
        assert_eq!(orogeny_width_scale_k(km).to_bits(), k.to_bits(), "orogenyWidthScaleK({km})");
    }
    for &(b, k, w, h, hb) in HALF_BELT {
        assert_eq!(orogen_belt_half_width(b, k, w, h).to_bits(), hb.to_bits(), "orogenBeltHalfWidth({b}, {k}, {w}, {h})");
    }
}

/// Protects: the captured belt cases reach what they are named for, so the parity test above cannot
/// pass on a fixture that misses the code: the floor case's half-belt is the 8-cell floor and the cap
/// case's the 0.30 cap, both different from the unclamped width, and the v2.36 stack differs from
/// the v2.10 single ridge on the same input (the switch is reached). Also the builder's own guard,
/// `widthK > 0 ? widthK : 1` (reference v2.71 line 3882): a `width_k` of 0 builds the widthK-1 field.
#[test]
fn the_belt_cases_reach_the_clamps_and_the_switch() {
    let by = |n: &str| ORO_CASES.iter().find(|c| c.name == n).expect("case");
    let fl = by("col_floor");
    assert_eq!(orogen_belt_half_width(fl.blur_r, fl.width_k, fl.w, fl.h), 8.0, "floor");
    assert!(fl.blur_r * 1.9 * fl.width_k < 8.0);
    let cp = by("col_cap");
    let cap = 0.30 * cp.w.min(cp.h) as f64;
    assert_eq!(orogen_belt_half_width(cp.blur_r, cp.width_k, cp.w, cp.h), cap, "cap");
    assert!(cp.blur_r * 1.9 * cp.width_k > cap);
    let c = by("col_w1");
    let (stress, crust, shear) = fields(c.w, c.h);
    let pl = BoundaryPolyline { pts: c.pts.to_vec(), length: 0.0, closed: false, curvature: 0.0, kind: c.kind };
    let mut p = OrogenyParams {
        blur_r: c.blur_r,
        seed: c.seed,
        shear: Some(&shear),
        fold_k: c.fold_k,
        trench_k: c.trench_k,
        fault_block_k: c.fault_block_k,
        width_k: c.width_k,
        thrust_sheets: false,
    };
    let old = build_orogeny_field(std::slice::from_ref(&pl), &stress, &crust, c.w, c.h, &p);
    p.thrust_sheets = true;
    let new = build_orogeny_field(std::slice::from_ref(&pl), &stress, &crust, c.w, c.h, &p);
    assert_ne!(fnv(&old), fnv(&new), "the switch must change the collision belt");
    assert_eq!(c.width_k, 1.0);
    p.width_k = 0.0;
    let zero = build_orogeny_field(std::slice::from_ref(&pl), &stress, &crust, c.w, c.h, &p);
    assert_eq!(fnv(&zero), c.raw_fnv, "a width_k of 0 reads as 1");
}
