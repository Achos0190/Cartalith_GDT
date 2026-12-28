//! Unit tests for the generation-parameter table (`cartalith_engine::params`) — the
//! Dictionary-to-`WorldParams` mapping layer `WorldGen::set_params` sits on.
//!
//! The table is deliberately `godot`-free precisely so this can run under a
//! plain `cargo test` with no engine process.

use cartalith_engine::params;

use params::{Kind, Outcome, Value};

/// Protects: the byte-identity promise of the parameter API -- reading every key of
/// `params::defaults()` and writing it back is `Applied` (never `Clamped`) and leaves
/// `WorldParams` equal to what it started as.
///
/// The headline invariant this whole API is constrained by: a `WorldGen`
/// nobody sets anything on must generate exactly what it generated before
/// the parameter API existed. Concretely — the table's starting point *is*
/// `WorldParams::defaults`, field for field, and reading every key back
/// reproduces it.
#[test]
fn defaults_round_trip_through_every_key() {
    let d = params::defaults();
    let mut p = params::defaults();
    for s in params::PARAMS {
        let before = params::get(&d, s.key).unwrap_or_else(|| panic!("no getter for {}", s.key));
        assert_eq!(params::set(&mut p, s.key, before), Outcome::Applied, "writing its own default clamped: {}", s.key);
        let after = params::get(&p, s.key).unwrap_or_else(|| panic!("no getter for {}", s.key));
        assert_eq!(before, after, "get/set disagree for {}", s.key);
    }
    assert_eq!(p, d, "writing every default back must leave WorldParams untouched");
}

/// Protects: every `ParamSpec` default sitting inside its own `[min, max]` (and int rows
/// holding an integral default), so "reset to default" never clamps.
///
/// A default outside its own advertised range would make a "reset to
/// default" round trip through `set_params` silently clamp — the exact
/// failure this reports rather than hides.
#[test]
fn every_default_lies_inside_its_own_range() {
    let d = params::defaults();
    for s in params::PARAMS {
        assert!(s.min <= s.max, "{}: min > max", s.key);
        if let Some(Value::Num(n)) = params::get(&d, s.key) {
            assert!(n >= s.min && n <= s.max, "{} default {n} outside [{}, {}]", s.key, s.min, s.max);
            if s.kind == Kind::Int {
                assert_eq!(n.fract(), 0.0, "{} is an int parameter with a fractional default {n}", s.key);
            }
        }
    }
}

/// Protects: the literal default of `CivParams::garrison_exposure_scale` against drift from
/// `cartalith_civ::garrison::EXPOSURE_SCALE`. The two are independent definitions (the engine
/// crate sits below the civ crate and cannot import it), so this is not a constant compared
/// with itself.
///
/// `CivParams::garrison_exposure_scale`'s default (`1.0`, a literal --
/// `cartalith-engine` sits below `cartalith-civ` and cannot import
/// `cartalith_civ::garrison::EXPOSURE_SCALE`) must not drift from that
/// constant's own value. This is the guard that catches it if it ever does --
/// this test file already links `cartalith-civ` (a regular dependency of
/// `cartalith-godot`, not merely a dev one), so the comparison is real rather
/// than another duplicated literal.
#[test]
fn garrison_exposure_scale_default_matches_civ_constant() {
    assert_eq!(
        params::defaults().civ.garrison_exposure_scale,
        cartalith_civ::garrison::EXPOSURE_SCALE
    );
}

/// Protects: `tect.plates`' `max` staying within `u16::MAX` and `set` writing the ceiling, not
/// the raw request, for an over-range value, so `WorldState::plate_id: Vec<u16>` never truncates.
///
/// `WorldState::plate_id` is a `Vec<u16>` (`MEMORY_OPTIMIZATION_SCOPE.md`
/// R4), and every write to it goes through `assign_plates`, whose ids are
/// `0..tect.plates`. `set` clamps to this spec, so this `max` is the only
/// thing standing between a plate id and a silent `as u16` truncation.
/// Raising the slider past 65 535 must fail here, not wrap in the field.
#[test]
fn the_plate_count_ceiling_still_fits_the_u16_plate_id_field() {
    let s = params::PARAMS.iter().find(|s| s.key == "tect.plates").expect("tect.plates spec");
    assert!(s.max <= f64::from(u16::MAX), "tect.plates max {} would truncate in WorldState::plate_id: Vec<u16>", s.max);
    // And the clamp is real: a request above the ceiling is written as the
    // ceiling, not stored raw.
    let mut p = params::defaults();
    assert_eq!(params::set(&mut p, "tect.plates", Value::Num(70_000.0)), Outcome::Clamped);
    assert_eq!(params::get(&p, "tect.plates"), Some(Value::Num(s.max)));
}

/// Protects: `PARAMS` holding no duplicate key and every group occupying one contiguous run
/// (table order is dialog order), with `params::groups()` listing the groups in that order.
#[test]
fn keys_are_unique_and_grouped() {
    let mut keys: Vec<&str> = params::PARAMS.iter().map(|s| s.key).collect();
    let n = keys.len();
    keys.sort_unstable();
    keys.dedup();
    assert_eq!(keys.len(), n, "duplicate key in PARAMS");
    // Groups are contiguous: the table order is the dialog order, so a group
    // appearing twice would split a section in the generated UI.
    let groups = params::groups();
    let mut seen: Vec<&str> = Vec::new();
    let mut last = "";
    for s in params::PARAMS {
        if s.group != last {
            assert!(!seen.contains(&s.group), "group {} is not contiguous in PARAMS", s.group);
            seen.push(s.group);
            last = s.group;
        }
    }
    assert_eq!(seen, groups);
}

/// Protects: `set` returning `Rejected` for an unknown, empty or group-only key (`tect.platez`,
/// `""`, `climate`) and writing nothing to `WorldParams`.
#[test]
fn unknown_key_is_rejected_and_writes_nothing() {
    let mut p = params::defaults();
    assert_eq!(params::set(&mut p, "tect.platez", Value::Num(30.0)), Outcome::Rejected);
    assert_eq!(params::set(&mut p, "", Value::Num(1.0)), Outcome::Rejected);
    assert_eq!(params::set(&mut p, "climate", Value::Num(1.0)), Outcome::Rejected);
    assert_eq!(p, params::defaults());
}

/// Protects: `reference_grid_h`'s floor of 4 rows (`generate_sized`'s own minimum), on widths whose share rounds to less: 4 x 0.64
/// is 3 rows and 4 x 0.5 is 2. At 10 the share itself counts.
#[test]
fn reference_grid_h_keeps_at_least_four_rows() {
    assert_eq!([(4, false), (4, true), (1, true), (10, false), (10, true)].map(|(gw, world)| params::reference_grid_h(gw, world)), [4, 4, 4, 6, 5]);
}

/// Protects: `with_call_args` takes a width only when it is above zero. A negative one or a NaN becomes 800 km, not itself; zero is
/// `with_call_args_keeps_the_800_km_fallback`'s, in `cartalith-godot`'s `lib.rs`.
#[test]
fn with_call_args_refuses_a_width_below_zero() {
    let km = |w| params::with_call_args(params::defaults(), 9, w, 64, 41).map_width_km;
    assert_eq!([-250.0, f64::NAN, 0.5].map(km), [800.0, 800.0, 0.5]);
}

/// Protects: the absence of truthiness coercion in `set`: a number for a checkbox row and a
/// bool for a numeric row are both `Rejected` and leave the field at its default.
#[test]
fn wrong_type_is_rejected_both_directions() {
    let mut p = params::defaults();
    // A number for a checkbox parameter: no truthiness coercion.
    assert_eq!(params::set(&mut p, "tect.ridged", Value::Num(0.0)), Outcome::Rejected);
    assert!(p.tect.ridged, "a rejected write must not have landed");
    // A boolean for a numeric parameter.
    assert_eq!(params::set(&mut p, "tect.plates", Value::Bool(true)), Outcome::Rejected);
    assert_eq!(p.tect.plates, 14);
    assert_eq!(params::set(&mut p, "sea_level", Value::Bool(false)), Outcome::Rejected);
    assert_eq!(p.sea_level, 0.42);
    assert_eq!(p, params::defaults());
}

/// Protects: NaN and both infinities being `Rejected` (not clamped to a bound) for a float row
/// (`sea_level`) and an int row (`tect.plates`), leaving `WorldParams` untouched.
#[test]
fn non_finite_is_rejected_never_clamped() {
    let mut p = params::defaults();
    for bad in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY] {
        assert_eq!(params::set(&mut p, "sea_level", Value::Num(bad)), Outcome::Rejected, "{bad} must be rejected");
        assert_eq!(params::set(&mut p, "tect.plates", Value::Num(bad)), Outcome::Rejected, "{bad} must be rejected");
    }
    assert_eq!(p, params::defaults(), "a non-finite write must leave the field alone");
    assert!(p.sea_level.is_finite());
}

/// Protects: `set` clamping an out-of-range value to the row's bounds and reporting `Clamped`
/// (`sea_level` 0..=1, `tect.plates` 4..=40), while an in-range value is `Applied` verbatim.
#[test]
fn out_of_range_clamps_and_reports() {
    let mut p = params::defaults();
    assert_eq!(params::set(&mut p, "sea_level", Value::Num(4.0)), Outcome::Clamped);
    assert_eq!(p.sea_level, 1.0);
    assert_eq!(params::set(&mut p, "sea_level", Value::Num(-2.0)), Outcome::Clamped);
    assert_eq!(p.sea_level, 0.0);
    assert_eq!(params::set(&mut p, "tect.plates", Value::Num(-5.0)), Outcome::Clamped);
    assert_eq!(p.tect.plates, 4, "a negative plate count must never reach build_plates");
    assert_eq!(params::set(&mut p, "tect.plates", Value::Num(1000.0)), Outcome::Clamped);
    assert_eq!(p.tect.plates, 40);
    // In range: applied verbatim, no clamp report.
    assert_eq!(params::set(&mut p, "tect.plates", Value::Num(22.0)), Outcome::Applied);
    assert_eq!(p.tect.plates, 22);
}

/// Protects: int rows rounding a float that a GDScript slider produces (13.999999 -> 14,
/// 70.4 -> 70, reported `Clamped`) instead of rejecting it, and an integral in-range value
/// being `Applied`.
#[test]
fn int_parameters_round_rather_than_reject() {
    let mut p = params::defaults();
    // A GDScript slider with a float step happily produces 13.999999 for 14.
    assert_eq!(params::set(&mut p, "tect.plates", Value::Num(13.999_999)), Outcome::Clamped);
    assert_eq!(p.tect.plates, 14);
    assert_eq!(params::set(&mut p, "climate.w_iters", Value::Num(70.4)), Outcome::Clamped);
    assert_eq!(p.climate.w_iters, 70);
    assert_eq!(params::set(&mut p, "crater.count", Value::Num(150.0)), Outcome::Applied);
    assert_eq!(p.crater.count, 150);
}

/// Protects: a partial update writing only the keys it names; every other parameter keeps its
/// default.
///
/// A partial update is the normal case: a dialog sends only what its user
/// touched, and every other parameter must survive untouched.
#[test]
fn partial_update_touches_only_the_named_keys() {
    let mut p = params::defaults();
    assert_eq!(params::set(&mut p, "planet.g", Value::Num(1.62)), Outcome::Applied);
    assert_eq!(params::set(&mut p, "climate.currents", Value::Bool(false)), Outcome::Applied);

    let mut expected = params::defaults();
    expected.planet.g = 1.62;
    expected.climate.currents = false;
    assert_eq!(p, expected);
}

/// Protects: each of the eight `cartalith-engine` parameter structs being reachable through at
/// least one key that `set` applies and lands in the right field.
///
/// Each of the eight `cartalith-engine` parameter structs is genuinely
/// reachable — the gap this API exists to close, asserted rather than
/// assumed. Before it, only `sea_level`, four flags and the archetype
/// presets were.
#[test]
fn every_engine_param_struct_is_reachable() {
    let mut p = params::defaults();
    let writes: [(&str, Value); 8] = [
        ("sea_level", Value::Num(0.5)),                          // WorldParams top level
        ("tect.warp", Value::Num(0.7)),                          // TectonicParams
        ("volc.count", Value::Num(33.0)),                        // VolcanismParams
        ("crater.age", Value::Num(0.9)),                         // CraterParams
        ("planet.axial_tilt_deg", Value::Num(41.0)),             // PlanetParams
        ("climate.equator_temp", Value::Num(38.0)),              // ClimateInputParams
        ("stream.iters", Value::Num(30.0)),                      // StreamParams
        ("world_structure.tectonic_energy", Value::Num(0.85)),   // WorldStructureParams
    ];
    for (k, v) in writes {
        assert_eq!(params::set(&mut p, k, v), Outcome::Applied, "{k}");
    }
    assert_eq!(p.sea_level, 0.5);
    assert_eq!(p.tect.warp, 0.7);
    assert_eq!(p.volc.count, 33);
    assert_eq!(p.crater.age, 0.9);
    assert_eq!(p.planet.axial_tilt_deg, 41.0);
    assert_eq!(p.climate.equator_temp, 38.0);
    assert_eq!(p.stream.iters, 30);
    assert_eq!(p.world_structure.tectonic_energy, 0.85);
}

// ---------------------------------------------------------------------------
// The civ group (`LARGE_ITEM_RULINGS.md`, owner 2026-08-31)
// ---------------------------------------------------------------------------

/// Protects: the civ rows' defaults staying the reference's own constants at BOTH the parity
/// baseline (`WorldParams::defaults`) and the app boundary (`params::defaults`); moving a
/// literal at either end turns it red.
///
/// **The mutation guard for every constant the civ group introduced.**
///
/// Each of these seven defaults is a value read out of the reference, and
/// three of them (`seed_thresh`, `seed_suppress_div`, `factions`) used to be
/// literals inside `compute_civilisation` with no test on them at all. Moving
/// a literal into a parameter is only safe if the parameter's *default* is
/// still the literal — this is the assertion that says so, and it fails if
/// anyone edits either end.
///
/// Cited, not remembered: `SETTLE_SEED_THRESH=0.42` is reference line 6415;
/// `Math.max(6,(GW/22)|0)` is reference line 25360; `CIV_FACTIONS`' literal
/// (reference 14568) has 7 entries, "Unclaimed" plus 6; and the four flags'
/// defaults are reference lines 6441-6444.
#[test]
fn the_civ_group_defaults_are_the_references_own_constants() {
    // Both ends: the parity baseline *and* the shipped app boundary. The
    // reference constants below must agree at both. The group's two ruled
    // divergences, `merge_ways` (Ruling EU item 1) and `river_front` (Ruling
    // EX), are asserted after the loop at
    // each end separately -- and
    // `exactly_the_ruled_divergences_ship_at_the_app_boundary` independently
    // fails if another one ever appears without a ruling.
    for (label, c) in [
        ("parity baseline", cartalith_engine::WorldParams::defaults(0, 0, 0).civ),
        ("app boundary", params::defaults().civ),
    ] {
        assert!(!c.villages, "{label}: _civVillages is OFF by default (reference 6444)");
        assert!(!c.metropolis, "{label}: _civMetropolis is OFF by default (reference 6442)");
        assert_eq!(c.recovery_phase, 0, "{label}: _civRecoveryPhase 0 = Stable (reference 6443)");
        assert_eq!(c.base_ag_tech, 1, "{label}: every faction starts at traditionalAgrarian, index 1 (reference _civFactionAgTech)");
        assert!(!c.biome_k, "{label}: _biomeK is 0 by default (reference 6441)");
        assert_eq!(c.factions, 6, "{label}: CIV_FACTIONS.length-1 (reference 14568)");
        assert_eq!(c.seed_thresh, 0.42, "{label}: SETTLE_SEED_THRESH (reference 6415)");
        assert_eq!(c.seed_suppress_div, 22.0, "{label}: the GW/22 in reference 25360");
        assert!(!c.fixed_counts, "{label}: every count input blank (reference 1393-1399 placeholder \"auto\")");
        assert_eq!(c.want_counts(), None, "{label}: no wantCounts");
    }
    // Ruling EU item 1 (2026-11-12): shared road trunks, on in the app only.
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.merge_ways, "the reference has no trunk pass");
    assert!(params::defaults().civ.merge_ways, "new worlds merge their roads (Ruling EU item 1)");
    // Ruling EX (2026-11-14): the river frontage term, on in the app only.
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.river_front, "the reference has no frontage term");
    assert!(params::defaults().civ.river_front, "new worlds put river towns on their river (Ruling EX)");
    // Ruling FF items 5 and 6 (2026-11-15): the map's rivers for siting and
    // roads, and the harbour badge only with sea in the town box; app only.
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.map_rivers, "the reference rebuilds its river network");
    assert!(params::defaults().civ.map_rivers, "new worlds site towns and roads on the map's rivers (Ruling FF item 5)");
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.harbour_box, "the reference badges on the radius alone");
    assert!(params::defaults().civ.harbour_box, "new worlds badge harbours only with sea in the box (Ruling FF item 6)");
    // Ruling FI (2026-11-16): port candidates nudged to the shore, and every
    // drawn river crossing charged; app only.
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.port_shore, "the reference does not nudge ports");
    assert!(params::defaults().civ.port_shore, "new worlds put port towns on the shore (Ruling FI items 1 and 3)");
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.map_crossings, "the reference gates crossings on flow");
    assert!(params::defaults().civ.map_crossings, "new worlds charge every drawn river crossing (Ruling FI item 2)");
    // Ruling FK item 2 (2026-11-16): ports within about 4 km of the ocean; app only.
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.port_reach, "the reference badges ports within its own radius");
    assert!(params::defaults().civ.port_reach, "new worlds badge ports within about 4 km (Ruling FK item 2)");
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.planner_dominant_biome, "the reference names a merged stage for the survivor's biome");
    assert!(params::defaults().civ.planner_dominant_biome, "the app names a planner stage for its main biome (F33)");
    // Ruling FO item 1 (2026-11-16): a founding year per settlement; app only.
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.founding_year, "the reference has no founding year");
    assert!(params::defaults().civ.founding_year, "new worlds give settlements a founding year (Ruling FO item 1)");
    // Ruling GK item 1 (2026-11-22): unclaimed settlements keep their own garrison; app only.
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.loose_garrisons, "MM-6 gives an unclaimed place none");
    assert!(params::defaults().civ.loose_garrisons, "new worlds give unclaimed settlements their own garrison (Ruling GK)");
    // Ruling GO (2026-11-22): borders follow terrain at 0.6 in the app, not at all at the boundary.
    assert_eq!(cartalith_engine::WorldParams::defaults(0, 0, 0).civ.border_friction, 0.0, "the §7b territory");
    assert_eq!(params::defaults().civ.border_friction, 0.6, "new worlds' borders follow terrain (Ruling GO, research Q7)");
    // F26 / Ruling GL (2026-11-22): city-states and spheres of influence; app only.
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).civ.city_states, "the reference has no city-states");
    assert!(params::defaults().civ.city_states, "new worlds show city-states and their spheres (Ruling GL)");
}

/// Protects: the civ group being twenty-one contiguous `civ.`-keyed rows that `groups()` lists,
/// that `set` reaches and types correctly, and that clamp at their floors (factions >= 1,
/// recovery_phase 0..=4).
///
/// The group is reachable, typed as the shell expects, and reported as its
/// own dialog section — the second half of the ruling, asserted rather than
/// eyeballed. Fourteen rows: the seven the ruling added (a group of four
/// would be the old `WorldGen` flags renamed, which is not what was ruled),
/// `wantCounts`' flag and its five counts, plus `civ.garrison_exposure_scale`
/// (Ruling AZ, folded in from a standalone `WorldGen` field), plus
/// `civ.merge_ways` (Ruling EU item 1, 2026-11-12), plus `civ.base_ag_tech` (New World's base technology, 2026-11-13),
/// plus `civ.river_front` (Ruling EX, 2026-11-14), plus `civ.map_rivers` and
/// `civ.harbour_box` (Ruling FF items 5 and 6, 2026-11-15), plus `civ.port_shore`
/// and `civ.map_crossings` (Ruling FI, 2026-11-16), plus `civ.port_reach`
/// (Ruling FK item 2, 2026-11-16), plus `civ.founding_year` (Ruling FO item 1, 2026-11-16), plus
/// `civ.planner_dominant_biome` (owner finding F33, 2026-11-21), plus
/// `civ.loose_garrisons` (Ruling GK item 1, 2026-11-22), plus `civ.city_states` (F26 / Ruling GL, 2026-11-22),
/// plus `civ.jp_river_current_im` (Ruling IM, 2026-11-30), plus `civ.jp_hull_table_io` (Ruling IP, 2026-11-30).
#[test]
fn the_civ_group_is_a_real_contiguous_group_of_twenty_five() {
    let rows: Vec<&params::ParamSpec> = params::PARAMS.iter().filter(|s| s.group == "civ").collect();
    assert_eq!(rows.len(), 38, "the civ group is thirty-eight rows"); // 37 until `civ.crater_keep_out` (R1.5 C-12, 2026-12-27); 36 until `civ.rock_column` (R1.5 SW-2, 2026-12-23); 35 until `civ.jp_river_reading_ki` (Ruling KI, 2026-12-13); 34 until `civ.river_ports` (Ruling JZ, 2026-12-12); 33 until `civ.jp_hull_pax_io` (Ruling IP follow-up, 2026-12-07); 32 until `civ.jp_hull_table_io` (Ruling IP, 2026-11-30); 31 until `civ.jp_river_current_im` (Ruling IM, 2026-11-30); 30 until `civ.bank_sites` (Ruling HG, 2026-11-22); 29 until `civ.city_states` (F26, 2026-11-22); 28 until `civ.junction_settlements` (F27, 2026-11-22); 27 until `civ.border_friction` (2026-11-22); 25 until `civ.sea_lanes` and `civ.site_map_terms` (2026-11-22)
    assert!(params::groups().contains(&"civ"), "the GUI builds its sections from groups()");
    assert!(
        rows.iter().all(|s| s.key.starts_with("civ.")),
        "every civ row is keyed under civ., so `invalidates`' prefix rule covers all of them"
    );

    let mut p = params::defaults();
    assert_eq!(params::set(&mut p, "civ.villages", Value::Bool(true)), Outcome::Applied);
    assert_eq!(params::set(&mut p, "civ.factions", Value::Num(9.0)), Outcome::Applied);
    assert_eq!(params::set(&mut p, "civ.seed_thresh", Value::Num(0.55)), Outcome::Applied);
    assert!(p.civ.villages);
    assert_eq!(p.civ.factions, 9);
    assert_eq!(p.civ.seed_thresh, 0.55);

    // Ruling HK boundary: zero factions is a valid world (the floor is 0), and -1 clamps to it.
    // MUTATION: the row's `min` back to 1.0 clamps the 0.
    assert_eq!(params::set(&mut p, "civ.factions", Value::Num(0.0)), Outcome::Applied);
    assert_eq!(p.civ.factions, 0);
    assert_eq!(params::set(&mut p, "civ.factions", Value::Num(-1.0)), Outcome::Clamped);
    assert_eq!(p.civ.factions, 0);
    // And the recovery phase keeps the reference's own 0..=4 clamp
    // (`Math.max(0,Math.min(4,rp.value|0))`, reference 26643).
    assert_eq!(params::set(&mut p, "civ.recovery_phase", Value::Num(9.0)), Outcome::Clamped);
    assert_eq!(p.civ.recovery_phase, 4);
    // The base technology level indexes the six-row `AG_TECH_LEVELS` table, so it clamps to 0..=5 at both ends and
    // rounds a dropdown's near-integer rather than rejecting it.
    assert_eq!(params::set(&mut p, "civ.base_ag_tech", Value::Num(9.0)), Outcome::Clamped);
    assert_eq!(p.civ.base_ag_tech, 5);
    assert_eq!(params::set(&mut p, "civ.base_ag_tech", Value::Num(-2.0)), Outcome::Clamped);
    assert_eq!(p.civ.base_ag_tech, 0);
    assert_eq!(params::set(&mut p, "civ.base_ag_tech", Value::Num(3.0000001)), Outcome::Clamped, "rounded, and reported as adjusted");
    assert_eq!(p.civ.base_ag_tech, 3);
    assert_eq!(cartalith_civ::roster::AG_TECH_LEVELS.len(), 6, "the row's 0..=5 range is the table's length");
}

/// Protects: every civ row (bar `civ.garrison_exposure_scale`) invalidating `Climate`, so a civ
/// dial makes the civ layer stale and costs no hydrology pass.
///
/// Every civ row makes the civ layer stale and costs no climate pass — the
/// same contract `river_density` has, for the same reason (`Climate`'s only
/// consumer is `civ`). Without this, moving a civ dial would either promise a
/// recompute that applies nothing (`Hydrology`) or silently promise nothing
/// at all (`None`), and the five re-entrant `#[func]`s would have no way to
/// tell the shell they are worth pressing.
///
/// **Except `civ.garrison_exposure_scale` and `civ.loose_garrisons`** (Ruling GK), which `compute_civilisation`
/// does not read at all -- `civ_military_bridge.rs`'s garrison computation
/// reads it fresh every time, never through a cached stage -- so it is
/// excluded here and covered instead by `generation_time_only_parameters_
/// mark_nothing`.
#[test]
fn every_civ_row_marks_civ_stale_and_nothing_else() {
    for s in params::PARAMS.iter().filter(|s| s.group == "civ" && s.key != "civ.garrison_exposure_scale" && s.key != "civ.loose_garrisons" && s.key != "civ.city_states") {
        assert_eq!(
            params::invalidates(s.key),
            Some(PipelineStage::Climate),
            "{} must mark Climate, whose only consumer is civ",
            s.key
        );
    }
    let mut g = cartalith_engine::staleness::pipeline_stage_graph(4);
    g.mark_changed_tiles(PipelineStage::Climate.id(), 0..4, "param:civ.seed_thresh");
    assert!(g.any_stale(PipelineStage::Civ.id()), "a civ dial must make the civ layer stale");
    assert!(!g.any_stale(PipelineStage::Hydrology.id()), "and must not cost a hydrology pass");
}

/// Protects: the baked-atlas world key excluding exactly the civ rows (and including every
/// other row), with a civ dial moved to its far end leaving the key unchanged while the save
/// state still changes.
///
/// A baked terrain atlas must survive a civ dial moving, and every other row
/// must still reach the key.
///
/// `bake_bridge`'s rule is "every parameter that changes what a baked tile
/// would contain"; the civ group changes none, so hashing it would throw away
/// a 2048² atlas because somebody ticked "seed villages". Derived from the
/// group rather than a key list on both sides, so this fails if the exclusion
/// and the table ever stop agreeing.
#[test]
fn no_civ_row_reaches_the_world_key_and_every_other_row_does() {
    let d = params::defaults();
    let key = params::world_key_state(&d);
    let native = key[params::NATIVE_PARAMS_KEY].as_object().expect("native block");
    for s in params::PARAMS {
        assert_eq!(
            native.contains_key(s.key),
            s.group != "civ",
            "{} is {} the world key",
            s.key,
            if s.group == "civ" { "wrongly in" } else { "missing from" }
        );
    }

    // And it is the *value*, not just the key list, that must not move: a
    // world with every civ dial at the far end of its range hashes the same
    // as the default one.
    let mut moved = params::defaults();
    for s in params::PARAMS.iter().filter(|s| s.group == "civ") {
        let far = match params::get(&moved, s.key).unwrap() {
            Value::Bool(b) => Value::Bool(!b),
            Value::Num(n) => Value::Num(if (n - s.min).abs() > (s.max - n).abs() { s.min } else { s.max }),
        };
        assert_ne!(params::set(&mut moved, s.key, far), Outcome::Rejected, "{}", s.key);
    }
    assert_ne!(moved.civ, d.civ, "the fixture must actually differ");
    assert_eq!(params::world_key_state(&moved), key, "a civ dial must not re-key the atlas");
    // The save, by contrast, must carry them — this is an exclusion from one
    // hash, not from persistence.
    assert_ne!(params::save_state(&moved), params::save_state(&d), "a civ dial must still be saved");
}

/// Protects: `use_gpu` and the raw World-Structure and planet knobs staying exposed rows that
/// `set` can apply (`GUI_FEATURE_PARITY_SCOPE.md` Category 1).
///
/// `use_gpu` and the five raw World-Structure knobs are the two items
/// `GUI_FEATURE_PARITY_SCOPE.md` Category 1 names as real-but-unreachable.
#[test]
fn parity_audit_category_one_items_are_reachable() {
    let mut p = params::defaults();
    assert!(!p.use_gpu);
    assert_eq!(params::set(&mut p, "use_gpu", Value::Bool(true)), Outcome::Applied);
    assert!(p.use_gpu);

    for k in [
        "world_structure.enabled",
        "world_structure.continentality",
        "world_structure.fragmentation",
        "world_structure.tectonic_energy",
        "world_structure.ocean_depth",
        "world_structure.hotspot_density",
        "planet.g",
        "planet.rotation_hours",
        "planet.axial_tilt_deg",
    ] {
        assert!(params::spec(k).is_some(), "{k} must be an exposed parameter");
    }
}

// ---------------------------------------------------------------------------
// The save round trip (`SAVEFILE_COMPAT.md`, FI-01)
// ---------------------------------------------------------------------------

/// Protects: every `PARAMS` row appearing in the save's native block and having a `JS_PATHS`
/// decision, so a new parameter cannot silently stop being written to a save.
///
/// The drift guard `JS_PATHS` needs, since it is a second table rather than
/// a column on `ParamSpec`: a parameter added to `PARAMS` without a decision
/// recorded here would silently stop being written to the reference half of
/// a save.
#[test]
fn every_param_has_a_reference_path_decision() {
    let state = params::save_state(&params::defaults());
    let native = state[params::NATIVE_PARAMS_KEY].as_object().expect("the native block must be an object");
    for s in params::PARAMS {
        assert!(native.contains_key(s.key), "{} is missing from the save's native block", s.key);
        assert!(
            params::reference_path(s.key).is_some(),
            "{} has no JS_PATHS row -- add its reference `state` path, or \"\" if the reference has none",
            s.key
        );
    }
    assert_eq!(native.len(), params::PARAMS.len(), "the native block must be exactly the table");
}

/// Protects: a save of a table with every row moved off its default restoring to exactly the
/// same `WorldParams`, with every row applied.
///
/// The actual bar for a save file: a non-default world's parameters must
/// come back byte-identical, not approximately. Every row is moved off its
/// default first — a table where half the rows never changed would pass a
/// round-trip test that a broken writer also passes.
#[test]
fn a_fully_non_default_table_round_trips_exactly() {
    let mut original = params::defaults();
    for s in params::PARAMS {
        let moved = match params::get(&original, s.key).unwrap() {
            Value::Bool(b) => Value::Bool(!b),
            // The far end of the range from wherever the default sits, so
            // every row genuinely moves.
            Value::Num(n) => Value::Num(if (n - s.min).abs() > (s.max - n).abs() { s.min } else { s.max }),
        };
        assert_ne!(params::set(&mut original, s.key, moved), Outcome::Rejected, "{} rejected its own bound", s.key);
    }
    assert_ne!(original, params::defaults(), "the fixture must actually differ from the defaults");

    let state = params::save_state(&original);
    let mut restored = params::defaults();
    let applied = params::apply_saved_state(&mut restored, &state);

    assert_eq!(applied, params::PARAMS.len(), "every parameter should have been applied");
    // All but R1.5's fixes, which no save turns off (`params::R15_FIXES`).
    params::settle_fixes(&mut original, params::R15_FIXES);
    assert_eq!(restored, original, "a saved world's parameters must restore exactly");
}

/// Protects: the reference half of a save using the HTML app's own names and types (renamed
/// key `blurR`, JSON integers for int rows, `windMode` as "manual"/"auto") with no port-only
/// key leaking into it.
///
/// The reference half is what makes the file reopenable in the HTML app.
/// Spot-checks the three shapes that differ from a straight name copy: a
/// renamed key, the int/float distinction, and the one type-changing
/// mapping (`wind_manual` -> `climate.windMode`).
#[test]
fn the_reference_half_uses_the_reference_vocabulary() {
    let mut p = params::defaults();
    params::set(&mut p, "tect.blur_r", Value::Num(21.0));
    params::set(&mut p, "tect.plates", Value::Num(9.0));
    params::set(&mut p, "climate.lat_n", Value::Num(61.0));
    params::set(&mut p, "climate.wind_manual", Value::Bool(true));
    let state = params::save_state(&p);

    assert_eq!(state["tect"]["blurR"], 21.0);
    assert!(state["tect"].get("blur_r").is_none(), "the port's own key must not leak into the reference half");
    // An int parameter is a JSON integer, not `9.0` -- the reference's own
    // sliders and labels read these directly.
    assert_eq!(state["tect"]["plates"], 9);
    assert!(state["tect"]["plates"].is_i64());
    assert_eq!(state["climate"]["latN"], 61.0);
    assert_eq!(state["climate"]["windMode"], "manual");

    params::set(&mut p, "climate.wind_manual", Value::Bool(false));
    assert_eq!(params::save_state(&p)["climate"]["windMode"], "auto");
}

/// Protects: the saved `tect` block carrying every key of the reference's own `tect` literal that
/// `loadZip()` does not backfill, since its shallow merge replaces the block outright.
///
/// `loadZip()` merges `state` shallowly, so a nested block written here
/// replaces the reference's own default block outright. `tect` is the one
/// block that is both mandatory (the seed lives in it) and unshimmed, so it
/// must be written whole.
#[test]
fn the_tect_block_is_complete_enough_for_a_shallow_merge() {
    let state = params::save_state(&params::defaults());
    let tect = state["tect"].as_object().expect("tect must be written");
    // Every key of the reference's own `tect` literal (reference HTML line
    // 2264) that `loadZip()` does NOT backfill. The four it does backfill
    // -- tectonicGraph, foldIntensity, trenchDepth, faultBlock -- are this
    // port's known gap and are deliberately absent.
    for key in [
        "plates", "vel", "warp", "blurR", "alpha", "beta", "age", "ridged", "lloyd", "flexure", "hetero", "resist",
        "dynamicLithology",
    ] {
        assert!(tect.contains_key(key), "tect.{key} must be written or the reference app loses its default");
    }
}

/// Protects: the save omitting `state.erosion` (a partial block would replace the reference's
/// whole one) while the two erosion values this port owns still round-trip in the native half.
///
/// `state.erosion` is the documented omission (see `params.rs`'s own note):
/// unshimmed by `loadZip()` and only 2/16 keys modelled here, so writing it
/// partially would be worse than not writing it.
#[test]
fn the_unshimmed_erosion_block_is_not_written_partially() {
    let state = params::save_state(&params::defaults());
    assert!(state.get("erosion").is_none(), "a partial erosion block would replace the reference's whole one");
    // ...but the two values this port does own still round-trip, via the
    // native half.
    let native = &state[params::NATIVE_PARAMS_KEY];
    assert!(native.get("passes.diffuse_d").is_some());
    assert!(native.get("passes.diffuse_passes").is_some());
}

/// Protects: Ruling BW item 4 (2026-10-10). A save with the `integrate_drainage`
/// key ABSENT (written before the row existed, or a reference-app export) now
/// reloads with it ON (rivers visibly change on load -- accepted by the owner;
/// previously this test pinned OFF). A key PRESENT -- true or an explicit
/// false -- is honoured exactly, so "no value" is never confused with false,
/// and a save then load round trip is stable. Mutate the default line in
/// `apply_saved_state` back to false and the first assertion goes red; make it
/// override the key and the explicit-false assertion goes red.
#[test]
fn a_save_without_integrated_drainage_reloads_with_it_on() {
    assert!(params::defaults().integrate_drainage, "the shipped app generates with it on");

    // Absent key, starting from a session value of false so the migration (not
    // the starting value) must be what turns it on.
    let mut p = params::defaults();
    p.integrate_drainage = false;
    let n = params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 20.0}}));
    assert_eq!(n, 1);
    assert!(p.integrate_drainage, "an old save (key absent) loads with integrated drainage on");

    // Present and true stays true; present and explicitly false stays false.
    for on in [true, false] {
        let state = serde_json::json!({params::NATIVE_PARAMS_KEY: {"integrate_drainage": on}});
        let mut q = params::defaults();
        q.integrate_drainage = !on;
        params::apply_saved_state(&mut q, &state);
        assert_eq!(q.integrate_drainage, on, "an explicit saved {on} must survive load");
    }

    // Written with it, both ways round.
    for on in [true, false] {
        let mut src = params::defaults();
        src.integrate_drainage = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["integrate_drainage"], serde_json::json!(on));
        let mut back = params::defaults();
        back.integrate_drainage = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.integrate_drainage, on);
    }
}

/// Protects: a save lacking the v2.57 plate-base blur key reloading with the blur OFF (its
/// world was generated before the row existed), while a saved true/false round-trips.
///
/// The v2.57 plate-base blur (`RC_ENGINE_CHANGES.md` §6i) takes the same
/// shape: every save written before the row existed, and every reference-app
/// export, was generated at the old 0.35 blur, so its parameters must
/// regenerate that coastline rather than today's.
#[test]
fn a_save_without_the_v2_57_blur_reloads_without_it() {
    assert!(params::defaults().tect.narrow_plate_base_blur, "the shipped app generates with it on");

    let mut p = params::defaults();
    let n = params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 20.0}}));
    assert_eq!(n, 1);
    assert!(!p.tect.narrow_plate_base_blur, "a pre-existing save must not silently gain the v2.57 blur");

    for on in [true, false] {
        let mut src = params::defaults();
        src.tect.narrow_plate_base_blur = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["tect.narrow_plate_base_blur"], serde_json::json!(on));
        let mut back = params::defaults();
        back.tect.narrow_plate_base_blur = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.tect.narrow_plate_base_blur, on);
    }
}

/// Protects: a save lacking the `climate.rain_bspline` key reloading with the reference's
/// bilinear rain up-sample (Ruling CM, 2026-10-18), while a saved true/false round-trips.
///
/// Every project saved before the ruling was generated with bilinear rain, so a regenerate from
/// its parameters must reproduce that rain (and the rivers and biomes downstream of it) rather
/// than gain the B-spline silently. The fixture's native block is the shape a pre-ruling save
/// wrote: every row of the table except the new one (`save_state` of the old app defaults with
/// the key removed), not an empty object (`MISTAKES.md`, "Write a backward-compatibility test").
#[test]
fn a_save_without_the_rain_bspline_key_reloads_bilinear() {
    assert!(params::defaults().climate.rain_bspline, "the shipped app generates with it on");

    let mut old = params::defaults();
    old.climate.rain_bspline = false;
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("climate.rain_bspline").is_some(), "save_state writes the key");
    let rows = native.len();
    let mut p = params::defaults();
    let n = params::apply_saved_state(&mut p, &state);
    assert_eq!(n, rows, "every other row of a pre-ruling save still applies");
    assert!(!p.climate.rain_bspline, "a pre-existing save must not silently gain the B-spline rain");
    assert_eq!(p, old, "a pre-ruling save reloads as the world it was saved as");

    for on in [true, false] {
        let mut src = params::defaults();
        src.climate.rain_bspline = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["climate.rain_bspline"], serde_json::json!(on));
        let mut back = params::defaults();
        back.climate.rain_bspline = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.climate.rain_bspline, on);
    }
}

/// Protects: Ruling CU item 1's load rule -- a save written before `tect.orogen_relief` existed
/// reloads with the term OFF (its belts were generated smooth), every other row of it still
/// applies, and the key round-trips both ways once written.
///
/// The fixture's native block is the shape a pre-ruling save wrote: every row of the table
/// except the new one (`save_state` of the pre-ruling app defaults with the key removed), not an
/// empty object (`MISTAKES.md`, "Write a backward-compatibility test").
#[test]
fn a_save_without_the_orogen_relief_key_reloads_without_it() {
    assert!(params::defaults().tect.orogen_relief, "the shipped app generates with it on");

    let mut old = params::defaults();
    old.tect.orogen_relief = false;
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("tect.orogen_relief").is_some(), "save_state writes the key");
    let rows = native.len();
    let mut p = params::defaults();
    let n = params::apply_saved_state(&mut p, &state);
    assert_eq!(n, rows, "every other row of a pre-ruling save still applies");
    assert!(!p.tect.orogen_relief, "a pre-existing save must not silently gain ridged ranges");
    assert_eq!(p, old, "a pre-ruling save reloads as the world it was saved as");

    for on in [true, false] {
        let mut src = params::defaults();
        src.tect.orogen_relief = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["tect.orogen_relief"], serde_json::json!(on));
        let mut back = params::defaults();
        back.tect.orogen_relief = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.tect.orogen_relief, on);
    }
}

/// Protects: Ruling DB item 2's load rule -- a save written before `volc.lava_bench` existed
/// reloads without benches (its coasts were generated without them), every other row still
/// applies, and the key round-trips both ways. The fixture is a pre-ruling app save.
#[test]
fn a_save_without_the_lava_bench_key_reloads_without_benches() {
    assert!(params::defaults().volc.lava_bench, "the shipped app generates with it on");
    let mut old = params::defaults();
    old.volc.lava_bench = false;
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("volc.lava_bench").is_some(), "save_state writes the key");
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of a pre-ruling save still applies");
    assert_eq!(p, old, "a pre-ruling save reloads as the world it was saved as");
    for on in [true, false] {
        let mut src = params::defaults();
        src.volc.lava_bench = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["volc.lava_bench"], serde_json::json!(on));
        let mut back = params::defaults();
        back.volc.lava_bench = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.volc.lava_bench, on);
    }
}

/// Protects: VA-6's load rule (Rulings DG and DJ) -- a save written before
/// the five kind keys (`volc.kind_dome`, `kind_maar`, `kind_caldera`,
/// `kind_supervolcano`, `kind_flood_basalt`) reloads with all five off (its
/// volcanoes were generated without them), every other row still applies,
/// and each key round-trips both ways with the others held opposite. The
/// fixture is a pre-VA-6 app save.
#[test]
fn a_save_without_the_va6_kind_keys_reloads_without_domes_or_maars() {
    const KEYS: [&str; 5] = ["volc.kind_dome", "volc.kind_maar", "volc.kind_caldera", "volc.kind_supervolcano", "volc.kind_flood_basalt"];
    /// The five VA-6 volcano-kind switches of `p`, in the order of `KEYS`.
    fn get(p: &cartalith_engine::WorldParams) -> [bool; 5] {
        [p.volc.kind_dome, p.volc.kind_maar, p.volc.kind_caldera, p.volc.kind_supervolcano, p.volc.kind_flood_basalt]
    }
    /// Sets the five VA-6 volcano-kind switches of `p` from `v`, in the order of `KEYS`.
    fn set(p: &mut cartalith_engine::WorldParams, v: [bool; 5]) {
        p.volc.kind_dome = v[0];
        p.volc.kind_maar = v[1];
        p.volc.kind_caldera = v[2];
        p.volc.kind_supervolcano = v[3];
        p.volc.kind_flood_basalt = v[4];
    }
    let app = params::defaults();
    assert_eq!(get(&app), [true; 5], "the shipped app generates all five kinds (Rulings DG, DJ)");
    let mut old = params::defaults();
    set(&mut old, [false; 5]);
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    for key in KEYS {
        assert!(native.remove(key).is_some(), "save_state writes {key}");
    }
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of a pre-VA-6 save still applies");
    assert_eq!(p, old, "a pre-VA-6 save reloads as the world it was saved as");
    for on in [true, false] {
        for (k, key) in KEYS.iter().enumerate() {
            let mut v = [!on; 5];
            v[k] = on;
            let mut src = params::defaults();
            set(&mut src, v);
            let state = params::save_state(&src);
            assert_eq!(state[params::NATIVE_PARAMS_KEY][*key], serde_json::json!(on));
            let mut back = params::defaults();
            set(&mut back, v.map(|b| !b));
            params::apply_saved_state(&mut back, &state);
            assert_eq!(get(&back), v, "{key} {on}");
        }
    }
}

/// Protects: Ruling DB item 3's load rule -- a save written before `tect.high_ceiling` existed
/// reloads with the top at 1 (its summits were generated under it), every other row of it still
/// applies, and the key round-trips both ways once written. The fixture is a pre-ruling app save
/// (every row but the new one), not an empty block.
#[test]
fn a_save_without_the_high_ceiling_key_reloads_with_the_old_top() {
    assert!(params::defaults().tect.high_ceiling, "the shipped app generates with it on");
    let mut old = params::defaults();
    old.tect.high_ceiling = false;
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("tect.high_ceiling").is_some(), "save_state writes the key");
    let rows = native.len();
    let mut p = params::defaults();
    let n = params::apply_saved_state(&mut p, &state);
    assert_eq!(n, rows, "every other row of a pre-ruling save still applies");
    assert!(!p.tect.high_ceiling, "a pre-existing save must not silently gain the higher top");
    assert_eq!(p, old, "a pre-ruling save reloads as the world it was saved as");
    for on in [true, false] {
        let mut src = params::defaults();
        src.tect.high_ceiling = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["tect.high_ceiling"], serde_json::json!(on));
        let mut back = params::defaults();
        back.tect.high_ceiling = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.tect.high_ceiling, on);
    }
}

/// Protects: a save lacking `volc.dry_active_craters` reloading with its active craters as they
/// were generated (owner Ruling CX item 6, 2026-10-24), while a saved true/false round-trips.
/// The fixture is a real pre-ruling shape: `save_state` of the old app defaults with the key
/// removed.
#[test]
fn a_save_without_the_dry_craters_key_reloads_without_it() {
    assert!(params::defaults().volc.dry_active_craters, "the shipped app generates with it on");
    let mut old = params::defaults();
    old.volc.dry_active_craters = false;
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("volc.dry_active_craters").is_some(), "save_state writes the key");
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of a pre-ruling save still applies");
    assert_eq!(p, old, "a pre-ruling save reloads as the world it was saved as");
    for on in [true, false] {
        let mut src = params::defaults();
        src.volc.dry_active_craters = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["volc.dry_active_craters"], serde_json::json!(on));
        let mut back = params::defaults();
        back.volc.dry_active_craters = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.volc.dry_active_craters, on);
    }
}

/// Protects: a save lacking `volc.cinder_grid_law` reloading without the grid-aware cinder law
/// (owner Ruling CX item 4, 2026-10-24), while a saved true/false round-trips. The fixture is
/// a real pre-ruling shape: `save_state` of the old app defaults with the key removed.
#[test]
fn a_save_without_the_cinder_law_key_reloads_without_it() {
    assert!(params::defaults().volc.cinder_grid_law, "the shipped app generates with it on");
    let mut old = params::defaults();
    old.volc.cinder_grid_law = false;
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("volc.cinder_grid_law").is_some(), "save_state writes the key");
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of a pre-ruling save still applies");
    assert_eq!(p, old, "a pre-ruling save reloads as the world it was saved as");
    for on in [true, false] {
        let mut src = params::defaults();
        src.volc.cinder_grid_law = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["volc.cinder_grid_law"], serde_json::json!(on));
        let mut back = params::defaults();
        back.volc.cinder_grid_law = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.volc.cinder_grid_law, on);
    }
}

/// Protects: Ruling ET's save rule: a save that carries `lake_balance: true` reloads with it
/// on, and a save without the key (every save before 2026-11-12) reloads with it OFF, so its
/// world keeps the rain-test lakes it was made with, while every other row still applies.
#[test]
fn a_save_without_the_lake_balance_key_reloads_with_it_off() {
    assert!(params::defaults().lake_balance, "the shipped app generates with it on");
    let mut state = params::save_state(&params::defaults());
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert_eq!(native.get("lake_balance"), Some(&serde_json::json!(true)), "a new save records the switch");
    let mut p = params::defaults();
    p.lake_balance = false;
    params::apply_saved_state(&mut p, &state);
    assert!(p.lake_balance, "a save that says on reloads on");
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("lake_balance").is_some());
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of an older save still applies");
    assert!(!p.lake_balance, "an older save keeps its rain-test lakes");
}

/// Protects: Ruling EU item 1's save rule: a save that carries `civ.merge_ways: true` reloads
/// with it on, and a save without the key (every save before 2026-11-12) reloads with it OFF, so
/// a Recompute or Generate roads on that world rebuilds the network it was saved with, while
/// every other row still applies.
#[test]
fn a_save_without_the_merge_ways_key_reloads_with_it_off() {
    assert!(params::defaults().civ.merge_ways, "the shipped app generates with it on");
    let mut state = params::save_state(&params::defaults());
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert_eq!(native.get("civ.merge_ways"), Some(&serde_json::json!(true)), "a new save records the switch");
    let mut p = params::defaults();
    p.civ.merge_ways = false;
    params::apply_saved_state(&mut p, &state);
    assert!(p.civ.merge_ways, "a save that says on reloads on");
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("civ.merge_ways").is_some());
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of an older save still applies");
    assert!(!p.civ.merge_ways, "an older save keeps the network it was built with");
}

/// Protects: Ruling EX's save rule (2026-11-14): a save that carries `civ.river_front: true`
/// reloads with it on, and a save without the key (every save before 2026-11-14) reloads with it
/// OFF, so regenerating that world places its towns where they were, while every other row still
/// applies. Literals, so a flipped default is caught.
#[test]
fn a_save_without_the_river_front_key_reloads_with_it_off() {
    assert!(params::defaults().civ.river_front, "the shipped app generates with it on");
    let mut state = params::save_state(&params::defaults());
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert_eq!(native.get("civ.river_front"), Some(&serde_json::json!(true)), "a new save records the switch");
    let mut p = params::defaults();
    p.civ.river_front = false;
    params::apply_saved_state(&mut p, &state);
    assert!(p.civ.river_front, "a save that says on reloads on");
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("civ.river_front").is_some());
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of an older save still applies");
    assert!(!p.civ.river_front, "an older save keeps the placements it was made with");
}

/// Protects: owner Ruling EW item 1's switch (2026-11-14): the town wall hug is ON in the app's
/// parameters and OFF in the parity baseline (literals, so a flipped default is caught); a new
/// save records it; a save that says on reloads on; a save without the key (every save before
/// the ruling) reloads with it OFF, so its walls are drawn as they were, while every other row
/// still applies; and it is read fresh (marks no pipeline stage stale, regenerates live).
#[test]
fn the_wall_hug_is_on_in_the_app_off_in_parity_and_a_save_without_it_loads_off() {
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).urban_wall_hug, "the reference has no wall hug");
    assert!(params::defaults().urban_wall_hug, "new worlds hug their town walls (Ruling EW item 1)");
    let mut state = params::save_state(&params::defaults());
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert_eq!(native.get("urban_wall_hug"), Some(&serde_json::json!(true)), "a new save records the switch");
    let mut p = params::defaults();
    p.urban_wall_hug = false;
    params::apply_saved_state(&mut p, &state);
    assert!(p.urban_wall_hug, "a save that says on reloads on");
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("urban_wall_hug").is_some());
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of an older save still applies");
    assert!(!p.urban_wall_hug, "an older save keeps the walls it was drawn with");
    // Read when a town is laid out, never by a generation stage.
    assert_eq!(params::invalidates("urban_wall_hug"), None);
}

/// Protects: Ruling EX's follow-up (c) switch (2026-11-15): river towns read from the map's
/// rivers is ON in the app's parameters and OFF in the parity baseline (literals, so a flipped
/// default is caught); a new save records it; a save that says on reloads on; a save without the
/// key (every save before the change) reloads with it OFF, so a reopened world calls its river
/// towns as it did, while every other row still applies; and it is read fresh (no stage stale).
#[test]
fn the_map_river_kind_is_on_in_the_app_off_in_parity_and_a_save_without_it_loads_off() {
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).urban_river_kind_map, "the reference reads flow cells");
    assert!(params::defaults().urban_river_kind_map, "new worlds read the map's rivers (Ruling EX follow-up (c))");
    let mut state = params::save_state(&params::defaults());
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert_eq!(native.get("urban_river_kind_map"), Some(&serde_json::json!(true)), "a new save records the switch");
    let mut p = params::defaults();
    p.urban_river_kind_map = false;
    params::apply_saved_state(&mut p, &state);
    assert!(p.urban_river_kind_map, "a save that says on reloads on");
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("urban_river_kind_map").is_some());
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of an older save still applies");
    assert!(!p.urban_river_kind_map, "an older save keeps the river towns it had");
    assert_eq!(params::invalidates("urban_river_kind_map"), None);
}

/// Protects: RR-T1's switch: ON in the app, OFF in the parity baseline (literals), a new save records
/// it, and a save without the key (every save before the change) reloads OFF.
#[test]
fn the_town_river_curve_is_on_in_the_app_off_in_parity_and_a_save_without_it_loads_off() {
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).urban_river_smooth);
    assert!(params::defaults().urban_river_smooth);
    let mut state = params::save_state(&params::defaults());
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert_eq!(native.get("urban_river_smooth"), Some(&serde_json::json!(true)));
    assert!(native.remove("urban_river_smooth").is_some());
    let mut p = params::defaults();
    params::apply_saved_state(&mut p, &state);
    assert!(!p.urban_river_smooth, "an older save keeps the raw trace");
}

/// Protects: the riverbank switch (2026-11-15, under Ruling EX's follow-ups): a river town
/// building to its bank is ON in the app's parameters and OFF in the parity baseline (literals,
/// so a flipped default is caught); a new save records it; a save that says on reloads on; a
/// save without the key (every save before the change) reloads with it OFF, so a reopened world
/// draws its river towns as they were, while every other row still applies; and it is read fresh.
#[test]
fn the_riverbank_is_on_in_the_app_off_in_parity_and_a_save_without_it_loads_off() {
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).urban_riverbank, "the reference counts the half-width twice");
    assert!(params::defaults().urban_riverbank, "new worlds build river towns to the bank");
    let mut state = params::save_state(&params::defaults());
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert_eq!(native.get("urban_riverbank"), Some(&serde_json::json!(true)), "a new save records the switch");
    let mut p = params::defaults();
    p.urban_riverbank = false;
    params::apply_saved_state(&mut p, &state);
    assert!(p.urban_riverbank, "a save that says on reloads on");
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("urban_riverbank").is_some());
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of an older save still applies");
    assert!(!p.urban_riverbank, "an older save keeps the river towns it drew");
    assert_eq!(params::invalidates("urban_riverbank"), None);
}

/// Protects: a save lacking `volc.morphometry`, or carrying it `false`, reloading without
/// VA-5's morphometry (owner Ruling CX item 1, 2026-10-24).
#[test]
fn a_save_without_the_morphometry_key_reloads_without_it() {
    // Owner Ruling CX item 1's save rule. The app now generates
    // with VA-5's morphometry on, and a project saved before VA-5 (no key)
    // or between VA-5 and the ruling (the key, `false`) was generated with
    // the reference cone sizes, so both must regenerate as they were saved.
    // The fixture is a real pre-VA-5 shape: `save_state` of the old app
    // defaults with the key removed (`MISTAKES.md`, "Write a
    // backward-compatibility test").
    assert!(params::defaults().volc.morphometry, "the shipped app generates with it on");

    let mut old = params::defaults();
    old.volc.morphometry = false;
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert_eq!(native.get("volc.morphometry"), Some(&serde_json::json!(false)), "a save between VA-5 and the ruling wrote false");
    let mut p = params::defaults();
    params::apply_saved_state(&mut p, &state);
    assert_eq!(p, old, "a save between VA-5 and the ruling reloads with the morphometry off");
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("volc.morphometry").is_some());
    let rows = native.len();
    let mut p = params::defaults();
    assert_eq!(params::apply_saved_state(&mut p, &state), rows, "every other row of a pre-VA-5 save still applies");
    assert!(!p.volc.morphometry, "a pre-existing save must not silently gain the morphometry");
    assert_eq!(p, old, "a pre-VA-5 save reloads as the world it was saved as");
}

/// Protects: a save lacking the `volc.fill_edifice_pits` key reloading with the pits unfilled
/// (Ruling CO, 2026-10-18), while a saved true/false round-trips.
///
/// Every project saved before the ruling was generated without the fill, so a regenerate from
/// its parameters must reproduce its small volcano lakes rather than drain them silently. The
/// fixture's native block is the shape a pre-ruling save wrote: every row of the table except
/// the new one (`save_state` of the old app defaults with the key removed), not an empty object
/// (`MISTAKES.md`, "Write a backward-compatibility test").
#[test]
fn a_save_without_the_fill_edifice_pits_key_reloads_unfilled() {
    assert!(params::defaults().volc.fill_edifice_pits, "the shipped app generates with it on");

    let mut old = params::defaults();
    old.volc.fill_edifice_pits = false;
    let mut state = params::save_state(&old);
    let native = state[params::NATIVE_PARAMS_KEY].as_object_mut().expect("native block");
    assert!(native.remove("volc.fill_edifice_pits").is_some(), "save_state writes the key");
    let rows = native.len();
    let mut p = params::defaults();
    let n = params::apply_saved_state(&mut p, &state);
    assert_eq!(n, rows, "every other row of a pre-ruling save still applies");
    assert!(!p.volc.fill_edifice_pits, "a pre-existing save must not silently gain the pit fill");
    assert_eq!(p, old, "a pre-ruling save reloads as the world it was saved as");

    for on in [true, false] {
        let mut src = params::defaults();
        src.volc.fill_edifice_pits = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["volc.fill_edifice_pits"], serde_json::json!(on));
        let mut back = params::defaults();
        back.volc.fill_edifice_pits = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.volc.fill_edifice_pits, on);
    }
}

/// Protects: a save lacking the `passes.glacial` key reloading with the pass OFF (owner Ruling
/// AU), while a saved true/false round-trips.
///
/// The glacial pass (owner Ruling AU) takes the same shape again: the
/// reference never runs `glacialKernel` inside generation, and every save this
/// port wrote since `1f7c295` carries the key, so a save without it is a world
/// generated without the pass.
#[test]
fn a_save_without_the_glacial_key_reloads_without_the_pass() {
    assert!(params::defaults().passes.glacial, "the shipped app generates with it on");

    let mut p = params::defaults();
    let n = params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 20.0}}));
    assert_eq!(n, 1);
    assert!(!p.passes.glacial, "a save without the key must not silently gain the glacial pass");

    for on in [true, false] {
        let mut src = params::defaults();
        src.passes.glacial = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["passes.glacial"], serde_json::json!(on));
        let mut back = params::defaults();
        back.passes.glacial = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.passes.glacial, on);
    }
}

/// Protects: a save lacking `geology_processes` reloading with it OFF even when the session had
/// it on, while a saved true/false round-trips.
///
/// GF-2's switch (`GEOLOGY_FIRST_SCOPE.md` §5.6): a save without the key
/// reloads with the processes off even when the session had them on -- the
/// world was generated before they existed -- and a save with it round-trips
/// either value. The session is forced on first, because the shipped default
/// is already off and a test starting there could not fail.
#[test]
fn a_save_without_the_geology_processes_key_reloads_with_them_off() {
    let mut p = params::defaults();
    p.geology_processes = true;
    params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 20.0}}));
    assert!(!p.geology_processes, "a save without the key must not silently gain rock-reading processes");
    for on in [true, false] {
        let mut src = params::defaults();
        src.geology_processes = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["geology_processes"], serde_json::json!(on));
        let mut back = params::defaults();
        back.geology_processes = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.geology_processes, on);
    }
}

/// Protects: a save lacking `relief_model` reloading with it OFF even when the session had it
/// on, while a saved true/false round-trips (GF-11, `GEOLOGY_FIRST_SCOPE.md` §4.16: "a save
/// without the key reloads off"). The session is forced on first, because the shipped default is
/// already off and a test starting there could not fail.
#[test]
fn a_save_without_the_relief_model_key_reloads_with_it_off() {
    let mut p = params::defaults();
    p.relief_model = true;
    params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 20.0}}));
    assert!(!p.relief_model, "a save without the key must not silently gain construction");
    for on in [true, false] {
        let mut src = params::defaults();
        src.relief_model = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["relief_model"], serde_json::json!(on));
        let mut back = params::defaults();
        back.relief_model = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.relief_model, on);
    }
}

/// Protects: a save lacking `geology_karst` reloading with it OFF even when the session had it
/// on, while a saved true/false round-trips (GF-5, `GEOLOGY_FIRST_SCOPE.md` §4.6; the same rule
/// as `relief_model`), and the switch shipping ON in the app since Ruling IU item 1 (2026-12-05). The
/// session is forced on (the shipped default) before the keyless load, so the load alone must turn it off.
#[test]
fn a_save_without_the_geology_karst_key_reloads_with_it_off() {
    assert!(params::defaults().geology_karst, "GF-5's karst switch ships on in the app (Ruling IU item 1)");
    let mut p = params::defaults();
    p.geology_karst = true;
    params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 20.0}}));
    assert!(!p.geology_karst, "a save without the key must not silently gain karst");
    for on in [true, false] {
        let mut src = params::defaults();
        src.geology_karst = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["geology_karst"], serde_json::json!(on));
        let mut back = params::defaults();
        back.geology_karst = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.geology_karst, on);
    }
}

/// Protects: a save lacking `geology_carve` reloading with it OFF even when the session had it
/// on, while a saved true/false round-trips (GF-6, `GEOLOGY_FIRST_SCOPE.md` §4.7; the same rule
/// as `geology_karst`), and the switch shipping ON in the app since Ruling IU item 1 (2026-12-05). The
/// session is forced on (the shipped default) before the keyless load, so the load alone must turn it off.
#[test]
fn a_save_without_the_geology_carve_key_reloads_with_it_off() {
    assert!(params::defaults().geology_carve, "GF-6's carve switch ships on in the app (Ruling IU item 1)");
    let mut p = params::defaults();
    p.geology_carve = true;
    params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 20.0}}));
    assert!(!p.geology_carve, "a save without the key must not silently gain the rock-dependent carve");
    for on in [true, false] {
        let mut src = params::defaults();
        src.geology_carve = on;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["geology_carve"], serde_json::json!(on));
        let mut back = params::defaults();
        back.geology_carve = !on;
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.geology_carve, on);
    }
}

/// Protects: a save lacking `geo.age` reloading at the identity age 1.0 even when the session
/// held another, a saved age round-tripping, and the row clamping to 0.25..=4.0.
///
/// GF-7's clock (`GEOLOGY_FIRST_SCOPE.md` §2.6, §4.12): a save without
/// `geo.age` reloads at 1.0 even when the session held another age -- the
/// world was generated before the clock, and 1.0 reproduces its counts -- and
/// a save with it round-trips; the row clamps to 0.25..4.0 like any GUI write.
/// The session is moved off 1.0 first, so the test could fail.
#[test]
fn a_save_without_the_geo_age_key_reloads_at_age_one() {
    let mut p = params::defaults();
    p.geo_age = 3.0;
    params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 20.0}}));
    assert_eq!(p.geo_age, 1.0, "a save without the key predates the clock");
    for age in [0.25, 2.35, 4.0] {
        let mut src = params::defaults();
        src.geo_age = age;
        let state = params::save_state(&src);
        assert_eq!(state[params::NATIVE_PARAMS_KEY]["geo.age"], serde_json::json!(age));
        let mut back = params::defaults();
        params::apply_saved_state(&mut back, &state);
        assert_eq!(back.geo_age, age);
    }
    let mut q = params::defaults();
    assert_eq!(params::set(&mut q, "geo.age", Value::Num(9.0)), Outcome::Clamped);
    assert_eq!(q.geo_age, 4.0);
    assert_eq!(params::set(&mut q, "geo.age", Value::Num(0.1)), Outcome::Clamped);
    assert_eq!(q.geo_age, 0.25);
}

/// Protects: the shipped `passes.glacial` default being live: with it on, the heights of a small
/// default world differ from the same world with it off, and stay inside 0..=1.
///
/// The glacial default is not a dead flag: at the shipped defaults it carves
/// the world. Same guard as the volcanism test below, for the one divergence
/// that test leaves on in both worlds.
///
/// Since Ruling IQ item 1 (`passes.glacial_ela`, 2026-12-01) the snowline is the latitude's equilibrium-line altitude
/// in metres, so the default 55-5° band of this 4 000 m world (whose cold summits sit under the 3-5 km tropical and
/// mid-latitude ELA) forms no ice at all, which is the point of the ruling. The probe therefore sits the region at
/// 75-45° (ELA 0-2 900 m), where the pass must still carve.
#[test]
fn the_glacial_default_carves_a_default_world() {
    let mut app = params::defaults();
    app.gw = 128;
    app.gh = 82;
    app.tect.seed = 2026;
    app.climate.lat_n = 75.0;
    app.climate.lat_s = 45.0;
    let mut off = app.clone();
    off.passes.glacial = false;

    let a = cartalith_engine::generate_terrain(&app);
    let b = cartalith_engine::generate_terrain(&off);
    assert_eq!(a.field.len(), 128 * 82, "the probe generated nothing");
    let moved = a.field.iter().zip(b.field.iter()).filter(|(x, y)| x != y).count();
    println!("glacial default: {moved} of {} cells differ from the same world without it", a.field.len());
    assert!(moved > 0, "the shipped glacial default changed nothing -- the flag is dead");
    // The app's range is 0..`orogen::high_ceiling_top(sea)` under Ruling DB
    // item 3's higher world ceiling (above 1 only where a summit stands).
    let top = cartalith_terrain::orogen::high_ceiling_top(a.sea_level) as f32;
    assert!(a.field.iter().all(|&v| (0.0..=top).contains(&v)), "height escaped [0, {top}]");
}

/// Protects: `apply_saved_state` never panicking or half-applying on a reference export (no
/// native block), an unknown key, a wrong-typed value or an out-of-range value, and counting
/// only what it applied.
///
/// A save from a future version, a hand-edited one, or a genuine HTML-app
/// export must never panic or half-apply — the three shapes that can arrive.
#[test]
fn a_state_this_port_does_not_recognise_is_survivable() {
    let mut p = params::defaults();
    // A real HTML export: no native block at all. It leaves the table at its
    // defaults -- except the v2.57 blur, the glacial pass and the geology
    // model and processes, which a world that never recorded them was generated
    // without (`a_save_without_the_v2_57_blur_reloads_without_it`,
    // `a_save_without_the_glacial_key_reloads_without_the_pass`,
    // `a_save_without_the_geology_processes_key_reloads_with_them_off`).
    assert_eq!(params::apply_saved_state(&mut p, &serde_json::json!({"tect": {"seed": 1, "plates": 30}})), 0);
    let mut expect = params::defaults();
    // integrate_drainage stays at its default (on): Ruling BW item 4 made an
    // absent key load ON, which equals the default
    // (`a_save_without_integrated_drainage_reloads_with_it_on`).
    expect.tect.narrow_plate_base_blur = false;
    expect.passes.glacial = false;
    // And the geology model (Ruling BH): a save without the key predates it.
    expect.geology_model = false;
    expect.geology_processes = false;
    // And the rain up-sample (Ruling CM): a reference export's rain is bilinear
    // (`a_save_without_the_rain_bspline_key_reloads_bilinear`).
    expect.climate.rain_bspline = false;
    // And the edifice pit fill (Ruling CO): a reference export never filled
    // (`a_save_without_the_fill_edifice_pits_key_reloads_unfilled`).
    expect.volc.fill_edifice_pits = false;
    // And the orogen relief term (Ruling CU item 1): a reference export's belts
    // are smooth (`a_save_without_the_orogen_relief_key_reloads_without_it`).
    expect.tect.orogen_relief = false;
    // And VA-5's morphometry (Ruling CX item 1): a reference export's cones
    // are the reference sizes
    // (`a_save_without_the_morphometry_key_reloads_without_it`).
    expect.volc.morphometry = false;
    // And the cinder law (Ruling CX item 4), the same way.
    expect.volc.cinder_grid_law = false;
    // And the dry active craters (Ruling CX item 6), the same way.
    expect.volc.dry_active_craters = false;
    // And the higher world ceiling (Ruling DB item 3), the same way
    // (`a_save_without_the_high_ceiling_key_reloads_with_the_old_top`).
    expect.tect.high_ceiling = false;
    // And Ruling DB item 2's lava benches, the same way.
    expect.volc.lava_bench = false;
    // And VA-6's domes and maars, the same way; and Ruling DJ's three.
    expect.volc.kind_dome = false;
    expect.volc.kind_maar = false;
    expect.volc.kind_caldera = false;
    expect.volc.kind_supervolcano = false;
    expect.volc.kind_flood_basalt = false;
    // And Ruling ER's rough routing: a save without the key was routed D8.
    expect.rough_routing = false;
    // And F28's ws_tect_editable: a save without the key overrode plates and drift at generate time.
    expect.ws_tect_editable = false;
    // And Ruling EV's basin routing: a save without the key filled breadth-first.
    expect.basin_routing = false;
    // And Ruling ET's lake balance: a save without the key kept its rain-test lakes.
    expect.lake_balance = false;
    // And Ruling JN's inflow fill: a save without the key balanced its lakes with the second `LAKE_DEPTH` margin.
    expect.lake_inflow_fill = false;
    // And Ruling JQ item 4's glacier snowline: a save without the key drew its ice from the share of the peak.
    expect.glacier_ela_draw = false;
    // And Ruling EU item 1's shared trunks: a save without the key keeps its roads.
    expect.civ.merge_ways = false;
    // And Ruling EW item 1's wall hug: a save without the key kept the reference's walls.
    expect.urban_wall_hug = false;
    // And Ruling EX's river frontage: a save without the key placed its towns without it.
    expect.civ.river_front = false;
    // And Ruling EX follow-up (c): a save without the key called its river towns from flow cells.
    expect.urban_river_kind_map = false;
    // And the riverbank (2026-11-15): a save without the key drew its river towns set back.
    expect.urban_riverbank = false;
    // And the street villages (Ruling FE item 2): a save without the key drew small-town villages.
    expect.urban_street_village = false;
    // And the market square (judgement change 6): a save without the key drew the one-size square.
    expect.urban_market_scale = false;
    // And the market on its roads' bank (the 483920 #4 row): a save without the key took the first dry ring point.
    expect.urban_market_road_bank = false;
    // And Ruling GB's two (the water-clipped growth disc, the bridge search): a save without the keys drew the reference's.
    expect.urban_growth_water_widen = false;
    expect.urban_town_bridge_search = false;
    // And Ruling HS's setback: a save without the keys placed its markets with none.
    expect.urban_coastal_setback = false;
    expect.urban_floodplain_setback = false;
    // And TL-5: a save without the key laid its towns out from unrounded inputs.
    expect.urban_snap_inputs = false;
    // And CS-3, Ruling IX: a save without the key placed its towns without this rule.
    expect.urban_landing = false;
    // And Ruling IX point 3: a save without the key placed its towns without this rule.
    expect.urban_coarse_terrace = false;
    // And Ruling IX point 2: a save without the key placed its towns without this rule.
    expect.urban_sheltered_surge = false;
    // And Ruling IY item 2: a save without the key placed its towns without this rule.
    expect.urban_coast_any_sea = false;
    // And Ruling IZ item 2: a save without the key laid its harbours without this rule.
    expect.urban_harbour_reach = false;
    // And the town census reds (2026-12-06): a save without the key placed its towns without this rule.
    expect.urban_water_cuts = false;
    // And Ruling JB: a save without the key placed its towns without this rule.
    expect.urban_water_edges = false;
    // And 2026-12-07 (the 532187 #4 row): a save without the key bound its confluence towns without this rule.
    expect.urban_junction_nearest = false;
    // And Ruling JA: a save without the keys laid its harbours without these rules.
    expect.urban_sea_quay = false;
    expect.urban_port_near_market = false;
    // And Ruling IM: a save without the key made its journeys with the banded river factor.
    expect.civ.jp_river_current_im = false;
    // And Ruling IP: a save without the key made its journeys with the reference's hull table.
    expect.civ.jp_hull_table_io = false;
    // And the Ruling IP follow-up: a save without the key made its journeys with a hold that counts no people.
    expect.civ.jp_hull_pax_io = false;
    // And Ruling KI: a save without the key made its journeys with Ruling IO's slope reading.
    expect.civ.jp_river_reading_ki = false;
    // And RR-T1's river curve: a save without the key drew the raw trace.
    expect.urban_river_smooth = false;
    // And Ruling FZ's names for the unnamed kinds: a save without the key named none.
    expect.name_unnamed_kinds = false;
    // And Ruling IT item 2's line labels: a save without the key drew neither river names nor label candidates.
    expect.labels_follow_lines = false;
    // And Ruling IW's raised cultural landmark kinds: a save without the key generated none of them.
    expect.landmark_cultural_kinds = false;
    // And Ruling IW Q7's belief-read pilgrims: a save without the key counted a pilgrimage site's towns by faction.
    expect.landmark_pilgrim_belief = false;
    // And Ruling FF items 5 and 6: a save without the keys sited on the rebuilt
    // river network and badged harbours on the radius alone.
    expect.civ.map_rivers = false;
    expect.civ.harbour_box = false;
    // And Ruling FI: a save without the keys placed its ports without the
    // shore nudge and priced crossings with the reference's flow gate.
    expect.civ.port_shore = false;
    expect.civ.map_crossings = false;
    // And Ruling FK: a save without the keys drew its harbour towns round a
    // box-centre market and badged ports within the reference's radius.
    expect.urban_harbour_front = false;
    expect.civ.port_reach = false;
    // And F33: a save without the key planned stages under the reference's naming.
    expect.civ.planner_dominant_biome = false;
    // And findings F16/F39/F36: a save without the keys drew its lanes pair by pair and ranked sites without the terms.
    expect.civ.sea_lanes = false;
    // And Ruling JZ: a save without the key gave river towns no sea route.
    expect.civ.river_ports = false;
    expect.civ.site_map_terms = false;
    // And finding F27 / Ruling GL: a save without the key founded no junction hamlets.
    expect.civ.junction_settlements = false;
    expect.civ.bank_sites = false;
    // And Ruling FO item 1: a save without the key has no founding years.
    expect.civ.founding_year = false;
    // And Ruling GK: a save without the key read its unclaimed places with no garrison.
    expect.civ.loose_garrisons = false;
    // And F26 / Ruling GL: a save without the key showed no city-states.
    expect.civ.city_states = false;
    // And Ruling GL / F29: a save without the key kept its stored peak_m as typed.
    expect.peak_auto = false;
    // And Ruling IE: a save without the key had Ruling IC item 8's peak law and cones up to twice the peak.
    expect.peak_earth = false;
    // And Ruling IH: a save without the key had the substrate's linear land heights.
    expect.hypsometry_earth = false;
    // And Ruling II: a save without the key had Ruling IH's remap (basins flattened, the belt's own skirt).
    expect.hypsometry_ii = false;
    // And Ruling IJ: a save without the key had the parameters' own sea-level climate base.
    expect.hypsometry_climate = false;
    // And Ruling IL: a save without the key had Ruling IH's full remap.
    expect.hypsometry_il = false;
    // And Ruling KI: a save without the key had Ruling IL's lift unbounded.
    expect.hypsometry_ki = false;
    // And Ruling KQ (d): a save without the key was fitted over its whole land, protected or not.
    expect.hypsometry_kq = false;
    // And Ruling IN item 3: a save without the key read its armies with the levy as it was.
    expect.improved_agrarian_levy = false;
    // Ruling GO: a save without the key swept its territory over the road cost.
    expect.civ.border_friction = 0.0;
    // And Ruling FN: a save without the key laid its river towns out in the
    // reference's box.
    expect.urban_river_stretch = false;
    // And F28: a reference export derives plates and drift at generate time.
    expect.ws_tect_editable = false;
    // And Ruling IB: a save without the key laid its towns without parallel streets.
    expect.urban_parallel_streets = false;
    // And Ruling IQ: a save without the keys had the snowline as a share of the peak and the regular gully lattice.
    expect.passes.glacial_ela = false;
    expect.tect.orogen_gully_irregular = false;
    // And the multi-ridge port (2026-12-13): a save without the key traced its margins with the raw neighbour count.
    expect.tect.boundary_crossing_number = false;
    // And BR-1 (Ruling KC D1): a save without the key laid its plates out in the map's own rectangle.
    expect.tect.planet_window = false;
    // And BR-2 (Rulings KC D2 and KE): a save without the key stamped its belts in grid cells.
    expect.tect.belt_zones = false;
    // And BR-3 and LB-3 (2026-12-14): a save without the key drew its belts without folds.
    expect.tect.belt_folds = false;
    // And the causal belt pipeline (Rulings KK and KM, 2026-12-14): a save without the key built its belts as stacked
    // effects.
    expect.tect.belt_causal = false;
    // And the causal pipeline's thrust sheets (Ruling LA (e), 2026-12-20): a save without the key drew no sheets.
    expect.tect.belt_sheets = false;
    // And the causal pipeline's rock types (CB-7, Ruling LA (r), 2026-12-20): a save without the key cut rock-blind.
    expect.tect.belt_rock = false;
    // And Ruling CO item 2: a save without the key had the 4-cell gully law.
    expect.volc.gully_by_kind = false;
    // And Ruling IU item 1: a save without the keys had no karst and rock-blind valley widths.
    expect.geology_karst = false;
    expect.geology_carve = false;
    // And Ruling IU item 4: a save without the key stamped every scoria cone.
    expect.volc.cinder_floor_cull = false;
    // And the "Volcano leftovers" row (2026-12-13): a save without the keys had the elliptical caldera and the
    // eight-bearing maar sites.
    expect.volc.super_scalloped_rim = false;
    expect.volc.maar_water_sites = false;
    assert_eq!(p, expect, "a reference export must leave the table at its defaults");

    // Unknown keys, wrong types, and out-of-range values side by side.
    let applied = params::apply_saved_state(
        &mut p,
        &serde_json::json!({params::NATIVE_PARAMS_KEY: {
            "tect.plates": 999.0,          // clamped, and counted
            "tect.ridged": "yes",          // wrong type -- skipped
            "not.a.parameter": 3,          // unknown -- skipped
            "climate.lat_n": 12.0,
        }}),
    );
    assert_eq!(applied, 2);
    assert_eq!(p.tect.plates, 40, "an out-of-range value is clamped, as it is from the GUI");
    assert_eq!(p.climate.lat_n, 12.0);
    assert!(p.tect.ridged, "a wrong-typed entry must leave the default alone");
}

/// Protects: `params::LOADS_WHEN_ABSENT`, the one list `apply_saved_state` writes for a key a save does
/// not carry and `restore_new_world_rules` reads (owner Ruling EV, 2026-11-13): every row names a real
/// parameter and its value applies exactly (a typo'd key, or a value the setter clamps, would load the
/// wrong thing in silence); the rules a New World puts back are exactly its boolean rows, never a
/// setting; and Ruling EV's own row: a save without `basin_routing` loads it off (its world filled
/// breadth-first), one carrying it keeps it. Deleting the `basin_routing` row, or typing its key wrong,
/// fails here.
#[test]
fn every_absent_row_is_a_parameter_and_applies_exactly() {
    for &(key, v) in params::LOADS_WHEN_ABSENT {
        assert!(params::spec(key).is_some(), "{key} is not a parameter");
        let mut p = params::defaults();
        assert_eq!(params::set(&mut p, key, v), params::Outcome::Applied, "{key} must apply unclamped");
        assert_eq!(params::get(&p, key), Some(v), "{key} must read back exactly");
    }
    let mut p = params::defaults();
    params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"tect.plates": 30.0}}));
    assert!(!p.basin_routing, "a save without the key: breadth-first, as its world was routed");
    let mut p = params::defaults();
    params::apply_saved_state(&mut p, &serde_json::json!({params::NATIVE_PARAMS_KEY: {"basin_routing": true}}));
    assert!(p.basin_routing, "a save carrying the key keeps it");
    for k in ["basin_routing", "rough_routing", "lake_balance", "civ.merge_ways", "passes.glacial", "volc.kind_dome"] {
        assert!(params::is_new_world_rule(k), "{k} is a generation rule");
    }
    for k in ["geo.age", "civ.garrison_exposure_scale", "river_density", "tect.plates", "not.a.parameter"] {
        assert!(!params::is_new_world_rule(k), "{k} is not a generation rule a New World puts back");
    }
}

/// Protects: Ruling HP's "a world reopens as it was made": `use_gpu` is written by `save_state` and
/// restored by `apply_saved_state`, so a world saved on the GPU path reopens on it (and one saved on
/// the CPU stays there) whatever the boot default is. The default is `false` literally.
#[test]
fn use_gpu_round_trips_through_a_save_and_defaults_off() {
    assert!(!params::defaults().use_gpu, "the parameter table's default is the CPU path");
    for want in [true, false] {
        let mut p = params::defaults();
        p.use_gpu = want;
        let state = params::save_state(&p);
        let mut q = params::defaults();
        q.use_gpu = !want;
        params::apply_saved_state(&mut q, &state);
        assert_eq!(q.use_gpu, want, "a save made with use_gpu {want} reopens with it");
    }
}

/// Protects: the other half of Ruling HP, "one seed gives one world": a New World is made on the path the user chose for this
/// device, or on the processor when they chose nothing, never on the path of the project that was open before it. The GPU was
/// the PC's default until 2026-11-23, so any project from before then would otherwise pass it on.
/// MUTATION: `restore_new_world_rules` without `DEVICE_CHOICE`; red.
#[test]
fn a_new_world_takes_the_users_gpu_choice_not_the_opened_projects() {
    let opened = |gpu: bool| {
        let mut saved = params::defaults();
        saved.use_gpu = gpu;
        let mut p = params::defaults();
        params::apply_saved_state(&mut p, &params::save_state(&saved));
        p
    };
    let chosen = |on: bool| move |k: &str| (k == "use_gpu").then_some(Value::Bool(on));
    let mut p = opened(true);
    assert_eq!(params::restore_new_world_rules(&mut p, &|_| None), ["use_gpu"], "and says so, for the notice and the undo");
    assert!(!p.use_gpu, "nothing chosen: the processor");
    let mut p = opened(false);
    params::restore_new_world_rules(&mut p, &chosen(true));
    assert!(p.use_gpu, "chosen on, though the project was made without");
    let mut p = opened(true);
    assert!(params::restore_new_world_rules(&mut p, &chosen(true)).is_empty(), "nothing to change");
    assert!(params::is_new_world_rule("use_gpu"), "so a toggle is recorded and a failed run is undone");
}

// ===========================================================================
// SG-03: the per-parameter -> stage invalidation table
// ===========================================================================

use cartalith_engine::staleness::PipelineStage;
use cartalith_engine::{WorldParams, WorldState};

/// Protects: the set of fields where `params::defaults` differs from the parity baseline
/// `WorldParams::defaults` being exactly the ruled divergences: each one asserted on, and
/// neutralising them makes the two equal, so an unruled divergence fails here.
///
/// **The divergence roster, enumerated rather than described.**
///
/// `params::defaults` is where `DECISIONS.md`'s rulings turn on, and
/// `WorldParams::defaults` is the ~28 golden suites' parity baseline. Which
/// fields differ is therefore load-bearing in *both* directions: a divergence
/// that quietly stopped shipping is a reverted owner ruling, and one that
/// quietly appeared in `WorldParams::defaults` instead would break sixteen
/// `cartalith-civ` suites. Listing them here makes either failure loud.
///
/// Nine today: `crater.physical_model` (§7l) and the two volcano flags
/// (§7l-ii, owner ruling 1), all 2026-09-02; `integrate_drainage`
/// (owner-authorised 2026-09-22, `RC_ENGINE_CHANGES.md` §6g/§6k);
/// `tect.narrow_plate_base_blur` (source v2.57, `RC_ENGINE_CHANGES.md` §6i --
/// registered by `DECISIONS.md` §7n, carried under Ruling AP, 2026-09-24);
/// `passes.glacial` (owner Ruling AU, 2026-09-24, `LOD_DETAIL_SCOPE.md`
/// question 3); `geology_model` (Ruling BH, `GEOLOGY_FIRST_SCOPE.md` §6.1);
/// `climate.rain_bspline` (Ruling CM, 2026-10-18,
/// `TERRAIN_STREAK_SPIKE_2026-10-18.md` variant (a)); and
/// `volc.fill_edifice_pits` (Ruling CO, 2026-10-18,
/// `EDIFICE_AND_STREAKS_2026-10-18.md` variant (c-late)). (The count above is
/// stale: the body asserts twenty, the later ones being Ruling CU item 1's
/// orogen relief, Ruling CX items 1, 4 and 6, Ruling DB items 3 and 2's
/// `tect.high_ceiling` and `volc.lava_bench`, VA-6's `volc.kind_dome`, and
/// owner Ruling DJ's `volc.kind_caldera`, `kind_maar`, `kind_supervolcano`
/// and `kind_flood_basalt`; and the twenty-first, Ruling ER's
/// `rough_routing`; the twenty-second, Ruling ET's `lake_balance`; the
/// twenty-third, Ruling EU item 1's `civ.merge_ways`; the twenty-fourth,
/// Ruling EV's `basin_routing`; the twenty-fifth, Ruling EW item 1's
/// `urban_wall_hug`; the twenty-sixth, Ruling EX's `civ.river_front`; then
/// `urban_river_kind_map` and, 2026-11-15, `urban_riverbank`, Ruling FE
/// item 2's `urban_street_village` and the town judgement's change 6,
/// `urban_market_scale`; Ruling FF's and FI's four civ switches; and, 2026-11-16,
/// Ruling FK's `urban_harbour_front` and `civ.port_reach`, and Ruling FN's
/// `urban_river_stretch`, a prototype fixed under Ruling FQ the same day and
/// switched on in the app by Ruling FS, 2026-11-17.)
#[test]
fn exactly_the_ruled_divergences_ship_at_the_app_boundary() {
    let app = params::defaults();
    let parity = WorldParams::defaults(0, 0, 0);

    assert!(app.crater.physical_model && !parity.crater.physical_model, "DECISIONS.md §7l");
    assert!(app.volc.exclude_transform && !parity.volc.exclude_transform, "§7l-ii ruling 1");
    assert!(app.volc.edifice_model && !parity.volc.edifice_model, "§7l-ii ruling 1");
    assert!(app.integrate_drainage && !parity.integrate_drainage, "integrated drainage, owner 2026-09-22");
    assert!(
        app.tect.narrow_plate_base_blur && !parity.tect.narrow_plate_base_blur,
        "v2.57 plate-base blur, RC_ENGINE_CHANGES.md §6i"
    );
    assert!(app.passes.glacial && !parity.passes.glacial, "glacial pass on for new worlds, Ruling AU");
    assert!(app.geology_model && !parity.geology_model, "geology-first model, Ruling BH (GEOLOGY_FIRST_SCOPE.md §6.1)");
    assert!(app.climate.rain_bspline && !parity.climate.rain_bspline, "B-spline rain up-sample, Ruling CM");
    assert!(app.volc.fill_edifice_pits && !parity.volc.fill_edifice_pits, "edifice flank-pit fill, Ruling CO");
    assert!(app.tect.orogen_relief && !parity.tect.orogen_relief, "orogen relief, Ruling CU item 1");
    assert!(app.volc.morphometry && !parity.volc.morphometry, "volcano morphometry (VA-5), Ruling CX item 1");
    assert!(app.volc.cinder_grid_law && !parity.volc.cinder_grid_law, "grid-aware cinder law, Ruling CX item 4");
    assert!(app.volc.dry_active_craters && !parity.volc.dry_active_craters, "dry active craters, Ruling CX item 6");
    assert!(app.tect.high_ceiling && !parity.tect.high_ceiling, "higher world ceiling, Ruling DB item 3");
    assert!(app.volc.lava_bench && !parity.volc.lava_bench, "lava benches, Ruling DB item 2");
    assert!(app.volc.kind_dome && !parity.volc.kind_dome, "lava domes, VA-6");
    // Owner Ruling DJ (2026-10-25): the caldera age rule, the maar, the
    // supervolcano and the render-only flood basalt.
    assert!(app.volc.kind_caldera && !parity.volc.kind_caldera, "VA-6 calderas, Ruling DJ item 1");
    assert!(app.volc.kind_maar && !parity.volc.kind_maar, "VA-6 maars, Ruling DJ item 2");
    assert!(app.volc.kind_supervolcano && !parity.volc.kind_supervolcano, "VA-6 supervolcano, Ruling DJ item 3");
    assert!(app.volc.kind_flood_basalt && !parity.volc.kind_flood_basalt, "VA-6 flood basalt, Ruling DJ item 4");
    assert!(!app.volc.kinds_force_rare && !parity.volc.kinds_force_rare, "measurement only");
    assert!(app.rough_routing && !parity.rough_routing, "rough routing for new worlds, Ruling ER");
    assert!(app.ws_tect_editable && !parity.ws_tect_editable, "plates and drift editable under World Structure, F28");
    assert!(app.lake_balance && !parity.lake_balance, "lake water balance for new worlds, Ruling ET");
    assert!(app.lake_inflow_fill && !parity.lake_inflow_fill, "a pool fills as far as its inflow pays, Ruling JN (2026-12-07)");
    assert!(app.glacier_ela_draw && !parity.glacier_ela_draw, "drawn glaciers and glacial features at the snowline in metres, Ruling JQ item 4 (2026-12-08)");
    assert!(app.civ.merge_ways && !parity.civ.merge_ways, "shared road trunks for new worlds, Ruling EU item 1");
    assert!(app.basin_routing && !parity.basin_routing, "basin routing for new worlds, Ruling EV");
    assert!(app.urban_wall_hug && !parity.urban_wall_hug, "town walls hug the built-up area for new worlds, Ruling EW item 1");
    assert!(app.civ.river_front && !parity.civ.river_front, "river towns sit on their river for new worlds, Ruling EX");
    assert!(app.urban_river_kind_map && !parity.urban_river_kind_map, "river towns read the map's rivers, Ruling EX follow-up (c)");
    assert!(app.urban_riverbank && !parity.urban_riverbank, "river towns build to the bank, 2026-11-15 under Ruling EX");
    assert!(app.urban_street_village && !parity.urban_street_village, "villages line their roads, Ruling FE item 2");
    assert!(app.urban_market_scale && !parity.urban_market_scale, "the market square is sized with the town, judgement change 6");
    assert!(app.urban_harbour_front && !parity.urban_harbour_front, "harbour towns are built to their water, Ruling FK item 1");
    assert!(app.civ.port_reach && !parity.civ.port_reach, "ports only within about 4 km of the ocean, Ruling FK item 2");
    assert!(app.civ.river_ports && !parity.civ.river_ports, "river towns near a mouth take sea routes in the app only, Ruling JZ");
    assert!(app.civ.founding_year && !parity.civ.founding_year, "settlements carry a founding year in the app only, Ruling FO item 1");
    assert!(app.urban_river_stretch && !parity.urban_river_stretch, "river towns stretch along their river for new worlds, Ruling FS");
    // Protects Ruling FE item 3's prototype being OFF at BOTH boundaries until
    // the owner rules (not the usual on-in-the-app split).
    assert!(!app.urban_burgage && !parity.urban_burgage, "deep burgage plots are a prototype, off in the app too");
    assert!(app.urban_parallel_streets && !parity.urban_parallel_streets, "parallel streets are on for new worlds since Ruling IB (PS-7, 2026-11-28)");
    assert!(app.urban_market_road_bank && !parity.urban_market_road_bank, "a river town's market on its roads' bank, the 483920 #4 row (2026-11-17)");
    assert!(
        app.urban_growth_water_widen && !parity.urban_growth_water_widen && app.urban_town_bridge_search && !parity.urban_town_bridge_search,
        "Ruling GB (2026-11-17): the widened growth disc and the bridge search are on in the app, off at the parity boundary"
    );
    assert!(
        app.urban_coastal_setback && !parity.urban_coastal_setback && app.urban_floodplain_setback && !parity.urban_floodplain_setback,
        "Ruling HS (2026-11-23): the coastal and floodplain setback are on in the app, off at the parity boundary"
    );
    assert!(app.improved_agrarian_levy && !parity.improved_agrarian_levy, "Ruling IN item 3 (2026-11-30): the bracket-3 levy bonus is on in the app, off at the parity boundary");
    assert!(
        app.civ.jp_river_current_im && !parity.civ.jp_river_current_im,
        "Ruling IM (2026-11-30): new journeys read the river current as a speed in the app, the banded factor at the parity boundary"
    );
    assert!(
        app.civ.jp_hull_table_io && !parity.civ.jp_hull_table_io,
        "Ruling IP (2026-11-30): new journeys use the rebalanced hull table in the app, the reference's JP_SHIPS at the parity boundary"
    );
    assert!(
        app.civ.jp_hull_pax_io && !parity.civ.jp_hull_pax_io,
        "Ruling IP follow-up (2026-12-07): new journeys count the people aboard against a hull's hold in the app, the weight-only hold at the parity boundary"
    );
    assert!(
        app.civ.jp_river_reading_ki && !parity.civ.jp_river_reading_ki,
        "Ruling KI (2026-12-13): new journeys read a carved river's slope on its valley in the app, Ruling IO's reading at the parity boundary"
    );
    assert!(app.urban_harbour_reach && !parity.urban_harbour_reach, "Ruling IZ item 2 (owner, 2026-12-06): harbour works are laid only within walking reach of the market, on in the app, off at the parity boundary");
    assert!(app.urban_junction_nearest && !parity.urban_junction_nearest, "2026-12-07 (the owner's 532187 #4 row): a confluence town binds to the drawn run nearest it, on in the app, off at the parity boundary");
    assert!(app.urban_water_edges && !parity.urban_water_edges, "Ruling JB (owner, 2026-12-06): a far ferry landing from the drawn edge, an islet plan and a gated wall's sea stretch routed, on in the app, off at the parity boundary");
    assert!(app.urban_sea_quay && !parity.urban_sea_quay, "Ruling JA item 1 (owner, 2026-12-06): a river town by the sea also gets a sea quay, on in the app, off at the parity boundary");
    assert!(app.urban_port_near_market && !parity.urban_port_near_market, "Ruling JA item 2 (owner, 2026-12-06): a river hamlet's far port moves to the market's bank, on in the app, off at the parity boundary");
    assert!(app.urban_water_cuts && !parity.urban_water_cuts, "the town census reds (2026-12-06): a town cut by the map's water keeps its market, on in the app, off at the parity boundary");
    assert!(app.urban_coast_any_sea && !parity.urban_coast_any_sea, "Ruling IY item 2 (owner, 2026-12-06): a box with any sea within the cap is coastal to the setback rule, on in the app, off at the parity boundary");
    assert!(app.urban_sheltered_surge && !parity.urban_sheltered_surge, "Ruling IX point 2 (owner, 2026-12-06): a sheltered shore's storm band is half `H_SURGE`, on in the app, off at the parity boundary");
    assert!(app.urban_coarse_terrace && !parity.urban_coarse_terrace, "Ruling IX point 3 (owner, 2026-12-06): on a coarse map a floodplain river town walks to a terrace where one is in reach, on in the app, off at the parity boundary");
    assert!(app.urban_landing && !parity.urban_landing, "CS-3, Ruling IX (owner, 2026-12-06): a coastal town with no quay lands on a hard, and a town's landing is reported, on in the app, off at the parity boundary");
    assert!(app.urban_snap_inputs && !parity.urban_snap_inputs, "TL-5 (2026-11-30): a town's inputs at its digest's precision in the app, unrounded at the parity boundary");
    assert!(app.urban_river_smooth && !parity.urban_river_smooth, "RR-T1 (Ruling FE item 4): the town's river follows the map's curve in the app, the raw trace at the parity boundary");
    assert!(app.name_unnamed_kinds && !parity.name_unnamed_kinds, "names for rivers and the other unnamed kinds, Ruling FZ item 5 (2026-11-17)");
    assert!(app.labels_follow_lines && !parity.labels_follow_lines, "river names along their rivers and point-label candidates, Ruling IT item 2 (2026-12-05)");
    assert!(app.landmark_cultural_kinds && !parity.landmark_cultural_kinds, "temples, tombs, monuments and pilgrimage sites, Ruling IW (2026-12-05)");
    assert!(app.landmark_pilgrim_belief && !parity.landmark_pilgrim_belief, "a pilgrimage site's towns by the belief layer, Ruling IW Q7 (2026-12-07)");
    // The neutral comparison below cannot see this one flip to off (it sets the field off on both sides), so it is
    // asserted directly: the mutant `default_off` in the KF evidence's `tools/mutants.py`.
    assert!(app.tect.belt_zones && !parity.tect.belt_zones, "BR-2's belts in km for new World Structure worlds, Ruling KF (2026-12-13)");
    assert!(app.tect.belt_folds && !parity.tect.belt_folds, "BR-3's fold field for new worlds (2026-12-14)");
    // CB-9 (2026-12-21, Rulings KM O4 and LA (am)): the causal mountain belts, their thrust sheets on wide bare
    // flanks (Ruling LA (e)) and their rock types (CB-7, Ruling LA (r)) are on for new worlds, all three together
    // (Ruling LA (ap)), and off at the parity boundary, so the JS goldens never see them. The neutral comparison below
    // sets all three off on both sides, so it cannot see the flip; asserted directly. MUTATION: any of the three left
    // `false` in `params::defaults` turns its line red; `belt_causal: true` in `WorldParams::defaults` turns the first red.
    assert!(app.tect.belt_causal && !parity.tect.belt_causal, "the causal belt pipeline is on for new worlds since CB-9 (Rulings KM O4, LA (am))");
    assert!(app.tect.belt_sheets && !parity.tect.belt_sheets, "the thrust sheets are on for new worlds since CB-9 (Rulings LA (e), (am))");
    assert!(app.tect.belt_rock && !parity.tect.belt_rock, "the belts' rock types are on for new worlds since CB-9 (Rulings LA (r), (am))");
    // The streak spike's two ablations are NOT divergences: off at both
    // boundaries (`StreakSpikeParams`). Literals, not `Default`.
    assert_eq!(app.streak, cartalith_engine::StreakSpikeParams { skip_light_pass: false, skip_channel_carve: false });
    // GF-2's processes are NOT a divergence yet: off at both boundaries until
    // GEOLOGY_FIRST_SCOPE.md §5.6's bars pass.
    assert!(!app.geology_processes && !parity.geology_processes, "GF-2 processes stay off in the app (§5.6)");
    // GF-11's relief switch is not a divergence either: off at both boundaries
    // until GF-13 decides (GEOLOGY_FIRST_SCOPE.md §6.3).
    assert!(!app.relief_model && !parity.relief_model, "GF-11 construction stays off in the app until GF-13 (§6.3)");
    // GF-7's clock is not a divergence either: the identity age at both ends
    // (GEOLOGY_FIRST_SCOPE.md §4.12). A literal, not the constant.
    assert!(app.geo_age == 1.0 && parity.geo_age == 1.0, "geological age defaults to 1.0 at both boundaries");

    // And nothing else. Neutralising the twenty-five must make the two identical --
    // which catches a twenty-fifth divergence added without a ruling, in either
    // function, without this test needing to know what it is.
    let mut neutral = app.clone();
    neutral.crater.physical_model = false;
    neutral.volc.exclude_transform = false;
    neutral.volc.edifice_model = false;
    neutral.integrate_drainage = false;
    neutral.rough_routing = false;
    neutral.basin_routing = false;
    neutral.urban_wall_hug = false;
    neutral.lake_balance = false;
    neutral.lake_inflow_fill = false; // Ruling JN (2026-12-07)
    neutral.glacier_ela_draw = false; // Ruling JQ item 4 (2026-12-08)
    neutral.civ.merge_ways = false;
    neutral.civ.river_front = false;
    neutral.urban_river_kind_map = false;
    neutral.urban_riverbank = false;
    neutral.urban_street_village = false;
    neutral.urban_market_scale = false;
    neutral.urban_market_road_bank = false;
    neutral.urban_growth_water_widen = false;
    neutral.urban_town_bridge_search = false;
    neutral.urban_coastal_setback = false;
    neutral.urban_floodplain_setback = false;
    neutral.urban_snap_inputs = false;
    neutral.urban_landing = false;
    neutral.urban_coarse_terrace = false;
    neutral.urban_sheltered_surge = false;
    neutral.urban_coast_any_sea = false;
    neutral.urban_harbour_reach = false;
    neutral.urban_water_cuts = false;
    neutral.urban_water_edges = false;
    neutral.urban_junction_nearest = false;
    neutral.urban_sea_quay = false;
    neutral.urban_port_near_market = false;
    neutral.civ.jp_river_current_im = false;
    neutral.civ.jp_hull_table_io = false;
    neutral.civ.jp_hull_pax_io = false;
    neutral.civ.jp_river_reading_ki = false;
    neutral.urban_river_smooth = false;
    neutral.name_unnamed_kinds = false;
    neutral.labels_follow_lines = false; // Ruling IT item 2 (2026-12-05)
    neutral.landmark_cultural_kinds = false; // Ruling IW (2026-12-05)
    neutral.landmark_pilgrim_belief = false; // Ruling IW Q7 (2026-12-07)
    neutral.ws_tect_editable = false; // F28
    neutral.civ.map_rivers = false;
    neutral.civ.harbour_box = false;
    neutral.civ.port_shore = false;
    neutral.civ.map_crossings = false;
    neutral.urban_harbour_front = false;
    neutral.civ.port_reach = false;
    neutral.civ.planner_dominant_biome = false;
    neutral.civ.sea_lanes = false; // findings F16/F39 (2026-11-22)
    neutral.civ.river_ports = false; // Ruling JZ (2026-12-12)
    neutral.civ.site_map_terms = false; // finding F36 (2026-11-22)
    neutral.civ.junction_settlements = false; // finding F27 / Ruling GL (2026-11-22)
    neutral.civ.bank_sites = false; // Ruling HG (2026-11-22)
    neutral.civ.founding_year = false;
    neutral.civ.loose_garrisons = false;
    neutral.civ.city_states = false; // F26 / Ruling GL (2026-11-22)
    neutral.peak_auto = false; // Ruling GL / F29 (2026-11-22)
    neutral.peak_earth = false; // Ruling IE (2026-11-29)
    neutral.hypsometry_earth = false; // Ruling IH (2026-11-29)
    neutral.hypsometry_ii = false; // Ruling II (2026-11-29)
    neutral.hypsometry_climate = false; // Ruling IJ (2026-11-29)
    neutral.hypsometry_il = false; // Ruling IL (2026-11-29)
    neutral.hypsometry_ki = false; // Ruling KI (2026-12-13)
    neutral.hypsometry_kq = false; // Ruling KQ (d) (2026-12-15)
    neutral.improved_agrarian_levy = false; // Ruling IN item 3 (2026-11-30)
    neutral.civ.border_friction = 0.0; // Ruling GO (2026-11-22)
    neutral.urban_river_stretch = false;
    neutral.urban_parallel_streets = false; // Ruling IB (2026-11-28)
    neutral.tect.narrow_plate_base_blur = false;
    neutral.passes.glacial = false;
    neutral.geology_model = false;
    neutral.climate.rain_bspline = false;
    neutral.volc.fill_edifice_pits = false;
    neutral.tect.orogen_relief = false;
    neutral.tect.orogen_gully_irregular = false; // Ruling IQ item 2 (2026-12-01)
    neutral.tect.boundary_crossing_number = false; // the multi-ridge port (2026-12-13)
    neutral.tect.planet_window = false; // BR-1, Ruling KC D1 (2026-12-13)
    neutral.tect.belt_zones = false; // BR-2, Rulings KC D2, KE and KF (2026-12-13)
    neutral.tect.belt_folds = false; // BR-3 and LB-3 (2026-12-14)
    neutral.tect.belt_causal = false; // CB-9 (2026-12-21)
    neutral.tect.belt_sheets = false; // CB-9 (2026-12-21)
    neutral.tect.belt_rock = false; // CB-9 (2026-12-21)
    neutral.volc.gully_by_kind = false; // Ruling CO item 2 (2026-12-01)
    neutral.volc.cinder_floor_cull = false; // Ruling IU item 4 (2026-12-05)
    neutral.volc.super_scalloped_rim = false; // the Volcano leftovers row (2026-12-13)
    neutral.volc.maar_water_sites = false; // the Volcano leftovers row (2026-12-13)
    neutral.causal_tail = false; // R1.5 C-2 with LC-31, Ruling LC items 31, 38 and 41 (SW-1, 2026-12-23)
    neutral.crater.own_age = false; // R1.5 C-6b, Ruling LC item 34 (SW-1)
    neutral.volc.age_weathering = false; // R1.5 C-5, Ruling LC item 35 (SW-1)
    neutral.seam_fit = false; // R1.5 LC-32 with OG-11b, Ruling LC items 32, 43 and 44 (2026-12-23)
    neutral.largest_sea_open = false; // R1.5 OG-11c, Ruling LC items 43 and 44 (2026-12-23)
    neutral.geology_cover = false; // R1.5 C-10, Ruling LC items 43, 53 and 54 (SW-2, 2026-12-23)
    neutral.rebound_lifts_beds = false; // R1.5 C-8 (SW-2)
    neutral.collapse_below_sea = false; // R1.5 C-9, Ruling LC item 51 (SW-2)
    neutral.civ.rock_column = false; // R1.5 C-8, Ruling LC item 7 (SW-2)
    neutral.relief_reads_rock = false; // R1.5 C-4, Ruling LC items 7, 57 and 58 (2026-12-26)
    neutral.volc.young_after_ice = false; // R1.5 C-7, Ruling LC items 11, 35 and 60 (2026-12-27)
    neutral.volc.height_limit = false; // R1.5 C-11, Ruling LC items 61, 67 and 71 (2026-12-27)
    neutral.volc.lava_course = false; // the lava course, Ruling LC item 69 (2026-12-27)
    neutral.civ.crater_keep_out = false; // R1.5 C-12, Ruling LC items 62 and 68 (2026-12-27)
    neutral.sea_floor_earth = false; // R1.5 C-13, Ruling LC item 67 (2026-12-27)
    neutral.passes.glacial_ela = false; // Ruling IQ item 1 (2026-12-01)
    neutral.geology_karst = false; // Ruling IU item 1 (2026-12-05)
    neutral.geology_carve = false; // Ruling IU item 1 (2026-12-05)
    neutral.volc.morphometry = false;
    neutral.volc.cinder_grid_law = false;
    neutral.volc.dry_active_craters = false;
    neutral.tect.high_ceiling = false;
    neutral.volc.lava_bench = false;
    neutral.volc.kind_dome = false;
    neutral.volc.kind_caldera = false;
    neutral.volc.kind_maar = false;
    neutral.volc.kind_supervolcano = false;
    neutral.volc.kind_flood_basalt = false;
    assert_eq!(
        neutral, parity,
        "the app boundary diverges from the parity baseline somewhere other than the \
         authorised fields (thirty-three with Ruling FI's `civ.port_shore` and `civ.map_crossings`)"
    );
}

/// Protects: the three volcanism/crater divergences being live (not dead flags) and bounded: a
/// small world generated with them differs from the parity world, by a mean height shift under
/// 0.1 and a land fraction within a factor of two.
///
/// Three of the fifteen shipped divergences -- the volcanism/crater ones -- are
/// not cosmetic: they generate a genuinely different world. Guards against the
/// exact failure a flag flip has — landing in `params::defaults` while the code
/// path behind it is dead. The other ten, `integrate_drainage`,
/// `tect.narrow_plate_base_blur`, `passes.glacial`, `geology_model`, `climate.rain_bspline`,
/// `volc.fill_edifice_pits`, `tect.orogen_relief`, `volc.morphometry`, `volc.cinder_grid_law`
/// and `volc.dry_active_craters`, are left on in both worlds here (the pit fill, the
/// morphometry, the cinder law and the dry craters are inert on the parity side, whose
/// edifice model is off), so this measures only the three
/// it names. (The orogen term's reach is `cartalith-engine`'s
/// `orogen_relief_is_off_on_the_parity_path_and_bounded_when_on`.) (The pit
/// fill's reach is `cartalith-engine`'s `fill_edifice_pits_raises_only_edifice_ground`.) (The rain
/// up-sample's reach is `cartalith-engine`'s `every_streak_switch_reaches_generation` and
/// `rain_bspline_reaches_refresh_climate`.) (The blur flag's own
/// reach is `cartalith-engine`'s
/// `narrow_plate_base_blur_moves_the_height_field_and_nothing_upstream`; the
/// glacial pass's is `the_glacial_default_carves_a_default_world` below.)
#[test]
fn the_shipped_defaults_generate_a_different_world_from_the_parity_baseline() {
    let mut app = params::defaults();
    app.gw = 96;
    app.gh = 72;
    app.tect.seed = 2026;
    let mut parity = app.clone();
    parity.crater.physical_model = false;
    parity.volc.exclude_transform = false;
    parity.volc.edifice_model = false;

    let a = cartalith_engine::generate_terrain(&app);
    let b = cartalith_engine::generate_terrain(&parity);
    assert_eq!(a.field.len(), 96 * 72, "the probe generated nothing");
    assert!(a.field.iter().any(|&v| v > 0.0), "the probe generated an empty field");

    let moved = a.field.iter().zip(b.field.iter()).filter(|(x, y)| x != y).count();
    let pct = 100.0 * moved as f64 / a.field.len() as f64;
    let mean_abs = a.field.iter().zip(b.field.iter()).map(|(x, y)| (x - y).abs() as f64).sum::<f64>()
        / a.field.len() as f64;
    let max_abs =
        a.field.iter().zip(b.field.iter()).map(|(x, y)| (x - y).abs()).fold(0.0f32, f32::max);
    let land = |f: &[f32], s: f32| f.iter().filter(|&&v| v > s).count();
    println!(
        "shipped vs parity: {moved} of {} cells differ ({pct:.1}%), mean |d| {mean_abs:.4}, \
         max |d| {max_abs:.4}, land {} -> {}",
        a.field.len(),
        land(&b.field, b.sea_level as f32),
        land(&a.field, a.sea_level as f32)
    );
    assert!(moved > 0, "the three shipped divergences changed nothing at all");

    // **Not** an upper bound on how many cells move. Measured: essentially all
    // of them do, because the field is renormalised and then routed and carved,
    // so any perturbation of volcanism or cratering propagates globally -- the
    // same chaotic sensitivity `DECISIONS.md` §7a already relies on. The
    // meaningful bound is on the *magnitude*: this must still be the same
    // world, differently detailed, not a different one.
    // 0..`orogen::high_ceiling_top(sea)` under Ruling DB item 3's higher
    // world ceiling (the app's range; above 1 only where a summit stands).
    let top = cartalith_terrain::orogen::high_ceiling_top(a.sea_level) as f32;
    assert!(a.field.iter().all(|&v| (0.0..=top).contains(&v)), "height escaped [0, {top}]");
    assert!(
        mean_abs < 0.1,
        "mean height moved by {mean_abs} -- three volcanism/crater corrections should \
         perturb the surface, not re-baseline it"
    );
    let (l_a, l_b) = (land(&a.field, a.sea_level as f32), land(&b.field, b.sea_level as f32));
    assert!(
        l_a * 2 > l_b && l_b * 2 > l_a,
        "the land fraction moved from {l_b} to {l_a} cells -- that is a different world"
    );
}

/// A world small enough to run `refresh_climate` seventy-odd times, with
/// every *gating* toggle in a state that lets the knob behind it register.
///
/// Deliberately not `WorldParams::defaults`: `wind_manual` is off by default,
/// which would make `wind_dir_deg` provably inert and the table's honest
/// answer for it "not live" — true of the default world, false of the
/// parameter. The latitude band is widened for the same reason, so there is
/// ice for `albedo_k` to act on.
fn tunable_baseline() -> (WorldParams, WorldState) {
    let mut p = WorldParams::defaults(48, 32, 4242);
    p.climate.wind_manual = true;
    p.climate.wind_dir_deg = 90.0;
    p.climate.lat_n = 75.0;
    let ws = cartalith_engine::generate_terrain(&p);
    (p, ws)
}

/// `refresh_climate` over a fixed height field — exactly the call
/// `recompute_stale` makes, including the two arguments it does *not* take
/// from `p` (`WorldState::sea_level`, and the height field itself).
fn refreshed(p: &WorldParams, ws: &WorldState) -> (Vec<f32>, Vec<f32>, Vec<f32>) {
    let (mut t, mut r, mut q) = (
        ws.temperature.as_ref().clone(),
        ws.rainfall.as_ref().clone(),
        ws.flow_discharge.as_ref().clone(),
    );
    cartalith_engine::refresh_climate(
        p,
        ws.sea_level,
        &ws.field,
        &cartalith_engine::climate_params_for(p, ws.sea_level),
        &cartalith_engine::weather_params_for(p, ws.sea_level),
        &mut t,
        &mut r,
        &mut q,
    );
    (t, r, q)
}

/// Protects: `params::invalidates` marking `Hydrology` for exactly the rows whose far-end value
/// changes `refresh_climate`'s output, so the table cannot promise (or hide) a live recompute.
///
/// The drift guard `params::invalidates`' own doc comment promises: the
/// Hydrology half of the table is **derived**, not asserted.
///
/// For every row, move the value to the far end of its own range and re-run
/// `refresh_climate`. If the output moves, the parameter has a live-apply
/// path and must be marked; if it does not, marking it would promise a
/// recompute that applies nothing. The two must agree for every row, so a
/// new parameter cannot be added without deciding this — and a wrong decision
/// fails here rather than in the shell.
///
/// `p.world` is restored after the write for the same reason
/// `WorldGen::recompute_params` pins it: a recompute reads the world's own
/// geometry, not the dial.
#[test]
fn every_key_that_moves_refresh_climate_is_marked_and_no_other() {
    let (base, ws) = tunable_baseline();
    let reference = refreshed(&base, &ws);
    assert!(
        reference.1.iter().any(|&r| r > 0.0),
        "a baseline with no rainfall at all would make every key look inert"
    );
    for s in params::PARAMS {
        let mut p = base.clone();
        let far = match params::get(&base, s.key).expect("every row has a getter") {
            Value::Bool(b) => Value::Bool(!b),
            Value::Num(n) => Value::Num(if (n - s.min).abs() > (s.max - n).abs() { s.min } else { s.max }),
        };
        assert_ne!(params::set(&mut p, s.key, far), Outcome::Rejected, "{}", s.key);
        p.world = base.world;
        let moved = refreshed(&p, &ws) != reference;
        let marked = params::invalidates(s.key) == Some(PipelineStage::Hydrology);
        assert_eq!(
            moved, marked,
            "{}: refresh_climate {} it, so invalidates() must {} return Hydrology",
            s.key,
            if moved { "reads" } else { "does not read" },
            if moved { "" } else { "not" }
        );
    }
}

/// Protects: `river_density` invalidating `Climate` only: civ goes stale, hydrology does not, and
/// `recompute_stale` runs nothing and leaves temperature, rainfall and discharge unchanged.
///
/// The one row that is not about climate. `river_density` reaches the civ
/// layer through `fresh_river_order`, and nothing else — so it must mark
/// `Climate`, whose *only* consumer is `civ`, and a recompute must therefore
/// run nothing at all while still reporting civ as outstanding.
#[test]
fn river_density_makes_civ_stale_and_costs_no_climate_pass() {
    assert_eq!(params::invalidates("river_density"), Some(PipelineStage::Climate));
    let (p, mut ws) = tunable_baseline();
    let mut g = cartalith_engine::staleness::pipeline_stage_graph(4);
    g.mark_changed_tiles(PipelineStage::Climate.id(), 0..4, "param:river_density");
    assert!(g.any_stale(PipelineStage::Civ.id()));
    assert!(!g.any_stale(PipelineStage::Hydrology.id()));
    assert!(!g.any_stale(PipelineStage::Climate.id()), "a stage's own mark does not make it stale");

    let before = (ws.temperature.as_ref().clone(), ws.rainfall.as_ref().clone(), ws.flow_discharge.as_ref().clone());
    let r = cartalith_engine::staleness::recompute_stale(&mut g, &p, &mut ws);
    assert!(r.ran.is_empty(), "a civ-only dial must not pay for a climate pass");
    assert_eq!(r.still_stale, vec!["civ"]);
    assert_eq!((ws.temperature.as_ref().clone(), ws.rainfall.as_ref().clone(), ws.flow_discharge.as_ref().clone()), before);
}

/// Protects: a climate dial marking `Hydrology` making `recompute_stale` run hydrology then
/// climate, leaving civ outstanding, and actually changing the rainfall.
///
/// And the climate half's own behaviour, end to end: marking `Hydrology` is
/// what makes `recompute_stale`'s gate fire, which is the whole reason the
/// table names the node *above* the stage that goes stale.
#[test]
fn a_climate_dial_marks_the_node_that_actually_triggers_a_recompute() {
    assert_eq!(params::invalidates("climate.rain_k"), Some(PipelineStage::Hydrology));
    let (mut p, mut ws) = tunable_baseline();
    let mut g = cartalith_engine::staleness::pipeline_stage_graph(4);
    p.climate.rain_k = 2.0;
    g.mark_changed_tiles(PipelineStage::Hydrology.id(), 0..4, "param:climate.rain_k");
    let rain_before = ws.rainfall.as_ref().clone();

    let r = cartalith_engine::staleness::recompute_stale(&mut g, &p, &mut ws);
    assert_eq!(r.ran, vec!["hydrology", "climate"]);
    assert_eq!(r.still_stale, vec!["civ"], "civ waits for its own button");
    assert_ne!(*ws.rainfall, rain_before, "the moved dial has to actually apply");
}

/// Protects: rows with no live-apply path (terrain, tectonics, erosion, `sea_level`, `world`,
/// `civ.garrison_exposure_scale`) invalidating nothing, and an unknown key invalidating nothing.
///
/// A parameter with no live-apply path marks nothing — the half of the table
/// that is about *not* promising anything. Stated as its own test because it
/// is the answer for 61 of the 100 rows (2026-09-24), including every
/// terrain, tectonic and erosion knob.
#[test]
fn generation_time_only_parameters_mark_nothing() {
    for key in [
        "tect.plates", "tect.warp", "tect.narrow_plate_base_blur", "stream.k", "passes.evolve_cycles",
        "volc.count", "world_structure.continentality", "carve_rivers", "use_gpu",
        // The two documented exclusions: `recompute_stale` reads neither
        // from the dial table.
        "sea_level", "world",
        // The one `civ.*` row `compute_civilisation` does not read at all --
        // `civ_military_bridge.rs`'s garrison computation reads it fresh
        // every time, never through a cached stage.
        "civ.garrison_exposure_scale",
        // Ruling GK's switch, read at the same garrison read.
        "civ.loose_garrisons",
        // F26's switch, read by the sphere view on demand.
        "civ.city_states",
    ] {
        assert!(params::spec(key).is_some(), "{key} is not a real parameter");
        assert_eq!(params::invalidates(key), None, "{key}");
    }
    assert_eq!(params::invalidates("not.a.parameter"), None);
}

/// Protects: `CivParams::want_counts` being `None` unless `civ.fixed_counts` is on AND the
/// total is non-zero, returning the five counts in capital -> hamlet order, with the reference
/// inputs' maxima (50 and 2000) as clamps.
///
/// `wantCounts`: the five count rows reach `CivParams::counts` in
/// capital -> hamlet order, and only the flag plus a non-zero total switches
/// them on. Off -- the default, and the byte-identity guarantee -- is `None`.
#[test]
fn fixed_counts_are_off_unless_flagged_and_non_empty() {
    let mut p = params::defaults();
    assert_eq!(p.civ.want_counts(), None, "default must be automatic placement");
    for (k, v) in [("civ.n_capital", 1.0), ("civ.n_city", 2.0), ("civ.n_town", 3.0), ("civ.n_village", 4.0), ("civ.n_hamlet", 5.0)] {
        assert_eq!(params::set(&mut p, k, Value::Num(v)), Outcome::Applied, "{k}");
    }
    assert_eq!(p.civ.counts, [1, 2, 3, 4, 5]);
    assert_eq!(p.civ.want_counts(), None, "counts without the flag must stay inert");
    assert_eq!(params::set(&mut p, "civ.fixed_counts", Value::Bool(true)), Outcome::Applied);
    assert_eq!(p.civ.want_counts(), Some([1, 2, 3, 4, 5]));
    p.civ.counts = [0; 5];
    assert_eq!(p.civ.want_counts(), None, "an all-zero request falls back to automatic");
    p.civ.counts = [0, 0, 0, 0, 1];
    assert_eq!(p.civ.want_counts(), Some([0, 0, 0, 0, 1]));
    // The reference inputs' own `max`: 50/200/500/1000/2000.
    assert_eq!(params::set(&mut p, "civ.n_capital", Value::Num(51.0)), Outcome::Clamped);
    assert_eq!(p.civ.counts[0], 50);
    assert_eq!(params::set(&mut p, "civ.n_hamlet", Value::Num(2001.0)), Outcome::Clamped);
    assert_eq!(p.civ.counts[4], 2000);
}

/// Protects: F28 through the shell's own door: `param_set` on a World-Structure dial (the app's defaults, switch on)
/// derives plates 26, drift 1.6 and volcanoes 30 for fragmentation 0.9 / tectonic energy 0.8 / hotspot density 0.5,
/// and the three then take a hand edit, which a later change of an unrelated dial leaves alone. With the switch off
/// (the parity defaults) setting a dial derives nothing.
#[test]
fn world_structure_dials_derive_tectonics_once_when_editable() {
    let set = |p: &mut cartalith_engine::WorldParams, key: &str, v: f64| {
        let val = if key == "world_structure.enabled" { Value::Bool(v != 0.0) } else { Value::Num(v) };
        assert_eq!(params::set(p, key, val), Outcome::Applied, "{key}");
    };
    let mut p = params::defaults();
    for (k, v) in [("world_structure.fragmentation", 0.9), ("world_structure.tectonic_energy", 0.8), ("world_structure.hotspot_density", 0.5)] {
        set(&mut p, k, v);
    }
    assert_ne!(p.tect.plates, 26, "World Structure still off: nothing derived yet");
    set(&mut p, "world_structure.enabled", 1.0);
    assert_eq!((p.tect.plates, p.tect.vel, p.volc.count), (26, 1.6, 30));
    // Each dial that feeds one of the three re-derives it once World Structure is on (literal: 4 + 0.5 * 24 = 16,
    // 0.5 * 2 = 1, 0.25 * 60 = 15).
    set(&mut p, "world_structure.fragmentation", 0.5);
    assert_eq!(p.tect.plates, 16);
    set(&mut p, "world_structure.tectonic_energy", 0.5);
    assert_eq!(p.tect.vel, 1.0);
    set(&mut p, "world_structure.hotspot_density", 0.25);
    assert_eq!(p.volc.count, 15);
    p.tect.plates = 9;
    set(&mut p, "world_structure.continentality", 0.3);
    assert_eq!(p.tect.plates, 9, "a hand edit survives a dial that feeds none of the three (continentality)");
    let mut parity = cartalith_engine::WorldParams::defaults(64, 48, 1);
    set(&mut parity, "world_structure.enabled", 1.0);
    set(&mut parity, "world_structure.fragmentation", 0.9);
    assert_eq!(parity.tect.plates, cartalith_engine::WorldParams::defaults(64, 48, 1).tect.plates, "switch off: no derivation");
}

/// Protects: Ruling GL / F29's switch -- peak altitude from tectonics is ON in the app's
/// `params::defaults()`, a save without the key loads OFF (so its stored `peak_m` is kept as typed),
/// and the switch is an ordinary bool row (`WorldGen::set_params` clears it when `peak_m` is typed). `WorldParams::defaults` (the goldens' baseline) stays off.
#[test]
fn peak_auto_is_on_in_the_app_off_when_absent_and_cleared_by_an_override() {
    assert!(params::defaults().peak_auto);
    assert!(!cartalith_engine::WorldParams::defaults(0, 0, 0).peak_auto);
    assert!(params::LOADS_WHEN_ABSENT.iter().any(|&(k, v)| k == "peak_auto" && v == Value::Bool(false)));
    let mut p = params::defaults();
    assert_eq!(params::set(&mut p, "peak_m", Value::Num(5000.0)), Outcome::Applied);
    assert_eq!(params::set(&mut p, "peak_auto", Value::Bool(false)), Outcome::Applied);
    assert!(!p.peak_auto && p.peak_m == 5000.0);
    assert_eq!(params::set(&mut p, "peak_auto", Value::Bool(true)), Outcome::Applied);
    assert!(p.peak_auto);
}

/// A save's `state` as `save_state` writes it for the app's own defaults, with `drop` taken out of its
/// native block: the shape a build from before those keys existed wrote (Ruling JF's fixture).
fn old_save_without(drop: &[&str]) -> serde_json::Value {
    let mut state = params::save_state(&params::defaults());
    let block = state.get_mut(params::NATIVE_PARAMS_KEY).and_then(|v| v.as_object_mut()).expect("save_state writes its native block");
    for k in drop {
        assert!(block.remove(*k).is_some(), "the fixture's save carried {k} before it was dropped");
    }
    state
}

/// Opens `state` the way the loader does (`apply_saved_state` over the live table), and answers what Ruling JF's
/// offer would list for it.
fn offer_for(state: &serde_json::Value) -> (cartalith_engine::WorldParams, Vec<&'static str>) {
    let mut p = params::defaults();
    params::apply_saved_state(&mut p, state);
    let absent = params::rules_absent_from(state);
    let behind = params::rules_behind(&p, &absent);
    (p, behind)
}

/// Protects: Ruling JF (owner, 2026-12-06): a save from before Ruling GO opens with `civ.border_friction` 0 (straight
/// province borders on a regenerate), and the offer names exactly that rule; writing today's default for the listed
/// rules (what the shell's Update does) leaves nothing to offer. Literals: 0 is GO's load-absent value, 0.6 the
/// app's default (Ruling GO, research Q7).
#[test]
fn an_old_save_without_border_friction_is_offered_it() {
    let state = old_save_without(&["civ.border_friction"]);
    assert_eq!(params::rules_absent_from(&state), vec!["civ.border_friction"]);
    let (mut p, behind) = offer_for(&state);
    assert_eq!(p.civ.border_friction, 0.0, "the old save loads straight borders");
    assert_eq!(behind, vec!["civ.border_friction"]);
    let app = params::defaults();
    for k in &behind {
        params::set(&mut p, k, params::get(&app, k).unwrap());
    }
    assert_eq!(p.civ.border_friction, 0.6, "Update writes today's default");
    assert!(params::rules_behind(&p, &params::rules_absent_from(&state)).is_empty(), "nothing left to offer once updated");
}

/// FNV-1a 64 over a height field's bytes (`coast_detail.rs`' `digest`, restated): the identity check the save rule
/// below needs.
fn height_digest(f: &[f32]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in f.iter().flat_map(|x| x.to_le_bytes()) {
        h = (h ^ u64::from(b)).wrapping_mul(0x0000_0100_0000_01b3);
    }
    h
}

/// A small world of `p`'s rules: 256 x 164 cells (2 048 x 1 311's shape), seed 4242, 800 km, CPU only, the Earth-like
/// archetype (`ARCHETYPES`' `earth` row) when `earth`, Classic otherwise; the peak resolved as the app does.
fn small_world(mut p: cartalith_engine::WorldParams, earth: bool) -> cartalith_engine::WorldParams {
    (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (256, 164, 4242, 800.0, false);
    if earth {
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.30, fragmentation: 0.50, tectonic_energy: 0.60, ocean_depth: 0.60, hotspot_density: 0.20 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}

/// Protects: the load rule of R1.5's fixes (`REFACTOR_PLAN.md` D-2): whatever a save says about a fix's switch, or does not say, the
/// fix is on after it is opened, so it is on for the next project and the next new world too. The rule itself is shown on a
/// switch that saves do carry (`geology_carve`), so it is tested whether or not the list has a key; then every listed key
/// is held to the three conditions `R15_FIXES` states.
/// MUTATIONS: `settle_fixes` that does nothing; `apply_saved_state` without its call; a listed key in `LOADS_WHEN_ABSENT`; red.
#[test]
fn every_fix_switch_is_on_whatever_a_save_says() {
    let mut p = params::defaults();
    params::set(&mut p, "geology_carve", Value::Bool(false));
    params::settle_fixes(&mut p, &["geology_carve"]);
    assert!(p.geology_carve, "the rule puts a switch back to the app's value");
    for key in params::R15_FIXES {
        let on = params::get(&params::defaults(), key);
        assert_eq!(on, Some(Value::Bool(true)), "{key} is on in the app");
        assert!(params::NOT_OFFERED.contains(key), "{key} is offered nowhere");
        assert!(!params::LOADS_WHEN_ABSENT.iter().any(|(k, _)| k == key), "{key} must not load off from an older save");
        // One live table, as the app keeps: a save with an explicit false, one without the key, one with no native block at
        // all, then a new world.
        let mut live = params::defaults();
        let mut off = params::save_state(&params::defaults());
        off[params::NATIVE_PARAMS_KEY][*key] = serde_json::json!(false);
        for (what, state) in [("says false", off), ("lacks the key", old_save_without(&[*key])), ("has no native block", serde_json::json!({}))] {
            params::set(&mut live, key, Value::Bool(false));
            params::apply_saved_state(&mut live, &state);
            assert_eq!(params::get(&live, key), on, "{key} after a save that {what}");
        }
        params::restore_new_world_rules(&mut live, &|_| None);
        assert_eq!(params::get(&live, key), on, "{key} in the next new world");
    }
}

/// Protects: SW-1's load rule on a generated world (Ruling LC item 1: "saved worlds regenerate with the fix"). A project the app
/// made comes back from its own save as itself, and regenerates equal to itself: the check of LC-31 found that a reopened one said
/// `causal_tail = false` and regenerated today's land. A project from before the fixes, whether its save lacks the keys or says `false`,
/// regenerates exactly as a new world with its settings does, and not as the land it was made with.
/// MUTATIONS: `R15_FIXES` without any one of its keys; `apply_saved_state` without `settle_fixes`; red.
#[test]
fn an_old_save_regenerates_with_the_fixes() {
    // Named here, not read from `R15_FIXES`: the test must notice a key that falls out of that list.
    const FIXES: [&str; 15] = ["gen.causal_tail", "crater.own_age", "volc.age_weathering", "gen.seam_fit", "gen.largest_sea_open", "gen.geology_cover", "gen.rebound_lifts_beds", "gen.collapse_below_sea", "civ.rock_column", "gen.relief_reads_rock", "volc.young_after_ice", "volc.height_limit", "volc.lava_course", "civ.crater_keep_out", "gen.sea_floor_earth"];
    let settled = |p: &cartalith_engine::WorldParams| small_world(p.clone(), true);
    // The other two act on worlds of their own: the date line on a planet, the largest sea on a region that holds it whole. That one is
    // the one 400 km region of 40 the check of OG-11 found to move (seed 105887, 90 % land; 8 to 10 cells), at the size it was found at.
    let planet = |p: &cartalith_engine::WorldParams| {
        let mut p = settled(p);
        (p.world, p.map_width_km) = (true, 40_075.0);
        cartalith_engine::resolve_peak(&mut p);
        p
    };
    let inland_sea = |p: &cartalith_engine::WorldParams| {
        let mut p = p.clone();
        (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (1024, 655, 105_887, 400.0, false);
        (p.world_structure.enabled, p.world_structure.continentality) = (true, 0.9);
        cartalith_engine::resolve_peak(&mut p);
        p
    };
    // An archipelago whose calderas collapse below the sea (C-9's first world, at a quarter of its size).
    let sunken_caldera = |p: &cartalith_engine::WorldParams| {
        let mut p = p.clone();
        (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (512, 328, 24601, 800.0, false);
        p.world_structure = cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.15, fragmentation: 0.90, tectonic_energy: 0.80, ocean_depth: 0.30, hotspot_density: 0.50 };
        cartalith_engine::apply_world_structure_derivation(&mut p);
        cartalith_engine::resolve_peak(&mut p);
        p
    };
    // The lava's course shapes land only where a flow ends in a bench at the sea, on cells under 1.2 km: seed 4 of ten tried.
    let lava_coast = |p: &cartalith_engine::WorldParams| {
        let mut p = p.clone();
        (p.gw, p.gh, p.tect.seed, p.map_width_km, p.use_gpu) = (256, 164, 4, 200.0, false);
        cartalith_engine::resolve_peak(&mut p);
        p
    };
    let land = |p: &cartalith_engine::WorldParams| height_digest(&cartalith_engine::generate_terrain(p).field);
    let new = land(&settled(&params::defaults()));
    let reopened = |state: &serde_json::Value| {
        // The live table as it may stand, a fix off: opening settles it.
        let mut live = params::defaults();
        for k in FIXES {
            assert!(params::set(&mut live, k, Value::Bool(false)) == params::Outcome::Applied, "{k}");
        }
        params::apply_saved_state(&mut live, state);
        live
    };
    let own = reopened(&params::save_state(&params::defaults()));
    assert_eq!(own, params::defaults(), "the app's own project reopens as itself");
    assert_eq!(land(&settled(&own)), new, "and regenerates equal to itself");
    let mut says_off = params::save_state(&params::defaults());
    FIXES.iter().for_each(|k| says_off[params::NATIVE_PARAMS_KEY][*k] = serde_json::json!(false));
    for (what, state) in [("lacks the keys", old_save_without(&FIXES)), ("says false", says_off)] {
        let p = reopened(&state);
        assert_eq!(FIXES.map(|k| params::get(&p, k)), FIXES.map(|_| Some(Value::Bool(true))), "a save that {what}");
        assert_eq!(land(&settled(&p)), new, "a save that {what}");
    }
    // Each fix moves its world by itself, so the equalities above are worth something.
    for k in FIXES {
        let made: &dyn Fn(&cartalith_engine::WorldParams) -> cartalith_engine::WorldParams = match k {
            "gen.seam_fit" => &planet,
            "gen.largest_sea_open" => &inland_sea,
            "gen.collapse_below_sea" => &sunken_caldera,
            "volc.lava_course" => &lava_coast,
            // They move towns and no land: `rock_column_tests::a_new_civilisation_is_placed_on_the_rock_that_lies_open` holds the one,
            // `crater_keep_out_tests` the other.
            "civ.rock_column" | "civ.crater_keep_out" => continue,
            _ => &settled,
        };
        let mut p = params::defaults();
        params::set(&mut p, k, Value::Bool(false));
        assert_eq!(FIXES.map(|q| params::get(&p, q)), FIXES.map(|q| Some(Value::Bool(q != k))), "each key reads and writes its own switch");
        assert_ne!(land(&made(&p)), land(&made(&params::defaults())), "{k} moves nothing here: the fixture does not hold it");
    }
}

/// Protects: CB-9's save rule (2026-12-21; `DECISIONS.md` section 7p, Rulings KM O4, LA (am) and (ap)). A save made
/// before the causal belts carries none of the three keys: it loads all three off and regenerates the terrain it was
/// made with, bit for bit but for R1.5's fixes (the literal is the digest the build BEFORE the flip, `238ec842`, generated for the same
/// world from `params::defaults()`: recorded, not computed here); the offer lists all three, and writing today's
/// defaults for them leaves nothing to offer. A new world gets all three on, and its terrain differs. A Classic world
/// (no World Structure) never reads them: its digest is the pre-flip build's too.
/// MUTATION: `LOADS_WHEN_ABSENT`'s `tect.belt_causal` row to `Bool(true)` (red: the load, and through the coupled
/// `set_fn` all three on).
#[test]
fn an_old_save_without_the_causal_belts_regenerates_as_made_and_is_offered_all_three() {
    const BELTS: [&str; 3] = ["tect.belt_causal", "tect.belt_sheets", "tect.belt_rock"];
    // Recorded at `238ec842` (pre-flip): `small_world(params::defaults(), true)` and `(.., false)`, then 0x1480_114a_94c4_376c and
    // 0x98ff_81e4_39e9_bb4f. RE-BASELINED 2026-12-22, for the 300 m cap on lava domes (owner Ruling LC item 35, a fix with no
    // switch, so it reaches old saves too): both worlds have a dome, 3 km a cell wide here, and nothing else in them moved
    // (`stage_reference.txt`'s re-record of the same day shows the stages).
    const OLD_EARTH: u64 = 0x2a14_ec40_a2bf_81e5; // 0x1cb0_c51d_202c_0989 before the maths calls of erosion (FX-10d, 2026-12-23; no switch)
    const OLD_CLASSIC: u64 = 0x2a09_81f2_61f5_dc1a; // 0x208c_1e74_0e96_eaa0 before the maths calls of erosion (FX-10d, 2026-12-23; no switch)
    let state = old_save_without(&BELTS);
    assert_eq!(params::rules_absent_from(&state), BELTS.to_vec());
    let (mut p, behind) = offer_for(&state);
    // The digests are of the belts' rule alone. R1.5's fixes reach an old save too, by ruling, so its terrain is not bit for bit the old one any more
    // (`params::R15_FIXES`; `an_old_save_regenerates_with_the_fixes`); they are off here, as they were when the digests were recorded.
    let before_fixes = |mut q: cartalith_engine::WorldParams| {
        (q.causal_tail, q.crater.own_age, q.volc.age_weathering, q.volc.young_after_ice) = (false, false, false, false);
        (q.geology_cover, q.rebound_lifts_beds, q.collapse_below_sea, q.relief_reads_rock) = (false, false, false, false);
        (q.volc.height_limit, q.volc.lava_course, q.sea_floor_earth, q.civ.crater_keep_out) = (false, false, false, false);
        q
    };
    let old = cartalith_engine::generate_terrain(&small_world(before_fixes(p.clone()), true));
    let classic = cartalith_engine::generate_terrain(&small_world(before_fixes(params::defaults()), false));
    assert_eq!((old.field.len(), classic.field.len()), (256 * 164, 256 * 164), "the probe generated nothing");
    eprintln!("old save earth digest {:#018x}, classic digest {:#018x}", height_digest(&old.field), height_digest(&classic.field));
    assert_eq!((p.tect.belt_causal, p.tect.belt_sheets, p.tect.belt_rock), (false, false, false), "an old save loads the belts off");
    assert_eq!(height_digest(&old.field), OLD_EARTH, "but for R1.5's fixes, an old save regenerates the terrain it was made with");
    assert_eq!(height_digest(&classic.field), OLD_CLASSIC, "a Classic world never reads the belt switches");
    assert_eq!(behind, BELTS.to_vec(), "the offer lists all three, in LOADS_WHEN_ABSENT order");
    let app = params::defaults();
    for k in &behind {
        params::set(&mut p, k, params::get(&app, k).unwrap());
    }
    assert_eq!((p.tect.belt_causal, p.tect.belt_sheets, p.tect.belt_rock), (true, true, true), "Update writes all three on");
    assert!(params::rules_behind(&p, &params::rules_absent_from(&state)).is_empty(), "nothing left to offer once updated");
    let new = cartalith_engine::generate_terrain(&small_world(before_fixes(params::defaults()), true));
    assert_ne!(height_digest(&new.field), OLD_EARTH, "a new Earth-like world is made with the causal belts");
}

/// Protects: Ruling LA (ap) (owner, 2026-12-21): the three belt switches move together, so no surface can make the
/// half pipeline the app never ships (causal belts without their sheets and rock). Writing `tect.belt_causal` writes
/// all three; a save is still loaded exactly as written, whatever its keys' order (a world from the owner's early
/// trials, causal on with no sheets or rock keys, loads sheets and rock off, as it was generated), and the offer for
/// such a world lists the two it lacks; a save with an explicit causal `false` that predates the other two is offered
/// all three (one group). MUTATIONS: `tect.belt_causal`'s `set_fn` writing only itself (red: the first block);
/// `apply_saved_state` without its after-the-loop absent pass (red: the early-trial load); `rules_behind` without the
/// group clause (red: the last block).
#[test]
fn the_three_belt_switches_move_together_but_load_as_saved() {
    let mut p = params::defaults();
    assert_eq!(params::set(&mut p, "tect.belt_causal", Value::Bool(false)), Outcome::Applied);
    assert_eq!((p.tect.belt_causal, p.tect.belt_sheets, p.tect.belt_rock), (false, false, false), "off writes all three");
    assert_eq!(params::set(&mut p, "tect.belt_causal", Value::Bool(true)), Outcome::Applied);
    assert_eq!((p.tect.belt_causal, p.tect.belt_sheets, p.tect.belt_rock), (true, true, true), "on writes all three");

    let mut early = old_save_without(&["tect.belt_sheets", "tect.belt_rock"]);
    early[params::NATIVE_PARAMS_KEY]["tect.belt_causal"] = serde_json::json!(true);
    let (q, behind) = offer_for(&early);
    assert_eq!((q.tect.belt_causal, q.tect.belt_sheets, q.tect.belt_rock), (true, false, false), "loaded as saved");
    assert_eq!(behind, vec!["tect.belt_sheets", "tect.belt_rock"]);

    let mut explicit = params::save_state(&params::defaults());
    let block = explicit[params::NATIVE_PARAMS_KEY].as_object_mut().unwrap();
    for k in ["tect.belt_causal", "tect.belt_sheets", "tect.belt_rock"] {
        block.insert(k.to_string(), serde_json::json!(false));
    }
    let (q, behind) = offer_for(&explicit);
    assert_eq!((q.tect.belt_causal, q.tect.belt_sheets, q.tect.belt_rock), (false, false, false), "explicit offs load off");
    assert!(behind.is_empty(), "explicit answers are not an old save: {behind:?}");

    let mut mid = old_save_without(&["tect.belt_sheets", "tect.belt_rock"]);
    mid[params::NATIVE_PARAMS_KEY]["tect.belt_causal"] = serde_json::json!(false);
    assert_eq!(offer_for(&mid).1, vec!["tect.belt_causal", "tect.belt_sheets", "tect.belt_rock"], "the group is offered whole");
}

/// Protects: the offer's conditions, one per branch of `rules_absent_from` and `rules_behind`: a save that carries the
/// key (an explicit 0 is somebody's answer), a rule the user changed by hand since opening, a rule whose load-absent
/// value is already today's default (`integrate_drainage` loads on), and a settings row (`civ.garrison_exposure_scale`,
/// never a rule) are none of them offered; boolean rules are (`civ.city_states`, off when absent, on by default).
#[test]
fn the_offer_lists_only_rules_the_save_predates_still_at_their_old_value() {
    let mut explicit = params::save_state(&params::defaults());
    explicit[params::NATIVE_PARAMS_KEY]["civ.border_friction"] = serde_json::json!(0.0);
    let (p, behind) = offer_for(&explicit);
    assert_eq!(p.civ.border_friction, 0.0);
    assert!(behind.is_empty(), "an explicit 0 is an answer, not an old save: {behind:?}");

    let state = old_save_without(&["civ.border_friction"]);
    let (mut p, _) = offer_for(&state);
    p.civ.border_friction = 0.3;
    assert!(params::rules_behind(&p, &params::rules_absent_from(&state)).is_empty(), "a value set by hand is kept");

    let state = old_save_without(&["integrate_drainage"]);
    assert_eq!(params::rules_absent_from(&state), vec!["integrate_drainage"]);
    assert!(offer_for(&state).1.is_empty(), "integrate_drainage loads on, today's default");

    let state = old_save_without(&["civ.garrison_exposure_scale"]);
    assert!(params::rules_absent_from(&state).is_empty(), "a setting is never a rule");

    let state = old_save_without(&["civ.border_friction", "civ.city_states"]);
    assert_eq!(offer_for(&state).1, vec!["civ.border_friction", "civ.city_states"], "LOADS_WHEN_ABSENT order");
}

/// Protects: the HN-only branch of the offer, which no real save reaches since Ruling JF (every real pre-HN save also
/// predates `civ.border_friction` and the rest, so it gets JF's card): a synthetic save written with every rule
/// EXCEPT the three town switches (Ruling HN's `civ.bank_sites`, Ruling HS's `urban_coastal_setback` and
/// `urban_floodplain_setback`) is offered exactly those three, in `LOADS_WHEN_ABSENT` order (the setbacks first), and nothing from JF's
/// list; one lacking only `civ.bank_sites` is offered only it (HN's own key, `offer_key_suffix`'s `""`). The three
/// loaded values are the absent ones (off), so the rows would be offered; the literals are the keys themselves.
#[test]
fn a_save_lacking_only_the_town_switches_is_offered_only_those() {
    let town = ["civ.bank_sites", "urban_coastal_setback", "urban_floodplain_setback"];
    let state = old_save_without(&town);
    let (p, behind) = offer_for(&state);
    assert!(!p.civ.bank_sites && !p.urban_coastal_setback && !p.urban_floodplain_setback, "absent loads the old, off behaviour");
    assert_eq!(behind, vec!["urban_coastal_setback", "urban_floodplain_setback", "civ.bank_sites"], "only the town switches, in `LOADS_WHEN_ABSENT` order (HS's two rows precede HN's), nothing beyond HN and HS");
    let state = old_save_without(&["civ.bank_sites"]);
    assert_eq!(offer_for(&state).1, vec!["civ.bank_sites"], "HN alone");
}

/// Protects: Ruling JF's "in plain words": the old-world card names each offered rule by its `PARAMS` label
/// (`get_param_info`), so every rule row of `LOADS_WHEN_ABSENT` must have a row in `PARAMS` with a non-empty label.
#[test]
fn every_offered_rule_has_a_label() {
    let mut all = params::save_state(&params::defaults());
    all[params::NATIVE_PARAMS_KEY] = serde_json::json!({});
    let rules = params::rules_absent_from(&all);
    assert!(rules.contains(&"civ.border_friction") && rules.contains(&"civ.bank_sites"), "{rules:?}");
    for k in rules {
        let spec = params::PARAMS.iter().find(|s| s.key == k).unwrap_or_else(|| panic!("{k} has no PARAMS row"));
        assert!(!spec.label.trim().is_empty(), "{k} has no label");
    }
}
