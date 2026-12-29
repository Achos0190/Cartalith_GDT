//! Golden-parity tests for `TIMELINE_SCOPE.md` milestone 3
//! (`cartalith_civ::timeline`): `_civSettlementStress` (reference lines
//! 24713-24723), `_civMortalityMigrationRates` (24726-24731),
//! `_civGravityMigrate` (24738-24778), `_civCollapseStep` (24785-24848) and
//! `_civRecoveryGrowthStep` (24852-24870).
//!
//! Generated from a Node `vm.runInContext` extraction run against
//! `reference/Cartalith Gen1 v2.10.html` (harness itself transient, not
//! checked in, per this project's convention -- see `PARITY_TESTING.md` and
//! `golden_parity_settlement_population.rs`'s/`golden_parity_timeline_graph.rs`'s
//! own headers), slicing the milestone-1 population-ceiling chain (lines
//! 23407-23512, verbatim) and the whole v0.85 stepper block (lines
//! 24614-24870, verbatim) into a `vm` context stubbed with `state`/`GW`/`GH`/
//! `field` and `currentAgrarianDensity`/`currentCarryingCapacity` returning
//! caller-supplied arrays -- the same "feed the pure per-cell-field
//! functions a known-good input directly" technique
//! `golden_parity_settlement_population.rs`'s own header already
//! documents and justifies. No reference source was transcribed or
//! reimplemented by hand for the functions under test; every number below
//! is the real reference's own output, read back out of the harness.
//!
//! `currentCarryingCapacity`'s return value is never actually read by any
//! fixture below -- `_civCollapseStep`/`_civRecoveryGrowthStep` only ever
//! take the branch that calls `_civSettlementPopulation`, which itself
//! only reads `currentAgrarianDensity()` (this port's own already-
//! documented dropped-dead-branch decision, `timeline.rs`'s own top-of-
//! milestone-3 doc comment) -- so the harness's stub value is an
//! unused placeholder, not a control on the results.
//!
//! All fixtures below share one grid setup unless noted otherwise:
//! `GW=GH=100`, `mapWidthKm=1000` (`cellKm=10`), `seaLevel=0.42`, uniform
//! all-land `field=0.6`, uniform `agrarianDensity=10`/km² -- chosen so
//! every settlement's catchment-population ceiling
//! (`_civSettlementPopulation`) is identical regardless of grid position
//! (uniform density -> the catchment mean is the density itself,
//! independent of catchment radius or edge clipping), and equals the exact
//! per-kind values `golden_parity_settlement_population.rs`'s own D=10
//! fixture already golden-verified (Hamlet 39, Village 137.5, Town 240,
//! City 960, Capital 1540) -- so this file leans on milestone 1's own
//! already-proven chain rather than re-deriving it, per this project's
//! "one test per pipeline stage" discipline.
//!
//! Fixture groups, per this project's own "shape fixtures to reach real
//! branches" discipline (`TIMELINE_SCOPE.md` §7 names every one of these):
//! - the abandonment floor, one cell below/at/above `_CIV_ABANDON_FLOOR=20`;
//! - a fortified-vs-unfortified pair at equal distance/headroom, proving
//!   `_CIV_FORTIFIED_BONUS` changes gravity-migration destination weighting;
//! - the gravity model's multi-pass saturation logic actually engaging
//!   (a near destination saturates, the remainder re-offered to a farther
//!   one), plus a genuine system-wide unplaced/diaspora-loss case;
//! - all four collapse characters (trade/disease/conflict/mixed) on the
//!   same base fixture, both at the raw stress-function level (with a
//!   caller-supplied baseline proving the `L` term) and end-to-end through
//!   `civ_collapse_step` (proving the character weighting changes real
//!   `failed` counts and survivor populations, not just an internal
//!   number nobody reads);
//! - a recovery step promoting a `ruins`-flagged settlement back into an
//!   exchange tier (clearing `ruins`, keeping `fortified`), contrasted with
//!   one that promotes into a NON-exchange tier and must NOT clear `ruins`.

use std::collections::HashMap;

use cartalith_civ::SettlementKind;
use cartalith_civ::timeline::{
    CollapseCharacter, CollapsePlace, civ_collapse_step, civ_gravity_migrate,
    civ_mortality_migration_rates, civ_recovery_growth_step, civ_settlement_stress,
};

// Grid width (100 cells). Source: the module doc's shared fixture setup (GW =
// GH = 100, 1000 km map, so a cell is 10 km), chosen so every settlement's
// catchment ceiling is position-independent under uniform density.
const GW: usize = 100;
// Grid height (100 cells). Source: the module doc's shared fixture setup, as
// for `GW`.
const GH: usize = 100;
// Map width in km (1000). Source: the module doc's shared fixture setup
// (`mapWidthKm = 1000`, cell 10 km). The reference harness ran with the same
// value.
const MAP_WIDTH_KM: f64 = 1000.0;
// Sea level (0.42). Source: the module doc's shared fixture setup (`seaLevel
// = 0.42`); every cell is land (field 0.6), so it only gates the below-sea
// test.
const SEA: f64 = 0.42;

/// A `GW * GH` raster filled with one value. Used for both the uniform
/// agrarian density and the all-land elevation field (0.6), the module doc's
/// technique of feeding the pure per-cell-field functions a known input.
/// Must never: be given a varying value; the fixtures' hand-checked
/// populations rely on position-independence.
fn uniform_field(d10: f32) -> Vec<f32> {
    vec![d10; GW * GH]
}

/// Builds a [`CollapsePlace`] with the given id, position, tier, population
/// and the `fortified` and `ruins` flags. `port` is fixed false because only
/// `civ_apply_recovery`, which these fixtures never call, reads it.
fn place(
    tid: u64,
    x: usize,
    y: usize,
    kind: SettlementKind,
    pop: f64,
    fortified: bool,
    ruins: bool,
) -> CollapsePlace {
    CollapsePlace {
        tid,
        x,
        y,
        kind,
        pop,
        fortified,
        ruins,
        // `port` (`traits.includes('port')`) is read only by
        // `civ_apply_recovery`, which this fixture never calls.
        port: false,
    }
}

/// Asserts `actual` is within `1e-6 + 1e-6 * |expected|` of `expected`,
/// naming the label, both values and the difference on failure.
/// Why: the goldens are printed with up to 17 digits, so the bar only absorbs
/// the last-bit noise of reading them back.
fn assert_close(actual: f64, expected: f64, label: &str) {
    // Absolute tolerance. Source: this file's own choice; goldens carry full
    // double precision, so 1e-6 is a labelled judgement far looser than the
    // last-bit difference and far tighter than any constant mutation.
    const ATOL: f64 = 1e-6;
    // Relative tolerance. Source: as for `ATOL`; a labelled judgement.
    const RTOL: f64 = 1e-6;
    let tol = ATOL + RTOL * expected.abs();
    assert!(
        (actual - expected).abs() <= tol,
        "{label}: got {actual}, expected {expected} (diff {}, tol {tol})",
        (actual - expected).abs()
    );
}

// ---------- _civMortalityMigrationRates ----------

/// Protects: `_civMortalityMigrationRates` (reference 24726-24731): the per-character mortality and
/// migration split (Mixed 0.15 / 0.25 at full stress and severity, Disease with equal rates,
/// Conflict with a larger migration share), the zero rate at zero stress, and the products for a
/// severity above 1. A mutation of a character's weight changes a row. The 0.95 clamp is NOT
/// reached by any row (the largest product is 0.5), so a mutation of the clamp stays green here; it
/// is pinned nowhere in this test.
#[test]
fn mortality_migration_rates_match_the_reference_across_characters_and_clamps() {
    let cases: [(f64, f64, CollapseCharacter, f64, f64); 6] = [
        (0.5, 0.5, CollapseCharacter::Mixed, 0.0375, 0.0625),
        (1.0, 1.0, CollapseCharacter::Mixed, 0.15, 0.25),
        (0.5, 0.5, CollapseCharacter::Disease, 0.0375, 0.0375),
        (0.5, 0.5, CollapseCharacter::Conflict, 0.0375, 0.0875),
        (0.0, 0.5, CollapseCharacter::Trade, 0.0, 0.0),
        // severity > 1 is a real reachable value (the UI's severity dial is
        // 0-100%, but nothing stops a caller passing more); these products
        // (0.3, 0.5) stay under the 0.95 clamp, so the clamp itself is not
        // exercised by this row.
        (1.0, 2.0, CollapseCharacter::Mixed, 0.3, 0.5),
    ];
    for (stress, severity, character, want_m, want_g) in cases {
        let r = civ_mortality_migration_rates(stress, severity, character);
        assert_close(
            r.m,
            want_m,
            &format!("m({stress},{severity},{character:?})"),
        );
        assert_close(
            r.g,
            want_g,
            &format!("g({stress},{severity},{character:?})"),
        );
    }
}

// ---------- _civSettlementStress: character weighting, with a real L term ----------

/// Protects: four settlements, same graph (so `normBNow` is identical for everyone
/// under every character), differing only in pop (`D`'s population-rank
/// half) and fortification (`V`), plus a caller-supplied `baselineNormB`
/// that gives ONLY the first settlement (`HUB`, tid=1) a real trade-
/// dependency loss (`L`): its baseline (1.0) is far above its current
/// `normB` (0.0), while every other settlement's baseline exactly equals
/// its own current `normB` (`L=0` for them). This is a synthetic baseline
/// chosen to exercise the `L` term directly (not derived from an actual
/// prior simulated step, which is milestone 4's orchestrator's job to wire
/// up automatically) -- `_civSettlementStress`'s real signature takes an
/// arbitrary caller-supplied map, so this is a legitimate, disclosed test
/// of that signature, not a hidden deviation from the reference.
///
/// `normBNow=[0,0,1,0]` and the pop/fortification profile below are the
/// REAL output of `_civProximityAdjacency`/`_civBetweennessFromAdjacency`
/// run against this fixture's own positions through the harness (a
/// 4-node graph where the third settlement is the sole bridge between the
/// other three, per `maxLinkKm=cellKm*GW*0.5=500km` excluding the two
/// longest pairs) -- not hand-derived, read back from the harness the same
/// as everything else in this file.
#[test]
fn settlement_stress_character_weighting_matches_the_reference() {
    // Protects: `_civSettlementStress` (24713-24723): the per-character
    // weighting of its connectivity, loss and vulnerability terms, with a
    // real `L` term from the caller-supplied baseline. The final two asserts
    // pin the design intent: trade ranks the hub above the others and disease
    // inverts that. A mutation of a weight changes a stress value or breaks
    // the ranking.
    let hub = place(1, 10, 50, SettlementKind::Hamlet, 50.0, false, false);
    let dense = place(2, 30, 50, SettlementKind::Hamlet, 1000.0, false, false);
    let undefended = place(3, 60, 50, SettlementKind::Hamlet, 50.0, false, false);
    let fortress = place(4, 90, 50, SettlementKind::Hamlet, 50.0, true, false);
    let places = [hub, dense, undefended, fortress];
    let norm_b_now = [0.0, 0.0, 1.0, 0.0];
    let max_pop_now = 1000.0;
    let baseline: HashMap<u64, f64> = [(1, 1.0), (2, 0.0), (3, 1.0), (4, 0.0)]
        .into_iter()
        .collect();

    let cases: [(CollapseCharacter, [f64; 4]); 4] = [
        (
            CollapseCharacter::Trade,
            [0.9512499999999999, 0.275, 0.27625, 0.07625],
        ),
        (
            CollapseCharacter::Disease,
            [0.3175, 0.6, 0.6174999999999999, 0.0925],
        ),
        (
            CollapseCharacter::Conflict,
            [0.95125, 0.8250000000000001, 0.82625, 0.24125],
        ),
        (CollapseCharacter::Mixed, [0.75625, 0.525, 0.53125, 0.12625]),
    ];
    for (character, want) in cases {
        for (i, p) in places.iter().enumerate() {
            let stress =
                civ_settlement_stress(p, norm_b_now[i], Some(&baseline), max_pop_now, character);
            assert_close(stress, want[i], &format!("{character:?} stress[{i}]"));
        }
    }
    // The point of the fixture: trade/conflict/mixed all rank HUB (index 0)
    // as most-stressed (its lost centrality dominates via wL, or its lack
    // of fortification dominates via wV); disease inverts this -- HUB drops
    // to second-LOWEST, and the two genuinely dense/connected settlements
    // (DENSE by population, UNDEFENDED by centrality) become the most
    // stressed instead. This is the design doc's own "disease is the
    // opposite direction from trade-collapse" claim, proven in real numbers.
    let disease = [0.3175, 0.6, 0.6174999999999999, 0.0925];
    let trade = [0.9512499999999999, 0.275, 0.27625, 0.07625];
    assert!(
        trade[0] > trade[1] && trade[0] > trade[2],
        "trade must rank HUB above DENSE/UNDEFENDED"
    );
    assert!(
        disease[0] < disease[1] && disease[0] < disease[2],
        "disease must rank HUB below DENSE/UNDEFENDED -- the inversion"
    );
}

// ---------- _civGravityMigrate ----------

/// Protects where people go when a place falls: walls draw more, a full place sends the rest on, and those with no room are lost.
#[test]
fn gravity_migration_matches_the_record_in_every_case() {
    // Each case prints its name first: on a failure the last one printed is the case that failed.
    // Protects: two destinations at EQUAL distance (400km) and equal headroom (500) from
    // one origin -- the only difference is A's explicit `fortified` trait.
    // A single saturation pass (neither destination's headroom binds) is
    // enough to isolate `_CIV_FORTIFIED_BONUS`'s effect cleanly: A receives
    // exactly `1.5x` what B receives (`bonusFactor` 1.5 vs 1.0), not merely
    // "more".
    println!("case gravity migrate fortified bonus changes destination weighting");
    {
        // Protects: `_civGravityMigrate` (24738-24778) and
        // `_CIV_FORTIFIED_BONUS`: with two destinations at equal distance and
        // headroom, the fortified one receives exactly 1.5 times the other (180
        // vs 120 of 300). Red means the bonus factor changed or stopped applying.
        let origin = place(1, 10, 50, SettlementKind::Town, 0.0, false, false);
        let fortified_dest = place(2, 50, 50, SettlementKind::Town, 0.0, true, false);
        let unfortified_dest = place(3, 10, 90, SettlementKind::Town, 0.0, false, false);
        let places = [origin, fortified_dest, unfortified_dest];
        let migrants = [300.0, 0.0, 0.0];
        let cap_field = [0.0, 500.0, 500.0];

        let r = civ_gravity_migrate(&places, |i| migrants[i], &cap_field, 10.0, GW as f64, false);
        assert_close(r.received[1], 180.0, "fortified destination received");
        assert_close(r.received[2], 120.0, "unfortified destination received");
        assert_close(r.unplaced, 0.0, "unplaced (single pass, no saturation)");
        assert_close(
            r.received[1] / r.received[2],
            1.5,
            "exactly the fortified bonus ratio",
        );
    }
    // Protects: A close destination (headroom 50) and a far destination (headroom
    // 2000): a single proportional pass would over-allocate to the close one
    // (its raw distance-weighted share exceeds 50), so the algorithm MUST
    // cap it and re-offer the clipped remainder to the far one on a later
    // pass -- exercising the up-to-4-pass saturation loop, not just the
    // single-pass common case the fortified-bonus fixture above covers.
    println!("case gravity migrate saturates the near destination and reoffers the remainder");
    {
        // Protects: the multi-pass saturation in `_civGravityMigrate`: a near
        // destination capped at its headroom (50) and the clipped remainder
        // re-offered to a far one (950), with nothing unplaced. Red means a
        // single-pass allocation overfilled the near destination or dropped
        // migrants.
        let origin = place(1, 10, 50, SettlementKind::Town, 0.0, false, false);
        let near = place(2, 20, 50, SettlementKind::Town, 0.0, false, false);
        let far = place(3, 90, 50, SettlementKind::Town, 0.0, false, false);
        let places = [origin, near, far];
        let migrants = [1000.0, 0.0, 0.0];
        let cap_field = [0.0, 50.0, 2000.0];

        let r = civ_gravity_migrate(&places, |i| migrants[i], &cap_field, 10.0, GW as f64, false);
        assert_close(
            r.received[1],
            50.0,
            "near destination saturates at its headroom",
        );
        assert_close(
            r.received[2],
            950.0,
            "far destination absorbs the reoffered remainder",
        );
        assert_close(r.unplaced, 0.0, "combined headroom covers every migrant");
    }
    // Protects: same near/far shape, but now BOTH destinations' combined headroom (150)
    // is less than the migrant pool (1000) -- proves the system-wide
    // unplaced/diaspora-loss statistic actually accumulates what remaining
    // headroom cannot absorb, not just "some number came out of the loop".
    println!("case gravity migrate reports unplaced diaspora loss when headroom is exhausted");
    {
        // Protects: the unplaced (diaspora loss) total of `_civGravityMigrate`:
        // with combined headroom of 150 against 1000 migrants, 850 are reported
        // unplaced. Red means unabsorbed migrants vanish or are double counted.
        let origin = place(1, 10, 50, SettlementKind::Town, 0.0, false, false);
        let near = place(2, 20, 50, SettlementKind::Town, 0.0, false, false);
        let far = place(3, 90, 50, SettlementKind::Town, 0.0, false, false);
        let places = [origin, near, far];
        let migrants = [1000.0, 0.0, 0.0];
        let cap_field = [0.0, 50.0, 100.0];

        let r = civ_gravity_migrate(&places, |i| migrants[i], &cap_field, 10.0, GW as f64, false);
        assert_close(r.received[1], 50.0, "near destination fully saturated");
        assert_close(r.received[2], 100.0, "far destination fully saturated");
        assert_close(
            r.unplaced,
            850.0,
            "everything neither could absorb is unplaced",
        );
    }
    // Protects: how fast distance keeps people away (`CIV_MIGRATE_BETA`), and that on a planet the short way round counts. No other
    // case sees either: there every place is as far as the other, or full. Worked out by hand: 20 and 80 cells away with equal
    // room, the far place draws 1/4^1.5 = 1/8 of the near one, so 90 people go 80 and 10. The far place stands 20 cells away the
    // other way round, so on a planet they go 45 and 45.
    println!("case gravity migrate four times as far draws an eighth, and a planet counts the short way");
    {
        let places = [10, 30, 90].map(|x| place(x as u64, x, 50, SettlementKind::Town, 0.0, false, false));
        for (world, near, far) in [(false, 80.0, 10.0), (true, 45.0, 45.0)] {
            let r = civ_gravity_migrate(&places, |i| [90.0, 0.0, 0.0][i], &[0.0, 500.0, 500.0], 10.0, GW as f64, world);
            assert_close(r.received[1], near, "20 cells away");
            assert_close(r.received[2], far, "80 cells away, 20 round a planet");
        }
    }
}

// ---------- _civCollapseStep: abandonment floor ----------

/// Protects: A single isolated settlement (no other settlement to migrate to, so
/// every migrant becomes unplaced diaspora loss and `stayers` alone
/// determines the new population) at three starting populations chosen so
/// the post-mortality/migration population lands at exactly one cell
/// below, at, and one cell above `CIV_ABANDON_FLOOR=20`. `mixed` character,
/// `severity=0.5`, `stepYears=1` (no compounding, so the survival
/// multiplier is a single fixed constant across all three cases -- the
/// only thing that varies is the starting population).
#[test]
fn collapse_step_abandonment_floor_boundary_matches_the_reference() {
    // Protects: `_civCollapseStep` (24785-24848) and its abandonment floor
    // `_CIV_ABANDON_FLOOR` = 20: populations that land at 19, 20 and 21 after
    // the step are abandoned, kept and kept, so the check is strictly `<`. A
    // mutation of the floor or of `<` to `<=` flips a case.
    let dens = uniform_field(10.0);
    let field = uniform_field(0.6);

    // pop0=21 -> newPop=19 (one below the floor): abandoned.
    let below = [place(1, 50, 50, SettlementKind::Hamlet, 21.0, false, false)];
    let r_below = civ_collapse_step(
        &below,
        CollapseCharacter::Mixed,
        0.5,
        1,
        0,
        0.0,
        None,
        &dens,
        &field,
        GW,
        GH,
        SEA,
        false,
        MAP_WIDTH_KM,
    );
    assert!(r_below.places.is_empty(), "pop0=21 must be abandoned");
    assert_eq!(r_below.stats.failed, 1);
    assert_eq!(r_below.stats.died, 1);
    assert_eq!(r_below.stats.unplaced, 1);

    // pop0=22 -> newPop=20 (exactly at the floor): survives (the check is
    // strictly `<`, not `<=`).
    let at = [place(1, 50, 50, SettlementKind::Hamlet, 22.0, false, false)];
    let r_at = civ_collapse_step(
        &at,
        CollapseCharacter::Mixed,
        0.5,
        1,
        0,
        0.0,
        None,
        &dens,
        &field,
        GW,
        GH,
        SEA,
        false,
        MAP_WIDTH_KM,
    );
    assert_eq!(r_at.places.len(), 1, "pop0=22 -> newPop=20 must survive");
    assert_eq!(r_at.places[0].pop, 20.0);
    assert_eq!(r_at.stats.failed, 0);

    // pop0=23 -> newPop=21 (one above the floor): survives.
    let above = [place(1, 50, 50, SettlementKind::Hamlet, 23.0, false, false)];
    let r_above = civ_collapse_step(
        &above,
        CollapseCharacter::Mixed,
        0.5,
        1,
        0,
        0.0,
        None,
        &dens,
        &field,
        GW,
        GH,
        SEA,
        false,
        MAP_WIDTH_KM,
    );
    assert_eq!(r_above.places.len(), 1, "pop0=23 -> newPop=21 must survive");
    assert_eq!(r_above.places[0].pop, 21.0);
    assert_eq!(r_above.stats.failed, 0);
}

// ---------- _civCollapseStep: all four characters change the fail order ----------

/// Protects: the same HUB/DENSE/UNDEFENDED/FORTRESS base fixture as the raw-stress
/// test above, run end-to-end through `civ_collapse_step` at `severity=0.5`,
/// `stepYears=10`, WITHOUT a baseline (`t=0` -- `L=0` for everyone, so this
/// isolates `D`/`V`'s contribution specifically, the realistic case for a
/// simulation's very first step). Proves the character weight triple
/// changes real, observable output -- which settlements fail, and their
/// exact surviving populations -- not just an internal stress number.
#[test]
fn collapse_step_character_changes_which_settlements_fail() {
    // Protects: that the collapse character changes real output through
    // `civ_collapse_step`: which settlements fail and their exact surviving
    // populations and died and unplaced totals, on the same four-settlement
    // fixture, with no baseline. Trade fails none, disease and mixed fail the
    // bridge, conflict fails both unfortified small places. A mutation of any
    // character weight moves a count.
    let dens = uniform_field(10.0);
    let field = uniform_field(0.6);
    let base = || {
        [
            place(1, 10, 50, SettlementKind::Hamlet, 50.0, false, false),
            place(2, 30, 50, SettlementKind::Hamlet, 1000.0, false, false),
            place(3, 60, 50, SettlementKind::Hamlet, 50.0, false, false),
            place(4, 90, 50, SettlementKind::Hamlet, 50.0, true, false),
        ]
    };
    let run = |character: CollapseCharacter| {
        civ_collapse_step(
            &base(),
            character,
            0.5,
            10,
            0,
            0.0,
            None,
            &dens,
            &field,
            GW,
            GH,
            SEA,
            false,
            MAP_WIDTH_KM,
        )
    };

    // trade: nobody fails -- L=0 for everyone at t=0, and trade weights L
    // heaviest (0.70), so with no loss to measure the whole system is
    // comparatively stable this step.
    let trade = run(CollapseCharacter::Trade);
    assert_eq!(trade.stats.failed, 0, "trade: nobody fails at t=0");
    assert_eq!(trade.stats.died, 209);
    assert_eq!(trade.stats.unplaced, 267);
    let trade_tids: Vec<u64> = trade.places.iter().map(|p| p.tid).collect();
    assert_eq!(trade_tids, vec![1, 2, 3, 4]);

    // disease: only UNDEFENDED (tid=3, the graph's sole high-centrality
    // bridge -- disease weights D=connectivity heaviest, 0.70) fails.
    let disease = run(CollapseCharacter::Disease);
    assert_eq!(disease.stats.failed, 1);
    assert_eq!(disease.stats.died, 400);
    assert_eq!(disease.stats.unplaced, 255);
    let disease_tids: Vec<u64> = disease.places.iter().map(|p| p.tid).collect();
    assert_eq!(disease_tids, vec![1, 2, 4], "UNDEFENDED (tid=3) is gone");

    // conflict: HUB (tid=1, unfortified) AND UNDEFENDED (tid=3, unfortified)
    // both fail; DENSE and FORTRESS (tid=4, fortified) survive -- conflict
    // weights V=undefended-violence heaviest (0.80), and fortification is
    // what saves FORTRESS despite sharing HUB's low pop/centrality profile.
    let conflict = run(CollapseCharacter::Conflict);
    assert_eq!(conflict.stats.failed, 2);
    assert_eq!(conflict.stats.died, 527);
    assert_eq!(conflict.stats.unplaced, 473);
    let conflict_tids: Vec<u64> = conflict.places.iter().map(|p| p.tid).collect();
    assert_eq!(conflict_tids, vec![2, 4], "only DENSE and FORTRESS survive");

    // mixed: only UNDEFENDED fails (same survivor set as disease here, but
    // different exact numbers -- the blended weights are not a simple
    // average of the other three outcomes).
    let mixed = run(CollapseCharacter::Mixed);
    assert_eq!(mixed.stats.failed, 1);
    assert_eq!(mixed.stats.died, 365);
    assert_eq!(mixed.stats.unplaced, 368);
    let mixed_tids: Vec<u64> = mixed.places.iter().map(|p| p.tid).collect();
    assert_eq!(mixed_tids, vec![1, 2, 4], "UNDEFENDED (tid=3) is gone");

    // Exact surviving populations, per character (also read back from the
    // harness, not hand-derived).
    assert_eq!(
        trade.places.iter().map(|p| p.pop).collect::<Vec<_>>(),
        vec![30.0, 572.0, 29.0, 43.0]
    );
    assert_eq!(
        disease.places.iter().map(|p| p.pop).collect::<Vec<_>>(),
        vec![33.0, 398.0, 44.0]
    );
    assert_eq!(
        conflict.places.iter().map(|p| p.pop).collect::<Vec<_>>(),
        vec![111.0, 27.0]
    );
    assert_eq!(
        mixed.places.iter().map(|p| p.pop).collect::<Vec<_>>(),
        vec![22.0, 339.0, 39.0]
    );
}

// ---------- _civRecoveryGrowthStep: ruins clearing on exchange-tier promotion ----------

/// Protects the growth step: a rise to a trading rank clears the ruins, a lower one keeps them.
#[test]
fn recovery_growth_matches_the_record_in_both_cases() {
    // Each case prints its name first: on a failure the last one printed is the case that failed.
    // Protects: A `ruins`+`fortified` Town (simulating a former City that collapsed
    // down to Town, still fortified in its own ruins) with a high enough local
    // agrarian density (300/km², vs 10 elsewhere in this file) that its OWN
    // Town-kind catchment ceiling (`24*300=7200`) clears the City floor
    // (`5000`) -- so 100 years of 5%/yr logistic regrowth from a low starting
    // population (300) crosses all the way into City tier in one step.
    // Promotion into an EXCHANGE tier (city/capital) is what clears `ruins`;
    // `fortified` is never cleared, even on promotion.
    println!("case recovery growth step promotes into exchange tier and clears ruins");
    {
        // Protects: `_civRecoveryGrowthStep` (24852-24870): 100 years of 5%/yr
        // logistic regrowth takes a ruined, fortified Town (pop 300, density 300)
        // to 6211 and City tier, clearing `ruins` because City is an exchange
        // tier while `fortified` stays set. Red means ruins stayed, fortification
        // was cleared, or the growth moved.
        let dens = uniform_field(300.0);
        let field = uniform_field(0.6);
        let places = [place(9, 50, 50, SettlementKind::Town, 300.0, true, true)];

        let r = civ_recovery_growth_step(
            &places,
            0.05,
            100,
            &dens,
            &field,
            GW,
            GH,
            SEA,
            false,
            MAP_WIDTH_KM,
        );
        assert_eq!(r.stats.grew, 1);
        let p = &r.places[0];
        assert_eq!(p.pop, 6211.0);
        assert_eq!(p.kind, SettlementKind::City);
        assert!(!p.ruins, "promotion into an exchange tier must clear ruins");
        assert!(p.fortified, "fortified is never cleared, even on promotion");
    }
    // Protects: same shape, lower density (100/km², so Village's own catchment ceiling
    // -- `13.75*100=1375` -- clears the Town floor (800) but NOT the City
    // floor): promotes Village -> Town over 100 years, but Town is NOT an
    // exchange tier, so `ruins` must stay set.
    println!("case recovery growth step promotion into a non exchange tier keeps ruins");
    {
        // Protects: the contrast to the test above: a ruined, fortified Village
        // at density 100 grows to 1266 and Town tier, which is not an exchange
        // tier, so `ruins` must stay set (and `fortified` too). Red means ruins
        // are cleared by any promotion.
        let dens = uniform_field(100.0);
        let field = uniform_field(0.6);
        let places = [place(9, 50, 50, SettlementKind::Village, 100.0, true, true)];

        let r = civ_recovery_growth_step(
            &places,
            0.05,
            100,
            &dens,
            &field,
            GW,
            GH,
            SEA,
            false,
            MAP_WIDTH_KM,
        );
        let p = &r.places[0];
        assert_eq!(p.pop, 1266.0);
        assert_eq!(p.kind, SettlementKind::Town);
        assert!(
            p.ruins,
            "promotion into a NON-exchange tier must not clear ruins"
        );
        assert!(p.fortified);
    }
}

