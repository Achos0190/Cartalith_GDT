// Tests for the two geographic M8 kinds built 2026-11-30, Saddle (`pool_saddle`) and River crossing
// (`pool_river_crossing`). `include!`d into `landmark.rs`'s own `mod tests`, after `m9_tests.rs`, so
// they share its fixtures (`SEA`, `PEAK_M`, `straight`, `real_world`, `real_inputs`, `only_kinds`);
// items only, no inner attributes.

/// Test fixture: a 128 x 96 hyperbolic-paraboloid col at (64, 48) on a 256 km map (2 km a cell, so
/// the broad analysis reach is 13 cells). Along x the ground rises `rise_m` by 6 cells either side
/// and stays there (two summits' shoulders); along y it falls `drop_m` the same way (two valleys).
/// The corridor raster is supplied directly, a single bump of height `corridor` at the col, so the
/// test is about the saddle detector and not about `build_route_corridors`.
fn col_world(rise_m: f64, drop_m: f64, corridor: f32) -> (Vec<f32>, Vec<f32>) {
    let (gw, gh) = (128usize, 96usize);
    let mpu = PEAK_M / (1.0 - SEA);
    let (r, d) = ((rise_m / mpu) as f32, (drop_m / mpu) as f32);
    let mut field = vec![0f32; gw * gh];
    let mut cor = vec![0f32; gw * gh];
    for y in 0..gh {
        for x in 0..gw {
            let dx = ((x as f32 - 64.0) / 6.0).powi(2).min(1.0);
            let dy = ((y as f32 - 48.0) / 6.0).powi(2).min(1.0);
            field[y * gw + x] = 0.60 + r * dx - d * dy;
            let dd = (x as f32 - 64.0).powi(2) + (y as f32 - 48.0).powi(2);
            cor[y * gw + x] = corridor * (-dd / 20.0).exp();
        }
    }
    (field, cor)
}

/// Runs the pass over [`col_world`] with only `keys` armed.
fn run_col(rise_m: f64, drop_m: f64, corridor: f32, keys: &[&str]) -> LandmarkResult {
    let (field, cor) = col_world(rise_m, drop_m, corridor);
    let mut inp = LandmarkInputs::new(&field, 128, 96, SEA, false, 256.0);
    inp.peak_m = PEAK_M;
    inp.corridors = Some(&cor);
    generate(&inp, &only_kinds(keys), 3)
}

/// Protects: a col between two summits is a Saddle, placed on the col cell itself, and its facts
/// name the rise and the drop. 150 m each way, corridor 0.2 (under Mountain pass's 0.35).
#[test]
fn a_col_between_two_summits_is_a_saddle() {
    let r = run_col(150.0, 150.0, 0.2, &["saddle"]);
    let at: Vec<(usize, usize)> = r.landmarks.iter().filter(|l| l.kind == "saddle").map(|l| (l.x, l.y)).collect();
    assert_eq!(at, vec![(64, 48)], "funnel {:?}", r.funnel("saddle"));
    let l = r.landmarks.iter().find(|l| l.kind == "saddle").unwrap();
    assert!(l.causal.iter().any(|f| f.starts_with("summits rise 150")), "{:?}", l.causal);
}

/// Protects: `SADDLE_MIN_RELIEF_M` is 100 m on both halves of the saddle-point test, by fixtures
/// just either side of the line: summits 90 m above the col place nothing and 110 m place the col;
/// the same for the valley drop. Mutant: the constant at 80.0 places the 90 m cases.
#[test]
fn a_saddle_needs_a_hundred_metres_up_both_ways_and_down_both_ways() {
    assert_eq!(run_col(90.0, 150.0, 0.2, &["saddle"]).placed("saddle"), 0, "a 90 m rise is a notch");
    assert_eq!(run_col(110.0, 150.0, 0.2, &["saddle"]).placed("saddle"), 1);
    assert_eq!(run_col(150.0, 90.0, 0.2, &["saddle"]).placed("saddle"), 0, "a 90 m drop is a shelf");
    assert_eq!(run_col(150.0, 110.0, 0.2, &["saddle"]).placed("saddle"), 1);
    // Flat ground under the same corridor bump: no summits, no valleys, nothing.
    assert_eq!(run_col(0.0, 0.0, 0.2, &["saddle"]).placed("saddle"), 0);
}

/// Protects: the partition with Mountain pass. The same col with a corridor of 0.5 (over
/// `PASS_MIN_CORRIDOR`, 0.35; its relief is 300 m, over `PASS_MIN_FLANK_RELIEF_M`, 200 m) is
/// Mountain pass's, and Saddle places nothing and counts it as a constraint reject, even with
/// cross-type competition off. Mutant: removing the partition test places a saddle on the pass cell.
#[test]
fn a_col_mountain_pass_accepts_is_never_also_a_saddle() {
    let mut s = only_kinds(&["saddle", "mountain_pass"]);
    s.cross_type_competition = false;
    let (field, cor) = col_world(150.0, 150.0, 0.5);
    let mut inp = LandmarkInputs::new(&field, 128, 96, SEA, false, 256.0);
    inp.peak_m = PEAK_M;
    inp.corridors = Some(&cor);
    let r = generate(&inp, &s, 3);
    assert_eq!(r.placed("mountain_pass"), 1, "{:?}", r.funnel("mountain_pass"));
    assert_eq!(r.placed("saddle"), 0, "{:?}", r.funnel("saddle"));
    assert!(r.funnel("saddle").unwrap().rejected_constraint >= 1);
    // Without the corridor field there is no pinch point to read: NoTerrain, not a guess.
    let mut bare = LandmarkInputs::new(&field, 128, 96, SEA, false, 256.0);
    bare.peak_m = PEAK_M;
    let r2 = generate(&bare, &only_kinds(&["saddle"]), 3);
    assert_eq!(r2.funnel("saddle").unwrap().limit, LandmarkLimit::NoTerrain);
}

/// Test fixture: a 64 x 64 map, 256 km wide, sea from row 60. One river down column 32 to the
/// coast, Strahler order 2 above row 20 and 3 (navigable) from it, flow rising downstream; three
/// roads across it at rows 10, 30 and 50. Returns field, channel, receivers, order, flow and ways.
#[allow(clippy::type_complexity)]
fn river_world() -> (Vec<f32>, Vec<u8>, Vec<i32>, Vec<i16>, Vec<f32>, Vec<crate::Way>) {
    let (gw, gh) = (64usize, 64usize);
    let mut field = vec![0.60f32; gw * gh];
    let mut chan = vec![0u8; gw * gh];
    let mut recv = vec![-1i32; gw * gh];
    let mut order = vec![0i16; gw * gh];
    let mut flow = vec![1f32; gw * gh];
    for y in 60..gh {
        for x in 0..gw {
            field[y * gw + x] = 0.30;
        }
    }
    for y in 0..60 {
        let i = y * gw + 32;
        chan[i] = 1;
        recv[i] = ((y + 1) * gw + 32) as i32;
        order[i] = if y >= 20 { 3 } else { 2 };
        flow[i] = 100.0 * (y + 1) as f32;
    }
    let ways = [10usize, 30, 50]
        .iter()
        .map(|&y| straight((20, y), (44, y), crate::WayType::Road))
        .collect();
    (field, chan, recv, order, flow, ways)
}

/// Protects: River crossing is the LOWEST road crossing of a navigable river: of three roads, the
/// one at row 10 crosses order-2 water and is not counted, the one at row 30 is a crossing but not
/// the lowest (one constraint reject), and the one at row 50 is placed. Mutants: taking the
/// greatest distance to the outlet places row 30; dropping the `NAVIGABLE_ORDER` gate makes the
/// reject count 2.
#[test]
fn a_river_crossing_is_the_lowest_crossing_of_a_navigable_river() {
    let (field, chan, recv, order, flow, ways) = river_world();
    let mut inp = LandmarkInputs::new(&field, 64, 64, SEA, false, 256.0);
    inp.peak_m = PEAK_M;
    inp.channel = Some(&chan);
    inp.recv = Some(&recv);
    inp.order = Some(&order);
    inp.flow = Some(&flow);
    inp.ways = &ways;
    let r = generate(&inp, &only_kinds(&["river_crossing"]), 1);
    let at: Vec<(usize, usize)> = r.landmarks.iter().filter(|l| l.kind == "river_crossing").map(|l| (l.x, l.y)).collect();
    assert_eq!(at, vec![(32, 50)], "funnel {:?}", r.funnel("river_crossing"));
    let f = r.funnel("river_crossing").unwrap();
    assert_eq!((f.candidates, f.rejected_constraint), (2, 1), "{f:?}");
    let l = r.landmarks.iter().find(|l| l.kind == "river_crossing").unwrap();
    assert!(l.causal.iter().any(|c| c.contains("crosses by a")), "{:?}", l.causal);
    // No way graph: NoTerrain, never a crossing guessed from the river alone.
    inp.ways = &[];
    let r2 = generate(&inp, &only_kinds(&["river_crossing"]), 1);
    assert_eq!(r2.funnel("river_crossing").unwrap().limit, LandmarkLimit::NoTerrain);
}

/// Protects: both kinds on a generated world (256 x 192, seed 24601, the real routed network):
/// Saddle places at least once (measured 2026-11-30: 461 eight-neighbour col cells, 2 pass the
/// broad test, 1 placed), River crossing places at least once and, under the default cross-type competition, never on a
/// cell that a Ford or Bridge site also holds; every Saddle sits where Mountain pass would refuse
/// (corridor under 0.35, the literal `PASS_MIN_CORRIDOR`); caps hold. Also prints the funnels, the
/// "measured on a real world" record for the STATUS entry.
#[test]
fn saddle_and_river_crossing_on_a_generated_world() {
    let r = real_world(256, 192, 24601);
    let pairs = real_resource_pairs(&r.resources);
    let inp = real_inputs(&r, &pairs);
    let out = generate(&inp, &LandmarkSettings::default(), 7);
    for k in ["saddle", "river_crossing", "mountain_pass", "ford", "bridge_site"] {
        println!("{k}: {:?}", out.funnel(k));
    }
    let cells = |k: &str| -> std::collections::BTreeSet<(usize, usize)> {
        out.landmarks.iter().filter(|l| l.kind == k).map(|l| (l.x, l.y)).collect()
    };
    let rc = cells("river_crossing");
    assert!(!rc.is_empty(), "no river crossing on a world with a routed network: {:?}", out.funnel("river_crossing"));
    assert!(rc.len() <= 20, "over its default cap");
    assert!(rc.is_disjoint(&cells("ford")) && rc.is_disjoint(&cells("bridge_site")));
    for &(x, y) in &cells("saddle") {
        assert!((r.corridors[y * r.gw + x] as f64) < 0.35, "a saddle on a cell Mountain pass accepts");
    }
    assert!(!cells("saddle").is_empty(), "no saddle on a mountainous world: {:?}", out.funnel("saddle"));
    assert!(cells("saddle").len() <= 16, "over its default cap");
    assert!(cells("saddle").is_disjoint(&cells("mountain_pass")));
}

/// Protects: the silently-empty rule on an all-ocean world: both kinds run, place nothing and do
/// not panic.
#[test]
fn saddle_and_river_crossing_on_an_all_ocean_world_place_nothing() {
    let field = vec![0.1f32; 64 * 48];
    let cor = vec![0.0f32; 64 * 48];
    let mut inp = LandmarkInputs::new(&field, 64, 48, SEA, false, 256.0);
    inp.peak_m = PEAK_M;
    inp.corridors = Some(&cor);
    let r = generate(&inp, &only_kinds(&["saddle", "river_crossing"]), 1);
    assert_eq!(r.placed("saddle"), 0);
    assert_eq!(r.placed("river_crossing"), 0);
}
