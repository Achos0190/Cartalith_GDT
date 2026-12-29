use super::*;
use cartalith_jsmath::js_fixed;

/// Protects: A claim grid that is not `gw x gh` (a reopened project whose archive
/// carried none holds an empty one) is the reference's "no territory"
/// branch, not an index: this panicked before, for any route of two
/// points. A whole grid still answers from its cell.
#[test]
fn jp_claimed_at_takes_a_partial_grid_as_no_territory() {
    // Protects: a claim grid that is empty or not `gw x gh` reads as "no territory"
    //   instead of panicking on an out-of-range index, while a whole grid still
    //   answers from its cell.
    assert!(!jp_claimed_at(Some(&[]), 2, 2, 1.0, 1.0));
    assert!(!jp_claimed_at(None, 2, 2, 1.0, 1.0));
    assert!(jp_claimed_at(Some(&[0, 0, 0, 4]), 2, 2, 1.0, 1.0));
    assert!(!jp_claimed_at(Some(&[4, 4, 4, 0]), 2, 2, 1.0, 1.0));
}

/// Protects: the live claim grid's convention is `0` = unclaimed (`assign_territory`,
/// paint, the reference's own `Uint8Array`). A `0` cell is not claimed;
/// every faction id, including the first, is. Before 2026-09-26 the test
/// was `>= 0`, which read an all-unclaimed grid as all claimed.
#[test]
fn jp_claimed_at_reads_zero_as_unclaimed() {
    // Protects: the claim grid's `0` = unclaimed convention: only a non-zero cell
    //   counts as claimed (the old `>= 0` test read an all-unclaimed grid as all
    //   claimed).
    assert!(!jp_claimed_at(Some(&[0; 4]), 2, 2, 0.0, 0.0));
    assert!(jp_claimed_at(Some(&[1, 0, 0, 0]), 2, 2, 0.0, 0.0));
    assert!(!jp_claimed_at(Some(&[1, 0, 0, 0]), 2, 2, 1.0, 0.0));
}

/// Builds the key-to-mean map `civ_resource_trade_balance` takes, from `(key, value)` pairs.
fn tb_map(pairs: &[(&'static str, f64)]) -> std::collections::HashMap<&'static str, f64> {
    pairs.iter().cloned().collect()
}

// Reference formula (line 24175-24186), hand-traced per branch:
//   if world <= 0.002: export only if mine > 0.05, never an import
//   else: ratio = mine/world; export if ratio>1.35 && mine>0.02;
//         import if ratio<0.65 && key is in CONSUMED_RESOURCES

/// Protects: an empty mean map or an empty world-mean map yields no exports and
/// no imports, whichever side is empty.
#[test]
fn trade_balance_empty_inputs_return_empty() {
    let empty = tb_map(&[]);
    let out = civ_resource_trade_balance(&empty, &tb_map(&[("iron", 0.5)]));
    assert!(out.exports.is_empty() && out.imports.is_empty());
    let out2 = civ_resource_trade_balance(&tb_map(&[("iron", 0.5)]), &empty);
    assert!(out2.exports.is_empty() && out2.imports.is_empty());
}

/// Protects: the trade verdict of one resource, a row per branch. Every row states both
/// lists in full, so a key that must not trade is checked too.
#[test]
fn trade_balance_exports_a_surplus_and_imports_a_consumed_shortage() {
    // (what the row protects, own means, world means, exports, imports)
    type Pairs = &'static [(&'static str, f64)];
    type Row = (&'static str, Pairs, Pairs, &'static [&'static str], &'static [&'static str]);
    let rows: [Row; 6] = [
        // World 0.001 is at or below 0.002, so only the absolute floor of 0.05 counts, never the ratio.
        (
            "absent worldwide",
            &[("gems", 0.06), ("obsidian", 0.03)],
            &[("gems", 0.001), ("obsidian", 0.001)],
            &["gems"],
            &[],
        ),
        // Ratio 1.5 clears 1.35, but 0.015 is not above the floor of 0.02.
        ("ratio without the floor", &[("gold", 0.015)], &[("gold", 0.01)], &[], &[]),
        // Ratio 2.0 and 0.20 above the floor.
        ("a plain surplus", &[("copper", 0.20)], &[("copper", 0.10)], &["copper"], &[]),
        // Ratio 0.3 is below 0.65 for both; iron is a consumed resource, gems is not.
        (
            "only a consumed key is imported",
            &[("iron", 0.03), ("gems", 0.03)],
            &[("iron", 0.10), ("gems", 0.10)],
            &[],
            &["iron"],
        ),
        // Ratio 0: a consumed key the faction has none of is imported.
        ("none of its own", &[("salt", 0.0)], &[("salt", 0.10)], &[], &["salt"]),
        // The reference's `mean[k]||0`: a key missing from the own means reads as 0.
        ("missing from its own means", &[("gems", 0.10)], &[("gems", 0.10), ("salt", 0.10)], &[], &["salt"]),
    ];
    for (what, mean, world, exports, imports) in rows {
        let out = civ_resource_trade_balance(&tb_map(mean), &tb_map(world));
        assert_eq!(out.exports, exports, "{what}: exports");
        assert_eq!(out.imports, imports, "{what}: imports");
    }
}

/// Protects: `CIV_RESOURCE_KEYS` has the 15 reference keys, first `copper` and
/// last `alum`, since the balance walks them in that order.
#[test]
fn trade_balance_iterates_all_fifteen_keys_in_reference_order() {
    assert_eq!(CIV_RESOURCE_KEYS.len(), 15);
    assert_eq!(CIV_RESOURCE_KEYS[0], "copper");
    assert_eq!(CIV_RESOURCE_KEYS[14], "alum");
}

/// Protects: the reference's own instruction, made enforceable: *"block 2's
/// CIV_RESOURCE_KEYS is the same vocabulary, but this function must stay
/// pure/block-1-only, so it carries its own copy. **Keep the two in
/// step.**"* (reference lines 6292-6293).
///
/// A duplicate kept in step by a sentence drifts; a duplicate kept in step
/// by an assertion cannot. Deliberately not collapsed into
/// `pub const CIV_RESOURCE_KEYS: [&str; 15] = RESOURCE_KEYS;` -- the
/// reference carries two arrays precisely so `build_resource_potentials`
/// stays block-1-pure, and aliasing them here would erase the boundary the
/// duplication exists to draw.
#[test]
fn civ_resource_keys_track_resource_keys() {
    // Protects: the reference's instruction to keep its two resource-key arrays in
    //   step, enforced: `RESOURCE_KEYS` and `CIV_RESOURCE_KEYS` must be equal.
    assert_eq!(
        RESOURCE_KEYS, CIV_RESOURCE_KEYS,
        "block 1's RESOURCE_KEYS and block 2's CIV_RESOURCE_KEYS are one \
         vocabulary held twice (reference line 6292-6293). Whichever one \
         you appended to, append to the other."
    );
}

/// A `ResourcePotentials` of `n` cells with every one of the 15 resource rasters filled with `fill`.
fn test_resources(n: usize, fill: f32) -> ResourcePotentials {
    let v = || vec![fill; n];
    ResourcePotentials {
        copper: v(),
        tin: v(),
        iron: v(),
        gold: v(),
        salt: v(),
        timber: v(),
        lead: v(),
        silver: v(),
        clay: v(),
        buildstone: v(),
        flint: v(),
        obsidian: v(),
        gems: v(),
        sulfur: v(),
        alum: v(),
    }
}

/// Protects: `resource_field_all` returns the raster for each of the 15 keys, so
/// no key is missing from its match.
#[test]
fn resource_field_all_reaches_all_fifteen_keys() {
    let res = test_resources(1, 0.5);
    for &k in CIV_RESOURCE_KEYS.iter() {
        assert_eq!(resource_field_all(&res, k), &[0.5f32]);
    }
}

/// Protects: the world mean averages land cells only: an ocean cell's value is
/// excluded, leaving the one land cell's 0.8.
#[test]
fn world_mean_resources_averages_land_cells_only() {
    // 2x1 grid: one ocean cell (should be excluded), one land cell at 0.8.
    let mut res = test_resources(2, 0.0);
    res.copper[1] = 0.8;
    let field = [0.1f32, 0.9f32]; // cell 0 ocean, cell 1 land at sea=0.5
    let mean = civ_world_mean_resources(&res, &field, 0.5);
    assert_eq!(mean.len(), 15);
    // f32 0.8 -> f64 carries a representation artifact (~1.2e-8), not a
    // logic error -- tolerance matched to that, not tightened to 1e-9.
    assert!((mean["copper"] - 0.8).abs() < 1e-6);
}

/// Protects: an all-ocean world gives a mean of 0.0, not a NaN from dividing by
/// zero land cells.
#[test]
fn world_mean_resources_all_ocean_returns_zero_not_nan() {
    let res = test_resources(1, 0.7);
    let field = [0.0f32];
    let mean = civ_world_mean_resources(&res, &field, 0.5);
    assert_eq!(mean["copper"], 0.0);
}

/// Protects: the identity cultures (`common`, `imperial`) and an unknown key have no
/// favoured terrain, so the fit is `None`, never an invented verdict.
#[test]
fn culture_terrain_fit_gives_no_verdict_without_a_terrain_key() {
    let none = tb_map(&[]);
    for key in ["common", "imperial", "nonexistent"] {
        assert_eq!(civ_culture_terrain_fit(key, &none, &none), None, "{key}");
    }
}

/// Protects: the verdict follows the faction's terrain share over the world mean
/// (`match` from 1.15, `mismatch` to 0.85, `typical` between), and each culture reports
/// its own terrain key. With no world mean the reference's own branch gives ratio 2 (and
/// so a fabricated `match`) for any presence and ratio 1 for none; the port keeps both.
#[test]
fn culture_terrain_fit_judges_the_share_against_the_world_mean() {
    // (culture, its terrain, own share, world mean, ratio, verdict); `None` = the key is absent.
    let rows = [
        ("highland", "hills", Some(0.6), Some(0.3), 2.0, "match"),
        ("desert", "arid", Some(0.05), Some(0.3), 1.0 / 6.0, "mismatch"),
        ("riverlands", "river", Some(0.3), Some(0.3), 1.0, "typical"),
        ("sylvan", "forest", Some(0.1), None, 2.0, "match"),
        ("maritime", "coast", None, None, 1.0, "typical"),
    ];
    for (culture, terrain, own, mean, ratio, verdict) in rows {
        let map = |v: Option<f64>| v.map(|v| (terrain, v)).into_iter().collect();
        let fit = civ_culture_terrain_fit(culture, &map(own), &map(mean)).unwrap();
        assert_eq!(fit.key, terrain, "{culture}");
        assert!((fit.ratio - ratio).abs() < 1e-9, "{culture}: ratio {}", fit.ratio);
        assert_eq!(fit.verdict, verdict, "{culture}");
    }
}

/// Protects: the catchment areas by settlement kind (6, 25, 150, 800 and 1400
/// km2) match the reference table, and there is no metropolis row.
#[test]
fn catchment_km2_matches_reference_table_no_metropolis() {
    assert_eq!(civ_catchment_km2(SettlementKind::Hamlet), 6.0);
    assert_eq!(civ_catchment_km2(SettlementKind::Village), 25.0);
    assert_eq!(civ_catchment_km2(SettlementKind::Town), 150.0);
    assert_eq!(civ_catchment_km2(SettlementKind::City), 800.0);
    assert_eq!(civ_catchment_km2(SettlementKind::Capital), 1400.0);
}

/// Protects: the catchment radius is `sqrt(km2 / pi)` in cells, rounded, and never below 1.
#[test]
fn catchment_radius_cells_rounds_and_is_at_least_one() {
    // A capital's 1400 km2 on 800 km over 512 cells (1.5625 km a cell): 21.1 km = 13.5 cells -> 14.
    assert_eq!(civ_catchment_radius_cells(1400.0, 800.0, 512), 14);
    // A hamlet's 6 km2 on 400 km cells: 0.0035 cells rounds to 0 and is floored to 1.
    assert_eq!(civ_catchment_radius_cells(6.0, 800.0, 2), 1);
}

/// Protects: the resource context averages only cells inside the settlement's
/// disc: a 0.0 outside the radius-1 disc does not lower the mean.
#[test]
fn place_resource_context_scans_disc_around_settlement() {
    // 5x5 grid, all land (sea=0.0), settlement at center (2,2).
    // copper=1.0 everywhere except one far corner cell outside radius=1's disc.
    let n = 25;
    let mut res = test_resources(n, 1.0);
    res.copper[0] = 0.0; // corner (0,0), outside radius-1 disc around (2,2)
    let field = vec![1.0f32; n];
    let mean = civ_place_resource_context(&res, &field, 5, 5, 0.0, 2, 2, 1, false);
    // radius-1 disc around (2,2) never reaches (0,0), so mean should stay 1.0.
    assert!((mean["copper"] - 1.0).abs() < 1e-9);
}

/// Protects: on a wrapped world the disc reaches across the x edge, so a 0.0 at
/// the far column lowers the mean.
#[test]
fn place_resource_context_world_wrap_reaches_across_edge() {
    // 3x1 grid, wrap on. Settlement at x=0, radius=1 should also reach x=2 by wrapping.
    let mut res = test_resources(3, 1.0);
    res.copper[2] = 0.0; // wrap-adjacent to x=0
    let field = [1.0f32, 1.0f32, 1.0f32];
    let mean = civ_place_resource_context(&res, &field, 3, 1, 0.0, 0, 0, 1, true);
    // cells within radius 1 of x=0, wrapped: x=2, x=0, x=1 -> mean includes the 0.0 at x=2.
    assert!(mean["copper"] < 1.0);
}

/// Protects: ocean cells inside the disc are excluded from the mean, and a disc
/// cell outside the grid is ignored on a bounded map.
#[test]
fn place_resource_context_excludes_ocean_cells() {
    let mut res = test_resources(3, 1.0);
    res.copper[1] = 0.0;
    let field = [1.0f32, 0.1f32, 1.0f32]; // middle cell is ocean at sea=0.5
    let mean = civ_place_resource_context(&res, &field, 3, 1, 0.5, 0, 0, 1, false);
    // only x=0 (land, copper=1.0) counted; x=1 is ocean (excluded), x=-1 out of bounds.
    assert!((mean["copper"] - 1.0).abs() < 1e-9);
}

/// Protects: C-8's reading of the column. Every one of the eleven rocks at the surface gives its class (literals: owner Ruling
/// BJ's projection), loose sediment over 5 m thick hides the rock, 4 m does not, and a cap cut through shows the bed below.
/// One unit is 1 000 m here (sea 0, peak 1 000 m). MUTATION: `rock_top[i]` for `exposed(..)`, or `r_expose` 0.
#[test]
fn column_lithology_is_the_class_of_the_rock_that_lies_open() {
    use cartalith_terrain::geology::{Construction, Rock, NO_LAYER, ROCK_COUNT};
    let one = ROCK_COUNT; // the cells after the eleven bare rocks
    let n = one + 4;
    let (gneiss, limestone, shale) = (Rock::Gneiss as u8, Rock::Limestone as u8, Rock::Shale as u8);
    let mut col = GeologyColumn {
        rock_top: (0..n as u8).collect(),
        rock_sub: vec![NO_LAYER; n],
        contact: vec![f32::NAN; n],
        regolith: vec![0.0; n],
        volcanic_setting: vec![0; n],
        construction: Construction::Off,
        painted: None,
    };
    (col.rock_top[one], col.regolith[one]) = (limestone, 0.006); // 6 m of sediment on limestone
    (col.rock_top[one + 1], col.regolith[one + 1]) = (limestone, 0.004); // 4 m
    for i in [one + 2, one + 3] {
        (col.rock_top[i], col.rock_sub[i], col.contact[i]) = (gneiss, shale, 0.5);
    }
    let mut field = vec![0.6f32; n];
    field[one + 3] = 0.4; // cut below the boundary
    let got = column_lithology(&col, &field, 0.0, 1000.0);
    // granite, gneiss, schist, plateau basalt, oceanic basalt, andesite, tuff, limestone, sandstone, shale, loose sediment
    assert_eq!(got[..one], [0, 6, 6, 1, 1, 2, 2, 3, 4, 5, 5]);
    assert_eq!(got[one..], [5, 3, 6, 5], "thick sediment, thin sediment, uncut cap, cut cap");
}

/// Protects: the order of the rock tests. Oceanic crust is basalt (1) before anything
/// else, and volcanism above 0.35 (2) is checked before hard basement.
#[test]
fn build_lithology_tests_crust_then_volcanism_then_basement() {
    // (field, age, volcanism, crust, resistance, rock)
    for (field, age, volc, crust, resist, rock) in [
        (0.2f32, 0.5f32, 0.0f32, -1.0f32, 0.1f32, 1),
        // Volcanic and hard basement at once: volcanic wins, as in the reference's order.
        (0.6, 0.9, 0.9, 1.0, 0.9, 2),
    ] {
        let out = build_lithology(&[field], &[age], &[volc], &[crust], &[resist], &[0.5], 0.4);
        assert_eq!(out, [rock], "volcanism {volc}, crust {crust}, resistance {resist}");
    }
}

/// Protects: a low-lying cell splits by rainfall into the three sedimentary
/// classes: wet 3, arid 4, between 5.
#[test]
fn build_lithology_sedimentary_lowland_by_moisture() {
    let field = [0.45f32]; // r = (0.45-0.4)/0.6 = 0.0833 < 0.30
    let crust = [1.0f32];
    let resist = [0.1f32];
    let volc = [0.0f32];
    let age = [0.1f32];
    let wet = build_lithology(&field, &age, &volc, &crust, &resist, &[0.9f32], 0.4);
    let arid = build_lithology(&field, &age, &volc, &crust, &resist, &[0.1f32], 0.4);
    let mid = build_lithology(&field, &age, &volc, &crust, &resist, &[0.4f32], 0.4);
    assert_eq!(wet[0], 3);
    assert_eq!(arid[0], 4);
    assert_eq!(mid[0], 5);
}

/// Protects: soil fertility stays within `[0, 1]` even when the rain and age
/// inputs are above 1.
#[test]
fn build_soil_fertility_clamps_to_unit_range() {
    let lith = [0u8];
    let temp = [18.0f32]; // at t_opt, tF ~= 1
    let rain = [1.5f32]; // above 1, must clamp
    let slope = [0.0f32];
    let age = [2.0f32]; // above 1, must clamp
    let out = build_soil_fertility(&lith, &temp, &rain, &slope, &age);
    assert!(out[0] >= 0.0 && out[0] <= 1.0);
}

/// Protects: the chamfer distance is 0 at the seed, 1 for an orthogonal neighbour
/// and the square root of 2 for a diagonal one.
#[test]
fn chamfer_dist_zero_at_seed_grows_outward() {
    // 3x3 grid, seed at the center.
    let src = [0u8, 0, 0, 0, 1, 0, 0, 0, 0];
    let d = chamfer_dist(&src, 3, 3, false);
    assert_eq!(d[4], 0.0);
    assert!((d[1] - 1.0).abs() < 1e-6); // directly above the seed
    assert!((d[0] - std::f64::consts::SQRT_2 as f32).abs() < 1e-5); // diagonal
}

/// Protects: RX-07, that each civ distance field runs across the seam of a whole-world map when asked and stops at
/// the edge otherwise. One source cell in column 0 of a 200-wide row: the last column is 1 cell from it with
/// `wrap`, 199 without. Water access falls off as `exp(-d / lam)` with `lam = 200 / 64 = 3.125`.
/// MUTATION: `chamfer_dist(&src, gw, gh, false)` in any of the three turns this red.
#[test]
fn civ_distances_cross_the_seam_only_with_wrap() {
    let mut field = vec![0.9f32; 200];
    field[0] = 0.1;
    let mut bt = vec![0u8; 200];
    bt[0] = 2; // subductionOC, a copper source
    let last = |wrap| {
        let water = build_water_access(&[0.0; 200], &field, 200, 1, 0.4, 1e9, wrap)[199];
        (resource_copper_dist(Some(&bt), 200, 1, wrap)[199], civ_ocean_dist_field(None, &field, 200, 1, 0.4, wrap)[199], water)
    };
    let (on, off) = (last(true), last(false));
    assert_eq!((on.0, on.1), (1.0, 1.0));
    assert_eq!((off.0, off.1), (199.0, 199.0));
    assert!((on.2 - 0.726_149).abs() < 1e-5, "exp(-1/3.125) = 0.726149, got {}", on.2);
    assert!(off.2 < 1e-20);
}

/// Protects: water access is 1.0 for a cell below sea level, whatever the flow.
#[test]
fn build_water_access_is_one_underwater() {
    let flow = [0.0f32; 4];
    let field = [0.1f32, 0.9, 0.9, 0.9];
    let out = build_water_access(&flow, &field, 2, 2, 0.4, 1e9, false);
    assert_eq!(out[0], 1.0);
}

/// Protects: `JsMinHeap` pops in ascending priority order (the order between equal
/// priorities is left open), which the water-body flood relies on.
#[test]
fn min_heap_pops_in_ascending_priority_order() {
    let mut h = JsMinHeap::with_capacity(8);
    for (pr, va) in [(5.0f32, 0usize), (1.0, 1), (3.0, 2), (1.0, 3), (2.0, 4)] {
        h.push(pr, va);
    }
    let mut popped = Vec::new();
    while h.size() > 0 {
        popped.push(h.pop());
    }
    // Two entries share priority 1.0 (values 1 and 3) -- the exact
    // pop order between them is the tie-break this heap's sift shape
    // decides; assert the priorities came out ascending, which is the
    // property every downstream use actually relies on.
    assert_eq!(popped.len(), 5);
    assert!(popped[0] == 1 || popped[0] == 3);
    assert!(popped[1] == 1 || popped[1] == 3);
    assert_eq!(popped[2], 4); // priority 2.0
    assert_eq!(popped[3], 2); // priority 3.0
    assert_eq!(popped[4], 0); // priority 5.0
}

// ---- Ruling Q re-baseline (2026-09-21): build_water_bodies moved from
// a size-primary ocean/lake rule to a topology-primary one
// (HYDROLOGY_CLASSIFICATION_RESEARCH.md). Renamed/re-derived tests
// below; each states old value -> new value and why, per
// cartalith-porting-discipline's golden-re-baseline disclosure rule.

/// A 5 x 5 pooled basin with one height replaced by `bad`, for H-02's two tests.
fn damaged_basin(bad: f32) -> Vec<f32> {
    let mut field = vec![0.5f32; 25];
    field[12] = 0.1;
    field[7] = bad;
    field
}

/// Protects: H-02's precondition: a debug build refuses a height that is
/// not a finite number, NaN and infinity alike, at entry. The heap merge
/// (refactor step H1) is only identity under it.
#[cfg(debug_assertions)]
#[test]
fn build_water_bodies_asserts_finite_heights_in_debug() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let field = damaged_basin(bad);
        let got = std::panic::catch_unwind(|| build_water_bodies(&field, 5, 5, 0.05, false, None));
        assert!(got.is_err(), "{bad} was accepted");
    }
    let sound = build_water_bodies(&damaged_basin(0.5), 5, 5, 0.05, false, None);
    assert_eq!(sound.classification[12], 2, "a sound field passes, and the basin pools");
}

/// Protects: H-02's defined release behaviour: a damaged field ends
/// without a panic and a NaN cell is land, so an app built for release
/// opens a damaged save as it did before the assert.
#[cfg(not(debug_assertions))]
#[test]
fn build_water_bodies_reads_a_nan_height_as_land_in_release() {
    for bad in [f32::NAN, f32::INFINITY, f32::NEG_INFINITY] {
        let wb = build_water_bodies(&damaged_basin(bad), 5, 5, 0.05, false, None);
        assert_eq!(wb.classification.len(), 25);
        if bad.is_nan() {
            assert_eq!(wb.classification[7], 0);
        }
    }
}

/// Protects: Ruling Q: on a bounded map every below-sea component that touches the
/// boundary is ocean (1), whatever its size, and land stays 0. The 3-cell body alone
/// reads the same under the old size rule; the 1-cell body beside it was a lake (2)
/// before the ruling and is what separates the two rules.
#[test]
fn build_water_bodies_every_component_on_the_boundary_is_ocean() {
    for (field, want) in [
        // Touches x = 0 only.
        (&[0.1f32, 0.1, 0.1, 0.9][..], &[1u8, 1, 1, 0][..]),
        // A second body, one cell, on the far edge.
        (&[0.1, 0.1, 0.1, 0.9, 0.1], &[1, 1, 1, 0, 1]),
    ] {
        let wb = build_water_bodies(field, field.len(), 1, 0.4, false, None);
        assert_eq!(wb.classification, want, "{field:?}");
    }
}

/// Protects: Ruling Q's first failure mode: a large interior basin is a lake even
/// when larger than the boundary-touching slivers, which are ocean.
#[test]
fn build_water_bodies_interior_component_is_lake_even_if_it_is_the_largest() {
    // NEW (Ruling Q). Directly exercises failure mode 1: "a world with
    // little ocean and one huge inland basin makes the lake the ocean
    // (largest wins)". 9x3, sea=0.4, all of row 0 and row 2 land, so
    // `y` never collides with a real edge for row 1's cells (a 9x1
    // grid was tried first and rejected: with `gh=1`, `y == 0` and
    // `y == gh-1` are the SAME row, so every cell trivially "touches"
    // the y-boundary and the discriminating shape can't be built).
    // Row 1 (index = 9 + x):
    //   x=0:   0.1  -- lone below-sea cell touching the real x=0 edge
    //   x=1:   0.9  -- land, isolates it from the interior body
    //   x=2-6: 0.1 x5 -- a 5-cell interior below-sea component, one
    //                    full cell clear of every edge -- the
    //                    "huge inland basin"
    //   x=7:   0.9  -- land, isolates it from the far edge
    //   x=8:   0.1  -- lone below-sea cell touching the real x=8 edge
    // Under the OLD size-primary rule the 5-cell interior body was the
    // LARGEST component, so it alone won the ocean label and both
    // boundary slivers were classified lake -- exactly the bug the
    // research names. Under the NEW rule the two boundary-touching
    // slivers (size 1 each) are ocean and the 5-cell interior body,
    // despite being five times larger, is LAKE.
    let mut field = vec![0.9f32; 27]; // 9x3, all land
    for &x in &[0usize, 2, 3, 4, 5, 6, 8] {
        field[9 + x] = 0.1;
    }
    let wb = build_water_bodies(&field, 9, 3, 0.4, false, None);
    assert_eq!(wb.classification[9], 1, "boundary sliver at x=0 is ocean");
    for x in 2..=6 {
        assert_eq!(
            wb.classification[9 + x],
            2,
            "x={x}: the larger interior basin is a lake despite its size"
        );
    }
    assert_eq!(wb.classification[17], 1, "boundary sliver at x=8 is ocean");
    // Control: row 0 and row 2 must stay land, unaffected.
    assert_eq!(wb.classification[0], 0);
    assert_eq!(wb.classification[26], 0);
}

/// Protects: when no below-sea component touches the boundary the largest one is
/// still chosen as ocean, so the map is not left without an ocean.
#[test]
fn build_water_bodies_falls_back_to_largest_when_nothing_touches_boundary() {
    // NEW (Ruling Q). When NO below-sea component touches the grid's
    // real boundary at all, there is no topological signal to pick an
    // ocean from -- the disclosed fallback keeps the reference's old
    // largest-component rule rather than leaving the map with zero
    // ocean cells. 7x3, sea=0.4, `world=false`: one below-sea component
    // (row 1, x=2..5) sitting entirely inside the grid, one cell clear
    // of every edge (x=0/x=6/y=0/y=2).
    let mut field = vec![0.9f32; 21]; // 7x3, all land
    for x in 2..=5 {
        field[7 + x] = 0.1; // interior component, row 1, cols 2..5
    }
    let wb = build_water_bodies(&field, 7, 3, 0.4, false, None);
    for x in 2..=5 {
        assert_eq!(
            wb.classification[7 + x],
            1,
            "x={x}: sole below-sea component, no boundary contact anywhere -> \
             fallback picks it as ocean so the map is not left without one"
        );
    }
    assert_eq!(wb.classification[0], 0);
    assert_eq!(wb.classification[6], 0);
}

// ---- Ruling T (2026-09-21): a `world`-wrapped map special-cases back
// to the pre-Ruling-Q size-primary rule; only a bounded map uses
// Ruling Q's boundary-touching rule. Same 5x3 shape used for both the
// positive check (load-bearing: proves the special-case actually took
// effect) and its `world=false` control (proves the bounded case is
// untouched) -- only the `world` flag differs between them.
//
// Row 0 (y=0, a real pole edge under either `world` value): a 1-cell
// below-sea component at x=0 -- the SMALLER component, touching a pole.
// Row 1 (interior): a 3-cell below-sea component at x=1..3 -- the
// LARGER component, touching no edge at all (x=1..3 never reaches
// x=0/x=gw-1, so it can't wrap-connect to anything either).
// Row 2: all land.

/// Protects: Ruling T against Ruling Q on one shape. On a wrapped map the largest
/// component is ocean and the smaller one at the pole a lake, as before Ruling Q; on a
/// bounded map the cell at the edge is ocean and the larger interior body a lake.
#[test]
fn build_water_bodies_a_wrapped_map_goes_by_size_and_a_bounded_one_by_its_edge() {
    #[rustfmt::skip]
    let field = [
        0.1f32, 0.9, 0.9, 0.9, 0.9,
        0.9,    0.1, 0.1, 0.1, 0.9,
        0.9,    0.9, 0.9, 0.9, 0.9,
    ];
    // (world, class of the 1-cell body at the pole, class of the 3-cell interior body)
    for (world, pole, interior) in [(true, 2, 1), (false, 1, 2)] {
        let wb = build_water_bodies(&field, 5, 3, 0.4, world, None);
        assert_eq!(wb.classification[0], pole, "world {world}: the body at the pole");
        for i in [6usize, 7, 8] {
            assert_eq!(wb.classification[i], interior, "world {world}: interior cell {i}");
        }
    }
}

/// Protects: a pit that cannot drain pools into a lake only when rainfall is
/// enough; the same pit in an arid world stays dry land.
#[test]
fn build_water_bodies_pooled_depression_becomes_lake_when_rain_allows() {
    // 5x5, sea level low so nothing starts below it; a deep pit at the
    // centre surrounded by a rim high enough that the pit can't drain
    // to any border outlet without pooling past lakeDepth.
    let mut field = vec![0.9f32; 25];
    field[12] = 0.5; // centre (2,2): a real pit relative to its rim
    let rain_wet = vec![0.9f32; 25];
    let wb = build_water_bodies(&field, 5, 5, 0.05, false, Some(&rain_wet));
    assert_eq!(
        wb.classification[12], 2,
        "a real pooled depression with enough rain should be a lake"
    );
    assert!(
        wb.fill_level[12] > field[12],
        "fill level must rise above the pit's raw floor"
    );

    let rain_dry = vec![0.05f32; 25];
    let wb_dry = build_water_bodies(&field, 5, 5, 0.05, false, Some(&rain_dry));
    assert_eq!(
        wb_dry.classification[12], 0,
        "an arid basin below lakeRain must stay dry land, not a lake"
    );
}

/// Protects: a painted lake (`force_lake`) wins over the rain gate: the arid
/// basin the classifier left dry becomes a lake, and unforced cells are
/// untouched.
#[test]
fn apply_force_lake_overrides_the_arid_basin_the_classifier_left_dry() {
    // The same arid basin as above -- the one the rain gate keeps as dry
    // land. A painted lake must win anyway, which is exactly what
    // `forceLake` exists for.
    let mut field = vec![0.9f32; 25];
    field[12] = 0.5;
    let rain_dry = vec![0.05f32; 25];
    let mut wb = build_water_bodies(&field, 5, 5, 0.05, false, Some(&rain_dry));
    assert_eq!(wb.classification[12], 0);

    let mut force = vec![0u8; 25];
    force[12] = 1;
    apply_force_lake(&mut wb.classification, &force);
    assert_eq!(
        wb.classification[12], 2,
        "a painted lake is a lake regardless of rain"
    );
    assert_eq!(wb.classification[0], 0, "unforced cells are untouched");
}

/// Protects: forcing a lake is unconditional, as in the reference's `out[i]=2`: a masked
/// cell becomes a lake whether it was land or ocean, and an unmasked cell never changes.
#[test]
fn apply_force_lake_floods_exactly_the_masked_cells() {
    for (before, mask, after) in [
        ([0u8, 1, 2, 0], [0u8, 0, 0, 0], [0u8, 1, 2, 0]),
        ([1, 1, 0, 0], [1, 0, 1, 0], [2, 1, 2, 0]),
    ] {
        let mut c = before;
        apply_force_lake(&mut c, &mask);
        assert_eq!(c, after, "mask {mask:?}");
    }
}

/// A dome for the lake-floor fixtures: `0.5 + 0.01 * d`, `d` the cell's
/// Chebyshev distance to the nearest border, so every ring has a lower
/// neighbour toward the edge and the priority flood raises NO cell but the
/// pits dug into it (a flat fixture would raise its whole plateau by `EPS`
/// steps and join every pit into one depression). Each `(x, y)` in `pits`
/// is dug to its ring height minus `0.1`; each in `deep` to `0.2`, below
/// the fixtures' sea level `0.3`.
fn floor_dome(gw: usize, gh: usize, pits: &[(usize, usize)], deep: &[(usize, usize)]) -> Vec<f32> {
    let ring = |x: usize, y: usize| 0.5 + 0.01 * x.min(y).min(gw - 1 - x).min(gh - 1 - y) as f64;
    let mut f: Vec<f32> = (0..gw * gh).map(|i| ring(i % gw, i / gw) as f32).collect();
    for &(x, y) in pits {
        f[y * gw + x] = (ring(x, y) - 0.1) as f32;
    }
    for &(x, y) in deep {
        f[y * gw + x] = 0.2;
    }
    f
}

/// The fixtures' sea level: below every dome cell, above every `deep` pit.
const FLOOR_SEA: f64 = 0.3;

/// Lake cells of a classification, as indices (a test helper; asserts
/// nothing so a caller can ask for an empty set).
fn lake_cells(c: &[u8]) -> Vec<usize> {
    c.iter().enumerate().filter(|&(_, &k)| k == 2).map(|(i, _)| i).collect()
}

/// Protects: Ruling CC's scaled floor at literal values, the owner's 4
/// cells at the reference 2048 x 1311 grid, x4 at twice the width and
/// height, the 1-cell minimum on the two small harness worlds and an empty
/// grid, and the rounding boundary on either side of 1.5 cells (hand
/// computed: 1253*802 = 1 004 906 -> 1.497; 1254*803 = 1 006 962 -> 1.500).
#[test]
fn lake_area_floor_cells_scales_with_the_grid_at_literal_values() {
    assert_eq!(lake_area_floor_cells(2048, 1311), 4);
    assert_eq!(lake_area_floor_cells(4096, 2622), 16);
    assert_eq!(lake_area_floor_cells(512, 328), 1);
    assert_eq!(lake_area_floor_cells(384, 246), 1);
    assert_eq!(lake_area_floor_cells(0, 0), 1);
    assert_eq!(lake_area_floor_cells(1253, 802), 1);
    assert_eq!(lake_area_floor_cells(1254, 803), 2);
    assert_eq!(lake_area_floor_cells(2048, 2622), 8);
    // Sensitive to the reference grid itself: 1500*671 = 1 006 500 is
    // 1.4995 cells against 2048 x 1311 but 1.5007 against 2048 x 1310.
    assert_eq!(lake_area_floor_cells(1500, 671), 1);
}

/// Protects: the floor's core rule at floor 4 on hand-built pools: a 1-cell
/// and a 3-cell pool lose their lake classification, a 5-cell pool keeps
/// it, and nothing else moves (ocean, land, `fill_level`, `basin`). The
/// removed cells are land (`0`), the class `build_water_bodies` gives a
/// pooled cell its rain gate keeps dry. Also that the report counts what
/// it did.
#[test]
fn lake_area_floor_removes_pools_under_the_floor_and_keeps_the_rest() {
    let (gw, gh) = (24, 12);
    let one = [(3, 3)];
    let three = [(8, 3), (9, 3), (10, 3)];
    let five = [(14, 3), (15, 3), (16, 3), (17, 3), (18, 3)];
    let pits: Vec<_> = one.iter().chain(&three).chain(&five).copied().collect();
    let field = floor_dome(gw, gh, &pits, &[]);
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
    let idx = |p: &[(usize, usize)]| p.iter().map(|&(x, y)| y * gw + x).collect::<Vec<_>>();
    let mut all = idx(&pits);
    all.sort();
    assert_eq!(lake_cells(&wb.classification), all, "precondition: exactly the 9 pit cells are lake");
    let (fill0, basin0) = (wb.fill_level.clone(), wb.basin.clone());
    let before = wb.classification.clone();

    let rep = apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 4);
    assert_eq!(rep, LakeFloorReport { floor: 4, lakes_removed: 2, cells_removed: 4 });
    assert_eq!(lake_cells(&wb.classification), idx(&five), "only the 5-cell pool is left");
    for i in idx(&one).into_iter().chain(idx(&three)) {
        assert_eq!(wb.classification[i], 0, "a removed pool cell is land");
    }
    for i in 0..gw * gh {
        if before[i] != 2 {
            assert_eq!(wb.classification[i], before[i], "cell {i}: only lake cells may change");
        }
    }
    assert_eq!(wb.fill_level, fill0, "fill_level is left as the flood made it");
    assert_eq!(wb.basin, basin0, "basin ids describe the flood, not the lakes");
}

/// Protects: the unit being a DEPRESSION, not a `basin` id. The 5-cell
/// row pool is discovered by the flood through five spill cells, so it
/// carries several basin ids (checked, so the fixture cannot silently stop
/// splitting); judged per id every piece is under 4 and the pool would go.
/// Joined by adjacency it is one 5-cell depression and stays.
#[test]
fn lake_area_floor_joins_a_depression_split_across_basin_ids() {
    let (gw, gh) = (24, 12);
    let five = [(14, 3), (15, 3), (16, 3), (17, 3), (18, 3)];
    let field = floor_dome(gw, gh, &five, &[]);
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
    let ids: std::collections::BTreeSet<u32> = five.iter().map(|&(x, y)| wb.basin[y * gw + x]).collect();
    assert!(ids.len() > 1 && !ids.contains(&0), "precondition: one pool, several basin ids ({ids:?})");
    let rep = apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 4);
    assert_eq!(rep.cells_removed, 0);
    assert_eq!(lake_cells(&wb.classification).len(), 5);
}

/// Protects: 4-connectivity, the classifier's own. Two 2-cell pools that
/// touch only diagonally are two depressions of area 2, both under a
/// floor of 4 and both removed; joined diagonally they would make one of
/// area 4 and stay.
#[test]
fn lake_area_floor_does_not_join_pools_touching_diagonally() {
    let (gw, gh) = (24, 16);
    let pits = [(5, 5), (6, 5), (7, 6), (8, 6)];
    let field = floor_dome(gw, gh, &pits, &[]);
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
    assert_eq!(lake_cells(&wb.classification).len(), 4, "precondition: four lake cells");
    let rep = apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 4);
    assert_eq!(rep, LakeFloorReport { floor: 4, lakes_removed: 2, cells_removed: 4 });
    assert!(lake_cells(&wb.classification).is_empty());
}

/// Protects: Ruling CC item 2 / Ruling BO: a forced (painted) lake is
/// never removed, by ORDER: the floor runs first and `apply_force_lake`
/// last (the production order, `water_bodies_floored`). A 2-cell pool
/// under the floor with one painted cell ends with the painted cell a
/// lake and the unpainted one land -- the stated consequence of the
/// pass taking no mask (its doc says why). Between the two, Ruling DJ
/// item 2's maar exemption restores no cell outside the maar's rim, even
/// one inside its edifice's radius.
#[test]
fn lake_area_floor_then_force_keeps_every_forced_cell() {
    let (gw, gh) = (24, 12);
    let pool = [(9, 3), (10, 3)];
    let field = floor_dome(gw, gh, &pool, &[]);
    let (a, b) = (3 * gw + 9, 3 * gw + 10);
    let mut force = vec![0u8; gw * gh];
    force[a] = 1;
    // A forced cell on dry ground outside any pool, too.
    force[8 * gw + 20] = 1;
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
    assert_eq!(lake_cells(&wb.classification), vec![a, b], "precondition");
    let raw = wb.classification.clone();
    apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 4);
    assert!(lake_cells(&wb.classification).is_empty(), "the floor removes the 2-cell pool");
    // A maar on `a`, its edifice 2 cells and its rim a quarter of that: `b`, one cell off, is on the flank.
    let maar = cartalith_terrain::PlacedEdifice { setting: cartalith_terrain::VolcanicSetting::Rift, cx: 9.0, cy: 3.0, r: 2.0, h: 0.002, kind: Some(cartalith_terrain::EdificeKind::Maar), age: 0.1, years: None, crater: Some((0.1, 0.25)), rift_bearing: None };
    let mut kept = wb.classification.clone();
    assert_eq!(crate::water::keep_maar_lakes(&mut kept, &raw, &[maar], gw, gh), 1);
    assert_eq!(lake_cells(&kept), vec![a], "nothing outside the crater's rim comes back");
    apply_force_lake(&mut wb.classification, &force);
    assert_eq!(lake_cells(&wb.classification), vec![a, 8 * gw + 20], "floor then force: every painted cell is a lake");
}

/// Protects: below-sea lakes are never touched. A 1-cell interior pit dug
/// below sea is a lake by Ruling Q's first pass (an edge cell dug below
/// sea is the ocean, so the fallback that makes the only below-sea
/// component ocean does not fire); at floor 4 it stays, while a 1-cell
/// above-sea pool beside it (the positive control) goes.
#[test]
fn lake_area_floor_leaves_below_sea_lakes_alone() {
    let (gw, gh) = (24, 12);
    let field = floor_dome(gw, gh, &[(16, 4)], &[(6, 4), (0, 6)]);
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
    let (deep, pool) = (4 * gw + 6, 4 * gw + 16);
    assert_eq!(lake_cells(&wb.classification), vec![deep, pool], "precondition");
    apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 4);
    assert_eq!(lake_cells(&wb.classification), vec![deep]);
}

/// Protects: the area counts only ABOVE-sea lake cells. One depression
/// (four raised cells in a row) holds a below-sea lake cell, a pooled cell
/// the rain gate keeps dry, and a 2-cell above-sea pool. At floor 3 the
/// pool's area is 2 and it goes; counting the below-sea cell would make it
/// 3 and keep it. The below-sea cell itself stays a lake.
#[test]
fn lake_area_floor_counts_only_above_sea_cells() {
    let (gw, gh) = (24, 12);
    let field = floor_dome(gw, gh, &[(6, 4), (7, 4), (8, 4)], &[(5, 4), (0, 6)]);
    let mut rain = vec![0.9f32; gw * gh];
    rain[4 * gw + 6] = 0.05;
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, Some(&rain));
    let row: Vec<usize> = (5..=8).map(|x| 4 * gw + x).collect();
    assert!(row.iter().all(|&i| wb.basin[i] != 0), "precondition: the four cells are raised");
    assert_eq!(lake_cells(&wb.classification), vec![row[0], row[2], row[3]], "precondition: the dry cell splits the lakes");
    apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 3);
    assert_eq!(lake_cells(&wb.classification), vec![row[0]]);
}

/// Protects: the conservative guard for a lake cell outside every
/// depression (`basin == 0`), which `build_water_bodies` never produces
/// but a hand-built `WaterBodies` can: it is kept, not removed, and does
/// not index a depression that does not exist.
#[test]
fn lake_area_floor_keeps_a_lake_outside_every_depression() {
    let (gw, gh) = (4, 3);
    let field = vec![0.5f32; gw * gh];
    let mut classification = vec![0u8; gw * gh];
    classification[5] = 2;
    let mut wb = WaterBodies { classification, playa: Vec::new(), fill_level: field.clone(), basin: vec![0; gw * gh], basin_outlet: Vec::new() };
    let rep = apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 4);
    assert_eq!(rep.cells_removed, 0);
    assert_eq!(wb.classification[5], 2);
}

/// Protects: a 1-cell floor removes nothing (the scaled floor on every
/// grid under 1 006 848 cells), and the pass is deterministic: two runs
/// on one input give identical bytes and reports.
#[test]
fn lake_area_floor_of_one_is_a_no_op_and_the_pass_is_deterministic() {
    let (gw, gh) = (24, 12);
    let pits = [(3, 3), (8, 3), (9, 3), (14, 6)];
    let field = floor_dome(gw, gh, &pits, &[]);
    let wb0 = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
    let rep = apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 1);
    assert_eq!(rep.cells_removed, 0);
    assert_eq!(wb.classification, wb0.classification);
    let run = || {
        let mut w = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
        let r = apply_lake_area_floor(&mut w, &field, gw, gh, FLOOR_SEA, false, 4);
        (w.classification, r)
    };
    let (c1, r1) = run();
    assert!(r1.cells_removed > 0, "positive control: floor 4 removes something here");
    assert_eq!(run(), (c1, r1));
}

/// Protects: a wrapped world joins a pool across the x seam, as the
/// classifier's flood does: a 4-cell pool split 2 + 2 over the seam is
/// one depression of area 4 at floor 4 and stays (a bounded map would
/// drain those edge cells, so the wrapped map is the only case); floor 5
/// is the positive control that removes it.
#[test]
fn lake_area_floor_joins_a_pool_across_a_wrapped_seam() {
    let (gw, gh) = (24, 12);
    // A wrapped map has no x edge, so the dome is by distance to the
    // nearer pole only: every row still has a lower row toward a pole,
    // and the flood raises nothing but the pits.
    let ring = |y: usize| 0.5 + 0.01 * y.min(gh - 1 - y) as f64;
    let mut field: Vec<f32> = (0..gw * gh).map(|i| ring(i / gw) as f32).collect();
    for x in [gw - 2, gw - 1, 0, 1] {
        field[3 * gw + x] = (ring(3) - 0.1) as f32;
    }
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, true, None);
    let pool: Vec<usize> = [0usize, 1, gw - 2, gw - 1].iter().map(|&x| 3 * gw + x).collect();
    assert_eq!(lake_cells(&wb.classification), pool, "precondition: the seam pool is the only lake");
    apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, true, 4);
    assert_eq!(lake_cells(&wb.classification), pool, "joined across the seam: area 4, kept");
    apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, true, 5);
    assert!(lake_cells(&wb.classification).is_empty(), "positive control: floor 5 removes it");
}

/// Protects: a removed lake does not strand a settlement: a cell of a
/// pool the floor removed is dry land to `civ_snap_land` (the settlement
/// placement guard), which snapped AWAY from it while it was a lake.
#[test]
fn a_removed_pool_is_dry_land_to_settlement_snapping() {
    let (gw, gh) = (24, 12);
    let field = floor_dome(gw, gh, &[(9, 3), (10, 3)], &[]);
    let mut wb = build_water_bodies(&field, gw, gh, FLOOR_SEA, false, None);
    let before = civ_snap_land(9, 3, 6, &field, &wb.classification, &wb.fill_level, gw, gh, FLOOR_SEA);
    assert!(before.is_some_and(|p| p != (9, 3)), "control: a lake cell is not dry land ({before:?})");
    apply_lake_area_floor(&mut wb, &field, gw, gh, FLOOR_SEA, false, 4);
    assert_eq!(civ_snap_land(9, 3, 6, &field, &wb.classification, &wb.fill_level, gw, gh, FLOOR_SEA), Some((9, 3)));
}

/// Protects: after Ruling Q two disconnected boundary-touching bodies are both
/// reported as ocean, each ocean-connected, with the boundary flag set for the
/// one at the far edge.
#[test]
fn water_body_topology_multiple_disconnected_boundary_touching_components_are_both_ocean() {
    // RE-BASELINED (Ruling Q). This test used to pair with
    // `build_water_bodies_smaller_below_sea_component_is_lake` and
    // asserted one ocean body + one lake body. That fixture now
    // classifies BOTH components ocean (see
    // `build_water_bodies_every_component_on_the_boundary_is_ocean`),
    // so `water_body_topology` -- which only re-derives facts from the
    // raster's own output -- now reports TWO physically disconnected
    // bodies that are both `kind == 1` / `ocean_connected`. This is the
    // research's own point: multiple marine basins can coexist with
    // (or here, stand in for) the world ocean, rather than being forced
    // into a single winner.
    let field = [0.1f32, 0.1, 0.1, 0.9, 0.1];
    let wb = build_water_bodies(&field, 5, 1, 0.4, false, None);
    let mut bodies = water_body_topology(&wb, 5, 1, false);
    bodies.sort_by_key(|b| b.cell_count);
    assert_eq!(
        bodies.len(),
        2,
        "two disconnected components, both classified ocean"
    );

    let small = &bodies[0];
    assert_eq!(small.kind, 1, "moved from kind 2 (lake) to kind 1 (ocean)");
    assert_eq!(small.cell_count, 1);
    assert!(small.ocean_connected);
    assert!(
        small.map_boundary_contact,
        "the lone cell sits at x=gw-1, which is exactly why it is now ocean"
    );
    assert_eq!(small.basin_type, WaterBodyBasin::Ocean);

    let large = &bodies[1];
    assert_eq!(large.kind, 1);
    assert_eq!(large.cell_count, 3);
    assert!(large.ocean_connected);
    assert_eq!(large.basin_type, WaterBodyBasin::Ocean);
}

/// Protects: an interior lake that touches no edge is classed as an endorheic
/// lake.
#[test]
fn water_body_topology_interior_lake_is_endorheic() {
    // Same fixture as the pooled-depression test: a single interior
    // pit, (2,2) on a 5x5 grid, nowhere near any edge.
    let mut field = vec![0.9f32; 25];
    field[12] = 0.5;
    let rain_wet = vec![0.9f32; 25];
    let wb = build_water_bodies(&field, 5, 5, 0.05, false, Some(&rain_wet));
    let bodies = water_body_topology(&wb, 5, 5, false);
    assert_eq!(bodies.len(), 1);
    let lake = &bodies[0];
    assert_eq!(lake.kind, 2);
    assert_eq!(lake.cell_count, 1);
    assert!(!lake.map_boundary_contact, "(2,2) on a 5x5 grid touches no edge");
    assert_eq!(lake.basin_type, WaterBodyBasin::EndoreicLake);
}

/// Protects: on a wrapped world x is not an edge, so a lake at x=0 reports no
/// boundary contact (and does on a bounded map).
#[test]
fn water_body_topology_world_map_never_reports_x_boundary_contact() {
    // A lake component pinned to x=0 on a non-world map is
    // MapBoundedWater (mirrors the fixture above); the same field
    // under `world=true` must NOT report boundary contact, because X
    // wraps rather than ending. Built by hand rather than reusing
    // `build_water_bodies` here, so the fixture exercises exactly the
    // fact under test without `world`'s effect on ocean/lake sizing
    // getting in the way.
    let classification = vec![
        0u8, 0, 0, 0, 0, //
        2, 0, 0, 0, 0, // lake cell at (0,1) -- x=0, not y-edge
        0, 0, 0, 0, 0, //
    ];
    let wb = WaterBodies {
        classification,
        playa: Vec::new(),
        fill_level: vec![0.0; 15],
        basin: vec![0; 15],
        basin_outlet: Vec::new(),
    };
    let flat = water_body_topology(&wb, 5, 3, false);
    assert!(
        flat.iter().any(|b| b.map_boundary_contact),
        "control: the same fixture DOES report boundary contact when world=false"
    );

    let wrapped = water_body_topology(&wb, 5, 3, true);
    assert_eq!(wrapped.len(), 1);
    assert!(
        !wrapped[0].map_boundary_contact,
        "x=0 wraps under world=true, so it is not a real boundary"
    );
    assert_eq!(wrapped[0].basin_type, WaterBodyBasin::EndoreicLake);
}

/// Protects: y never wraps, so a lake on the top row is map-bounded even on a
/// wrapped world.
#[test]
fn water_body_topology_world_map_still_reports_y_boundary_contact() {
    // Y never wraps, world or not (`cc_visit`/`wb_visit` bound-check
    // `ny` unconditionally) -- a lake on the top row must still count
    // as boundary contact even when `world` is true.
    let classification = vec![
        0u8, 2, 0, 0, 0, // lake cell at (1,0) -- y=0, the pole
        0, 0, 0, 0, 0, //
        0, 0, 0, 0, 0, //
    ];
    let wb = WaterBodies {
        classification,
        playa: Vec::new(),
        fill_level: vec![0.0; 15],
        basin: vec![0; 15],
        basin_outlet: Vec::new(),
    };
    let wrapped = water_body_topology(&wb, 5, 3, true);
    assert_eq!(wrapped.len(), 1);
    assert!(
        wrapped[0].map_boundary_contact,
        "y=0 is a real edge even under world=true"
    );
    assert_eq!(wrapped[0].basin_type, WaterBodyBasin::MapBoundedWater);
}

/// Protects: a grid with no water has no water bodies.
#[test]
fn water_body_topology_land_only_grid_is_empty() {
    let wb = WaterBodies {
        classification: vec![0u8; 9],
        playa: Vec::new(),
        fill_level: vec![0.0; 9],
        basin: vec![0; 9],
        basin_outlet: Vec::new(),
    };
    assert!(water_body_topology(&wb, 3, 3, false).is_empty());
}

/// A deterministic pseudo-random field in `0..1` (an LCG, so the fixture
/// never changes) with a smoothing pass, giving many real pits of varied
/// depth, shared by the basin tests below.
fn basin_fixture(gw: usize, gh: usize) -> Vec<f32> {
    let mut st: u32 = 0x1234_5678;
    let mut raw = vec![0f32; gw * gh];
    for v in raw.iter_mut() {
        st = st.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        *v = (st >> 8) as f32 / (1u32 << 24) as f32;
    }
    let mut sm = raw.clone();
    for y in 1..gh - 1 {
        for x in 1..gw - 1 {
            let i = y * gw + x;
            sm[i] = 0.5 * raw[i] + 0.125 * (raw[i - 1] + raw[i + 1] + raw[i - gw] + raw[i + gw]);
        }
    }
    sm
}

/// Protects: the exact basin id, outlet and spill height of one hand-built pit
/// whose surroundings are strictly increasing (no EPS-tie plateau), so the
/// expected values are literals, not read back from the code under test.
#[test]
fn water_bodies_basin_hand_fixture_single_pit() {
    let (gw, gh) = (5usize, 5usize);
    let mut field: Vec<f32> = (0..25).map(|i| 0.6 + 0.01 * i as f32).collect();
    field[12] = 0.3;
    let wb = build_water_bodies(&field, gw, gh, 0.05, false, None);
    let want: Vec<u32> = (0..25).map(|i| if i == 12 { 1 } else { 0 }).collect();
    assert_eq!(wb.basin, want, "only the pit cell is in a basin; 0 elsewhere");
    assert_eq!(wb.basin_outlet.len(), 1);
    // The lowest of the pit's four neighbours (7) is popped first and
    // releases the pit; its level is the spill height.
    assert_eq!(wb.basin_outlet[0], 7);
    assert_eq!(wb.fill_level[7], field[7], "the outlet is not raised");
    assert_eq!(wb.fill_level[12], (field[7] as f64 + 1e-6) as f32);
}

/// Protects: basin ids cover exactly the cells the flood raised
/// (fill_level > field), are dense from 1, and every outlet is a
/// non-pool cell adjacent to its basin whose fill_level is the spill height.
#[test]
fn water_bodies_basin_partitions_pool_cells_and_outlets_hold_spill_height() {
    for &world in &[false, true] {
        let (gw, gh) = (40usize, 30usize);
        let field = basin_fixture(gw, gh);
        let wb = build_water_bodies(&field, gw, gh, 0.2, world, None);
        let nb = wb.basin_outlet.len();
        assert!(nb >= 5, "fixture must exercise many basins, got {nb}");
        let mut min_fill = vec![f32::INFINITY; nb];
        let mut seen = vec![false; nb];
        for i in 0..gw * gh {
            assert_eq!(
                wb.basin[i] != 0,
                wb.fill_level[i] > field[i],
                "cell {i}: basin id <=> raised by the flood"
            );
            if wb.basin[i] != 0 {
                let b = wb.basin[i] as usize - 1;
                assert!(b < nb, "ids are dense from 1");
                seen[b] = true;
                min_fill[b] = min_fill[b].min(wb.fill_level[i]);
            }
        }
        assert!(seen.iter().all(|&s| s), "every id owns at least one cell");
        for (b, &o) in wb.basin_outlet.iter().enumerate() {
            assert_eq!(wb.basin[o], 0, "basin {b}: the outlet is not itself a pool cell");
            // The first cell released sits exactly one EPS above the spill height.
            assert_eq!(
                min_fill[b],
                (wb.fill_level[o] as f64 + 1e-6) as f32,
                "basin {b}: outlet fill_level is the spill height"
            );
            let (ox, oy) = ((o % gw) as isize, (o / gw) as isize);
            let adjacent = [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)].iter().any(|&(dx, dy)| {
                let (mut x, y) = (ox + dx, oy + dy);
                if world {
                    x = (x + gw as isize) % gw as isize;
                }
                x >= 0
                    && (x as usize) < gw
                    && y >= 0
                    && (y as usize) < gh
                    && wb.basin[y as usize * gw + x as usize] == b as u32 + 1
            });
            assert!(adjacent, "basin {b}: the outlet touches its basin");
        }
    }
}

/// Protects: the additive basin records change nothing else; fill_level and
/// classification equal an independent copy of the flood written without them.
#[test]
fn water_bodies_basin_leaves_fill_and_classification_unchanged() {
    let (gw, gh) = (40usize, 30usize);
    let field = basin_fixture(gw, gh);
    let rain: Vec<f32> = field.iter().map(|v| 1.0 - v).collect();
    let sea = 0.2f64;
    let wb = build_water_bodies(&field, gw, gh, sea, false, Some(&rain));

    // Independent legacy flood: border seeds, then ocean (class 1) seeds,
    // 4-neighbour, EPS raise; same heap (tie order is part of the output).
    let n = gw * gh;
    let mut filled = field.clone();
    let mut done = vec![false; n];
    let mut heap = JsMinHeap::with_capacity(n);
    let seed = |i: usize, filled: &[f32], done: &mut Vec<bool>, heap: &mut JsMinHeap<f32, usize>| {
        if !done[i] {
            done[i] = true;
            heap.push(filled[i], i);
        }
    };
    for x in 0..gw {
        seed(x, &filled, &mut done, &mut heap);
        seed((gh - 1) * gw + x, &filled, &mut done, &mut heap);
    }
    for y in 0..gh {
        seed(y * gw, &filled, &mut done, &mut heap);
        seed(y * gw + gw - 1, &filled, &mut done, &mut heap);
    }
    for i in 0..n {
        if wb.classification[i] == 1 {
            seed(i, &filled, &mut done, &mut heap);
        }
    }
    while heap.size() > 0 {
        let i = heap.pop();
        let (x, y) = ((i % gw) as isize, (i / gw) as isize);
        let cur = filled[i] as f64;
        for (dx, dy) in [(-1isize, 0isize), (1, 0), (0, -1), (0, 1)] {
            let (nx, ny) = (x + dx, y + dy);
            if nx < 0 || ny < 0 || nx >= gw as isize || ny >= gh as isize {
                continue;
            }
            let j = ny as usize * gw + nx as usize;
            if done[j] {
                continue;
            }
            done[j] = true;
            if (filled[j] as f64) <= cur {
                filled[j] = (cur + 1e-6) as f32;
            }
            heap.push(filled[j], j);
        }
    }
    assert!(wb.classification.contains(&1) && wb.classification.contains(&2), "fixture has ocean and lake");
    assert_eq!(
        wb.fill_level.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        filled.iter().map(|v| v.to_bits()).collect::<Vec<_>>(),
        "fill_level is bit-identical to the flood without basin records"
    );
    for i in 0..n {
        if wb.classification[i] != 1 && field[i] as f64 >= sea {
            let lake = (filled[i] as f64 - field[i] as f64) > LAKE_DEPTH && rain[i] as f64 >= LAKE_RAIN;
            assert_eq!(wb.classification[i], if lake { 2 } else { 0 }, "cell {i}");
        }
    }
}

/// Protects: `classify_biome`'s table: the temperature band first (ice, tundra, boreal,
/// then the mild, warm and hot bands), and inside a band its own moisture thresholds.
#[test]
fn classify_biome_reads_the_temperature_band_then_its_moisture_thresholds() {
    for (t, m, biome) in [
        (-10.0, 0.5, BIOME_ICE),
        (-3.0, 0.5, BIOME_TUNDRA),
        // Below 5 degrees: split at moisture 0.20.
        (2.0, 0.1, BIOME_TUNDRA),
        (2.0, 0.5, BIOME_BOREAL),
        (8.0, 0.1, BIOME_GRASS),
        (8.0, 0.4, BIOME_CONIFER),
        (8.0, 0.9, BIOME_TEMP_RAIN),
        (15.0, 0.05, BIOME_DESERT),
        (15.0, 0.2, BIOME_SHRUB),
        (15.0, 0.4, BIOME_TEMP_FOREST),
        (15.0, 0.9, BIOME_TEMP_RAIN),
        (25.0, 0.05, BIOME_DESERT),
        (25.0, 0.2, BIOME_SAVANNA),
        (25.0, 0.4, BIOME_TROP_DRY),
        (25.0, 0.9, BIOME_TROP_WET),
    ] {
        assert_eq!(classify_biome(t, m), biome, "{t} degrees, moisture {m}");
    }
}

/// Protects: water bodies override climate in the biome raster: an ocean cell is
/// `BIOME_OCEAN` and a lake cell `BIOME_LAKE` even where the climate would give
/// tropical wet.
#[test]
fn build_biome_raster_water_overrides_climate() {
    let water_bodies = [0u8, 1, 2];
    let temp = [25.0f32, 25.0, 25.0]; // would classify as tropWet on land
    let rain = [0.9f32, 0.9, 0.9];
    let out = build_biome_raster(&water_bodies, &temp, &rain);
    assert_eq!(out[0], BIOME_TROP_WET); // land: real climate classification
    assert_eq!(out[1], BIOME_OCEAN); // ocean overrides climate
    assert_eq!(out[2], BIOME_LAKE); // lake overrides climate
}

/// Protects: the density residual is 0 over ocean, 0.90 for temperate rainforest
/// and 0.55 for tropical wet (the lowest non-ocean entry, the rainforest
/// paradox).
#[test]
fn biome_density_residual_ocean_is_zero_tropwet_is_rainforest_paradox() {
    assert_eq!(biome_density_residual(BIOME_OCEAN), 0.0);
    assert_eq!(biome_density_residual(BIOME_TEMP_RAIN), 0.90);
    assert_eq!(biome_density_residual(BIOME_TROP_WET), 0.55); // lowest non-ocean entry
}

/// Protects: the intensification eligibility is 0 over ocean and the maximum 1.0
/// for desert (irrigation is transformative there).
#[test]
fn biome_intensify_eligible_desert_is_maximal() {
    assert_eq!(biome_intensify_eligible(BIOME_OCEAN), 0.0);
    assert_eq!(biome_intensify_eligible(BIOME_DESERT), 1.00); // Nile-style: irrigation transformative
}

/// Protects: the wetland mask flags only wet, low, flat land: a water-body cell
/// and a steep cell are not wetland.
#[test]
fn build_wetland_mask_flags_wet_low_flat_land_only() {
    // cell 0: water body -> never a land wetland regardless of moisture.
    // cell 1: wet+low+flat land -> wetland.
    // cell 2: wet but steep -> not a wetland (slope fails the <1.0 gate).
    let water_bodies = [1u8, 0, 0];
    let field = [0.1f32, 0.45, 0.45]; // sea=0.4, denom=0.6 -> r=(0.45-0.4)/0.6=0.0833 < 0.18
    let rain = [0.9f32, 0.9, 0.9];
    let slope_n = [0.0f32, 0.0, 5.0];
    let out = build_wetland_mask(&water_bodies, &field, &rain, &slope_n, 0.4);
    assert_eq!(out[0], 0);
    assert_eq!(out[1], 1);
    assert_eq!(out[2], 0);
}

/// Protects: carrying capacity is 0 over ocean, and a biome weight of 0 ignores
/// the biome entirely (the reference's `bM` short-circuit), matching the
/// no-biome result.
#[test]
fn build_carrying_capacity_zero_over_ocean_and_no_biome_default_matches_bk_zero() {
    let soil = [0.8f32, 0.8];
    let water = [0.6f32, 0.6];
    let temp = [18.0f32, 18.0]; // at t_opt -> tF ~= 1
    let field = [0.1f32, 0.6]; // cell 0 ocean, cell 1 land
    let sea = 0.4;
    let no_biome = build_carrying_capacity(&soil, &water, None, &temp, &field, sea, 0.0, None);
    assert_eq!(no_biome[0], 0.0); // ocean
    assert!(no_biome[1] > 0.0);

    // biome_k=0 must ignore the biome/wetland residual entirely (bM=1), matching
    // the reference's own bM=(bK&&biome)?...:1 short-circuit, not just weighting resid to 0.
    let biome = [1u8, BIOME_TROP_WET]; // tropWet has the lowest residual (0.55) -- would visibly lower K if bK weren't truly short-circuited
    let with_biome_bk_zero =
        build_carrying_capacity(&soil, &water, Some(&biome), &temp, &field, sea, 0.0, None);
    assert_eq!(with_biome_bk_zero[1], no_biome[1]);
}

/// Protects: with a biome weight of 1 the wetland residual (0.70) overrides
/// tropical wet's lower 0.55 and so raises capacity.
#[test]
fn build_carrying_capacity_biome_k_applies_residual_and_wetland_override() {
    let soil = [0.8f32];
    let water = [0.6f32];
    let temp = [18.0f32];
    let field = [0.6f32];
    let biome = [BIOME_TROP_WET]; // residual 0.55
    let base =
        build_carrying_capacity(&soil, &water, Some(&biome), &temp, &field, 0.4, 1.0, None);
    let wet = [1u8];
    let with_wetland = build_carrying_capacity(
        &soil,
        &water,
        Some(&biome),
        &temp,
        &field,
        0.4,
        1.0,
        Some(&wet),
    );
    // WETLAND_DENSITY_RESIDUAL (0.70) > tropWet's own residual (0.55) -> wetland override raises K here.
    assert!(with_wetland[0] > base[0]);
}

/// Protects: net primary productivity is 0 over ocean and positive over land.
#[test]
fn build_npp_zero_over_ocean_positive_on_land() {
    let temp = [18.0f32, 18.0];
    let rain = [0.6f32, 0.6];
    let field = [0.1f32, 0.6];
    let out = build_npp(&temp, &rain, &field, 0.4, 3000.0);
    assert_eq!(out[0], 0.0);
    assert!(out[1] > 0.0);
}

/// Protects: the forager-floor regression at an NPP of 0 gives about 0.0295 per
/// km2, the reference's own calibration.
#[test]
fn forager_floor_km2_zero_npp_matches_reference_calibration() {
    // Reference doc comment: "NPP 0 -> ~0.030/km2 (Binford median 0.044)".
    let floor = forager_floor_km2(0.0);
    assert!((floor - 0.0295).abs() < 0.001, "got {floor}");
}

/// Protects: the regional density estimate is 0 over ocean and positive over
/// land.
#[test]
fn estimate_regional_density_km2_zero_over_ocean() {
    let k = [0.5f32, 0.5];
    let water = [0.6f32, 0.6];
    let field = [0.1f32, 0.6];
    let out = estimate_regional_density_km2(&k, &water, None, None, &field, 0.4, None);
    assert_eq!(out[0], 0.0);
    assert!(out[1] > 0.0);
}

/// Protects: the scarcity cut runs from 0.02 for gold, the low end of the log
/// band, to 0.45 for iron, the high end.
#[test]
fn resource_scarcity_cut_gold_iron_endpoints() {
    // gold (0.005 ppm) is the low end of the log-compressed band -> 0.02;
    // iron (50000 ppm) is the high end -> 0.02+0.43=0.45.
    assert!((resource_scarcity_cut("gold") - 0.02).abs() < 1e-9);
    assert!((resource_scarcity_cut("iron") - 0.45).abs() < 1e-9);
}

/// Protects: keys without an abundance entry use the occupancy fallback (obsidian
/// 0.03, clay 0.55).
#[test]
fn resource_scarcity_cut_untabled_key_uses_occupancy_fallback() {
    assert_eq!(resource_scarcity_cut("obsidian"), 0.03);
    assert_eq!(resource_scarcity_cut("clay"), 0.55);
}

/// Protects: scarcity keeps exactly the top fraction of land cells by value (3 of
/// 10 at a cut of 0.3) and zeroes the rest. Ground just under the sea is no land: ten
/// such cells with richer ore than any on land neither rank nor widen the share.
#[test]
fn apply_resource_scarcity_keeps_only_top_fraction() {
    // 10 land cells, values 1..=10 (as f32), cut=0.3 -> keep 3 (round(10*0.3)=3).
    let mut arr: Vec<f32> = (1..=20).map(|v| v as f32).collect();
    let field = [[0.9f32; 10], [0.399; 10]].concat(); // land, then a sea floor just under sea=0.4
    apply_resource_scarcity(&mut arr, &field, 0.4, 0.3);
    let kept = arr[..10].iter().filter(|&&v| v > 0.0).count();
    assert_eq!(kept, 3, "should keep exactly the top 3 of 10 land cells");
    // the top 3 values (8,9,10) must survive; the bottom 7 must be zeroed.
    assert_eq!(arr[9], 10.0);
    assert_eq!(arr[8], 9.0);
    assert_eq!(arr[7], 8.0);
    assert_eq!(arr[0], 0.0);
}

/// Protects: a raster already rarer than the ceiling is left untouched: a single
/// deposit under a looser ceiling survives.
#[test]
fn apply_resource_scarcity_noop_when_already_rarer_than_ceiling() {
    let mut arr = [1.0f32, 0.0, 0.0, 0.0];
    let field = vec![0.9f32; 4];
    apply_resource_scarcity(&mut arr, &field, 0.4, 0.5); // ceiling keep=2, only 1 nonzero value
    assert_eq!(
        arr[0], 1.0,
        "a single deposit under a looser ceiling must survive untouched"
    );
}

/// Protects: copper potential is 1.0 on the subduction boundary and decays away
/// from it.
#[test]
fn build_resource_potentials_copper_peaks_at_subduction_boundary() {
    // 5x1, subduction boundary (bt=2) at the centre; andesite (li=2) everywhere.
    let n = 5;
    let lith = [2u8; 5];
    let boundary_type = [0u8, 0, 2, 0, 0];
    let field = vec![0.6f32; n];
    let rain = vec![0.5f32; n];
    let age = vec![0.3f32; n];
    let rp = build_resource_potentials(
        &lith,
        Some(&boundary_type),
        None,
        None,
        None,
        &field,
        &rain,
        &age,
        5,
        1,
        0.4,
        None,
        false,
        false, false,
    );
    assert_eq!(
        rp.copper[2], 1.0,
        "at the boundary source cell itself, copper should be at its peak (distance 0)"
    );
    assert!(
        rp.copper[2] > rp.copper[0],
        "copper should decay away from the subduction boundary"
    );
}

/// Protects: silver is exactly 0.55 of lead where lead is non-zero.
#[test]
fn build_resource_potentials_silver_is_a_fraction_of_lead() {
    // limestone (li=3) with real shear -> lead>0, silver must be exactly 0.55x lead.
    let lith = [3u8];
    let field = [0.6f32];
    let rain = [0.5f32];
    let age = [0.3f32];
    let shear = [0.5f32];
    let rp = build_resource_potentials(
        &lith,
        None,
        Some(&shear),
        None,
        None,
        &field,
        &rain,
        &age,
        1,
        1,
        0.4,
        None,
        false,
        false, false,
    );
    assert!(rp.lead[0] > 0.0);
    assert!((rp.silver[0] as f64 - rp.lead[0] as f64 * 0.55).abs() < 1e-6);
}

/// Protects: the production scarcity default thins the later additions but leaves
/// the original six (buildstone here) untouched.
#[test]
fn build_resource_potentials_scarcity_default_spares_legacy_six() {
    // A field where every land cell qualifies for buildstone (li=3 -> 0.85
    // everywhere) but only a scattering for gems (needs old granite/shear) --
    // production defaults (scarcity=true, scarcity_legacy=false) must thin
    // gems (a v1.31 addition) but leave buildstone (one of the original six)
    // untouched even though every cell has a nonzero value.
    let n = 100;
    let lith = vec![3u8; n]; // limestone everywhere -> buildstone=0.85 everywhere
    let field = vec![0.6f32; n];
    let rain = vec![0.5f32; n];
    let age = vec![0.3f32; n];
    let rp = build_resource_potentials(
        &lith, None, None, None, None, &field, &rain, &age, 10, 10, 0.4, None, true, false, false,
    );
    let buildstone_nonzero = rp.buildstone.iter().filter(|&&v| v > 0.0).count();
    assert_eq!(
        buildstone_nonzero, n,
        "original six (buildstone) must not be scarcity-thinned under production defaults"
    );
}

/// `MARKDOWN_VAULT_SCOPE.md` milestone 0. A world of three landmasses of
/// deliberately different sizes, built as geometry rather than as noise so
/// every number below is one the fixture states rather than one the test
/// read back out of the code.
fn three_landmass_world() -> (Vec<f32>, usize, usize) {
    let (gw, gh) = (12usize, 8usize);
    let mut field = vec![0.0f32; gw * gh];
    let mut land = |x0: usize, y0: usize, x1: usize, y1: usize| {
        for y in y0..=y1 {
            for x in x0..=x1 {
                field[y * gw + x] = 1.0;
            }
        }
    };
    land(0, 0, 4, 3); // 5x4 = 20 cells, the biggest
    land(7, 0, 9, 2); // 3x3 = 9 cells
    land(10, 6, 11, 6); // 2x1 = 2 cells, an islet
    (field, gw, gh)
}

/// Land (1.0) and sea (0.0) on a 20 x 8 grid, land at `(row, columns)`; the continents of it, largest first.
fn lands(at: &[(usize, std::ops::Range<usize>)], world: bool) -> (Vec<Continent>, LandmassQuality) {
    let mut f = vec![0.0f32; 160];
    at.iter().for_each(|(y, xs)| xs.clone().for_each(|x| f[y * 20 + x] = 1.0));
    let lq = build_landmass_quality(&f, None, 20, 8, 0.5, world);
    (civ_continents(&lq, 20, 8, 1, None), lq)
}

/// Protects: a landmass over a wrapping world's date line is centred on its own land, on the side it is mostly on; on
/// a region the same cells are two landmasses, each at its plain mean. Land: columns 16..20 and 0..2 of row 3, so the
/// centre is column 18.5. MUTATION: the plain mean is column 12.3, open sea; `lq.world` ignored moves the region's.
#[test]
fn a_landmass_over_the_date_line_is_centred_on_its_land() {
    let at = [(3, 16..20), (3, 0..2)];
    let (c, _) = lands(&at, true);
    assert_eq!((c.len(), c[0].cx, c[0].cy), (1, 18.5, 3.0));
    let (c, _) = lands(&at, false);
    assert_eq!(c.iter().map(|c| c.cx).collect::<Vec<_>>(), [17.5, 0.5]);
}

/// Protects: a centre at the line is a column of the map: between the last column and column 0 it is held at the last,
/// so that rounding it gives a cell and the label stays on the map. MUTATION: `min(gw - 1)` dropped gives 19.5.
#[test]
fn a_centre_at_the_line_stays_on_the_map() {
    let (c, _) = lands(&[(3, 19..20), (3, 0..2)], true);
    assert_eq!(c[0].cx, 0.0);
    let (c, _) = lands(&[(3, 18..20), (3, 0..1)], true);
    assert_eq!(c[0].cx, 19.0);
    // Columns 19 and 0: the centre 19.5 is held at 19.
    let (c, _) = lands(&[(3, 19..20), (3, 0..1)], true);
    assert_eq!(c[0].cx, 19.0);
}

/// Protects: a centre off its land (a horseshoe over the line) moves to the nearest of its own cells, the short way
/// round, the lower cell index of equals. MUTATION: the distance measured the long way takes column 19 over column 0.
#[test]
fn a_horseshoe_over_the_line_is_labelled_on_an_arm() {
    // A U: a floor along row 6 from column 16 to column 3, arms up columns 16 and 3.
    let mut at = vec![(6, 16..20), (6, 0..4)];
    for y in 0..6 {
        at.push((y, 16..17));
        at.push((y, 3..4));
    }
    let (c, _) = lands(&at, true);
    // The middle is column 19.5 (held at 19), row 4.2: an arm is over 3 columns off, the floor under 2 rows.
    assert_eq!((c.len(), c[0].cx, c[0].cy), (1, 19.0, 6.0));
}

/// Protects: the nearest of the land's own cells is found the short way round: from a centre at column 0.25 the cell
/// at column 19 is 1.25 off. MUTATION: the difference of columns unwrapped takes (0, 0).
#[test]
fn the_nearest_land_is_measured_round_the_world() {
    let cells = [0, 1, 3 * 20 + 19, 6 * 20 + 1];
    assert_eq!(date_line_centre(&cells, 20), (19.0, 3.0));
}

/// Protects: a landmass at one edge only keeps its plain mean; one that goes all round the world keeps it where it is
/// on land (no turn makes it one piece), and moves onto its land where it is not. MUTATION: a turn of an all-round
/// landmass; the nearest-cell step left out.
#[test]
fn a_landmass_not_over_the_line_keeps_its_plain_mean() {
    let (c, _) = lands(&[(3, 0..6)], true);
    assert_eq!((c[0].cx, c[0].cy), (2.5, 3.0));
    let (c, _) = lands(&[(3, 0..20)], true);
    assert_eq!((c[0].cx, c[0].cy), (9.5, 3.0));
    // A U at one edge only, west and east: its mean is sea and stays.
    for x in [0, 14] {
        let mut u = vec![(6, x..x + 6)];
        u.extend((1..6).flat_map(|y| [(y, x..x + 1), (y, x + 5..x + 6)]));
        let (c, _) = lands(&u, true);
        assert_eq!((c.len(), c[0].cx, c[0].cy), (1, x as f64 + 2.5, 66.0 / 16.0));
    }
    // A region's landmass reaching both edges (a floor the width of the map, arms at both ends): its mean is sea and
    // stays. MUTATION: `lq.world` ignored puts it on the floor.
    let mut wide = vec![(6, 0..20)];
    wide.extend((1..6).flat_map(|y| [(y, 0..1), (y, 19..20)]));
    let (c, _) = lands(&wide, false);
    assert_eq!((c.len(), c[0].cx, c[0].cy), (1, 9.5, 5.0));
    // A full row 0 with a tail down column 0: the mean, (7.04, 1.04), is sea.
    let mut at = vec![(0, 0..20)];
    at.extend((1..8).map(|y| (y, 0..1)));
    let (c, _) = lands(&at, true);
    assert_eq!((c.len(), c[0].cx, c[0].cy), (1, 7.0, 0.0));
}

/// Protects: continents are ranked by cell count with 1-based ids, carry the
/// exact bounding box and centroid of the fixture's landmass, and `min_cells`
/// only filters (never re-ranks or renames).
#[test]
fn civ_continents_ranks_by_area_and_reports_a_real_boundary() {
    let (field, gw, gh) = three_landmass_world();
    let lq = build_landmass_quality(&field, None, gw, gh, 0.5, false);
    assert_eq!(lq.count, 3, "the fixture really does have three separate landmasses");

    let all = civ_continents(&lq, gw, gh, 1, None);
    assert_eq!(all.len(), 3);
    assert_eq!(all.iter().map(|c| c.id).collect::<Vec<_>>(), [1, 2, 3], "ids are 1-based rank");
    assert_eq!(all.iter().map(|c| c.cells).collect::<Vec<_>>(), [20, 9, 2], "largest first");
    // The bounding box is the one the fixture drew, not an approximation.
    let biggest = &all[0];
    assert_eq!((biggest.min_x, biggest.min_y, biggest.max_x, biggest.max_y), (0, 0, 4, 3));
    assert_eq!((biggest.cx, biggest.cy), (2.0, 1.5), "centroid of a filled 5x4 block");
    assert_eq!((all[1].min_x, all[1].min_y, all[1].max_x, all[1].max_y), (7, 0, 9, 2));
    assert!(all.iter().all(|c| !c.name.is_empty()), "every continent is named");
    assert_eq!(all.iter().map(|c| c.faction).collect::<Vec<_>>(), [0, 0, 0], "no territory supplied");

    // `min_cells` is a floor on what is listed, and re-ranks nothing.
    let big = civ_continents(&lq, gw, gh, 5, None);
    assert_eq!(big.len(), 2);
    assert_eq!(big[0].cells, 20);
    assert_eq!(big[1].cells, 9);
    assert_eq!(big[0].name, all[0].name, "the same landmass keeps the same name");
}

/// Protects: the faction reported for a landmass is the plurality holder of its
/// cells (0 when unclaimed), and naming is deterministic so a stored
/// knowledge-link label stays meaningful.
#[test]
fn civ_continents_names_a_landmass_in_its_plurality_factions_culture() {
    let (field, gw, gh) = three_landmass_world();
    let lq = build_landmass_quality(&field, None, gw, gh, 0.5, false);
    // Faction 3 holds most of the big landmass, faction 2 a minority of it.
    let mut territory = vec![0i32; gw * gh];
    for y in 0..4 {
        for x in 0..5 {
            territory[y * gw + x] = if x < 2 { 2 } else { 3 };
        }
    }
    let c = civ_continents(&lq, gw, gh, 1, Some(&territory));
    assert_eq!(c[0].faction, 3, "12 cells beats 8");
    assert_eq!(c[1].faction, 0, "an unclaimed landmass reports no faction");

    // Naming is deterministic: the same inputs produce the same names,
    // which is what makes a knowledge link's stored label meaningful.
    let again = civ_continents(&lq, gw, gh, 1, Some(&territory));
    assert_eq!(c.iter().map(|x| x.name.clone()).collect::<Vec<_>>(), again.iter().map(|x| x.name.clone()).collect::<Vec<_>>());
}

/// Protects: Ruling FZ: a landmass whose plurality faction holds a registered name style is named by that
/// style's `[Continents]` template (a literal template and a literal stem), a landmass no faction holds takes
/// the world default style when one is given, and with no style the names are the built-in ones unchanged.
#[test]
fn civ_continents_name_a_landmass_in_the_plurality_factions_style() {
    let (field, gw, gh) = three_landmass_world();
    let lq = build_landmass_quality(&field, None, gw, gh, 0.5, false);
    let territory = plurality_territory(gw, gh);
    let parse = |csv: &str| name_style::parse_style_csv(csv).style.expect("a style");
    let key = name_style::register_style(parse("Name style,CT
Syllables,1,1
[Settlements]
Start
zo
[Continents]
Template,Weight
Land of {name},1
"));
    let dflt = parse("Name style,Def
Syllables,1,1
[Settlements]
Start
qu
[Continents]
Template,Weight
Isle {name},1
");
    let mut cultures: Vec<&str> = vec!["common"; 4];
    cultures[3] = key.as_str();
    let plain = civ_continents_with_cultures(&lq, gw, gh, 1, Some(&territory), &["common", "common", "common", "common"]);
    let styled = civ_continents_with_styles(&lq, gw, gh, 1, Some(&territory), &cultures, Some(&dflt));
    assert_eq!(styled[0].faction, 3);
    assert_eq!(styled[0].name, "Land of Zo", "faction 3's style names the landmass it holds");
    assert_eq!(styled[1].faction, 0);
    assert_eq!(styled[1].name, "Isle Qu", "the unclaimed landmass takes the world default");
    let none = civ_continents_with_styles(&lq, gw, gh, 1, Some(&territory), &["common", "common", "common", "common"], None);
    assert_eq!(plain.iter().map(|c| c.name.clone()).collect::<Vec<_>>(), none.iter().map(|c| c.name.clone()).collect::<Vec<_>>(), "no style anywhere is the built-in function");
}

/// The pre-roster naming, re-derived independently: every landmass named
/// in `civ_default_culture(faction.max(1))`, one shared stream. The
/// oracle the roster path must equal whenever the roster is unedited.
fn continent_names_before_the_roster(factions: &[i32]) -> Vec<String> {
    let mut rng = civ_continent_name_rng();
    let mut seen = std::collections::BTreeSet::new();
    factions
        .iter()
        .map(|&f| {
            let stem = crate::naming::civ_settle_name_bounded(&mut rng, f.max(1), &mut seen);
            crate::naming::decorate(&stem, crate::naming::FeatureKind::Continent, &mut rng)
        })
        .collect()
}

/// Big landmass: faction 3 holds 12 cells, faction 2 holds 8.
fn plurality_territory(gw: usize, gh: usize) -> Vec<i32> {
    let mut territory = vec![0i32; gw * gh];
    for y in 0..4 {
        for x in 0..5 {
            territory[y * gw + x] = if x < 2 { 2 } else { 3 };
        }
    }
    territory
}

/// The culture key of each of the eight default factions, in faction order: the
/// roster an unedited editor would hold. The tests edit one entry at a time
/// against it.
fn default_roster_cultures() -> Vec<&'static str> {
    (0..8).map(|i| civ_default_culture(i).key).collect()
}

/// The continent names of `c`, in rank order, for comparing whole result sets.
fn names(c: &[Continent]) -> Vec<String> {
    c.iter().map(|x| x.name.clone()).collect()
}

/// Protects: threading an unedited roster through continent naming changes no
/// name: it equals the independent pre-roster oracle, the no-roster path, and a
/// literal pin.
#[test]
fn an_unedited_roster_names_continents_exactly_as_before() {
    let (field, gw, gh) = three_landmass_world();
    let lq = build_landmass_quality(&field, None, gw, gh, 0.5, false);
    let territory = plurality_territory(gw, gh);
    let cul = default_roster_cultures();
    let with = civ_continents_with_cultures(&lq, gw, gh, 1, Some(&territory), &cul);
    assert_eq!(with.iter().map(|c| c.faction).collect::<Vec<_>>(), [3, 0, 0]);
    assert_eq!(names(&with), continent_names_before_the_roster(&[3, 0, 0]));
    assert_eq!(names(&with), names(&civ_continents(&lq, gw, gh, 1, Some(&territory))), "no roster == unedited roster");
    // Literal pin -- see the constant for where it came from.
    assert_eq!(names(&with), CONTINENT_NAMES_PLURALITY_FIXTURE);
}

/// Captured 2026-09-24 from `continent_names_before_the_roster(&[3, 0, 0])`
/// (the pre-roster algorithm) on the fixture above. Faction 3's default
/// is `desert` (`-march`); the unowned two are `imperial`.
const CONTINENT_NAMES_PLURALITY_FIXTURE: [&str; 3] =
    ["Abedsahmarch", "The Junquinluccasum Reach", "Sevmarcvaldomcastra"];

/// Protects: editing the culture of the faction that dominates a landmass renames
/// that continent from the edited culture's pool, while editing a minority
/// holder moves nothing.
#[test]
fn an_edited_dominant_faction_culture_renames_its_continent() {
    let (field, gw, gh) = three_landmass_world();
    let lq = build_landmass_quality(&field, None, gw, gh, 0.5, false);
    let territory = plurality_territory(gw, gh);
    let before = civ_continents_with_cultures(&lq, gw, gh, 1, Some(&territory), &default_roster_cultures());
    let mut cul = default_roster_cultures();
    assert_eq!(cul[3], "desert", "the fixture edits away from faction 3's real default");
    cul[3] = "maritime";
    let after = civ_continents_with_cultures(&lq, gw, gh, 1, Some(&territory), &cul);
    assert_ne!(after[0].name, before[0].name, "faction 3 holds the big landmass");
    // And the name is drawn from the edited culture, not merely different.
    let mut rng = civ_continent_name_rng();
    let stem = crate::naming::civ_settle_name_bounded_in(&mut rng, civ_culture_by_key("maritime"), &mut Default::default());
    assert_eq!(after[0].name, crate::naming::decorate(&stem, crate::naming::FeatureKind::Continent, &mut rng));

    // Editing the minority holder (faction 2) moves nothing.
    let mut minority = default_roster_cultures();
    minority[2] = "maritime";
    assert_eq!(names(&civ_continents_with_cultures(&lq, gw, gh, 1, Some(&territory), &minority)), names(&before));
}

/// Protects: an unowned landmass is named from the default culture, not from
/// faction 1's (the old `faction.max(1)` fallback), so editing faction 1 does
/// not rename it.
#[test]
fn an_unowned_continent_keeps_the_default_culture_whatever_faction_1_says() {
    let (field, gw, gh) = three_landmass_world();
    let lq = build_landmass_quality(&field, None, gw, gh, 0.5, false);
    let before = civ_continents_with_cultures(&lq, gw, gh, 1, None, &default_roster_cultures());
    // Every landmass unowned; faction 1's culture is the tempting wrong
    // fallback (it was `faction.max(1)`), so edit exactly that.
    let mut cul = default_roster_cultures();
    assert_eq!(cul[1], "imperial");
    cul[1] = "highland";
    let after = civ_continents_with_cultures(&lq, gw, gh, 1, None, &cul);
    assert_eq!(after.iter().map(|c| c.faction).collect::<Vec<_>>(), [0, 0, 0]);
    assert_eq!(names(&after), names(&before));
    assert_eq!(names(&after), continent_names_before_the_roster(&[0, 0, 0]));
}

/// Protects: when two factions hold equally many cells of a landmass the lowest
/// faction id names it, so the result does not depend on iteration order.
#[test]
fn a_tied_landmass_is_named_by_the_lowest_faction_id() {
    let (field, gw, gh) = three_landmass_world();
    let lq = build_landmass_quality(&field, None, gw, gh, 0.5, false);
    // 10 cells each: faction 5 on the left half, faction 4 on the right.
    let mut territory = vec![0i32; gw * gh];
    for y in 0..4 {
        for x in 0..5 {
            territory[y * gw + x] = if y < 2 { 5 } else { 4 };
        }
    }
    let base = civ_continents_with_cultures(&lq, gw, gh, 1, Some(&territory), &default_roster_cultures());
    assert_eq!(base[0].faction, 4);
    let mut edit4 = default_roster_cultures();
    edit4[4] = if edit4[4] == "maritime" { "desert" } else { "maritime" };
    let mut edit5 = default_roster_cultures();
    edit5[5] = if edit5[5] == "maritime" { "desert" } else { "maritime" };
    assert_ne!(civ_continents_with_cultures(&lq, gw, gh, 1, Some(&territory), &edit4)[0].name, base[0].name);
    assert_eq!(civ_continents_with_cultures(&lq, gw, gh, 1, Some(&territory), &edit5)[0].name, base[0].name);
}

/// Protects: found by the first real end-to-end run, not by reasoning: naming
/// continents from `civ_name_rng` gave continent 1 and settlement 1 the
/// same name in every world, because that stream's seed is a fixed
/// reference quirk and both were drawing its first value.
#[test]
fn a_continent_is_not_named_after_the_first_settlement() {
    // Protects: continent naming draws from its own stream, so continent 1 does not
    //   share its name with settlement 1, which a shared fixed-seed stream once
    //   caused in every world.
    let (field, gw, gh) = three_landmass_world();
    let lq = build_landmass_quality(&field, None, gw, gh, 0.5, false);
    let continents = civ_continents(&lq, gw, gh, 1, None);
    let first_settlement_name = civ_settle_name(&mut civ_name_rng(), civ_default_culture(1));
    assert_ne!(continents[0].name, first_settlement_name);
    assert_eq!(
        continents[0].name,
        civ_settle_name(&mut civ_continent_name_rng(), civ_default_culture(1)),
        "and it does come from the continent stream, so this is a different start rather than a different scheme"
    );
}

/// Sixteen placements, faction ids `0..8` twice over, so every default
/// culture and the wrap past `CIV_CULTURES.len()` (faction 7) are named.
fn naming_fixture() -> Vec<SettlementPlacement> {
    (0..16)
        .map(|i| SettlementPlacement {
            x: i,
            y: 0,
            suit: 0.5,
            faction: (i % 8) as i32,
            capital: false,
            kind: SettlementKind::Town,
            coastal: false,
        })
        .collect()
}

/// Protects: audit 2026-09-24 Part 1 A2: a roster nobody edited must name exactly
/// as no roster does, or every naming golden would move the day the
/// roster is threaded in.
#[test]
fn an_unedited_roster_names_exactly_as_no_roster() {
    // Protects: settlement naming with the default eight-culture roster is identical
    //   to naming with no roster, so threading the roster in moves no naming golden.
    let placements = naming_fixture();
    let defaults: Vec<&str> = (0..8).map(|f| civ_default_culture(f).key).collect();
    let bare = name_and_populate_settlements_with_rng(&placements, &mut civ_name_rng(), &[]);
    let rostered = name_and_populate_settlements_with_rng(&placements, &mut civ_name_rng(), &defaults);
    assert_eq!(bare, rostered);
    assert_eq!(bare, name_and_populate_settlements(&placements));
}

/// Protects: the defect itself: the reference names from the *editable*
/// `civFactionCulture[faction]` (v2.10 20718), so reassigning faction 1
/// from `imperial` to `desert` must move faction 1's names into the
/// desert pool -- and nothing else, since a name draws `1 + n + 1`
/// values whatever the culture, so every later name and population on
/// the shared stream is untouched.
#[test]
fn an_edited_faction_culture_renames_that_faction_only() {
    // Protects: reassigning one faction's culture moves only that faction's names
    //   into the new pool; populations and every other faction's names stay put
    //   because the draw count per name is culture-independent.
    let placements = naming_fixture();
    let bare = name_and_populate_settlements_with_rng(&placements, &mut civ_name_rng(), &[]);
    let mut edited: Vec<&str> = (0..8).map(|f| civ_default_culture(f).key).collect();
    assert_eq!(edited[1], "imperial", "the fixture's premise: faction 1 defaults to imperial");
    edited[1] = "desert";
    let renamed = name_and_populate_settlements_with_rng(&placements, &mut civ_name_rng(), &edited);
    // Literal suffix lists, not a read of `CIV_CULTURES`: the pools are
    // what this pins.
    let desert_sfx = ["abad", "sar", "ir", "oasis", "dune", "well", "rest", "march", "gate", "span"];
    let imperial_sfx = ["ium", "ora", "ara", "um", "opolis", "ica", "iana", "forum", "portus", "castra"];
    for (b, r) in bare.iter().zip(renamed.iter()) {
        assert_eq!(b.pop, r.pop, "population draws must not shift");
        if b.placement.faction == 1 {
            assert_ne!(b.name, r.name);
            assert!(imperial_sfx.iter().any(|s| b.name.ends_with(s)), "{} is not imperial", b.name);
            assert!(desert_sfx.iter().any(|s| r.name.ends_with(s)), "{} is not desert", r.name);
        } else {
            assert_eq!(b.name, r.name, "faction {} was not edited", b.placement.faction);
        }
    }
}

/// Protects: an unknown culture key, a faction past the end of the list and an
/// empty list each fall back as the reference's `_civCultureByKey` and the
/// default roster would.
#[test]
fn faction_culture_falls_back_like_the_reference_and_the_roster() {
    // `_civCultureByKey`'s own fallback for an unknown key.
    assert_eq!(civ_faction_culture(&["common", "no_such_culture"], 1).key, "common");
    // No entry for the faction: the default the roster would have seeded.
    assert_eq!(civ_faction_culture(&["common"], 3).key, "desert");
    assert_eq!(civ_faction_culture(&[], 1).key, "imperial");
    assert_eq!(civ_faction_culture(&["common", "maritime"], 1).key, "maritime");
}

/// Protects: a world with no land produces no continents (an empty list, not a
/// panic or a phantom entry).
#[test]
fn an_all_ocean_world_has_no_continents() {
    let field = vec![0.0f32; 64];
    let lq = build_landmass_quality(&field, None, 8, 8, 0.5, false);
    assert_eq!(lq.count, 0);
    assert!(civ_continents(&lq, 8, 8, 1, None).is_empty());
}

/// Protects: land labelling is 4-connected: cells sharing a side are one component, two
/// touching only at a corner are two, unlike the 8-connected fill in
/// `build_landmass_quality` (which is why that fill is not reused here).
#[test]
fn label_land_components_joins_sides_and_never_corners() {
    // 3x3 at sea 0.5, land 0.9: (field, the second land cell, its component).
    for (field, second, comp) in [
        ([0.9f32, 0.9, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1, 0.1], 1, 0),
        ([0.9, 0.1, 0.1, 0.1, 0.9, 0.1, 0.1, 0.1, 0.1], 4, 1),
    ] {
        let got = label_land_components(&field, 3, 3, 0.5, false);
        assert_eq!((got[0], got[second]), (0, comp), "land at 0 and {second}");
    }
}

/// Protects: a site on dry land is returned unchanged (no ring search starts), and one on
/// a wet cell moves to the nearest dry cell of the outward ring search.
#[test]
fn civ_snap_land_keeps_a_dry_site_and_moves_a_wet_one_to_the_nearest_dry_ring() {
    let mut wet = vec![0.1f32; 9];
    wet[2 * 3 + 1] = 0.9; // the only dry cell, one ring out from the centre
    for (field, want) in [(vec![0.9f32; 9], (1, 1)), (wet, (1, 2))] {
        let got = civ_snap_land(1, 1, 6, &field, &[0u8; 9], &[0f32; 9], 3, 3, 0.5);
        assert_eq!(got, Some(want), "{field:?}");
    }
}

/// Protects: [`place_settlements`] is kept as the pre-snap reference and has no
/// caller (see its own doc). A reference nothing exercises rots, so this
/// pins the one claim that makes it worth keeping: on a world where the
/// snap can do nothing, the two functions agree exactly.
///
/// All-land, no water bodies, no river flow -- so
/// `civ_snap_to_water_edge` finds no waterish cell and returns `None`
/// for every candidate, and `civ_is_coastal` is false everywhere, which
/// collapses the deliberate "coastal from the FINAL position" departure
/// documented on `place_settlements_with_water_edge_snap`. Any behavioural
/// drift between the two outside the snap itself breaks this.
#[test]
fn place_settlements_is_the_pre_snap_half_of_the_snapping_placer() {
    // Protects: the retained pre-snap `place_settlements` and
    //   `place_settlements_with_water_edge_snap` agree exactly on a world where the
    //   snap can do nothing, so the unused reference cannot rot unnoticed.
    /// Width of the all-land comparison grid, in cells; judgement, source not recorded (small enough to run fast, large enough for eight spread seeds).
    const GW: usize = 24;
    /// Height of the all-land comparison grid, in cells; same judgement as `GW`.
    const GH: usize = 24;
    let n = GW * GH;

    // Dry everywhere (sea = 0.4), no water bodies, no lakes.
    let field = vec![0.7f32; n];
    let wb = vec![0u8; n];
    let lake_fill = vec![0f32; n];
    // No flood, no river: the snap has nothing to snap to.
    let flood = vec![0f32; n];
    let flow = vec![0f32; n];

    // A deterministic, non-uniform suitability so ranks, tiers and the
    // coast-swap tie-breaks all have something to discriminate on.
    let mut suit = vec![0f32; n];
    for y in 0..GH {
        for x in 0..GW {
            suit[y * GW + x] = (((x * 7 + y * 13) % 23) as f32) / 23.0;
        }
    }

    let seeds: Vec<SettlementSeed> = (0..8)
        .map(|k| {
            let x = 2 + k * 2;
            let y = 3 + (k * 5) % 17;
            SettlementSeed { x, y, score: suit[y * GW + x] }
        })
        .collect();

    let plain = place_settlements(&seeds, &suit, &field, &wb, &lake_fill, GW, GH, 0.4, false, 3);
    let snapped = place_settlements_with_water_edge_snap(
        &seeds, &suit, &field, &wb, &lake_fill, GW, GH, 0.4, false, 3, &flood, &flow, 1e9,
        GW as f64,
    );

    assert!(
        !plain.is_empty(),
        "fixture placed nothing -- the comparison below would be vacuous"
    );
    assert_eq!(
        plain, snapped,
        "place_settlements must stay the exact pre-snap half of              place_settlements_with_water_edge_snap on a world with no water              for the snap to reach"
    );
}

// civ_snap_to_water_edge golden fixtures -- extracted from the real
// reference (`reference/Cartalith Gen1 v2.10.html` line 20787,
// `_civSnapToWaterEdge`) via a small transient Node harness that
// copies the function body verbatim and drives it against these exact
// hand-built 9x9 grids (harness itself not checked in, per this
// project's own convention -- see `PARITY_TESTING.md`). All six cases
// share `gw=gh=9`, `sea=0.4`, `mapWidthKm=9` (-> `cell_km=1.0`, so
// `SETTLE_WATER_SNAP_KM=12` gives `max_r=12`, effectively unclipped on
// a 9x9 grid).
/// The shared 9x9 grid for the `civ_snap_to_water_edge` golden cases: dry land
/// (0.6) everywhere except an ocean column at x = 0 (field 0.1, water-body flag 1).
/// Returns `(field, water_body)`.
fn water_snap_fixture_field_wb() -> (Vec<f32>, Vec<u8>) {
    let mut field = vec![0.6f32; 81];
    let mut wb = vec![0u8; 81];
    for y in 0..9 {
        field[y * 9] = 0.1; // ocean column x=0
        wb[y * 9] = 1;
    }
    (field, wb)
}

/// Protects: reference case A's three queries, checked against the extracted JS. The
/// scan (rows then columns, ties inside 0.5 cells kept by the first found) is
/// load-bearing: from (8,4) it lands on (1,2), distance 7.28, not on the nearer (1,4),
/// because the row scan walks (1,2) and (1,3) into the tie window before it reaches row 4
/// and nothing displaces them without a suitability. A site already on the water returns
/// `None`, so a repeat call cannot walk it along the shore.
#[test]
fn civ_snap_to_water_edge_picks_the_references_edge_cell_without_a_suitability() {
    let (field, wb) = water_snap_fixture_field_wb();
    let lake_fill = vec![0f32; 81];
    for (x, want) in [(4, Some((1, 4))), (1, None), (8, Some((1, 2)))] {
        let got = civ_snap_to_water_edge(
            x, 4, &field, &wb, &lake_fill, None, None, 0.0, 9, 9, 0.4, None, 12.0, 1.0, 0.80,
        );
        assert_eq!(got, want, "from ({x}, 4)");
    }
}

/// Protects: the snap is a bounded trade. The edge cell (1,4) must score at least the
/// tolerance fraction of the site's own 1.0, else the site stays (`None`); the sea-near
/// branch's wider distance and looser tolerance do not make it unconditional.
#[test]
fn civ_snap_to_water_edge_moves_only_within_the_suitability_tolerance() {
    let (field, wb) = water_snap_fixture_field_wb();
    let lake_fill = vec![0f32; 81];
    // (reference case, the edge cell's score, distance budget in km, tolerance, result)
    for (case, edge, max_km, tolerance, want) in [
        ("B", 0.1f32, 12.0, 0.80, None),
        ("F", 0.9, 12.0, 0.80, Some((1, 4))),
        ("E", 0.5, 30.0, SETTLE_COAST_SWAP_TOLERANCE, None), // 0.5 < 0.60
    ] {
        let mut suit = vec![0.5f32; 81];
        suit[4 * 9 + 4] = 1.0;
        suit[4 * 9 + 1] = edge;
        let got = civ_snap_to_water_edge(
            4, 4, &field, &wb, &lake_fill, None, None, 0.0, 9, 9, 0.4, Some(&suit), max_km, 1.0, tolerance,
        );
        assert_eq!(got, want, "reference case {case}");
    }
}

/// Protects: reference case C: with no ocean, a high-flow river column counts as
/// water and the snap lands where the reference's scan order does, (4, 3),
/// including its river-next-to-river quirk.
#[test]
fn civ_snap_to_water_edge_matches_reference_river_edge_snap() {
    // Reference case C: no ocean at all -- a high-flow column at x=5
    // (flow=50, flowThresh=10) is the only water. `habitable()` does
    // NOT itself exclude river cells (only sea/lake), so a river cell
    // adjacent to another river cell in the same column also counts
    // as "on edge" -- a real reference quirk this port reproduces
    // rather than "fixes", since fixing it would diverge from the
    // reference's own extracted behaviour. The winner is (4,3), not
    // the Euclidean-nearest (4,4) (d=2.0 vs d=2.236), for the same
    // scan-order tie-break reason as the far-side case above.
    let mut field = vec![0.6f32; 81];
    let wb = vec![0u8; 81];
    let lake_fill = vec![0f32; 81];
    let mut flow = vec![1f32; 81];
    for y in 0..9 {
        flow[y * 9 + 5] = 50.0;
    }
    field.fill(0.6); // no ocean anywhere in this fixture
    let got = civ_snap_to_water_edge(
        2,
        4,
        &field,
        &wb,
        &lake_fill,
        None,
        Some(&flow),
        10.0,
        9,
        9,
        0.4,
        None,
        12.0,
        1.0,
        0.80,
    );
    assert_eq!(got, Some((4, 3)));
}

/// Protects: reference case D: when every dry shore cell is above the flood-safe
/// level no edge is valid and the snap returns `None` rather than reaching
/// further.
#[test]
fn civ_snap_to_water_edge_flood_zone_blocks_the_only_reachable_edge() {
    // Reference case D: the ocean's only dry, adjacent column (x=1)
    // is entirely flooded (flood>SETTLE_FLOOD_SAFE), so no habitable
    // water-edge cell exists anywhere in reach -- the reference
    // returns None here too (a flooded shore is not a valid landing
    // even though water is close), not "push one cell further" --
    // there is no further cell that is both dry and adjacent to real
    // water in this fixture's straight coastline.
    let (field, wb) = water_snap_fixture_field_wb();
    let lake_fill = vec![0f32; 81];
    let mut flood = vec![0f32; 81];
    for y in 0..9 {
        flood[y * 9 + 1] = 0.9;
    }
    let got = civ_snap_to_water_edge(
        4,
        4,
        &field,
        &wb,
        &lake_fill,
        Some(&flood),
        None,
        0.0,
        9,
        9,
        0.4,
        None,
        12.0,
        1.0,
        0.80,
    );
    assert_eq!(got, None);
}

/// Protects: a landmass with a single candidate gets one faction and that
/// candidate is its capital, whatever the faction count.
#[test]
fn assign_landmass_factions_single_candidate_landmass_is_its_own_capital() {
    let candidates = vec![SettlementCandidate {
        x: 0,
        y: 0,
        suit: 0.8,
        cont_id: 0,
    }];
    let (faction_of, capital_of) = assign_landmass_factions(&candidates, 6);
    // n=1 candidate caps seats at 1 regardless of factionCount, so this stays
    // a single-seat landmass: one faction, the sole candidate is its capital.
    assert_eq!(faction_of, vec![1]);
    assert_eq!(capital_of, vec![true]);
}

/// Protects: Ruling HK: a faction count of 0 leaves every candidate loose (`0`) and no capital,
/// while 1 still claims the lot. MUTATION: delete the `faction_count <= 0` early return and the
/// `.max(1)` below seeds faction 1 over everything.
#[test]
fn assign_landmass_factions_zero_claims_nothing() {
    let c = vec![
        SettlementCandidate { x: 0, y: 0, suit: 0.8, cont_id: 0 },
        SettlementCandidate { x: 5, y: 5, suit: 0.7, cont_id: 1 },
    ];
    assert_eq!(assign_landmass_factions(&c, 0), (vec![0, 0], vec![false, false]));
    assert_eq!(assign_landmass_factions(&c, 1).0, vec![1, 1]);
}

/// Protects: two landmasses never share a primary faction id, and each one's sole
/// candidate is its capital.
#[test]
fn assign_landmass_factions_two_landmasses_get_distinct_primary_ids() {
    let candidates = vec![
        SettlementCandidate {
            x: 0,
            y: 0,
            suit: 0.8,
            cont_id: 0,
        },
        SettlementCandidate {
            x: 5,
            y: 5,
            suit: 0.7,
            cont_id: 1,
        },
    ];
    let (faction_of, capital_of) = assign_landmass_factions(&candidates, 6);
    assert_ne!(
        faction_of[0], faction_of[1],
        "distinct landmasses get distinct faction ids"
    );
    assert!(
        capital_of[0] && capital_of[1],
        "each landmass's sole candidate is its own capital"
    );
}

/// Protects: RX-08, the travel-cost slope across the seam of a whole-world map. A 4 x 1 row with a cliff between its
/// last and first columns: with `wrap` both are steep, by the same central difference as the columns inside, so
/// their cost is `1 + 50 * ((0.9 - 0.5) / 2)^2 = 3`; without it neither sees the cliff.
/// MUTATION: `else if wrap` made `else if false` in either arm turns this red.
#[test]
fn the_travel_cost_slope_crosses_the_seam_only_with_wrap() {
    let field = [0.9f32, 0.9, 0.5, 0.5];
    let on = build_travel_cost(&field, 4, 1, 0.2, true);
    let off = build_travel_cost(&field, 4, 1, 0.2, false);
    assert!(on.iter().all(|c| (c - 3.0).abs() < 1e-5), "{on:?}");
    assert_eq!((off[0], off[3]), (1.0, 1.0));
    assert_eq!(on[1..3], off[1..3], "inside the map nothing moves");
}

/// Protects: water cells cost infinity and flat land costs exactly 1.0 (no slope
/// term), the two ends of the travel-cost surface.
#[test]
fn build_travel_cost_water_is_infinite_land_is_finite() {
    // 3x3, sea=0.5: row 0 water, rows 1-2 land, all flat (no slope term).
    let field = vec![0.1, 0.1, 0.1, 0.8, 0.8, 0.8, 0.8, 0.8, 0.8];
    let cost = build_travel_cost(&field, 3, 3, 0.5, false);
    assert!(cost[0].is_infinite() && cost[1].is_infinite() && cost[2].is_infinite());
    // Cell 7 (row2,col1): all 4 neighbours (row1/row2, clamped at the
    // bottom edge) are the same flat 0.8 land value, so it's the one
    // interior cell with genuinely zero slope -- cell 4 sits directly
    // on the water/land boundary and picks up a real slope term from
    // its water neighbour, which is correct algorithm behaviour, not
    // a bug (verified by hand before writing this fixture).
    assert!(
        (cost[7] - 1.0).abs() < 1e-6,
        "flat land cost should be exactly 1.0, got {}",
        cost[7]
    );
}

/// Protects: on flat unit cost an orthogonal step costs 1 and a diagonal sqrt(2),
/// and `want_prev: false` returns an empty `prev` while leaving `dist`
/// bit-identical.
#[test]
fn road_dijkstra_flat_grid_diagonal_uses_sqrt2() {
    // 3x3 flat land, cost=1 everywhere. Source at (0,0).
    let cost = vec![1.0f32; 9];
    let (dist, no_prev) = road_dijkstra(&cost, 3, 3, 0, 0, false, None, false);
    // R7's whole claim, asserted rather than argued: `prev` is written
    // and never read inside `road_dijkstra`, so not building it returns
    // an empty `Vec` and leaves `dist` bit-for-bit identical.
    assert!(no_prev.is_empty(), "want_prev: false must return an empty prev");
    let (dist_with_prev, prev) = road_dijkstra(&cost, 3, 3, 0, 0, false, None, true);
    assert_eq!(dist, dist_with_prev, "want_prev must not perturb dist");
    assert_eq!(prev.len(), 9, "want_prev: true still builds the whole prev grid");
    assert!((dist[0] - 0.0).abs() < 1e-6, "source distance should be 0");
    assert!(
        (dist[1] - 1.0).abs() < 1e-5,
        "orthogonal step should cost 1.0, got {}",
        dist[1]
    );
    let sq2 = std::f64::consts::SQRT_2 as f32;
    assert!(
        (dist[4] - sq2).abs() < 1e-4,
        "diagonal step should cost sqrt(2), got {}",
        dist[4]
    );
}

/// Protects: a cell behind an infinite-cost barrier stays at infinite distance
/// with predecessor -1; the search never tunnels through water.
#[test]
fn road_dijkstra_impassable_water_stays_unreachable() {
    // 1x3 strip, middle cell impassable -> the far end is unreachable from the source.
    let cost = vec![1.0f32, f32::INFINITY, 1.0f32];
    let (dist, prev) = road_dijkstra(&cost, 3, 1, 0, 0, false, None, true);
    assert!((dist[0] - 0.0).abs() < 1e-6);
    assert!(
        dist[2].is_infinite(),
        "cell past an infinite-cost barrier should stay unreachable"
    );
    assert_eq!(prev[2], -1);
}

/// `road_dijkstra` exactly as it stood before the v1.71 multi-source
/// form was ported (`git show 7521c64:cartalith-native/crates/cartalith-civ/src/lib.rs`),
/// copied verbatim so the scalar callers are compared against the code
/// they used to run, not against the refactor itself.
#[allow(clippy::too_many_arguments)]
fn road_dijkstra_at_head(
    cost: &[f32],
    gw: usize,
    gh: usize,
    sx: usize,
    sy: usize,
    world: bool,
    edge_cost: Option<&(dyn Fn(usize, usize, isize, isize) -> f64 + Sync)>,
    want_prev: bool,
) -> (Vec<f32>, Vec<i32>) {
    // Bit-identical to the reference's own literal `1.4142135623730951`
    // (both parse to the same nearest f64) -- named per clippy's
    // approx_constant lint rather than kept as a literal.
    const SQ2: f64 = std::f64::consts::SQRT_2;
    let n = gw * gh;
    let mut dist = vec![f32::INFINITY; n];
    let mut prev = if want_prev { vec![-1i32; n] } else { Vec::new() };
    let mut heap = JsMinHeap::<f64, usize>::with_capacity(n);
    let si = sy * gw + sx;
    dist[si] = 0.0;
    heap.push(0.0, si);
    let mut visited = vec![false; n];
    while heap.size() > 0 {
        let i = heap.pop();
        if visited[i] {
            continue;
        }
        visited[i] = true;
        let d = dist[i] as f64;
        if d.is_infinite() {
            break;
        }
        let x = (i % gw) as isize;
        let y = (i / gw) as isize;
        for dy in -1isize..=1 {
            for dx in -1isize..=1 {
                if dx == 0 && dy == 0 {
                    continue;
                }
                let nx = if world {
                    (((x + dx) % gw as isize) + gw as isize) % gw as isize
                } else {
                    let v = x + dx;
                    if v < 0 || v >= gw as isize {
                        continue;
                    }
                    v
                };
                let ny = y + dy;
                if ny < 0 || ny >= gh as isize {
                    continue;
                }
                let j = ny as usize * gw + nx as usize;
                let step = match edge_cost {
                    Some(f) => f(i, j, dx, dy),
                    None => {
                        (if dx != 0 && dy != 0 { SQ2 } else { 1.0 }) * 0.5 * (cost[i] as f64 + cost[j] as f64)
                    }
                };
                let nd = d + step;
                if nd < dist[j] as f64 {
                    dist[j] = nd as f32;
                    if want_prev {
                        prev[j] = i as i32;
                    }
                    heap.push(nd, j);
                }
            }
        }
    }
    (dist, prev)
}

/// A cost grid with plenty of exact ties (quantised to 1/8) and an
/// impassable band, so the heap's tie order is exercised.
fn tie_heavy_cost(gw: usize, gh: usize) -> Vec<f32> {
    (0..gw * gh)
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            if x == gw / 2 && y % 5 != 0 {
                f32::INFINITY
            } else {
                1.0 + ((x * 7 + y * 13) % 5) as f32 / 8.0
            }
        })
        .collect()
}

/// Protects: every existing scalar caller of `road_dijkstra` is unaffected by the
/// multi-source port: across sources, wrap on/off, `want_prev` on/off
/// and a directional `edge_cost`, the new path returns `dist` and `prev`
/// bit-identical to the pre-change function.
#[test]
fn road_dijkstra_single_source_list_is_the_scalar_form() {
    // Protects: across sources, wrap on/off, `want_prev` on/off and a directional
    //   edge cost, the scalar `road_dijkstra`, the one-element `road_dijkstra_multi`
    //   and the pre-change copy return bit-identical `dist` and `prev`.
    let (gw, gh) = (23, 17);
    let cost = tie_heavy_cost(gw, gh);
    let skew = |i: usize, j: usize, dx: isize, _dy: isize| -> f64 {
        0.5 * (cost[i] as f64 + cost[j] as f64) * if dx > 0 { 1.25 } else { 0.875 }
    };
    let mut compared = 0;
    for &(sx, sy) in &[(0, 0), (5, 3), (22, 16), (11, 8), (12, 0)] {
        for world in [false, true] {
            for want_prev in [false, true] {
                for ec in [None, Some(&skew as &(dyn Fn(usize, usize, isize, isize) -> f64 + Sync))] {
                    let (d0, p0) = road_dijkstra_at_head(&cost, gw, gh, sx, sy, world, ec, want_prev);
                    let (d1, p1) = road_dijkstra(&cost, gw, gh, sx, sy, world, ec, want_prev);
                    let (d2, p2) = road_dijkstra_multi(&cost, gw, gh, &[sy * gw + sx], world, ec, want_prev, None);
                    let bits = |d: &[f32]| d.iter().map(|v| v.to_bits()).collect::<Vec<_>>();
                    assert_eq!(bits(&d0), bits(&d1));
                    assert_eq!(bits(&d0), bits(&d2));
                    assert_eq!(p0, p1);
                    assert_eq!(p0, p2);
                    compared += 1;
                }
            }
        }
    }
    assert_eq!(compared, 40);
}

/// Protects: several sources: every cell's distance is the minimum over the
/// single-source runs (the nearest source wins), each source sits at 0
/// with no predecessor, and walking `prev` from any reachable cell ends
/// on the source nearest to it.
#[test]
fn road_dijkstra_multi_finds_the_nearest_of_several_sources() {
    // Protects: with several sources every cell's distance is the minimum over the
    //   single-source runs, each source sits at 0 with no predecessor, `prev` walks
    //   end on the nearest source, and a repeated source changes nothing.
    let (gw, gh) = (23, 17);
    let cost = tie_heavy_cost(gw, gh);
    let srcs = [2 * gw + 2, 14 * gw + 20, 8 * gw + 6];
    let (dist, prev) = road_dijkstra_multi(&cost, gw, gh, &srcs, false, None, true, None);
    let singles: Vec<Vec<f32>> =
        srcs.iter().map(|&s| road_dijkstra(&cost, gw, gh, s % gw, s / gw, false, None, false).0).collect();
    let mut owned = [0usize; 3];
    for i in 0..gw * gh {
        let best = singles.iter().map(|d| d[i]).fold(f32::INFINITY, f32::min);
        if best.is_infinite() {
            assert!(dist[i].is_infinite() && prev[i] == -1, "cell {i} should be unreachable");
            continue;
        }
        // f32 storage of an f64 running sum: the multi tree can reach a
        // cell along a different equal-cost route than the single run.
        assert!((dist[i] - best).abs() <= 1e-4 * best.max(1.0), "cell {i}: {} vs nearest {best}", dist[i]);
        let mut c = i;
        while prev[c] >= 0 {
            c = prev[c] as usize;
        }
        let k = srcs.iter().position(|&s| s == c).expect("every walk ends on a source");
        assert!((singles[k][i] - dist[i]).abs() <= 1e-4 * dist[i].max(1.0), "cell {i} walked to a source that is not its nearest");
        owned[k] += 1;
    }
    for &s in &srcs {
        assert_eq!(dist[s], 0.0);
        assert_eq!(prev[s], -1);
    }
    assert!(owned.iter().all(|&n| n > 10), "every source owns a region: {owned:?}");
    // A repeated source is seeded once (the `dist[si]!==0` guard) and
    // the result does not change.
    let (d_dup, p_dup) = road_dijkstra_multi(&cost, gw, gh, &[srcs[0], srcs[1], srcs[0], srcs[2]], false, None, true, None);
    assert_eq!(d_dup.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), dist.iter().map(|v| v.to_bits()).collect::<Vec<_>>());
    assert_eq!(p_dup, prev);
}

/// Protects: R5's storage change (`i64`/`i64`/`f64` -> `i32`/`i32`/`u32`) pinned
/// where it can actually be seen: JFA with a single seed is *exactly*
/// Euclidean, so every cell has a closed-form answer that does not
/// depend on the propagation order, and the two values that carry the
/// whole bit-identity argument are checked directly -- a `d2` that is a
/// perfect square (`sqrt` exact in both forms) and one that is not.
#[test]
fn jfa_dist_is_exact_euclidean_from_one_seed_and_flags_a_seedless_grid() {
    // Protects: with one seed the jump-flood distance is exactly Euclidean (a
    //   perfect-square d2 lands exactly, a non-square one is bit-identical to the
    //   f64 sqrt), and a seedless grid reads 1e9 everywhere, never the u32 sentinel.
    // 5x5, sole seed at (0,0).
    let mut mask = vec![0u8; 25];
    mask[0] = 1;
    let d = jfa_dist(&mask, 5, 5);

    assert_eq!(d[0], 0.0, "the seed cell itself is at distance 0");
    // (3,4): d2 = 9 + 16 = 25, a perfect square -> exactly 5.0.
    assert_eq!(d[4 * 5 + 3], 5.0, "3-4-5 triangle must land exactly on 5.0");
    // (2,2): d2 = 8 -> sqrt(8), which is where an f64-vs-u32 storage
    // slip would show up first if `d2` were not held exactly.
    assert_eq!(d[2 * 5 + 2], (8.0f64).sqrt() as f32, "sqrt(8) must be bit-identical");
    // The far corner (4,4) proves the halving passes actually reached
    // it rather than leaving it on the sentinel.
    assert_eq!(d[24], (32.0f64).sqrt() as f32, "far corner must be reached, not sentinel");

    // No seed anywhere: every cell keeps `sx == -1` and takes the
    // `1e9` branch -- the `u32::MAX` sentinel must never leak out as a
    // distance of its own.
    let empty = jfa_dist(&[0u8; 25], 5, 5);
    assert!(empty.iter().all(|&v| v == 1e9), "a seedless grid is all 1e9");
}

/// Protects: `civ_swamp_penalty`/`civ_river_crossing_cost` -- `DECISIONS.md` §7i's
/// "named as the obvious next step" pair, factored out of
/// `civ_enhanced_travel_cost` so [`tools::civ_land_cost_grid`]/
/// [`tools::civ_mixed_cost_grid`] share the exact same formula.
#[test]
fn civ_swamp_penalty_and_river_crossing_cost_match_the_reference_formula() {
    // Protects: the swamp multiplier needs low-lying ground and high flow, the
    //   river-crossing cost is cheaper to ford than to bridge and zero at or below
    //   the threshold, and both terms are the identity when no flow field exists.
    // No flow field at all -- both terms are the identity, not a
    // fabricated "no swamp anywhere" zero.
    assert_eq!(civ_swamp_penalty(None, 10.0, 0.40, 0.42, 0), 1.0);
    assert_eq!(civ_river_crossing_cost(None, 10.0, None, 0), 0.0);

    let high_flow = vec![100.0f32]; // > flow_thresh(10)*8 == 80
    // Low-lying (within 0.06 of sea) AND high flow -> the swamp multiplier.
    assert_eq!(civ_swamp_penalty(Some(&high_flow), 10.0, 0.44, 0.42, 0), 1.8);
    // Same flow, well above sea level -> no swamp.
    assert_eq!(civ_swamp_penalty(Some(&high_flow), 10.0, 0.80, 0.42, 0), 1.0);
    // Low-lying but flow under the *8 gate -> no swamp either.
    let low_flow = vec![50.0f32];
    assert_eq!(civ_swamp_penalty(Some(&low_flow), 10.0, 0.44, 0.42, 0), 1.0);

    // Ford vs bridge: a low Strahler order is cheap to ford, a high one
    // pays the full crossing cost.
    let over = vec![30.0f32]; // > flow_thresh(10.0)
    let ford = civ_river_crossing_cost(Some(&over), 10.0, Some(&[1i16]), 0);
    let bridge = civ_river_crossing_cost(Some(&over), 10.0, Some(&[6i16]), 0);
    assert!(ford > 0.0 && bridge > ford, "a bridge-grade river must cost more to cross than a ford: {ford} vs {bridge}");
    // At or below the threshold there is no crossing at all.
    assert_eq!(civ_river_crossing_cost(Some(&[10.0f32]), 10.0, Some(&[1i16]), 0), 0.0);
}

/// Protects: Ruling FI item 2 (owner 2026-11-16): with `map_crossings`, a
/// river the order raster draws is charged even below the flow threshold,
/// at the at-threshold rate (`8 * ln 2 / 5 * ford_k`, literal); a cell with
/// no drawn river is never charged; a 2x-coarse routing cell finds a river
/// on either full-resolution column it covers (here the odd one, which the
/// cell's own sample `round(x * 2)` misses); and with the switch off the
/// reference's gate holds (0 below the threshold). MUTATION: dropping the
/// `map_crossings` branch, the threshold floor, or reading only the sampled
/// cell fails a bar.
#[test]
fn every_drawn_river_crossing_is_charged_with_map_crossings() {
    let thresh = 10.0;
    // 4 x 1 full-resolution cells, a routing grid 2 x 1: cell 1 and cell 3
    // carry an order-1 river at flow 2 (well under the threshold).
    let flow = [0.0f32, 2.0, 0.0, 2.0];
    let order = [0i16, 1, 0, 1];
    let at = 8.0 * (2.0f64).ln() / 5.0 * 0.35;
    let on = civ_crossing_term(Some(&flow), thresh, Some(&order), 4, 1, (0, 0), (2, 1), 0, true);
    assert!((on - at).abs() < 1e-12, "on: the at-threshold ford rate, {on} vs {at}");
    let off = civ_crossing_term(Some(&flow), thresh, Some(&order), 4, 1, (0, 0), (2, 1), 0, false);
    assert_eq!(off, 0.0, "off: the reference's flow gate charges nothing below the threshold");
    // No drawn river in the block: nothing, whatever the switch.
    let dry = [0i16; 4];
    assert_eq!(civ_crossing_term(Some(&flow), thresh, Some(&dry), 4, 1, (1, 0), (2, 1), 2, true), 0.0);
    // Same grid, full resolution (1:1): only the cell itself counts.
    assert_eq!(civ_crossing_term(Some(&flow), thresh, Some(&order), 4, 1, (0, 0), (4, 1), 0, true), 0.0, "1:1: cell 0 has no river");
    assert!(civ_crossing_term(Some(&flow), thresh, Some(&order), 4, 1, (1, 0), (4, 1), 1, true) > 0.0, "1:1: cell 1 does");
    // Above the threshold the switch changes nothing at a full-resolution cell.
    let big = [0.0f32, 40.0, 0.0, 0.0];
    let a = civ_crossing_term(Some(&big), thresh, Some(&order), 4, 1, (1, 0), (4, 1), 1, true);
    let b = civ_crossing_term(Some(&big), thresh, Some(&order), 4, 1, (1, 0), (4, 1), 1, false);
    assert_eq!(a, b, "over the threshold: the reference's charge either way");
    // The sampled cell's own (reference) charge wins when it is larger: cell 0 carries flow over the
    // threshold but no drawn order, cell 1 a drawn river below it.
    let mixed = [40.0f32, 2.0, 0.0, 0.0];
    let sampled = civ_river_crossing_cost(Some(&mixed), thresh, Some(&order), 0);
    let both = civ_crossing_term(Some(&mixed), thresh, Some(&order), 4, 1, (0, 0), (2, 1), 0, true);
    assert!(sampled > at, "premise: the sampled charge exceeds the at-threshold one");
    assert_eq!(both, sampled, "never less than the reference's charge");
    // Blocks partition the axis exactly (2 048 over 1 024, 1 311 over 656).
    for (w, n) in [(1024usize, 2048usize), (656, 1311), (384, 384)] {
        let mut next = 0;
        for v in 0..w {
            let r = routing_block(v, w, n);
            assert_eq!(r.start, next, "block {v} of {w} over {n} starts where the last ended");
            assert!(r.end > r.start);
            next = r.end;
        }
        assert_eq!(next, n, "blocks of {w} cover all {n}");
    }
}

/// Protects: Ruling FI's left item (iii) (2026-11-17): with
/// `map_crossings`, a coarse routing cell whose sample is water but whose
/// block holds a dry cell on a drawn river is passable, costed at that
/// cell and charged as a crossing (the router and the census's charge map
/// agree on it); a block whose only river cell is in the water, or under
/// the sea, stays impassable; and with the switch off the reference's
/// sample test holds. MUTATION: dropping the `map_crossings` guard, the
/// water-body test, the sea-level test or the river (`ro >= 1`) test fails
/// a bar.
#[test]
fn a_coastal_block_on_a_drawn_river_is_passable_and_charged_with_map_crossings() {
    // 4 x 2 full-resolution cells under a 2 x 1 routing grid. Routing cell 0
    // covers x 0..2, y 0..2 and samples (0, 0), which is sea; (1, 1) is a
    // dry cell on an order-1 river. Routing cell 1 (x 2..4) samples (2, 0),
    // sea, and its only river cell (3, 1) is in a lake.
    let (gw, gh) = (4usize, 2usize);
    let wb = [1u8, 1, 1, 1, 0, 0, 0, 2];
    let order = [0i16, 0, 0, 0, 0, 1, 0, 1];
    let flow = [0.0f32, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 2.0];
    // Heights: the samples (row 0) under the sea, row 1 on land.
    let field = [-0.1f32, -0.1, -0.1, -0.1, 0.1, 0.1, 0.1, 0.1];
    let sea = 0.0;
    let pass = |x: usize, sample: usize, on: bool| {
        civ_routing_cell_passable(field[sample] as f64, sea, Some(&field), Some(&wb), Some(&order), gw, gh, (x, 0), (2, 1), sample, on)
    };
    assert_eq!(pass(0, 0, true), Some(5), "on: opened, read at the dry river cell (1, 1)");
    assert_eq!(pass(0, 0, false), None, "off: the reference's sample test, by control flow");
    assert_eq!(pass(1, 2, true), None, "a block whose river cell is in a lake stays water");
    // No data is not dry.
    assert_eq!(civ_routing_cell_passable(-0.1, sea, Some(&field), None, Some(&order), gw, gh, (0, 0), (2, 1), 0, true), None);
    assert_eq!(civ_routing_cell_passable(-0.1, sea, Some(&field), Some(&wb), None, gw, gh, (0, 0), (2, 1), 0, true), None);
    assert_eq!(civ_routing_cell_passable(-0.1, sea, None, Some(&wb), Some(&order), gw, gh, (0, 0), (2, 1), 0, true), None);
    // A dry block with no river is not opened (only the river rule opens).
    let dry_order = [0i16; 8];
    assert_eq!(civ_routing_cell_passable(-0.1, sea, Some(&field), Some(&wb), Some(&dry_order), gw, gh, (0, 0), (2, 1), 0, true), None);
    // A river cell in no water body but under the sea is not dry either.
    let mut low = field;
    low[5] = -0.05;
    assert_eq!(civ_routing_cell_passable(-0.1, sea, Some(&low), Some(&wb), Some(&order), gw, gh, (0, 0), (2, 1), 0, true), None);
    // A dry sample is the reference's own pass, whatever the switch.
    assert_eq!(civ_routing_cell_passable(0.1, sea, Some(&field), Some(&wb), Some(&order), gw, gh, (0, 0), (2, 1), 4, true), Some(4));
    // The router and the charge map: the opened cell costs finite and is
    // charged at the at-threshold ford rate; off, it is impassable and 0.
    // Flow 2 under a threshold of 10: only the drawn rule can charge it.
    let thresh = 10.0;
    // The routing grid of a 4-wide map is 1:1 (`RW_CAP`); build the cost on
    // a 2 x 1 downsample by hand: its `dfld` is the samples' heights.
    let dfld = [-0.1f32, -0.1];
    // Biome 3 (dense forest, friction 1.6) only on the dry river cell, so a
    // cost read at the wet sample instead would show it.
    let mut biome = [0u8; 8];
    biome[5] = 3;
    for on in [true, false] {
        let c = civ_enhanced_travel_cost(&dfld, 2, 1, sea, None, gw, gh, Some(&wb), Some(&flow), thresh, Some(&order), Some(&biome), on, Some(&field));
        if on {
            // Flat (slope 0), no swamp (flow far under 8x the threshold):
            // (1 + the at-threshold ford rate) x the dry cell's friction.
            let want = (1.0 + 8.0 * 2f64.ln() / 5.0 * 0.35) * 1.6;
            assert!((c[0] as f64 - want).abs() < 1e-5, "on: routing cell 0 is passable, costed at its dry river cell: {} vs {want}", c[0]);
            assert!(c[1].is_infinite(), "on: routing cell 1 (river only in the lake) stays water");
        } else {
            assert!(c.iter().all(|v| v.is_infinite()), "off: both are water, as the reference reads them");
        }
    }
    // The census's invariant on a map wide enough to route 2:1 (2 048 x 4,
    // routing 1 024 x 2 sampling rows 0 and 2): rows 0 and 2 sea, rows 1
    // and 3 land, an order-2 river on every 7th land cell of row 1. With
    // the switch every dry drawn-river cell is charged; without it none is
    // (every sample is sea).
    let (gw, gh) = (2048usize, 4usize);
    let mut wb = vec![0u8; gw * gh];
    let mut field = vec![0.1f32; gw * gh];
    let mut order = vec![0i16; gw * gh];
    for x in 0..gw {
        for y in [0, 2] {
            wb[y * gw + x] = 1;
            field[y * gw + x] = -0.1;
        }
        if x % 7 == 3 {
            order[gw + x] = 2;
        }
    }
    let flow = vec![1.0f32; gw * gh];
    for (on, want) in [(true, true), (false, false)] {
        let charge = civ_crossing_charge_map(&field, &wb, &flow, &order, gw, gh, sea, 800.0, on);
        let rivers: Vec<usize> = (0..gw * gh).filter(|&j| wb[j] == 0 && order[j] >= 1).collect();
        assert!(rivers.len() > 250, "premise: the fixture has dry river cells");
        assert!(rivers.iter().all(|&j| (charge[j] > 0.0) == want), "switch {on}: every dry drawn-river cell charged = {want}");
    }
}

/// Protects: `civ_sea_time_edge_cost` -- the `_civSeaTimeEdgeCost` port.
#[test]
fn civ_sea_time_edge_cost_is_none_without_any_field_and_penalises_a_current_aligned_edge() {
    // Protects: no current or wind field gives no edge-cost function, and with a
    //   current an edge along it costs more round-trip than one across it, as the
    //   reference's harmonic-mean round trip requires.
    assert!(civ_sea_time_edge_cost(4, 4, 1.0, 4, 4, None, None).is_none());

    // A uniform eastward current, resampled from a 2x2 coarse field --
    // `jp_coarse_idx` refuses `ww`/`wh` <= 1, and every coarse cell
    // carries the same vector anyway, so which one resampling actually
    // picks does not matter to this fixture.
    let ocean = JpCoarseField { ww: 2, wh: 2, u: vec![1.0; 4], v: vec![0.0; 4], max_speed: 1.0 };
    let f = civ_sea_time_edge_cost(4, 4, 1.0, 4, 4, Some(&ocean), None).expect("ocean field present");

    // The reference's own point (v1.98 U5): the round-trip cost is NOT
    // a no-op that averages the current away. An edge ALONG the current
    // axis is a fast reach one way and a beat the other; a
    // PERPENDICULAR edge gets no along-track current contribution
    // either direction. AM-HM makes the aligned edge's round trip
    // strictly worse even though its mean one-way speed looks the same.
    let along = f(0, 1, 1, 0); // east-west, i.e. along the current
    let across = f(0, 4, 0, 1); // north-south, i.e. cross-current
    assert!(
        along > across,
        "a current-aligned edge should cost MORE round-trip than a cross-current edge: {along} vs {across}"
    );
}

/// Protects the sea lanes from the platform's maths (Ruling LE): the step cost under wind equals the reference's own
/// `_civSeaTimeEdgeCost` bit for bit on 1 936 steps. MUTATION: `* 180.0 / PI` back to `to_degrees()`, or std `acos`.
/// Expected: `sea_cap.js` in `docs/evidence/refactor-r1.5-fx10bc-2026-12-22/`, run on `node` v26.15.1.
#[test]
fn the_sea_lane_step_cost_answers_as_v8_does() {
    let mut s = 77u32; // the script's own generator and seed
    let mut wind = || {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        (f64::from((s >> 8) % 2001) - 1000.0) as f32 / 64.0
    };
    let (u, v) = (0..576).map(|_| (wind(), wind())).unzip();
    let blow = JpCoarseField { ww: 24, wh: 24, u, v, max_speed: 1.0 };
    let f = civ_sea_time_edge_cost(24, 24, 1.0, 24, 24, None, Some(&blow)).unwrap();
    let (mut hash, mut n) = (0xcbf2_9ce4_8422_2325u64, 0); // FNV-1a's offset, over whole 64-bit words
    for y in 1..23usize {
        for x in 1..23usize {
            for (dx, dy) in [(1isize, 0isize), (0, 1), (1, 1), (-1, 1)] {
                let i = y * 24 + x;
                let j = (i as isize + dy * 24 + dx) as usize;
                hash = (hash ^ f(i, j, dx, dy).to_bits()).wrapping_mul(0x100_0000_01b3);
                n += 1;
            }
        }
    }
    assert_eq!((n, hash), (1_936, 0x664e_1b14_1027_9b66));
}

/// Protects: `civ_sea_routes` with real fields supplied end to end -- a
/// regression guard that wiring `ocean_f`/`wind_f` through
/// [`civ_sea_time_edge_cost`] and its passability wrap did not break
/// the ordinary "two ports, one lane" case, with or without them.
#[test]
fn civ_sea_routes_still_connects_ports_with_or_without_current_and_wind_fields() {
    // Protects: supplying current and wind fields to `civ_sea_routes` does not break
    //   the ordinary case: two ports on one water lane still make exactly one real
    //   lane.
    let (gw, gh) = (10usize, 6usize);
    let n = gw * gh;
    let mut water_bodies = vec![0u8; n];
    let mut field = vec![0.6f32; n];
    for y in 2..4 {
        for x in 0..gw {
            water_bodies[y * gw + x] = 1;
            field[y * gw + x] = 0.1;
        }
    }
    let port = |name: &str, x: usize, y: usize| NamedSettlement {
        tid: 0,
        placement: SettlementPlacement { x, y, suit: 0.5, faction: 1, capital: false, kind: SettlementKind::Town, coastal: true },
        name: name.to_string(),
        pop: 500,
    };
    let ports = vec![port("Aldwic", 1, 1), port("Brenmoor", 8, 4)];

    let baseline = civ_sea_routes(&ports, &field, &water_bodies, gw, gh, false, 400.0, None, None);
    assert_eq!(baseline.len(), 1, "two ports make exactly one lane");
    assert!(baseline[0].km > 0.0 && baseline[0].pts.len() >= 2);

    let ocean = JpCoarseField { ww: 2, wh: 2, u: vec![0.3; 4], v: vec![0.0; 4], max_speed: 0.5 };
    let wind = JpCoarseField { ww: 2, wh: 2, u: vec![0.2; 4], v: vec![0.1; 4], max_speed: 0.4 };
    let costed = civ_sea_routes(&ports, &field, &water_bodies, gw, gh, false, 400.0, Some(&ocean), Some(&wind));
    assert_eq!(costed.len(), 1, "the same two ports still make one lane with real fields");
    assert!(costed[0].km > 0.0 && costed[0].pts.len() >= 2, "a real sailed route, not an empty one");
}

/// Protects: two mutually reachable places on flat land make exactly one edge,
/// whose path runs from b's cell back to a's cell.
#[test]
fn build_road_network_two_places_flat_terrain_one_edge() {
    let cost = vec![1.0f32; 25]; // 5x5 flat land
    let places = vec![
        SettlementPlacement {
            x: 0,
            y: 0,
            suit: 0.5,
            faction: 1,
            capital: true,
            kind: SettlementKind::Capital,
            coastal: false,
        },
        SettlementPlacement {
            x: 4,
            y: 4,
            suit: 0.5,
            faction: 1,
            capital: false,
            kind: SettlementKind::Town,
            coastal: false,
        },
    ];
    let edges = build_road_network(&places, &cost, 5, 5, false);
    assert_eq!(
        edges.len(),
        1,
        "two mutually-reachable places should produce exactly one MST edge"
    );
    assert_eq!(edges[0].a, 0);
    assert_eq!(edges[0].b, 1);
    assert_eq!(
        *edges[0].path.first().unwrap(),
        4 * 5 + 4,
        "path starts at b's cell"
    );
    assert_eq!(*edges[0].path.last().unwrap(), 0, "path ends at a's cell");
}

/// Protects: two places split by an impassable cell get no road edge between
/// them.
#[test]
fn build_road_network_unreachable_landmass_gets_no_edge() {
    // 1x5 strip, cell 2 impassable -> splits it into two unreachable halves.
    let cost = vec![1.0f32, 1.0, f32::INFINITY, 1.0, 1.0];
    let places = vec![
        SettlementPlacement {
            x: 0,
            y: 0,
            suit: 0.5,
            faction: 1,
            capital: true,
            kind: SettlementKind::Capital,
            coastal: false,
        },
        SettlementPlacement {
            x: 4,
            y: 0,
            suit: 0.5,
            faction: 1,
            capital: false,
            kind: SettlementKind::Town,
            coastal: false,
        },
    ];
    let edges = build_road_network(&places, &cost, 5, 1, false);
    assert!(
        edges.is_empty(),
        "places split by an impassable barrier should get no road edge"
    );
}

/// Protects: zero or one place yields no edges (there is nothing to connect),
/// without panicking.
#[test]
fn build_road_network_fewer_than_two_places_returns_no_edges() {
    let cost = vec![1.0f32; 9];
    let places = vec![SettlementPlacement {
        x: 0,
        y: 0,
        suit: 0.5,
        faction: 1,
        capital: true,
        kind: SettlementKind::Capital,
        coastal: false,
    }];
    assert!(build_road_network(&places, &cost, 3, 3, false).is_empty());
    assert!(build_road_network(&[], &cost, 3, 3, false).is_empty());
}

/// A capital `NamedSettlement` at `(x, y)` for `faction` with population `pop`:
/// suitability 0.5, not coastal, named "Test". The suitability and name are
/// placeholders the territory and influence tests never read.
fn named_capital(x: usize, y: usize, faction: i32, pop: u32) -> NamedSettlement {
    NamedSettlement {
        tid: 0,
        placement: SettlementPlacement {
            x,
            y,
            suit: 0.5,
            faction,
            capital: true,
            kind: SettlementKind::Capital,
            coastal: false,
        },
        name: "Test".to_string(),
        pop,
    }
}

/// A `NamedSettlement` of any `kind` at `(x, y)`: suitability 0.5, not coastal,
/// flagged capital exactly when `kind` is `Capital`. The suitability is a
/// placeholder; the province tests read only position, faction, kind, population
/// and name.
fn named_settlement(
    x: usize,
    y: usize,
    faction: i32,
    kind: SettlementKind,
    pop: u32,
    name: &str,
) -> NamedSettlement {
    NamedSettlement {
        tid: 0,
        placement: SettlementPlacement {
            x,
            y,
            suit: 0.5,
            faction,
            capital: kind == SettlementKind::Capital,
            kind,
            coastal: false,
        },
        name: name.to_string(),
        pop,
    }
}

/// Protects: `territory_weight(0)` is exactly 1.0, the neutral weight.
#[test]
fn territory_weight_is_one_at_zero_population() {
    // Protects: a settlement of zero population has the neutral territory weight
    //   1.0, so a capital never projects less than its bare cost-distance.
    assert_eq!(territory_weight(0), 1.0);
}

/// Protects: the territory weight rises with population, so a larger capital
/// reaches farther.
#[test]
fn territory_weight_is_monotonic_in_population() {
    assert!(territory_weight(1000) < territory_weight(15000));
    assert!(territory_weight(15000) < territory_weight(30000));
}

/// Protects: batching the capitals' Dijkstras moves no territory value.
#[test]
fn territory_batch_size_moves_no_owner() {
    // Protects: running the capitals' Dijkstras in batches (2026-11-15)
    // leaves owner, rival and both effective distances bit-identical to
    // one capital at a time, for batch sizes 1, 2 and more than the
    // capital count, with ties (equal populations) and three factions.
    let (w, h) = (23usize, 17usize);
    let cost: Vec<f32> = (0..w * h).map(|i| if i % 7 == 3 { f32::INFINITY } else { 1.0 + (i % 5) as f32 * 0.25 }).collect();
    let settlements = vec![
        named_capital(1, 1, 1, 15000),
        named_capital(20, 2, 2, 15000),
        named_capital(11, 15, 3, 40000),
        named_capital(5, 12, 1, 8000),
        named_capital(17, 9, 2, 15000),
    ];
    let want = territory_sweep_batched(&settlements, &cost, w, h, false, true, 1, None);
    assert!(want.owner.iter().filter(|&&o| o != 0).count() > 100, "the fixture must assign territory");
    for batch in [2usize, 3, 9] {
        let got = territory_sweep_batched(&settlements, &cost, w, h, false, true, batch, None);
        assert_eq!(got.owner, want.owner, "batch {batch}: owner");
        assert_eq!(got.rival, want.rival, "batch {batch}: rival");
        let bits = |v: &[f64]| v.iter().map(|x| x.to_bits()).collect::<Vec<u64>>();
        assert_eq!(bits(&got.best_effective), bits(&want.best_effective), "batch {batch}: best");
        assert_eq!(bits(&got.rival_effective), bits(&want.rival_effective), "batch {batch}: rival effective");
    }
}

/// Protects: the batch budget's arithmetic -- six New World grids
/// (2048 x 1311 `f32`, 10.7 MB each) fit 64 MiB, and the 8192^2 ceiling
/// gets a batch of one, i.e. today's memory.
#[test]
fn territory_batch_budget_fits_six_default_grids_and_one_at_the_ceiling() {
    assert_eq!(TERRITORY_DIST_BUDGET_BYTES / (4 * 2048 * 1311), 6);
    assert_eq!(territory_dijkstra_batch(8192 * 8192), 1);
    assert!(territory_dijkstra_batch(2048 * 1311) >= 1);
}

/// Protects: each capital's own cell is owned by that capital's faction, whatever
/// any rival's weight.
#[test]
fn assign_territory_capital_cell_is_always_self_owned() {
    // Two capitals of different factions on a flat, fully-passable 5x5 grid.
    let cost = vec![1.0f32; 25];
    let settlements = vec![named_capital(0, 0, 1, 15000), named_capital(4, 4, 2, 15000)];
    let owner = assign_territory(&settlements, &cost, 5, 5, false);
    assert_eq!(
        owner[0], 1,
        "faction 1's own capital cell must be owned by faction 1"
    );
    assert_eq!(
        owner[4 * 5 + 4],
        2,
        "faction 2's own capital cell must be owned by faction 2"
    );
}

/// Protects: a much more populous capital wins the exact geometric midpoint, so
/// the boundary shifts past it (population-weighted, not plain Voronoi).
#[test]
fn assign_territory_higher_population_capital_claims_more_territory() {
    // Two equidistant capitals on a flat, fully-passable 1x11 strip: faction 1
    // at x=0 with a much larger population, faction 2 at x=10 with the same
    // base population every other territory test uses. The higher-population
    // capital's effective reach must extend strictly farther than the exact
    // geometric midpoint an unweighted (equal-population) Voronoi would give.
    let cost = vec![1.0f32; 11];
    let settlements = vec![
        named_capital(0, 0, 1, 100_000),
        named_capital(10, 0, 2, 5_000),
    ];
    let owner = assign_territory(&settlements, &cost, 11, 1, false);
    // Unweighted, the midpoint (x=5) is equidistant (cost-distance 5 from each
    // capital) and would be a coin-flip; weighted by population, faction 1's
    // far greater weight must win it and push the boundary past the midpoint.
    assert_eq!(
        owner[5], 1,
        "the geometric midpoint must go to the far larger capital once weighted"
    );
    assert_eq!(owner[0], 1);
    assert_eq!(owner[10], 2);
}

/// Protects: with equal weights the boundary is the plain unweighted one: each
/// capital owns its half and the strict less-than comparison decides the exact
/// tie.
#[test]
fn assign_territory_equal_population_capitals_split_at_midpoint() {
    // Same layout, equal population -> the classic unweighted-Voronoi
    // boundary: each capital owns its own half up to (not including, since
    // effective distance is strictly less-than to win) the midpoint.
    let cost = vec![1.0f32; 11];
    let settlements = vec![
        named_capital(0, 0, 1, 15000),
        named_capital(10, 0, 2, 15000),
    ];
    let owner = assign_territory(&settlements, &cost, 11, 1, false);
    assert_eq!(owner[0], 1);
    assert_eq!(owner[4], 1);
    assert_eq!(owner[10], 2);
    assert_eq!(owner[6], 2);
}

/// Protects: cells cut off from every capital by an impassable cell, and the
/// impassable cell itself, stay unowned (faction 0).
#[test]
fn assign_territory_unreachable_cells_stay_unowned() {
    // 1x5 strip, cell 2 impassable -> the far side is unreachable from a
    // single capital on the near side and must stay unowned (faction 0).
    let cost = vec![1.0f32, 1.0, f32::INFINITY, 1.0, 1.0];
    let settlements = vec![named_capital(0, 0, 1, 15000)];
    let owner = assign_territory(&settlements, &cost, 5, 1, false);
    assert_eq!(owner[0], 1);
    assert_eq!(owner[1], 1);
    assert_eq!(owner[2], 0, "the impassable cell itself must stay unowned");
    assert_eq!(
        owner[3], 0,
        "cut off from the only capital by the impassable cell"
    );
    assert_eq!(owner[4], 0);
}

/// Protects: a non-capital settlement projects no territory: with no capitals
/// every cell stays unowned.
#[test]
fn assign_territory_no_capitals_leaves_everything_unowned() {
    let cost = vec![1.0f32; 9];
    let non_capital = NamedSettlement {
        tid: 0,
        placement: SettlementPlacement {
            x: 1,
            y: 1,
            suit: 0.5,
            faction: 1,
            capital: false,
            kind: SettlementKind::Town,
            coastal: false,
        },
        name: "Test".to_string(),
        pop: 1500,
    };
    let owner = assign_territory(&[non_capital], &cost, 3, 3, false);
    assert!(
        owner.iter().all(|&f| f == 0),
        "a non-capital settlement projects no territory of its own"
    );
}

// ---------------- CV-23: influence / claims / contested-ness ----------

/// Protects: the whole point of routing both through `territory_sweep`: the
/// influence pass must not be a second opinion about who owns a cell.
/// Run over layouts that exercise every branch of the runner-up update
/// -- a same-faction displacement, a cross-faction displacement, and a
/// third faction that never wins anything.
#[test]
fn influence_owner_matches_assign_territory() {
    // Protects: the influence pass reports the same owner as `assign_territory` on
    //   layouts covering a same-faction displacement, a cross-faction displacement,
    //   a faction that never wins, and an unreachable half, so it is never a second
    //   opinion about ownership.
    let cases: Vec<(Vec<NamedSettlement>, Vec<f32>, usize, usize)> = vec![
        (
            vec![named_capital(0, 0, 1, 15000), named_capital(4, 4, 2, 15000)],
            vec![1.0f32; 25],
            5,
            5,
        ),
        // Two capitals of ONE faction plus a rival: the same-faction
        // displacement branch (which must leave the runner-up alone).
        (
            vec![
                named_capital(0, 0, 1, 15000),
                named_capital(2, 0, 1, 40000),
                named_capital(10, 0, 2, 15000),
            ],
            vec![1.0f32; 11],
            11,
            1,
        ),
        // A third faction that is nearer than nobody: it must never
            // become owner, and must be able to become the runner-up.
        (
            vec![
                named_capital(0, 0, 1, 90000),
                named_capital(5, 0, 2, 15000),
                named_capital(10, 0, 3, 15000),
            ],
            vec![1.0f32; 11],
            11,
            1,
        ),
        // Impassable cell: the unreached half must agree too.
        (
            vec![named_capital(0, 0, 1, 15000), named_capital(4, 0, 2, 15000)],
            vec![1.0f32, 1.0, f32::INFINITY, 1.0, 1.0],
            5,
            1,
        ),
    ];
    for (k, (settlements, cost, gw, gh)) in cases.iter().enumerate() {
        let plain = assign_territory(settlements, cost, *gw, *gh, false);
        let inf = territory_influence(settlements, cost, *gw, *gh, false);
        assert_eq!(inf.owner, plain, "case {k}: owner must be assign_territory's own");
        assert_eq!(inf.influence.len(), gw * gh, "case {k}: influence is one per cell");
        assert_eq!(inf.contested.len(), gw * gh, "case {k}: contested is one per cell");
        assert_eq!(inf.rival.len(), gw * gh, "case {k}: rival is one per cell");
    }
}

/// Protects: the runner-up is the true minimum over every faction that is not the
/// owner -- checked against the brute-force per-faction minimum, which
/// is the definition the one-pass invariant claims to reproduce.
#[test]
fn influence_rival_is_the_true_runner_up_faction() {
    // Protects: the recorded rival and contested value at each owned cell equal the
    //   brute-force minimum over every other faction's own effective distance field.
    // Ragged cost so the distance field is not symmetric, and three
    // factions with different weights so ties are not manufactured.
    let (gw, gh) = (9usize, 7usize);
    let cost: Vec<f32> = (0..gw * gh).map(|i| 1.0 + (i % 5) as f32 * 0.35).collect();
    let settlements = vec![
        named_capital(0, 0, 1, 30000),
        named_capital(8, 0, 2, 15000),
        named_capital(4, 6, 3, 9000),
    ];
    let inf = territory_influence(&settlements, &cost, gw, gh, false);

    // Brute force: every capital's own effective distance field.
    let mut eff: Vec<(i32, Vec<f64>)> = Vec::new();
    for s in &settlements {
        let (dist, _) =
            road_dijkstra(&cost, gw, gh, s.placement.x, s.placement.y, false, None, false);
        let w = territory_weight(s.pop);
        eff.push((s.placement.faction, dist.iter().map(|&d| d as f64 / w).collect()));
    }
    let mut checked_rival = 0;
    for i in 0..gw * gh {
        let owner = inf.owner[i];
        if owner == 0 {
            continue;
        }
        let mut want_f = 0i32;
        let mut want_e = f64::INFINITY;
        for (f, field) in &eff {
            if *f == owner {
                continue;
            }
            if field[i] < want_e {
                want_e = field[i];
                want_f = *f;
            }
        }
        assert_eq!(inf.rival[i], want_f, "runner-up faction at cell {i}");
        if want_e.is_finite() {
            let want_c = (inf.influence[i] as f64 / want_e) as f32;
            assert!(
                (inf.contested[i] - want_c).abs() <= 1e-6,
                "contested at {i}: got {}, want {want_c}",
                inf.contested[i]
            );
            checked_rival += 1;
        }
    }
    assert!(checked_rival > 30, "fixture must actually reach contested cells, reached {checked_rival}");
}

/// Protects: A capital's own cell is the least contested thing on the map, and a
/// cell on the frontier between two equal capitals is the most. Without
/// this the field could be uniformly anything and still pass the
/// agreement tests above.
#[test]
fn influence_is_low_at_a_capital_and_contest_peaks_at_the_frontier() {
    // Protects: a capital's own cell has zero influence cost and zero contest, and
    //   the exact frontier tie between equal capitals is fully contested (1.0),
    //   rising monotonically towards it.
    let cost = vec![1.0f32; 11];
    let settlements = vec![named_capital(0, 0, 1, 15000), named_capital(10, 0, 2, 15000)];
    let inf = territory_influence(&settlements, &cost, 11, 1, false);

    assert_eq!(inf.influence[0], 0.0, "a capital's own cell is zero cost-distance from itself");
    assert_eq!(inf.contested[0], 0.0, "and is the least contested cell there is");
    assert_eq!(inf.rival[0], 2, "its runner-up is still the other faction");

    // Equal weights, so the frontier sits between x=4 (faction 1's last)
    // and x=6 (faction 2's first); x=5 is the tie.
    assert_eq!(inf.owner[5], 1, "strictly-less-than means the first capital keeps the tie");
    assert_eq!(inf.contested[5], 1.0, "an exact effective tie is a fully contested cell");
    // Strictly monotone away from the capital, in both quantities.
    for x in 0..5usize {
        assert!(
            inf.contested[x] < inf.contested[x + 1],
            "contest must rise towards the frontier: {} at {x} vs {} at {}",
            inf.contested[x],
            inf.contested[x + 1],
            x + 1
        );
        assert!(inf.influence[x] < inf.influence[x + 1], "influence cost must rise away from the capital");
    }
}

/// Protects: one faction on the map contests nothing, and unreachable cells are
/// `0` in every quantity rather than an `inf/inf` NaN reaching a caller.
#[test]
fn influence_without_a_rival_is_zero_and_never_nan() {
    // Protects: with a single faction nothing is contested, and unreachable cells
    //   read 0 in contest and rival instead of an inf/inf NaN.
    let cost = vec![1.0f32, 1.0, f32::INFINITY, 1.0, 1.0];
    let settlements = vec![named_capital(0, 0, 1, 15000)];
    let inf = territory_influence(&settlements, &cost, 5, 1, false);
    assert!(inf.contested.iter().all(|c| *c == 0.0), "nobody to contest with");
    assert!(inf.rival.iter().all(|r| *r == 0), "and so no runner-up faction");
    assert!(inf.contested.iter().all(|c| !c.is_nan()), "no NaN in contested");
    assert!(inf.influence.iter().all(|v| !v.is_nan()), "no NaN in influence");
    assert!(inf.influence[3].is_infinite(), "an unreachable cell has no finite influence");
    assert_eq!(inf.contested[3], 0.0, "and reads as uncontested, not as NaN");
}

/// Protects: two capitals of different factions standing on the same cell is the
/// one input that would divide `0.0` by `0.0`.
#[test]
fn influence_handles_two_capitals_on_one_cell() {
    // Protects: two capitals of different factions on one cell give a fully
    //   contested 1.0, not a 0/0 NaN.
    let cost = vec![1.0f32; 9];
    let settlements = vec![named_capital(1, 1, 1, 15000), named_capital(1, 1, 2, 15000)];
    let inf = territory_influence(&settlements, &cost, 3, 3, false);
    let i = 1 * 3 + 1;
    assert!(!inf.contested[i].is_nan(), "0/0 must not reach a caller as NaN");
    assert_eq!(inf.contested[i], 1.0, "a perfect tie is fully contested");
}

/// Protects: settlements of rank 3 or above (capital, city) each seed a province,
/// split by unweighted Voronoi distance within the faction's own territory.
#[test]
fn civ_generate_provinces_seeds_from_city_tier_settlements() {
    // One faction, one capital (x=0) and one city (x=10) on a 1x11 strip
    // it fully owns -- two rank>=3 seeds, so two provinces, split at the
    // Voronoi midpoint between them (unweighted, unlike territory itself).
    let settlements = vec![
        named_settlement(0, 0, 1, SettlementKind::Capital, 15000, "Capital"),
        named_settlement(10, 0, 1, SettlementKind::City, 8000, "City"),
    ];
    let territory = vec![1i32; 11];
    let (province, provinces) = civ_generate_provinces(&settlements, &territory, 11, 1);
    assert_eq!(
        provinces.len(),
        2,
        "two rank>=3 settlements in one faction seed two provinces"
    );
    assert_eq!(province[0], provinces[0].id);
    assert_eq!(province[10], provinces[1].id);
    // x=4/x=6 are unambiguous on either side of the Voronoi boundary
    // (squared distances 16 vs 36, no tie) -- x=5 itself is an exact tie
    // broken by seed order, not asserted here since it isn't a clean
    // distance fact.
    assert_eq!(province[4], provinces[0].id);
    assert_eq!(province[6], provinces[1].id);
}

/// Protects: a faction with no rank-3 settlement still gets exactly one province,
/// seeded by its most populous settlement.
#[test]
fn civ_generate_provinces_falls_back_to_highest_population_settlement() {
    // One faction, no capital/city -- only a town and a village. Neither
    // is rank>=3, so the fallback (single highest-population settlement)
    // must produce exactly one province, seeded by the town (pop 4000 >
    // village's 800), not the capital-tier filter (which would find none).
    let settlements = vec![
        named_settlement(0, 0, 1, SettlementKind::Town, 4000, "Town"),
        named_settlement(4, 0, 1, SettlementKind::Village, 800, "Village"),
    ];
    let territory = vec![1i32; 5];
    let (province, provinces) = civ_generate_provinces(&settlements, &territory, 5, 1);
    assert_eq!(
        provinces.len(),
        1,
        "no rank>=3 seed available -> exactly one fallback province"
    );
    assert_eq!(
        provinces[0].capital_settlement_index, 0,
        "the higher-population settlement (Town, index 0) is the fallback seed"
    );
    assert!(
        province.iter().all(|&p| p == provinces[0].id),
        "with only one seed, the whole owned strip is that one province"
    );
}

/// Protects: a cell's province always belongs to the faction that owns the cell
/// in the supplied territory; provinces do not re-derive their own faction
/// boundary.
#[test]
fn civ_generate_provinces_never_crosses_a_territory_faction_boundary() {
    // Two factions' capitals on a 1x11 strip, territory already split at
    // the midpoint by a prior assign_territory-shaped input (not computed
    // here -- province generation must respect whatever territory says,
    // not re-derive its own faction boundary).
    let settlements = vec![
        named_settlement(0, 0, 1, SettlementKind::Capital, 15000, "Capital A"),
        named_settlement(10, 0, 2, SettlementKind::Capital, 15000, "Capital B"),
    ];
    let mut territory = vec![1i32; 11];
    for t in territory.iter_mut().skip(5) {
        *t = 2;
    }
    let (province, provinces) = civ_generate_provinces(&settlements, &territory, 11, 1);
    for i in 0..11 {
        if province[i] == 0 {
            continue;
        }
        let owning_faction = territory[i];
        let prov = provinces.iter().find(|p| p.id == province[i]).unwrap();
        assert_eq!(
            prov.faction, owning_faction,
            "cell {i}'s province must belong to that cell's own owning faction"
        );
    }
}

/// Protects: a faction that owns territory but has no settlement seeds no
/// province, so its cells stay at province 0, while a faction with a settlement
/// but no territory still gets its province record (as the reference does).
#[test]
fn civ_generate_provinces_faction_with_territory_but_no_settlements_stays_unassigned() {
    // territory claims faction 3 for every cell, but no settlement in the
    // input list belongs to faction 3 (only faction 1 has a settlement,
    // owning no territory here). The reference still seeds a province
    // *entry* for every faction that has a qualifying settlement
    // (`seedsByFaction` is built from `state.places` alone, independent
    // of `civTerritory`) -- so faction 1 gets exactly one province
    // record, but zero cells, since the per-cell Voronoi pass only ever
    // matches a seed against `territory[i]`'s own faction (here, always
    // 3, which has no seed at all) -- `civProvince[i]` never gets
    // written for a faction with no seed, so those cells stay 0.
    let settlements = vec![named_settlement(
        0,
        0,
        1,
        SettlementKind::Capital,
        15000,
        "Elsewhere",
    )];
    let territory = vec![3i32; 9];
    let (province, provinces) = civ_generate_provinces(&settlements, &territory, 3, 3);
    assert_eq!(
        provinces.len(),
        1,
        "faction 1's capital still seeds a province record even though it owns no territory here"
    );
    assert_eq!(provinces[0].faction, 1);
    assert!(
        province.iter().all(|&p| p == 0),
        "faction 3 owns all the territory but has no settlement to seed a province"
    );
}

/// Protects: every cell owned by a faction that has a seed lands in some province
/// (none left at 0).
#[test]
fn civ_generate_provinces_partitions_owned_territory_with_no_gaps() {
    // Every cell in a faction's territory that IS reachable by a
    // same-faction seed must get a nonzero province -- no owned cell left
    // at province 0 merely because it's not the nearest to any one seed.
    let settlements = vec![
        named_settlement(1, 1, 1, SettlementKind::Capital, 15000, "Capital"),
        named_settlement(3, 3, 1, SettlementKind::City, 6000, "City"),
    ];
    let territory = vec![1i32; 25]; // whole 5x5 grid owned by faction 1
    let (province, _provinces) = civ_generate_provinces(&settlements, &territory, 5, 5);
    assert!(
        province.iter().all(|&p| p != 0),
        "every cell owned by a faction with a real seed must land in some province"
    );
}

/// Protects: a faction with two capitals owns the union of both capitals' zones,
/// not just the first one checked.
#[test]
fn assign_territory_multi_capital_faction_unions_both_zones() {
    // Faction 1 has two capitals (a real multi-seat landmass case from
    // milestone 8); faction 2 has one, in between them. Faction 1's total
    // territory must be the union of both its capitals' zones, not just
    // whichever one happens to be checked first.
    let cost = vec![1.0f32; 15];
    let settlements = vec![
        named_capital(0, 0, 1, 15000),
        named_capital(14, 0, 1, 15000),
        named_capital(7, 0, 2, 15000),
    ];
    let owner = assign_territory(&settlements, &cost, 15, 1, false);
    assert_eq!(owner[0], 1, "faction 1's western capital zone");
    assert_eq!(owner[14], 1, "faction 1's eastern capital zone");
    assert_eq!(owner[7], 2, "faction 2's own capital cell");
}

// ===================== Phase 2 milestone 15: village seeding =====================

/// Protects: the village spacing radius is the spacing in cells, floored at 4: a
/// coarse grid hits the floor and a fine grid gives the exact 10 cells.
#[test]
fn suppression_radius_cells_matches_hand_computed_value() {
    // 10 km spacing over an 800 km map at gw=100 -> 8 km/cell -> 1.25 cells, rounds to 1, floored to 4.
    assert_eq!(suppression_radius_cells(10.0, 100, 800.0), 4.0);
    // A finer grid where the real spacing exceeds the floor: gw=800 -> 1 km/cell -> 10 cells exactly.
    assert_eq!(suppression_radius_cells(10.0, 800, 800.0), 10.0);
}

/// Protects: the acceptance is the larger of the road term and the suitability term. On a
/// road the worst site is certain, at the suitability ceiling so is one with no road near,
/// with both at the bottom it is nil, and for a middling site a nearer road never lowers
/// it (the reference's "can only ever RAISE a candidate's odds").
#[test]
fn village_accept_prob_is_the_better_of_its_road_and_its_site() {
    let (lo, hi) = (VILLAGE_SUIT_THRESH, SETTLE_SEED_THRESH);
    let p = |road_dist, suit| civ_village_accept_prob(road_dist, suit, 10.0, lo, hi);
    // (distance to a road, suitability, probability, tolerance)
    for (road, suit, want, tol) in [(0.0, lo, 1.0, 1e-12), (1e6, hi, 1.0, 1e-12), (1e6, lo, 0.0, 1e-6)] {
        assert!((p(road, suit) - want).abs() < tol, "road {road}, suitability {suit}: {}", p(road, suit));
    }
    let mid = (lo + hi) / 2.0;
    assert!(p(1.0, mid) >= p(100.0, mid), "near {} below far {}", p(1.0, mid), p(100.0, mid));
}

/// Protects: an index built from no roads answers infinity for any query rather
/// than 0 or a stale value.
#[test]
fn road_proximity_index_empty_edges_is_always_infinite() {
    let idx = RoadProximityIndex::build(&[], 10, 1.0, 20, 20, 4.0);
    assert_eq!(idx.nearest_dist(5.0, 5.0), f64::INFINITY);
}

/// Protects: the index maps a routing-grid cell back to full-resolution
/// coordinates and reports ~0 at the road point and a real distance far from
/// it.
#[test]
fn road_proximity_index_finds_nearest_real_edge_point() {
    // One edge with a single-cell path at routing-grid index 55 in a 10-wide routing grid
    // (cx=5, cy=5) with sc=1.0 -> full-grid point (5.5, 5.5).
    let edges = vec![RoadEdge {
        a: 0,
        b: 1,
        path: vec![55],
    }];
    let idx = RoadProximityIndex::build(&edges, 10, 1.0, 20, 20, 4.0);
    let d = idx.nearest_dist(5.5, 5.5);
    assert!(
        d < 1e-9,
        "querying the exact road point should read ~0 distance, got {d}"
    );
    let d_far = idx.nearest_dist(0.0, 0.0);
    assert!(
        d_far > 5.0,
        "far from the only road point should read a real, non-trivial distance, got {d_far}"
    );
    // `Math.hypot(3, 3)` in V8, one ulp above `sqrt(18)`: the distance is `js_hypot`'s, so that the same
    // village is accepted on every device. MUTATION: `(dx * dx + dy * dy).sqrt()` again.
    assert_eq!(idx.nearest_dist(2.5, 2.5), 4.242_640_687_119_286);
}

/// Protects: a village candidate within the spacing radius of an existing
/// settlement is never accepted, whatever the random draw.
#[test]
fn civ_seed_villages_respects_existing_settlement_spacing() {
    // A uniformly-suitable 40x40 land grid, no water, one existing capital at (20,20).
    // Every candidate within the spacing radius of it must be rejected regardless of RNG.
    let gw = 40;
    let gh = 40;
    let n = gw * gh;
    let field = vec![1.0f32; n];
    let water_bodies = vec![0u8; n];
    let lake_fill = vec![0.0f32; n];
    // just under the village floor everywhere else, except two local-maximum bumps
    let mut suit = vec![0.30f32; n];
    // A local-maximum suitability bump right next to the capital (within spacing) and another
    // far away from it (outside spacing) -- both above VILLAGE_SUIT_THRESH.
    let near_i = 21 * gw + 20; // 1 cell from the capital
    let far_i = 5 * gw + 5; // far corner
    suit[near_i] = 0.50;
    suit[far_i] = 0.50;

    let places = vec![NamedSettlement {
        tid: 0,
        placement: SettlementPlacement {
            x: 20,
            y: 20,
            suit: 0.9,
            faction: 1,
            capital: true,
            kind: SettlementKind::Capital,
            coastal: false,
        },
        name: "Capital".to_string(),
        pop: 15000,
    }];
    let mut rng = cartalith_rng::Mulberry32::new(1); // arbitrary fixed seed, deterministic

    let added = civ_seed_villages(
        &places,
        &[],
        1,
        1.0,
        &mut rng,
        &suit,
        &field,
        &water_bodies,
        &lake_fill,
        gw,
        gh,
        0.0,
        800.0,
        &[],
    );

    assert!(
        added
            .iter()
            .all(|v| !(v.x == near_i % gw && v.y == near_i / gw)),
        "a candidate within spacing of the existing capital must never be accepted"
    );
}

/// Protects: a map where every cell qualifies still adds at least one village but
/// never more than `CIV_VILLAGE_CAP`.
#[test]
fn civ_seed_villages_never_exceeds_the_village_cap() {
    // Every cell independently suitable enough to be its own candidate seed, no existing
    // settlements, no roads (so suitProb alone must carry acceptance for any high-suit cell) --
    // this should saturate the CIV_VILLAGE_CAP, not run away past it.
    let gw = 60;
    let gh = 60;
    let n = gw * gh;
    let field = vec![1.0f32; n];
    let water_bodies = vec![0u8; n];
    let lake_fill = vec![0.0f32; n];
    // Every cell exactly at the strict threshold -> suitProb = 1 -> always accepted once it
    // survives the local-maxima/spacing filters.
    let suit = vec![SETTLE_SEED_THRESH as f32; n];
    let mut rng = cartalith_rng::Mulberry32::new(7);

    let added = civ_seed_villages(
        &[],
        &[],
        1,
        1.0,
        &mut rng,
        &suit,
        &field,
        &water_bodies,
        &lake_fill,
        gw,
        gh,
        0.0,
        800.0,
        &[],
    );

    assert!(
        added.len() <= CIV_VILLAGE_CAP,
        "must never exceed the village cap, got {}",
        added.len()
    );
    assert!(
        !added.is_empty(),
        "a uniformly-maximal-suitability map with no obstacles should add at least one village"
    );
}

// -- Journey Planner milestone 1 --------------------------------------

/// Protects: marching nine hours or fewer a day carries no fatigue penalty
/// (factor exactly 1.0).
#[test]
fn jp_fatigue_no_penalty_under_nine_hours() {
    assert_eq!(jp_fatigue(9.0), 1.0);
    assert_eq!(jp_fatigue(5.0), 1.0);
}

/// Protects: past nine hours the factor falls 0.05 per hour and is floored at
/// 0.70.
#[test]
fn jp_fatigue_declines_past_nine_hours_floored_at_70pct() {
    assert!((jp_fatigue(10.0) - 0.95).abs() < 1e-9);
    assert!((jp_fatigue(15.0) - 0.70).abs() < 1e-9); // 1.0-(15-9)*0.05 = 0.70, right at the floor
    assert_eq!(jp_fatigue(30.0), 0.70); // would go negative unfloored, clamped
}

/// Protects: the load penalty has five labelled bands from "Well loaded" to "Near
/// immobile", with the heaviest band's modifier 0.45.
#[test]
fn jp_load_penalty_five_graduated_bands() {
    assert_eq!(jp_load_penalty(0.5).label, "Well loaded");
    assert_eq!(jp_load_penalty(0.80).label, "Well loaded");
    assert_eq!(jp_load_penalty(0.95).label, "Near capacity");
    assert_eq!(jp_load_penalty(1.10).label, "Overloaded");
    assert_eq!(jp_load_penalty(1.35).label, "Heavily overloaded");
    assert_eq!(jp_load_penalty(2.0).label, "Near immobile");
    assert!((jp_load_penalty(2.0).load_mod - 0.45).abs() < 1e-9);
}

/// Protects: `JP_LOAD_INVALID_RATIO` is 1.50 and sits inside the "Heavily
/// overloaded" band, so the validity cut-off and the curve agree.
#[test]
fn jp_load_penalty_invalid_ratio_matches_curve_top_boundary() {
    assert_eq!(JP_LOAD_INVALID_RATIO, 1.50);
    assert_eq!(
        jp_load_penalty(JP_LOAD_INVALID_RATIO).label,
        "Heavily overloaded"
    );
}

/// Protects: a surface speed gain above 1 is damped to 35% of its excess for
/// animal-paced travel.
#[test]
fn jp_surface_gain_damped_for_animal_paced_above_one() {
    // t_mod=1.4, animal_paced -> 1 + (1.4-1)*0.35 = 1.14
    assert!((jp_surface_gain(1.4, true) - 1.14).abs() < 1e-9);
}

/// Protects: foot travel passes the gain through unchanged, and a gain below 1 is
/// never damped even when animal-paced.
#[test]
fn jp_surface_gain_undamped_for_foot_travel_or_below_one() {
    assert_eq!(jp_surface_gain(1.4, false), 1.4); // not animal-paced -> passthrough
    assert_eq!(jp_surface_gain(0.6, true), 0.6); // below 1.0 -> never damped even if animal-paced
}

/// Protects: exactly five terrains block wheels; "Mountain Pass" is not among
/// them, distinct from "Mountain Trails".
#[test]
fn jp_can_use_wheels_blocks_five_terrains_only() {
    assert!(!jp_can_use_wheels("Mountain Trails"));
    assert!(!jp_can_use_wheels("Swamp / Marsh"));
    assert!(!jp_can_use_wheels("Deep Sand"));
    assert!(!jp_can_use_wheels("Forest Path"));
    assert!(!jp_can_use_wheels("Ruins / Debris"));
    assert!(jp_can_use_wheels("Plains"));
    assert!(jp_can_use_wheels("Mountain Pass")); // NOT wheel-blocked, distinct from "Mountain Trails"
}

/// Protects: the season advances every 91 days through Spring, Summer, Autumn, Winter and
/// wraps; a negative offset counts as 0, so it never runs backwards; a start season the
/// calendar does not know (a wet or dry label) is returned as given.
#[test]
fn jp_season_at_walks_the_calendar_forward_only() {
    for (start, days, want) in [
        ("Spring", 0.0, "Spring"),
        ("Spring", 91.0, "Summer"),
        ("Spring", 182.0, "Autumn"),
        ("Spring", 364.0, "Spring"),
        ("Winter", 91.0, "Spring"),
        ("Summer", -50.0, "Summer"),
        ("Wet", 100.0, "Wet"),
    ] {
        assert_eq!(jp_season_at(start, days), want, "{start} + {days} days");
    }
}

/// Protects: the rest days of a trip, a row per branch: none without travel days (and it
/// says so), a named cadence over the automatic one, none when pressing on, none on an
/// automatic trip under six days, and every 5 days tightening to every 4 only for
/// animal-paced travel over 20 days.
#[test]
fn jp_rest_days_follow_the_cadence_and_the_length_of_the_trip() {
    // (travel days, cadence, animal-paced, rest days, every, basis)
    for (days, cadence, animal, rest, every, basis) in [
        (0.0, None, false, 0, 0, "no travel days"),
        (21.0, Some("Standard — 1 in 5"), false, 4, 5, "Standard — 1 in 5"),
        (30.0, Some("None — press on"), false, 0, 0, "None — press on"),
        (5.0, None, false, 0, 0, "under 6 days — no rest day scheduled"),
        (25.0, None, false, 5, 5, "auto — 1 rest day per 5 travel days"),
        (25.0, None, true, 6, 4, "auto — 1 rest day per 4 travel days"),
    ] {
        let want = RestDays { rest_days: rest, every, basis: basis.to_string() };
        assert_eq!(jp_rest_days(days, cadence, animal), want, "{days} days, {cadence:?}");
    }
}

/// Protects: a mountain pass in a mountain biome is closed by snow in winter while
/// seasonal closure is on, and taking away any one of the four conditions opens it.
#[test]
fn jp_seasonal_closure_needs_winter_the_switch_a_pass_and_a_mountain_biome() {
    let closed = jp_seasonal_closure("Mountain Pass", "Mountain Highland", "Winter", true);
    assert!(closed.is_some_and(|m| m.contains("closed by snow")));
    for (terrain, biome, season, on) in [
        ("Mountain Pass", "Mountain Highland", "Summer", true),
        ("Mountain Pass", "Mountain Highland", "Winter", false),
        ("Mountain Pass", "Temperate Forest", "Winter", true),
        ("Plains", "Mountain Highland", "Winter", true),
    ] {
        let got = jp_seasonal_closure(terrain, biome, season, on);
        assert_eq!(got, None, "{terrain}, {biome}, {season}, switch {on}");
    }
}

/// Protects: open sea is closed to shipping in winter while seasonal closure is on;
/// outside winter, with the switch off, or in coastal waters (the historical cabotage
/// distinction) it stays open.
#[test]
fn jp_sea_closure_needs_winter_the_switch_and_open_water() {
    let closed = jp_sea_closure("Open Sea", "Winter", true);
    assert!(closed.is_some_and(|m| m.contains("closed to shipping")));
    for (water, season, on) in [
        ("Coastal Waters", "Winter", true),
        ("Open Sea", "Winter", false),
        ("Open Sea", "Summer", true),
    ] {
        assert_eq!(jp_sea_closure(water, season, on), None, "{water}, {season}, switch {on}");
    }
}

// --- Ruling N: the river term's real geometry ---------------------

/// A straight order-4 stem down column 4 of a 12 x 9 grid.
fn reach_fixture() -> (usize, usize, Vec<i16>, Vec<Vec<(f64, f64)>>) {
    let (gw, gh) = (12usize, 9usize);
    let mut order = vec![0i16; gw * gh];
    for y in 0..gh {
        order[y * gw + 4] = 4;
    }
    let poly: Vec<(f64, f64)> = (0..gh).map(|y| (4.5, y as f64 + 0.5)).collect();
    (gw, gh, order, vec![poly])
}

/// Protects: on the line, near it, and far from it -- the three cases, against
/// literals rather than against the formula that produced them.
#[test]
fn river_reach_falls_off_linearly_with_distance() {
    // Protects: the river-reach term is the full order tier on the line and falls
    //   linearly to exactly zero at the reach distance (5 cells), checked against
    //   literals rather than the formula.
    let (gw, gh, order, polys) = reach_fixture();
    let r = build_river_reach(&polys, &order, gw, gh);
    let at = |x: usize, y: usize| r[y * gw + x] as f64;

    // on the line: the full order-4 tier
    assert_eq!(at(4, 4), 1.0);
    // one cell away: 1 - 1/5
    assert!((at(5, 4) - 0.8).abs() < 1e-6, "one cell away: {}", at(5, 4));
    // two cells: 1 - 2/5
    assert!((at(6, 4) - 0.6).abs() < 1e-6, "two cells away: {}", at(6, 4));
    // four cells: 1 - 4/5
    assert!((at(8, 4) - 0.2).abs() < 1e-6, "four cells away: {}", at(8, 4));
    // five cells is exactly the reach, which is zero, not a sliver
    assert_eq!(at(9, 4), 0.0, "at the reach itself");
    assert_eq!(at(10, 4), 0.0, "beyond the reach");
}

/// Protects: euclidean, not Chebyshev or Manhattan -- asserted on its own fixture,
/// because beside a *column* of river cells the diagonal neighbour is
/// never the nearest one and the column test above cannot see this.
#[test]
fn river_reach_distance_is_euclidean() {
    // Protects: distance to the river is Euclidean, not Chebyshev or Manhattan; a
    //   column of river cells cannot show this, so it has its own single-point
    //   fixture.
    let (gw, gh) = (12usize, 9usize);
    let mut order = vec![0i16; gw * gh];
    order[4 * gw + 4] = 4;
    let r = build_river_reach(&[vec![(4.5, 4.5)]], &order, gw, gh);
    let at = |x: usize, y: usize| r[y * gw + x] as f64;
    assert_eq!(at(4, 4), 1.0);
    // hypot(1, 1) = 1.4142135..., so 1 - 1.4142135/5 = 0.7171573
    assert!((at(5, 5) - (1.0 - 2f64.sqrt() / 5.0)).abs() < 1e-6, "diagonal: {}", at(5, 5));
    // hypot(3, 4) = 5 exactly -- the reach, so zero
    assert_eq!(at(7, 8), 0.0, "the 3-4-5 corner is exactly at the reach");
    // hypot(2, 2) = 2.828..., strictly further than 2 orthogonal cells
    assert!(at(6, 6) < at(6, 4), "the diagonal is not being measured as Chebyshev");
}

/// Protects: the ladder is read at the *river's* cell, not the querying cell, and
/// order 1 buys nothing however close it runs.
#[test]
fn river_reach_scales_with_the_order_of_the_river_it_found() {
    // Protects: the tier is read at the river's own cell (orders 4, 3, 2 give 1.0,
    //   0.7, 0.3) and order 1 or 0 earns nothing however close it runs.
    let (gw, gh) = (12usize, 9usize);
    let poly: Vec<(f64, f64)> = (0..gh).map(|y| (4.5, y as f64 + 0.5)).collect();
    for (o, want_on_line) in [(4i16, 1.0f64), (3, 0.7), (2, 0.3), (1, 0.0), (0, 0.0)] {
        let order = (0..gw * gh)
            .map(|i| if i % gw == 4 { o } else { 0 })
            .collect::<Vec<i16>>();
        let r = build_river_reach(&[poly.clone()], &order, gw, gh);
        assert!(
            (r[4 * gw + 4] as f64 - want_on_line).abs() < 1e-6,
            "order {o} on the line: got {}",
            r[4 * gw + 4]
        );
        // and two cells off, the same tier times the same 0.6 ramp
        assert!(
            (r[4 * gw + 6] as f64 - want_on_line * 0.6).abs() < 1e-6,
            "order {o} two cells off: got {}",
            r[4 * gw + 6]
        );
    }
}

/// Protects: A big river slightly further away beats a small one close by -- which
/// is why this is a max over seeds and not a nearest-seed lookup.
#[test]
fn a_main_stem_outreaches_a_nearer_stream() {
    // Protects: the river term is a maximum over every river, not a nearest-river
    //   lookup: a farther main stem beats a nearer small stream where its ramp is
    //   higher.
    let (gw, gh) = (16usize, 9usize);
    let mut order = vec![0i16; gw * gh];
    for y in 0..gh {
        order[y * gw + 2] = 4; // main stem
        order[y * gw + 5] = 2; // stream, nearer to column 6
    }
    let stem: Vec<(f64, f64)> = (0..gh).map(|y| (2.5, y as f64 + 0.5)).collect();
    let brook: Vec<(f64, f64)> = (0..gh).map(|y| (5.5, y as f64 + 0.5)).collect();
    let r = build_river_reach(&[stem, brook], &order, gw, gh);
    // column 6 is 1 cell from the stream (0.3 * 0.8 = 0.24) and 4 from
    // the main stem (1.0 * 0.2 = 0.2) -- the stream wins there,
    let a = r[4 * gw + 6] as f64;
    assert!((a - 0.24).abs() < 1e-6, "next to the stream: {a}");
    // but at column 4 the main stem (1.0 * 0.6 = 0.6) beats the stream
    // one cell away (0.3 * 0.8 = 0.24).
    let b = r[4 * gw + 4] as f64;
    assert!((b - 0.6).abs() < 1e-6, "between the two: {b}");
}

/// Protects: the finding Ruling N names: flow-heavy ground with no connected
/// waterway scores nothing. A one-cell channel is traced as a run of one
/// point, which `trace_river_polylines` drops -- so no polyline reaches
/// it and the term is zero however high its order raster reads.
#[test]
fn a_disconnected_channel_cell_earns_no_river_credit() {
    // Protects: Ruling N: a high-order channel cell that no traced polyline reaches
    //   scores nothing, where the older order-raster proxy would have scored it 1.0.
    let (gw, gh) = (12usize, 9usize);
    let mut order = vec![0i16; gw * gh];
    order[4 * gw + 4] = 5; // an isolated cell claiming a main stem's order
    let r = build_river_reach(&[], &order, gw, gh);
    assert!(r.iter().all(|&v| v == 0.0), "an untraced cell scored");

    // and the whole point: with that same order raster, the suitability
    // river term is zero, where the pre-Ruling-N proxy would have read
    // `order[i] >= 4` at this very cell and scored 1.0.
    assert_eq!(river_order_tier(order[4 * gw + 4]), 1.0);
}

/// Protects: A polyline point outside the grid is skipped rather than panicking or
/// wrapping -- `trace_river_polylines` never emits one today, and a
/// bounds check is cheaper than depending on that staying true.
#[test]
fn river_reach_ignores_points_off_the_grid() {
    // Protects: a polyline point outside the grid is skipped, neither panicking nor
    //   wrapping.
    let (gw, gh) = (8usize, 6usize);
    let order = vec![4i16; gw * gh];
    let r = build_river_reach(&[vec![(-3.5, 2.5), (99.5, 2.5), (2.5, -9.5)]], &order, gw, gh);
    assert!(r.iter().all(|&v| v == 0.0), "an off-grid point stamped something");
}

// --- Ruling N, coastal half: `build_coast_reach` ------------------

/// A world with a real sea on the left and a real lake in the middle,
/// traced the way production traces it.
struct CoastWorld {
    field: Vec<f32>,
    wb: Vec<u8>,
    polys: Vec<Vec<(f64, f64)>>,
}

/// Builds the Ruling N coastal fixture: a `gw` x `gh` world with a sea in columns
/// 0 to 3 (height 0.20, water-body flag 1), a lake in columns 14 to 17 and rows 5
/// to 8 (height 0.30, flag 2) far enough from the sea that no cell is near both,
/// land (0.60) elsewhere, and the coastline traced at sea level 0.42 exactly as
/// production traces it. The grid must be at least 18 wide and 9 tall for the lake
/// to fit.
fn coast_world(gw: usize, gh: usize) -> CoastWorld {
    let sea = 0.42f64;
    let mut field = vec![0.60f32; gw * gh];
    let mut wb = vec![0u8; gw * gh];
    for y in 0..gh {
        // The sea: columns 0..4, well below sea level.
        for x in 0..4 {
            field[y * gw + x] = 0.20;
            wb[y * gw + x] = 1;
        }
    }
    // A lake, far enough from the sea that no cell is near both.
    for y in 5..9 {
        for x in 14..18 {
            field[y * gw + x] = 0.30;
            wb[y * gw + x] = 2;
        }
    }
    let polys = cartalith_terrain::vector::trace_coastline(&field, gw, gh, sea);
    CoastWorld { field, wb, polys }
}

/// Protects: the ramp: on the shore the term is near 1 and it reaches zero at
/// `SUIT_COAST_REACH_CELLS`, measured against the real interpolated
/// crossing rather than a cell index.
#[test]
fn coast_reach_falls_off_linearly_with_distance() {
    // Protects: the coastal term is near 1 on the shore and reaches zero at
    //   `SUIT_COAST_REACH_CELLS`, measured from the real interpolated shoreline
    //   crossing rather than a cell index.
    let (gw, gh) = (24usize, 16usize);
    let w = coast_world(gw, gh);
    let r = build_coast_reach(&w.polys, &w.wb, gw, gh);
    // The sea is columns 0..3 at 0.20 and land is 0.60, so the level set
    // at 0.42 sits 55% of the way from cell 3 to cell 4: x = 4.05.
    let shore_x = 4.05f64;
    for x in 4..12 {
        let d = (x as f64 + 0.5) - shore_x;
        let want = (1.0 - d / SUIT_COAST_REACH_CELLS).max(0.0);
        let got = r[8 * gw + x] as f64;
        assert!(
            (got - want).abs() < 2e-3,
            "x={x}: got {got}, want {want} (d={d})"
        );
    }
    assert_eq!(r[8 * gw + 10], 0.0, "5.45 cells out is past the reach");
}

/// Protects: **The finding this half of Ruling N exists for.** `trace_coastline`
/// returns every water edge at sea level, a lake's included -- and a
/// lake shore must score nothing on a *coastal* term, which is exactly
/// what `build_coast_sdf` could not express.
#[test]
fn a_lake_shore_earns_no_coastal_credit() {
    // Protects: Ruling N: a lake shore scores nothing on the coastal term (the old
    //   signed-distance term paid it), even though the traced coastline includes the
    //   lake, while the sea's own shore still scores.
    let (gw, gh) = (24usize, 16usize);
    let w = coast_world(gw, gh);
    let (field, wb, polys) = (&w.field, &w.wb, &w.polys);
    // The lake really is traced -- otherwise this test would pass for
    // the wrong reason.
    let lake_pts = polys
        .iter()
        .flatten()
        .filter(|&&(px, _)| px > 12.0)
        .count();
    assert!(lake_pts > 8, "the lake was not traced at all ({lake_pts} pts)");
    let r = build_coast_reach(polys, wb, gw, gh);
    // The term this replaces: `1 - dist/5` over `build_coast_sdf`, which
    // is distance to the nearest water cell of any kind. Counted, so this
    // test cannot pass by checking no cell at all.
    let sdf = build_coast_sdf(field, gw, gh, 0.42);
    let mut checked = 0usize;
    for y in 4..10 {
        for x in 12..20 {
            let i = y * gw + x;
            if wb[i] != 0 || (field[i] as f64) < 0.42 {
                continue;
            }
            if (1.0 - (-(sdf[i] as f64)) / 5.0) > 0.0 {
                checked += 1;
            }
            assert_eq!(r[i], 0.0, "lakeside cell ({x},{y}) scored coastal");
        }
    }
    assert!(checked >= 20, "only {checked} cells the old term paid for were checked");
    // ... while the sea's own shore does score.
    assert!(r[8 * gw + 4] > 0.8, "the sea shore scored {}", r[8 * gw + 4]);
}

/// Protects: the scan is bounded at `ceil(R)` cells about each crossing's floor
/// cell, which is only correct because a crossing lies inside that cell.
/// Proved against an unbounded scan over every ocean-shore point rather
/// than left to the argument in the doc comment.
#[test]
fn coast_reach_matches_a_brute_force_scan() {
    // Protects: the bounded scan around each crossing's floor cell gives exactly the
    //   result of an unbounded scan over every ocean-shore point, proving the bound
    //   loses nothing.
    let (gw, gh) = (24usize, 16usize);
    let w = coast_world(gw, gh);
    let (wb, polys) = (&w.wb, &w.polys);
    let got = build_coast_reach(polys, wb, gw, gh);
    let mut want = vec![0f32; gw * gh];
    for pl in polys {
        for &(px, py) in pl {
            let (cx, cy) = (px.floor() as isize, py.floor() as isize);
            if cx < 0 || cy < 0 || cx >= gw as isize || cy >= gh as isize {
                continue;
            }
            if !coast_point_is_ocean(wb, gw, gh, cx, cy) {
                continue;
            }
            for (i, w) in want.iter_mut().enumerate() {
                let ex = ((i % gw) as f64 + 0.5) - px;
                let ey = ((i / gw) as f64 + 0.5) - py;
                let d = (ex * ex + ey * ey).sqrt() / SUIT_COAST_REACH_CELLS;
                if d < 1.0 {
                    let v = (1.0 - d) as f32;
                    if v > *w {
                        *w = v;
                    }
                }
            }
        }
    }
    assert!(want.iter().any(|&v| v > 0.0), "the brute force found nothing");
    assert_eq!(got, want, "the bounded scan missed a cell the full scan found");
}

/// Protects: no coastline, or one entirely off the grid, scores nothing rather
/// than panicking or wrapping.
#[test]
fn coast_reach_handles_an_empty_or_off_grid_coastline() {
    // Protects: no coastline, or one entirely off the grid, scores nothing and
    //   neither panics nor wraps.
    let (gw, gh) = (12usize, 9usize);
    let wb = vec![1u8; gw * gh];
    assert!(build_coast_reach(&[], &wb, gw, gh).iter().all(|&v| v == 0.0));
    let off = vec![vec![(-3.5, 2.5), (99.5, 2.5), (2.5, -9.5)]];
    assert!(
        build_coast_reach(&off, &wb, gw, gh).iter().all(|&v| v == 0.0),
        "an off-grid point stamped something"
    );
}

// --- Suitability explanation (causal-chain explainer) -------------
//
// The load-bearing property is that the explanation is a real
// decomposition of `build_settlement_suitability`, not a lookalike --
// so these tests reconstruct that function's own output from the
// explainer and demand exact equality, over a whole synthetic field.

/// A small, deliberately varied synthetic world: land and sea, a lake,
/// a river of rising order, differing soil/rain/slope/flood/resources,
/// so the terms below are genuinely exercised rather than all zero.
struct SuitFixture {
    gw: usize,
    gh: usize,
    sea: f64,
    soil: Vec<f32>,
    water: Vec<f32>,
    carrying_cap: Vec<f32>,
    field: Vec<f32>,
    slope_n: Vec<f32>,
    wb: Vec<u8>,
    corridor: Vec<f32>,
    landmass: Vec<f32>,
    flow: Vec<f32>,
    river_order: Vec<i16>,
    river_reach: Vec<f32>,
    coast_reach: Vec<f32>,
    rain: Vec<f32>,
    flood: Vec<f32>,
    slope_raw: Vec<f32>,
    res: ResourcePotentials,
}

/// Builds the shared suitability fixture: a 16x16 world with ocean in columns 0 to
/// 3, a lake block at x 10..13 and y 3..6, a river down column 9 of rising order,
/// smoothly varying soil, rain, slope, flood, corridor and resource fields, a
/// non-ore resource (clay) set high everywhere, and river and coast reach fields
/// traced the way production traces them. Every term of the suitability formula
/// is thereby non-trivial somewhere.
fn suit_fixture() -> SuitFixture {
    let (gw, gh) = (16usize, 16usize);
    let n = gw * gh;
    let sea = 0.42f64;
    let mut f = SuitFixture {
        gw,
        gh,
        sea,
        soil: vec![0.0; n],
        water: vec![0.0; n],
        carrying_cap: vec![0.0; n],
        field: vec![0.0; n],
        slope_n: vec![0.0; n],
        wb: vec![0u8; n],
        corridor: vec![0.0; n],
        landmass: vec![0.0; n],
        flow: vec![0.0; n],
        river_order: vec![0i16; n],
        river_reach: vec![0.0; n],
        coast_reach: vec![0.0; n],
        rain: vec![0.0; n],
        flood: vec![0.0; n],
        slope_raw: vec![0.0; n],
        res: ResourcePotentials {
            copper: vec![0.0; n],
            tin: vec![0.0; n],
            iron: vec![0.0; n],
            gold: vec![0.0; n],
            salt: vec![0.0; n],
            timber: vec![0.0; n],
            lead: vec![0.0; n],
            silver: vec![0.0; n],
            clay: vec![0.0; n],
            buildstone: vec![0.0; n],
            flint: vec![0.0; n],
            obsidian: vec![0.0; n],
            gems: vec![0.0; n],
            sulfur: vec![0.0; n],
            alum: vec![0.0; n],
        },
    };
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            let fx = x as f32 / gw as f32;
            let fy = y as f32 / gh as f32;
            // Left quarter is ocean; height rises eastward.
            f.field[i] = if x < 4 {
                0.20 + 0.04 * fx
            } else {
                0.45 + 0.5 * fx
            };
            f.soil[i] = 0.15 + 0.7 * fy;
            f.rain[i] = 0.10 + 0.75 * fx;
            f.water[i] = 0.9 - 0.5 * fx;
            f.carrying_cap[i] = 0.2 + 0.6 * (1.0 - fx) * fy;
            f.slope_n[i] = 0.3 + 2.0 * fx;
            f.slope_raw[i] = (0.02 + 0.05 * fx) / gw as f32;
            f.flood[i] = if y == 8 { 0.35 } else { 0.02 };
            f.corridor[i] = if y == 6 { 0.8 } else { 0.1 };
            f.landmass[i] = if x < 4 { 0.0 } else { 0.35 + 0.5 * fx };
            f.rain[i] = f.rain[i].min(0.99);
            if x < 4 {
                f.wb[i] = 1; // ocean
            }
            f.res.iron[i] = 0.3 * fy;
            f.res.copper[i] = 0.2 * fx;
            f.res.timber[i] = 0.4 * (1.0 - fx);
            f.res.gold[i] = if x == 12 && y == 12 { 0.9 } else { 0.0 };
            // Clay is NOT in SUIT_RESOURCE_KEYS -- set it high to prove
            // the mineral term genuinely ignores the non-ore six.
            f.res.clay[i] = 1.0;
        }
    }
    // A lake block, and a river running down column 9 with rising order.
    for y in 3..6 {
        for x in 10..13 {
            f.wb[y * gw + x] = 2;
        }
    }
    for y in 0..gh {
        let i = y * gw + 9;
        f.river_order[i] = (y / 4) as i16 + 1;
        f.flow[i] = 50.0 + 400.0 * y as f32;
    }
    // Column 9 traced as one real polyline, so the river term is a real
    // reach field and not a hand-written raster -- the explainer has to
    // reproduce what production actually feeds it.
    let column9: Vec<(f64, f64)> = (0..gh).map(|y| (9.5, y as f64 + 0.5)).collect();
    f.river_reach = build_river_reach(&[column9], &f.river_order, gw, gh);
    // ... and the coast likewise traced off the fixture's own height
    // field rather than hand-written, for the same reason: the explainer
    // has to reproduce what production actually feeds it. The ocean is
    // the `x < 4` block above, so the level set of `field` at `sea` runs
    // down the x = 3.5 block edge.
    f.coast_reach = build_coast_reach(
        &cartalith_terrain::vector::trace_coastline(&f.field, gw, gh, sea),
        &f.wb,
        gw,
        gh,
    );
    f
}

/// The full production-style `SuitabilityCtx` over fixture `f` (every optional
/// field present, flow threshold 300), borrowing from `f` for the context's
/// lifetime.
fn suit_ctx(f: &SuitFixture) -> SuitabilityCtx<'_> {
    SuitabilityCtx {
        water_bodies: Some(&f.wb),
        corridor: Some(&f.corridor),
        landmass: Some(&f.landmass),
        flow: Some(&f.flow),
        river_reach: Some(&f.river_reach),
        coast_reach: Some(&f.coast_reach),
        river_front: None,
        confluence: None,
        resources: Some(&f.res),
        rain: Some(&f.rain),
        flood: Some(&f.flood),
        slope_raw: Some(&f.slope_raw),
        flow_thresh: 300.0,
    }
}

/// Protects: THE test: for every cell of a real field, the explainer's `score`
/// must equal `build_settlement_suitability`'s own output exactly. If
/// anyone edits one function's arithmetic without the other, this
/// fails -- which is the whole point of having it.
#[test]
fn explanation_reconstructs_real_suitability() {
    // Protects: for every cell of a real field the explainer's score equals
    //   `build_settlement_suitability`'s own output exactly and its terms sum to z,
    //   so the two functions' arithmetic cannot drift apart unnoticed.
    let f = suit_fixture();
    let ctx = suit_ctx(&f);
    let real = build_settlement_suitability(
        &f.soil,
        &f.water,
        &f.carrying_cap,
        &f.field,
        &f.slope_n,
        f.gw,
        f.gh,
        f.sea,
        Some(&ctx),
    );
    let mut scored = 0usize;
    for y in 0..f.gh {
        for x in 0..f.gw {
            let e = explain_settlement_suitability(
                &f.soil,
                &f.water,
                &f.carrying_cap,
                &f.field,
                &f.slope_n,
                f.gw,
                f.gh,
                f.sea,
                Some(&ctx),
                x,
                y,
            );
            assert_eq!(
                e.score,
                real[y * f.gw + x],
                "explanation diverged at ({x},{y})"
            );
            if e.excluded.is_none() {
                scored += 1;
                // A scored cell must also reconstruct z from its own terms.
                let sum: f64 = e.terms.iter().map(|t| t.contribution).sum();
                assert!(
                    (sum - e.z).abs() < 1e-12,
                    "terms don't sum to z at ({x},{y})"
                );
            }
        }
    }
    // Guard against a vacuous pass: the fixture must really have land.
    assert!(
        scored > 100,
        "fixture produced too few scored cells: {scored}"
    );
}

/// Protects: Ruling EX's river frontage raster (owner report 2026-11-14) and
/// its reach floor (the follow-up of the same day): the full order tier on
/// the traced river's own cell, a linear fall to exactly zero at
/// `SUIT_RIVER_FRONT_M` = 625 m where that is longer than 1.5 cells (1.6
/// cells at 391 m a cell), and at the 1.5-cell floor where it is not (at
/// 2 083 m a cell 625 m is 0.3 cells, which reached nothing but the river's
/// own cell and left the owner's town #6 with no gradient to its river);
/// and Ruling N's tiers (order 1 earns nothing). Literals, not the formula.
/// Moved 2026-11-14: the 2 083 m leg asserted one scored cell, the
/// pre-floor behaviour the follow-up replaced. MUTATION:
/// `SUIT_RIVER_FRONT_M` 625 -> 1250 moves the 391 m neighbours; the floor
/// 1.5 -> 1.0 or dropped empties the 2 083 m neighbours.
#[test]
fn river_front_reaches_half_the_town_box_in_metres() {
    assert_eq!(SUIT_RIVER_FRONT_M, 625.0, "half SITE_HM (1 250 m)");
    assert_eq!(SUIT_RIVER_FRONT_MIN_CELLS, 1.5);
    assert_eq!(river_front_reach_cells(0.0), 0.0, "no cell size, no reach");
    let (gw, gh) = (9usize, 9usize);
    let mut order = vec![1i16; gw * gh];
    order[4 * gw + 4] = 4;
    let poly = vec![vec![(4.5, 4.5)]];
    // 2 048 cells over 800 km: 390.625 m a cell, reach 1.6 cells.
    let r = build_river_front(&poly, &order, gw, gh, 390.625);
    let at = |x: usize, y: usize| r[y * gw + x] as f64;
    assert_eq!(at(4, 4), 1.0, "the river's own cell, order 4");
    assert!((at(5, 4) - 0.375).abs() < 1e-6, "one cell (391 m) off: 1 - 1/1.6, got {}", at(5, 4));
    assert!((at(5, 5) - 0.116_116_5).abs() < 1e-6, "a diagonal (552 m) off: 1 - sqrt(2)/1.6, got {}", at(5, 5));
    assert_eq!(at(6, 4), 0.0, "two cells (781 m) off is past 625 m");
    // 384 cells over 800 km: 2 083 m a cell; 625 m is 0.3 cells, so the
    // 1.5-cell floor is the reach: the river's cell and its eight neighbours.
    let r = build_river_front(&poly, &order, gw, gh, 2083.333);
    let at = |x: usize, y: usize| r[y * gw + x] as f64;
    assert_eq!(at(4, 4), 1.0);
    assert!((at(5, 4) - 1.0 / 3.0).abs() < 1e-6, "one cell off: 1 - 1/1.5, got {}", at(5, 4));
    assert!((at(3, 5) - 0.057_190_96).abs() < 1e-6, "a diagonal off: 1 - sqrt(2)/1.5, got {}", at(3, 5));
    assert_eq!(r.iter().filter(|&&v| v > 0.0).count(), 9, "the river's cell and its eight neighbours");
    // Ruling N's tiers: order 2 is 0.3, order 1 nothing.
    order[4 * gw + 4] = 2;
    assert!((build_river_front(&poly, &order, gw, gh, 390.625)[4 * gw + 4] - 0.3).abs() < 1e-6);
    order[4 * gw + 4] = 1;
    assert!(build_river_front(&poly, &order, gw, gh, 390.625).iter().all(|&v| v == 0.0), "a brook earns nothing");
    // No cell size is no reach, not a division by zero.
    assert!(build_river_front(&poly, &order, gw, gh, 0.0).iter().all(|&v| v == 0.0));
}

/// Protects: Ruling EX's follow-up "on the river" raster (owner 2026-11-14):
/// a cell is on the river when the traced SEGMENT, not only its vertices,
/// passes within 625 m of the cell's centre, at every cell size. Literals.
/// MUTATION: measuring to the vertex instead of the segment fails the
/// 800 m diagonal leg; `SUIT_RIVER_FRONT_M` 625 -> 1250 marks the 781 m row.
#[test]
fn river_on_marks_cells_the_river_passes_within_625_m_of() {
    let (gw, gh) = (9usize, 9usize);
    let at = |v: &[bool], x: usize, y: usize| v[y * gw + x];
    let line = vec![vec![(1.5, 4.5), (7.5, 4.5)]];
    let on = build_river_on(&line, gw, gh, 390.625);
    assert!(at(&on, 1, 4) && at(&on, 4, 4) && at(&on, 7, 4), "the river's own cells");
    assert!(at(&on, 4, 5) && at(&on, 4, 3), "one cell (391 m) off");
    assert!(!at(&on, 4, 6) && !at(&on, 4, 2), "two cells (781 m) off");
    assert!(at(&on, 0, 4) && !at(&on, 0, 6), "past the end: 391 m in, 874 m out");
    let coarse = build_river_on(&line, gw, gh, 2083.333);
    assert_eq!(coarse.iter().filter(|&&b| b).count(), 7, "at 2 083 m a cell only the river's own seven cells");
    // Cell (1, 0)'s centre is 0.707 cells from this diagonal, 1 cell from either vertex.
    let diag = vec![vec![(0.5, 0.5), (2.5, 2.5)]];
    assert!(at(&build_river_on(&diag, gw, gh, 800.0), 1, 0), "566 m from the segment at 800 m a cell");
    assert!(!at(&build_river_on(&diag, gw, gh, 1000.0), 1, 0), "707 m is past 625 m");
    assert!(at(&build_river_on(&[vec![(3.5, 3.5)]], gw, gh, 390.625), 3, 3), "a one-point line marks its cell");
    assert!(build_river_on(&line, gw, gh, 0.0).iter().all(|&b| !b), "no cell size marks nothing");
    assert!(build_river_on(&[], gw, gh, 390.625).iter().all(|&b| !b), "no river marks nothing");
}

/// Protects: the river constraint (Ruling EX's follow-up, owner 2026-11-14):
/// a town beside its river moves onto the highest-suitability cell on it
/// within reach that the caller accepts, the nearer on a tie; a town already
/// on its river, one with no river in reach, and one whose every river cell
/// is refused all stay. MUTATION: ignoring `ok` lands on the refused cell;
/// taking the nearest cell instead of the best lands on (5, 4).
#[test]
fn a_town_beside_its_river_moves_onto_the_best_cell_on_it() {
    let (gw, gh) = (11usize, 9usize);
    let mut on = vec![false; gw * gh];
    for y in 0..gh {
        on[y * gw + 5] = true; // a river down column 5
    }
    let mut suit = vec![0.5f32; gw * gh];
    suit[6 * gw + 5] = 0.9;
    suit[2 * gw + 5] = 0.8;
    let any = |_: usize, _: usize| true;
    assert_eq!(civ_settle_on_river(2, 4, &on, &suit, gw, gh, 2, any), None, "column 5 is three cells off, past a reach of 2");
    assert_eq!(civ_settle_on_river(2, 4, &on, &suit, gw, gh, 3, any), Some((5, 6)), "the best-ranked cell on the river");
    assert_eq!(
        civ_settle_on_river(2, 4, &on, &suit, gw, gh, 3, |x, y| (x, y) != (5, 6)),
        Some((5, 2)),
        "the next best when that one is refused"
    );
    assert_eq!(civ_settle_on_river(5, 4, &on, &suit, gw, gh, 3, any), None, "already on its river");
    let flat = vec![0.5f32; gw * gh];
    assert_eq!(civ_settle_on_river(3, 4, &on, &flat, gw, gh, 3, any), Some((5, 4)), "a tie goes to the nearer cell");
    assert_eq!(civ_settle_on_river(2, 4, &on, &suit, gw, gh, 3, |_, _| false), None, "every cell refused: it stays");
}

/// Protects: the river constraint's wiring into placement (Ruling EX's
/// follow-up): with `Some` a town three cells from the river is placed on
/// it; with `None` (the reference boundary) it stays where suitability put
/// it, and `place_settlements_with_counts` is that `None`.
/// MUTATION: skipping the constraint in `place_settlements_on_rivers` leaves
/// the town at x = 10.
#[test]
fn placement_puts_a_river_town_on_its_river_only_when_asked() {
    let (gw, gh) = (24usize, 20usize);
    let n = gw * gh;
    let field = vec![0.6f32; n];
    let wb = vec![0u8; n];
    let lake_fill = vec![0.0f32; n];
    let zeros = vec![0.0f32; n];
    let mut suit = vec![0.5f32; n];
    suit[10 * gw + 10] = 0.9;
    let seeds = vec![SettlementSeed { x: 10, y: 10, score: 0.9 }];
    let mut on = vec![false; n];
    for y in 0..gh {
        on[y * gw + 13] = true;
    }
    let place = |river: Option<RiverOn<'_>>| {
        place_settlements_on_rivers(&seeds, &suit, &field, &wb, &lake_fill, gw, gh, 0.2, false, 1, &zeros, &zeros, 1.0, 800.0, None, river, false, false, false)
    };
    let off = place(None);
    assert_eq!((off[0].x, off[0].y), (10, 10), "premise: suitability put it at (10, 10)");
    let plain = place_settlements_with_counts(&seeds, &suit, &field, &wb, &lake_fill, gw, gh, 0.2, false, 1, &zeros, &zeros, 1.0, 800.0, None);
    assert_eq!(plain, off, "the plain entry point is the constraint switched off");
    let moved = place(Some(RiverOn { on: &on, reach: 5 }));
    assert_eq!((moved[0].x, moved[0].y), (13, 10), "three cells east onto the river, the nearest of equal cells");
    assert_eq!(place(Some(RiverOn { on: &on, reach: 2 }))[0].x, 10, "a river past the reach leaves it");
}

#[test]
fn a_port_candidate_is_nudged_onto_the_shore_only_when_asked() {
    // Protects: Ruling FI items 1 and 3 (owner 2026-11-16) in placement: sea
    // west of x = 10 on a 64-cell grid of 0.8 km cells (51.2 km), so only a
    // town at x = 10 has sea in its 1.7 km box (the shore crosses at
    // x = 9.55). A town at x = 15 is a port candidate (ocean within the
    // 6-cell radius) with no sea in its box: with `shore` it moves to x = 10
    // and keeps its badge; without, it stays at x = 15 (the reference). A
    // town at x = 40 has no ocean in the radius and never moves.
    // MUTATION: skipping the nudge, nudging a town the radius test did not
    // badge, or not re-taking the badge at the new cell (the basin case at
    // the end) fails a bar.
    let (gw, gh) = (64usize, 40usize);
    let n = gw * gh;
    let field: Vec<f32> = (0..n).map(|i| if i % gw < 10 { 0.2 } else { 0.6 }).collect();
    let wb: Vec<u8> = (0..n).map(|i| u8::from(i % gw < 10)).collect();
    let lake_fill = vec![0.0f32; n];
    let zeros = vec![0.0f32; n];
    let mut suit = vec![0.5f32; n];
    suit[20 * gw + 15] = 0.9;
    suit[20 * gw + 40] = 0.85;
    let seeds = vec![SettlementSeed { x: 15, y: 20, score: 0.9 }, SettlementSeed { x: 40, y: 20, score: 0.85 }];
    let (sea, km) = (0.42, 51.2);
    let place = |shore: bool| place_settlements_on_rivers(&seeds, &suit, &field, &wb, &lake_fill, gw, gh, sea, false, 1, &zeros, &zeros, 1.0, km, None, None, shore, false, false);
    let box_sea = |x: usize, y: usize| urban_adapter::um_box_has_sea(&field, &wb, gw, gh, sea, km, x as f64, y as f64);
    assert!(box_sea(10, 20) && !box_sea(11, 20), "premise: only x = 10 has sea in the box");
    let off = place(false);
    assert_eq!((off[0].x, off[0].y, off[0].coastal), (15, 20, true), "premise: a port candidate with no sea in its box at x = 15");
    assert_eq!((off[1].x, off[1].coastal), (40, false), "premise: an inland town");
    let on = place(true);
    assert_eq!((on[0].x, on[0].y), (10, 20), "the port candidate moves to the shore, the nearest cell with sea in its box");
    assert!(on[0].coastal, "and is badged where it now stands");
    assert_eq!((on[1].x, on[1].y, on[1].coastal), (40, 20, false), "an inland town never moves");
    // The same low ground not classified as ocean (`wb` 0, as a basin below
    // sea level the water-body pass did not call ocean): its box test still
    // sees "sea", but the radius test does not badge the town, so it is no
    // port candidate and stays.
    let wb0 = vec![0u8; n];
    let basin = place_settlements_on_rivers(&seeds, &suit, &field, &wb0, &lake_fill, gw, gh, sea, false, 1, &zeros, &zeros, 1.0, km, None, None, true, false, false);
    assert_eq!((basin[0].x, basin[0].coastal), (15, false), "not a port candidate: not moved");
    // The badge is re-taken where the town lands: ocean (`wb` 1) only at x < 2, and a low basin the
    // water-body pass did not call ocean (`wb` 0) east of x = 12. The town at x = 7 is a port
    // candidate (ocean 6 cells west); the nearest sea box is x = 11 on the basin's shore (4 cells,
    // against 5 to x = 2), where no ocean lies within the radius, so it moves and loses its badge.
    let field2: Vec<f32> = (0..n).map(|i| if i % gw < 2 || (12..20).contains(&(i % gw)) { 0.2 } else { 0.6 }).collect();
    let wb2: Vec<u8> = (0..n).map(|i| u8::from(i % gw < 2)).collect();
    let mut suit2 = vec![0.5f32; n];
    suit2[20 * gw + 7] = 0.9;
    let seeds2 = vec![SettlementSeed { x: 7, y: 20, score: 0.9 }];
    let place2 = |shore: bool| place_settlements_on_rivers(&seeds2, &suit2, &field2, &wb2, &lake_fill, gw, gh, sea, false, 1, &zeros, &zeros, 1.0, km, None, None, shore, false, false);
    let off2 = place2(false);
    assert_eq!((off2[0].x, off2[0].coastal), (7, true), "premise: a port candidate at x = 7");
    let on2 = place2(true);
    assert_eq!(on2[0].x, 11, "moved to the nearest sea box, on the basin");
    assert!(!on2[0].coastal, "no ocean in the radius where it now stands: no badge");
}

#[test]
fn port_reach_badges_only_towns_within_about_4_km_of_the_ocean() {
    // Protects: Ruling FK item 2 (owner 2026-11-16, `civ.port_reach`) in
    // placement, on the shore-nudge fixture above: ocean west of x = 10 on
    // 0.8 km cells, sea in the town box only at x = 10. A town at x = 13 is
    // 4 cells (3.2 km) from the ocean, one at x = 15 is 6 cells (4.8 km).
    // Off, the reference's 6-cell radius badges both and the shore nudge
    // moves both towards the sea; on, the radius is 5 cells (4 km), so the
    // town at x = 15 is no port candidate and stays inland unbadged, while
    // the one at x = 13 is still nudged to the shore (x = 10) and badged.
    // MUTATION: ignoring `port_reach` (the reference radius), or a radius
    // of 6 cells for 4 km, fails the x = 15 bar; a radius under 4 cells
    // fails the x = 13 bar.
    let (gw, gh) = (64usize, 40usize);
    let n = gw * gh;
    let field: Vec<f32> = (0..n).map(|i| if i % gw < 10 { 0.2 } else { 0.6 }).collect();
    let wb: Vec<u8> = (0..n).map(|i| u8::from(i % gw < 10)).collect();
    let lake_fill = vec![0.0f32; n];
    let zeros = vec![0.0f32; n];
    let mut suit = vec![0.5f32; n];
    suit[10 * gw + 13] = 0.9;
    suit[30 * gw + 15] = 0.85;
    let seeds = vec![SettlementSeed { x: 13, y: 10, score: 0.9 }, SettlementSeed { x: 15, y: 30, score: 0.85 }];
    let (sea, km) = (0.42, 51.2);
    let place = |reach: bool| place_settlements_on_rivers(&seeds, &suit, &field, &wb, &lake_fill, gw, gh, sea, false, 1, &zeros, &zeros, 1.0, km, None, None, true, reach, false);
    let off = place(false);
    assert_eq!((off[0].x, off[0].coastal, off[1].x, off[1].coastal), (10, true, 10, true), "premise: off, both are port candidates and both reach the shore");
    let on = place(true);
    assert_eq!((on[0].x, on[0].y, on[0].coastal), (10, 10, true), "3.2 km from the ocean: still a port candidate, nudged to the shore");
    assert_eq!((on[1].x, on[1].y, on[1].coastal), (15, 30, false), "4.8 km from the ocean: past about 4 km, no port and not moved");
}

#[test]
fn port_radius_cells_is_about_4_km_on_and_the_reference_off() {
    // Protects: `civ_port_radius_cells` (Ruling FK item 2): literals at the
    // census grids (800 km over 384 and 2 048 cells), the reference's
    // `max(6, floor(gw / 60))` with the switch off, and the one-cell floor
    // on a coarse grid. MUTATION: `floor` for `round` gives 1 at 384;
    // dropping the floor gives 0 at 100 km a cell.
    assert_eq!(civ_port_radius_cells(384, 800.0 / 384.0, true), 2);
    assert_eq!(civ_port_radius_cells(2048, 800.0 / 2048.0, true), 10);
    assert_eq!(civ_port_radius_cells(384, 800.0 / 384.0, false), 6);
    assert_eq!(civ_port_radius_cells(2048, 800.0 / 2048.0, false), 34);
    assert_eq!(civ_port_radius_cells(64, 100.0, true), 1);
}

#[test]
fn civ_settle_on_shore_takes_the_nearest_sea_box_and_keeps_to_the_river() {
    // Protects: Ruling FI's ranking (`civ_settle_on_shore`): a town whose box
    // already holds sea stays; otherwise the nearest accepted cell with sea
    // within `reach` (Euclidean); a town on its river prefers a river cell
    // even when a dry one is nearer; `ok` refusing every candidate, or a
    // shore past the reach, leaves it. MUTATION: ranking suitability before
    // distance, dropping the river preference, or skipping `ok` fails a bar.
    let (gw, gh) = (20usize, 20usize);
    // Sea boxes: column x = 4, everywhere.
    let has_sea = |x: usize, _y: usize| x == 4;
    let suit = vec![0.5f32; gw * gh];
    let any = |_: usize, _: usize| true;
    assert_eq!(civ_settle_on_shore(4, 10, 5, None, &suit, gw, gh, has_sea, any), None, "sea in its box: it stays");
    assert_eq!(civ_settle_on_shore(7, 10, 5, None, &suit, gw, gh, has_sea, any), Some((4, 10)), "the nearest sea box");
    // Suitability does not outrank distance: (4, 8) is better but farther.
    let mut s2 = suit.clone();
    s2[8 * gw + 4] = 0.9;
    assert_eq!(civ_settle_on_shore(7, 10, 5, None, &s2, gw, gh, has_sea, any), Some((4, 10)), "distance before suitability");
    // ...but breaks a distance tie: (4, 9) and (4, 11) are equally near (4, 10)'s row neighbours.
    let refuse_row = |x: usize, y: usize| !(x == 4 && y == 10);
    let mut s3 = suit.clone();
    s3[11 * gw + 4] = 0.9;
    assert_eq!(civ_settle_on_shore(7, 10, 5, None, &s3, gw, gh, has_sea, refuse_row), Some((4, 11)), "a tie goes to suitability");
    // A town on its river (column-row 12 river cells) prefers a river cell.
    let mut on = vec![false; gw * gh];
    for x in 4..=7 {
        on[12 * gw + x] = true;
    }
    on[10 * gw + 7] = true; // the town's own cell is on the river
    assert_eq!(civ_settle_on_shore(7, 10, 5, Some(&on), &suit, gw, gh, has_sea, any), Some((4, 12)), "down its river to the mouth");
    // A town off the river ignores it.
    on[10 * gw + 7] = false;
    assert_eq!(civ_settle_on_shore(7, 10, 5, Some(&on), &suit, gw, gh, has_sea, any), Some((4, 10)), "off the river: the nearest");
    assert_eq!(civ_settle_on_shore(7, 10, 5, None, &suit, gw, gh, has_sea, |_, _| false), None, "every cell refused: it stays");
    assert_eq!(civ_settle_on_shore(10, 10, 5, None, &suit, gw, gh, has_sea, any), None, "the shore past the reach: it stays");
    // The reach is a circle: a sea box at (+4, +4) is inside the 5-cell square but 5.66 cells away.
    let corner = |x: usize, y: usize| (x, y) == (14, 14);
    assert_eq!(civ_settle_on_shore(10, 10, 5, None, &suit, gw, gh, corner, any), None, "the square's corner is past the reach");
    assert_eq!(civ_settle_on_shore(10, 10, 6, None, &suit, gw, gh, corner, any), Some((14, 14)), "control: inside a 6-cell reach");
}

/// Protects: the river constraint in village seeding (Ruling EX's follow-up):
/// an accepted village three cells from the river is seeded on it with
/// `Some`, at its own cell with `None`, and the two draw the same name (the
/// stream is consumed the same way). MUTATION: pushing the candidate's own
/// cell instead of the moved one leaves x at 30.
#[test]
fn a_village_beside_its_river_is_seeded_on_it_only_when_asked() {
    let (gw, gh) = (40usize, 40usize);
    let n = gw * gh;
    let field = vec![1.0f32; n];
    let wb = vec![0u8; n];
    let lake_fill = vec![0.0f32; n];
    let mut suit = vec![0.30f32; n];
    suit[30 * gw + 30] = 0.9; // above SETTLE_SEED_THRESH: accepted whatever the roll
    let places = vec![NamedSettlement {
        tid: 0,
        placement: SettlementPlacement { x: 5, y: 5, suit: 0.9, faction: 1, capital: true, kind: SettlementKind::Capital, coastal: false },
        name: "Capital".to_string(),
        pop: 15000,
    }];
    let mut on = vec![false; n];
    for y in 0..gh {
        on[y * gw + 33] = true;
    }
    let seed = |river: Option<RiverOn<'_>>| {
        let mut rng = cartalith_rng::Mulberry32::new(1);
        civ_seed_villages_on_rivers(&places, &[], 1, 1.0, &mut rng, &suit, &field, &wb, &lake_fill, gw, gh, 0.0, 40.0, &[], river)
    };
    let off = seed(None);
    assert_eq!(off.len(), 1, "premise: one village");
    assert_eq!((off[0].x, off[0].y), (30, 30));
    let on_v = seed(Some(RiverOn { on: &on, reach: 5 }));
    assert_eq!((on_v[0].x, on_v[0].y), (33, 30), "seeded on the river");
    assert_eq!(on_v[0].name, off[0].name, "the same name draw");
}

/// Protects: Ruling EX's term in the ranking: switched off (`None`, the
/// reference boundary) the explanation lists no frontage row (that the
/// score itself is unchanged is the suitability goldens' job: they pass
/// `None` and still match the reference); switched on
/// it adds exactly `SUIT_W_FULL_RIVER_FRONT` (0.25, a literal) times the
/// raster to `z` and the explainer still reconstructs the score.
/// MUTATION: the weight 0.25 -> 0.14 fails the `z` delta.
#[test]
fn river_front_is_one_more_term_and_nothing_when_off() {
    assert_eq!(SUIT_W_FULL_RIVER_FRONT, 0.25);
    let f = suit_fixture();
    let off = suit_ctx(&f);
    let rf: Vec<f32> = (0..f.gw * f.gh).map(|i| if i % 7 == 0 { 1.0 } else { 0.4 }).collect();
    let on = SuitabilityCtx { river_front: Some(&rf), ..suit_ctx(&f) };
    let run = |c: &SuitabilityCtx| {
        build_settlement_suitability(&f.soil, &f.water, &f.carrying_cap, &f.field, &f.slope_n, f.gw, f.gh, f.sea, Some(c))
    };
    let (a, b) = (run(&off), run(&on));
    assert_ne!(a, b, "premise: the term moves the score");
    let mut checked = 0;
    for y in 0..f.gh {
        for x in 0..f.gw {
            let ex = |c: &SuitabilityCtx| {
                explain_settlement_suitability(&f.soil, &f.water, &f.carrying_cap, &f.field, &f.slope_n, f.gw, f.gh, f.sea, Some(c), x, y)
            };
            let (e0, e1) = (ex(&off), ex(&on));
            assert_eq!(e1.score, b[y * f.gw + x], "the explainer reconstructs the on score at ({x},{y})");
            if e0.excluded.is_some() {
                continue;
            }
            assert!(!e0.terms.iter().any(|t| t.key == "river_frontage"), "off lists no frontage row");
            let want = 0.25 * rf[y * f.gw + x] as f64;
            assert!((e1.z - e0.z - want).abs() < 1e-12, "z moves by 0.25 x frontage at ({x},{y})");
            checked += 1;
        }
    }
    assert!(checked > 100, "a vacuous pass: {checked} scored cells");
}

/// Protects: finding F36: the confluence term and the stronger coast term are one more
/// pair of rows and nothing when off. Switched on, `z` moves by exactly
/// 0.15 (a literal) times the confluence raster plus 0.10 (a literal) times
/// the cell's own coastal value, and the explainer reconstructs the score.
/// MUTATION: 0.15 -> 0.14, 0.10 -> 0.14, or dropping the coast addend fails
/// the `z` delta; adding the term when `confluence` is `None` fails the
/// off-is-unchanged check.
#[test]
fn confluence_and_coast_extra_are_two_more_terms_and_nothing_when_off() {
    assert_eq!((SUIT_W_SITE_CONFLUENCE, SUIT_W_SITE_COAST), (0.15, 0.10));
    let f = suit_fixture();
    let off = suit_ctx(&f);
    let cf: Vec<f32> = (0..f.gw * f.gh).map(|i| if i % 5 == 0 { 0.7 } else { 0.0 }).collect();
    let on = SuitabilityCtx { confluence: Some(&cf), ..suit_ctx(&f) };
    let run = |c: &SuitabilityCtx| {
        build_settlement_suitability(&f.soil, &f.water, &f.carrying_cap, &f.field, &f.slope_n, f.gw, f.gh, f.sea, Some(c))
    };
    let (a, b) = (run(&off), run(&on));
    assert_ne!(a, b, "premise: the terms move the score");
    let (mut checked, mut coastal) = (0, 0);
    for y in 0..f.gh {
        for x in 0..f.gw {
            let ex = |c: &SuitabilityCtx| {
                explain_settlement_suitability(&f.soil, &f.water, &f.carrying_cap, &f.field, &f.slope_n, f.gw, f.gh, f.sea, Some(c), x, y)
            };
            let (e0, e1) = (ex(&off), ex(&on));
            assert_eq!(e1.score, b[y * f.gw + x], "the explainer reconstructs the on score at ({x},{y})");
            if e0.excluded.is_some() {
                continue;
            }
            assert!(!e0.terms.iter().any(|t| t.key == "river_confluence" || t.key == "coast_extra"), "off lists no rows");
            let coast = e0.terms.iter().find(|t| t.key == "coastal_access").map_or(0.0, |t| t.value);
            coastal += usize::from(coast > 0.0);
            let want = 0.15 * cf[y * f.gw + x] as f64 + 0.10 * coast;
            assert!((e1.z - e0.z - want).abs() < 1e-12, "z moves by the two terms at ({x},{y})");
            checked += 1;
        }
    }
    assert!(checked > 100 && coastal > 0, "a vacuous pass: {checked} cells, {coastal} coastal");
}

/// Protects: finding F36's raster: a cell two polylines pass through is a confluence,
/// valued by the joined river's tier and fading over 3 cells; a lone river, a
/// brook meeting a brook (order 1, tier 0) and far cells read 0.
/// MUTATION: `n >= 2` -> `n >= 1` lights a lone river; -> `n >= 3` loses the
/// junction; the tier lookup or reach changes move the literal values.
#[test]
fn river_confluence_marks_where_two_traced_rivers_meet() {
    let (gw, gh) = (30usize, 12usize);
    let trunk: Vec<(f64, f64)> = (2..28).map(|x| (x as f64 + 0.5, 5.5)).collect();
    // The tributary ends on the trunk's cell (14, 5), as `trace_river_polylines` ends one.
    let trib: Vec<(f64, f64)> = (0..6).map(|y| (14.5, y as f64 + 0.5)).collect();
    let mut order = vec![0i16; gw * gh];
    for x in 2..28 {
        order[5 * gw + x] = 3;
    }
    for y in 0..5 {
        order[y * gw + 14] = 2;
    }
    let at = |r: &[f32], x: usize, y: usize| r[y * gw + x];
    let r = build_river_confluence(&[trunk.clone(), trib], &order, gw, gh);
    assert!((at(&r, 14, 5) - 0.7).abs() < 1e-6, "the junction reads the order-3 tier");
    assert!((at(&r, 15, 5) - 0.7 * (1.0 - 1.0 / 3.0)).abs() < 1e-6, "one cell off fades by 1/3");
    assert_eq!(at(&r, 20, 5), 0.0, "far along the trunk reads 0");
    let lone = build_river_confluence(&[trunk.clone()], &order, gw, gh);
    assert!(lone.iter().all(|&v| v == 0.0), "a lone river has no confluence");
    let mut brooks = vec![0i16; gw * gh];
    brooks[5 * gw + 14] = 1;
    let trib2: Vec<(f64, f64)> = (0..6).map(|y| (14.5, y as f64 + 0.5)).collect();
    let b = build_river_confluence(&[trunk, trib2], &brooks, gw, gh);
    assert!(b.iter().all(|&v| v == 0.0), "a brook meeting a brook earns nothing");
}

/// Protects: same equality demand on the no-context branch, which uses a
/// different weight set and a different extra term.
#[test]
fn explanation_reconstructs_real_suitability_base_weights() {
    // Protects: the same exact equality holds on the no-context branch, which uses a
    //   different weight set and a different extra term.
    let f = suit_fixture();
    let real = build_settlement_suitability(
        &f.soil,
        &f.water,
        &f.carrying_cap,
        &f.field,
        &f.slope_n,
        f.gw,
        f.gh,
        f.sea,
        None,
    );
    for y in 0..f.gh {
        for x in 0..f.gw {
            let e = explain_settlement_suitability(
                &f.soil,
                &f.water,
                &f.carrying_cap,
                &f.field,
                &f.slope_n,
                f.gw,
                f.gh,
                f.sea,
                None,
                x,
                y,
            );
            assert_eq!(
                e.score,
                real[y * f.gw + x],
                "base-weight explanation diverged at ({x},{y})"
            );
        }
    }
}

/// Protects: an excluded cell reports its reason (`below_sea_level` is tested
/// before `water_body`), a zero score and no terms.
#[test]
fn explanation_reports_why_a_cell_was_excluded() {
    let f = suit_fixture();
    let ctx = suit_ctx(&f);
    // Column 0 is ocean: below sea level AND flagged as a water body --
    // the height test runs first, so that's the reason reported.
    let sea_cell = explain_settlement_suitability(
        &f.soil,
        &f.water,
        &f.carrying_cap,
        &f.field,
        &f.slope_n,
        f.gw,
        f.gh,
        f.sea,
        Some(&ctx),
        0,
        0,
    );
    assert_eq!(sea_cell.excluded, Some("below_sea_level"));
    assert_eq!(sea_cell.score, 0.0);
    assert!(sea_cell.terms.is_empty());

    // The lake block sits above sea level but is a water body.
    let lake_cell = explain_settlement_suitability(
        &f.soil,
        &f.water,
        &f.carrying_cap,
        &f.field,
        &f.slope_n,
        f.gw,
        f.gh,
        f.sea,
        Some(&ctx),
        11,
        4,
    );
    assert_eq!(lake_cell.excluded, Some("water_body"));
    assert_eq!(lake_cell.score, 0.0);
}

/// Protects: the explanation lists at least the full-context term set, ordered by
/// descending absolute contribution.
#[test]
fn explanation_terms_are_sorted_by_absolute_contribution() {
    let f = suit_fixture();
    let ctx = suit_ctx(&f);
    let e = explain_settlement_suitability(
        &f.soil,
        &f.water,
        &f.carrying_cap,
        &f.field,
        &f.slope_n,
        f.gw,
        f.gh,
        f.sea,
        Some(&ctx),
        9,
        12,
    );
    assert!(
        e.terms.len() >= 13,
        "expected the full-context term set, got {}",
        e.terms.len()
    );
    for w in e.terms.windows(2) {
        assert!(
            w[0].contribution.abs() >= w[1].contribution.abs(),
            "terms out of order: {} then {}",
            w[0].key,
            w[1].key
        );
    }
}

/// Protects: penalties must read as penalties -- a negative contribution, so the
/// UI can honestly say "held back by flood risk" rather than silently
/// presenting it as a positive reason.
#[test]
fn explanation_penalties_carry_negative_contributions() {
    // Protects: flood risk and islet penalty read as penalties (negative
    //   contribution or weight) so the UI can say a cell was held back, not present
    //   them as positive reasons.
    let f = suit_fixture();
    let ctx = suit_ctx(&f);
    // Row 8 carries the elevated flood value from the fixture.
    let e = explain_settlement_suitability(
        &f.soil,
        &f.water,
        &f.carrying_cap,
        &f.field,
        &f.slope_n,
        f.gw,
        f.gh,
        f.sea,
        Some(&ctx),
        7,
        8,
    );
    let flood = e
        .terms
        .iter()
        .find(|t| t.key == "flood_risk")
        .expect("flood term present");
    assert!(
        flood.value > 0.0 && flood.contribution < 0.0,
        "flood should penalise: {flood:?}"
    );
    let islet = e
        .terms
        .iter()
        .find(|t| t.key == "islet_penalty")
        .expect("islet term present");
    assert!(
        islet.weight < 0.0,
        "islet weight should be negative: {islet:?}"
    );
}

/// Protects: the mineral term reads only the nine ore keys. The fixture sets
/// clay (not an ore) to 1.0 everywhere, so a non-zero clay must not
/// leak into the mineral contribution.
#[test]
fn explanation_mineral_term_ignores_non_ore_resources() {
    // Protects: the mineral term reads only the nine ore keys: clay, set high in the
    //   fixture, does not leak into it.
    let f = suit_fixture();
    let ctx = suit_ctx(&f);
    // (5,0): fy=0 so iron/timber contribute little, copper small, gold 0.
    let e = explain_settlement_suitability(
        &f.soil,
        &f.water,
        &f.carrying_cap,
        &f.field,
        &f.slope_n,
        f.gw,
        f.gh,
        f.sea,
        Some(&ctx),
        5,
        0,
    );
    let mineral = e
        .terms
        .iter()
        .find(|t| t.key == "minerals")
        .expect("mineral term present");
    let ore_sum: f64 = SUIT_RESOURCE_KEYS
        .iter()
        .map(|k| resource_field(&f.res, k)[5] as f64)
        .sum();
    let expected = (ore_sum / (SUIT_RESOURCE_KEYS.len() as f64 / 3.0)).min(1.0);
    assert!(
        (mineral.value - expected).abs() < 1e-12,
        "clay leaked into the mineral term"
    );
}

// ---- Journey Planner milestone 2: transport mode selection ----

/// Protects: a species' own terrain override wins (camel on Deep Sand 0.85), and
/// a species without one falls through to the generic land-terrain row (horse
/// 0.50).
#[test]
fn animal_terrain_mod_uses_species_override_then_land_table() {
    // camel has an explicit Deep Sand override (0.85); horse has none, so
    // it falls through to the generic land-terrain row (Deep Sand: 0.50).
    assert_eq!(jp_animal_terrain_mod("camel", "Deep Sand"), 0.85);
    assert_eq!(jp_animal_terrain_mod("horse", "Deep Sand"), 0.50);
    assert_eq!(jp_animal_terrain_mod("horse", "Paved Road"), 1.50);
}

/// Protects: every `classify_biome` output maps to a Journey Planner biome key,
/// desert splits at the reference's own 10 degree boundary on both sides, and
/// the water biomes get the reference's default.
#[test]
fn biome_key_maps_every_classify_biome_output_and_splits_desert_by_temperature() {
    assert_eq!(jp_biome_key(BIOME_ICE, 5.0), "Tundra / Polar");
    assert_eq!(jp_biome_key(BIOME_TUNDRA, 5.0), "Tundra / Polar");
    assert_eq!(jp_biome_key(BIOME_BOREAL, 5.0), "Boreal Taiga");
    assert_eq!(jp_biome_key(BIOME_CONIFER, 5.0), "Boreal Taiga");
    assert_eq!(jp_biome_key(BIOME_TEMP_FOREST, 15.0), "Temperate Forest");
    assert_eq!(jp_biome_key(BIOME_TEMP_RAIN, 15.0), "Temperate Forest");
    assert_eq!(jp_biome_key(BIOME_GRASS, 20.0), "Steppe / Grassland");
    assert_eq!(jp_biome_key(BIOME_SAVANNA, 20.0), "Steppe / Grassland");
    assert_eq!(jp_biome_key(BIOME_SHRUB, 20.0), "Mediterranean Scrub");
    assert_eq!(jp_biome_key(BIOME_TROP_DRY, 28.0), "Tropical Jungle");
    assert_eq!(jp_biome_key(BIOME_TROP_WET, 28.0), "Tropical Jungle");
    // desert splits on the reference's own T<10 boundary, both sides:
    assert_eq!(jp_biome_key(BIOME_DESERT, 9.99), "Cold Desert / Badlands");
    assert_eq!(jp_biome_key(BIOME_DESERT, 10.0), "Hot Desert");
    // water biomes have no JP land-biome meaning -> reference's own default.
    assert_eq!(jp_biome_key(BIOME_OCEAN, 20.0), "Temperate Forest");
    assert_eq!(jp_biome_key(BIOME_LAKE, 20.0), "Temperate Forest");
}

/// Protects: terrain rules outrank biome rules when choosing the best animal (a
/// mountain pass picks mule even in desert, the v1.50 audit case), then a
/// desert biome picks camel, else the biome's own first animal.
#[test]
fn best_animal_for_context_terrain_rules_outrank_biome() {
    // v1.50 audit case: Mountain Pass picks mule even in a desert-like biome
    // (the bug this rule ordering fixed -- a camel used to win there).
    assert_eq!(
        jp_best_animal_for_context("Mountain Pass", "Hot Desert").key,
        "mule"
    );
    assert_eq!(
        jp_best_animal_for_context("Deep Sand", "Temperate Forest").key,
        "camel"
    );
    assert_eq!(
        jp_best_animal_for_context("Swamp / Marsh", "Temperate Forest").key,
        "donkey"
    );
    assert_eq!(
        jp_best_animal_for_context("Open Plains", "Steppe / Grassland").key,
        "horse"
    );
    assert_eq!(
        jp_best_animal_for_context("Snow / Ice", "Tundra / Polar").key,
        "mule"
    );
    assert_eq!(
        jp_best_animal_for_context("Forest Path", "Temperate Forest").key,
        "mule"
    );
    // no terrain rule, desert-like biome -> camel.
    assert_eq!(
        jp_best_animal_for_context("Open Plains", "Hot Desert").key,
        "camel"
    );
    // no terrain rule, non-desert biome -> biome's own bestAnimals[0].
    assert_eq!(
        jp_best_animal_for_context("Open Plains", "Wetlands / Marshes").key,
        "donkey"
    );
}

/// Protects: a route with no land stages defaults to mule and reports no switch.
#[test]
fn pick_species_for_route_empty_defaults_to_mule() {
    let pick = jp_pick_species_for_route(&[]);
    assert_eq!(pick.key, "mule");
    assert!(pick.switched.is_none());
}

/// Protects: stages that do not reach the bottleneck share threshold cannot veto:
/// the plurality-by-km species wins and no switch is reported.
#[test]
fn pick_species_for_route_plurality_without_bottleneck() {
    // Two short, low-share stages that don't clear JP_BOTTLENECK_MIN_SHARE
    // (10%) individually can't trigger the veto -- plurality by km wins.
    let stages = [
        LandStage {
            terrain: "Open Plains".into(),
            biome_key: "Steppe / Grassland".into(),
            km: 100.0,
        },
        LandStage {
            terrain: "Open Plains".into(),
            biome_key: "Steppe / Grassland".into(),
            km: 50.0,
        },
    ];
    let pick = jp_pick_species_for_route(&stages);
    assert_eq!(pick.key, "horse");
    assert!(pick.switched.is_none());
}

/// Protects: a real bottleneck stage (over the minimum share, with a large enough
/// relative speed loss) switches the whole route's species from horse to mule
/// and reports the terrain that caused it.
#[test]
fn pick_species_for_route_bottleneck_switches_whole_route() {
    // Mostly plains (horse-favouring biome) with one real (>10% share)
    // Mountain Pass stretch. Horse's Mountain Pass mod (0.65, no override)
    // is a real penalty against mule's override (0.85): (0.85-0.65)/0.85
    // = 0.235 >= 0.20 -> fires. Whole-route time then favours mule.
    let stages = [
        LandStage {
            terrain: "Open Plains".into(),
            biome_key: "Steppe / Grassland".into(),
            km: 100.0,
        },
        LandStage {
            terrain: "Mountain Pass".into(),
            biome_key: "Steppe / Grassland".into(),
            km: 30.0,
        },
    ];
    let pick = jp_pick_species_for_route(&stages);
    let switched = pick
        .switched
        .expect("a real bottleneck should switch the route");
    assert_eq!(switched.from, "horse");
    assert_eq!(switched.to, "mule");
    assert_eq!(switched.terrain, "Mountain Pass");
    assert_eq!(pick.key, "mule");
}

/// Protects: the mount used for a mixed column is the slowest animal present,
/// since the column moves at its pace.
#[test]
fn resolve_mount_picks_slowest_present_animal() {
    let mut counts = std::collections::HashMap::new();
    counts.insert("mule", 2);
    counts.insert("horse", 1);
    // mule mountedSpeed 5.0 < horse 6.0 -> the column moves at the mule's pace.
    assert_eq!(jp_resolve_mount(&counts, None), "mule");
}

/// Protects: with no animals the override is used if it names a real animal,
/// otherwise horse.
#[test]
fn resolve_mount_falls_back_to_override_then_horse() {
    let empty = std::collections::HashMap::new();
    assert_eq!(jp_resolve_mount(&empty, Some("camel")), "camel");
    assert_eq!(jp_resolve_mount(&empty, None), "horse");
    assert_eq!(jp_resolve_mount(&empty, Some("not-a-real-animal")), "horse");
}

/// Protects: a vessel is blocked by the wrong travel mode, by water outside its
/// open-sea rating and by an explicit invalid-water entry, and allowed
/// otherwise.
#[test]
fn vessel_water_block_gates_mode_open_sea_rating_and_invalid_water() {
    let river_barge = jp_ship_stats("River Barge").unwrap();
    assert!(
        jp_vessel_water_block(&river_barge, "sea", "Coastal Waters", "River Barge").is_some(),
        "river-only vessel can't take a sea leg"
    );
    assert!(
        jp_vessel_water_block(&river_barge, "river", "River with Rapids", "River Barge")
            .is_some(),
        "explicit invalid_water entry"
    );

    let fishing = jp_ship_stats("Fishing Vessel").unwrap();
    assert!(
        jp_vessel_water_block(&fishing, "sea", "Open Sea", "Fishing Vessel").is_some(),
        "not open-sea rated"
    );
    assert!(
        jp_vessel_water_block(&fishing, "sea", "Coastal Waters", "Fishing Vessel").is_none(),
        "coastal is fine for a non-open-sea vessel"
    );

    let cog = jp_ship_stats("Cog").unwrap();
    assert!(
        jp_vessel_water_block(&cog, "sea", "Open Sea", "Cog").is_none(),
        "open-sea rated vessel is fine on Open Sea"
    );
}

/// Protects: a vessel's daily distance is cruise speed x sailing window x terrain
/// modifier (Cog on coastal water 10 x 11 x 0.60 = 66 km) and a blocked pairing
/// returns `None`.
#[test]
fn vessel_day_km_matches_hand_computed_cruise_times_window_times_terrain() {
    // Cog on Coastal Waters: speed 10 * window 11 * terrain-mod 0.60 = 66.0.
    let km = jp_vessel_day_km("Cog", "sea", "Coastal Waters").expect("Cog is sea-capable");
    assert!((km - 66.0).abs() < 1e-9);
    // Fishing Vessel cannot enter Open Sea at all.
    assert!(jp_vessel_day_km("Fishing Vessel", "sea", "Open Sea").is_none());
}

/// Protects: automatic vessel choice takes the first vessel in
/// `JP_VESSEL_PREFERENCE` that fits the stage, skipping those blocked by
/// open-sea rating or invalid water.
#[test]
fn vessel_fits_and_auto_stage_vessel_respect_preference_order_and_blocking() {
    let coastal = WaterStage {
        cat: "sea".into(),
        terrain: "Coastal Waters".into(),
    };
    // Fishing Vessel is first in JP_VESSEL_PREFERENCE and fits a plain coastal leg.
    assert!(jp_vessel_fits(
        "Fishing Vessel",
        std::slice::from_ref(&coastal)
    ));
    assert_eq!(jp_auto_stage_vessel(&coastal), Some("Fishing Vessel"));

    let open_sea = WaterStage {
        cat: "sea".into(),
        terrain: "Open Sea".into(),
    };
    assert!(
        !jp_vessel_fits("Fishing Vessel", std::slice::from_ref(&open_sea)),
        "not open-sea rated"
    );
    // First preference-order vessel that IS open-sea rated and sea-capable.
    let picked = jp_auto_stage_vessel(&open_sea).expect("some vessel must handle open sea");
    assert!(jp_ship_stats(picked).unwrap().open_sea);

    let rapids = WaterStage {
        cat: "river".into(),
        terrain: "River with Rapids".into(),
    };
    assert!(
        !jp_vessel_fits("River Barge", std::slice::from_ref(&rapids)),
        "explicit invalid_water entry"
    );
}

/// Protects: the vessel matrix has one row per preference vessel, names a best
/// vessel for open sea, and gives River Barge a river it can navigate as its
/// best water.
#[test]
fn vessel_matrix_covers_every_preference_vessel_and_finds_a_best_for_open_sea() {
    let (rows, best) = jp_vessel_matrix();
    assert_eq!(rows.len(), JP_VESSEL_PREFERENCE.len());
    let sea_best = best
        .get(&("sea", "Open Sea"))
        .expect("Open Sea entry present");
    assert!(sea_best.name.is_some() && sea_best.kmday.unwrap() > 0.0);
    // River Barge's own best water must be a river it can actually navigate.
    let barge_row = rows.iter().find(|r| r.name == "River Barge").unwrap();
    assert!(matches!(
        barge_row.best_water,
        Some("Calm River" | "Moderate River" | "River with Shallows" | "River Delta")
    ));
}

// ------------------------------------------------------------------------
// Journey Planner milestone 3 -- physical travel cost.
//
// Every expected value below came out of a bare-`vm` Node run of the
// frozen reference's OWN source lines (`reference/Cartalith Gen1
// v2.10.html`, sliced by line range and evaluated with no DOM), not from
// hand arithmetic -- the same `vm.runInContext` harness technique Phase 2
// used for its golden-parity tests, applied to functions that are pure
// enough not to need a whole generated world to drive them.
// ------------------------------------------------------------------------

const JP_M3_EPS: f64 = 1e-9;

/// A default (empty) `JpParty`, spread into struct literals so each test names only the fields it cares about.
fn jp_m3_party() -> JpParty {
    JpParty::default()
}

/// Protects: the baggage-train pace follows the reference's carrier order
/// (wagons, carts and sleds, travois, pack animals, porters), with sleds
/// sharing the cart pace under their own label.
#[test]
fn train_pace_walks_down_its_slowest_carrier() {
    // Reference (17303): wheels first, then travois, then pack animals,
    // and porters only when nothing else carries. A wagon wins even when
    // faster carriers are present.
    let p = JpParty {
        wagons: 1,
        carts: 3,
        mule: 9,
        ..jp_m3_party()
    };
    assert_eq!(
        jp_train_pace(&p),
        TrainPace {
            kmh: 2.2,
            label: "wagon-limited"
        }
    );
    let p = JpParty {
        carts: 2,
        mule: 8,
        ..jp_m3_party()
    };
    assert_eq!(
        jp_train_pace(&p),
        TrainPace {
            kmh: 3.6,
            label: "cart-limited"
        }
    );
    // Sleds share the CART pace but carry their own label -- the
    // reference's own `JP_TRAIN_PACE.cart` on the sled branch, not a typo.
    let p = JpParty {
        sleds: 1,
        ..jp_m3_party()
    };
    assert_eq!(
        jp_train_pace(&p),
        TrainPace {
            kmh: 3.6,
            label: "sled-limited"
        }
    );
    let p = JpParty {
        travois: 4,
        horse: 2,
        ..jp_m3_party()
    };
    assert_eq!(
        jp_train_pace(&p),
        TrainPace {
            kmh: 3.4,
            label: "travois-limited"
        }
    );
    let p = JpParty {
        camel: 3,
        ..jp_m3_party()
    };
    assert_eq!(
        jp_train_pace(&p),
        TrainPace {
            kmh: 4.8,
            label: "pack-animal"
        }
    );
    assert_eq!(
        jp_train_pace(&jp_m3_party()),
        TrainPace {
            kmh: 2.6,
            label: "porter-borne"
        }
    );
}

/// Protects: the sail factor reproduces the square-rig control points exactly,
/// interpolates linearly between them, differs for fore-and-aft rigs, and is
/// wind-neutral (1.0) for oared craft and unknown hulls.
#[test]
fn sail_factor_hits_every_control_point_and_interpolates_between_them() {
    // Square rig (Cog) at the five control points, then two midpoints.
    for (twa, want) in [
        (0.0, 0.0),
        (45.0, 0.15),
        (90.0, 0.85),
        (135.0, 1.0),
        (180.0, 0.8),
    ] {
        assert!(
            (jp_sail_factor("Cog", twa) - want).abs() < JP_M3_EPS,
            "Cog @{twa}"
        );
    }
    assert!((jp_sail_factor("Cog", 22.5) - 0.075).abs() < JP_M3_EPS);
    assert!((jp_sail_factor("Cog", 67.5) - 0.5).abs() < JP_M3_EPS);
    // Fore-and-aft points materially closer to the wind than square does.
    assert!((jp_sail_factor("Dhow", 45.0) - 0.62).abs() < JP_M3_EPS);
    assert!((jp_sail_factor("Dhow", 110.0) - 0.964_444_444_444_444_4).abs() < JP_M3_EPS);
    assert!((jp_sail_factor("Fishing Vessel", 135.0) - 0.92).abs() < JP_M3_EPS);
    // Oared/river craft and unknown hulls are wind-neutral, never
    // penalised by a model that does not apply to them.
    assert!((jp_sail_factor("River Barge", 0.0) - 1.0).abs() < JP_M3_EPS);
    assert!((jp_sail_factor("Nonesuch", 30.0) - 1.0).abs() < JP_M3_EPS);
}

/// Protects: wind angles are folded onto 0 to 180 degrees, so -90 and 270 equal
/// 90 and 400 wraps to 40.
#[test]
fn sail_factor_folds_the_wind_angle_onto_zero_to_one_eighty() {
    // -90 and 270 are the same beam reach as 90; 400 wraps to 40.
    assert!((jp_sail_factor("Cog", -90.0) - 0.85).abs() < JP_M3_EPS);
    assert!((jp_sail_factor("Cog", 270.0) - 0.85).abs() < JP_M3_EPS);
    assert!((jp_sail_factor("Cog", 400.0) - 0.133_333_333_333_333_33).abs() < JP_M3_EPS);
}

/// Protects: the weather factor equals the reference's value for all 48 biome and
/// season cells (12 biomes x 4 seasons), captured from the reference run.
#[test]
fn wx_weighted_matches_the_reference_for_every_biome_and_season() {
    // All 48 cells (12 biomes x 4 seasons), reference values verbatim.
    #[rustfmt::skip]
    const CELLS: [(&str, [f64; 4]); 12] = [
        ("Temperate Forest",       [0.925,  0.95,   0.903,  0.732_499_999_999_999_9]),
        ("Tropical Jungle",        [0.897_500_000_000_000_1, 0.922_500_000_000_000_1, 0.875_000_000_000_000_1, 0.93]),
        ("Boreal Taiga",           [0.835_000_000_000_000_1, 0.94, 0.81, 0.6275]),
        ("Tundra / Polar",         [0.725,  0.892_500_000_000_000_1, 0.7, 0.5625]),
        ("Steppe / Grassland",     [0.897_500_000_000_000_1, 0.9325, 0.902_500_000_000_000_1, 0.7275]),
        ("Mediterranean Scrub",    [0.925,  0.953_000_000_000_000_1, 0.909_999_999_999_999_9, 0.892_999_999_999_999_9]),
        ("Hot Desert",             [0.859_499_999_999_999_9, 0.873, 0.880_000_000_000_000_1, 0.913_000_000_000_000_1]),
        ("Cold Desert / Badlands", [0.808,  0.919_999_999_999_999_9, 0.830_000_000_000_000_1, 0.700_500_000_000_000_1]),
        ("Mountain Highland",      [0.822,  0.908,  0.7975, 0.61]),
        ("Wetlands / Marshes",     [0.889_500_000_000_000_1, 0.925, 0.8725, 0.779_999_999_999_999_9]),
        ("Coastal Lowland",        [0.904_500_000_000_000_1, 0.929_999_999_999_999_9, 0.887_000_000_000_000_1, 0.8055]),
        ("Ruined Wastes",          [0.818_000_000_000_000_1, 0.8645, 0.818_000_000_000_000_1, 0.715_000_000_000_000_1]),
    ];
    for (biome, per_season) in CELLS {
        for (i, &season) in JP_SEASON_ORDER.iter().enumerate() {
            let got = jp_wx_weighted(biome, season, None);
            assert!(
                (got - per_season[i]).abs() < JP_M3_EPS,
                "{biome}/{season}: got {got}, want {}",
                per_season[i]
            );
        }
    }
}

/// Protects: the pace animal's own weather affinities replace the generic ones in
/// the blend (camel in sandstorm, mule in snow), and an animal with an empty
/// override table is indistinguishable from none.
#[test]
fn wx_weighted_blends_in_the_pace_animals_own_weather_affinity() {
    // v1.43's fix: a camel train, not just a lone camel rider, gets the
    // camel's 0.70 sandstorm affinity instead of the generic 0.40 --
    // Hot Desert/Summer is 20% sandstorm, so the blend moves.
    assert!((jp_wx_weighted("Hot Desert", "Summer", None) - 0.873).abs() < JP_M3_EPS);
    assert!((jp_wx_weighted("Hot Desert", "Summer", Some("camel")) - 0.933).abs() < JP_M3_EPS);
    // ...and it cuts both ways: a mule's 0.55 snow affinity beats the
    // generic 0.50 in a 70%-snow boreal winter.
    assert!((jp_wx_weighted("Boreal Taiga", "Winter", None) - 0.6275).abs() < JP_M3_EPS);
    assert!(
        (jp_wx_weighted("Boreal Taiga", "Winter", Some("mule")) - 0.662_500_000_000_000_1)
            .abs()
            < JP_M3_EPS
    );
    // Horse has an empty override table in the reference -- indistinguishable
    // from having none.
    assert!((jp_wx_weighted("Hot Desert", "Summer", Some("horse")) - 0.873).abs() < JP_M3_EPS);
}

/// Protects: an unknown biome or season gives the neutral factor 1.0 rather than
/// a panic.
#[test]
fn wx_weighted_falls_back_to_neutral_for_unknown_biome_or_season() {
    assert!((jp_wx_weighted("Nowhere", "Summer", None) - 1.0).abs() < JP_M3_EPS);
    assert!((jp_wx_weighted("Hot Desert", "Monsoon", None) - 1.0).abs() < JP_M3_EPS);
}

/// Protects: `auto` and an absent override equal the weighted average, a forced
/// condition reads the pace animal's own affinity (generic table without one),
/// and an unrecognised override falls back to the average.
#[test]
fn weather_factor_auto_is_the_weighted_average_and_a_forced_condition_is_not() {
    // v1.44: 'auto' (and absent) must be byte-identical to jpWxWeighted,
    // so a journey that never touches the control is unchanged.
    assert!(
        (jp_weather_factor(Some("auto"), "Hot Desert", "Summer", Some("camel")) - 0.933).abs()
            < JP_M3_EPS
    );
    assert!(
        (jp_weather_factor(None, "Hot Desert", "Summer", Some("camel")) - 0.933).abs()
            < JP_M3_EPS
    );
    // A forced condition still reads the pace animal's own affinity...
    assert!(
        (jp_weather_factor(Some("Sandstorm"), "Hot Desert", "Summer", Some("camel")) - 0.70)
            .abs()
            < JP_M3_EPS
    );
    // ...and falls back to the generic table without one.
    assert!(
        (jp_weather_factor(Some("Sandstorm"), "Hot Desert", "Summer", None) - 0.40).abs()
            < JP_M3_EPS
    );
    assert!(
        (jp_weather_factor(Some("Snow"), "Boreal Taiga", "Winter", Some("mule")) - 0.55).abs()
            < JP_M3_EPS
    );
    // A condition the animal has no entry for uses the generic value.
    assert!(
        (jp_weather_factor(Some("Rain"), "Hot Desert", "Summer", Some("camel")) - 0.90).abs()
            < JP_M3_EPS
    );
    // An unrecognised override falls all the way back to the average --
    // the reference's `??`, for both an empty and a populated animal table.
    assert!(
        (jp_weather_factor(Some("Hail"), "Hot Desert", "Summer", Some("camel")) - 0.933).abs()
            < JP_M3_EPS
    );
    assert!(
        (jp_weather_factor(Some("Hail"), "Hot Desert", "Summer", Some("horse")) - 0.873).abs()
            < JP_M3_EPS
    );
}

/// Protects: column length grows with people, animals and wagons, shrinks with
/// road width (single-file trails are 2.7x longer), takes the reference's
/// default file width for unknown terrain, and floors group size at 1.
#[test]
fn column_length_grows_with_the_party_and_shrinks_with_road_width() {
    // A 30-person merchant caravan is 32 m of road -- below caravan scale
    // this term does essentially nothing, which is the point.
    let caravan = JpParty {
        group_size: 30,
        mule: 8,
        carts: 2,
        ..jp_m3_party()
    };
    assert!((jp_column_length_km(&caravan, "Dirt Track") - 0.032).abs() < JP_M3_EPS);
    // The "Army column" preset: 400 people, 100 animals, 30 wagons.
    let army = JpParty {
        group_size: 400,
        mule: 20,
        horse: 80,
        wagons: 30,
        ..jp_m3_party()
    };
    assert!((jp_column_length_km(&army, "Dirt Track") - 0.43).abs() < JP_M3_EPS);
    // Same army on a single-file mountain trail is 2.7x longer.
    assert!((jp_column_length_km(&army, "Mountain Trails") - 1.18).abs() < JP_M3_EPS);
    // Unknown terrain takes the reference's own ||3 file default.
    let bare = JpParty {
        group_size: 400,
        ..jp_m3_party()
    };
    assert!(
        (jp_column_length_km(&bare, "Elsewhere") - 0.213_333_333_333_333_37).abs() < JP_M3_EPS
    );
    // Group size floors at 1, so an empty party still occupies 1 rank.
    let empty = JpParty {
        group_size: 0,
        ..jp_m3_party()
    };
    assert!((jp_column_length_km(&empty, "Open Plains") - 0.0002).abs() < JP_M3_EPS);
}

/// Protects: a long column loses a little of the day's march, never below
/// `JP_COLUMN_FLOOR`, and degenerate inputs are a no-op (1.0) rather than a
/// zero.
#[test]
fn column_factor_damps_the_day_and_floors_at_a_crawl() {
    // Caravan scale: barely any loss.
    assert!((jp_column_factor(0.0464, 25.0) - 0.998_144).abs() < JP_M3_EPS);
    // The army column above (0.43 km) against a 25 km day.
    assert!((jp_column_factor(0.43, 25.0) - 0.9828).abs() < JP_M3_EPS);
    // A column twice as long as the day it can march never stops entirely.
    assert!((jp_column_factor(50.0, 25.0) - JP_COLUMN_FLOOR).abs() < JP_M3_EPS);
    // Degenerate inputs are a no-op, not a zero.
    assert!((jp_column_factor(0.0, 25.0) - 1.0).abs() < JP_M3_EPS);
    assert!((jp_column_factor(5.0, 0.0) - 1.0).abs() < JP_M3_EPS);
}

/// Protects: the journey cost on a mixed land and sea trip matches the
/// reference's own figures for carriage (blocked legs excluded), wages, crew,
/// upkeep, tolls, transshipment, total and per-tonne-km.
#[test]
fn journey_cost_prices_a_mixed_land_and_sea_trip() {
    // Reference values from the vm run: a 12-person caravan, 900 kg cargo,
    // 8 mules + 2 horses + 2 carts, 1000 km over 40 days, one blocked land
    // leg (excluded from carriage), one 500 km sea leg with 20 crew,
    // 3 stages crossing the claimed/unclaimed line twice, 2 transshipments.
    let party = JpParty {
        group_size: 12,
        cargo_kg: 900.0,
        mule: 8,
        horse: 2,
        carts: 2,
        ..jp_m3_party()
    };
    let legs = vec![
        JourneyLeg {
            blocked: false,
            cat: "land".into(),
            km: 400.0,
            crew: 0,
            days: 20.0,
        },
        JourneyLeg {
            blocked: true,
            cat: "land".into(),
            km: 100.0,
            crew: 0,
            days: 5.0,
        },
        JourneyLeg {
            blocked: false,
            cat: "sea".into(),
            km: 500.0,
            crew: 20,
            days: 15.0,
        },
    ];
    let c =
        jp_journey_cost(&party, &legs, &[0.9, 0.2, 0.8], 40.0, 1000.0, 2).expect("priceable");
    assert!(
        (c.carriage - 20.7).abs() < JP_M3_EPS,
        "carriage {}",
        c.carriage
    );
    assert!((c.wages - 480.0).abs() < JP_M3_EPS);
    assert!((c.crew - 420.0).abs() < JP_M3_EPS);
    assert!((c.upkeep - 204.0).abs() < JP_M3_EPS);
    assert_eq!(c.borders, 2);
    assert!((c.tolls - 12.0).abs() < JP_M3_EPS);
    assert!((c.transship - 6.0).abs() < JP_M3_EPS);
    assert!((c.total - 1142.7).abs() < JP_M3_EPS, "total {}", c.total);
    assert!((c.cargo_t - 0.9).abs() < JP_M3_EPS);
    assert!((c.per_tonne_km.unwrap() - 1.269_666_666_666_666_7).abs() < JP_M3_EPS);
    assert!((c.break_even_per_tonne.unwrap() - 1_269.666_666_666_666_7).abs() < JP_M3_EPS);
}

/// Protects: with no cargo the bill is wages plus the barge's mandatory crew, and
/// the per-tonne figures are absent rather than a division by zero.
#[test]
fn journey_cost_river_crew_dominates_a_zero_cargo_trip() {
    // River rate is 5x cheaper than land per tonne-km, but with no cargo
    // the whole bill is wages + the barge's mandatory 12 crew.
    let party = JpParty {
        group_size: 4,
        ..jp_m3_party()
    };
    let legs = vec![JourneyLeg {
        blocked: false,
        cat: "river".into(),
        km: 300.0,
        crew: 12,
        days: 10.0,
    }];
    let c = jp_journey_cost(&party, &legs, &[0.3], 10.0, 300.0, 0).expect("priceable");
    assert!((c.carriage - 0.0).abs() < JP_M3_EPS);
    assert!((c.wages - 40.0).abs() < JP_M3_EPS);
    assert!((c.crew - 168.0).abs() < JP_M3_EPS);
    assert!((c.total - 208.0).abs() < JP_M3_EPS);
    assert_eq!(c.borders, 0);
    // No cargo means no per-tonne figure to report, not a division by zero.
    assert!(c.per_tonne_km.is_none() && c.break_even_per_tonne.is_none());
}

/// Protects: a journey with no legs is not priceable and returns `None`.
#[test]
fn journey_cost_returns_nothing_when_there_is_nothing_to_price() {
    assert!(jp_journey_cost(&jp_m3_party(), &[], &[], 10.0, 300.0, 0).is_none());
}

// ------------------------------------------------------------------
// Journey Planner milestone 4 -- consumption/resupply, plus milestone
// 3's two stage calculators and milestone 2's `_jpBestLandTransport-
// ForStage`. Every expected value below is the frozen reference's own
// output: lines 17297-19252 of `reference/Cartalith Gen1 v2.10.html`
// sliced out and run in a bare Node `vm.runInContext` with no DOM.
// ------------------------------------------------------------------

const JP_M4_EPS: f64 = 1e-9;

/// The reference's own "Merchant caravan" preset (`JP_PRESETS`, line
/// 17600), which is what the golden harness drove.
fn jp_m4_plan() -> JpPlan {
    JpPlan {
        party: JpParty {
            group_size: 12,
            cargo_kg: 900.0,
            mule: 8,
            horse: 2,
            carts: 2,
            ..JpParty::default()
        },
        transport: "Baggage Train".to_string(),
        mount_animal: Some("horse".to_string()),
        vessel: "Cog".to_string(),
        hours: 8.0,
        pace: "Standard Pace".to_string(),
        season: "Summer".to_string(),
        supply_days: 7,
        carry_food: true,
        grazing: "Partial — graze at camp".to_string(),
        foraging: "None".to_string(),
        desert_water: None,
        weather_override: None,
        seasonal_closures: true,
        ..JpPlan::default()
    }
}

/// A default `JpStage` of 200 km, for the consumption tests to spread over.
fn jp_m4_stage() -> JpStage {
    JpStage {
        km: 200.0,
        ..JpStage::default()
    }
}

/// Asserts `a` and `b` agree within `JP_M4_EPS` (1e-9), naming `what` and both values on failure; the reference-parity tolerance for the milestone-4 goldens.
fn near(a: f64, b: f64, what: &str) {
    assert!((a - b).abs() < JP_M4_EPS, "{what}: got {a}, reference {b}");
}

/// Protects: the mass formatter shows kilograms below 1000 (JS `Math.round`) and
/// tonnes with one decimal from exactly 1000; the switch is on the raw value,
/// so 999.6 reads "1000 kg".
#[test]
fn fmt_kg_switches_to_tonnes_at_exactly_1000() {
    // Golden: JS `Math.round` below the switch, `toFixed(1)` above it.
    assert_eq!(jp_fmt_kg(0.0), "0 kg");
    assert_eq!(jp_fmt_kg(1.0), "1 kg");
    assert_eq!(jp_fmt_kg(999.4), "999 kg");
    // 999.6 rounds up to a four-digit KG figure, not to tonnes -- the
    // switch is on the raw value, not the rounded one.
    assert_eq!(jp_fmt_kg(999.6), "1000 kg");
    assert_eq!(jp_fmt_kg(1000.0), "1.0 t");
    assert_eq!(jp_fmt_kg(1234.0), "1.2 t");
    assert_eq!(jp_fmt_kg(2500.0), "2.5 t");
    assert_eq!(jp_fmt_kg(45678.0), "45.7 t");
}

/// Protects: the human water rate is each biome's midpoint figure, and an unknown
/// biome gets the reference's flat 2.5 L per day.
#[test]
fn human_water_rate_is_the_biome_midpoint_or_a_flat_fallback() {
    near(jp_human_water_rate("Temperate Forest"), 2.5, "temperate");
    near(jp_human_water_rate("Hot Desert"), 8.0, "hot desert");
    near(
        jp_human_water_rate("Cold Desert / Badlands"),
        5.5,
        "cold desert",
    );
    near(jp_human_water_rate("Tropical Jungle"), 4.0, "jungle");
    near(jp_human_water_rate("Wetlands / Marshes"), 3.5, "wetlands");
    // No biome at all -> the reference's own flat 2.5 L/day.
    near(jp_human_water_rate("Nonexistent Biome"), 2.5, "unknown");
}

/// Protects: v1.84: only desert biomes carry a water reserve (capped at 4 days);
/// every other biome, and an unknown one, carries zero water weight on the
/// assumption a spring or stream is always in reach.
#[test]
fn water_reserve_is_carried_only_in_arid_biomes() {
    // v1.84: the whole point of these two -- a non-desert biome carries
    // ZERO water weight, on the modelling assumption that a spring or
    // stream is always in reach. Deserts cap the reserve at 4 days.
    near(jp_human_water_carry_days("Hot Desert", 7), 4.0, "desert 7d");
    near(jp_human_water_carry_days("Hot Desert", 2), 2.0, "desert 2d");
    near(
        jp_human_water_carry_days("Temperate Forest", 7),
        0.0,
        "temperate",
    );
    near(
        jp_human_water_carry_days("Nonexistent Biome", 7),
        0.0,
        "unknown",
    );
    near(
        jp_animal_water_carry_days("Cold Desert / Badlands", 10),
        4.0,
        "animals desert",
    );
    near(
        jp_animal_water_carry_days("Cold Desert / Badlands", 3),
        3.0,
        "animals short supply",
    );
    near(
        jp_animal_water_carry_days("Steppe / Grassland", 10),
        0.0,
        "animals non-desert",
    );
}

/// Protects: the desert water-tier ladder picks the first tier whose gap covers
/// the measured dry gap, with the boundaries 1, 3.5 and 6 days landing on the
/// right sides.
#[test]
fn desert_tier_ladder_picks_the_first_tier_that_covers_the_gap() {
    for (gap, want) in [
        (0.0, "Dense Oasis Route"),
        (0.5, "Dense Oasis Route"),
        (1.0, "Dense Oasis Route"),
        (1.01, "Established Caravan Route"),
        (3.0, "Established Caravan Route"),
        (3.5, "Sparse Wells"),
        (6.0, "Sparse Wells"),
        (6.1, "Deep Desert Crossing"),
        (1000.0, "Deep Desert Crossing"),
    ] {
        assert_eq!(jp_desert_tier_for_gap(gap), want, "gap {gap} d");
    }
}

/// Protects: v1.101 Fix B: the drinking-water ease equals the cartographic ease
/// up to its 16x break and then keeps growing (a 40,000 km world reads 50, to a
/// ceiling of 64) where `river_coarse_ease` stays clamped at 16.
#[test]
fn drinking_coarse_ease_is_uncapped_where_the_map_ease_is_capped() {
    // v1.101 Fix B: identical to the cartographic ease up to its own 16x
    // break point, then keeps going -- a 40,000 km world reads 50, which
    // `river_coarse_ease` would have clamped to 16.
    near(
        jp_drinking_coarse_ease(0.0),
        1.0,
        "no width -> 800 km default",
    );
    near(jp_drinking_coarse_ease(400.0), 1.0, "below the default");
    near(jp_drinking_coarse_ease(800.0), 1.0, "at the default");
    near(jp_drinking_coarse_ease(1600.0), 2.0, "2x");
    near(
        jp_drinking_coarse_ease(40_000.0),
        50.0,
        "past the cartographic cap",
    );
    near(jp_drinking_coarse_ease(1e9), 64.0, "ceiling");
    assert!((cartalith_terrain::river_coarse_ease(40_000.0) - 16.0).abs() < JP_M4_EPS);
}

/// Protects: paces above Standard add a velocity-squared surcharge to the Pandolf
/// terrain factor for food and water, paces below it add none, and an unknown
/// terrain still takes the pace term.
#[test]
fn consumption_factors_apply_a_velocity_squared_surcharge_above_standard_pace() {
    for (terrain, pace, food, water) in [
        ("Dirt Track", "Standard Pace", 1.0, 1.0),
        ("Mountain Trails", "Haste", 1.6185000000000003, 1.494),
        ("Deep Sand", "Forced March", 1.40625, 1.4625000000000001),
        // Below Standard Pace there is no surcharge at all -- only the
        // Pandolf terrain factor survives.
        ("Snow / Ice", "Cautious / Scouting", 1.3, 0.95),
        ("Nonexistent Terrain", "Haste", 1.245, 1.245),
        ("Hills", "Stealth / Night Travel", 1.1, 1.05),
    ] {
        let c = jp_consumption_factors(terrain, pace);
        near(c.food, food, &format!("{terrain}/{pace} food"));
        near(c.water, water, &format!("{terrain}/{pace} water"));
    }
}

/// Protects: foraging movement cost, food reduction and water reduction match the
/// reference's own figures across mode, biome, terrain, season and group size,
/// including the winter collapse and the large-group penalty, and an unknown
/// biome forages nothing and pays no movement cost.
#[test]
fn foraging_matches_the_reference_across_mode_biome_terrain_season_and_group_size() {
    for (mode, biome, terrain, season, people, mv, red, wred) in [
        (
            "None",
            "Temperate Forest",
            "Forest Path",
            "Summer",
            4,
            1.0,
            0.0,
            0.0,
        ),
        (
            "Active",
            "Temperate Forest",
            "Forest Path",
            "Summer",
            4,
            0.88,
            0.5843750000000001,
            0.1275,
        ),
        // Winter forage collapses (0.45) and a 200-strong column strips
        // the smallest group-size factor (0.40) on top of it.
        (
            "Active",
            "Temperate Forest",
            "Forest Path",
            "Winter",
            200,
            0.88,
            0.09900000000000002,
            0.0216,
        ),
        (
            "Opportunistic",
            "Hot Desert",
            "Deep Sand",
            "Summer",
            20,
            0.97,
            0.00055,
            0.0001375,
        ),
        (
            "Active",
            "Wetlands / Marshes",
            "Swamp / Marsh",
            "Spring",
            1,
            0.88,
            0.385,
            0.16940000000000002,
        ),
        (
            "Active",
            "Tropical Jungle",
            "Forest Path",
            "Summer",
            1,
            0.88,
            0.8125,
            0.25,
        ),
        // An unrecognised biome forages not at all, and does not even pay
        // the movement cost -- the reference returns before reading mode.
        (
            "Active",
            "Nonexistent Biome",
            "Forest Path",
            "Summer",
            4,
            1.0,
            0.0,
            0.0,
        ),
        (
            "Active",
            "Temperate Forest",
            "Unknown Terrain",
            "Autumn",
            12,
            0.88,
            0.1925,
            0.041999999999999996,
        ),
    ] {
        let f = jp_foraging(mode, biome, terrain, season, people, 1.0);
        let what = format!("{mode}/{biome}/{terrain}/{season}/{people}");
        near(f.move_mod, mv, &format!("{what} move"));
        near(f.reduction, red, &format!("{what} reduction"));
        near(f.water_reduction, wred, &format!("{what} water"));
    }
}

/// Protects: the wildlife forage modifier is exactly 1.0 with no data or at the
/// world mean, is clamped to [0.5, 1.8], moves only food (not water) foraging,
/// and the world mean skips regions with no record.
#[test]
fn wildlife_forage_mod_is_bounded_and_anchored_at_one() {
    // The reference's own calibration anchor: no data -> exactly 1.0, and
    // so does a region exactly on the world's mean, which is what keeps
    // the flat JP_BIOMES.forage table meaningful.
    near(jp_wildlife_forage_mod(None, 10.0), 1.0, "no region");
    near(jp_wildlife_forage_mod(Some(4.0), 0.0), 1.0, "no world mean");
    near(
        jp_wildlife_forage_mod(Some(10.0), 10.0),
        1.0,
        "exactly average",
    );
    // Golden: richness 4 against a mean of 10 is 0.4, clamped up to the
    // 0.5 floor; 16 against 10 lands on the 1.6 the reference reports.
    near(
        jp_wildlife_forage_mod(Some(4.0), 10.0),
        0.5,
        "sparse, clamped",
    );
    near(jp_wildlife_forage_mod(Some(16.0), 10.0), 1.6, "rich");
    near(jp_wildlife_forage_mod(Some(1000.0), 10.0), 1.8, "ceiling");
    // `_jpWorldMeanRichness` skips regions with no wildlife record.
    near(
        jp_world_mean_richness(&[Some(4.0), Some(16.0)]),
        10.0,
        "mean",
    );
    near(
        jp_world_mean_richness(&[Some(4.0), None, Some(16.0)]),
        10.0,
        "mean skipping nulls",
    );
    near(jp_world_mean_richness(&[]), 0.0, "no regions at all");
    // A game-rich region forages measurably better -- and only FOOD does:
    // water_reduction is unchanged from the wildlife_mod=1.0 case above.
    let f = jp_foraging(
        "Active",
        "Temperate Forest",
        "Forest Path",
        "Summer",
        4,
        1.6,
    );
    near(f.reduction, 0.9350000000000002, "wildlife-modulated food");
    near(f.water_reduction, 0.1275, "water is not wildlife-modulated");
}

/// Asserts every field of a `JpCapacity` against the reference's output. `want`
/// is, in order: total mass, capacity, draft shortfall, cargo, human food, human
/// water, fodder, animal water, animal food per day, animal water per day, draft
/// food per day, draft water per day, human water rate, mount credit. Each
/// mismatch names `what` and the field.
#[allow(clippy::too_many_arguments)]
fn assert_capacity(c: &JpCapacity, what: &str, want: [f64; 14]) {
    near(c.total_mass, want[0], &format!("{what} total_mass"));
    near(c.capacity, want[1], &format!("{what} capacity"));
    assert_eq!(c.draft_shortfall as f64, want[2], "{what} draft_shortfall");
    near(c.cargo, want[3], &format!("{what} cargo"));
    near(c.human_food, want[4], &format!("{what} human_food"));
    near(c.human_water, want[5], &format!("{what} human_water"));
    near(c.fodder, want[6], &format!("{what} fodder"));
    near(c.animal_water, want[7], &format!("{what} animal_water"));
    near(
        c.animal_food_daily,
        want[8],
        &format!("{what} animal_food_daily"),
    );
    near(
        c.animal_water_daily,
        want[9],
        &format!("{what} animal_water_daily"),
    );
    near(
        c.draft_food_daily,
        want[10],
        &format!("{what} draft_food_daily"),
    );
    near(
        c.draft_water_daily,
        want[11],
        &format!("{what} draft_water_daily"),
    );
    near(
        c.human_water_rate,
        want[12],
        &format!("{what} human_water_rate"),
    );
    near(c.mount_credit, want[13], &format!("{what} mount_credit"));
}

/// Protects: the merchant caravan's capacity matches the reference in summer and
/// winter (winter humans eat 30% more, mules carry 5% more and eat 15% more),
/// and an unrecognised season switches the whole seasonal-animal term off
/// rather than defaulting per field.
#[test]
fn capacity_merchant_caravan_by_season() {
    // Summer vs Winter on the identical party: winter humans eat 30%
    // more, winter mules carry 5% more and eat 15% more, and winter
    // animals drink noticeably less.
    let p = jp_m4_plan();
    assert_capacity(
        &jp_capacity(&p, "Temperate Forest", "Summer"),
        "summer",
        [
            1201.7,
            2912.0,
            0.0,
            900.0,
            119.69999999999999,
            0.0,
            182.0,
            0.0,
            52.0,
            244.0,
            0.0,
            0.0,
            2.5,
            0.0,
        ],
    );
    assert_capacity(
        &jp_capacity(&p, "Temperate Forest", "Winter"),
        "winter",
        [
            1283.6,
            3036.0,
            0.0,
            900.0,
            163.8,
            0.0,
            219.79999999999998,
            0.0,
            62.8,
            189.0,
            0.0,
            0.0,
            2.5,
            0.0,
        ],
    );
    // An unrecognised season switches the whole seasonal-animal term off
    // rather than defaulting per field (the reference's own `||null`).
    assert_capacity(
        &jp_capacity(&p, "Nonexistent Biome", "Wetseason"),
        "no season, no biome",
        [
            1215.0, 2980.0, 0.0, 900.0, 126.0, 0.0, 189.0, 0.0, 54.0, 210.0, 0.0, 0.0, 2.5, 0.0,
        ],
    );
}

/// Protects: in a hot desert a camel caravan carries human and animal water
/// reserves as real mass, and camels drink at 0.35 of the base rate.
#[test]
fn capacity_desert_caravan_carries_real_water_mass() {
    // 24 camels in Hot Desert: the only configuration in this file where
    // both the human and the animal water reserve become real mass
    // (800 kg + 1008 kg of the 6.3 t total), and camels drink at 0.35x.
    let p = JpPlan {
        party: JpParty {
            group_size: 20,
            cargo_kg: 3000.0,
            camel: 24,
            ..JpParty::default()
        },
        supply_days: 10,
        grazing: "None — carry all fodder".to_string(),
        ..jp_m4_plan()
    };
    assert_capacity(
        &jp_capacity(&p, "Hot Desert", "Summer"),
        "desert caravan",
        [
            6324.2, 7800.0, 0.0, 3000.0, 285.0, 800.0, 1231.2, 1008.0, 123.12, 252.0, 0.0, 0.0,
            8.0, 0.0,
        ],
    );
}

/// Protects: v1.83: mounted riders with no declared pack animals get their
/// mounts' saddlebag capacity, while a lone courier whose horse is already a
/// pack animal gets no extra credit.
#[test]
fn capacity_credits_a_riders_own_mount_but_never_twice() {
    // v1.83: 10 Mounted Riders with no separately-declared pack animals
    // get 10 x 120 kg x 0.3 = 360 kg of saddlebag capacity on top of the
    // flat porter rate...
    let p = JpPlan {
        party: JpParty {
            group_size: 10,
            cargo_kg: 50.0,
            ..JpParty::default()
        },
        transport: "Mounted Rider".to_string(),
        supply_days: 4,
        ..jp_m4_plan()
    };
    assert_capacity(
        &jp_capacity(&p, "Steppe / Grassland", "Spring"),
        "mounted riders",
        [
            110.0, 660.0, 0.0, 50.0, 60.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 4.0, 360.0,
        ],
    );
    // ...while "Lone courier" (1 person, 1 horse already declared as a
    // pack animal) gets exactly zero extra: the same physical animal is
    // already earning the full pack rate.
    let p = JpPlan {
        party: JpParty {
            group_size: 1,
            cargo_kg: 5.0,
            horse: 1,
            ..JpParty::default()
        },
        transport: "Mounted Rider".to_string(),
        supply_days: 2,
        grazing: "Full — graze on route".to_string(),
        ..jp_m4_plan()
    };
    assert_capacity(
        &jp_capacity(&p, "Steppe / Grassland", "Autumn"),
        "lone courier",
        [
            8.15,
            150.0,
            0.0,
            5.0,
            3.1500000000000004,
            0.0,
            0.0,
            0.0,
            7.700000000000001,
            23.75,
            0.0,
            0.0,
            4.0,
            0.0,
        ],
    );
}

/// Protects: draft animals demanded by wagons and carts count as a shortfall only
/// when real animals exist: enough animals gives none, none at all gives none
/// (hauling by hand), and one donkey against two carts is short three, each
/// costing 6 kg food and 25 L water a day.
#[test]
fn capacity_counts_phantom_draft_animals_only_when_real_ones_exist() {
    // 30 wagons demand 90 draft animals; 100 are present, so there is no
    // shortfall at all.
    let p = JpPlan {
        party: JpParty {
            group_size: 400,
            cargo_kg: 15000.0,
            mule: 20,
            horse: 80,
            wagons: 30,
            ..JpParty::default()
        },
        supply_days: 12,
        ..jp_m4_plan()
    };
    let c = jp_capacity(&p, "Steppe / Grassland", "Winter");
    assert_capacity(
        &c,
        "army column",
        [
            29082.0, 54390.0, 0.0, 15000.0, 9360.0, 0.0, 4722.0, 0.0, 787.0, 2160.0, 0.0, 0.0,
            4.0, 0.0,
        ],
    );
    // Two carts and no animals at all: the reference deliberately reports
    // NO shortfall (`realAnimals===0` gate), because a party with zero
    // animals is not "short four donkeys", it is hauling by hand.
    let p = JpPlan {
        party: JpParty {
            group_size: 4,
            cargo_kg: 100.0,
            carts: 2,
            ..JpParty::default()
        },
        ..jp_m4_plan()
    };
    let c = jp_capacity(&p, "Temperate Forest", "Summer");
    assert_eq!(c.draft_shortfall, 0);
    near(c.draft_food_daily, 0.0, "no phantom food");
    // One donkey against the same two carts IS short three.
    let p = JpPlan {
        party: JpParty {
            group_size: 4,
            cargo_kg: 100.0,
            carts: 2,
            donkey: 1,
            ..JpParty::default()
        },
        ..jp_m4_plan()
    };
    let c = jp_capacity(&p, "Temperate Forest", "Summer");
    assert_eq!(c.draft_shortfall, 3);
    near(c.draft_food_daily, 18.0, "3 phantom animals x 6 kg");
    near(c.draft_water_daily, 75.0, "3 phantom animals x 25 L");
}

/// Protects: a lone walker in a cold desert carries 27.5 kg of water for four
/// days, pushing a 43.2 kg load over a 30 kg porter capacity, the case v1.84
/// was written about.
#[test]
fn capacity_a_lone_walker_in_a_cold_desert_is_over_capacity_on_water_alone() {
    // 1 person, 30 kg of porter capacity, 10 kg of cargo -- and 4 days of
    // desert water (27.5 kg) puts the load at 43.2 kg. This is exactly the
    // case v1.84 was written about, and it is still real in a desert.
    let p = JpPlan {
        party: JpParty {
            group_size: 1,
            cargo_kg: 10.0,
            ..JpParty::default()
        },
        transport: "Walking".to_string(),
        supply_days: 4,
        grazing: "None — carry all fodder".to_string(),
        ..jp_m4_plan()
    };
    assert_capacity(
        &jp_capacity(&p, "Cold Desert / Badlands", "Summer"),
        "lone walker",
        [
            43.2,
            30.0,
            0.0,
            10.0,
            5.699999999999999,
            27.5,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            0.0,
            5.5,
            0.0,
        ],
    );
}

/// Protects: v1.51: the same overload reads as a water (reroute) problem only
/// when a dry run was measured and the gap is at least three days, otherwise as
/// a load (repack) problem.
#[test]
fn assess_resupply_names_water_and_load_as_different_causes() {
    // v1.51's headline fix: the same 1 t overload reads as a REROUTE
    // problem when a long dry stretch drives it, and as a REPACK problem
    // otherwise. The water branch needs both a measured dry run and a gap
    // of at least 3 days -- a 2-day gap is back to "capacity".
    let r = jp_assess_resupply(5000.0, 4000.0, 20.0, 25.0, f64::INFINITY, 7.0, true, 0.0);
    assert!(!r.feasible && r.stops_needed.is_none());
    assert_eq!(r.limited_by.as_deref(), Some("capacity"));
    assert_eq!(r.cause, Some("load"));
    assert_eq!(
        r.verdict,
        "Cannot carry sufficient supplies — over capacity by 1.0 t."
    );
    let r = jp_assess_resupply(5000.0, 4000.0, 20.0, 25.0, 4.5, 7.0, true, 300.0);
    assert_eq!(r.cause, Some("water"));
    assert_eq!(r.limited_by.as_deref(), Some("water"));
    assert_eq!(
        r.verdict,
        "No water for 300 km (~4.5 d) — carrying that reserve is 1.0 t over capacity. \
         No party size fixes this: reroute past a river or lake, or cross in a wetter season."
    );
    let r = jp_assess_resupply(5000.0, 4000.0, 20.0, 25.0, 2.0, 7.0, true, 300.0);
    assert_eq!(r.cause, Some("load"));
}

/// Protects: the resupply stops are set by whichever of the food and water
/// intervals is shorter, naming it as the binding limit, and a party carrying
/// no food is limited by water alone and says so.
#[test]
fn assess_resupply_binds_on_whichever_interval_is_shorter() {
    let r = jp_assess_resupply(900.0, 4000.0, 5.0, 25.0, f64::INFINITY, 7.0, true, 0.0);
    assert_eq!(r.stops_needed, Some(0));
    assert_eq!(
        r.verdict,
        "No stops required — supplies cover the full stage (23% capacity)."
    );
    let r = jp_assess_resupply(900.0, 4000.0, 30.0, 25.0, f64::INFINITY, 7.0, true, 0.0);
    assert_eq!(r.stops_needed, Some(4));
    assert_eq!(r.limited_by.as_deref(), Some("food / settlement"));
    assert_eq!(
        r.verdict,
        "4 resupply stops — every ~175 km (~7.0 d). Binding: food / settlement."
    );
    // A 3-day water gap beats the 7-day supply interval, so water binds.
    let r = jp_assess_resupply(900.0, 4000.0, 30.0, 25.0, 3.0, 7.0, true, 120.0);
    assert_eq!(r.stops_needed, Some(9));
    assert_eq!(r.limited_by.as_deref(), Some("water"));
    assert_eq!(
        r.verdict,
        "9 resupply stops — every ~75 km (~3.0 d). Binding: water."
    );
    // Carrying no food at all leaves water the only interval, and says so.
    let r = jp_assess_resupply(900.0, 4000.0, 30.0, 25.0, 3.0, 7.0, false, 120.0);
    assert_eq!(r.limited_by.as_deref(), Some("water (no food carried)"));
    assert_eq!(
        r.verdict,
        "9 resupply stops — every ~75 km (~3.0 d). Binding: water (no food carried)."
    );
}

/// Asserts the six headline fields of a `JpLandCalc` (daily km, days, load ratio,
/// column length, column modifier, water gap in days) against the reference's
/// output, each through `near` so a failure names `what` and the field.
#[allow(clippy::too_many_arguments)]
fn assert_land(
    c: &JpLandCalc,
    what: &str,
    daily_km: f64,
    days: f64,
    load_ratio: f64,
    col_km: f64,
    col_mod: f64,
    water_gap_days: f64,
) {
    near(c.daily_km, daily_km, &format!("{what} daily_km"));
    near(c.days, days, &format!("{what} days"));
    near(c.load_ratio, load_ratio, &format!("{what} load_ratio"));
    near(c.col_km, col_km, &format!("{what} col_km"));
    near(c.col_mod, col_mod, &format!("{what} col_mod"));
    near(
        c.water_gap_days,
        water_gap_days,
        &format!("{what} water_gap_days"),
    );
}

/// Protects: the merchant caravan on a dirt track reproduces the reference's
/// daily distance, days, load ratio, column terms, capacity and resupply
/// verdict, labelled cart-limited with no mount, desert tier or portage.
#[test]
fn calc_land_merchant_caravan_on_a_dirt_track() {
    let c = jp_calc_land(&jp_m4_stage(), &jp_m4_plan()).expect("not blocked");
    assert_land(
        &c,
        "merchant",
        22.363624,
        8.943094375044044,
        0.4323351648351648,
        0.027800000000000002,
        0.9987584532363819,
        0.5,
    );
    assert_eq!(c.transport_label, "Baggage Train — cart-limited");
    assert_eq!(c.mount_key, None);
    assert!(!c.is_desert && !c.portage && c.desert_tier.is_none());
    assert_eq!(c.supply_days, 7);
    near(c.cap.total_mass, 1201.7, "cap total_mass");
    near(c.cap.capacity, 2912.0, "cap capacity");
    let r = c.resupply.expect("has capacity");
    assert_eq!(r.stops_needed, Some(1));
    assert_eq!(
        r.verdict,
        "1 resupply stop — every ~157 km (~7.0 d). Binding: food / settlement."
    );
}

/// Protects: foraging reaches the land calculation (a four-person walking party
/// foraging actively) and a 400-strong column with 30 wagons pays its own
/// column length in the day's march, the v1.51 physics that stopped bigger
/// parties being monotonically faster.
#[test]
fn calc_land_foraging_and_column_length_reach_the_answer() {
    // A 4-person walking party foraging actively across open plains.
    let st = JpStage {
        km: 120.0,
        terrain: "Open Plains".to_string(),
        ..jp_m4_stage()
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 4,
            cargo_kg: 40.0,
            ..JpParty::default()
        },
        transport: "Walking".to_string(),
        supply_days: 5,
        foraging: "Active".to_string(),
        ..jp_m4_plan()
    };
    let c = jp_calc_land(&st, &p).expect("not blocked");
    assert_land(
        &c,
        "walkers",
        28.3616704,
        4.231062497644708,
        0.45834800806842935,
        0.0008,
        0.9999717937122995,
        0.5,
    );
    assert_eq!(c.transport_label, "Walking");

    // A 400-strong column with 30 wagons occupies 430 m of road and pays
    // 3.8% of its marching day to its own passage -- the v1.51 physics
    // that stopped bigger parties from being monotonically faster.
    let st = JpStage {
        km: 400.0,
        biome: "Steppe / Grassland".to_string(),
        ..jp_m4_stage()
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 400,
            cargo_kg: 15000.0,
            mule: 20,
            horse: 80,
            wagons: 30,
            ..JpParty::default()
        },
        supply_days: 12,
        foraging: "Opportunistic".to_string(),
        ..jp_m4_plan()
    };
    let c = jp_calc_land(&st, &p).expect("not blocked");
    assert_land(
        &c,
        "army",
        10.822001552000001,
        36.96173929360382,
        0.5086356912573488,
        0.43,
        0.9617845769028027,
        0.5,
    );
    assert_eq!(c.transport_label, "Baggage Train — wagon-limited");
}

/// Protects: v1.67 and Ruling BS: a camel train crossing 300 km of Deep Sand with
/// a 180 km dry run converges at 340% of capacity and is blocked outright (not
/// seasonal), with a message naming the waterless stretch.
#[test]
fn calc_land_desert_water_feedback_can_block_a_stage_outright() {
    // v1.67: 24 camels crossing 300 km of Deep Sand with a 180 km dry run.
    // The loop's own feedback (slower -> longer gap -> more water -> more
    // load -> slower) converges at 340% of capacity, which is a stage no
    // party departs on, not a slow one.
    let st = JpStage {
        km: 300.0,
        terrain: "Deep Sand".to_string(),
        biome: "Hot Desert".to_string(),
        dry_km: 180.0,
        ..jp_m4_stage()
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 20,
            cargo_kg: 3000.0,
            camel: 24,
            ..JpParty::default()
        },
        supply_days: 10,
        grazing: "None — carry all fodder".to_string(),
        ..jp_m4_plan()
    };
    let err = jp_calc_land(&st, &p).expect_err("blocked");
    assert!(!err.seasonal);
    // RE-WORDED 2026-09-28, Ruling BS: still blocked, at the same 340%
    // -- the cargo and this dry run's water alone exceed capacity, so no
    // food cap can help and no stop lies inside the run -- but the
    // message now names the stretch, which is the ruling's one remaining
    // reason to block. Was: "Carrying enough water for this stretch
    // pushes the load to 340% of capacity (26.5 t vs 7.8 t rated) — no
    // party departs in this state. Reduce cargo, ...".
    assert_eq!(
        err.reason,
        "The 180 km waterless stretch on this stage (~21.4 d between water sources) cannot be carried: its water, even after foraging, \
         pushes the load to 340% of capacity (26.5 t vs 7.8 t rated), and no resupply point lies inside it. \
         Reduce cargo, add pack animals, reroute past water, or cross in a wetter season."
    );
}

/// Protects: an explicit desert water tier overrides the stage's measured dry run
/// (the dropdown is an override, not a suggestion), and under Ruling BS the
/// stage computes with its carried food cut to what fits, at exactly 100% load,
/// restocking every ~16 km.
#[test]
fn calc_land_an_explicit_desert_tier_overrides_the_measured_gap() {
    // Same party on hardpack with "Sparse Wells" chosen by hand: the
    // tier's own 6-day gap wins over the stage's measured run, which is
    // what makes the dropdown an override rather than a suggestion. The
    // stage computes, with its carried food cut to what fits (Ruling BS).
    let st = JpStage {
        km: 300.0,
        terrain: "Desert Hardpack".to_string(),
        biome: "Hot Desert".to_string(),
        dry_km: 180.0,
        ..jp_m4_stage()
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 20,
            cargo_kg: 3000.0,
            camel: 24,
            ..JpParty::default()
        },
        supply_days: 10,
        grazing: "None — carry all fodder".to_string(),
        desert_water: Some("Sparse Wells".to_string()),
        ..jp_m4_plan()
    };
    let c = jp_calc_land(&st, &p).expect("not blocked");
    // RE-BASELINED 2026-09-28, Ruling BS (DECISIONS §7p) -- by design.
    // Was: daily_km 20.333979989333333, days 14.753629154615675,
    // load_ratio 1.1830769230769231, resupply infeasible (cause "water",
    // "No water for 180 km (~6.0 d) — carrying that reserve is 1.4 t over
    // capacity..."). The cargo and the 6-day water reserve fit (the food
    // was what tipped it over), so the party now carries only the food
    // that fits -- 0.674 d -- at exactly 100% load, which lifts the load
    // penalty and the speed, and restocks every ~16 km instead of being
    // refused. col_km, col_mod and the water gap are unchanged.
    assert_land(
        &c,
        "sparse wells",
        23.6382517376,
        12.691293896443591,
        1.0,
        0.04133333333333333,
        0.9983764623695736,
        6.0,
    );
    assert!(c.is_desert);
    assert_eq!(c.desert_tier, Some(("Sparse Wells", false)));
    near(c.dry_km, 180.0, "dry_km");
    assert!(c.carry_capped);
    near(c.carry_days.expect("carries food"), 0.6739811912225693, "carry_days");
    let r = c.resupply.expect("has capacity");
    assert!(r.feasible);
    assert_eq!(r.cause, None);
    assert_eq!(r.limited_by.as_deref(), Some("capacity"));
    assert_eq!(r.stops_needed, Some(18));
    assert_eq!(
        r.verdict,
        "18 resupply stops — every ~16 km (~0.7 d). Binding: capacity — the party carries only what it can lift and restocks on the way."
    );
}

/// Protects: wheels on Deep Sand, mounted travel in swamp, a closed pass (flagged
/// seasonal, unlike the others) and a hopeless cargo are each refused with the
/// reference's wording before the convergence loop runs.
#[test]
fn calc_land_hard_blocks_fire_before_anything_is_computed() {
    let p = jp_m4_plan();
    let st = JpStage {
        terrain: "Deep Sand".to_string(),
        ..jp_m4_stage()
    };
    assert_eq!(
        jp_calc_land(&st, &p).expect_err("blocked").reason,
        "Wheeled vehicles cannot traverse Deep Sand. Remove carts/wagons or reroute."
    );
    let st = JpStage {
        terrain: "Swamp / Marsh".to_string(),
        ..jp_m4_stage()
    };
    let mounted = JpPlan {
        transport: "Mounted Rider".to_string(),
        party: JpParty {
            carts: 0,
            ..p.party
        },
        ..p.clone()
    };
    assert_eq!(
        jp_calc_land(&st, &mounted).expect_err("blocked").reason,
        "Mounted travel is not viable in Swamp / Marsh. Switch to Walking or reroute."
    );
    // A closed pass is `seasonal`, which is what tells "wrong month" from
    // "wrong party".
    let st = JpStage {
        terrain: "Mountain Pass".to_string(),
        biome: "Mountain Highland".to_string(),
        ..jp_m4_stage()
    };
    let winter = JpPlan {
        season: "Winter".to_string(),
        party: JpParty {
            carts: 0,
            ..p.party
        },
        ..p.clone()
    };
    let err = jp_calc_land(&st, &winter).expect_err("blocked");
    assert!(err.seasonal);
    assert_eq!(
        err.reason,
        "Mountain Pass in Mountain Highland is closed by snow in Winter. \
         Travel in another season, reroute below the pass, or turn off seasonal closures in the party form."
    );
    // v1.63: 40 t of cargo against 60 kg of porter capacity cannot depart
    // at any speed, and is caught before the convergence loop ever runs.
    // RE-WORDED 2026-09-28, Ruling BS: the pre-loop test now reads the
    // cargo alone (66667%), not cargo plus a full unforaged supply
    // interval (was "Overloaded 66700% of capacity (40.0 t carried vs
    // 60 kg rated) — ... or split the load across a resupply stop.") --
    // advice a stop cannot honour for cargo.
    let hopeless = JpPlan {
        party: JpParty {
            group_size: 2,
            cargo_kg: 40000.0,
            ..JpParty::default()
        },
        ..p.clone()
    };
    assert_eq!(
        jp_calc_land(&jp_m4_stage(), &hopeless)
            .expect_err("blocked")
            .reason,
        "The cargo alone is 66667% of capacity (40.0 t carried vs 60 kg rated) — no party departs in this state, \
         and no resupply stop lightens cargo. Assign pack animals or a cart/wagon for this stage, or reduce cargo."
    );
}

/// Protects: Haste forces the soft modifiers to 1.0 (a lone courier on pavement
/// makes about 90 km a day), and sled runners on snow replace the terrain
/// modifier with 1.0 where wheels would be blocked outright.
#[test]
fn calc_land_haste_bypasses_the_soft_modifiers_and_sleds_glide_on_snow() {
    // Haste forces coordination/fatigue/grazing/foraging/load to 1.000 --
    // a lone courier on pavement makes 90 km/day.
    let st = JpStage {
        km: 150.0,
        terrain: "Paved Road".to_string(),
        ..jp_m4_stage()
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 1,
            cargo_kg: 5.0,
            horse: 1,
            ..JpParty::default()
        },
        transport: "Mounted Rider".to_string(),
        pace: "Haste".to_string(),
        hours: 10.0,
        supply_days: 2,
        grazing: "Full — graze on route".to_string(),
        ..jp_m4_plan()
    };
    let c = jp_calc_land(&st, &p).expect("not blocked");
    assert_land(
        &c,
        "haste courier",
        90.41448333333334,
        1.659026236393911,
        0.05688405797101449,
        0.0017666666666666666,
        0.9999804607394505,
        0.5,
    );
    assert_eq!(c.transport_label, "Mounted Rider — Horse");
    assert_eq!(c.mount_key, Some("horse"));

    // Sled runners on Snow / Ice replace the terrain modifier with 1.0
    // where wheels would be blocked outright.
    let st = JpStage {
        km: 100.0,
        terrain: "Snow / Ice".to_string(),
        biome: "Tundra / Polar".to_string(),
        ..jp_m4_stage()
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 6,
            cargo_kg: 500.0,
            mule: 4,
            sleds: 2,
            ..JpParty::default()
        },
        season: "Winter".to_string(),
        supply_days: 6,
        seasonal_closures: false,
        ..jp_m4_plan()
    };
    let c = jp_calc_land(&st, &p).expect("not blocked");
    assert_land(
        &c,
        "sleds",
        19.427984000000002,
        5.147214451072226,
        0.403556095382311,
        0.0172,
        0.9991154622141915,
        0.5,
    );
    assert_eq!(c.transport_label, "Baggage Train — sled-limited");
}

/// Protects: a sea leg and a river leg differ in sailing window, food and
/// resupply (a Cog is loaded at port, a Keelboat restocks along a settlement
/// interval), and a river through a desert biome carries 2.0x the river water
/// reserve rather than 1.10x.
#[test]
fn calc_water_sea_and_river_differ_in_window_food_and_resupply() {
    // A Cog on Coastal Waters: an 11 h window, 0.60 of cruise realised,
    // and a sea leg is loaded at port rather than resupplied en route.
    let st = JpStage {
        km: 500.0,
        cat: "sea".to_string(),
        terrain: "Coastal Waters".to_string(),
        route_cond: "Neutral".to_string(),
        biome: "Coastal Lowland".to_string(),
        ..jp_m4_stage()
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 6,
            cargo_kg: 40000.0,
            ..JpParty::default()
        },
        transport: "Sea Faring".to_string(),
        vessel: "Cog".to_string(),
        supply_days: 14,
        ..jp_m4_plan()
    };
    let c = jp_calc_water(&st, &p).expect("not blocked");
    near(c.daily_km, 61.379999999999995, "cog daily_km");
    near(c.days, 8.145975887911373, "cog days");
    near(c.load_ratio, 0.5131048387096774, "cog load_ratio");
    near(c.food_needed, 349.46236559139794, "cog food");
    near(c.water_needed, 698.9247311827959, "cog water");
    assert_eq!(c.crew, 20);
    assert_eq!(c.transport_label, "Sea Faring — Cog");
    assert_eq!(c.resupply.limited_by, None);
    assert_eq!(
        c.resupply.verdict,
        "Loaded at port — no en-route resupply required (51% hold)."
    );

    // A Keelboat on a calm river: a 2-day settlement interval, and real
    // resupply stops.
    let st = JpStage {
        km: 180.0,
        cat: "river".to_string(),
        terrain: "Calm River".to_string(),
        route_cond: "Mild Downstream".to_string(),
        ..jp_m4_stage()
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 4,
            cargo_kg: 5000.0,
            ..JpParty::default()
        },
        transport: "River Transport".to_string(),
        vessel: "Keelboat".to_string(),
        ..jp_m4_plan()
    };
    let c = jp_calc_water(&st, &p).expect("not blocked");
    near(c.daily_km, 59.28, "keelboat daily_km");
    near(c.days, 3.0364372469635628, "keelboat days");
    near(c.water_needed, 66.0, "keelboat water");
    assert_eq!(
        c.resupply.verdict,
        "1 resupply stop — every ~119 km (~2.0 d). Binding: food / settlement."
    );

    // The same boat through a desert biome carries 2.0x the river water
    // reserve rather than 1.10x -- a hold mid-passage cannot detour to a
    // stream the way a land party can, so jpCalcWater keeps its own rule.
    let st = JpStage {
        terrain: "Moderate River".to_string(),
        route_cond: "Neutral".to_string(),
        biome: "Hot Desert".to_string(),
        ..st
    };
    let c = jp_calc_water(&st, &p).expect("not blocked");
    near(c.water_needed, 384.0, "desert river water");
    near(c.daily_km, 37.7136, "desert river daily_km");
}

/// Protects: water legs are refused for a vessel not rated for the water (checked
/// before the season), a closed sailing season (flagged seasonal), an
/// overloaded hold, and an unnamed vessel, each with the reference's wording.
#[test]
fn calc_water_blocks_on_rating_season_and_hold() {
    let st = JpStage {
        km: 500.0,
        cat: "sea".to_string(),
        terrain: "Open Sea".to_string(),
        route_cond: "Neutral".to_string(),
        biome: "Coastal Lowland".to_string(),
        ..jp_m4_stage()
    };
    // The vessel rating is checked BEFORE the sailing season: a hull that
    // could never be here at all reports that first.
    let p = JpPlan {
        transport: "Sea Faring".to_string(),
        vessel: "Keelboat".to_string(),
        season: "Winter".to_string(),
        ..jp_m4_plan()
    };
    let err = jp_calc_water(&st, &p).expect_err("blocked");
    assert!(!err.seasonal);
    assert_eq!(
        err.reason,
        "Keelboat is not rated for open-sea conditions on this leg."
    );
    // With a hull that IS rated, winter closes the lane -- and flags it
    // seasonal.
    let p = JpPlan {
        vessel: "Cog".to_string(),
        ..p
    };
    let err = jp_calc_water(&st, &p).expect_err("blocked");
    assert!(err.seasonal);
    assert_eq!(
        err.reason,
        "Open Sea is closed to shipping in Winter (the sailing season is shut). \
         Sail in another season, hug the coast instead, or turn off seasonal closures in the party form."
    );
    // A hold that cannot take cargo + supplies is blocked inside the
    // convergence loop, not silently slowed.
    let st = JpStage {
        terrain: "Coastal Waters".to_string(),
        ..st
    };
    let p = JpPlan {
        party: JpParty {
            group_size: 6,
            cargo_kg: 1400.0,
            ..JpParty::default()
        },
        vessel: "Fishing Vessel".to_string(),
        supply_days: 14,
        season: "Summer".to_string(),
        ..p
    };
    assert_eq!(
        jp_calc_water(&st, &p).expect_err("blocked").reason,
        "Hold overloaded: 1.9 t exceeds Fishing Vessel's 1.5 t capacity."
    );
    // An unnamed vessel is the reference's own "no vessel" verdict.
    let p = JpPlan {
        vessel: "Raft".to_string(),
        party: JpParty {
            cargo_kg: 0.0,
            ..p.party
        },
        ..p
    };
    assert_eq!(
        jp_calc_water(&st, &p).expect_err("blocked").reason,
        "No vessel selected for the water leg."
    );
}

/// Protects: the best land transport is measured mode by mode on the one stage's
/// own terrain, skips modes the terrain blocks outright, and returns nothing
/// for a water stage.
#[test]
fn best_land_transport_measures_every_mode_on_one_stages_own_ground() {
    // Milestone 2's fourth deferral, unblocked by jp_calc_land: same
    // equipment, different marching order.
    let p = jp_m4_plan();
    let (mode, km) = jp_best_land_transport_for_stage(&jp_m4_stage(), &p).expect("a mode wins");
    assert_eq!(mode, "Mounted Rider");
    near(km, 31.0714, "dirt track best km/day");
    // On Forest Path the wheeled variants are blocked outright, and the
    // measurement simply skips them.
    let st = JpStage {
        terrain: "Forest Path".to_string(),
        ..jp_m4_stage()
    };
    let p2 = JpPlan {
        party: JpParty {
            carts: 0,
            travois: 2,
            ..p.party
        },
        ..p.clone()
    };
    let (mode, km) = jp_best_land_transport_for_stage(&st, &p2).expect("a mode wins");
    assert_eq!(mode, "Mounted Rider");
    near(km, 23.2918, "forest path best km/day");
    // Water stages are not its business.
    let st = JpStage {
        cat: "sea".to_string(),
        terrain: "Coastal Waters".to_string(),
        ..jp_m4_stage()
    };
    assert!(jp_best_land_transport_for_stage(&st, &p).is_none());
}

/// Protects: the dry run is the longest stretch with no river or lake within
/// reach: 25 km between a river and a lake, 45 km with the river alone, and
/// sub-ranges measure only their own span.
#[test]
fn stage_dry_km_measures_the_longest_run_with_no_freshwater_in_reach() {
    // A 16x8 grid at 5 km/cell: one river column at x=12 and one lake
    // cell at (2,3). The reach is 1.5 cells (floored), so the river wets
    // x=10..14 and the lake x=0..4 -- leaving a 25 km dry run between.
    let (gw, gh) = (16usize, 8usize);
    let mut flow = vec![0.0f32; gw * gh];
    for y in 0..gh {
        flow[y * gw + 12] = 500.0;
    }
    let mut wb = vec![0u8; gw * gh];
    wb[3 * gw + 2] = 2;
    let pts: Vec<(f64, f64)> = (0..gw).map(|x| (x as f64, 3.0)).collect();
    near(
        jp_stage_dry_km(
            &pts,
            0,
            gw - 1,
            5.0,
            Some(&wb),
            Some(&flow),
            gw,
            gh,
            100.0,
            800.0,
        ),
        25.0,
        "river + lake",
    );
    // Without the lake the party is dry from the start: 45 km.
    near(
        jp_stage_dry_km(
            &pts,
            0,
            gw - 1,
            5.0,
            None,
            Some(&flow),
            gw,
            gh,
            100.0,
            800.0,
        ),
        45.0,
        "river only",
    );
    // Sub-ranges measure only their own span.
    near(
        jp_stage_dry_km(
            &pts,
            0,
            5,
            5.0,
            Some(&wb),
            Some(&flow),
            gw,
            gh,
            100.0,
            800.0,
        ),
        5.0,
        "first half",
    );
    near(
        jp_stage_dry_km(&pts, 6, 10, 5.0, None, Some(&flow), gw, gh, 100.0, 800.0),
        15.0,
        "middle",
    );
}

/// Protects: v1.51's audit finding: the tightest land stage sets the required
/// resupply spacing and the route's own settlements are compared with it; water
/// and blocked stages are ignored, a party carrying no food is never unmet on
/// food, and a route with nothing to measure returns nothing.
#[test]
fn resupply_reach_compares_the_stated_requirement_with_the_real_route() {
    // v1.51's audit finding: the tightest land stage needs a resupply
    // every 60 km (5 days x 12 km/day), and the route's own settlements
    // leave a 2200 km gap. Water stages and blocked stages are ignored.
    let pts: Vec<(f64, f64)> = (0..100).map(|x| (x as f64, 3.0)).collect();
    let stages = vec![
        ResupplyReachStage {
            blocked: false,
            cat: "land".to_string(),
            daily_km: 20.0,
            supply_days: 7,
        },
        ResupplyReachStage {
            blocked: false,
            cat: "land".to_string(),
            daily_km: 12.0,
            supply_days: 5,
        },
        ResupplyReachStage {
            blocked: false,
            cat: "sea".to_string(),
            daily_km: 60.0,
            supply_days: 14,
        },
        ResupplyReachStage {
            blocked: true,
            cat: "land".to_string(),
            daily_km: 5.0,
            supply_days: 2,
        },
    ];
    let r = jp_resupply_reach(&pts, 50.0, 16, &stages, &[(20.0, 3.0), (55.0, 3.0)], true)
        .expect("measurable");
    near(r.required_km, 60.0, "required_km");
    near(r.max_gap_km, 2200.0, "max_gap_km");
    near(r.gap_at_km, 2750.0, "gap_at_km");
    near(r.total_km, 4950.0, "total_km");
    assert_eq!(r.stops, 2);
    assert!(r.unmet && r.carry_food);
    near(r.shortfall, 36.666666666666664, "shortfall");
    // With no stops at all the whole route is one gap...
    let r = jp_resupply_reach(&pts, 50.0, 16, &stages, &[], true).expect("measurable");
    near(r.max_gap_km, 4950.0, "no stops max_gap_km");
    near(r.shortfall, 82.5, "no stops shortfall");
    assert!(r.unmet);
    // ...but a party carrying no food is never "unmet" on food.
    let r = jp_resupply_reach(&pts, 50.0, 16, &stages, &[], false).expect("measurable");
    assert!(!r.unmet && !r.carry_food);
    // A route with nothing to measure returns nothing.
    assert!(jp_resupply_reach(&pts[..1], 50.0, 16, &stages, &[], true).is_none());
    assert!(jp_resupply_reach(&pts, 50.0, 16, &[], &[], true).is_none());
}
// ========================================================================
// Journey Planner milestone 5 -- route/stage derivation.
//
// Golden-verified against the frozen reference. Seven line ranges were
// sliced out of `reference/Cartalith Gen1 v2.10.html` -- `riverCoarseEase`
// (2641-2675), `classifyBiome` (5736-5743), `BIOME_KEYS`/`BIOME_INDEX`
// (6796-6797), the cart paint layers (6810-6877), the whole Journey
// Planner (17297-19419), `_civPassedSettlements` (21154-21175),
// `_civWalkWayCells` (21766-21777) and `_jpModeForRoute` (20368-20379) --
// and evaluated in a bare Node `vm.runInContext` with no DOM. Each slice
// carried a **block-comment balance assertion** on its own boundaries, the
// technique milestone 4 introduced; it caught three genuine boundary
// errors here before anything was trusted (the `riverCoarseEase`, cart and
// `_civWalkWayCells` slices each ran one line into the next comment
// block), and the JS parser caught a fourth (the Journey Planner slice cut
// `_jpPlan`'s closing brace).
//
// The world driven through it is deliberately synthetic and *exactly*
// reproducible: every field is a closed form in `+ - * /` over exact
// values, with no transcendental anywhere, so [`m5_world`] below rebuilds
// the identical `f32` grids the harness used rather than embedding them.
// Only the *outputs* are embedded, and every one of them is that run's.
// ========================================================================

const M5_GW: usize = 24;
/// Height in cells of the milestone-5 synthetic world, paired with `M5_GW`; judgement, source not recorded (small enough to embed outputs, large enough for a valley and a lake).
const M5_GH: usize = 16;
/// Sea level of the milestone-5 world, as a fraction of the height range; the reference harness's own value, source not recorded beyond that.
const M5_SEA: f64 = 0.42;
/// Metres of relief at the world's maximum height, used to turn heights into slopes; the milestone-5 harness's value, source not recorded beyond that.
const M5_PEAK_M: f64 = 4000.0;
/// Width of the milestone-5 world in kilometres, which sets the cell size and so every stage length; the milestone-5 harness's value, source not recorded beyond that.
const M5_MAP_WIDTH_KM: f64 = 800.0;
/// Flow-accumulation value from which a cell counts as a river in the milestone-5 world; the milestone-5 harness's value, source not recorded beyond that.
const M5_FLOW_THRESH: f64 = 10.0;
/// Relative tolerance of the milestone-5 goldens (1e-9), tight enough to catch a changed constant and loose enough to absorb last-bit float differences.
const M5_EPS: f64 = 1e-9;

/// The owned grids and tables behind the milestone-5 world: height, temperature,
/// rain, flow, water bodies, territory, the painted cart biome and terrain layers,
/// road cells, places, and coarse ocean and wind fields. Owned so that
/// [`m5_world`] can borrow them into a `JpWorld`.
struct M5Fields {
    field: Vec<f32>,
    temp: Vec<f32>,
    rain: Vec<f32>,
    flow: Vec<f32>,
    water_bodies: Vec<u8>,
    territory: Vec<i32>,
    cart_biome: Vec<u8>,
    cart_terrain: Vec<u8>,
    road_cells: std::collections::HashMap<(i64, i64), JpRoadCell>,
    places: Vec<JpPlace>,
    ocean: JpCoarseField,
    wind: JpCoarseField,
}

/// Rebuilds the milestone-5 synthetic world exactly as the reference harness built
/// it. Every field is a closed form in `+ - * /` over exact values with no
/// transcendental, so the `f32` grids are reproducible and only the outputs are
/// embedded. It holds an eastward ramp with a central valley, a river down column
/// 17, a lake at x 12..15 and y 6..8, a claimed territory block, two hand-drawn
/// ways and one generated road edge, five places and coarse 6x4 ocean and wind
/// fields.
fn m5_fields() -> M5Fields {
    let n = M5_GW * M5_GH;
    let (mut field, mut temp, mut rain, mut flow) =
        (vec![0f32; n], vec![0f32; n], vec![0f32; n], vec![0f32; n]);
    let mut water_bodies = vec![0u8; n];
    // `0` = unclaimed, the live grid's convention. This fixture was built
    // with `-1` until 2026-09-26, which let `jp_claimed_at`'s old `>= 0`
    // discriminate here while it read every live cell as claimed; the
    // golden values below were captured on that `-1` grid and are
    // unchanged under `> 0` on this one.
    let mut territory = vec![0i32; n];
    for y in 0..M5_GH {
        for x in 0..M5_GW {
            let i = y * M5_GW + x;
            let fx = x as f64 / (M5_GW - 1) as f64;
            let fy = y as f64 / (M5_GH - 1) as f64;
            let mut h = 0.10 + 1.05 * fx;
            if h > 1.0 {
                h = 1.0;
            }
            let valley = 1.0 - (fy - 0.5).abs() * 2.0;
            h -= 0.22 * valley;
            field[i] = h as f32;
            let above = (h - M5_SEA).max(0.0);
            temp[i] = (30.0 - 34.0 * fy - 12.0 * above / (1.0 - M5_SEA)) as f32;
            rain[i] = (0.08 + 0.62 * fy) as f32;
            flow[i] = if x == 17 { 30.0f32 } else { 0.5f32 };
            water_bodies[i] = u8::from((field[i] as f64) < M5_SEA);
            if (12..=15).contains(&x) && (6..=8).contains(&y) {
                water_bodies[i] = 2; // lake
            }
            if (10..=20).contains(&x) && (4..=12).contains(&y) {
                territory[i] = 1;
            }
        }
    }
    let cart_biome = build_cart_biome(
        &field,
        &water_bodies,
        &temp,
        &rain,
        M5_GW,
        M5_GH,
        false,
        M5_SEA,
    );
    let cart_terrain = build_cart_terrain(
        &field,
        &water_bodies,
        &temp,
        &rain,
        M5_GW,
        M5_GH,
        false,
        M5_SEA,
    );

    let way = |pts: Vec<(f64, f64)>, way_type: WayType| Way {
        tid: 0,
        pts,
        brks: Vec::new(),
        km: 0.0,
        name: String::new(),
        way_type,
        a_idx: 0,
        b_idx: 1,
        hidden: false,
    };
    let ways = vec![
        way(vec![(9.0, 6.0), (14.0, 6.0), (20.0, 6.0)], WayType::Highway),
        way(vec![(16.0, 9.0), (19.0, 12.0)], WayType::Track),
    ];
    let edges = vec![RoadEdge {
        a: 0,
        b: 1,
        path: vec![11 * M5_GW + 11, 11 * M5_GW + 12, 11 * M5_GW + 13],
    }];
    let road_cells = jp_road_cells(&ways, &[], &edges, M5_GW);

    let place = |name: &str, kind: &str, x: f64, y: f64| JpPlace {
        name: name.to_string(),
        kind: kind.to_string(),
        x,
        y,
    };
    let places = vec![
        place("Aldermoor", "city", 9.0, 3.0),
        place("Brackwater", "town", 12.0, 6.0),
        place("Carrowden", "village", 17.0, 10.0),
        place("Dunmarch", "town", 21.0, 13.0),
        place("", "hamlet", 5.0, 1.0),
    ];

    let (mut ou, mut ov, mut wu, mut wv) = (
        vec![0f32; 24],
        vec![0f32; 24],
        vec![0f32; 24],
        vec![0f32; 24],
    );
    for k in 0..24usize {
        ou[k] = (0.5 - (k % 3) as f64 * 0.25) as f32;
        ov[k] = (0.25 * ((k % 4) as f64 - 1.0)) as f32;
        wu[k] = (1.5 - (k % 5) as f64 * 0.5) as f32;
        wv[k] = (0.5 * ((k % 3) as f64 - 1.0)) as f32;
    }
    M5Fields {
        field,
        temp,
        rain,
        flow,
        water_bodies,
        territory,
        cart_biome,
        cart_terrain,
        road_cells,
        places,
        ocean: JpCoarseField {
            ww: 6,
            wh: 4,
            u: ou,
            v: ov,
            max_speed: 1.0,
        },
        wind: JpCoarseField {
            ww: 6,
            wh: 4,
            u: wu,
            v: wv,
            max_speed: 1.0,
        },
    }
}

/// Borrows `f` into the `JpWorld` the planner reads, with every optional field present.
fn m5_world(f: &M5Fields) -> JpWorld<'_> {
    JpWorld {
        gw: M5_GW,
        gh: M5_GH,
        world: false,
        map_width_km: M5_MAP_WIDTH_KM,
        sea_level: M5_SEA,
        peak_m: M5_PEAK_M,
        field: &f.field,
        cart_biome: &f.cart_biome,
        cart_terrain: &f.cart_terrain,
        temp: &f.temp,
        rain: &f.rain,
        flow_field: Some(&f.flow),
        flow_thresh: M5_FLOW_THRESH,
        water_bodies: Some(&f.water_bodies),
        territory: Some(&f.territory),
        places: &f.places,
        road_cells: &f.road_cells,
        ocean_field: Some(&f.ocean),
        wind_field: Some(&f.wind),
        // No river network: the milestone-5 golden is the reference's own
        // derivation (Ruling CD item 1 reads a network only under River
        // Transport, which this fixture's plans do not use).
        river_net: None,
        // No slope measurement: the milestone-5/6 goldens stay the
        // reference's own derivation (Ruling CD item 2 measures slope only
        // when a world asks). `m5_slope_moves_only_the_land_legs` plans
        // this fixture with it and pins what it moves.
        measure_slope: false, dominant_stage_biome: false,
        drawn_rivers: None,
        carve_mask: None,
        drawn_net: None,
    }
}

/// Protects: Ruling EU item 2's source map: `jp_road_sources` credits exactly the
/// cells `jp_road_cells` credits, and each cell's source class has the very
/// planner row the cell carries (the M5 fixture's highway, track and edge,
/// which overlap), so a way span can never name a way the planner did not cost.
#[test]
fn road_sources_cover_exactly_the_road_cells() {
    let f = m5_fields();
    let way = |pts: Vec<(f64, f64)>, way_type: WayType| Way {
        tid: 0,
        pts,
        brks: Vec::new(),
        km: 0.0,
        name: String::new(),
        way_type,
        a_idx: 0,
        b_idx: 1,
        hidden: false,
    };
    let ways = vec![
        way(vec![(9.0, 6.0), (14.0, 6.0), (20.0, 6.0)], WayType::Highway),
        way(vec![(16.0, 9.0), (19.0, 12.0)], WayType::Track),
    ];
    let edges = vec![RoadEdge { a: 0, b: 1, path: vec![11 * M5_GW + 11, 11 * M5_GW + 12, 11 * M5_GW + 13] }];
    let src = jp_road_sources(&ways, &[], &edges, M5_GW);
    assert_eq!(src.len(), f.road_cells.len());
    let mut kinds = std::collections::HashSet::new();
    for (k, cell) in &f.road_cells {
        let s = src.get(k).unwrap_or_else(|| panic!("cell {k:?} has no source"));
        let row = way_class::planner_row(s.class).expect("a land class");
        assert_eq!((row.terrain, row.cond), (cell.terrain, cell.cond), "cell {k:?}");
        kinds.insert(std::mem::discriminant(&s.src));
    }
    assert_eq!(kinds.len(), 2, "generated ways and the edge both own cells");
    assert_eq!(src[&(12, 6)].src, JpWaySrc::Generated(0));
    assert_eq!(src[&(12, 11)].src, JpWaySrc::Edge(0));
}

/// Protects: `jp_way_spans`: a route along the M5 highway is one span naming it,
/// whose km is the stage-km rule over its points (11 one-cell steps of
/// 800 / 24 km); a single point off the road inside it is bridged, two end it.
#[test]
fn way_spans_name_the_way_a_route_rides_and_bridge_one_point() {
    let f = m5_fields();
    let w = m5_world(&f);
    let way = |pts: Vec<(f64, f64)>, way_type: WayType| Way {
        tid: 0,
        pts,
        brks: Vec::new(),
        km: 0.0,
        name: String::new(),
        way_type,
        a_idx: 0,
        b_idx: 1,
        hidden: false,
    };
    let ways = vec![way(vec![(9.0, 6.0), (14.0, 6.0), (20.0, 6.0)], WayType::Highway)];
    let src = jp_road_sources(&ways, &[], &[], M5_GW);
    let mut pts: Vec<(f64, f64)> = vec![(4.0, 12.0)];
    pts.extend((9..=20).map(|x| (x as f64, 6.0)));
    pts.push((22.0, 13.0));
    let spans = jp_way_spans(&w, &src, &pts, &[]);
    assert_eq!(spans.len(), 1, "{spans:?}");
    let s = spans[0];
    assert_eq!((s.i0, s.i1, s.src, s.class), (1, 12, JpWaySrc::Generated(0), way_class::WayClass::Highway));
    assert!((s.km - 11.0 * 800.0 / 24.0).abs() < 1e-9, "km {}", s.km);
    // One point lifted three cells off the road is bridged ...
    let mut one = pts.clone();
    one[6].1 = 9.5;
    let spans = jp_way_spans(&w, &src, &one, &[]);
    assert_eq!(spans.len(), 1);
    assert_eq!((spans[0].i0, spans[0].i1), (1, 12));
    // ... two in a row end the span.
    one[7].1 = 9.5;
    let spans = jp_way_spans(&w, &src, &one, &[]);
    assert_eq!(spans.iter().map(|s| (s.i0, s.i1)).collect::<Vec<_>>(), vec![(1, 5), (8, 12)]);
    // Points sailed on a river leg ride no way: marking 6 and 7 afloat on the
    // straight route splits the span exactly there.
    let mut afloat = vec![false; pts.len()];
    afloat[6] = true;
    afloat[7] = true;
    let spans = jp_way_spans(&w, &src, &pts, &afloat);
    assert_eq!(spans.iter().map(|s| (s.i0, s.i1)).collect::<Vec<_>>(), vec![(1, 5), (8, 12)]);
}

/// The 24-point sample polyline the milestone-5 tests plan along, running diagonally from (2, 2) to (22, 13) in equal steps.
fn m5_pts() -> Vec<(f64, f64)> {
    (0..=23)
        .map(|k| {
            (
                2.0 + k as f64 * (20.0 / 23.0),
                2.0 + k as f64 * (11.0 / 23.0),
            )
        })
        .collect()
}

/// The reference's own "Merchant caravan" party, as the harness drove it,
/// on the vessel `_jpEnsurePlan` auto-corrected to.
fn m5_plan() -> JpPlan {
    JpPlan {
        party: JpParty {
            group_size: 12,
            cargo_kg: 900.0,
            mule: 8,
            horse: 2,
            carts: 2,
            ..JpParty::default()
        },
        transport: "Baggage Train".to_string(),
        vessel: "Keelboat".to_string(),
        supply_days: 7,
        season: "Summer".to_string(),
        pace: "Standard Pace".to_string(),
        hours: 8.0,
        grazing: "Partial — graze at camp".to_string(),
        foraging: "None".to_string(),
        ..JpPlan::default()
    }
}

/// Asserts `a` equals the reference value `b` within `M5_EPS` relative (floored at 1.0), naming `what` and both values on failure.
fn near5(a: f64, b: f64, what: &str) {
    assert!(
        (a - b).abs() <= M5_EPS * b.abs().max(1.0),
        "{what}: got {a}, reference {b}"
    );
}

/// Protects: the painted cart biome and terrain indices at eight probe cells, and
/// the legacy biome the planner derives from them, match the reference,
/// including the `Hills` index that must be classified from the climate beneath
/// it and the unreachable cold-desert split.
#[test]
fn m5_cart_paint_layers_match_the_reference_cell_by_cell() {
    let f = m5_fields();
    // (x, y, CART_BIOMES index, CART_TERRAINS index, jpLegacyBiomeOf)
    let expect: [(usize, usize, u8, u8, &str); 8] = [
        (2, 2, 15, 0, "Coastal Lowland"),
        (9, 3, 1, 6, "Coastal Lowland"),
        (13, 7, 14, 0, "Coastal Lowland"),
        (17, 10, 13, 6, "Boreal Taiga"),
        (21, 13, 8, 12, "Mountain Highland"),
        (23, 0, 8, 8, "Mountain Highland"),
        (0, 15, 15, 0, "Coastal Lowland"),
        (12, 8, 14, 0, "Coastal Lowland"),
    ];
    for (x, y, cb, ct, legacy) in expect {
        let i = y * M5_GW + x;
        assert_eq!(f.cart_biome[i], cb, "cart biome at ({x},{y})");
        assert_eq!(f.cart_terrain[i], ct, "cart terrain at ({x},{y})");
        assert_eq!(
            jp_legacy_biome_of(f.cart_biome[i], f.temp[i] as f64, f.rain[i] as f64),
            legacy,
            "legacy biome at ({x},{y})"
        );
    }
    // The `Hills` (13) index is the one that has no JP_BIOMES entry of its
    // own and must be classified from the climate underneath it.
    assert_eq!(CART_BIOMES[12], "Hills");
    assert_eq!(jp_legacy_biome_of(13, -20.0, 0.5), "Tundra / Polar");
    assert_eq!(jp_legacy_biome_of(13, 30.0, 0.05), "Hot Desert");
    // `jp_biome_key`'s cold-desert split is unreachable *through this
    // branch*: `classify_biome` only returns `desert` above 12 C. Cold
    // desert reaches the planner as its own painted index (9) instead --
    // the reference's own structure, not a gap here.
    assert_eq!(jp_legacy_biome_of(13, 5.0, 0.05), "Steppe / Grassland");
    assert_eq!(jp_legacy_biome_of(9, 5.0, 0.05), "Cold Desert / Badlands");
    // Unpainted and both water indices fall through to the default.
    assert_eq!(jp_legacy_biome_of(0, 15.0, 0.4), "Coastal Lowland");
    assert_eq!(jp_legacy_biome_of(14, 15.0, 0.4), "Coastal Lowland");
}

/// Protects: road cells dilate one cell either side of a highway, the highway
/// outranks a track where they overlap, a generated road edge is always a plain
/// dirt track, and open country carries no road.
#[test]
fn m5_road_cells_dilate_and_let_a_highway_beat_a_track() {
    let f = m5_fields();
    assert_eq!(f.road_cells.len(), 81, "road cell count");
    // The highway along y=6 dilates to y=5..7.
    for y in 5..=7 {
        let c = f.road_cells.get(&(10, y)).expect("highway cell");
        assert_eq!(
            (c.terrain, c.cond, c.pri),
            ("Paved Road", "Maintained", 3),
            "highway at (10,{y})"
        );
    }
    // `state.roads.edges`' own path is always a plain dirt track.
    let c = f.road_cells.get(&(10, 11)).expect("reference-road cell");
    assert_eq!((c.terrain, c.cond, c.pri), ("Dirt Track", "Standard", 1));
    assert!(
        !f.road_cells.contains_key(&(2, 2)),
        "open country carries no road"
    );
}

/// Protects: `jp_road_cells`' new `manual_ways` branch: the reference's own
/// `'ancient' -> ["Dirt Track","Deteriorated"]` mapping (the tuple no
/// generated [`WayType`] produces), a manual `Track` reading the same
/// track row as a generated track, and a `SeaLane` filtered out
/// exactly like the reference's own `w.sea||w.type==='sea-lane'` guard.
#[test]
fn jp_road_cells_reads_hand_drawn_ways_including_ancient() {
    // Protects: hand-drawn ways become road cells: an ancient way gets the
    //   reference's own distinct deteriorated tuple, a manual track reads the
    //   track row a generated track reads, and sea lanes and hidden ways never become land
    //   road cells.
    let gw = 20usize;
    let manual = vec![
        tools::ManualWay {
            pts: vec![(3.0, 3.0), (3.0, 3.0)],
            brks: vec![],
            km: 0.0,
            sea: false,
            way_type: tools::ManualWayType::Ancient,
            name: String::new(),
            hidden: false,
        },
        tools::ManualWay {
            pts: vec![(9.0, 9.0), (9.0, 9.0)],
            brks: vec![],
            km: 0.0,
            sea: false,
            way_type: tools::ManualWayType::Track,
            name: String::new(),
            hidden: false,
        },
        tools::ManualWay {
            pts: vec![(15.0, 15.0), (15.0, 15.0)],
            brks: vec![],
            km: 0.0,
            sea: true,
            way_type: tools::ManualWayType::SeaLane,
            name: String::new(),
            hidden: false,
        },
        // A hidden ancient way must not appear either.
        tools::ManualWay {
            pts: vec![(1.0, 1.0), (1.0, 1.0)],
            brks: vec![],
            km: 0.0,
            sea: false,
            way_type: tools::ManualWayType::Ancient,
            name: String::new(),
            hidden: true,
        },
    ];
    let cells = jp_road_cells(&[], &manual, &[], gw);
    assert_eq!(
        (cells[&(3, 3)].terrain, cells[&(3, 3)].cond, cells[&(3, 3)].pri),
        ("Dirt Track", "Deteriorated", 1),
        "ancient gets the reference's own distinct condition"
    );
    // Re-baselined 2026-10-11 under Ruling CD (addendum item 5): was
    // ("Dirt Track", "Standard", 1), the road's tuple; a track now reads
    // its own slower row, the same one a generated track reads.
    assert_eq!(
        (cells[&(9, 9)].terrain, cells[&(9, 9)].cond, cells[&(9, 9)].pri),
        ("Dirt Track", "None / Wild", 1),
        "manual Track reads the track row"
    );
    assert!(
        !cells.contains_key(&(15, 15)),
        "a sea lane must not become a land road cell"
    );
    assert!(!cells.contains_key(&(1, 1)), "a hidden way is not drawn");
}

/// Protects: the infrastructure context is the world's own areal settlement
/// density: five places over the land area give the reference's
/// expected-per-100 km2 and land area, counted off the real height field.
#[test]
fn m5_infra_context_is_the_worlds_own_areal_settlement_density() {
    let f = m5_fields();
    let ctx = jp_infra_context(
        f.places.len(),
        6.0 * (M5_MAP_WIDTH_KM / M5_GW as f64),
        &f.field,
        M5_GW,
        M5_GH,
        M5_SEA,
        M5_MAP_WIDTH_KM,
    );
    near5(
        ctx.expected_per_100,
        0.789_473_684_210_526_2,
        "expectedPer100",
    );
    near5(ctx.land_km2, 253_333.333_333_333_37, "landKm2");
    assert_eq!(ctx.count, 5);
}

/// Protects: the stage infrastructure tier applies all three reference
/// corrections: no settlement in reach is not hostile by itself (Ruined
/// Region), open water is not tiered by land settlement density, and only a
/// genuine hostile terrain signal reaches the bottom tier.
#[test]
fn m5_stage_infra_applies_all_three_of_the_references_corrections() {
    let f = m5_fields();
    let ctx = jp_infra_context(
        f.places.len(),
        6.0 * (M5_MAP_WIDTH_KM / M5_GW as f64),
        &f.field,
        M5_GW,
        M5_GH,
        M5_SEA,
        M5_MAP_WIDTH_KM,
    );
    let base = JpDerivedStage {
        cat: "land".to_string(),
        biome: "Steppe / Grassland".to_string(),
        terrain: "Dirt Track".to_string(),
        route_cond: String::new(),
        derived_cond: None,
        current: None,
        infra: String::new(),
        km: 40.0,
        i0: 0,
        i1: 1,
        rx: 0,
        gain: 0.0,
        loss: 0.0,
        settlements: 1,
        claimed_frac: 0.0,
        dry_km: 0.0,
        mx: 0.0,
        my: 0.0,
        slope: None,
        river_leg: None,
        base: Some(0),
    };
    assert_eq!(jp_stage_infra(&base, &ctx), "Sparse Settlements");
    assert_eq!(
        jp_stage_infra(
            &JpDerivedStage {
                claimed_frac: 0.6,
                ..base.clone()
            },
            &ctx
        ),
        "Sparse Settlements"
    );
    // (b): no settlement in reach is NOT a hostile signal on its own.
    assert_eq!(
        jp_stage_infra(
            &JpDerivedStage {
                settlements: 0,
                ..base.clone()
            },
            &ctx
        ),
        "Ruined Region"
    );
    // (c): open water is not tiered by LAND settlement density at all.
    let sea = JpDerivedStage {
        cat: "sea".to_string(),
        terrain: "Open Sea".to_string(),
        settlements: 0,
        ..base.clone()
    };
    assert_eq!(jp_stage_infra(&sea, &ctx), "Stable Settlements");
    // ...but a real hostile signal does reach the bottom tier.
    let hostile = JpDerivedStage {
        settlements: 0,
        terrain: "Ruins / Debris".to_string(),
        ..base
    };
    assert_eq!(jp_stage_infra(&hostile, &ctx), "Hostile / Dead Zone");
}

/// Protects: the river condition bands every gradient (strong and mild, up and
/// down, neutral) from net drop per km against 8 and 35 m/km, and a zero-length
/// stage divides by the reference's own 1e-6 floor instead of producing NaN.
#[test]
fn m5_river_condition_bands_every_gradient() {
    // (loss - gain) / km, in m/km, against 8.0 / 35.0.
    assert_eq!(jp_river_condition(100.0, 0.0, 4000.0), "Strong Downstream");
    assert_eq!(jp_river_condition(100.0, 0.0, 1200.0), "Mild Downstream");
    assert_eq!(jp_river_condition(100.0, 0.0, 0.0), "Neutral");
    assert_eq!(jp_river_condition(100.0, 1200.0, 0.0), "Mild Upstream");
    assert_eq!(jp_river_condition(100.0, 4000.0, 0.0), "Strong Upstream");
    // A zero-length stage divides by the reference's own 1e-6 floor
    // rather than producing NaN.
    assert_eq!(jp_river_condition(0.0, 0.0, 0.0), "Neutral");
}

/// Protects: the coarse-field index inverts the field's own cell mapping at the
/// corners and interior, and a degenerate one-wide field is the reference's -1
/// (`None`).
#[test]
fn m5_coarse_idx_inverts_the_fields_own_mapping() {
    assert_eq!(jp_coarse_idx(0.0, 0.0, 6, 4, M5_GW, M5_GH), Some(0));
    assert_eq!(jp_coarse_idx(23.0, 15.0, 6, 4, M5_GW, M5_GH), Some(23));
    assert_eq!(jp_coarse_idx(11.5, 7.5, 6, 4, M5_GW, M5_GH), Some(15));
    // A degenerate field is the reference's own -1.
    assert_eq!(jp_coarse_idx(0.0, 0.0, 1, 4, M5_GW, M5_GH), None);
}

/// Protects: the sea condition is read from the real wind and current (Cog
/// favourable on both, Caravel on wind alone), an oared hull scores 0 on wind
/// so is never given a fabricated favourable-wind bonus, and with neither field
/// the result is Neutral.
#[test]
fn m5_sea_condition_reads_the_real_wind_and_current_and_zeroes_an_oared_hull() {
    let f = m5_fields();
    let pts = m5_pts();
    let cond = |v: &str| {
        jp_sea_condition(
            &pts,
            0,
            6,
            Some(&f.ocean),
            Some(&f.wind),
            v,
            M5_GW,
            M5_GH,
            false,
        )
    };
    assert_eq!(cond("Cog"), "Favorable Wind & Current");
    assert_eq!(cond("Caravel"), "Favorable Wind");
    // An oared hull scores 0 on wind -- letting the flat oared polar read
    // as "permanently favourable wind" would be a fabricated bonus.
    assert_eq!(cond("River Barge"), "Neutral");
    // With neither field there is nothing to derive from.
    assert_eq!(
        jp_sea_condition(&pts, 0, 6, None, None, "Cog", M5_GW, M5_GH, false),
        "Neutral"
    );
}

/// Protects: the route splits into the reference's seven stages with the same
/// category, biome, terrain, condition, infrastructure, length, indices, climb,
/// descent, settlements, claimed fraction, dry run and wildlife terms, and a
/// lake crossing within 2 cells of a shore reads as river (v1.102).
#[test]
fn m5_derive_stages_matches_the_reference_stage_for_stage() {
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    let stages = jp_derive_stages(&world, &pts, &m5_plan());

    #[allow(clippy::type_complexity)]
    let expect: [(
        &str,
        &str,
        &str,
        &str,
        Option<&str>,
        &str,
        f64,
        usize,
        usize,
        u32,
        f64,
        f64,
        usize,
        f64,
        f64,
        f64,
        f64,
    ); 7] = [
        (
            "sea",
            "Coastal Lowland",
            "Coastal Waters",
            "Neutral",
            Some("Neutral"),
            "Stable Settlements",
            165.401_626_239_323_6,
            0,
            5,
            0,
            0.0,
            0.0,
            2,
            0.0,
            0.0,
            3.739_130_434_782_608_4,
            2.956_521_739_130_434_6,
        ),
        (
            "sea",
            "Coastal Lowland",
            "Sheltered Bay",
            "Neutral",
            Some("Neutral"),
            "Stable Settlements",
            165.401_626_239_323_6,
            6,
            10,
            0,
            0.0,
            0.0,
            3,
            0.5,
            0.0,
            8.956_521_739_130_434,
            5.826_086_956_521_739,
        ),
        (
            "river",
            "Coastal Lowland",
            "Calm River",
            "Neutral",
            Some("Neutral"),
            "Stable Settlements",
            99.240_975_743_594_19,
            11,
            13,
            0,
            469.965_063_292_404_8,
            0.0,
            2,
            1.0,
            0.0,
            12.434_782_608_695_652,
            7.739_130_434_782_609,
        ),
        (
            "land",
            "Boreal Taiga",
            "Hills",
            "None / Wild",
            None,
            "Stable Settlements",
            33.080_325_247_864_67,
            14,
            14,
            0,
            517.141_407_933_728_5,
            0.0,
            2,
            1.0,
            0.0,
            14.173_913_043_478_26,
            8.695_652_173_913_043,
        ),
        (
            "land",
            "Boreal Taiga",
            "Dirt Track",
            // Re-baselined 2026-10-11 under Ruling CD (addendum item 5):
            // was "Standard". This stage rides the fixture's generated
            // Track, which now reads its own `None / Wild` row.
            "None / Wild",
            None,
            "Stable Settlements",
            99.240_975_743_594_13,
            15,
            17,
            1,
            1_146.826_661_866_286_5,
            0.0,
            2,
            1.0,
            0.0,
            15.913_043_478_260_87,
            9.652_173_913_043_478,
        ),
        (
            "land",
            "Mountain Highland",
            "Dirt Track",
            // Re-baselined 2026-10-11 under Ruling CD (addendum item 5):
            // was "Standard". This stage rides the fixture's generated
            // Track, which now reads its own `None / Wild` row.
            "None / Wild",
            None,
            "Stable Settlements",
            132.321_300_991_458_94,
            18,
            21,
            0,
            1_259.170_318_471_974,
            0.0,
            2,
            1.0,
            33.080_325_247_864_75,
            18.521_739_130_434_78,
            11.086_956_521_739_13,
        ),
        (
            "land",
            "Mountain Highland",
            "Snow / Ice",
            "None / Wild",
            None,
            "Stable Settlements",
            66.160_650_495_729_44,
            22,
            23,
            0,
            202.298_986_500_708,
            0.0,
            2,
            0.0,
            33.080_325_247_864_72,
            21.130_434_782_608_695,
            12.521_739_130_434_783,
        ),
    ];
    assert_eq!(stages.len(), expect.len(), "stage count");
    for (i, e) in expect.iter().enumerate() {
        let s = &stages[i];
        assert_eq!(
            (
                s.cat.as_str(),
                s.biome.as_str(),
                s.terrain.as_str(),
                s.route_cond.as_str()
            ),
            (e.0, e.1, e.2, e.3),
            "stage {i} strings"
        );
        assert_eq!(s.derived_cond.as_deref(), e.4, "stage {i} derivedCond");
        assert_eq!(s.infra, e.5, "stage {i} infra");
        near5(s.km, e.6, &format!("stage {i} km"));
        assert_eq!(
            (s.i0, s.i1, s.rx),
            (e.7, e.8, e.9),
            "stage {i} indices/crossings"
        );
        near5(s.gain, e.10, &format!("stage {i} gain"));
        near5(s.loss, e.11, &format!("stage {i} loss"));
        assert_eq!(s.settlements, e.12, "stage {i} settlements");
        near5(s.claimed_frac, e.13, &format!("stage {i} claimedFrac"));
        near5(s.dry_km, e.14, &format!("stage {i} dryKm"));
        near5(s.mx, e.15, &format!("stage {i} mx"));
        near5(s.my, e.16, &format!("stage {i} my"));
    }
    // The lake crossing is river-like because its middle is within 2 cells
    // of a shore (v1.102); a genuinely wide lake would read as open water.
    assert_eq!(stages[2].terrain, "Calm River");
    // A stage's derived object feeds the calculators unchanged apart from
    // the wildlife multiplier milestone 4 substituted for mx/my.
    let st = stages[5].to_stage(1.0);
    assert_eq!(
        (
            st.km,
            st.terrain.as_str(),
            st.dry_km,
            st.wildlife_forage_mod
        ),
        (stages[5].km, "Dirt Track", stages[5].dry_km, 1.0)
    );
}

/// Protects: transshipments count land-to-water changes between stages, the
/// overhead compounds (three transfers are 1.05^3 - 1, not 15%) and a negative
/// count is clamped to 0.
#[test]
fn m5_transshipments_count_land_water_changes_and_compound() {
    let f = m5_fields();
    let world = m5_world(&f);
    let stages = jp_derive_stages(&world, &m5_pts(), &m5_plan());
    assert_eq!(civ_transshipments(&stages), 1);
    near5(
        civ_transfer_overhead(1, None),
        0.050_000_000_000_000_044,
        "transferOverhead(1)",
    );
    // Compounding, not additive: three transfers are ~15.8%, not 15%.
    near5(
        civ_transfer_overhead(3, None),
        1.05f64.powi(3) - 1.0,
        "transferOverhead(3)",
    );
    assert_eq!(
        civ_transshipments(&stages[..1]),
        0,
        "one stage cannot transship"
    );
    assert_eq!(
        civ_transfer_overhead(-4, None),
        0.0,
        "a negative count is clamped"
    );
}

/// Protects: the settlements a route passes, and their stop keys, match the
/// reference in order, and the `_at` variant reports the same places each at
/// the first route point where it was the nearest in range.
#[test]
fn m5_passed_settlements_and_stop_keys_match_the_reference() {
    let f = m5_fields();
    let pts = m5_pts();
    let passed = civ_passed_settlements(&pts, &f.places, M5_GW, false);
    let keys: Vec<String> = passed
        .iter()
        .map(|&i| {
            jp_stop_key(
                &f.places[i].name,
                &f.places[i].kind,
                f.places[i].x,
                f.places[i].y,
            )
        })
        .collect();
    assert_eq!(
        keys,
        vec![
            "|hamlet|5.0,1.0",
            "Aldermoor|city|9.0,3.0",
            "Brackwater|town|12.0,6.0",
            "Carrowden|village|17.0,10.0",
            "Dunmarch|town|21.0,13.0"
        ]
    );
    // SP-3's sibling: the same places in the same order, each with the
    // first route point at which it was the nearest place in range.
    let at = civ_passed_settlements_at(&pts, &f.places, M5_GW, false);
    assert_eq!(at.iter().map(|&(s, _)| s).collect::<Vec<_>>(), passed);
    let r = jp_stop_radius_cells(M5_GW);
    for w in at.windows(2) {
        assert!(w[0].1 < w[1].1, "point indices ascend: {at:?}");
    }
    for &(s, pi) in &at {
        let (dx, dy) = (f.places[s].x - pts[pi].0, f.places[s].y - pts[pi].1);
        assert!(dx * dx + dy * dy < r * r, "place {s} is in range of point {pi}");
        // FIRST: no earlier point had this place as its nearest in range.
        let earlier = civ_passed_settlements_at(&pts[..pi], &f.places, M5_GW, false);
        assert!(earlier.iter().all(|&(e, _)| e != s), "place {s} first at {pi}");
    }
}

/// Protects: the input `_jpEnsurePlan`'s `jn.sea` guess actually comes from --
/// `_civCommitRoute`'s `_civPathWaterFrac(pts) >= 0.5`. Both branches of
/// the reference's own `wb ? wb[fi] !== 0 : field[fi] < sea` fallback, and
/// the threshold itself, which is a `>=` on an exactly-half route.
#[test]
fn commit_route_water_fraction_decides_the_sea_flag() {
    // Protects: the water fraction of a committed route decides the sea flag: it is
    //   exactly 0.5 on a half-water route, a lake counts as water, out-of-range and
    //   fractional coordinates clamp and round as the reference does, and the flag
    //   opens the plan on Sea Faring or Walking.
    // 4x1: two ocean cells then two land cells.
    let field = [0.10f32, 0.20, 0.80, 0.90];
    let wb = [1u8, 1, 0, 0];
    let all = [(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0)];

    assert_eq!(civ_path_water_frac(&all, &field, Some(&wb), 4, 1, 0.42), 0.5);
    assert_eq!(civ_path_water_frac(&all, &field, None, 4, 1, 0.42), 0.5);
    // A lake is water too -- any non-zero class, not just the ocean's.
    let lake = [2u8, 2, 0, 0];
    assert_eq!(civ_path_water_frac(&all, &field, Some(&lake), 4, 1, 0.42), 0.5);

    assert_eq!(civ_path_water_frac(&all[..2], &field, Some(&wb), 4, 1, 0.42), 1.0);
    assert_eq!(civ_path_water_frac(&all[2..], &field, Some(&wb), 4, 1, 0.42), 0.0);
    assert_eq!(civ_path_water_frac(&[], &field, Some(&wb), 4, 1, 0.42), 0.0);

    // Out-of-range and fractional coordinates clamp and round the way the
    // reference's own `Math.min(GW-1, Math.max(0, Math.round(...)))` does:
    // -5 -> cell 0 (ocean), 99 -> cell 3 (land), 1.5 -> 2 (land, JS rounds
    // a .5 up), 0.5 -> 1 (ocean).
    let odd = [(-5.0, 0.0), (99.0, 0.0), (1.5, 0.0), (0.5, 0.0)];
    assert_eq!(civ_path_water_frac(&odd, &field, Some(&wb), 4, 1, 0.42), 0.5);

    // And what the flag is for: the same route reads as a sea voyage.
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    assert_eq!(jp_ensure_plan(&world, &pts, true).transport, "Sea Faring");
    assert_eq!(jp_ensure_plan(&world, &pts, false).transport, "Walking");
}

/// Protects: Sea Faring maps to the water domain, River Transport to mixed (the
/// reference's disclosed scope cut: it prefers rivers rather than requiring
/// them), and land transports to no domain.
#[test]
fn m5_mode_for_route_maps_transport_onto_a_cost_domain() {
    assert_eq!(jp_mode_for_route("Sea Faring"), Some("water"));
    // "prefers rivers", not "requires them" -- the reference's own
    // disclosed scope cut.
    assert_eq!(jp_mode_for_route("River Transport"), Some("mixed"));
    assert_eq!(jp_mode_for_route("Walking"), None);
    assert_eq!(jp_mode_for_route("Baggage Train"), None);
}

/// Protects: the plan's vessel guess is corrected from the route's real stages, a
/// sea-drawn way opens on the sea defaults, and a route with no water stage has
/// no vessel to auto-pick.
#[test]
fn m5_ensure_plan_corrects_its_vessel_guess_from_the_routes_real_stages() {
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    let plan = jp_ensure_plan(&world, &pts, false);
    assert_eq!(plan.vessel, "Keelboat");
    assert_eq!(plan.transport, "Walking");
    // A journey drawn as an all-water way opens on the sea defaults, and
    // this route's own stages leave the corrected pick unchanged.
    let sea_plan = jp_ensure_plan(&world, &pts, true);
    assert_eq!(sea_plan.transport, "Sea Faring");
    assert_eq!(sea_plan.vessel, "Keelboat");
    // A route with no water stage has nothing to auto-pick.
    assert_eq!(jp_auto_pick_vessel(&[]), None);
}

/// Protects: `DECISIONS.md` §7j. Every pick must be a *measured* improvement over
/// the margin, must be applicable as a real per-stage override, and must
/// scale with the party rather than being a fixed table.
#[test]
fn auto_stage_picks_only_emit_measured_improvements_and_apply_as_overrides() {
    // Protects: DECISIONS 7j: every automatic per-stage pick is a measured
    //   improvement past the margin (or an unblock), is land-only, and reproduces
    //   its promised speed when applied as a real per-stage override; a lone walker
    //   gets no species or vehicle pick, and the owner's deep-sand scenario turns a
    //   blocked stage into a camel and travois pick.
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    let layovers = JpLayovers::new();
    let base = m5_plan();
    let j = jp_plan(&world, &pts, &base, &layovers, &|_, _| 1.0).expect("a planned journey");

    let picks = jp_auto_stage_picks(&j, &|_, _| 1.0);
    // This route is boreal taiga and mountain highland, where a mule with
    // carts already IS the right answer -- so an empty list here is the
    // correct result, not a broken one, and the loop below is a
    // conditional invariant check. The owner's own scenario is asserted
    // separately at the end, where non-emptiness is the point.
    for p in &picks {
        // Land only, never a water leg or a blocked one.
        assert_eq!(j.results[p.stage].cat, "land", "stage {} is not land", p.stage);
        assert!(j.results[p.stage].blocked().is_none());
        // Past the margin, and the "after" really is what it claims.
        if p.unblocks {
            assert_eq!(p.daily_km_before, 0.0, "an unblocking pick has no baseline: {p:?}");
        } else {
            assert!(p.gain > JP_STAGE_PICK_MARGIN, "{p:?} is inside the margin");
        }
        assert!(p.daily_km_after > p.daily_km_before, "{p:?}");
        assert!(p.transport.is_some() || p.species.is_some() || p.vehicle.is_some(), "an empty pick: {p:?}");
        assert!(!p.reason.is_empty());

        // Applying the pick as an override reproduces the promised number
        // through the ordinary per-stage cascade -- i.e. this is a real
        // override, not a private side channel.
        let mut with = base.clone();
        with.stage_overrides.insert(p.stage, p.to_override(&j.results[p.stage].eff));
        let eff = jp_effective_stage_plan(&with, with.stage_overrides.get(&p.stage));
        let st = j.stages[p.stage].to_stage(1.0);
        let got = jp_calc_land(&st, &eff).expect("the picked plan is not blocked");
        assert!(
            (got.daily_km - p.daily_km_after).abs() < 1e-9,
            "stage {}: override gives {} km/day, the pick promised {}",
            p.stage,
            got.daily_km,
            p.daily_km_after
        );
    }

    // Scaling, not a fixed table: the same route with a lone unladen
    // walker cannot produce a species or vehicle pick, because there is no
    // pack train to re-tack.
    let solo = JpPlan {
        party: JpParty { group_size: 1, cargo_kg: 5.0, ..JpParty::default() },
        transport: "Walking".to_string(),
        ..base.clone()
    };
    let js = jp_plan(&world, &pts, &solo, &layovers, &|_, _| 1.0).expect("a planned journey");
    for p in jp_auto_stage_picks(&js, &|_, _| 1.0) {
        assert!(p.species.is_none() && p.vehicle.is_none(), "a lone walker has no train to re-pack: {p:?}");
    }

    // And the whole thing is a no-op on a journey with no land stages.
    let empty = JpJourneyPlan { stages: Vec::new(), results: Vec::new(), ..j.clone() };
    assert!(jp_auto_stage_picks(&empty, &|_, _| 1.0).is_empty());

    // The owner's own scenario, and the reason v1.66 exists at all:
    // *"at the desert transitions they will exchange their mule and cart
    // for camels with travois"*. Same party, one stage of deep sand.
    let mut ds = j.stages[0].clone();
    ds.cat = "land".to_string();
    ds.biome = "Hot Desert".to_string();
    ds.terrain = "Deep Sand".to_string();
    ds.km = 200.0;
    let st = ds.to_stage(1.0);
    // With two carts in the train this stage does not come back slow --
    // it comes back BLOCKED ("Wheeled vehicles cannot traverse Deep
    // Sand"), which is exactly the case a picker that skipped blocked
    // stages would have been useless for.
    let calc = jp_calc_land(&st, &base);
    assert!(calc.is_err(), "the fixture must be the blocked case: {calc:?}");
    let res = JpLegResult { cat: "land".to_string(), km: ds.km, calc: calc.map(|c| JpLegCalc::Land(Box::new(c))), eff: base.clone() };
    let sand = JpJourneyPlan { stages: vec![ds], results: vec![res], ..j };
    let picks = jp_auto_stage_picks(&sand, &|_, _| 1.0);
    assert_eq!(picks.len(), 1, "deep sand must produce exactly one pick: {picks:?}");
    let p = &picks[0];
    assert_eq!(p.species, Some("camel"), "{p:?}");
    assert_eq!(p.vehicle, Some("travois"), "wheels are blocked on deep sand: {p:?}");
    assert!(p.unblocks, "the pick turns an impassable stage into a passable one: {p:?}");
    assert!(p.daily_km_after > 0.0, "{p:?}");

    // The mode axis stays shut here, which is the availability gate doing
    // its job: this party owns 8 mules and 2 horses for 12 people, so
    // "Mounted Rider" is not something it can actually do, however fast
    // `jp_best_land_transport_for_stage` measures it to be.
    assert_eq!(p.transport, None, "{p:?}");
    assert!(!jp_stage_mode_available("Mounted Rider", &base), "2 horses do not mount 12 people");
    assert!(jp_stage_mode_available("Baggage Train", &base));
    assert!(!jp_stage_mode_available("Walking", &base), "a train with 8 mules and 2 carts is not 'walking'");
    let unladen = JpPlan { party: JpParty { group_size: 3, cargo_kg: 20.0, ..JpParty::default() }, transport: "Walking".to_string(), ..base.clone() };
    assert!(jp_stage_mode_available("Walking", &unladen));
    assert!(!jp_stage_mode_available("Baggage Train", &unladen), "no animals, no train");
    let mounted = JpPlan {
        party: JpParty { group_size: 4, horse: 4, ..JpParty::default() },
        mount_animal: Some("horse".to_string()),
        ..base.clone()
    };
    assert!(jp_stage_mode_available("Mounted Rider", &mounted), "four riders, four horses");

    // And the sand pick applies as a real override too: the same
    // stage_overrides cascade the manual per-stage editor writes into.
    let mut with = base.clone();
    with.stage_overrides.insert(0, p.to_override(&sand.results[0].eff));
    let eff = jp_effective_stage_plan(&with, with.stage_overrides.get(&0));
    // The reference's own `packAnimals` is the SUM over all four species,
    // so the whole train re-tacks: 8 mules + 2 horses -> 10 camels, not
    // 8 camels and 2 stragglers.
    assert_eq!(eff.party.camel, 10);
    assert_eq!((eff.party.mule, eff.party.horse, eff.party.carts, eff.party.wagons), (0, 0, 0, 0));
    assert_eq!(eff.party.travois, 2, "the two carts become two travois");
    let got = jp_calc_land(&sand.stages[0].to_stage(1.0), &eff).expect("passable once the wheels are gone");
    assert!((got.daily_km - p.daily_km_after).abs() < 1e-9, "{} vs {}", got.daily_km, p.daily_km_after);
}

/// Protects: a stage override cascades over the plan field by field, overriding
/// only the species it names (camels) while mules and horses pass through, and
/// every field it does not name is inherited.
#[test]
fn m5_effective_stage_plan_is_a_plain_cascade_with_a_per_species_animal_merge() {
    let plan = m5_plan();
    assert_eq!(jp_effective_stage_plan(&plan, None), plan);
    let ov = JpStageOverride {
        transport: Some("Walking".to_string()),
        season: Some("Winter".to_string()),
        camel: Some(4),
        infra: Some("Ruined Region".to_string()),
        ..JpStageOverride::default()
    };
    let eff = jp_effective_stage_plan(&plan, Some(&ov));
    assert_eq!(eff.transport, "Walking");
    assert_eq!(eff.season, "Winter");
    assert_eq!(eff.infra.as_deref(), Some("Ruined Region"));
    // The override touched only the camels; the plan's mules and horses
    // cascade through untouched.
    assert_eq!(
        (eff.party.camel, eff.party.mule, eff.party.horse),
        (4, 8, 2)
    );
    // Everything not named is inherited, travel mode included.
    assert_eq!(eff.vessel, plan.vessel);
    assert_eq!(eff.party.cargo_kg, plan.party.cargo_kg);
}

/// Protects: SP-2 (`journey_progress`) against the same golden journey the test
/// below pins: the party's speed IS the planner's -- the timeline's
/// travel/calendar days, distance and supply totals are the plan's own
/// golden figures, not a re-derivation -- and the arrival is derived.
#[test]
fn sp2_progression_reads_the_planners_own_golden_journey() {
    // Protects: SP-2: the journey timeline's travel and calendar days, distance and
    //   supply totals are the planner's own golden figures (as literals, not the
    //   plan compared with itself), arrival is derived, and the party position moves
    //   from the start to the end through mid-journey.
    use crate::journey_progress::{JourneyTimeline, Phase};
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    let p = jp_plan(&world, &pts, &m5_plan(), &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    let t = JourneyTimeline::from_plan(&p).expect("not blocked");
    // The golden figures, as literals (not `p.days` against itself).
    // Days, calendar days, food, fodder and the arrival day were
    // re-baselined 2026-10-11 under Ruling CD (addendum item 5: the
    // fixture's generated Track now reads `None / Wild`, slowing legs 4
    // and 5): travel 41.317_750_030_325_15 -> 43.202_734_060_708_24,
    // calendar 51.317... -> 53.202..., food 1_027.333_964_414_119_2 ->
    // 1_059.567_191_333_67, fodder 1_120.619_844_726_639_5 ->
    // 1_218.639_014_306_559_8, arrival day 52 -> 54. km and water are
    // unchanged. Pinned after seeing the result; no reference value.
    near5(t.travel_days, 43.202_734_060_708_24, "travel days");
    near5(t.calendar_days, 53.202_734_060_708_24, "travel + 10 rest days");
    near5(t.legs.iter().map(|l| l.days).sum::<f64>(), 43.202_734_060_708_24, "leg days sum to the plan's");
    near5(t.legs.iter().map(|l| l.km).sum::<f64>(), 760.847_480_700_888_6, "km");
    near5(t.food_kg(), 1_059.567_191_333_67, "foodKg");
    near5(t.water_l(), 1_098.037_397_586_816_3, "waterL");
    near5(t.fodder_kg(), 1_218.639_014_306_559_8, "fodderKg");
    assert_eq!(t.arrival_offset_days(), 54, "ceil(53.20): under way at the start of day 53, arrived at day 54");

    let start = t.at(&pts, 0.0);
    assert_eq!((start.phase, start.point, start.km_done), (Phase::EnRoute, pts[0], 0.0));
    assert_eq!(t.at(&pts, 53.0).phase, Phase::EnRoute);
    let end = t.at(&pts, 54.0);
    assert_eq!((end.phase, end.point), (Phase::Arrived, *pts.last().unwrap()));
    near5(end.km_done, 760.847_480_700_888_6, "all the way");
    near5(end.food_kg_used, 1_059.567_191_333_67, "all of it eaten");
    // Mid-journey: somewhere strictly between, and supply part-used.
    let mid = t.at(&pts, 25.0);
    assert!(mid.km_done > 0.0 && mid.km_done < 760.0, "{}", mid.km_done);
    assert!(mid.food_kg_used > 0.0 && mid.food_kg_used < 1_059.0);
    assert_ne!(mid.point, pts[0]);
}

/// Protects: the whole-journey roll-up (distance, days, supplies, climb, weather
/// share, transshipments, rest days, resupply reach, daily timeline with camps,
/// and the stops list) and each leg's days and speed match the reference's
/// golden figures.
#[test]
fn m5_plan_rolls_up_the_whole_journey_exactly_as_the_reference_does() {
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    let layovers = JpLayovers::new();
    let p = jp_plan(&world, &pts, &m5_plan(), &layovers, &|_, _| 1.0)
        .expect("a drawn route with derivable stages");

    // Re-baselined 2026-10-11 under Ruling CD (addendum item 5: the
    // fixture's generated Track, under legs 4 and 5, now reads `Dirt Track
    // / None / Wild`), pinned after seeing the result -- every moved value
    // carries its reference figure in a `was` note; every other value
    // here is still the reference's.
    near5(p.km, 760.847_480_700_888_6, "km");
    near5(p.days, 43.202_734_060_708_24, "days"); // was 41.317_750_030_325_15
    near5(p.avg_km_day, 17.611_095_622_599_95, "avgKmDay"); // was 18.414_542_905_711_585
    assert_eq!(p.blocked_idx, None);
    near5(p.food_kg, 1_059.567_191_333_67, "foodKg"); // was 1_027.333_964_414_119_2
    near5(p.water_l, 1_098.037_397_586_816_3, "waterL");
    near5(p.fodder_kg, 1_218.639_014_306_559_8, "fodderKg"); // was 1_120.619_844_726_639_5
    assert_eq!(p.riv_x, 1);
    near5(p.pass_km, 0.0, "passKm");
    near5(p.desert_km, 0.0, "desertKm");
    near5(p.bad_wx_pct, 12.956_521_739_130_435, "badWxPct");
    near5(p.ascent, 3_595.402_438_065_101_7, "ascent");
    near5(p.descent, 0.0, "descent");
    near5(p.hi_m, 3_595.402_438_065_101_7, "hiM");
    near5(p.lo_m, 0.0, "loM");
    assert_eq!(p.transshipments, 1);
    near5(
        p.transfer_overhead,
        0.050_000_000_000_000_044,
        "transferOverhead",
    );
    near5(p.handling_days, 0.5, "handlingDays");
    assert_eq!(p.layover_days, 0);
    near5(p.travel_days, 43.202_734_060_708_24, "travelDays"); // was 41.317_750_030_325_15
    assert_eq!(p.rest_days, 10);
    near5(
        p.total_days.expect("not blocked"),
        53.202_734_060_708_24, // was 51.317_750_030_325_15
        "totalDays",
    );
    assert_eq!(p.seasons_crossed, vec!["Summer".to_string()]);
    assert!(!p.season_drift, "a 43-day trip does not cross a season");
    assert!(!p.has_desert);
    assert!(p.has_water && p.has_land);
    // Was Some(6): the slower track leg 5 now carries more food, so its
    // load ratio (0.4586) passes leg 6's (0.4505).
    assert_eq!(p.worst_land, Some(5));
    assert_eq!(
        p.profile[..4]
            .iter()
            .copied()
            .map(|v| v == 0.0)
            .filter(|&b| b)
            .count(),
        4,
        "the route opens below sea level"
    );

    // Per-leg days and speeds, leg by leg.
    let legs: [(&str, f64, f64); 7] = [
        ("sea", 6.736_788_295_834_295_5, 24.551_999_999_999_996),
        ("sea", 13.000_819_518_276_71, 12.722_399_999_999_999),
        ("river", 2.223_140_137_625_317_7, 44.64),
        ("land", 2.070_352_678_113_541, 15.978_111_167_999_996),
        // Legs 4 and 5 ride the fixture's Track; re-baselined 2026-10-11
        // under Ruling CD, were (4.484_874_955_088_157_5,
        // 22.127_924_800_000_002) and (6.180_626_835_526_246, 21.409_042_24).
        ("land", 5.277_493_525_848_702, 18.804_566_080_000_004),
        ("land", 7.272_992_295_148_787_5, 18.193_515_904),
        ("land", 6.621_147_609_860_885, 9.992_323_747_2),
    ];
    assert_eq!(p.results.len(), legs.len());
    for (i, (cat, days, daily)) in legs.iter().enumerate() {
        assert_eq!(p.results[i].cat, *cat, "leg {i} cat");
        assert!(p.results[i].calc.is_ok(), "leg {i} should not be blocked");
        near5(p.results[i].days(), *days, &format!("leg {i} days"));
        near5(p.results[i].daily_km(), *daily, &format!("leg {i} dailyKm"));
        assert_eq!(p.results[i].eff.season, "Summer", "leg {i} season");
    }

    // v1.51: the resupply requirement finally meets the map.
    let rr = p
        .resupply_reach
        .as_ref()
        .expect("a land stage states a requirement");
    near5(rr.required_km, 69.946_266_230_4, "requiredKm");
    near5(rr.max_gap_km, 198.481_951_487_188_27, "maxGapKm");
    near5(rr.gap_at_km, 363.883_577_726_511_9, "gapAtKm");
    near5(rr.shortfall, 2.837_634_689_940_378_6, "shortfall");
    assert!(
        rr.unmet,
        "the route cannot in fact meet what the stages demand"
    );
    assert_eq!(rr.stops, 5);

    // The daily timeline, and the camp it places at each day boundary.
    // Lengths re-baselined 2026-10-11 under Ruling CD: were 41 (one entry
    // per travel day, 41.3 -> 43.2).
    assert_eq!(p.timeline.len(), 43);
    assert_eq!(p.day_fracs.len(), 43);
    near5(
        p.timeline[0].km,
        24.551_999_999_999_996,
        "timeline day 1 km",
    );
    assert_eq!(
        p.timeline[0].camp.as_deref(),
        Some("settlement"),
        "an unnamed place still camps"
    );
    assert_eq!(
        (p.timeline[6].day, p.timeline[6].camp.as_deref()),
        (7, Some("Aldermoor"))
    );
    near5(
        p.timeline[6].km,
        168.750_310_824_401_37,
        "timeline day 7 km",
    );
    // The last day, re-baselined 2026-10-11 under Ruling CD: was
    // timeline[40] = day 41 at Dunmarch, 757.672_419_527_196_6 km, and
    // dayFracs[40] = 0.995_826_941_332_884_3.
    assert_eq!(
        (p.timeline[42].day, p.timeline[42].camp.as_deref()),
        (43, Some("Dunmarch"))
    );
    near5(
        p.timeline[42].km,
        758.821_696_331_707_2,
        "timeline day 43 km",
    );
    near5(p.day_fracs[0], 0.032_269_279_484_743_55, "dayFracs[0]");
    near5(p.day_fracs[42], 0.997_337_463_262_262_2, "dayFracs[42]");

    // The stops list is computed once and keyed by content.
    assert_eq!(p.stops.len(), 5);
    assert_eq!(p.stops[1].key, "Aldermoor|city|9.0,3.0");
    assert!(p.stops.iter().all(|s| s.layover_days == 0));
}

/// Protects: layovers are calendar time laid on top of travel days: only stops
/// the route actually threads count, and travel days are untouched.
#[test]
fn m5_plan_layovers_are_calendar_time_laid_on_top_of_travel_days() {
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    let mut layovers = JpLayovers::new();
    layovers.insert("Aldermoor|city|9.0,3.0".to_string(), 5);
    layovers.insert("Nowhere|town|0.0,0.0".to_string(), 99);
    let p = jp_plan(&world, &pts, &m5_plan(), &layovers, &|_, _| 1.0).expect("plan");
    assert_eq!(
        p.layover_days, 5,
        "only stops the route actually threads through count"
    );
    // Travel days are untouched -- that separation is the whole point.
    // Re-baselined 2026-10-11 under Ruling CD (the fixture's Track row):
    // was 41.317_750_030_325_15.
    near5(p.travel_days, 43.202_734_060_708_24, "travelDays");
    near5(
        p.total_days.expect("not blocked"),
        43.202_734_060_708_24 + 5.0 + 10.0,
        "totalDays",
    );
}

/// Protects: a per-stage route condition and infrastructure override reach the
/// plan and speed that stage up, while the other stages are unchanged.
#[test]
fn m5_plan_honours_per_stage_route_condition_and_infra_overrides() {
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    let mut plan = m5_plan();
    plan.stage_overrides.insert(
        5,
        JpStageOverride {
            route_cond: Some("Maintained".to_string()),
            infra: Some("Operational Waystations".to_string()),
            ..JpStageOverride::default()
        },
    );
    let p = jp_plan(&world, &pts, &plan, &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert_eq!(p.stages[5].route_cond, "Maintained");
    assert_eq!(p.stages[5].infra, "Operational Waystations");
    // Both are real speed multipliers, so the overridden stage is faster
    // than the same stage without them.
    let base =
        jp_plan(&world, &pts, &m5_plan(), &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert!(
        p.results[5].daily_km() > base.results[5].daily_km(),
        "a maintained road with waystations is faster"
    );
    // Untouched stages are unchanged.
    assert_eq!(p.stages[4].route_cond, base.stages[4].route_cond);
}

/// Protects: a one-point route has nothing to plan: `jp_plan` returns `None` and
/// `jp_derive_stages` returns no stages.
#[test]
fn m5_plan_rejects_a_route_with_nothing_to_plan() {
    let f = m5_fields();
    let world = m5_world(&f);
    assert!(
        jp_plan(
            &world,
            &[(2.0, 2.0)],
            &m5_plan(),
            &JpLayovers::new(),
            &|_, _| 1.0
        )
        .is_none()
    );
    assert!(jp_derive_stages(&world, &[(2.0, 2.0)], &m5_plan()).is_empty());
}

/// Protects: a route-condition override illegal for a stage's category (a land
/// condition on a sea stage) falls back to the derived condition, which is
/// still reported, while a legal one is honoured.
#[test]
fn m5_plan_route_condition_override_is_rejected_where_it_is_illegal_for_the_category() {
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();
    // "Maintained" is a LAND condition; a sea stage must not silently take
    // it, and falls back to its own derived condition instead.
    let plan = JpPlan {
        route_cond: Some("Maintained".to_string()),
        ..m5_plan()
    };
    let stages = jp_derive_stages(&world, &pts, &plan);
    assert_eq!(stages[0].cat, "sea");
    assert_eq!(
        stages[0].route_cond, "Neutral",
        "an illegal override falls back to the derived condition"
    );
    assert_eq!(
        stages[3].route_cond, "Maintained",
        "a land stage does take it"
    );
    // A legal water condition is honoured.
    let plan = JpPlan {
        route_cond: Some("Headwind".to_string()),
        ..m5_plan()
    };
    let stages = jp_derive_stages(&world, &pts, &plan);
    assert_eq!(stages[0].route_cond, "Headwind");
    assert_eq!(
        stages[0].derived_cond.as_deref(),
        Some("Neutral"),
        "the derived value is still reported"
    );
    assert!(
        jp_route_cond_valid("land", "Maintained") && !jp_route_cond_valid("sea", "Maintained")
    );
}

/// Protects: the way walker fills the cells between sparse sample points, and a
/// seam break or an X-seam jump emits the endpoints alone rather than a line
/// across the map.
#[test]
fn m5_walk_way_cells_rasterises_between_the_sparse_sample_points() {
    let mut hits: Vec<(f64, f64)> = Vec::new();
    civ_walk_way_cells(&[(0.0, 0.0), (4.0, 0.0)], &[], 24, &mut |x, y| {
        hits.push((x, y))
    });
    assert_eq!(
        hits,
        vec![(0.0, 0.0), (1.0, 0.0), (2.0, 0.0), (3.0, 0.0), (4.0, 0.0)]
    );
    // A seam break emits the endpoint alone rather than a line across the map.
    let mut hits: Vec<(f64, f64)> = Vec::new();
    civ_walk_way_cells(&[(0.0, 0.0), (10.0, 0.0)], &[1], 24, &mut |x, y| {
        hits.push((x, y))
    });
    assert_eq!(hits, vec![(0.0, 0.0), (10.0, 0.0)]);
    // ...and so does an X-seam jump, break list or not.
    let mut hits: Vec<(f64, f64)> = Vec::new();
    civ_walk_way_cells(&[(1.0, 0.0), (23.0, 0.0)], &[], 24, &mut |x, y| {
        hits.push((x, y))
    });
    assert_eq!(hits, vec![(1.0, 0.0), (23.0, 0.0)]);
}

// ========================================================================
// Journey Planner milestone 6 (verdict/reporting) + milestone 2's
// remainder (`jp_auto_pick_transport`, `jp_best_package_for_stage`).
//
// Golden-verified against the frozen reference through the same harness
// milestone 5 used, with its block-comment balance assertion on every
// slice boundary. Only one slice moved: the `riverCoarseEase` slice was
// widened by one line to 2640-2675 to take `TERRAIN_DETAIL_MAX_K` with it,
// which that function reads -- a dependency error rather than a comment
// one, and invisible until instrumented, because `_jpDeriveStages` catches
// its own exceptions and returns an empty stage list.
//
// The world, route and party are milestone 5's own fixture, unchanged
// (km 760.847480700888..., 7 stages; 41 days in the reference, 43.2 since
// Track's own row, Ruling CD addendum item 5, re-baselined 2026-10-11 --
// the worst land stage moved from leg 6 to leg 5 with it). The m5 route cannot reach every verdict band on its own -- its
// resupply requirement is genuinely unmet, which alone forces `severe` --
// so each band probe edits exactly the signals `_jpVerdict` reads on a real
// plan, and the harness made the identical edits to the identical fields.
// ========================================================================

/// The land calculation of one result, for the probes that edit a signal
/// `jp_verdict` reads off a stage rather than off the roll-up.
fn m6_land_mut(p: &mut JpJourneyPlan, i: usize) -> &mut JpLandCalc {
    match &mut p.results[i].calc {
        Ok(JpLegCalc::Land(l)) => l,
        _ => panic!("result {i} is not a computed land stage"),
    }
}

/// The planned milestone-5 journey (the golden world, route and party), the baseline that the milestone-6 verdict probes copy and edit.
fn m6_plan(f: &M5Fields) -> JpJourneyPlan {
    jp_plan(
        &m5_world(f),
        &m5_pts(),
        &m5_plan(),
        &JpLayovers::new(),
        &|_, _| 1.0,
    )
    .expect("plan")
}

/// The one edit every non-severe probe needs. Since Ruling BS
/// (2026-09-28) the m5 route's unmet reach surfaces as two pending
/// resupply suggestions rather than through `rr.unmet`, so "fixed" also
/// means they are accepted -- the same state a user reaches by accepting
/// both.
fn m6_fix_rr(p: &mut JpJourneyPlan) {
    let rr = p
        .resupply_reach
        .as_mut()
        .expect("the route states a requirement");
    rr.unmet = false;
    rr.shortfall = 0.1;
    for s in &mut p.resupply_suggestions {
        s.accepted = true;
    }
}

/// Makes a plan a short trip (5 travel days, 6 total) so the long-trip and duration signals do not fire, leaving a probe's own edit the only thing that can move the verdict.
fn m6_short(p: &mut JpJourneyPlan) {
    p.days = 5.0;
    p.total_days = Some(6.0);
}

/// Protects: ruling CD item 2 on the milestone-5 world: the same fixture planned
/// with slope measured (the along-track grade over its own height field),
/// against the golden plan without it.
#[test]
fn m5_slope_moves_only_the_land_legs() {
    // Protects: slope reaches planned time on the real m5 world through the
    //   live path (`JpWorld::measure_slope` -> `JpSlope` -> the `slope` term):
    //   every land stage carries a grade and its way flag, every land leg
    //   (the Hills leg included: slope stacks on that row, Ruling CG item
    //   4 addendum) is slower than the slope-free (reference) plan, and the
    //   sea and river legs do not move by a bit. Grades and the total are
    //   pinned literals measured once on this fixture (2026-10-11, after
    //   seeing the result). Every land stage here only climbs (`fall` 0),
    //   so Ruling CG's asymmetry moves none of them.
    let f = m5_fields();
    let pts = m5_pts();
    let with = JpWorld { measure_slope: true, drawn_rivers: None, carve_mask: None, dominant_stage_biome: false, ..m5_world(&f) };
    let q = jp_plan(&with, &pts, &m5_plan(), &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    let base = jp_plan(&m5_world(&f), &pts, &m5_plan(), &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert_eq!(q.stages.len(), 7, "premise: the golden seven stages");
    // RE-BASELINED 2026-10-12: the grade is now the route's along-track
    // grade, not the router's gradient magnitude (`JpSlope`'s doc;
    // OUTSTANDING_WORK.md "Slope in planned speed"). Measured once after
    // seeing the result. Old -> new: stage 3 0.011227001660856707 ->
    // 0.015632899739010577; stage 4 0.01122700320235614 ->
    // 0.011555979304650405; stage 5 0.0096016864709813 ->
    // 0.009516006183715278; stage 6 0.006068963429023479 ->
    // 0.0030576934323486744. Way flags unchanged.
    let expect: [Option<(f64, bool)>; 7] = [
        None,
        None,
        None,
        Some((0.015_632_899_739_010_577, false)),
        Some((0.011_555_979_304_650_405, true)),
        Some((0.009_516_006_183_715_278, true)),
        Some((0.003_057_693_432_348_674_4, false)),
    ];
    for (i, e) in expect.iter().enumerate() {
        let got = q.stages[i].slope.map(|s| (s.grade(), s.on_way));
        match (got, e) {
            (None, None) => {
                assert_eq!(q.results[i].days().to_bits(), base.results[i].days().to_bits(), "water leg {i} must not move");
            }
            (Some((g, w)), Some((eg, ew))) => {
                assert!((g - eg).abs() < 1e-12, "stage {i} grade {g}");
                assert_eq!(w, *ew, "stage {i} on_way");
                assert!(q.results[i].days() > base.results[i].days(), "land leg {i} must be slower");
            }
            _ => panic!("stage {i}: slope {got:?}, expected {e:?}"),
        }
    }
    // The golden plan is 43.202_734_060_708_24 days without slope.
    // RE-BASELINED 2026-10-12 (along-track grade): was 43.656_742_899_635_39.
    // Unchanged by Ruling CG item 4: every land stage here only climbs,
    // and a pure climb is the pre-asymmetry factor to the bit.
    near5(q.days, 43.621_144_583_987_19, "days with slope");
}

/// Protects: the verdict on the real golden plan is Severe with the reference's
/// text, and (since Ruling BS) the first reason names the suggested resupply
/// stops still pending rather than the old unmet-reach figure.
#[test]
fn m6_verdict_reads_the_real_plan_as_the_reference_does() {
    let f = m5_fields();
    let v = jp_verdict(&m6_plan(&f));
    assert_eq!((v.level, v.label), ("severe", "Severe"));
    assert_eq!(
        v.text,
        "This journey is not viable as configured — at least one hard constraint is unmet. Fix the items below before trusting any figure above."
    );
    // RE-BASELINED 2026-09-28, Ruling BS: the first reason was "the
    // longest stretch with no settlement is 198 km, but the party can
    // only carry 70 km of supplies (2.8× short)". The walk now says where
    // to restock instead; still severe until the user accepts the stops.
    assert_eq!(
        v.reasons,
        vec![
            // Re-baselined 2026-10-11 under Ruling CD (the fixture's Track
            // row slows the walk, so the carried supplies run out sooner):
            // was "(km 629)".
            "the carried supplies run out before the next settlement — 2 suggested resupply stop(s) not yet accepted, the first at Carrowden (km 595)".to_string(),
            "a multi-week duration, where small failures compound".to_string(),
        ]
    );
}

/// Protects: every verdict band is reached by the signals `jp_verdict` reads:
/// favourable with none; moderate on one weight-1 signal (duration, river
/// crossings, weather, or supplies that only just reach); strained on one or
/// two weight-2 factors, with reasons in check order; and severe on any
/// weight-3 signal, including the two named v1.51 causes.
#[test]
fn m6_verdict_reaches_every_band_on_the_signals_that_drive_it() {
    let f = m5_fields();
    let base = m6_plan(&f);
    let probe = |edit: &dyn Fn(&mut JpJourneyPlan)| {
        let mut p = base.clone();
        edit(&mut p);
        jp_verdict(&p)
    };

    // Favourable: nothing pressing at all.
    let v = probe(&|p| {
        m6_fix_rr(p);
        m6_short(p);
    });
    assert_eq!((v.level, v.label), ("favourable", "Favourable"));
    assert_eq!(
        v.text,
        "Well within the party’s means: light load, forgiving ground, and a season that co-operates."
    );
    assert!(v.reasons.is_empty());

    // Moderate: one weight-1 signal, four different ways.
    let v = probe(&m6_fix_rr);
    assert_eq!(v.level, "moderate");
    assert_eq!(
        v.text,
        "An ordinary journey of its kind — nothing here is unusual for the route and season."
    );
    assert_eq!(
        v.reasons,
        vec!["a multi-week duration, where small failures compound".to_string()]
    );

    let v = probe(&|p| {
        m6_fix_rr(p);
        m6_short(p);
        p.riv_x = 7;
    });
    assert_eq!(
        (v.level, v.reasons.as_slice()),
        ("moderate", ["7 river crossings".to_string()].as_slice())
    );

    let v = probe(&|p| {
        m6_fix_rr(p);
        m6_short(p);
        p.bad_wx_pct = 30.0;
    });
    assert_eq!(
        (v.level, v.reasons.as_slice()),
        ("moderate", ["30% storm/snow odds".to_string()].as_slice())
    );

    // v1.51's "just reach" band: met, but only barely.
    let v = probe(&|p| {
        m6_fix_rr(p);
        let rr = p.resupply_reach.as_mut().unwrap();
        rr.shortfall = 0.8;
        m6_short(p);
    });
    assert_eq!(
        (v.level, v.reasons.as_slice()),
        (
            "moderate",
            [
                "supplies just reach between settlements (198 km gap vs 70 km carried)"
                    .to_string()
            ]
            .as_slice()
        )
    );

    // Strained, one weight-2 factor -- five different ways.
    let one_factor =
        "Workable, but one factor is pressing hard enough to shape the trip. Plan around it.";
    for (edit, reason) in [
        (
            &(|p: &mut JpJourneyPlan| p.bad_wx_pct = 45.0) as &dyn Fn(&mut JpJourneyPlan),
            "45% storm/snow odds for the season chosen",
        ),
        (
            // The worst land stage: leg 5 since the Track row
            // (re-baselined 2026-10-11 under Ruling CD; was leg 6).
            &|p: &mut JpJourneyPlan| m6_land_mut(p, 5).load_ratio = 0.9,
            "heavily loaded (90% of capacity on the worst stage)",
        ),
        (
            &|p: &mut JpJourneyPlan| {
                let l = m6_land_mut(p, 3);
                l.col_mod = 0.6;
                l.col_km = 3.5;
            },
            "the column is 3.5 km long — it loses 40% of each day to its own passage",
        ),
        (
            &|p: &mut JpJourneyPlan| p.pass_km = p.km * 0.5,
            "50% of the route is mountain",
        ),
        (
            &|p: &mut JpJourneyPlan| p.desert_km = p.km * 0.5,
            "50% of the route crosses desert",
        ),
    ] {
        let v = probe(&|p| {
            m6_fix_rr(p);
            m6_short(p);
            edit(p);
        });
        assert_eq!((v.level, v.label), ("strained", "Strained"), "{reason}");
        assert_eq!(v.text, one_factor, "{reason}");
        assert_eq!(v.reasons, vec![reason.to_string()]);
    }

    // Two weight-2 factors take the harsher of the two Strained texts, and
    // the reasons keep the order the checks run in (desert before weather).
    let v = probe(&|p| {
        m6_fix_rr(p);
        m6_short(p);
        p.bad_wx_pct = 45.0;
        p.desert_km = p.km * 0.5;
    });
    assert_eq!(v.level, "strained");
    assert_eq!(
        v.text,
        "Workable but with little margin: several stressors stack on this route. Expect the optimistic end of the estimate to slip."
    );
    assert_eq!(
        v.reasons,
        vec![
            "50% of the route crosses desert".to_string(),
            "45% storm/snow odds for the season chosen".to_string()
        ]
    );

    // A season-scale duration is a weight-2 signal on its own.
    let v = probe(&|p| {
        m6_fix_rr(p);
        p.days = 70.0;
        p.total_days = Some(80.0);
    });
    assert_eq!(
        (v.level, v.reasons.as_slice()),
        (
            "strained",
            ["a season-scale duration, where attrition dominates".to_string()].as_slice()
        )
    );

    // Severe: any weight-3 signal at all.
    let severe_text = "This journey is not viable as configured — at least one hard constraint is unmet. Fix the items below before trusting any figure above.";
    for (edit, reason) in [
        (
            &(|p: &mut JpJourneyPlan| m6_land_mut(p, 5).load_ratio = 1.2)
                as &dyn Fn(&mut JpJourneyPlan),
            "overloaded — the worst land stage carries 120% of capacity",
        ),
        (
            // The worst land stage again (was leg 6; re-baselined
            // 2026-10-11 under Ruling CD).
            &|p: &mut JpJourneyPlan| m6_land_mut(p, 5).cap.draft_shortfall = 2,
            "2 draft animal(s) short for the vehicles taken",
        ),
    ] {
        let v = probe(&|p| {
            m6_fix_rr(p);
            m6_short(p);
            edit(p);
        });
        assert_eq!(
            (v.level, v.label, v.text.as_str()),
            ("severe", "Severe", severe_text)
        );
        assert_eq!(v.reasons, vec![reason.to_string()]);
    }

    // v1.51's two named causes: an overloaded pack and a waterless stretch
    // are different problems, and only one is fixed by rerouting.
    let v = probe(&|p| {
        m6_fix_rr(p);
        m6_short(p);
        let l = m6_land_mut(p, 3);
        let r = l.resupply.as_mut().expect("a land stage assesses resupply");
        r.feasible = false;
        r.cause = Some("water");
        let l = m6_land_mut(p, 4);
        let r = l.resupply.as_mut().unwrap();
        r.feasible = false;
        r.cause = Some("capacity");
    });
    assert_eq!(v.level, "severe");
    assert_eq!(
        v.reasons,
        vec![
            "1 stage(s) cross more waterless ground than any party could carry water for"
                .to_string(),
            "1 stage(s) need more supplies than the party can physically carry".to_string(),
        ]
    );
}

/// Protects: a journey blocked by a stage's own load reads Impassable with that
/// stage's reason (Ruling BS wording: the cargo alone fills the party), carries
/// no reasons list, and has no confidence band.
#[test]
fn m6_verdict_on_a_blocked_journey_quotes_the_stage_that_blocked_it() {
    let f = m5_fields();
    let world = m5_world(&f);
    // A donkey train carrying all its own fodder cannot lift the load.
    let plan = JpPlan {
        party: JpParty {
            donkey: 5,
            mule: 0,
            horse: 0,
            carts: 0,
            ..m5_plan().party
        },
        grazing: "None — carry all fodder".to_string(),
        ..m5_plan()
    };
    let p = jp_plan(&world, &m5_pts(), &plan, &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert!(p.blocked_idx.is_some());
    let v = jp_verdict(&p);
    assert_eq!((v.level, v.label), ("blocked", "Impassable"));
    // Re-baselined 2026-10-11 under Ruling CD (the fixture's Track row:
    // the slower stage carries more fodder): 156% -> 157%.
    // RE-WORDED 2026-09-28, Ruling BS: still blocked, at the same 156%,
    // but for the reason that survives the ruling -- 900 kg of cargo
    // against 740 kg of capacity, which no resupply stop lightens. Was:
    // "Overloaded 156% of capacity (1.2 t carried vs 740 kg rated) — ...
    // or split the load across a resupply stop."
    assert_eq!(
        v.text,
        "The cargo already fills this party (900 kg vs 740 kg rated), so even the shortest stretch of supplies pushes the load to 157% of capacity — no party departs in this state, and no resupply stop lightens cargo. Reduce cargo or add pack animals."
    );
    assert!(v.reasons.is_empty());
    // A blocked journey has no honest band on its day count.
    assert_eq!(jp_confidence(&p), None);
}

// ========================================================================
// Ruling BS (owner, 2026-09-28): foraging first, suggested resupply stops,
// and the all-or-nothing carry block retired. No reference ancestor, so
// these are behavioural tests, not goldens.
// ========================================================================

/// Two walkers with 30 kg of cargo on the m4 stage: 60 kg of porter
/// capacity, so a long supply interval cannot fit.
fn bs_walkers(supply_days: i64, foraging: &str) -> JpPlan {
    JpPlan {
        party: JpParty { group_size: 2, cargo_kg: 30.0, ..JpParty::default() },
        transport: "Walking".to_string(),
        supply_days,
        foraging: foraging.to_string(),
        ..jp_m4_plan()
    }
}

/// Protects: "carry only the gap" -- what the land provides comes off
/// the carried load (it did before the ruling too; this pins it).
#[test]
fn bs_foraging_is_subtracted_before_the_load_is_judged() {
    let none = jp_calc_land(&jp_m4_stage(), &bs_walkers(10, "None")).expect("computes");
    let active = jp_calc_land(&jp_m4_stage(), &bs_walkers(10, "Active")).expect("computes");
    assert!(
        active.load_ratio < none.load_ratio,
        "foraging must lighten the carried load: {} vs {}",
        active.load_ratio,
        none.load_ratio
    );
}

/// Protects: the retired hard block. 40 days of food for two walkers is
/// ~1.7x their capacity -- refused outright before the ruling
/// ("Overloaded ...% of capacity"). Now the party carries what fits and
/// restocks sooner, at exactly its rated capacity.
#[test]
fn bs_a_supply_interval_that_does_not_fit_is_shortened_not_refused() {
    // A stage long enough (1 500 km, ~70 walking days) that its own food
    // for the interval would not fit either.
    let long = JpStage { km: 1500.0, ..jp_m4_stage() };
    let c = jp_calc_land(&long, &bs_walkers(40, "None")).expect("no longer blocked");
    assert!(c.carry_capped);
    let carried = c.carry_days.expect("carries food");
    assert!(carried > 1.0 && carried < 40.0, "carried {carried} d");
    assert!((c.load_ratio - 1.0).abs() < 1e-9, "load {}", c.load_ratio);
    let r = c.resupply.expect("has capacity");
    assert!(r.feasible);
    assert_eq!(r.limited_by.as_deref(), Some("capacity"));
    assert!(r.verdict.ends_with("Binding: capacity — the party carries only what it can lift and restocks on the way."));

    // Protects: the cap only engages when the interval does not fit. A
    // day less than what fits is carried as asked, under capacity.
    let under = carried.floor() - 1.0;
    let fits = jp_calc_land(&long, &bs_walkers(under as i64, "None")).expect("computes");
    assert!(!fits.carry_capped);
    assert_eq!(fits.carry_days, Some(under));
    assert!(fits.load_ratio < 1.0);
    assert_ne!(fits.resupply.expect("has capacity").limited_by.as_deref(), Some("capacity"));
}

/// Protects: the suggestions (settlements, in route order, with their
/// time and cost), acceptance, and that an accepted stop changes only
/// calendar time -- never a stage's own speed or supplies.
#[test]
fn bs_the_route_walk_suggests_settlement_stops_and_accepting_them_adds_only_their_time() {
    let f = m5_fields();
    let world = m5_world(&f);
    let a = jp_plan(&world, &m5_pts(), &m5_plan(), &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert_eq!(a.resupply_suggestions.len(), 2);
    assert!(a.supply_block.is_none());
    assert!(a.resupply_suggestions.iter().all(|s| s.kind == "settlement" && !s.accepted));
    assert!(a.resupply_suggestions[0].at_km < a.resupply_suggestions[1].at_km);
    assert_eq!(a.resupply_suggestions[0].name, "Carrowden");
    // 12 people x 1.0 + 10 animals x 0.35 + 2 carts x 0.8 day-wages, for
    // one day: `jp_journey_cost`'s own per-day rates, added by hand.
    assert!((a.resupply_suggestions[0].cost - 17.1).abs() < 1e-9);
    assert_eq!(a.resupply_stop_days, 0.0);

    let accepted: Vec<JpAcceptedStop> = a
        .resupply_suggestions
        .iter()
        .map(|s| JpAcceptedStop { key: s.key.clone(), kind: s.kind.to_string(), name: s.name.clone(), x: s.x, y: s.y })
        .collect();
    let plan_b = JpPlan { accepted_resupply: accepted, ..m5_plan() };
    let b = jp_plan(&world, &m5_pts(), &plan_b, &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert_eq!(b.resupply_suggestions.len(), 2, "accepted stops stay listed");
    assert!(b.resupply_suggestions.iter().all(|s| s.accepted));
    assert_eq!(
        b.resupply_suggestions.iter().map(|s| &s.key).collect::<Vec<_>>(),
        a.resupply_suggestions.iter().map(|s| &s.key).collect::<Vec<_>>()
    );
    assert_eq!(b.results.iter().map(|r| &r.calc).collect::<Vec<_>>(), a.results.iter().map(|r| &r.calc).collect::<Vec<_>>());
    assert_eq!((b.days, b.food_kg, b.water_l, b.fodder_kg), (a.days, a.food_kg, a.water_l, a.fodder_kg));
    assert_eq!(b.resupply_stop_days, 2.0);
    assert!((b.total_days.unwrap() - a.total_days.unwrap() - 2.0).abs() < 1e-9);
    let (ca, cb) = (jp_plan_cost(&a, &m5_plan()).unwrap(), jp_plan_cost(&b, &plan_b).unwrap());
    assert!((cb.wages - ca.wages - 24.0).abs() < 1e-9, "two days of 12 wages");

    // The verdict: pending stops are a hard constraint; accepted, gone.
    let pending = "suggested resupply stop(s) not yet accepted";
    assert!(jp_verdict(&a).reasons.iter().any(|r| r.contains(pending)));
    assert!(!jp_verdict(&b).reasons.iter().any(|r| r.contains(pending)));
}

/// Protects: the one surviving block. Same route and party as above,
/// but a world with no settlements at all: the first stretch past the
/// carried range has nowhere to restock.
#[test]
fn bs_a_journey_blocks_only_on_a_stretch_with_no_resupply_point_and_names_it() {
    let f = m5_fields();
    let world = JpWorld { places: &[], ..m5_world(&f) };
    let p = jp_plan(&world, &m5_pts(), &m5_plan(), &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert!(p.blocked_idx.is_none(), "no single stage is blocked");
    let b = p.supply_block.as_ref().expect("an uncarriable stretch");
    assert!(b.to_km > b.from_km && b.to_km - b.from_km > b.range_km);
    assert!(b.reason.starts_with(&format!(
        "Supplies run out between km {} and km {}",
        js_fixed(b.from_km, 0),
        js_fixed(b.to_km, 0)
    )));
    assert_eq!(p.total_days, None);
    assert_eq!(jp_plan_cost(&p, &m5_plan()), None);
    assert_eq!(jp_confidence(&p), None);
    let v = jp_verdict(&p);
    assert_eq!((v.level, v.text.as_str()), ("blocked", b.reason.as_str()));

    // A party that carries no food has nothing to run out of.
    let fed = JpPlan { carry_food: false, ..m5_plan() };
    let q = jp_plan(&world, &m5_pts(), &fed, &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert!(q.supply_block.is_none() && q.resupply_suggestions.is_empty());
}

/// Protects: "a plan that needs no stop keeps all its other numbers".
/// Every golden that pins such a plan (m5_plan_rolls_up_..., the m4
/// calc_land goldens, the SP-2 progression pins) passed unchanged
/// across the ruling; this pins the one roll-up the ruling touches:
/// with no stop, calendar time is exactly the pre-ruling sum, with no
/// `+ 0.0` in it.
#[test]
fn bs_a_plan_that_needs_no_stop_keeps_the_pre_ruling_total() {
    let f = m5_fields();
    let world = m5_world(&f);
    let plan = JpPlan { carry_food: false, ..m5_plan() };
    let p = jp_plan(&world, &m5_pts(), &plan, &JpLayovers::new(), &|_, _| 1.0).expect("plan");
    assert!(p.resupply_suggestions.is_empty() && p.supply_block.is_none());
    assert_eq!(p.resupply_stop_days, 0.0);
    assert_eq!(
        p.total_days.expect("not blocked").to_bits(),
        (p.days + p.layover_days as f64 + p.rest_days as f64).to_bits()
    );
    assert!(p.results.iter().filter_map(|r| r.land()).all(|l| !l.carry_capped));
}

/// Protects: the confidence band's multipliers and day figures step at 7, 14, 21
/// and 60 days (both sides of each threshold) with the reference's notes,
/// always lean pessimistic (the downside exceeds the upside), fall back to
/// travel days when there is no total, and give nothing for a non-finite day
/// count.
#[test]
fn m6_confidence_widens_asymmetrically_with_duration() {
    let f = m5_fields();
    let base = m6_plan(&f);
    let band = |days: f64, total: Option<f64>| {
        let mut p = base.clone();
        p.days = days;
        p.total_days = total;
        jp_confidence(&p).expect("not blocked, finite")
    };
    // (days, totalDays) -> (lo, hi, loDays, hiDays), every threshold and
    // both sides of it.
    let cases: [(f64, f64, f64, f64, f64, f64); 9] = [
        (6.9, 8.0, 0.97, 1.10, 7.76, 8.8),
        (7.0, 8.0, 0.95, 1.18, 7.6, 9.44),
        (13.9, 15.0, 0.95, 1.18, 14.25, 17.7),
        (14.0, 15.0, 0.93, 1.28, 13.950_000_000_000_001, 19.2),
        (20.9, 22.0, 0.93, 1.28, 20.46, 28.16),
        (21.0, 22.0, 0.90, 1.42, 19.8, 31.24),
        (59.9, 61.0, 0.90, 1.42, 54.9, 86.619_999_999_999_99),
        (60.0, 61.0, 0.85, 1.60, 51.85, 97.600_000_000_000_01),
        (120.0, 130.0, 0.85, 1.60, 110.5, 208.0),
    ];
    for (d, td, lo, hi, lo_days, hi_days) in cases {
        let c = band(d, Some(td));
        near5(c.lo, lo, &format!("lo at {d} d"));
        near5(c.hi, hi, &format!("hi at {d} d"));
        near5(c.lo_days, lo_days, &format!("loDays at {d} d"));
        near5(c.hi_days, hi_days, &format!("hiDays at {d} d"));
        // The downside is always larger than the upside -- that asymmetry
        // is the whole point, not a rounding artefact.
        assert!(hi - 1.0 > 1.0 - lo, "band at {d} d must lean pessimistic");
    }
    assert_eq!(
        band(6.9, Some(8.0)).note,
        "Short trip — the per-stage figures should hold closely."
    );
    assert_eq!(
        band(7.0, Some(8.0)).note,
        "Over a week — minor attrition and rest days start to tell."
    );
    assert_eq!(
        band(14.0, Some(15.0)).note,
        "Multi-week — maintenance debt and organisational drag accumulate."
    );
    assert_eq!(
        band(21.0, Some(22.0)).note,
        "Campaign scale — small failures cascade; treat the low end as unlikely."
    );
    assert_eq!(
        band(60.0, Some(61.0)).note,
        "Season scale — historically these run well over plan; the figure above is the optimistic bound, not the expected outcome."
    );
    // No total (blocked-adjacent or unmeasured) falls back to travel days.
    let c = band(12.0, None);
    near5(c.lo_days, 11.399_999_999_999_999, "loDays with no total");
    near5(c.hi_days, 14.16, "hiDays with no total");
    // A non-finite day count has nothing to band.
    let mut p = base.clone();
    p.days = f64::INFINITY;
    assert_eq!(jp_confidence(&p), None);
}

/// Protects: the pack range is the wagon-equation ceiling the auto-picker guards
/// on: the species is the first present in key order (one donkey outvotes eight
/// mules, as in the reference), desert moves a camel's ceiling the opposite way
/// to a horse's, full grazing gives no ceiling, no pack animal gives none, and
/// longer unsupported legs use more of it.
#[test]
fn m6_pack_range_is_the_same_wagon_equation_ceiling_the_autopicker_guards_on() {
    let party = |donkey, mule, camel, horse| JpParty {
        donkey,
        mule,
        camel,
        horse,
        ..JpParty::default()
    };
    let plan = |p: JpParty, grazing: &str, supply_days: i64| JpPlan {
        party: p,
        grazing: grazing.to_string(),
        supply_days,
        ..JpPlan::default()
    };
    let partial = "Partial — graze at camp";
    let none = "None — carry all fodder";

    let r = jp_pack_range(&plan(party(0, 8, 0, 2), partial, 7), false)
        .expect("a pack animal is in use");
    assert_eq!((r.key, r.label, r.unlimited), ("mule", "Mule", false));
    near5(r.max_days, 44.0, "mule maxDays");
    near5(r.fodder_frac, 0.5, "fodderFrac");
    assert_eq!(r.supply_days, 7);
    near5(r.ratio, 0.159_090_909_090_909_1, "mule ratio");

    // The species is the first present in key order, not the largest
    // contingent -- one donkey outvotes eight mules, as the reference does.
    let r = jp_pack_range(&plan(party(1, 8, 0, 0), partial, 7), false).expect("pack animal");
    assert_eq!(r.key, "donkey");
    near5(r.max_days, 40.0, "donkey maxDays");
    near5(r.ratio, 0.175, "donkey ratio");

    // Desert multiplies an animal's own food need, so the ceiling moves --
    // and moves the opposite way for a camel than for a horse.
    let r = jp_pack_range(&plan(party(0, 0, 3, 0), none, 7), false).expect("pack animal");
    near5(r.max_days, 50.0, "camel maxDays, temperate");
    let r = jp_pack_range(&plan(party(0, 0, 3, 0), none, 7), true).expect("pack animal");
    near5(r.max_days, 55.555_555_555_555_55, "camel maxDays, desert");
    near5(r.ratio, 0.126, "camel ratio, desert");
    let r = jp_pack_range(&plan(party(0, 0, 0, 4), none, 7), true).expect("pack animal");
    assert_eq!(r.key, "horse");
    near5(r.max_days, 13.186_813_186_813_188, "horse maxDays, desert");
    near5(r.ratio, 0.530_833_333_333_333_3, "horse ratio, desert");

    // Full grazing: no fodder is carried, so no ceiling exists at all.
    let r = jp_pack_range(&plan(party(0, 8, 0, 0), "Full — graze on route", 7), false)
        .expect("pack animal");
    assert!(r.unlimited && r.max_days.is_infinite() && r.ratio == 0.0);
    near5(
        r.fodder_frac,
        0.0,
        "fodderFrac when grazing covers everything",
    );

    // No pack animal, no ceiling to state.
    assert_eq!(
        jp_pack_range(&plan(party(0, 0, 0, 0), partial, 7), false),
        None
    );

    // Longer unsupported legs eat into the same ceiling.
    let r = jp_pack_range(&plan(party(0, 8, 0, 0), partial, 30), false).expect("pack animal");
    near5(r.ratio, 0.681_818_181_818_181_8, "30-day ratio");
}

/// Protects: the day formatter shows hours below a day, one-decimal days to 60
/// and months from 60 with JS `toFixed` rounding (59.95 reads 60.0), and a dash
/// for any non-finite value.
#[test]
fn m6_fmt_days_matches_js_tofixed_including_its_tie_break() {
    for (d, s) in [
        (f64::NAN, "—"),
        (f64::INFINITY, "—"),
        (f64::NEG_INFINITY, "—"),
        (0.020_833_333, "1 h"),
        (0.1, "2 h"),
        (0.5, "12 h"),
        (0.999_9, "24 h"),
        (1.0, "1.0 days"),
        (1.04, "1.0 days"),
        (1.05, "1.1 days"),
        (2.25, "2.3 days"),
        (59.94, "59.9 days"),
        (59.95, "60.0 days"),
        (60.0, "2.0 months"),
        (61.5, "2.0 months"),
        (90.0, "3.0 months"),
        (365.25, "12.2 months"),
    ] {
        assert_eq!(jp_fmt_days(d), s, "jp_fmt_days({d})");
    }
}

/// Protects: `js_fixed` equals `Number.prototype.toFixed` on genuine ties (1.25
/// rounds away from zero where Rust's `{:.1}` would round to even) and on
/// near-ties that only look like ties (2.05 is really 2.0499999999999998), and
/// the 1.25 t user-visible string.
#[test]
fn m6_js_fixed_matches_tofixed_on_real_ties_and_on_near_ties() {
    // Every expected string is `Number.prototype.toFixed`'s own output from
    // the same Node run. The interesting cases are the pairs that look
    // identical and are not: 1.25 IS an exact tie (JS steps away from zero,
    // Rust's `{:.1}` would step to even and give "1.2"), while 2.05 only
    // looks like one -- it is 2.0499999999999998, and the old scaling form
    // fabricated a tie out of it.
    let cases: [(f64, u32, &str); 30] = [
        (0.0, 0, "0"),
        (0.0, 2, "0.00"),
        (1.25, 1, "1.3"),
        (1.25, 2, "1.25"),
        (2.05, 1, "2.0"),
        (2.05, 2, "2.05"),
        (61.5 / 30.0, 1, "2.0"),
        (0.5, 0, "1"),
        (1.5, 0, "2"),
        (2.5, 0, "3"),
        (3.5, 0, "4"),
        (4.5, 0, "5"),
        (-1.25, 1, "-1.3"),
        (-2.05, 1, "-2.0"),
        (-1.25, 0, "-1"),
        (0.125, 1, "0.1"),
        (0.125, 2, "0.13"),
        (0.135, 2, "0.14"),
        (1.005, 2, "1.00"),
        (1.045, 2, "1.04"),
        (99.95, 0, "100"),
        (99.95, 1, "100.0"),
        (0.045, 2, "0.04"),
        (1234.5, 0, "1235"),
        (123_456_789.987_654_33, 2, "123456789.99"),
        (1.0 / 3.0, 2, "0.33"),
        (2.0 / 3.0, 1, "0.7"),
        (7.105, 2, "7.11"),
        (0.35, 1, "0.3"),
        (0.45, 1, "0.5"),
    ];
    for (v, d, s) in cases {
        assert_eq!(js_fixed(v, d), s, "js_fixed({v}, {d})");
    }
    // 1.25 t is the tie that reaches a user-visible string.
    assert_eq!(jp_fmt_kg(1250.0), "1.3 t");
}

/// Protects: the risk text has the reference's four tiers (none to 10 days, to
/// 30, to 90, beyond) with each boundary on the right side, and the golden
/// journey's 41 days is the extended-campaign tier.
#[test]
fn m6_risk_tiers_are_the_references_own_four() {
    assert_eq!(jp_risk(0.0), None);
    assert_eq!(jp_risk(10.0), None);
    assert_eq!(
        jp_risk(10.1),
        Some("Long journey — schedule rest days; minor attrition expected.")
    );
    assert_eq!(
        jp_risk(30.0),
        Some("Long journey — schedule rest days; minor attrition expected.")
    );
    assert_eq!(
        jp_risk(30.1),
        Some("Extended campaign — significant fatigue/attrition risk; plan resupply depots.")
    );
    assert_eq!(
        jp_risk(90.0),
        Some("Extended campaign — significant fatigue/attrition risk; plan resupply depots.")
    );
    assert_eq!(
        jp_risk(90.1),
        Some(
            "Season-scale expedition — attrition, weather windows and supply lines dominate planning."
        )
    );
    // The m5 journey's own 41 travel days.
    let f = m5_fields();
    assert_eq!(
        jp_risk(m6_plan(&f).days),
        Some("Extended campaign — significant fatigue/attrition risk; plan resupply depots.")
    );
}

// ---- milestone 2's remainder -------------------------------------------

/// Protects: the auto-picker sizes a baggage train from cargo and route (one mule
/// and one cart for 900 kg, wagons at 4 t, carts at 800 kg), reports a light
/// walking party as fine, reports an overloaded one without changing the mode
/// unless auto-promote is on, picks only a mount for a mounted rider, declines
/// water modes, flags v1.48's no-closing-size fodder divergence (60 unsupported
/// days, no grazing), and has nothing to pick on a route with no land stage.
#[test]
fn m2_auto_pick_transport_sizes_the_train_against_the_real_route() {
    let f = m5_fields();
    let world = m5_world(&f);
    let pts = m5_pts();

    // A Baggage Train carrying 900 kg for 12 people.
    let mut plan = m5_plan();
    let r = jp_auto_pick_transport(&world, &pts, &mut plan);
    match r {
        JpAutoTransport::BaggageTrain {
            ref pick,
            count,
            carts,
            wagons,
            promoted,
            fodder_infeasible,
        } => {
            assert_eq!(pick.key, "mule");
            assert_eq!((count, carts, wagons), (1, 1, 0));
            assert!(!promoted && !fodder_infeasible);
            assert!(
                pick.switched.is_none(),
                "no bottleneck switch on this route"
            );
        }
        other => panic!("expected a baggage train, got {other:?}"),
    }
    assert_eq!(
        (
            plan.party.mule,
            plan.party.donkey,
            plan.party.camel,
            plan.party.horse
        ),
        (1, 0, 0, 0)
    );
    assert_eq!(
        (
            plan.party.carts,
            plan.party.wagons,
            plan.party.travois,
            plan.party.sleds
        ),
        (1, 0, 0, 0)
    );

    // Walking, light enough to porter.
    let mut plan = JpPlan {
        transport: "Walking".to_string(),
        party: JpParty {
            group_size: 6,
            cargo_kg: 30.0,
            ..JpParty::default()
        },
        ..m5_plan()
    };
    let r = jp_auto_pick_transport(&world, &pts, &mut plan);
    match r {
        JpAutoTransport::Walking {
            total_need,
            porter_cap,
        } => {
            near5(porter_cap, 180.0, "porter capacity");
            assert_eq!(jp_fmt_kg(total_need), "93 kg");
            assert_eq!(jp_fmt_kg(porter_cap), "180 kg");
        }
        other => panic!("expected walking, got {other:?}"),
    }

    // Walking, overloaded, auto-promote off: reported, not silently fixed.
    let mut plan = JpPlan {
        transport: "Walking".to_string(),
        party: JpParty {
            group_size: 6,
            cargo_kg: 900.0,
            ..JpParty::default()
        },
        ..m5_plan()
    };
    let r = jp_auto_pick_transport(&world, &pts, &mut plan);
    match r {
        JpAutoTransport::WalkingOverloaded {
            total_need,
            porter_cap,
        } => {
            assert_eq!(
                (jp_fmt_kg(total_need), jp_fmt_kg(porter_cap)),
                ("963 kg".to_string(), "180 kg".to_string())
            );
        }
        other => panic!("expected an overloaded walking party, got {other:?}"),
    }
    assert_eq!(
        plan.transport, "Walking",
        "auto-promote off must not change the mode"
    );

    // ...and the same party with auto-promote on becomes a baggage train.
    let mut plan = JpPlan {
        transport: "Walking".to_string(),
        party: JpParty {
            group_size: 6,
            cargo_kg: 900.0,
            ..JpParty::default()
        },
        auto_promote: true,
        ..m5_plan()
    };
    let r = jp_auto_pick_transport(&world, &pts, &mut plan);
    match r {
        JpAutoTransport::BaggageTrain {
            count,
            carts,
            wagons,
            promoted,
            ..
        } => {
            assert_eq!((count, carts, wagons, promoted), (1, 1, 0, true));
        }
        other => panic!("expected a promoted baggage train, got {other:?}"),
    }
    assert_eq!(plan.transport, "Baggage Train");

    // Mounted Rider picks only a mount.
    let mut plan = JpPlan {
        transport: "Mounted Rider".to_string(),
        ..m5_plan()
    };
    let before = plan.party;
    let r = jp_auto_pick_transport(&world, &pts, &mut plan);
    assert!(matches!(r, JpAutoTransport::Mount { ref pick } if pick.key == "mule"));
    assert_eq!(plan.mount_animal.as_deref(), Some("mule"));
    assert_eq!(
        plan.party, before,
        "a mount pick touches no animal or vehicle count"
    );

    // A water mode declines: vessels are jp_auto_pick_vessel's business.
    let mut plan = JpPlan {
        transport: "Sea Faring".to_string(),
        ..m5_plan()
    };
    assert_eq!(
        jp_auto_pick_transport(&world, &pts, &mut plan),
        JpAutoTransport::NotALandMode
    );
    assert_eq!(
        plan.party,
        m5_plan().party,
        "a declined pick changes nothing"
    );

    // v1.48's analytically-detected divergence: 60 unsupported days with no
    // grazing has NO pack-train size that closes the gap.
    let mut plan = JpPlan {
        supply_days: 60,
        grazing: "None — carry all fodder".to_string(),
        ..m5_plan()
    };
    let r = jp_auto_pick_transport(&world, &pts, &mut plan);
    match r {
        JpAutoTransport::BaggageTrain {
            count,
            fodder_infeasible,
            carts,
            ..
        } => {
            assert!(
                fodder_infeasible,
                "a mule eats more in fodder than it can carry over 60 days"
            );
            assert_eq!(
                (count, carts),
                (12, 1),
                "the count is an honest floor, not an answer"
            );
        }
        other => panic!("expected a baggage train, got {other:?}"),
    }

    // Cargo sizes the vehicles: wagons at 4 t with 12 people...
    let mut plan = JpPlan {
        party: JpParty {
            cargo_kg: 4000.0,
            ..m5_plan().party
        },
        ..m5_plan()
    };
    let r = jp_auto_pick_transport(&world, &pts, &mut plan);
    assert!(
        matches!(
            r,
            JpAutoTransport::BaggageTrain {
                count: 21,
                carts: 0,
                wagons: 2,
                ..
            }
        ),
        "{r:?}"
    );
    // ...carts at 800 kg with 6.
    let mut plan = JpPlan {
        party: JpParty {
            group_size: 6,
            cargo_kg: 800.0,
            ..JpParty::default()
        },
        ..m5_plan()
    };
    let r = jp_auto_pick_transport(&world, &pts, &mut plan);
    assert!(
        matches!(
            r,
            JpAutoTransport::BaggageTrain {
                count: 1,
                carts: 1,
                wagons: 0,
                ..
            }
        ),
        "{r:?}"
    );

    // A route with no land stages has nothing to pick.
    let sea_only: Vec<(f64, f64)> = (0..6).map(|k| (1.0 + k as f64 * 0.5, 2.0)).collect();
    let mut plan = m5_plan();
    assert_eq!(
        jp_auto_pick_transport(&world, &sea_only, &mut plan),
        JpAutoTransport::NoLandStages
    );
}

/// Protects: the per-stage best package names a species and vehicle fix measured
/// on the stage's own ground (camels and travois on deep sand, donkeys in
/// marsh, horses on steppe, carts again where wheels are legal but not on Snow
/// / Ice), carries the vehicle count across rather than re-sizing, judges only
/// species for sleds, and returns `None` when nothing improves or for a
/// gated-out mode, no animals or a water stage.
#[test]
fn m2_best_package_for_stage_measures_but_never_applies() {
    let stage = |terrain: &str, biome: &str| JpStage {
        km: 40.0,
        cat: "land".to_string(),
        terrain: terrain.to_string(),
        biome: biome.to_string(),
        ..JpStage::default()
    };
    let eff = |donkey, mule, camel, horse, carts, wagons, travois, sleds| JpPlan {
        transport: "Baggage Train".to_string(),
        party: JpParty {
            donkey,
            mule,
            camel,
            horse,
            carts,
            wagons,
            travois,
            sleds,
            group_size: 12,
            cargo_kg: 900.0,
        },
        ..JpPlan::default()
    };
    let m5_party = || eff(0, 8, 0, 2, 2, 0, 0, 0);

    // Deep sand rewards camels, and strands the carts the party is on.
    let r = jp_best_package_for_stage(&stage("Deep Sand", "Hot Desert"), &m5_party())
        .expect("a real suggestion");
    assert_eq!(
        (r.species_fix, r.vehicle_fix),
        (Some("camel"), Some("travois"))
    );
    assert_eq!(
        (r.best_species.key, r.cur_species, r.cur_vehicle),
        ("camel", Some("mule"), Some("carts"))
    );
    // Every pack animal moves to the one species; the vehicle count is
    // carried across, not re-sized -- sizing stays the route-wide picker's.
    assert_eq!(
        (
            r.candidate.party.camel,
            r.candidate.party.mule,
            r.candidate.party.horse
        ),
        (10, 0, 0)
    );
    assert_eq!(
        (
            r.candidate.party.travois,
            r.candidate.party.carts,
            r.candidate.party.wagons
        ),
        (2, 0, 0)
    );

    // A single wagon becomes a single travois.
    let r = jp_best_package_for_stage(
        &stage("Deep Sand", "Hot Desert"),
        &eff(0, 8, 0, 2, 0, 1, 0, 0),
    )
    .expect("suggestion");
    assert_eq!(
        (r.cur_vehicle, r.vehicle_fix, r.candidate.party.travois),
        (Some("wagons"), Some("travois"), 1)
    );

    // Marsh wants donkeys; forest path wants the mules the party already
    // has, so only the wheels are the problem.
    let r =
        jp_best_package_for_stage(&stage("Swamp / Marsh", "Wetlands / Marshes"), &m5_party())
            .expect("suggestion");
    assert_eq!(
        (r.species_fix, r.vehicle_fix, r.candidate.party.donkey),
        (Some("donkey"), Some("travois"), 10)
    );
    let r = jp_best_package_for_stage(&stage("Forest Path", "Temperate Forest"), &m5_party())
        .expect("suggestion");
    assert_eq!((r.species_fix, r.vehicle_fix), (None, Some("travois")));
    assert_eq!(
        (r.candidate.party.mule, r.candidate.party.horse),
        (8, 2),
        "no species fix leaves the mix alone"
    );

    // Open steppe wants horses, and wheels are fine there.
    let r = jp_best_package_for_stage(&stage("Open Plains", "Steppe / Grassland"), &m5_party())
        .expect("suggestion");
    assert_eq!(
        (
            r.species_fix,
            r.vehicle_fix,
            r.candidate.party.horse,
            r.candidate.party.carts
        ),
        (Some("horse"), None, 10, 2)
    );

    // Travois on ground that takes wheels again -> cart. Snow/Ice is the
    // reference's own explicit exception, and stays on travois.
    let r = jp_best_package_for_stage(
        &stage("Hills", "Boreal Taiga"),
        &eff(0, 8, 0, 2, 0, 0, 3, 0),
    )
    .expect("suggestion");
    assert_eq!(
        (r.species_fix, r.vehicle_fix, r.candidate.party.carts),
        (None, Some("carts"), 3)
    );
    assert_eq!(
        jp_best_package_for_stage(
            &stage("Snow / Ice", "Tundra / Polar"),
            &eff(0, 8, 0, 2, 0, 0, 2, 0)
        ),
        None
    );

    // Sleds are neither wheeled nor travois, so only the species is judged.
    let r = jp_best_package_for_stage(
        &stage("Swamp / Marsh", "Wetlands / Marshes"),
        &eff(0, 8, 0, 2, 0, 0, 0, 2),
    )
    .expect("suggestion");
    assert_eq!(
        (r.cur_vehicle, r.vehicle_fix, r.candidate.party.sleds),
        (Some("sleds"), None, 2)
    );

    // A party with no vehicle at all can still be told to change species.
    let r = jp_best_package_for_stage(
        &stage("Deep Sand", "Hot Desert"),
        &eff(0, 8, 0, 2, 0, 0, 0, 0),
    )
    .expect("suggestion");
    assert_eq!(
        (r.cur_vehicle, r.vehicle_fix, r.species_fix),
        (None, None, Some("camel"))
    );

    // Nothing to suggest: right species, legal wheels.
    assert_eq!(
        jp_best_package_for_stage(
            &stage("Deep Sand", "Hot Desert"),
            &eff(0, 0, 6, 0, 0, 0, 2, 0)
        ),
        None
    );
    // ...and every gate that returns early.
    assert_eq!(
        jp_best_package_for_stage(
            &stage("Deep Sand", "Hot Desert"),
            &JpPlan {
                transport: "Mounted Rider".to_string(),
                ..m5_party()
            }
        ),
        None
    );
    assert_eq!(
        jp_best_package_for_stage(
            &stage("Deep Sand", "Hot Desert"),
            &eff(0, 0, 0, 0, 2, 0, 0, 0)
        ),
        None
    );
    let sea = JpStage {
        cat: "sea".to_string(),
        terrain: "Open Sea".to_string(),
        ..stage("Open Sea", "Coastal Lowland")
    };
    assert_eq!(jp_best_package_for_stage(&sea, &m5_party()), None);
}

// ===================== `civ_faction_aggregates` =====================
//
// Golden-parity coverage lives in
// `tests/civ_it/golden_parity_faction_aggregates.rs`. These are the cases a
// golden fixture built from a real generated world cannot reach: NaN
// inputs, the pre-world guard, an absent resource field, and the
// religion flag (the reference's own module-load default is `'none'`
// for every faction, so no fixture from a fresh world can exercise the
// other branch).

/// A `FactionPlace` of `kind` and population `pop` in `faction`, with every other field neutral (no trade, no importance, no specialisation, not fortified).
fn agg_place(faction: i32, pop: f64, kind: SettlementKind) -> FactionPlace<'static> {
    FactionPlace {
        faction,
        pop,
        kind,
        trade_volume: 0.0,
        economic_importance: 0.0,
        specialisation: None,
        fortified: false,
    }
}

/// One land cell, one faction owning it -- the smallest input that
/// still reaches every branch of the per-faction row builder.
fn agg_input<'a>(
    field: &'a [f32],
    territory: &'a [i32],
    faction_count: usize,
) -> FactionAggregatesInput<'a> {
    FactionAggregatesInput {
        faction_count,
        gw: field.len(),
        gh: 1,
        sea: 0.42,
        map_width_km: 800.0,
        field,
        territory: Some(territory),
        density: None,
        resources: None,
        biome: None,
        flow: None,
        flow_thresh: 1.0,
        ocean_dist: None,
        faction_has_religion: None,
    }
}

/// Protects: `Math.max(0,Math.min(1,NaN))` is `NaN` in JS; Rust's own
/// `f64::min(1.0, NaN)` is `1.0`, which would turn an unusable input
/// into a confident-looking full-strength power score. The clamp is
/// therefore written with `js_min`/`js_max`, and these are the direct
/// tests of that -- the aggregate itself cannot reach the asymmetry,
/// because the `||0` coercions below absorb `NaN` first.
#[test]
fn js_min_max_propagate_nan_where_rusts_own_would_not() {
    // Protects: `js_min` and `js_max` propagate NaN as JS `Math.min`/`Math.max` do
    //   where Rust's `f64::min` would absorb it (and the test shows the Rust
    //   behaviour being avoided), and `js_truthy_num` treats 0, -0 and NaN as falsy.
    assert!(js_min(1.0, f64::NAN).is_nan());
    assert!(js_max(0.0, f64::NAN).is_nan());
    assert!(
        f64::min(1.0, f64::NAN) == 1.0,
        "this is the Rust behaviour being avoided"
    );
    assert_eq!(js_min(1.0, 0.5), 0.5);
    assert_eq!(js_max(0.0, 3.0), 3.0);
    assert!(
        js_truthy_num(1.0)
            && !js_truthy_num(0.0)
            && !js_truthy_num(-0.0)
            && !js_truthy_num(f64::NAN)
    );
}

/// Protects: **`NaN` is falsy in JS**, so the reference's `pop=p.pop||0` /
/// `p.tradeVolume||0` / `p.economicImportance||0` absorb a `NaN` field
/// at the place, and a plain Rust read of the same field would not. The
/// visible consequence: one bad settlement contributes nothing instead of
/// turning its faction's whole row -- population, tax, sector output and
/// all five power axes -- into `NaN`s the reference never produces.
#[test]
fn a_nan_place_field_is_absorbed_the_way_js_absorbs_it() {
    // Protects: NaN is falsy in JS, so a NaN population, trade volume or importance
    //   contributes 0 at the place (the reference's `||0`) and one bad settlement
    //   cannot turn its faction's whole row into NaN.
    let field = [0.9f32, 0.9];
    let territory = [1i32, 1];
    let places = [
        FactionPlace {
            trade_volume: f64::NAN,
            economic_importance: f64::NAN,
            ..agg_place(1, f64::NAN, SettlementKind::Town)
        },
        agg_place(1, 1000.0, SettlementKind::City),
    ];
    let out = civ_faction_aggregates(&agg_input(&field, &territory, 2), &places);
    let b = &out.by_faction[1];
    assert_eq!(
        b.pop, 1000.0,
        "the NaN place must contribute 0, not poison the sum"
    );
    assert_eq!(b.trade_volume, 0.0);
    assert_eq!(b.tax_income, js_round(1000.0 * 0.07));
    assert_eq!(b.mean_importance, 0.0);
    assert_eq!(
        b.sector_output.craft,
        0.4 * 1000.0,
        "the NaN place's prodWeight is 0*(0.4+0.6*0)"
    );
    let p = b.power;
    for (axis, v) in [
        ("military", p.military),
        ("economic", p.economic),
        ("political", p.political),
        ("cultural", p.cultural),
        ("overall", p.overall),
    ] {
        assert!(v.is_finite(), "{axis} must stay finite, got {v}");
    }
    // `_civFactionCapital` compares `(p.pop||0)>(best.pop||0)`, so the
    // real settlement wins over the NaN one rather than the comparison
    // silently returning false and keeping index 0.
    assert_eq!(b.capital, Some(1));
}

/// Protects: the reference's v1.55 "called before any world exists" guard. Note
/// the asymmetry, which is the reference's own: `worldMeanResource` is
/// genuinely `{}` on this path while `worldMeanTerrain` is zero-filled.
#[test]
fn faction_aggregates_pre_world_guard_returns_empty_rows() {
    // Protects: the reference's v1.55 called-before-any-world guard: a field whose
    //   length is not gw x gh returns one empty row per faction, with
    //   `worldMeanResource` genuinely empty and `worldMeanTerrain` zero-filled (the
    //   reference's own asymmetry), and the places loop never runs.
    let field = [0.9f32];
    let territory = [1i32];
    let mut input = agg_input(&field, &territory, 3);
    input.gh = 7; // field.len() != gw*gh
    let out = civ_faction_aggregates(&input, &[agg_place(1, 500.0, SettlementKind::City)]);
    assert_eq!(out.by_faction.len(), 3);
    assert!(
        out.world_mean_resource.is_empty(),
        "worldMeanResource is `{{}}` on the guard path"
    );
    assert_eq!(out.world_mean_terrain.len(), 5);
    assert!(out.world_mean_terrain.values().all(|&v| v == 0.0));
    for b in &out.by_faction {
        assert_eq!(b.pop, 0.0);
        assert_eq!(
            b.settlement_count, 0,
            "the places loop must not run at all on the guard path"
        );
        assert_eq!(b.capital, None);
        assert!(b.exports.is_empty() && b.imports.is_empty());
        assert!(b.terrain_mix.values().all(|&v| v == 0.0));
    }
    assert_eq!(out.max_pop, 0.0);
}

/// Protects: `pots === null`: the world sums stay zero, every faction's resource
/// mean is zero, and the trade-balance rule finds nothing -- both means
/// being zero puts every key on the "essentially absent worldwide"
/// branch with nothing above its `0.05` floor.
#[test]
fn faction_aggregates_without_resource_fields_reports_no_trade() {
    // Protects: with no resource field every world and faction resource mean is zero
    //   and no export or strategic resource is claimed, and with no density field a
    //   populated faction is in food deficit whose only import is food, from the
    //   food branch rather than the resource rule.
    let field = [0.9f32, 0.9, 0.9];
    let territory = [1i32, 1, 0];
    let out = civ_faction_aggregates(
        &agg_input(&field, &territory, 2),
        &[agg_place(1, 100.0, SettlementKind::Village)],
    );
    assert!(out.world_mean_resource.values().all(|&v| v == 0.0));
    assert!(
        out.by_faction[1]
            .resource_potential
            .values()
            .all(|&v| v == 0.0)
    );
    assert!(
        out.by_faction[1].exports.is_empty(),
        "no resource field means no export claim"
    );
    assert!(out.by_faction[1].strategic_resources.is_empty());
    // No density field either -> zero capacity, so a populated faction
    // is in food deficit; `food` is the one import left, and it comes
    // from the food branch, not from the resource rule.
    assert_eq!(out.by_faction[1].food_production_capacity, 0.0);
    assert_eq!(out.by_faction[1].food_surplus, -100.0);
    assert_eq!(out.by_faction[1].imports, vec!["food"]);
}

/// Protects: `civFactionReligion[f]==='none'` zeroes the religious axis; anything
/// else makes it the same expression as `cultural`. Every fresh world
/// starts all-`'none'`, so only a loaded save reaches the other branch.
#[test]
fn faction_religion_flag_gates_the_religious_axis() {
    // Protects: the religious axis is zero for a faction flagged as having no
    //   religion and equals the cultural axis otherwise, and since it is one fifth
    //   of `overall` two otherwise identical factions score differently.
    let field = [0.9f32, 0.9];
    let territory = [1i32, 2];
    let places = [
        agg_place(1, 1000.0, SettlementKind::Town),
        agg_place(2, 1000.0, SettlementKind::Town),
    ];
    let mut input = agg_input(&field, &territory, 3);
    let religion = [false, false, true];
    input.faction_has_religion = Some(&religion);
    let out = civ_faction_aggregates(&input, &places);
    assert_eq!(out.by_faction[1].power.religious, 0.0);
    assert_eq!(
        out.by_faction[2].power.religious,
        out.by_faction[2].power.cultural
    );
    assert!(out.by_faction[2].power.religious > 0.0);
    // The religious axis is one fifth of `overall`, so the two factions
    // are otherwise identical yet score differently.
    assert!(out.by_faction[2].power.overall > out.by_faction[1].power.overall);
}

/// Protects: `_civFactionCapital`: capital-tier settlements win over higher-pop
/// non-capital ones; within the winning pool the pick is by population
/// with a strict `>`, so a tie keeps the earlier place.
#[test]
fn faction_capital_prefers_the_seat_tier_then_population_with_a_stable_tie() {
    // Protects: the faction capital is chosen from capital-tier settlements before
    //   higher-population non-capitals, by population with a strict `>` so an exact
    //   tie keeps the earlier place, and the capital-tier norm uses the reference's
    //   own ten-entry table rather than this port's top tier.
    let field = [0.9f32];
    let territory = [1i32];
    let places = [
        agg_place(1, 9000.0, SettlementKind::City),
        agg_place(1, 100.0, SettlementKind::Capital),
        agg_place(2, 500.0, SettlementKind::Town),
        agg_place(2, 500.0, SettlementKind::Town),
    ];
    let out = civ_faction_aggregates(&agg_input(&field, &territory, 3), &places);
    assert_eq!(
        out.by_faction[1].capital,
        Some(1),
        "a 100-soul capital outranks a 9000-soul city"
    );
    assert_eq!(
        out.by_faction[2].capital,
        Some(2),
        "an exact tie keeps the earlier place"
    );
    assert_eq!(out.by_faction[0].capital, None);
    // `capitalTierNorm` normalises by the reference's own ten-entry
    // table (metropolis, rank 5), not by this port's own top tier.
    assert!(
        (out.by_faction[1].power.military - 100.0 * (0.45 + 0.20 * 4.0 / 5.0)).abs() < 1e-12
    );
}

/// Protects: `CIV_PRIMARY_SPECIALISATION` maps five keys; every other value --
/// and an absent one -- folds into `craft`.
#[test]
fn sector_output_folds_unmapped_specialisations_into_craft() {
    // Protects: the five mapped specialisations feed their own sectors and every
    //   other value (trade hub) or an absent one folds into craft, each weighted by
    //   0.4 x population.
    let field = [0.9f32];
    let territory = [1i32];
    let mut places = Vec::new();
    for (spec, pop) in [
        (Some("fishing"), 10.0),
        (Some("grain"), 20.0),
        (Some("pastoral"), 30.0),
        (Some("timber"), 40.0),
        (Some("mining"), 50.0),
    ] {
        places.push(FactionPlace {
            specialisation: spec,
            pop,
            ..agg_place(1, pop, SettlementKind::Town)
        });
    }
    places.push(FactionPlace {
        specialisation: Some("trade_hub"),
        pop: 60.0,
        ..agg_place(1, 60.0, SettlementKind::Town)
    });
    places.push(FactionPlace {
        specialisation: None,
        pop: 70.0,
        ..agg_place(1, 70.0, SettlementKind::Town)
    });
    let out = civ_faction_aggregates(&agg_input(&field, &territory, 2), &places);
    let s = out.by_faction[1].sector_output;
    // prodWeight = pop*(0.4+0.6*0) = 0.4*pop.
    assert_eq!(s.fishing, 4.0);
    assert_eq!(s.agriculture, 8.0);
    assert_eq!(s.livestock, 12.0);
    assert_eq!(s.forestry, 16.0);
    assert_eq!(s.mining, 20.0);
    assert_eq!(s.craft, 0.4 * 60.0 + 0.4 * 70.0);
    assert!((out.by_faction[1].craft_share - s.craft / s.total()).abs() < 1e-15);
}

/// Protects: this port's real settlement data carries none of the four fields the
/// reference's places do; `from_settlement` fills the reference's own
/// absent-field values rather than inventing any.
#[test]
fn faction_place_from_settlement_invents_nothing() {
    // Protects: a place built from a real settlement copies faction, population and
    //   kind and fills the reference's own absent-field values (zero trade, zero
    //   importance, no specialisation, not fortified) rather than inventing any.
    let s = NamedSettlement {
        tid: 0,
        placement: SettlementPlacement {
            x: 3,
            y: 4,
            suit: 0.5,
            faction: 2,
            capital: true,
            kind: SettlementKind::Capital,
            coastal: false,
        },
        name: "Anywhere".to_string(),
        pop: 1234,
    };
    let p = FactionPlace::from_settlement(&s);
    assert_eq!(p.faction, 2);
    assert_eq!(p.pop, 1234.0);
    assert_eq!(p.kind, SettlementKind::Capital);
    assert_eq!(p.trade_volume, 0.0);
    assert_eq!(p.economic_importance, 0.0);
    assert_eq!(p.specialisation, None);
    assert!(!p.fortified);
}

/// Protects: `_civOceanDistField` is **ocean-only** (`wb[i]===1`), matching
/// `_civIsCoastal`'s convention: a lake shore is not a coast. Without a
/// classification it falls back to "anything below sea level".
#[test]
fn ocean_dist_field_ignores_lakes_but_the_fallback_does_not() {
    // Protects: the ocean distance field is ocean-only when a water-body
    //   classification exists (a lake is not a distance-zero source, matching
    //   `_civIsCoastal`), and falls back to every sub-sea cell without one.
    // 5x1: [ocean, land, lake, land, land]
    let field = [0.1f32, 0.9, 0.3, 0.9, 0.9];
    let wb = [1u8, 0, 2, 0, 0];
    let with_wb = civ_ocean_dist_field(Some(&wb), &field, 5, 1, 0.42, false);
    assert_eq!(with_wb[0], 0.0);
    assert!(
        with_wb[2] > 1.0,
        "the lake cell is not a distance-zero source, got {}",
        with_wb[2]
    );
    let without = civ_ocean_dist_field(None, &field, 5, 1, 0.42, false);
    assert_eq!(
        without[2], 0.0,
        "the fallback treats every sub-sea cell as ocean"
    );
}

/// Protects: A faction that owns nothing and holds nothing still produces a row,
/// and that row is not silently all-zero: with a real world mean above
/// it, its zero resource means read as standing import dependencies.
#[test]
fn empty_faction_still_reports_import_dependencies() {
    // Protects: a faction owning nothing still produces a row, and against a world
    //   mean above its zero means that row reports standing import dependencies for
    //   consumed resources only (never `gems`).
    let field = [0.9f32, 0.9];
    let territory = [1i32, 1];
    let mut res = ResourcePotentials {
        copper: vec![0.5, 0.5],
        tin: vec![0.0; 2],
        iron: vec![0.5, 0.5],
        gold: vec![0.0; 2],
        salt: vec![0.0; 2],
        timber: vec![0.0; 2],
        lead: vec![0.0; 2],
        silver: vec![0.0; 2],
        clay: vec![0.0; 2],
        buildstone: vec![0.0; 2],
        flint: vec![0.0; 2],
        obsidian: vec![0.0; 2],
        gems: vec![0.5, 0.5],
        sulfur: vec![0.0; 2],
        alum: vec![0.0; 2],
    };
    res.timber = vec![0.9, 0.9];
    let mut input = agg_input(&field, &territory, 3);
    input.resources = Some(&res);
    let out = civ_faction_aggregates(&input, &[]);
    // Faction 2 owns no cell at all.
    let b = &out.by_faction[2];
    assert_eq!(b.settlement_count, 0);
    assert_eq!(b.territory_km2, 0.0);
    assert!(b.terrain_mix.values().all(|&v| v == 0.0));
    assert!(b.exports.is_empty());
    assert_eq!(
        b.imports,
        vec!["copper", "iron", "timber"],
        "only CONSUMED resources can be imports -- never `gems`"
    );
    assert!(b.strategic_resources.is_empty());
}

/// Protects: `if(f<=0||f>=nF) continue` -- **both** bounds. The golden fixtures'
/// synthetic territory never assigns an out-of-range id, so the upper
/// bound was an untested branch until a mutation survived and said so.
#[test]
fn territory_ids_at_or_past_the_faction_count_are_ignored() {
    // Protects: a territory id at or past the faction count is skipped by the
    //   per-faction accumulation (both bounds of the reference's `f<=0||f>=nF`)
    //   while the world sums still count the cell; this branch was untested until a
    //   mutation survived.
    let field = [0.9f32, 0.9, 0.9];
    // 3 = the faction count itself (one past the last valid index), 9 =
    // well past it, 1 = the only cell that may be counted.
    let territory = [3i32, 9, 1];
    let out = civ_faction_aggregates(&agg_input(&field, &territory, 3), &[]);
    let cell_km2 = (800.0f64 / 3.0) * (800.0 / 3.0);
    assert_eq!(out.by_faction[1].territory_km2, js_round(cell_km2));
    assert_eq!(out.by_faction[0].territory_km2, 0.0);
    assert_eq!(out.by_faction[2].territory_km2, 0.0);
    // The world sums still see all three land cells -- the guard skips
    // only the per-faction accumulation, exactly like the reference's
    // `continue` placement after `worldLandCells++`.
    assert_eq!(out.world_mean_terrain["hills"], 1.0);
}

/// Protects: `_tmElevDenom=Math.max(1e-6,1-sea)` only bites when sea level is
/// within 1e-6 of the ceiling -- which no generated world is, so the
/// golden fixtures cannot distinguish the floor's value. This does: at
/// `sea=0.9999` the true denominator is 1e-4, and a coarser floor would
/// divide by 1e-3 instead and report flat ground where the reference
/// reports hills.
#[test]
fn the_elevation_denominator_floor_only_matters_at_a_near_ceiling_sea_level() {
    // Protects: the 1e-6 floor on the elevation denominator is observable at a sea
    //   level of 0.9999, where a coarser floor would report flat ground where the
    //   reference reports hills.
    let field = [1.0f32];
    let territory = [1i32];
    let mut input = agg_input(&field, &territory, 2);
    input.sea = 0.9999;
    let out = civ_faction_aggregates(&input, &[]);
    // (1.0 - 0.9999) / max(1e-6, 1e-4) = 1.0 > 0.35.
    assert_eq!(out.by_faction[1].terrain_mix["hills"], 1.0);
    assert_eq!(out.world_mean_terrain["hills"], 1.0);
}

/// Protects: `Math.round` is `floor(x+0.5)` -- **half rounds up, toward +inf**,
/// where Rust's `f64::round` rounds half *away from zero*. The two agree
/// on every positive value and disagree on every negative half, and
/// `foodSurplus` is the one rounded value here that can go negative (a
/// faction whose settlements outgrow what its territory can feed). No
/// generated-world fixture happens to land on an exact half, so this is
/// the test that pins it.
#[test]
fn food_surplus_rounds_a_negative_half_the_way_js_does() {
    // Protects: `Math.round` rounds a half toward +infinity where Rust's
    //   `f64::round` rounds away from zero, so a food surplus of -100.5 reads -100
    //   (not -101) and a population of 100.5 reads 101.
    let field = [0.9f32];
    let territory = [1i32];
    // No density field -> capacity 0, so surplus is exactly -pop.
    let out = civ_faction_aggregates(
        &agg_input(&field, &territory, 2),
        &[agg_place(1, 100.5, SettlementKind::Town)],
    );
    assert_eq!(
        out.by_faction[1].food_surplus, -100.0,
        "Math.round(-100.5) is -100, not -101"
    );
    assert_eq!(out.by_faction[1].pop, 101.0, "Math.round(100.5) is 101");
    assert_eq!(out.by_faction[1].imports, vec!["food"]);
}

/// Protects: the religious axis is the same expression as `cultural`, so a fixture
/// where both weights saturate to 1 cannot tell `0.7/0.3` from `0.6/0.4`
/// -- which is exactly what a surviving mutation reported. Unequal
/// populations make the split observable.
#[test]
fn the_religious_axis_uses_the_same_weights_as_cultural_and_they_are_observable() {
    // Protects: unequal populations make the 0.7/0.3 cultural weights observable (a
    //   fixture where both saturate cannot tell them from 0.6/0.4), and the
    //   religious axis equals the cultural one for a faction with a religion.
    let field = [0.9f32, 0.9];
    let territory = [1i32, 2];
    let places = [
        agg_place(1, 1000.0, SettlementKind::Town),
        agg_place(2, 250.0, SettlementKind::Town),
    ];
    let mut input = agg_input(&field, &territory, 3);
    let religion = [false, false, true];
    input.faction_has_religion = Some(&religion);
    let out = civ_faction_aggregates(&input, &places);
    // norm_pop = 250/1000 = 0.25, norm_settle = 1/1 = 1.
    let expected = 100.0 * (0.7 * 0.25 + 0.3 * 1.0);
    assert!(
        (out.by_faction[2].power.cultural - expected).abs() < 1e-12,
        "cultural: {}",
        out.by_faction[2].power.cultural
    );
    assert_eq!(
        out.by_faction[2].power.religious,
        out.by_faction[2].power.cultural
    );
    assert_eq!(out.by_faction[1].power.religious, 0.0);
}

/// Protects: `terr=(civTerritory&&civTerritory.length===GW*GH)?civTerritory:null`
/// -- a wrong-length raster is treated as absent (the reference guards
/// against a stale one surviving a resolution change). The world sums
/// still accumulate; only the per-faction rows go empty.
#[test]
fn a_wrong_length_territory_raster_is_treated_as_absent() {
    // Protects: a territory raster of the wrong length is treated as absent, as the
    //   reference guards against a stale one after a resolution change: no
    //   per-faction territory, but the world sums and the places loop are
    //   unaffected.
    let field = [0.9f32, 0.9, 0.9];
    let short = [1i32, 1];
    let out = civ_faction_aggregates(
        &agg_input(&field, &short, 2),
        &[agg_place(1, 100.0, SettlementKind::Town)],
    );
    assert_eq!(
        out.by_faction[1].territory_km2, 0.0,
        "no per-faction territory from a stale raster"
    );
    assert!(out.by_faction[1].terrain_mix.values().all(|&v| v == 0.0));
    assert_eq!(
        out.world_mean_terrain["hills"], 1.0,
        "the world sums still see all three land cells"
    );
    assert_eq!(
        out.by_faction[1].settlement_count, 1,
        "the places loop is unaffected"
    );
}
// ------------------------------------------------------------------
// Journey Planner closing gaps -- `GUI_GAP_REGISTER.md` JP-04 (cost at
// its real call site), JP-05 (calculation trace), JP-03 (re-route for a
// mode), JP-07 (spine trim) and IN-06 (the vessel resolver). Every one
// of these is a wrapper over an already-golden function, so the tests
// here check the WIRING -- that the mapping is the reference's own --
// rather than re-verifying arithmetic that `jp_journey_cost` /
// `jp_calc_land` / `civ_dijkstra_path` already have goldens for.
// ------------------------------------------------------------------

/// Protects: JP-04. The adaptor must feed `jp_journey_cost` exactly what the
/// reference's own call site (line 19854) feeds it -- so computing the
/// cost by hand from the plan's own fields must give the same answer.
#[test]
fn jp_plan_cost_maps_the_finished_plan_onto_jp_journey_cost() {
    // Protects: JP-04: the plan-cost adaptor feeds `jp_journey_cost` exactly what
    //   the reference's own call site does (legs, claimed fractions, calendar days
    //   preferred over travel days, distance, transshipments), checked against a
    //   by-hand call, and the fixture separates total days from travel days so that
    //   preference is actually tested.
    let f = m5_fields();
    let world = m5_world(&f);
    let plan = m5_plan();
    let journey = jp_plan(&world, &m5_pts(), &plan, &JpLayovers::new(), &|_, _| 1.0)
        .expect("m5 route plans");
    assert!(journey.blocked_idx.is_none(), "fixture must not be blocked");
    let got = jp_plan_cost(&journey, &plan).expect("a priceable journey");

    let legs: Vec<JourneyLeg> = journey
        .results
        .iter()
        .map(|r| JourneyLeg {
            blocked: r.calc.is_err(),
            cat: r.cat.clone(),
            km: r.km,
            crew: match &r.calc {
                Ok(JpLegCalc::Water(w)) => w.crew,
                _ => 0,
            },
            days: r.days(),
        })
        .collect();
    let claimed: Vec<f64> = journey.stages.iter().map(|s| s.claimed_frac).collect();
    let want = jp_journey_cost(
        &plan.party,
        &legs,
        &claimed,
        journey.total_days.unwrap_or(journey.days),
        journey.km,
        journey.transshipments,
    )
    .expect("same inputs");
    assert_eq!(got, want);
    assert!(got.total > 0.0, "a real journey costs something");
    // The reference prefers `totalDays` over `days` -- wages and upkeep
    // are paid on calendar days, rest days included. The fixture must
    // actually separate the two, or that preference is untested.
    assert_eq!(got.days, journey.total_days.unwrap());
    assert!(
        journey.total_days.unwrap() > journey.days,
        "fixture must carry rest days, or the totalDays preference is untested"
    );
}

/// Protects: the reference bails on `plan.blocked` before pricing anything.
#[test]
fn jp_plan_cost_is_none_for_a_blocked_journey() {
    // Protects: the reference bails on a blocked plan before pricing anything: 400 t
    //   of cargo blocks the land stages and `jp_plan_cost` returns `None`.
    let f = m5_fields();
    let world = m5_world(&f);
    // 400 t of cargo on the same party: the land stages block on load.
    let base = m5_plan();
    let plan = JpPlan {
        party: JpParty {
            cargo_kg: 400_000.0,
            ..base.party.clone()
        },
        ..base
    };
    let journey = jp_plan(&world, &m5_pts(), &plan, &JpLayovers::new(), &|_, _| 1.0)
        .expect("still derives stages");
    assert!(journey.blocked_idx.is_some(), "fixture must block");
    assert!(jp_plan_cost(&journey, &plan).is_none());
}

/// Protects: JP-05. The trace is only worth showing if it *is* the calculation --
/// the product of its factors must BE the reported daily distance, on
/// both calculators, on a real multi-stage journey.
#[test]
fn the_calculation_trace_reproduces_daily_km_on_every_leg() {
    // Protects: JP-05: the calculation trace is the calculation, so the product of
    //   its factors equals the reported daily distance on every land and water leg
    //   of a real multi-stage journey, starts at the base term and has only finite
    //   factors.
    let f = m5_fields();
    let world = m5_world(&f);
    let plan = m5_plan();
    let journey = jp_plan(&world, &m5_pts(), &plan, &JpLayovers::new(), &|_, _| 1.0)
        .expect("m5 route plans");
    let mut land = 0;
    let mut water = 0;
    for (i, r) in journey.results.iter().enumerate() {
        let (trace, daily_km) = match &r.calc {
            Ok(JpLegCalc::Land(l)) => {
                land += 1;
                (&l.trace, l.daily_km)
            }
            Ok(JpLegCalc::Water(w)) => {
                water += 1;
                (&w.trace, w.daily_km)
            }
            Err(_) => continue,
        };
        assert!(!trace.is_empty(), "leg {i} has no trace");
        let product: f64 = trace.iter().map(|t| t.factor).product();
        assert!(
            (product - daily_km).abs() < 1e-9 * daily_km.max(1.0),
            "leg {i}: trace product {product} != daily_km {daily_km}"
        );
        assert_eq!(trace[0].key, "base");
        assert!(
            trace.iter().all(|t| t.factor.is_finite()),
            "leg {i} has a non-finite factor"
        );
    }
    assert!(land > 0, "fixture must exercise the land calculator");
    assert!(water > 0, "fixture must exercise the water calculator");
}

/// Protects: A trace whose `load` term were pinned at 1.0 would still multiply out
/// on an unloaded party -- so check the loaded case names a real
/// sub-unity load factor belonging to the *converged* ratio.
#[test]
fn the_land_trace_load_term_is_the_converged_one_not_the_first_guess() {
    // Protects: the land trace's load term is the one for the reported (converged)
    //   load ratio, not the first guess; an unloaded party would multiply out even
    //   with it pinned at 1.0, so this uses a heavily loaded one.
    let st = JpStage {
        km: 300.0,
        terrain: "Plains".to_string(),
        biome: "Temperate Grassland".to_string(),
        ..JpStage::default()
    };
    let heavy = JpPlan {
        transport: "Baggage Train".to_string(),
        party: JpParty {
            group_size: 8,
            cargo_kg: 900.0,
            mule: 12,
            ..JpParty::default()
        },
        supply_days: 30,
        ..JpPlan::default()
    };
    let c = jp_calc_land(&st, &heavy).expect("not blocked");
    let load = c
        .trace
        .iter()
        .find(|t| t.key == "load")
        .expect("a load term");
    assert!(load.factor < 1.0, "a loaded party is slowed: {}", load.factor);
    assert_eq!(
        load.factor,
        jp_load_penalty(c.load_ratio).load_mod,
        "the load term must belong to the REPORTED load ratio"
    );
    let product: f64 = c.trace.iter().map(|t| t.factor).product();
    assert!((product - c.daily_km).abs() < 1e-9 * c.daily_km);
}

/// Protects: JP-09's own datum: the sailing window is `jp_water_window`'s hours,
/// carried out rather than re-derived across the boundary.
#[test]
fn the_water_calc_carries_its_sailing_window() {
    // Protects: JP-09: the water calculation carries `jp_water_window`'s sailing
    //   hours (11 for a Cog on coastal waters) out as data and as a trace term,
    //   rather than having it re-derived across the boundary.
    let st = JpStage {
        km: 200.0,
        cat: "sea".to_string(),
        terrain: "Coastal Waters".to_string(),
        route_cond: "Neutral".to_string(),
        ..JpStage::default()
    };
    let p = JpPlan {
        transport: "Sea Faring".to_string(),
        vessel: "Cog".to_string(),
        ..JpPlan::default()
    };
    let c = jp_calc_water(&st, &p).expect("not blocked");
    assert_eq!(c.sailing_window_h, jp_water_window("sea", "Coastal Waters"));
    assert_eq!(c.sailing_window_h, 11.0);
    let w = c
        .trace
        .iter()
        .find(|t| t.key == "sailing window")
        .expect("a sailing-window term");
    assert_eq!(w.factor, 11.0);
}

/// Protects: IN-06's stated remainder: a vessel resolver, the exact sibling of the
/// animal one. `None` must be byte-for-byte the built-in table, a custom
/// hull must actually re-plan the leg, and a resolver that answers for
/// nothing must fall back per-lookup.
#[test]
fn a_vessel_resolver_overrides_the_built_in_ship_table() {
    // Protects: IN-06: with no resolver the water calculation is identical to the
    //   built-in table, a custom hull re-plans the leg (a 20 km/h hull is more than
    //   1.9x as fast and sets the base term), and a resolver that answers for
    //   nothing falls back per lookup.
    let st = JpStage {
        km: 200.0,
        cat: "sea".to_string(),
        terrain: "Coastal Waters".to_string(),
        route_cond: "Neutral".to_string(),
        ..JpStage::default()
    };
    let p = JpPlan {
        transport: "Sea Faring".to_string(),
        vessel: "Cog".to_string(),
        ..JpPlan::default()
    };
    let base = jp_calc_water(&st, &p).expect("not blocked");
    assert_eq!(
        jp_calc_water_ex(&st, &p, None).expect("not blocked"),
        base,
        "no resolver must be identical to the plain calculator"
    );

    let stats = |name: &str| -> Option<ShipStats> {
        (name == "Cog").then_some(ShipStats {
            speed_kmh: 20.0,
            cargo_kg: 80_000.0,
            crew: 20,
            river: false,
            sea: true,
            open_sea: true,
            invalid_water: &[],
        })
    };
    let r = JpVesselResolver { stats: &stats };
    let fast = jp_calc_water_ex(&st, &p, Some(&r)).expect("not blocked");
    assert!(fast.daily_km > base.daily_km * 1.9, "a 20 km/h hull is faster");
    assert_eq!(fast.trace[0].factor, 20.0, "the base term is the override's speed");

    let none = |_: &str| -> Option<ShipStats> { None };
    let r2 = JpVesselResolver { stats: &none };
    assert_eq!(
        jp_calc_water_ex(&st, &p, Some(&r2)).expect("not blocked"),
        base,
        "an empty resolver falls back to the built-in table"
    );
}

/// Protects: JP-07. A trim is a sub-polyline and nothing more: endpoints
/// interpolated on the segment they fall in, interior vertices kept.
#[test]
fn jp_trim_points_cuts_a_sub_polyline_by_arc_length() {
    // Protects: JP-07: a trim is a sub-polyline by arc length (a full range is the
    //   identity, endpoints interpolate on the segment they fall in, interior
    //   vertices are kept, either drag direction gives the same range), a zero-width
    //   request still yields two points, and one point or a zero-length line has
    //   nothing to trim.
    let pts = vec![(0.0, 0.0), (10.0, 0.0), (20.0, 0.0), (30.0, 0.0)];
    let full = jp_trim_points(&pts, 0.0, 1.0).expect("full range");
    assert_eq!(full, pts, "a full-range trim is the identity");

    let mid = jp_trim_points(&pts, 0.25, 0.75).expect("middle half");
    assert_eq!(mid.first().copied(), Some((7.5, 0.0)));
    assert_eq!(mid.last().copied(), Some((22.5, 0.0)));
    assert!(
        mid.contains(&(10.0, 0.0)) && mid.contains(&(20.0, 0.0)),
        "interior vertices inside the range are kept: {mid:?}"
    );

    // A drag can go either way; the range is the same.
    assert_eq!(jp_trim_points(&pts, 0.75, 0.25).unwrap(), mid);

    // A zero-width request still yields two points, so `jp_plan`'s own
    // `pts.len() < 2` guard is never tripped by the trim itself.
    let degenerate = jp_trim_points(&pts, 0.5, 0.5).expect("two points");
    assert_eq!(degenerate.len(), 2);
    assert_eq!(degenerate[0], (15.0, 0.0));

    assert!(jp_trim_points(&[(1.0, 1.0)], 0.0, 1.0).is_none(), "one point is no route");
    assert!(
        jp_trim_points(&[(1.0, 1.0), (1.0, 1.0)], 0.2, 0.8).is_none(),
        "a zero-length polyline has no arc length to trim by"
    );
}

/// Protects: JP-03. `_jpRerouteForMode`'s two refusals, verbatim, plus the
/// `forceMode` override v1.100 exists for.
#[test]
fn jp_reroute_for_mode_refuses_what_the_reference_refuses() {
    // Protects: JP-03: `_jpRerouteForMode`'s two refusals (no drawn path; no sea
    //   route on all-dry land, naming the domain tried) with its verbatim wording, a
    //   land reroute that connects, and v1.100's `force_mode` re-pathing the other
    //   domain instead of reproducing the same leg.
    // All-land 8x6 world: a water reroute cannot possibly connect.
    let field = vec![0.7f32; 48];
    let wb = vec![0u8; 48];
    let ways: Vec<tools::WayRef> = Vec::new();
    let ctx = tools::RouteContext {
        field: &field,
        water_bodies: &wb,
        biome: None,
        river_order: None,
        places: &[],
        ways: &ways,
        gw: 8,
        gh: 6,
        sea: 0.42,
        world: false, wrap_slope: false,
        map_width_km: 80.0,
        corridors: None,
        flow: None,
        flow_thresh: 0.0,
    };
    let pts = vec![(1.0, 1.0), (6.0, 4.0)];

    assert_eq!(
        jp_reroute_for_mode(&ctx, &pts[..1], "Walking", None).unwrap_err(),
        "This route has no drawn path to re-route."
    );

    let land = jp_reroute_for_mode(&ctx, &pts, "Walking", None).expect("land connects");
    assert!(land.reachable && land.pts.len() >= 2 && land.km > 0.0);

    // `Sea Faring` derives the water domain -- unreachable on dry land,
    // and the message names the domain it tried.
    let err = jp_reroute_for_mode(&ctx, &pts, "Sea Faring", None).unwrap_err();
    assert!(
        err.starts_with("No sea route connects these two points"),
        "{err}"
    );

    // v1.100's whole point: forcing land past a Sea Faring transport
    // re-paths the OTHER domain rather than reproducing the same leg.
    let forced = jp_reroute_for_mode(&ctx, &pts, "Sea Faring", Some("land"))
        .expect("forced land connects");
    assert_eq!(forced.pts, land.pts);
}

// -- `civ_catmull_rom_sample`'s coincident-control-point guard ------------

/// Protects: the bug: two equal consecutive control points zero a knot interval
/// the Barry-Goldman evaluation divides by, and the *neighbouring*
/// segments (not the degenerate one, which the `t2 - t1` skip catches)
/// come out NaN. A single NaN coordinate poisons the whole polyline the
/// renderer draws.
///
/// Every position matters independently: a repeat at the head kills the
/// segment after it via `t1 - t0`, a repeat at the tail kills the one
/// before it via `t3 - t2`, and one in the middle kills both.
#[test]
fn catmull_rom_survives_coincident_control_points() {
    // Protects: a repeated control point, at the head, tail or middle, no longer
    //   zeroes a knot interval that the Barry-Goldman evaluation divides by, so no
    //   neighbouring segment goes NaN, and the curve equals the one through the
    //   distinct points.
    let base = [(4.0, 4.0), (12.0, 9.0), (20.0, 7.0), (28.0, 15.0), (36.0, 12.0)];
    for dup in 0..base.len() {
        let mut pts = base.to_vec();
        pts.insert(dup + 1, base[dup]);
        let out = civ_catmull_rom_sample(&pts, 0.25);
        assert!(out.len() > 50, "dup at {dup}: got {} points", out.len());
        assert!(
            out.iter().all(|&(x, y)| x.is_finite() && y.is_finite()),
            "dup at {dup}: non-finite coordinate in the curve"
        );
        // The repeat carries no shape, so collapsing it must reproduce
        // the curve through the distinct points exactly.
        assert_eq!(out, civ_catmull_rom_sample(&base, 0.25), "dup at {dup}");
    }
}

/// Protects: three repeats in a row, and a repeat at both ends at once -- the
/// rounded output of `_civSmoothPath` can stall for several samples.
#[test]
fn catmull_rom_survives_runs_of_repeats() {
    // Protects: three repeats in a row and a repeat at both ends together (as
    //   `_civSmoothPath`'s rounded output can produce) stay finite and give the
    //   curve through the distinct points.
    let base = [(4.0, 4.0), (12.0, 9.0), (20.0, 7.0), (28.0, 15.0)];
    let mut pts = vec![base[0], base[0], base[0]];
    pts.extend_from_slice(&base[1..]);
    pts.push(base[3]);
    pts.push(base[3]);
    let out = civ_catmull_rom_sample(&pts, 0.25);
    assert!(out.iter().all(|&(x, y)| x.is_finite() && y.is_finite()));
    assert_eq!(out, civ_catmull_rom_sample(&base, 0.25));
}

/// Protects: the two degenerate shapes, pinned to what the reference already did:
/// a single point passes through, and an all-identical list returns
/// nothing (the reference skips every segment on `t2 - t1 < 1e-6`).
#[test]
fn catmull_rom_degenerate_inputs_match_the_reference() {
    // Protects: a single point passes through and an all-identical list returns
    //   nothing, as the reference skips every segment on `t2 - t1 < 1e-6`.
    assert_eq!(civ_catmull_rom_sample(&[(3.0, 3.0)], 0.25), vec![(3.0, 3.0)]);
    assert!(civ_catmull_rom_sample(&[(3.0, 3.0), (3.0, 3.0)], 0.25).is_empty());
    assert!(
        civ_catmull_rom_sample(&[(3.0, 3.0), (3.0, 3.0), (3.0, 3.0)], 0.25).is_empty()
    );
}

/// Protects: mutation guard on the *exactness* of the collapse test. A merely
/// near-coincident pair is finite arithmetic in the reference and must
/// stay a distinct control point -- widening `dedup` to an epsilon
/// would be a real parity deviation, not a fix.
#[test]
fn catmull_rom_keeps_a_near_coincident_pair() {
    // Protects: mutation guard: only an exactly coincident pair is collapsed, so a
    //   near-coincident one (1e-9 apart, finite arithmetic in the reference) stays a
    //   distinct control point and the curve differs from the one without it.
    let base = [(4.0, 4.0), (12.0, 9.0), (20.0, 7.0), (28.0, 15.0)];
    let mut pts = base.to_vec();
    pts.insert(2, (12.0 + 1e-9, 9.0));
    let out = civ_catmull_rom_sample(&pts, 0.25);
    assert!(out.iter().all(|&(x, y)| x.is_finite() && y.is_finite()));
    assert_ne!(out, civ_catmull_rom_sample(&base, 0.25));
}
