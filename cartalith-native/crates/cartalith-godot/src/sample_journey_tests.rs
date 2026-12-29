//! The two tests that hold the wildlife cache ([`WildlifeCache`]) against the Journey Planner's own world
//! (`journey_bridge::JourneyWorld`), which stands in this crate until T5-d (`REFACTOR_PLAN.md`); the sampling module cannot name it.

use crate::sample_bridge::{FieldRefs, WildlifeCache};

/// The sampling tests' own fixture world.
#[path = "../../cartalith-render/src/sample/tests/world.rs"]
mod world;
use world::{owned, view};

/// Protects: the forage modifier reaching `jp_plan_full`: a richer-than-mean region reduces supplies
/// carried and a poorer one increases them (F12's second condition).
///
/// `PARITY_AUDIT.md` §23 F12's second condition: **a journey over a rich
/// region and one over a poor region must get different forage answers**,
/// end to end through `jp_plan_full`, or the wiring could be inert.
///
/// Both routes are checked against their *own* `|_, _| 1.0` baseline
/// rather than against each other, so the assertion isolates the wildlife
/// modifier from the biome and terrain the two routes also differ in.
/// The directions are asserted too: a region richer than its world's mean
/// must feed the party (less food carried), a poorer one must cost it.
///
/// `foraging: "Active"` is not incidental. `JpPlan::default()`'s own
/// `foraging` is `"None"`, and `jp_foraging` returns before it reads the
/// wildlife modifier at all in that mode -- so a party that is not
/// foraging is correctly unaffected by this whole feature.
#[test]
fn a_rich_region_and_a_poor_region_forage_differently() {
    let o = owned(96, 96);
    let f = view(&o, true);
    let cache = WildlifeCache::build(&f).expect("civ layer present");

    // Two routes, each lying wholly inside one ecoregion of this fixture
    // (asserted below rather than assumed -- the regions are an output of
    // the segmentation, not something this test gets to declare).
    let rich: Vec<(f64, f64)> = (70..=80).map(|x| (f64::from(x), 16.0)).collect();
    let poor: Vec<(f64, f64)> = (39..=49).map(|x| (f64::from(x), 59.0)).collect();
    let m_rich = cache.forage_mod(75.0, 16.0);
    let m_poor = cache.forage_mod(44.0, 59.0);
    assert!(m_rich > 1.0, "the rich route's region does not forage above the world mean: {m_rich}");
    assert!(m_poor < 1.0, "the poor route's region does not forage below the world mean: {m_poor}");
    assert_ne!(m_rich, m_poor);

    let jw = crate::journey_bridge::JourneyWorld::build(
        &o.field, &o.wb, &o.temp, &o.rain, o.gw, o.gh, false, 0.42, &[], &[],
    );
    let world = cartalith_civ::JpWorld {
        gw: o.gw,
        gh: o.gh,
        world: false,
        map_width_km: 1200.0,
        sea_level: 0.42,
        peak_m: 4000.0,
        field: &o.field,
        cart_biome: &jw.cart_biome,
        cart_terrain: &jw.cart_terrain,
        temp: &o.temp,
        rain: &o.rain,
        flow_field: Some(&o.flow),
        flow_thresh: 1e9,
        water_bodies: Some(&o.wb),
        territory: Some(&o.terr),
        places: &jw.places,
        road_cells: &jw.road_cells,
        ocean_field: None,
        wind_field: None,
        river_net: None,
        measure_slope: false, dominant_stage_biome: false, // Ruling CD item 2: no slope data, so these plans keep the reference's (slope-free) land time
        drawn_rivers: None,
        carve_mask: None,
        drawn_net: None,
    };
    let plan = cartalith_civ::JpPlan {
        foraging: "Active".to_string(),
        ..cartalith_civ::JpPlan::default()
    };
    let lay = cartalith_civ::JpLayovers::new();
    let run = |pts: &[(f64, f64)], forage: &dyn Fn(f64, f64) -> f64| {
        cartalith_civ::jp_plan_full(&world, pts, &plan, &lay, forage, None, None)
            .expect("a derivable land route")
    };

    let flat = &|_: f64, _: f64| 1.0;
    let live = &|mx: f64, my: f64| cache.forage_mod(mx, my);

    let (r_flat, r_live) = (run(&rich, flat), run(&rich, live));
    let (p_flat, p_live) = (run(&poor, flat), run(&poor, live));

    // Both routes really did derive one land stage each, with its
    // midpoint in the region this test named. Asserted, not assumed: an
    // earlier draft of this fixture put the "poor" route over water,
    // where `jp_calc_water` never consults foraging at all and the test
    // would have passed its equality checks while proving nothing.
    for (name, j) in [("rich", &r_live), ("poor", &p_live)] {
        assert_eq!(j.stages.len(), 1, "{name} route should derive exactly one stage");
        assert_eq!(j.stages[0].cat, "land", "{name} route must be a land stage to reach jp_foraging");
    }
    assert_eq!(cache.forage_mod(r_live.stages[0].mx, r_live.stages[0].my), m_rich);
    assert_eq!(cache.forage_mod(p_live.stages[0].mx, p_live.stages[0].my), m_poor);

    // `load_ratio` is the observable, not `days` or `food_kg`, and that
    // is a fact about the model rather than a weakness of the test:
    // `forage.reduction` reduces the *mass of food carried* (reference
    // line 18596's `human_food_net`), and that mass reaches speed only
    // through `jp_load_penalty`, whose five bands are flat. On this
    // fixture both parties stay inside "Well loaded", so the supply
    // saving is real and the speed is rightly unchanged. Asserting
    // `days` here would be asserting a band edge.
    let ratio = |j: &cartalith_civ::JpJourneyPlan| match &j.results[0].calc {
        Ok(cartalith_civ::JpLegCalc::Land(l)) => l.load_ratio,
        _ => panic!("expected a land leg"),
    };
    assert!(
        ratio(&r_live) < ratio(&r_flat),
        "a region richer than the world mean must reduce supplies carried: {} vs flat {}",
        ratio(&r_live),
        ratio(&r_flat)
    );
    assert!(
        ratio(&p_live) > ratio(&p_flat),
        "a region poorer than the world mean must increase supplies carried: {} vs flat {}",
        ratio(&p_live),
        ratio(&p_flat)
    );
    // And the two moved by different amounts, not by one shared constant.
    assert_ne!(
        ratio(&r_live) - ratio(&r_flat),
        ratio(&p_live) - ratio(&p_flat),
        "both routes moved by the same delta, which is not a per-region signal"
    );
}

/// Protects: nothing: an `#[ignore]`d manual timing probe for `JourneyWorld::build` plus `jp_plan_full`
/// that asserts no behaviour and only prints timings.
#[test]
#[ignore = "timing probe, not an assertion"]
fn timing_probe_jp_compute_core() {
    for &n in &[1024usize, 2048] {
        let o = owned(n, n);
        let t = std::time::Instant::now();
        let jw = crate::journey_bridge::JourneyWorld::build(
            &o.field, &o.wb, &o.temp, &o.rain, o.gw, o.gh, false, 0.42, &[], &[],
        );
        let build_ms = t.elapsed().as_secs_f64() * 1000.0;
        let world = cartalith_civ::JpWorld {
            gw: o.gw, gh: o.gh, world: false, map_width_km: 1200.0, sea_level: 0.42,
            peak_m: 4000.0, field: &o.field, cart_biome: &jw.cart_biome,
            cart_terrain: &jw.cart_terrain, temp: &o.temp, rain: &o.rain,
            flow_field: Some(&o.flow), flow_thresh: 300.0, water_bodies: Some(&o.wb),
            territory: Some(&o.terr), places: &jw.places, road_cells: &jw.road_cells,
            ocean_field: None, wind_field: None, river_net: None, measure_slope: false, dominant_stage_biome: false,
            drawn_rivers: None,
            carve_mask: None,
            drawn_net: None,
        };
        let pts: Vec<(f64, f64)> = (0..40).map(|i| {
            let f = i as f64 / 39.0;
            (n as f64 * (0.55 + 0.4 * f), n as f64 * (0.55 + 0.4 * f))
        }).collect();
        let plan = cartalith_civ::JpPlan::default();
        let lay = cartalith_civ::JpLayovers::new();
        let t2 = std::time::Instant::now();
        let j = cartalith_civ::jp_plan_full(&world, &pts, &plan, &lay, &|_, _| 1.0, None, None);
        let plan_ms = t2.elapsed().as_secs_f64() * 1000.0;
        println!("jp_compute core {n}x{n}: JourneyWorld::build {build_ms:.1} ms + jp_plan_full {plan_ms:.2} ms ({} stages)",
            j.as_ref().map_or(0, |x| x.stages.len()));
    }
}
