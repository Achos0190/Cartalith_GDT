//! **The civilisation reads the world's rock column** (R1.5 C-8, RX-04; Ruling LC item 7, Q-3): that `compute_civilisation`
//! asks for it, that a kept or stored civilisation keeps the rock it was placed on, and that nothing in the app reads soil or
//! resources past [`CivData::lithology`]. The reading itself is tested where it lives (`cartalith_civ::column_lithology`).

use super::*;

/// Grid width of the test world: about a second to generate in a debug build. A labelled choice.
const GW: usize = 192;

/// The app's own parameters for a small world, with C-8's switch as `on`.
fn params(on: bool) -> cartalith_engine::WorldParams {
    let mut p = with_call_args(params::defaults(), 12345, 800.0, GW, reference_grid_h(GW, false));
    p.use_gpu = false;
    p.civ.rock_column = on;
    p
}

/// `compute_civilisation` as `absorb` (`keep` none) and Recompute civilisation (`keep` some) call it.
fn civ(ws: &cartalith_engine::WorldState, p: &cartalith_engine::WorldParams, keep: Option<KeptCiv>) -> CivData {
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, p);
    compute_civilisation(ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], keep, (&o, &w), None, p.lake_balance, p.lake_inflow_fill)
}

/// `civ` as the keep path takes it.
fn kept(civ: &CivData) -> KeptCiv {
    KeptCiv {
        rock_column: civ.rock_column,
        seed_villages: false,
        settlements: civ.settlements.clone(),
        next_tid: civ.next_tid,
        village_tids: civ.village_tids.clone(),
        way_tids: cartalith_civ::timeline::civ_way_tid_index(&civ.ways, &civ.settlements),
    }
}

/// What the rock decides at each town, as text: its suitability terms and its trade.
fn towns(c: &CivData) -> Vec<String> {
    c.settlements.iter().zip(&c.explanations).zip(&c.trade_balances).map(|((s, e), t)| format!("{:?} {:?} {t:?}", s.placement, e.suit)).collect()
}

/// Protects: the wiring. With the switch on a new civilisation is another one, and its towns' trade is what the resources of
/// the rock on the **finished** land give (worked out again here from `column_lithology(.., &ws.field, ..)`); with it off, what
/// `build_lithology`'s label gives. MUTATIONS: `false` for `rock_column` in `compute_civilisation`; `opts.rock_column` left out.
#[test]
fn a_new_civilisation_is_placed_on_the_rock_that_lies_open() {
    let (off, on) = (params(false), params(true));
    let ws = cartalith_engine::generate_terrain(&off);
    let column = ws.geology.column().expect("the app's worlds have a rock column");
    let (a, b) = (civ(&ws, &off, None), civ(&ws, &on, None));
    assert!(!a.rock_column && b.rock_column);
    assert!(a.settlements.len() > 5 && b.settlements.len() > 5, "premise: {} and {} places", a.settlements.len(), b.settlements.len());

    let label = cartalith_civ::build_lithology(&ws.field, &ws.age_field, &ws.volcanic_field, &ws.crust_field, &ws.resistance_field, &ws.rainfall, ws.sea_level);
    let open = cartalith_civ::column_lithology(column, &ws.field, ws.sea_level, on.peak_m);
    assert_ne!(label, open, "premise: the label and the column differ on this world");
    // Each town's trade, by the calls `compute_civilisation` makes after it has placed them.
    let trade = |c: &CivData, lith: &[u8]| -> Vec<String> {
        let biome = cartalith_civ::build_biome_raster(&c.water_bodies, &ws.temperature, &ws.rainfall);
        let res = cartalith_civ::build_resource_potentials(
            lith, Some(&ws.boundary_type), Some(&ws.shear_field), Some(&ws.flow_discharge), Some(&biome), &ws.field, &ws.rainfall, &ws.age_field,
            GW, off.gh, ws.sea_level, Some(&ws.volcanic_field), true, false, false,
        );
        let mean = cartalith_civ::civ_world_mean_resources(&res, &ws.field, ws.sea_level);
        c.settlements.iter().map(|s| {
            let r = cartalith_civ::civ_catchment_radius_cells(cartalith_civ::civ_catchment_km2(s.placement.kind), off.map_width_km, GW);
            let here = cartalith_civ::civ_place_resource_context(&res, &ws.field, GW, off.gh, ws.sea_level, s.placement.x as i64, s.placement.y as i64, r, false);
            format!("{:?}", cartalith_civ::civ_resource_trade_balance(&here, &mean))
        }).collect()
    };
    let said = |c: &CivData| c.trade_balances.iter().map(|t| format!("{t:?}")).collect::<Vec<_>>();
    assert_eq!(said(&a), trade(&a, &label));
    assert_eq!(said(&b), trade(&b, &open));
    assert_ne!(said(&b), trade(&b, &label), "premise: the rock decides some town's trade");
    // Later readings follow the civilisation, not the switch.
    assert_eq!((a.lithology(&ws, ws.sea_level, on.peak_m), b.lithology(&ws, ws.sea_level, on.peak_m)), (label, open));
}

/// Protects: Ruling LC item 7, Q-3, in all four cases. A civilisation placed before the switch keeps its rock through Recompute
/// civilisation, to the last term of every town, although the switch is on; one placed on the column stays on it with the switch
/// on, and with it off (a switch-on that was taken back). MUTATIONS: `keep` left out of `rock_column` in `compute_civilisation`;
/// `opts.rock_column &&` put before a kept layer's own.
#[test]
fn a_kept_civilisation_keeps_the_rock_it_was_placed_on() {
    let (off, on) = (params(false), params(true));
    let ws = cartalith_engine::generate_terrain(&off);
    let old = civ(&ws, &off, None);
    let (was, now) = (civ(&ws, &off, Some(kept(&old))), civ(&ws, &on, Some(kept(&old))));
    assert!(!now.rock_column);
    assert_eq!(towns(&was), towns(&now), "an older civilisation was read on the new rock");
    let new = civ(&ws, &on, None);
    let (with, without) = (civ(&ws, &on, Some(kept(&new))), civ(&ws, &off, Some(kept(&new))));
    assert!(with.rock_column, "a recompute put a new civilisation back on the label");
    assert!(without.rock_column, "with the switch off, a recompute put a civilisation on the column back on the label");
    assert_eq!(towns(&with), towns(&without), "the live switch reached a kept civilisation");
}

/// Protects: a world without a rock column (a heightmap, an older project's world) keeps the label whatever the switch says, and
/// says so. MUTATION: `ws.geology.column().is_some()` left out of `rock_column`.
#[test]
fn a_world_without_a_column_keeps_the_label() {
    let (off, on) = (params(false), params(true));
    let mut ws = cartalith_engine::generate_terrain(&off);
    ws.geology = cartalith_engine::Geology::Absent(cartalith_engine::GeologyAbsent::Imported);
    let (a, b) = (civ(&ws, &off, None), civ(&ws, &on, None));
    assert!(!b.rock_column);
    assert_eq!(towns(&a), towns(&b));
}

/// Protects: the record in the project file. It comes back as written, and a civilisation on the label writes no member, so
/// projects saved before the switch-on do not change. MUTATIONS: `rock_column: false` in `civ_documents` or `civ_from_project`.
#[test]
fn the_rock_a_civilisation_was_placed_on_is_saved() {
    let p = params(false);
    let ws = cartalith_engine::generate_terrain(&p);
    let mut c = civ(&ws, &p, None);
    for on in [false, true] {
        c.rock_column = on;
        assert_eq!(project_bridge::round_trip_for_tests(&c, p.gw, p.gh).rock_column, on);
        assert_eq!(project_bridge::settlements_json_for_tests(&c).contains("rock_column"), on);
    }
}

/// Protects: one rock per civilisation. Every reading of soil, stone and ore goes through [`CivData::lithology`] or
/// `sample_bridge::civ_lithology`. The three functions behind them are called by name only where it is meant: the older label by
/// the drawn map and its exports, fjords, and the fallback itself; the chooser (`civ_lithology`, handed `false` it is the label)
/// and the column by those two and the pass. A new line here needs its reason. Reads the sources, so it sees the bridges
/// whose functions need a running Godot, and `cartalith-civ`'s `pipeline.rs` and `mil_world.rs`, where `CivData`, the pass and the military reading stand. MUTATIONS: `build_lithology(..)` or `cartalith_civ::civ_lithology(.., false)` for
/// `civ.lithology(..)` in any bridge, or in a method of `CivData`.
#[test]
fn nothing_else_chooses_a_civilisations_rock() {
    // Calls of `build_lithology`, `civ_lithology`, `column_lithology`.
    let want = [
        ("export_digest.rs", [1, 0, 0]),  // a gate's own drawing of the map
        ("export_raster.rs", [1, 1, 0]),  // the drawn map, exported; the data maps, by the civilisation's own flag
        ("export_session.rs", [3, 0, 0]), // the drawn map, and two tests of it
        ("gate_world.rs", [1, 0, 0]),     // the gates' copy of the screen's grid raster (GT-lod)
        ("lib.rs", [2, 0, 0]),            // the drawn map; Carve fjords, which asks how hard the coast is
        ("lod_worker.rs", [1, 0, 0]),     // the drawn map's tiles
        ("pipeline.rs", [0, 2, 0]),       // `CivData::lithology` and the pass, in `cartalith-civ`
        ("rock_column_tests.rs", [1, 1, 1]), // the chooser only as text, in the test below
        ("sample_bridge.rs", [5, 9, 1]),  // the fallback, for the grid and for one cell; the fjord view; two tests. Its own chooser, six views, two tests
    ];
    // This crate, the renderer's, which left it (T3-a) and has no such call, and the files of cartalith-civ that came from this one (T2-c, T2-d).
    let here = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dirs = [here.join("src"), here.join("../cartalith-render/src")];
    assert!(dirs[1].join("render.rs").is_file(), "the renderer is not where this test looks for it");
    let civ = ["pipeline.rs", "pipeline/mil_world.rs"].map(|f| here.join("../cartalith-civ/src").join(f));
    let mut found: Vec<(String, [usize; 3])> = dirs.iter().flat_map(|d| std::fs::read_dir(d).unwrap()).map(|e| e.unwrap().path()).chain(civ).filter(|p| p.extension().is_some_and(|x| x == "rs")).map(|p| {
        let text = std::fs::read_to_string(&p).unwrap();
        let calls = ["build_", "civ_", "column_"].map(|kind| {
            let name = format!("{kind}lithology(");
            text.lines().filter(|l| !l.trim_start().starts_with("//")).map(|l| l.matches(&name).count()).sum()
        });
        (p.file_name().unwrap().to_string_lossy().into_owned(), calls)
    }).filter(|(_, n)| *n != [0; 3]).collect();
    found.sort();
    assert_eq!(found, want.map(|(f, n)| (f.to_string(), n)));
}

/// Protects: the three places where the app itself hands on the rock of the open civilisation, inside functions that need a
/// running Godot: the layer Recompute civilisation keeps, the panel and the map layers, and the exported data maps. Reads the
/// sources. MUTATION: `true`, `false` or the live switch in any of them.
#[test]
fn the_app_hands_on_the_rock_of_its_open_civilisation() {
    let once = |file: &str, line: &str| {
        let text = std::fs::read_to_string(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src").join(file)).unwrap();
        assert_eq!(text.matches(line).count(), 1, "{file}: {line}");
    };
    once("lib.rs", "rock_column: civ.rock_column,");
    once("lib.rs", "civ_rock_column: self.civ.as_ref().is_some_and(|c| c.rock_column),");
    once("export_raster.rs", "self.forced_lake_mask(), self.civ.as_ref().is_some_and(|c| c.rock_column));");
    once("export_raster.rs", "cartalith_civ::civ_lithology(ws, sea, p.peak_m, rock_column);");
}
