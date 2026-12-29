//! Golden-parity tests for cartalith-civ's biome classification
//! (`classifyBiome`/`buildBiomeRaster`, reference HTML lines 5736/6798)
//! against the real reference engine. `PHASE2_SCOPE.md` milestone 3.
//! Generated from a Node `vm` extraction run (harness transient, not
//! checked in) that calls the reference's own `buildBiomeRaster()`
//! directly (not a hand-composed reimplementation), so the extraction
//! exercises the exact same `classifyBiome`+`currentWaterBodies()`
//! composition production code uses.
//!
//! Cases reuse `golden_parity_waterbodies.rs`'s exact fixture configs
//! (gw/gh/seed/world/w_iters=12). Cross-checked two ways before trusting
//! this data: (1) this harness's own `field[0..5]` matched
//! `golden_parity_waterbodies.rs`'s `expected_fill[0..5]` exactly for
//! both cases (same harness-seeding fix that milestone required:
//! `state.tect.seed`, not `state.seed`); (2) each case's biome category
//! counts sum exactly to that same file's already-verified ocean/lake/land
//! counts (case 0: 75 ocean + 79 land; case 1: 13 ocean + 52 lake + 127
//! land) -- a biome raster with a real classification bug would not
//! reproduce those totals by coincidence.
//!
//! Both `classifyBiome` and `buildBiomeRaster`'s output are categorical
//! (`Uint8`) -- bit-exact match required.
//!
//! **`case_1_world_wrap`'s `expected_biome` was re-baselined TWICE, both
//! 2026-09-21.** First by `LARGE_ITEM_RULINGS.md`'s Ruling Q:
//! `build_water_bodies` moved to a topology-primary ocean/lake rule for a
//! bounded map (`golden_parity_waterbodies.rs`'s own header has the full
//! account) -- a deliberate divergence from the reference for
//! classification only, so `expected_biome`'s ocean/lake cells moved
//! wherever `classification` moved (14 ocean + 62 lake + 116 land under
//! Ruling Q, up from 13/52/127). Then Ruling T special-cased `world=true`
//! back to the original size-primary rule (X has no real edge on a wrapped
//! map, so Ruling Q's argument doesn't transfer), and `case_1_world_wrap`
//! is `world=true` -- so this fixture reverts a second time, back to its
//! ORIGINAL 13/52/127 counts and the exact biome values below, which are
//! identical to this file's own pre-Ruling-Q content (`git show
//! c6de2a2:crates/cartalith-civ/tests/civ_it/golden_parity_biome.rs`) because
//! `build_water_bodies`'s own classification for `world=true` is once again
//! bit-identical to its pre-Ruling-Q output. `case_0_region`
//! (`world=false`) is untouched by either ruling. Re-run and confirmed
//! against this crate's own current actual output.

// The worlds are frozen ones, opened as an old project opens (RR-4; `pre_rv1_world.rs` says what they are and where the
// numbers come from). Compiled once, in this binary's main.rs (Ruling KH).
use crate::pre_rv1_world;

/// Protects the biome of every cell of the two frozen worlds.
#[test]
fn biome_raster_matches_the_record_on_both_worlds() {
    // `name` is printed first: on a failure the last one printed is the case that failed.
    let case = |name: &str, expected_biome: Vec<u8>, gw, gh, seed, world| {
        println!("case {name}");
        let (_, ws) = pre_rv1_world::saved(gw, gh, seed, world);

        let wb = cartalith_civ::build_water_bodies(&ws.field, gw, gh, ws.sea_level, world, Some(&ws.rainfall));
        let biome = cartalith_civ::build_biome_raster(&wb.classification, &ws.temperature, &ws.rainfall);

        assert_eq!(biome, expected_biome);
    };
    // Protects: `classifyBiome` (reference 5736) and `buildBiomeRaster` (6798) on a bounded 14 x 11
    // region: the categorical biome raster, bit-exact, which also sums to the water-body counts of
    // `golden_parity_waterbodies.rs` (75 ocean, 79 land; module doc). Untouched by Rulings Q and T, so
    // these are the reference's own values. Red means a biome rule, a temperature or rainfall
    // threshold, or the water-body feed moved. case 0: region: gw=14 gh=11 seed=24601 world=false.
    case(
        "region",
        vec![
        1, 1, 2, 2, 2, 3, 6, 3, 6, 0, 0, 0, 0, 0, 1, 2, 3, 3, 3, 6, 6, 6, 6, 0, 0, 0, 0, 0, 2, 3, 3, 6, 6, 6, 6, 6, 0, 0, 0, 0, 0, 0, 3, 3,
        6, 6, 6, 6, 0, 0, 0, 6, 0, 6, 6, 0, 6, 6, 6, 6, 6, 6, 0, 0, 0, 0, 0, 6, 6, 0, 6, 6, 6, 6, 6, 6, 0, 0, 12, 0, 0, 0, 0, 0, 6, 5, 5, 5,
        5, 6, 0, 0, 12, 0, 0, 0, 0, 0, 5, 5, 5, 11, 12, 12, 12, 0, 0, 0, 0, 0, 0, 0, 5, 5, 5, 11, 12, 0, 0, 12, 0, 0, 0, 0, 0, 0, 5, 5, 11,
        11, 12, 0, 0, 0, 0, 0, 0, 0, 0, 0, 5, 5, 11, 11, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
        14, 11, 24601, false,
    );
    // Protects: the same raster on a wrapped 16 x 12 world (13 ocean, 52 lake, 127 land). The values
    // are the pre-Ruling-Q content restored by Ruling T (module doc), so they pin the size-primary
    // water rule for a `world=true` map, not Ruling Q's topology rule. Red means a biome rule or the
    // wrapped-map water-body rule changed. case 1: world_wrap: gw=16 gh=12 seed=314159 world=true.
    // RE-BASELINED AGAIN 2026-09-21 (Ruling T, see this file's own header) -- reverted to its
    // pre-Ruling-Q values.
    case(
        "wrapped world",
        vec![
        13, 13, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 1, 13, 1, 1, 1, 13, 1, 1, 1, 13, 1, 1, 1, 1, 1, 1, 13, 2, 2, 2, 13, 13, 3, 2, 2,
        3, 13, 2, 3, 2, 2, 13, 13, 6, 13, 13, 13, 6, 13, 6, 6, 6, 6, 6, 6, 6, 13, 13, 6, 6, 13, 13, 12, 12, 13, 6, 6, 0, 12, 6, 12, 6, 6, 6,
        6, 12, 13, 13, 13, 12, 12, 0, 12, 0, 12, 12, 12, 13, 6, 6, 13, 12, 12, 13, 6, 12, 0, 0, 0, 0, 12, 6, 13, 13, 12, 13, 13, 13, 6, 6,
        6, 0, 0, 0, 0, 12, 13, 6, 13, 6, 6, 13, 13, 6, 6, 6, 6, 6, 6, 0, 0, 3, 2, 2, 13, 6, 6, 13, 13, 1, 3, 13, 3, 3, 3, 2, 1, 3, 1, 1, 2,
        13, 1, 3, 1, 1, 1, 13, 13, 1, 1, 1, 1, 13, 13, 1, 13, 13, 13, 1, 1, 1, 13, 1, 1, 1, 1, 1, 1, 13, 13, 13, 13, 1, 1, 1,
    ],
        16, 12, 314159, true,
    );
}

