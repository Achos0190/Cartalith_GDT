//! **A planet has no first column** (LC-32, owner Ruling LC item 32; `WorldParams::seam_fit`): the passes that stopped at the map's edge
//! see across the date line when they are asked to, and only then. Where a pass reads fields, the same planet cut at another
//! column must give the same answer, moved along, bit for bit. Noise is laid out by the column, so it cannot be asked that;
//! there the step from the last to the first column is held against the other steps. Each test also runs the old behaviour, which must fail
//! it, or the fixture proves nothing.

use super::*;
use crate::volcano_attr::{owner_of, stands_over_the_line, VolcanoIndex};
use crate::volcano_kinds::{reprofile_calderas, stamp_supervolcano, SuperSite};
use cartalith_rng::Mulberry32;

const GW: usize = 96;
const GH: usize = 48;

/// `v` cut at column `k`: column 0 of the result is column `k` of `v`.
fn cut<T: Copy>(v: &[T], k: usize) -> Vec<T> {
    (0..v.len()).map(|i| v[i / GW * GW + (i % GW + k) % GW]).collect()
}

/// The mean step from column `x` to the next one round the planet.
fn step(f: &[f32], x: usize) -> f64 {
    (0..GH).map(|y| (f64::from(f[y * GW + x]) - f64::from(f[y * GW + (x + 1) % GW])).abs()).sum::<f64>() / GH as f64
}

/// Protects: the crust's age on a planet does not depend on where the map is cut; 48 random sets of plate boundaries, few enough
/// that the nearest one often lies across the line. Its first control: without the wrap it does depend.
/// MUTATION: `wrap` as `false` in `build_age_field`'s call of `chamfer`.
#[test]
fn the_age_is_the_same_wherever_the_planet_is_cut() {
    let mut old = 0;
    for seed in 0..48 {
        let mut rng = Mulberry32::new(seed);
        let mut mask = vec![0u8; GW * GH];
        for _ in 0..6 {
            mask[(rng.next_f64() * (GW * GH) as f64) as usize] = 1;
        }
        let k = 1 + (rng.next_f64() * (GW - 1) as f64) as usize;
        let age = |m: &[u8], wrap| build_age_field(GW, GH, m, wrap);
        assert!(cut(&age(&mask, true), k) == age(&cut(&mask, k), true), "seed {seed}, cut at {k}");
        old += usize::from(cut(&age(&mask, false), k) != age(&cut(&mask, k), false));
    }
    assert_eq!(old, 48, "without the wrap the age depends on the cut");
}

/// Protects: noise whose cycle does not fit the map meets itself at the date line, for the crust's heterogeneity and for the
/// roughness of the land; seven eighths of the way round nothing changes; and noise that fits already is left alone, bit for bit.
/// The step at the line may be no larger than the largest of the others; without `seam` it is at least three times that. And no
/// column inside the fade may be far steeper than the steepest outside it: a cliff moved off the line and into the fade is still a cliff.
/// MUTATIONS: `noise(x - gw)` as `noise(x)`; `if t <= 0.0` as `if t < 0.9`; `joins` as `false` in either pass; `SEAM_BAND` as 0.25 (the untouched share).
#[test]
fn noise_meets_itself_at_the_date_line() {
    let flat = vec![0f32; GW * GH];
    let age = vec![1f32; GW * GH];
    // 40 075 km round: 1.5 cycles of a pattern that repeats every 2.
    let hetero = |seed: i32, seam| compute_heterogeneity(GW, GH, seed, 40_075.0, true, seam, &age, None, None);
    let land = |seed: i32, seam, nf| {
        let p = HeightParams { nf, seed, a: 0.0, b: 1.0, age_inf: 0.0, fwt: 0.0, hwt: 0.0, world: true, seam, ridged: true };
        compute_height(GW, GH, &flat, &flat, &flat, &flat, &flat, None, None, None, &p)
    };
    for (name, field) in [("heterogeneity", &hetero as &dyn Fn(i32, bool) -> Vec<f32>), ("roughness", &|s, w| land(s, w, 6.7))] {
        let mut ratio = [0f64; 2];
        let mut fade = Vec::new();
        for seed in 0..24 {
            for seam in [false, true] {
                let f = field(seed, seam);
                let most = (0..GW - 1).map(|x| step(&f, x)).fold(0.0, f64::max);
                ratio[usize::from(seam)] += step(&f, GW - 1) / most / 24.0;
                assert!(!seam || step(&f, GW - 1) <= most, "{name}, seed {seed}: the line steps more than any other column");
                let steepest = |from: usize, to: usize| (from..to).map(|x| step(&f, x)).fold(0.0, f64::max);
                if seam {
                    fade.push(steepest(84, GW) / steepest(0, 84));
                }
            }
        }
        assert!(ratio[0] > 3.0 * ratio[1], "{name}: {ratio:?}");
        // Two patterns that differ fade into each other over the band, so the noise is steeper there; a cliff is five to ten times.
        let mean = fade.iter().sum::<f64>() / fade.len() as f64;
        assert!(mean < 1.6 && fade.iter().all(|&q| q < 2.5), "{name}: the steepest column of the fade over the steepest outside it, {mean:.2}, {fade:?}");
    }
    for seed in 0..24 {
        let (off, on) = (land(seed, false, 6.7), land(seed, true, 6.7));
        for i in 0..GW * GH {
            // 84 of 96 columns are seven eighths.
            assert!(i % GW > 84 || off[i] == on[i], "column {} moved", i % GW);
        }
        assert!(off != on && land(seed, false, 5.0) == land(seed, true, 5.0) && land(seed, false, 10.0) == land(seed, true, 10.0));
    }
}

/// Protects: noise read at a warped place past either edge continues what is on the other side ([`on_the_circle`]).
/// MUTATION: `x.rem_euclid(gw)` as `x.clamp(0.0, gw)`.
#[test]
fn a_place_warped_over_the_edge_is_the_place_on_the_other_side() {
    let noise = |x: f64| pfbm(x * 1.5 / 96.0, 0.3, 7, 2);
    let at = |x: f64| on_the_circle(x, 96, noise);
    for x in [0.0, 5.25, 40.0, 90.5] {
        assert!((at(x) - at(x + 96.0)).abs() < 1e-12 && (at(x) - at(x - 96.0)).abs() < 1e-12, "{x}");
    }
    assert!((at(96.0 - 1e-9) - at(0.0)).abs() < 1e-6, "no step at the line");
    assert_eq!(at(40.0), noise(40.0));
}

/// Protects: a crater, a volcano (its cone and its mark), a caldera's new shape and a supervolcano at the date line are whole: the stamp at column 2
/// is the stamp at column 50, moved along, bit for bit. The control: with `wrap` off each is cut off at the edge, and nothing lands on the far side.
/// MUTATION: `wrap` as `false` in any of the five `column` calls.
#[test]
fn a_disc_at_the_date_line_is_whole() {
    const K: usize = 48;
    type Stamp = Box<dyn Fn(f64, bool, &mut [f32], &mut [f32])>;
    let form = crater_age::CraterForm::by_size(9.0, 0.0, None);
    let site = |cx| SuperSite { cx, cy: 24.0, a: 8.0, b: 5.0, angle: 0.4, by_rule: true, parent: None };
    let stamps: Vec<(&str, Stamp)> = vec![
        ("crater", Box::new(move |cx, w, f, m| stamp_one_crater(GW, GH, f, m, cx, 24.0, 9.0, true, true, &form, true, w))),
        ("volcano", Box::new(|cx, w, f, m| _ = stamp_one_volcano(GW, GH, Some(f), m, 4000.0, cx, 24.0, 9.0, 3000.0, 0.1, None, None, VolcanicSetting::Arc, None, true, None, false, false, w))),
        ("supervolcano", Box::new(move |cx, w, f, m| { stamp_supervolcano(f, m, GW, GH, &site(cx), 9000.0, 2.0, false, None, w); })),
    ];
    // Rising ground, the same round both places: the supervolcano's floor is set by the ground at its rim, on both sides of the line.
    let ground: Vec<f32> = (0..GW * GH).map(|i| 0.4 + 0.002 * (i % GW) as f32).collect();
    for (name, stamp) in &stamps {
        let made = |cx: f64, w: bool| {
            let (mut f, mut m) = (if cx < K as f64 { cut(&ground, K) } else { ground.clone() }, vec![0f32; GW * GH]);
            stamp(cx, w, &mut f, &mut m);
            (f, m)
        };
        let (line, inland, old) = (made(2.0, true), made(2.0 + K as f64, true), made(2.0, false));
        assert!(line.0 == cut(&inland.0, K) && line.1 == cut(&inland.1, K), "{name}");
        assert!(line.0 != old.0 && (0..GW * GH).all(|i| i % GW < K || old.0[i] == ground[i - K]), "{name}: the control");
        assert!(made(50.0, false) == made(50.0, true), "{name}: away from the line nothing changes");
    }
    // The re-cut summit reads noise by the cone's own place, so it is asked only whether its far side is cut too.
    let far = |wrap| {
        let mut row = vec![PlacedEdifice { setting: VolcanicSetting::Arc, cx: 1.0, cy: 24.0, r: 11.0, h: 0.4, kind: Some(EdificeKind::Strato), age: 0.5, years: Some(5e6), crater: Some((0.05, 0.1)), rift_bearing: None }];
        let mut f = vec![0.5f32; GW * GH];
        assert_eq!(reprofile_calderas(GW, GH, &mut f, &mut row, 20.0, 2.0, false, wrap, None).calderas, 1);
        (0..GW * GH).any(|i| i % GW > K && f[i] != 0.5)
    };
    assert_eq!((far(false), far(true)), (false, true), "the caldera's far side");
}

/// A row of the volcano table: a young arc stratocone of radius `r` at `(cx, 24)` with a caldera.
fn cone(cx: f64, r: f64) -> PlacedEdifice {
    PlacedEdifice { setting: VolcanicSetting::Arc, cx, cy: 24.0, r, h: 0.3, kind: Some(EdificeKind::Strato), age: 0.0, years: Some(10.0), crater: None, rift_bearing: None }
}

/// Protects: what a disc draws from noise by place runs on through the date line: a volcano's lumps and gullies, a caldera's new shape and a
/// supervolcano's scallops are, bit for bit, those of the same disc at the same place on a map twice as wide, where nothing is cut.
/// MUTATIONS: `at as f64` as `x as f64` in `add_at`'s call in `stamp_one_volcano`, in either `add_at` of `reprofile_calderas`, or in `rim_push`'s.
#[test]
fn a_disc_keeps_its_own_pattern_over_the_date_line() {
    type Stamp = Box<dyn Fn(usize, &mut [f32], &mut [f32], bool)>;
    const CX: f64 = 94.0;
    let stamps: Vec<(&str, Stamp)> = vec![
        ("volcano", Box::new(|gw, f, m, w| _ = stamp_one_volcano(gw, GH, Some(f), m, 4000.0, CX, 24.0, 11.0, 3000.0, 0.1, Some(EdificeKind::Strato), None, VolcanicSetting::Arc, None, true, None, false, false, w))),
        ("caldera", Box::new(|gw, f, _, w| {
            let mut row = [PlacedEdifice { crater: Some((0.05, 0.1)), years: Some(5e6), age: 0.5, ..cone(CX, 11.0) }];
            assert_eq!(reprofile_calderas(gw, GH, f, &mut row, 20.0, 2.0, false, w, None).calderas, 1);
        })),
        ("supervolcano", Box::new(|gw, f, m, w| {
            let s = SuperSite { cx: CX, cy: 24.0, a: 8.0, b: 5.0, angle: 0.4, by_rule: false, parent: None };
            stamp_supervolcano(f, m, gw, GH, &s, 9000.0, 2.0, true, None, w);
        })),
    ];
    for (name, stamp) in &stamps {
        let made = |gw: usize, w: bool| {
            let (mut f, mut m) = (vec![0.5f32; gw * GH], vec![0f32; gw * GH]);
            stamp(gw, &mut f, &mut m, w);
            f
        };
        let (line, wide) = (made(GW, true), made(2 * GW, false));
        // Column x of the planet is column x of the wide map, or x + GW where the disc went on.
        let same = (0..GW * GH).all(|i| line[i] == wide[i / GW * 2 * GW + i % GW + if i % GW < 48 { GW } else { 0 }]);
        assert!(same && line != made(GW, false), "{name}");
    }
}

/// Protects: the volcanic arcs of an imported planet are the same wherever it is cut; without the wrap they are not.
/// MUTATION: `wrap` as `false` in `stamp_volcanic_arcs`.
#[test]
fn an_imported_arc_is_the_same_wherever_the_planet_is_cut() {
    let mut types = vec![0u8; GW * GH];
    (10..30).for_each(|y| types[y * GW + 1] = btype::ARC_OO);
    let arcs = |t: &[u8], w| infer::stamp_volcanic_arcs(t, GW, GH, None, w);
    assert!(cut(&arcs(&types, true), 48) == arcs(&cut(&types, 48), true));
    assert!(cut(&arcs(&types, false), 48) != arcs(&cut(&types, 48), false), "the control");
}

/// Protects: a volcano over the date line owns both its halves, by the index, by the plain scan and with the place its noise is read at running on;
/// and a finished world says itself, by its marks, whether the far half was stamped. A world whose cone was cut off at the edge answers as it always did.
/// MUTATIONS: `beside(x, e.cx, self.gw)` as `x` in `winner_at` or `top2_at`; the far half's buckets left out; `far > 0` as `true`; `return false` as `continue`.
#[test]
fn a_volcano_over_the_date_line_owns_both_halves() {
    for cx in [2.0, 93.0] {
        let e = [cone(cx, 11.0)];
        let marks = |w| {
            let (mut f, mut m) = (vec![0f32; GW * GH], vec![0f32; GW * GH]);
            stamp_one_volcano(GW, GH, Some(&mut f), &mut m, 4000.0, cx, 24.0, 11.0, 3000.0, 0.0, None, None, VolcanicSetting::Arc, None, true, None, false, false, w);
            m
        };
        let (whole, old) = (marks(true), marks(false));
        assert!(stands_over_the_line(&e[0], &whole, GW) && !stands_over_the_line(&e[0], &old, GW), "the marks tell");
        assert!(!stands_over_the_line(&cone(50.0, 11.0), &whole, GW), "a cone away from the line");
        // Another volcano's marks on a few cells where the far half would be do not make a cut-off cone whole.
        let near_by: Vec<f32> = (0..GW * GH).map(|i| if i / GW == 24 && i % GW % (GW - 5) < 5 { 1.0 } else { old[i] }).collect();
        assert!(!stands_over_the_line(&e[0], &near_by, GW), "a neighbour's marks");
        // Nor does a fainter mark all over it; a dome or a maar needs none, and a flood basalt is no stamp.
        let faint: Vec<f32> = whole.iter().map(|v| v * 0.7).collect();
        assert!(!stands_over_the_line(&e[0], &faint, GW), "an older volcano's marks");
        let of = |kind| PlacedEdifice { kind: Some(kind), ..e[0] };
        assert!([EdificeKind::Dome, EdificeKind::Maar].iter().all(|&k| stands_over_the_line(&of(k), &[0.0; GW * GH], GW)));
        assert!([EdificeKind::FloodBasalt, EdificeKind::Supervolcano].iter().all(|&k| !stands_over_the_line(&of(k), &whole, GW)));
        let idx = VolcanoIndex::round(&e, GW, GH, |e| stands_over_the_line(e, &whole, GW));
        let cut_off = VolcanoIndex::round(&e, GW, GH, |e| stands_over_the_line(e, &old, GW));
        let mut far = 0;
        for i in 0..GW * GH {
            let (x, y) = ((i % GW) as f64, (i / GW) as f64);
            let hit = idx.winner_at(x, y);
            assert_eq!(hit.is_some(), whole[i] > 0.0, "cx {cx}: cell ({x}, {y})");
            assert_eq!(hit, idx.top2_at(x, y).map(|((h, _), _)| h));
            assert_eq!(hit, owner_of(&e, x, y, Some((&whole, GW))));
            assert_eq!(cut_off.winner_at(x, y).is_some(), old[i] > 0.0, "cut off as before");
            assert_eq!(owner_of(&e, x, y, Some((&old, GW))).is_some(), old[i] > 0.0);
            if let Some(h) = hit {
                assert!((h.x - cx).hypot(y - 24.0) <= 11.0, "its place on the volcano: {}", h.x);
                far += usize::from(h.x != x);
            }
        }
        assert!(far > 50, "cx {cx}: {far} cells on the far side");
    }
}

/// Protects: an active volcano's crater at the date line is dried on both sides, exactly as inland. MUTATIONS: `wrap` as `false` in
/// `dry_active_craters`' index or in its `column`.
#[test]
fn a_crater_over_the_date_line_is_dried_whole() {
    let inland: Vec<f32> = (0..GW * GH).map(|i| {
        let t = ((i % GW) as f64 - 50.0).hypot((i / GW) as f64 - 24.0) / 15.0;
        (0.5 + if t < 0.3 { 0.1 } else { (0.2 * (1.0 - t)).max(0.0) }) as f32
    }).collect();
    let dried = |f: &[f32], cx: f64, wrap| {
        let mut f = f.to_vec();
        let r = edifice_pits::dry_active_craters(GW, GH, true, wrap, &mut f, 0.42, None, false, &[cone(cx, 15.0)]);
        (f, r.cells)
    };
    let (a, b, old) = (dried(&inland, 50.0, true), dried(&cut(&inland, 48), 2.0, true), dried(&cut(&inland, 48), 2.0, false));
    assert!(a.1 > 20 && b.1 == a.1 && b.0 == cut(&a.0, 48), "{} and {} cells", a.1, b.1);
    assert!(old.1 < a.1, "the control");
}

/// Protects (OG-11c): the belt breach drains a hollow over the date line as it drains the same hollow inland, with and without the
/// corners; 24 rough patches of belt, each clear of the poles. The control: without the wrap the edge
/// column is a way off the map and the patch at the line comes out otherwise. MUTATIONS: `wrap` as `false` in `breach`'s `beside4`; its `(west, east)` by the
/// other branch.
#[test]
fn the_belt_breach_is_the_same_wherever_the_planet_is_cut() {
    use crate::orogen::{breach_belt_pits, breach_belt_valleys};
    let (mut old, mut ties) = (0, 0);
    for seed in 0..24 {
        let mut rng = Mulberry32::new(seed);
        // Rough ground from 0.5 to 0.6, no two cells alike; the belt lies over columns 30 to 65 of the inland map, the line of the cut one.
        let ground: Vec<f32> = (0..GW * GH).map(|_| (0.5 + 0.1 * rng.next_f64()) as f32).collect();
        let mask: Vec<u8> = (0..GW * GH).map(|i| u8::from((30..66).contains(&(i % GW)) && (8..40).contains(&(i / GW)))).collect();
        for corners in [false, true] {
            let run = |k: usize, wrap: bool| {
                let (mut f, m) = (cut(&ground, k), cut(&mask, k));
                let (low, high) = if corners { breach_belt_valleys(GW, GH, wrap, &mut f, &m, 0.42, 0.05) } else { breach_belt_pits(GW, GH, wrap, &mut f, &m, 0.42, 0.05) };
                assert!(low + high > 100, "premise: a rough belt has hollows");
                f
            };
            // Two cells cut to the same height are taken in the order of their numbers, which a cut changes: seen once in the 48.
            let differ = cut(&run(0, true), 48).iter().zip(run(48, true)).filter(|(a, b)| **a != *b).count();
            ties += usize::from(differ > 0);
            assert!(differ <= if corners { 8 } else { 0 }, "seed {seed}, corners {corners}: {differ} cells");
            old += usize::from(cut(&run(0, false), 48) != run(48, false));
        }
    }
    assert!(old == 48 && ties <= 2, "the control {old}, ties {ties}");
}

/// Protects (OG-11b, F-14): on a planet whose ocean touches neither pole a crater is dried to just under its own rim, not to the height of the
/// lowest way in from the pole. The land rises from the ocean in the middle to 0.8 at both poles; the crater's rim stands at 0.62. MUTATION: the
/// open sea's seeds left out of `dry_active_craters`.
#[test]
fn a_crater_is_dried_to_its_own_rim_where_the_ocean_misses_the_poles() {
    let f: Vec<f32> = (0..GW * GH).map(|i| {
        let t = ((i % GW) as f64 - 50.0).hypot((i / GW) as f64 - 24.0) / 15.0;
        let pole = ((i / GW) as f64 - 23.5).abs() / 23.5;
        (if t < 1.0 { 0.62 - 0.2 * (t - 0.3).abs() } else { 0.3 + 0.5 * pole }) as f32
    }).collect();
    let open = open_sea::open_sea(&f, 0.42, GW, GH, true, true);
    assert!(open.iter().any(|&o| o) && (0..GW).all(|x| !open[x] && !open[(GH - 1) * GW + x]), "premise: an ocean that misses the poles");
    let centre = |sea: Option<&[bool]>| {
        let mut g = f.clone();
        edifice_pits::dry_active_craters(GW, GH, true, true, &mut g, 0.42, sea, false, &[cone(50.0, 15.0)]);
        g[24 * GW + 50]
    };
    let (old, new) = (centre(None), centre(Some(&open)));
    assert!(old > 0.75, "the control: a floor above the rim, {old}");
    assert!(new > 0.60 && new < 0.62, "just under the rim: {new}");
}

/// Protects (OG-11b): a volcano over the date line is recovered as one, whole, with its row's age, and its flanks' gullies in the zoomed tiles run on through the
/// line; without the wrap its far half is a second volcano at the edge of the map (the control). MUTATIONS: `wrap` as `false` in the
/// ascent's `column`, in the radius' `seen_from` or in `with_ages`; `owner_near` by its other branch
/// (the last block: there the clamp reads the last column, which is not the volcano's); `frame.seen_from(e, cx)` as `cx` in `edifice_furrow_at`.
#[test]
fn a_volcano_over_the_date_line_is_recovered_as_one() {
    use crate::edifice_furrows::{edifice_furrow_at, FurrowOpts};
    use edifice_pits::{flank_mask_from_volcanic_field, EdificeFrame};
    let marks = |cx: f64| {
        let (mut f, mut m) = (vec![0f32; GW * GH], vec![0f32; GW * GH]);
        stamp_one_volcano(GW, GH, Some(&mut f), &mut m, 4000.0, cx, 24.0, 15.0, 3000.0, 0.0, None, None, VolcanicSetting::Arc, None, true, None, false, false, true);
        m
    };
    let frame = |cx: f64, wrap| EdificeFrame::from_volcanic_field(&marks(cx), GW, GH, wrap);
    let row = |cx: f64| [PlacedEdifice { years: Some(5e5), ..cone(cx, 15.0) }];
    let (one, inland, old) = (frame(2.0, true).with_ages(&row(2.0)), frame(50.0, true).with_ages(&row(50.0)), frame(2.0, false));
    assert_eq!((one.edifices.len(), old.edifices.len()), (1, 2));
    let (a, b) = (&one.edifices[0], &inland.edifices[0]);
    assert!((a.cx, a.cy, a.r, a.furrows) == (2.0, 24.0, b.r, b.furrows) && a.furrows != 1.0, "{a:?} against {b:?}");
    let mask = |cx: f64| flank_mask_from_volcanic_field(&marks(cx), GW, GH, true);
    assert!(mask(2.0) == cut(&mask(50.0), 48));
    // A row a hair west of the line, its peak cell a hair east of it.
    assert!(frame(0.0, true).with_ages(&row(95.8)).edifices[0].furrows != 1.0);
    let o = FurrowOpts { km_per_cell: 1.0, spacing_km: 1.5, peak_m: 4000.0, sea: 0.42 };
    let at = |x: f64| edifice_furrow_at(&one, x, 20.0, 1.0 / 16.0, &o);
    let far = (0..64).map(|k| at(88.0 + k as f64 / 8.0)).filter(|v| *v != 0.0).count();
    assert!(far > 40 && (at(96.0 - 1e-7) - at(0.0)).abs() < 1e-6 && at(0.0) != 0.0, "{far}, {} and {}", at(96.0 - 1e-7), at(0.0));
    // A volcano whose west foot is the first column: half a cell west of the line, the nearest column is that one and not the last.
    let foot = frame(14.0, true);
    let owned = |x: f64| foot.owner_near(x, 24.0).is_some();
    assert_eq!((owned(0.0), owned(95.0), owned(95.4), owned(95.6)), (true, false, false, true));
}

/// Protects (OG-11b, F-04): hollows on the flanks of a volcano over the date line are filled as inland. The control: without the wrap the edge
/// column is a way off the map, and a hollow there stays. MUTATION: `wrap` as `false` in `fill_edifice_flank_pits`' `beside4`.
#[test]
fn flank_pits_over_the_date_line_are_filled() {
    use edifice_pits::{fill_edifice_flank_pits, flank_mask_from_volcanic_field};
    let mut m = vec![0f32; GW * GH];
    stamp_one_volcano(GW, GH, Some(&mut vec![0f32; GW * GH]), &mut m, 4000.0, 50.0, 24.0, 15.0, 3000.0, 0.0, None, None, VolcanicSetting::Arc, None, true, None, false, false, true);
    let mask = flank_mask_from_volcanic_field(&m, GW, GH, true);
    for seed in 0..24 {
        let mut rng = Mulberry32::new(seed);
        let ground: Vec<f32> = m.iter().map(|&v| (0.5 + 0.1 * f64::from(v) + 0.05 * rng.next_f64()) as f32).collect();
        let run = |k: usize, wrap| {
            let mut f = cut(&ground, k);
            fill_edifice_flank_pits(GW, GH, wrap, &mut f, &cut(&mask, k));
            f
        };
        assert!(cut(&run(0, true), 48) == run(48, true), "seed {seed}");
        assert!(cut(&run(0, false), 48) != run(48, false), "seed {seed}: the control");
    }
}
