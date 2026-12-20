//! Tests of CB-7's stage 6 and rock read (`geology::beds`): `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.11.

use super::*;
use crate::foreland::{Detachment, COMPETENT_KM};

/// A `w` x 1 row of intersect ground on one stack (cells `on`), the rest off, for [`BeltBeds::pair_at`].
fn row(st: Stack, w: usize, on: &[bool]) -> BeltBeds {
    BeltBeds {
        gw: w,
        gh: 1,
        world: false,
        stack: on.iter().map(|&o| if o { 0 } else { NONE }).collect(),
        stacks: vec![st],
        depth_km: vec![0.0; w],
        level_km: vec![0.0; w],
        band: vec![false; w],
        off: None,
    }
}

/// Shale 2 km, limestone 0.5 km, shale to 4 km, the detachment to 4.4 km, then gneiss: a thin cover's stack.
fn thin() -> Stack {
    Stack { slots: vec![(Rock::Shale, 2.0), (Rock::Limestone, 2.5), (Rock::Shale, 4.0), (Rock::Shale, 4.4), (Rock::Gneiss, f64::INFINITY)], t0_km: 2.0 }
}

/// Protects: G-R5 and G-R12. A cell takes the bed at its depth with the next one under it at that bed's bottom; fill
/// (`d < 0`) is shale over the first bed; and the competent member takes a cell whose depth span (half-way to its 3 x 3
/// on the ground) crosses it, though its own depth lies above it, while a neighbour off the ground widens nothing.
/// MUTATIONS: the span collapsed to the cell's own depth (`(0.5 * (d + lo), 0.5 * (d + hi))` as `(d, d)`, bar G11's
/// mutant); the member's slot test half-open the wrong way (`lo < bot && hi > top` as `lo <= bot && hi >= top`); fill
/// read as the first bed (`d < 0.0` branch dropped).
#[test]
fn a_cell_shows_the_bed_at_its_depth_and_the_member_where_its_span_crosses_it() {
    let b = row(thin(), 3, &[true, true, true]);
    let pair = |dep: [f64; 3], i: usize| b.pair_at(i, &dep);
    assert_eq!(pair([1.0, 1.0, 1.0], 1), (Rock::Shale, Some((Rock::Limestone, 1.0))), "a cell in the top bed");
    assert_eq!(pair([2.25, 2.25, 2.25], 1), (Rock::Limestone, Some((Rock::Shale, 0.25))), "a cell in the member");
    assert_eq!(pair([3.0, 3.0, 3.0], 1), (Rock::Shale, Some((Rock::Shale, 1.0))), "a cell under the member, over the detachment");
    assert_eq!(pair([-0.2, -0.2, -0.2], 1), (Rock::Shale, Some((Rock::Shale, 0.2))), "fill over the first bed");
    assert_eq!(pair([9.0, 9.0, 9.0], 1), (Rock::Gneiss, None), "the basement has nothing under it");
    // The span: the cell at 1.9 km, a neighbour at 2.3 km, so the cell spans 1.9-2.1 km and crosses the member's top.
    assert_eq!(pair([1.9, 1.9, 2.3], 1).0, Rock::Limestone, "the member crops out across the cell");
    assert_eq!(pair([1.9, 1.9, 1.95], 1).0, Rock::Shale, "a span that stops short of the member does not take it");
    // Exactly at the member's top from both sides: `[top, bottom)` holds the top.
    assert_eq!(pair([2.0, 2.0, 2.0], 1).0, Rock::Limestone, "the member's top is the member's");
    assert_eq!(pair([2.5, 2.5, 2.5], 1).0, Rock::Shale, "the member's bottom is the bed under it");
    // A neighbour off the ground is not read.
    let off = row(thin(), 3, &[true, true, false]);
    assert_eq!(off.pair_at(1, &[1.9, 1.9, 2.3]).0, Rock::Shale, "a neighbour off the ground widens nothing");
}

/// Protects: G-R12 across the world's seam: on a map that wraps east-west the 3 x 3 span reads the neighbour on the
/// far side (cell 0's west neighbour is the last cell, the last cell's east neighbour is cell 0), so a member crossing
/// there takes the cell; on a map that does not wrap the same row reads nothing past the edge. MUTATIONS:
/// `xx = xx.rem_euclid(gw as i64)` skipped (the seam read out of the row, which panics, and no wrap).
#[test]
fn the_span_wraps_across_the_worlds_seam_and_stops_at_a_maps_edge() {
    let mut w = row(thin(), 3, &[true, true, true]);
    w.world = true;
    // Cell 0 at 1.9 km, its west neighbour (cell 2) at 2.3 km: the span 1.9-2.1 km crosses the member's top at 2.0.
    assert_eq!(w.pair_at(0, &[1.9, 1.9, 2.3]).0, Rock::Limestone, "the west seam's neighbour is read");
    // Cell 2 at 1.9 km, its east neighbour (cell 0) at 2.3 km.
    assert_eq!(w.pair_at(2, &[2.3, 1.9, 1.9]).0, Rock::Limestone, "the east seam's neighbour is read");
    let mut flat = row(thin(), 3, &[true, true, true]);
    flat.world = false;
    assert_eq!(flat.pair_at(0, &[1.9, 1.9, 2.3]).0, Rock::Shale, "a map that does not wrap reads nothing past its edge");
    assert_eq!(flat.pair_at(2, &[2.3, 1.9, 1.9]).0, Rock::Shale, "nor at the east edge");
}

/// Protects: G-R8's depth after stage 7: `depth_km` plus the cut in metres turned to km (500 m is 0.5 km), a cell past
/// the cut's end (or an empty cut) unchanged. MUTATIONS: `/ 1000.0` as `/ 100.0` (a cut ten times too deep).
#[test]
fn a_cut_in_metres_deepens_a_cell_by_that_many_kilometres_over_a_thousand() {
    let mut b = row(thin(), 3, &[true, true, true]);
    b.depth_km = vec![1.0, 2.0, 3.0];
    assert_eq!(b.depth_after(&[500.0, -250.0]), vec![1.5, 1.75, 3.0], "metres to km; a cell past the cut's end keeps its depth");
    assert_eq!(b.depth_after(&[]), vec![1.0, 2.0, 3.0], "no cut is stage 6's depths");
}

/// Protects: G-R3's stack and G-R9's member. Beds and the detachment sum to the column's cover; the member is
/// `MEMBER_K` times CB-1's draw and the weak beds give up the difference; a craton's cover is its cap (the member's
/// thickness) over shale to the cover's base; `t0` is the first bed when weak, 0 on a craton; the band makes every bed
/// over the basement schist. MUTATIONS: the member not scaled (`MEMBER_K` read as 1 in `beds_at`'s call); the craton's
/// cap at CB-1's thickness (`* MEMBER_K` dropped in `stack_at`); `t0` read off a craton's cap.
#[test]
fn a_stack_is_its_patchs_beds_with_the_member_thickened() {
    let (mut thin_seen, mut craton_seen) = (false, false);
    for k in 0..400 {
        let (x, y) = (k as f64 * 211.0, 3_000.0 + k as f64 * 37.0);
        let c = column_at(x, y, 4242);
        let s = stack_at(x, y, 4242, false);
        let bottom = s.slots[s.slots.len() - 2].1;
        assert_eq!(s.slots.last().map(|v| (v.0, v.1.is_infinite())), Some((Rock::Gneiss, true)), "the basement last");
        if c.detachment == Detachment::Basement {
            craton_seen = true;
            let cap = c.competent_km * MEMBER_K;
            assert!((s.slots[0].1 - cap).abs() < 1e-12 && s.t0_km == 0.0, "a craton's cap is the member's thickness: {:?}", s.slots);
            assert!((bottom - c.cover_km.max(cap)).abs() < 1e-9, "a craton's stack reaches its cover's base");
        } else {
            thin_seen = true;
            assert!((bottom - c.cover_km).abs() < 1e-9, "the stack sums to the cover: {bottom} against {}", c.cover_km);
            let base = beds_at(x, y, 4242, 1.0);
            assert!((s.slots[1].1 - s.slots[0].1 - base.beds[1].thickness_km * MEMBER_K).abs() < 1e-12, "the member is MEMBER_K times CB-1's");
            assert!(s.slots[1].1 - s.slots[0].1 >= COMPETENT_KM.0 * MEMBER_K - 1e-12, "the member at least 0.25 km");
            assert_eq!(s.t0_km, s.slots[0].1, "t0 is the first (weak) bed");
        }
        let band = stack_at(x, y, 4242, true);
        assert!(band.slots.iter().all(|v| v.0 == Rock::Schist || v.0 == Rock::Gneiss) && band.slots.len() == s.slots.len(), "the band is schist over the basement");
    }
    assert!(thin_seen && craton_seen, "both kinds of column read");
}

/// Protects: G-R4, the depth rule, through [`BeltBeds::new`] on a small fold belt: `d = t0 min(1, share / RIDGE_SHARE)
/// + t0 level - fill` with the fill counted only over 1 m; cells off the fold ground carry no stack. MUTATIONS:
/// `RIDGE_SHARE` 0.25 to 1.0 (bar G4's mutant); `t0` dropped from the crest term (G4's second); the level dropped
/// (`lv` as 0, bar G12's mutant); `FILL_MIN_M` read as km.
#[test]
fn the_depth_rule_puts_a_crest_at_the_members_top_and_a_syncline_over_it() {
    let (gw, gh) = (8usize, 4usize);
    let n = gw * gh;
    let zone_of = |i: usize| if i % gw < 6 { zone::FOLD_BELT } else { zone::FORELAND_BASIN };
    let zone: Vec<u8> = (0..n).map(zone_of).collect();
    let env = vec![500f32; n];
    let land = vec![true; n];
    let lens: Vec<f32> = (0..n).map(|i| [1.0, 0.5, 0.25, 0.1, 0.0, 0.0, 0.0, 0.0][i % gw]).collect();
    let fill: Vec<f32> = (0..n).map(|i| [0.0, 0.0, 0.0, 0.0, 0.9, 300.0, 0.0, 0.0][i % gw]).collect();
    let none = vec![false; n];
    let frame = PlanetFrame { x0_km: 9_000.0, y0_km: 4_000.0, cell_km: 2.0 };
    let b = BeltBeds::new(&BedsInputs { gw, gh, world: false, frame, seed: 31337, zone: &zone, env_m: &env, land: &land, lens_share: &lens, fill_m: &fill, sheet_ground: &none, prism: &none });
    for i in 0..n {
        if i % gw >= 6 {
            assert!(!b.on(i) && b.depth_km[i].is_nan(), "the foreland basin is off the fold ground");
            continue;
        }
        let t0 = b.stacks[b.stack[i] as usize].t0_km;
        let (xk, yk) = frame.km(i % gw, i / gw);
        let lv = t0 * level_at(xk, yk, 31337);
        let crest = t0 * (f64::from(lens[i]) / 0.25).min(1.0);
        let f = if fill[i] > 1.0 { f64::from(fill[i]) / 1000.0 } else { 0.0 };
        assert!((b.depth_km[i] - (crest + lv - f)).abs() < 1e-12, "cell {i}: {} against {}", b.depth_km[i], crest + lv - f);
        assert!((f64::from(b.level_km[i]) - lv).abs() < 1e-6, "the level's part is kept");
    }
    // Read without the level, a crest (share at least RIDGE_SHARE) sits at the member's top whatever its stack.
    let i = gw + 1;
    let st = &b.stacks[b.stack[i] as usize];
    if st.t0_km > 0.0 {
        let d0: Vec<f64> = (0..n).map(|j| b.depth_km[j] - f64::from(b.level_km[j])).collect();
        assert!(member(b.pair_at(i, &d0).0), "a crest without the level is the member: {:?}", b.pair_at(i, &d0));
    }
}

/// Protects: G-R6's trench sediment (bar G9): over 400 000 planet points on 40 seeds, the share with over 1 km of fill
/// lies in 0.38-0.48 (Clift and Vannucchi 2004: 43 % of margins accrete), and the fill runs 0.3-8 km, rising with the
/// noise. MUTATION: `ACCRETE_AT` 0.5433 to 0.0 (every margin accretes: the share 1.0).
#[test]
fn about_four_margins_in_ten_carry_a_prism() {
    let (mut over, mut all) = (0usize, 0usize);
    let (mut lo, mut hi) = (f64::INFINITY, 0f64);
    for seed in 0..40 {
        for k in 0..10_000 {
            let (x, y) = ((k * 7919 % 40_000) as f64 + 0.37, (k * 104_729 % 20_000) as f64 + 0.61);
            let t = trench_km(x, y, seed * 7 + 1);
            over += usize::from(t > 1.0);
            all += 1;
            lo = lo.min(t);
            hi = hi.max(t);
        }
    }
    let share = over as f64 / all as f64;
    println!("CB-7 G9: share with T > 1 km {share:.4}, T {lo:.3}-{hi:.3} km");
    assert!((0.38..=0.48).contains(&share), "the accreting share {share}");
    assert!(lo >= T_MIN_KM - 1e-9 && hi <= T_MAX_KM + 1e-9, "T within 0.3-8 km: {lo}-{hi}");
    assert_eq!(prism_share_of(T_ACC_KM), 0.0);
    assert_eq!(prism_share_of(T_FULL_KM), 1.0);
    assert!((prism_share_of(2.0) - 0.5).abs() < 1e-12);
}

/// Protects: G-R10's warp is planet km and the seed alone, bounded, and nonzero (bar G8 (b)): at most 50 km on an axis
/// (40 km plus a quarter), the same a planet round away, different between seeds; and stage 6's lookups at a cell read
/// the patch at its displaced point. MUTATION: `WARP_KM` 40 to 0 (bar G8's mutant: every displacement 0).
#[test]
fn the_warp_moves_every_rock_lookup_by_up_to_fifty_km() {
    let mut big = 0usize;
    for k in 0..2000 {
        let (x, y) = (k as f64 * 97.3, 1_000.0 + k as f64 * 13.1);
        let (wx, wy) = warp_km(x, y, 4242);
        assert!(wx.abs() <= 50.0 + 1e-9 && wy.abs() <= 50.0 + 1e-9, "({wx}, {wy})");
        let (ex, ey) = warp_km(x + crate::planet_window::PLANET_KM, y, 4242);
        assert!((wx - ex).abs() < 1e-6 && (wy - ey).abs() < 1e-6, "a planet round away, to rounding: ({wx}, {wy}) against ({ex}, {ey})");
        big += usize::from(wx.hypot(wy) > 10.0);
    }
    assert!(big > 1000, "the warp is mostly over 10 km: {big} of 2000");
    assert_ne!(warp_km(500.0, 700.0, 1), warp_km(500.0, 700.0, 2));
    // Stage 6 reads each ground cell's stack at its moved point.
    let (gw, gh) = (40usize, 4usize);
    let n = gw * gh;
    let frame = PlanetFrame { x0_km: 12_000.0, y0_km: 6_000.0, cell_km: 25.0 };
    let (zone, env, land) = (vec![zone::FOLD_BELT; n], vec![500f32; n], vec![true; n]);
    let (lens, fill, none) = (vec![0f32; n], vec![0f32; n], vec![false; n]);
    let b = BeltBeds::new(&BedsInputs { gw, gh, world: false, frame, seed: 4242, zone: &zone, env_m: &env, land: &land, lens_share: &lens, fill_m: &fill, sheet_ground: &none, prism: &none });
    for i in 0..n {
        let (xk, yk) = frame.km(i % gw, i / gw);
        let (wx, wy) = warp_km(xk, yk, 4242);
        assert_eq!(b.stacks[b.stack[i] as usize], stack_at(xk + wx, yk + wy, 4242, false), "cell {i} reads its moved point's patch");
    }
}

/// Protects: G-R7 and G-R14, the factor table: `(kappa / KAPPA_REF)^c` for every rock, and for granite and gneiss in
/// zones 3, 4, 7 and 9 `(kappa / KAPPA_REF)^(c (1 - F))`, never floored; `ln f` beside it. And G-R8: off the intersect
/// ground a cell's second layer is read once the cut passes its contact. MUTATIONS: `FRACTURE_F` 0.5 to 0 (bar G13's
/// mutant: the fractured granite's kappa back to granite's); `ROCK_C` 1 to 0 (bar G6's); the contact read in metres
/// (`/ 1000.0` dropped in the off-ground test).
#[test]
fn each_rock_scales_the_erosion_by_its_kappa() {
    let (gw, gh) = (4usize, 1usize);
    let mut b = row(thin(), 4, &[false, false, false, false]);
    b.gw = gw;
    b.gh = gh;
    // Off the ground: granite (zone 4), granite (zone 1), limestone over shale with its contact 0.2 km down, shale.
    let col = GeologyColumn {
        rock_top: vec![Rock::Granite as u8, Rock::Granite as u8, Rock::Limestone as u8, Rock::Shale as u8],
        rock_sub: vec![NO_LAYER, NO_LAYER, Rock::Shale as u8, NO_LAYER],
        contact: vec![f32::NAN, f32::NAN, 0.1, f32::NAN],
        regolith: vec![0.0; 4],
        volcanic_setting: vec![0; 4],
        construction: crate::geology::Construction::Off,
        painted: None,
    };
    // Field 0.5 everywhere at 500 m a unit: the limestone's contact lies 0.2 km down.
    b.set_stage6(&col, &[0.5; 4], 500.0);
    let zone = [zone::CORE, zone::FORELAND_BASIN, zone::FOLD_BELT, zone::FOLD_BELT];
    let e = b.erosion(&zone, 500.0).expect("stage 6 set");
    let (mut f, mut l) = (vec![0.0; 4], vec![0.0; 4]);
    let cells = [0u32, 1, 2, 3];
    e.factors(&[0.0; 4], &cells, &mut f, &mut l);
    let kap = |r: Rock| f64::from(r.props().kappa);
    assert!((f[0] - (kap(Rock::Granite) / 0.8).powf(0.5)).abs() < 1e-12, "fractured granite in a core: {}", f[0]);
    assert!((f[1] - kap(Rock::Granite) / 0.8).abs() < 1e-12, "granite outside the active zones: {}", f[1]);
    assert!((f[2] - kap(Rock::Limestone) / 0.8).abs() < 1e-12 && (f[3] - kap(Rock::Shale) / 0.8).abs() < 1e-12, "limestone and shale");
    assert!((l[3] - (kap(Rock::Shale) / 0.8).ln()).abs() < 1e-12, "ln f beside f");
    // A cut of 0.3 units (150 m) leaves the limestone; 0.5 units (250 m) reaches the shale under it.
    assert_eq!(e.rock(&[0.0, 0.0, 0.3, 0.0], &[])[2], Rock::Limestone as u8, "150 m cut: still the cap");
    assert_eq!(e.rock(&[0.0, 0.0, 0.5, 0.0], &[])[2], Rock::Shale as u8, "250 m cut: through the cap");
}

/// Protects: G-R11 (a)'s isograd: a collision core's gneiss reaches 10-30 km from its margin, varying with the place.
/// MUTATION: the noise dropped (`(n - 0.5)` as `0.0`: the reach is 20 km everywhere).
#[test]
fn a_cores_gneiss_edge_bows() {
    let r: Vec<f64> = (0..500).map(|k| gneiss_reach_km(k as f64 * 31.0, 2_000.0, 71_077_345)).collect();
    let (lo, hi) = (r.iter().copied().fold(f64::INFINITY, f64::min), r.iter().copied().fold(0.0, f64::max));
    assert!(lo >= 10.0 - 1e-9 && hi <= 30.0 + 1e-9, "10-30 km: {lo}-{hi}");
    assert!(hi - lo > 8.0, "the edge bows: {lo}-{hi}");
}
