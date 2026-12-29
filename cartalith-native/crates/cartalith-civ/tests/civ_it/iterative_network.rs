//! `civ_iterative_network` -- `_civIterativeAutoWorld`'s centrality -> tier
//! loop (reference v2.11 lines 26099-26123) -- over a real generated world.
//!
//! The per-round rule and the betweenness it reads are golden-verified against
//! the reference's own source in `golden_parity_centrality_feedback.rs`. What
//! this file checks is the part that golden cannot see, because it needs a
//! network: that the place pairs the loop feeds the metrics are exactly the
//! pairs the consolidated ways carry, in the same order; that one pass is
//! byte-identical to the single network build the port made before the loop
//! existed; and that the loop runs `passes - 1` re-tiering rounds, not more or
//! fewer.
//!
//! `world_placements` mirrors `cartalith_civ::pipeline::compute_civilisation_with`'s
//! auto-populate path up to the network call (that function hands out only the finished
//! layer, and was private to a cdylib until R2 T2-d), with the app's own four
//! `params::defaults()` divergence flags switched on.

use cartalith_civ as civ;

/// Everything the network and placement tests need from one generated world:
/// grid size and wrap flag, map width, the terrain state, water bodies, biome
/// raster, river-order raster, the auto-populated placements, and the
/// suitability, flood and flow-threshold inputs placement read.
/// Why: the loop under test needs a real network, which only a generated
/// world supplies; a synthetic fixture could not make the edge reordering
/// below observable.
/// Must never: be hand-built; it is only valid as the output of
/// [`world_placements`].
pub struct CivWorld {
    pub gw: usize,
    pub gh: usize,
    pub world: bool,
    pub map_width_km: f64,
    pub ws: cartalith_engine::WorldState,
    pub wb: civ::WaterBodies,
    pub biome: Vec<u8>,
    pub river_order: Vec<i16>,
    pub places: Vec<civ::SettlementPlacement>,
    pub suit: Vec<f32>,
    pub flood: Vec<f32>,
    pub flow_thresh: f64,
    pub factions: i32,
}

/// Generates a world at `size` x `size * 3 / 4` with `seed` and runs the
/// auto-populate path up to the network call, mirroring
/// `compute_civilisation_with` (the module doc says why it is not called
/// directly). The four divergence flags (`crater.physical_model`,
/// `volc.exclude_transform`, `volc.edifice_model`, `integrate_drainage`) are
/// switched on to match the app's `params::defaults()`.
/// Why: tests assert on this world's own behaviour, so it must be the world
/// the app builds; if `compute_civilisation` changes and this does not, the
/// tests pass over a world the app no longer makes.
/// Must never: use the engine's bare defaults, which leave those four flags
/// off.
pub fn world_placements(size: usize, seed: i32) -> CivWorld {
    let mut p = cartalith_engine::WorldParams::defaults(size, size * 3 / 4, seed);
    p.crater.physical_model = true;
    p.volc.exclude_transform = true;
    p.volc.edifice_model = true;
    p.integrate_drainage = true;
    let (gw, gh, world, mwk) = (p.gw, p.gh, p.world, p.map_width_km);
    let ws = cartalith_engine::generate_terrain(&p);
    let sea = ws.sea_level;
    let wb = civ::build_water_bodies(&ws.field, gw, gh, sea, world, Some(&ws.rainfall));
    let biome = civ::build_biome_raster(&wb.classification, &ws.temperature, &ws.rainfall);
    let soil_slope = civ::build_slope_field(&ws.field, gw, gh, world);
    let lith = civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, sea);
    let soil = civ::build_soil_fertility(&lith, &ws.temperature, &ws.rainfall, &soil_slope, &ws.age_field);
    let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, mwk);
    let water_access = civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea, flow_thresh, false);
    let cap = civ::build_carrying_capacity(&soil, &water_access, Some(&biome), &ws.temperature, &ws.field, sea, 0.0, None);
    let resources = civ::build_resource_potentials(
        &lith, Some(&ws.boundary_type), Some(&ws.shear_field), Some(&ws.flow_discharge), Some(&biome),
        &ws.field, &ws.rainfall, &ws.age_field, gw, gh, sea, Some(&ws.volcanic_field), true, false, false,
    );
    let raw_slope = civ::build_raw_slope_field(&ws.field, gw, gh, world);
    let corridors = civ::build_route_corridors(&ws.field, &raw_slope, Some(&ws.flow_discharge), gw, gh, sea, world, flow_thresh);
    let landmass = civ::build_landmass_quality(&ws.field, Some(&cap), gw, gh, sea, world);
    let coast_reach = civ::build_coast_reach(
        &cartalith_terrain::vector::trace_coastline(&ws.field, gw, gh, sea), &wb.classification, gw, gh,
    );
    let flood = civ::build_flood_field(&ws.field, &ws.flow_discharge, &raw_slope, gw, gh, sea);
    let (river_order, river_polys) =
        civ::fresh_river_network(&ws.field, &ws.flow_discharge, gw, gh, sea, world, p.river_density, mwk, ws.integrated_drainage);
    let river_reach = civ::build_river_reach(&river_polys, &river_order, gw, gh);
    let ctx = civ::SuitabilityCtx {
        water_bodies: Some(&wb.classification),
        corridor: Some(&corridors),
        landmass: Some(&landmass.quality),
        flow: Some(&ws.flow_discharge),
        river_reach: Some(&river_reach),
        coast_reach: Some(&coast_reach),
        river_front: None,
        confluence: None,
        resources: Some(&resources),
        rain: Some(&ws.rainfall),
        flood: Some(&flood),
        slope_raw: Some(&raw_slope),
        flow_thresh,
    };
    let suit = civ::build_settlement_suitability(&soil, &water_access, &cap, &ws.field, &soil_slope, gw, gh, sea, Some(&ctx));
    let seeds = civ::find_settlement_seeds(&suit, gw, gh, p.civ.seed_thresh, (gw as f64 / p.civ.seed_suppress_div).floor().max(6.0));
    let places = civ::place_settlements_with_water_edge_snap(
        &seeds, &suit, &ws.field, &wb.classification, &wb.fill_level, gw, gh, sea, world, p.civ.factions.max(1),
        &flood, &ws.flow_discharge, flow_thresh, mwk,
    );
    CivWorld { gw, gh, world, map_width_km: mwk, ws, wb, biome, river_order, places, suit, flood, flow_thresh, factions: p.civ.factions.max(1) }
}

impl CivWorld {
    /// `compute_civilisation`'s fixed-counts placement: the reference's
    /// `thresh 0.35` and total-derived `suppR`, then the quota classifier.
    pub fn place_counted(&self, want: [usize; 5]) -> Vec<civ::SettlementPlacement> {
        let (thresh, supp_r) = civ::civ_want_counts_seed_params(self.gw, want.iter().sum());
        let seeds = civ::find_settlement_seeds(&self.suit, self.gw, self.gh, thresh, supp_r);
        civ::place_settlements_with_counts(
            &seeds, &self.suit, &self.ws.field, &self.wb.classification, &self.wb.fill_level, self.gw, self.gh,
            self.ws.sea_level, self.world, self.factions, &self.flood, &self.ws.flow_discharge, self.flow_thresh,
            self.map_width_km, Some(want),
        )
    }
    /// Runs `civ_hierarchical_network_topology` over `places` with this
    /// world's field, flow, river order, biome and water bodies. Takes the
    /// places as an argument so a test can feed re-tiered places.
    pub fn network(&self, places: &[civ::SettlementPlacement]) -> civ::HierarchicalNetworkResult {
        civ::civ_hierarchical_network_topology(
            places, self.gw, self.gh, self.ws.sea_level, &self.ws.field, &self.ws.flow_discharge,
            &self.river_order, &self.biome, &self.wb.classification, self.world, self.map_width_km,
        )
    }
    /// Runs `civ_iterative_network` (the centrality -> tier loop) for
    /// `passes` rounds with this world's inputs, re-tiering `places` in place
    /// and returning the final network.
    pub fn iterate(&self, places: &mut [civ::SettlementPlacement], passes: usize) -> civ::HierarchicalNetworkResult {
        civ::civ_iterative_network(
            places, passes, self.gw, self.gh, self.ws.sea_level, &self.ws.field, &self.ws.flow_discharge,
            &self.river_order, &self.biome, &self.wb.classification, self.world, self.map_width_km,
        )
    }
}

/// True when two networks have equal usage counts, degrees, and edge lists
/// (endpoints and path, in order).
/// Why: `HierarchicalNetworkResult` is compared piecewise rather than by
/// `==`; a field not listed here is not checked, so a new field on the result
/// needs adding.
fn same_net(a: &civ::HierarchicalNetworkResult, b: &civ::HierarchicalNetworkResult) -> bool {
    a.usage_count == b.usage_count
        && a.degree_of == b.degree_of
        && a.edges.len() == b.edges.len()
        && a.edges.iter().zip(&b.edges).all(|(x, y)| x.a == y.a && x.b == y.b && x.path == y.path)
}

/// Protects: the place pairs the centrality loop feeds `civ_network_betweenness`:
/// `civ_network_way_pairs` must equal the pairs the consolidated ways carry, in the same order,
/// with each edge's run collapsed. Red means the loop measures a different graph from the one the
/// user sees drawn. The `assert_ne!` against raw edge order proves this world reorders edges, so a
/// pairs function that skipped the sort would be caught.
#[test]
fn way_pairs_are_the_consolidated_ways_pairs_in_order() {
    let w = world_placements(256, 12345);
    assert!(w.places.len() >= 8, "fixture too small: {} places", w.places.len());
    let net = w.network(&w.places);
    let named: Vec<civ::NamedSettlement> = w
        .places
        .iter()
        .map(|&placement| civ::NamedSettlement { tid: 0, placement, name: String::new(), pop: 0 })
        .collect();
    let ways = civ::civ_consolidate_and_smooth_ways(&net, &named, &w.ws.field, &w.wb.classification, w.gw, w.gh, w.map_width_km);
    // Every way the metrics read, in order, with each edge's run of ways
    // collapsed to one entry -- a repeat is a no-op in the adjacency `Set`.
    let mut from_ways: Vec<(usize, usize)> = Vec::new();
    for way in &ways {
        assert!(way.pts.len() >= 2, "a way the metrics would skip");
        if from_ways.last() != Some(&(way.a_idx, way.b_idx)) {
            from_ways.push((way.a_idx, way.b_idx));
        }
    }
    let pairs = civ::civ_network_way_pairs(&net);
    assert_eq!(pairs.len(), net.edges.len());
    assert_eq!(from_ways, pairs);
    // And the order is not the raw edge order on this world, so the check
    // above would catch a pairs function that skipped the sort.
    let raw: Vec<(usize, usize)> = net.edges.iter().map(|e| (e.a, e.b)).collect();
    assert_ne!(raw, pairs, "fixture does not reorder edges; pick another seed");
}

/// Protects: that one pass is byte-identical to the single network build the port made before the
/// loop existed, with no re-tiering, and that `passes == 0` is clamped to one pass rather than
/// running three. Red means the loop changed output for a one-pass caller.
#[test]
fn one_pass_is_the_single_network_build() {
    let w = world_placements(256, 12345);
    let before = w.places.clone();
    let single = w.network(&w.places);
    let mut places = w.places.clone();
    let looped = w.iterate(&mut places, 1);
    assert!(same_net(&single, &looped));
    assert_eq!(places, before, "one pass must not re-tier");
    // `passes == 0` is clamped to one pass, not three.
    let mut places0 = w.places.clone();
    assert!(same_net(&single, &w.iterate(&mut places0, 0)));
    assert_eq!(places0, before);
}

/// Protects: the loop count: `CIV_AUTO_WORLD_PASSES` (3) means network, re-tier, network, re-tier,
/// network, i.e. two feedback rounds, checked against the same steps done by hand. The two
/// `assert_ne!` calls show each round moves something on this fixture, so an off-by-one in the
/// count cannot pass by coincidence. Only `kind` may move: position, faction, seat and port flags
/// must not.
#[test]
fn three_passes_run_two_feedback_rounds() {
    let w = world_placements(256, 12345);
    // By hand: network, re-tier, network, re-tier, network.
    let mut by_hand = w.places.clone();
    for _ in 0..2 {
        let net = w.network(&by_hand);
        let btw = civ::civ_network_betweenness(by_hand.len(), &civ::civ_network_way_pairs(&net));
        civ::civ_centrality_tier_feedback(&mut by_hand, &btw);
    }
    let last = w.network(&by_hand);

    let mut places = w.places.clone();
    let net = w.iterate(&mut places, civ::CIV_AUTO_WORLD_PASSES);
    assert_eq!(civ::CIV_AUTO_WORLD_PASSES, 3);
    assert_eq!(places, by_hand);
    assert!(same_net(&net, &last));

    // Each round is observable on this world, so an off-by-one in the loop
    // count cannot pass the equality above by coincidence.
    let mut two = w.places.clone();
    w.iterate(&mut two, 2);
    assert_ne!(two, w.places, "round 1 moved nothing on this fixture");
    assert_ne!(two, places, "round 2 moved nothing on this fixture");
    // Only `kind` moves; position, faction, seat flag and port flag do not.
    for (a, b) in places.iter().zip(&w.places) {
        assert_eq!((a.x, a.y, a.faction, a.capital, a.coastal), (b.x, b.y, b.faction, b.capital, b.coastal));
    }
}

/// Protects: the re-baseline this loop is, measured: per world, the tier histogram the
/// port produced before the loop existed (one pass) against the one it
/// produces now (`CIV_AUTO_WORLD_PASSES`), plus how many seats changed kind.
/// `cargo test -p cartalith-civ --test civ_it iterative_network:: -- --ignored --nocapture`
#[test]
#[ignore = "measurement, prints a table"]
fn measure_tier_shift() {
    // Protects: nothing; it is an ignored measurement that prints a table
    // (tier histogram before and after the loop over 15 worlds) and asserts
    // nothing. It exists to size the re-baseline the loop made. Red can only
    // mean a panic in world generation.
    use civ::SettlementKind::*;
    let hist = |ps: &[civ::SettlementPlacement]| {
        [Capital, City, Town, Village, Hamlet].map(|k| ps.iter().filter(|p| p.kind == k).count())
    };
    println!("size seed | places | before C/Ci/T/V/H | after C/Ci/T/V/H | moved | seat demoted | promoted to capital | edges before->after");
    for size in [256usize, 384, 512] {
        for seed in [12345, 24601, 314159, 7, 99991] {
            let w = world_placements(size, seed);
            let before_net = w.network(&w.places);
            let mut after = w.places.clone();
            let after_net = w.iterate(&mut after, civ::CIV_AUTO_WORLD_PASSES);
            let moved = after.iter().zip(&w.places).filter(|(a, b)| a.kind != b.kind).count();
            let seat_demoted = after.iter().filter(|p| p.capital && p.kind != Capital).count();
            let new_cap = after.iter().filter(|p| !p.capital && p.kind == Capital).count();
            println!(
                "{size} {seed} | {} | {:?} | {:?} | {moved} | {seat_demoted} | {new_cap} | {}->{}",
                w.places.len(), hist(&w.places), hist(&after), before_net.edges.len(), after_net.edges.len()
            );
        }
    }
}

/// Protects: census of duplicate geometry in the consolidated ways over real worlds
/// (`DUPLICATE_WAYS_FINDING_2026-10-18.md`): pairs of ways whose point lists
/// are identical, or one the reverse of the other, split by whether both come
/// from the same raw edge or from two different edges.
/// `cargo test -p cartalith-civ --test civ_it iterative_network::measure_duplicate_ways -- --ignored --nocapture`
#[test]
#[ignore = "measurement, prints a table"]
fn measure_duplicate_ways() {
    // Protects: nothing; an ignored measurement. Red can only mean a panic.
    println!("size seed | edges | ways | same-edge dup pairs | cross-edge dup pairs | reversed dup pairs | dup km");
    for size in [256usize, 384, 512] {
        for seed in [12345, 24601, 314159, 7, 99991, 719004] {
            let w = world_placements(size, seed);
            let mut places = w.places.clone();
            let net = w.iterate(&mut places, civ::CIV_AUTO_WORLD_PASSES);
            let named: Vec<civ::NamedSettlement> =
                places.iter().map(|&placement| civ::NamedSettlement { tid: 0, placement, name: String::new(), pop: 0 }).collect();
            let ways = civ::civ_consolidate_and_smooth_ways(&net, &named, &w.ws.field, &w.wb.classification, w.gw, w.gh, w.map_width_km);
            let (mut same, mut cross, mut rev, mut km) = (0, 0, 0, 0.0);
            for i in 0..ways.len() {
                for j in (i + 1)..ways.len() {
                    let (a, b) = (&ways[i], &ways[j]);
                    let fwd = a.pts == b.pts;
                    let bwd = !fwd && a.pts.iter().eq(b.pts.iter().rev());
                    if !(fwd || bwd) {
                        continue;
                    }
                    if bwd {
                        rev += 1;
                    }
                    if (a.a_idx, a.b_idx) == (b.a_idx, b.b_idx) {
                        same += 1;
                    } else {
                        cross += 1;
                    }
                    km += b.km;
                }
            }
            println!("{size} {seed} | {} | {} | {same} | {cross} | {rev} | {km:.1}", net.edges.len(), ways.len());
        }
    }
}

// ---------------------------------------------------------------------------
// `wantCounts` (reference v2.11 25863-25932): user-fixed per-tier counts. The
// classifier itself is golden-verified in `golden_parity_want_counts.rs`; these
// check it on real placement, where the candidate list is what limits it.
// ---------------------------------------------------------------------------

/// Counts places per [`civ::SettlementKind`] in the order Capital, City,
/// Town, Village, Hamlet, the same order as the `want` arrays.
fn hist(ps: &[civ::SettlementPlacement]) -> [usize; 5] {
    use civ::SettlementKind::*;
    [Capital, City, Town, Village, Hamlet].map(|k| ps.iter().filter(|p| p.kind == k).count())
}

/// Protects: the reference's substitution, pinned as literals worked by hand:
/// 256/22 = 11.636; x sqrt(33/24) = 13.645 -> 14; a total under 8 is floored
/// to 8, x sqrt(33/8) = 23.63 -> 24; a 64-cell grid asking for 2000 rounds to
/// 0 and takes the floor of 3.
#[test]
fn want_counts_seed_params_are_the_references() {
    // Protects: `civ_want_counts_seed_params`, the reference's seed-threshold
    // and suppression-radius substitution for fixed per-tier counts
    // (`wantCounts`, reference 25863-25932): the 0.35 threshold, the
    // sqrt(33/24) scaling, the floor of a total under 8 to 8, and the floor
    // of 3. The literals are the hand-worked values in the doc above; a
    // mutation of the 22 or 33 constants (24 is a test input) changes a row.
    assert_eq!(civ::civ_want_counts_seed_params(256, 24), (0.35, 14.0));
    assert_eq!(civ::civ_want_counts_seed_params(256, 2), (0.35, 24.0));
    assert_eq!(civ::civ_want_counts_seed_params(256, 8), (0.35, 24.0));
    assert_eq!(civ::civ_want_counts_seed_params(64, 2000), (0.35, 3.0));
}

/// Protects: counts off is the default placement, field for field -- the same seeds
/// through the counts entry point with `None` give what the production
/// function gave before it existed.
#[test]
fn no_counts_is_the_default_placement() {
    // Protects: that passing `None` for counts to
    // `place_settlements_with_counts` is exactly the default placement, field
    // for field. Red means the counts entry point changed behaviour for
    // callers who set no counts. The literals 0.42 and 22.0 mirror the
    // defaults `world_placements` uses; if either default moves, this fails
    // at the equality, which is the intended signal.
    let w = world_placements(256, 12345);
    let seeds = civ::find_settlement_seeds(&w.suit, w.gw, w.gh, 0.42, (w.gw as f64 / 22.0).floor().max(6.0));
    let none = civ::place_settlements_with_counts(
        &seeds, &w.suit, &w.ws.field, &w.wb.classification, &w.wb.fill_level, w.gw, w.gh, w.ws.sea_level, w.world,
        w.factions, &w.flood, &w.ws.flow_discharge, w.flow_thresh, w.map_width_km, None,
    );
    assert_eq!(none, w.places);
    assert!(w.places.len() >= 8, "fixture too small");
}

/// Protects: on real worlds, every requested tier count is met exactly whenever the
/// world yields at least as many sites as were asked for; when it yields
/// fewer, the quota is consumed in rank order and the shortfall falls on the
/// LAST tiers with quota left -- which is the reference's behaviour too (it
/// only `console.warn`s). Either way no tier exceeds its request and the
/// total is `min(asked, sites)`.
#[test]
fn fixed_counts_hold_on_real_worlds() {
    // Protects: fixed per-tier counts on real worlds: exact when the world
    // has enough sites, a shortfall falling on the last tiers with quota left
    // (the reference only warns), no tier above its request, and a seat flag
    // always present. The five cases and their wanted counts are labelled
    // judgement choices, with the last chosen to exceed what a 256 grid can
    // place; the two closing asserts guard that both branches ran.
    let (mut exact, mut short) = (0, 0);
    for (size, seed, want) in [
        (256usize, 12345, [2usize, 3, 5, 8, 6]),
        (256, 24601, [1, 2, 4, 6, 10]),
        (384, 314159, [3, 5, 8, 12, 20]),
        (384, 7, [0, 4, 6, 0, 10]),
        // More than a 256-cell world has sites for, so the short branch runs.
        (256, 12345, [2, 3, 5, 40, 4000]),
    ] {
        let w = world_placements(size, seed);
        let ps = w.place_counted(want);
        let asked: usize = want.iter().sum();
        let h = hist(&ps);
        println!("{size}/{seed}: asked {want:?} ({asked}) got {h:?} ({})", ps.len());
        assert_eq!(h.iter().sum::<usize>(), ps.len());
        assert_eq!(ps.len(), asked.min(ps.len()), "{size}/{seed}: more places than asked");
        for t in 0..5 {
            assert!(h[t] <= want[t], "{size}/{seed}: tier {t} {h:?} over {want:?}");
        }
        if ps.len() == asked {
            assert_eq!(h, want, "{size}/{seed}: enough sites but counts differ");
            exact += 1;
        } else {
            // Short: every tier before the first unmet one is full.
            let first_short = (0..5).find(|&t| h[t] < want[t]).unwrap();
            assert!((0..first_short).all(|t| h[t] == want[t]));
            short += 1;
        }
        // The seat flag is placement's, not the quota's.
        assert!(ps.iter().any(|p| p.capital), "{size}/{seed}: no territory seat");
    }
    assert!(exact >= 3, "only {exact} of 5 fixtures had enough sites -- the exact branch is barely exercised");
    assert!(short >= 1, "no fixture ran short -- the shortfall branch is untested");
}

/// Protects: the re-tiering loop would undo the counts: one pass keeps them.
#[test]
fn one_pass_keeps_the_counts_and_three_would_not() {
    // Protects: the interaction of counts with the re-tiering loop: one pass
    // keeps the user's counts and the default three passes break them. Red on
    // the last assert means the fixture no longer shows the loop undoing
    // counts, so the rule is untested on it.
    let w = world_placements(256, 12345);
    let want = [2usize, 3, 5, 8, 6];
    let ps = w.place_counted(want);
    assert_eq!(hist(&ps), want);
    let mut one = ps.clone();
    w.iterate(&mut one, 1);
    assert_eq!(hist(&one), want);
    let mut three = ps.clone();
    w.iterate(&mut three, civ::CIV_AUTO_WORLD_PASSES);
    assert_ne!(hist(&three), want, "fixture: the loop moved no tier, so the one-pass rule is untested here");
}
