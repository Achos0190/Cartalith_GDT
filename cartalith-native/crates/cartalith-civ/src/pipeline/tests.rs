//! `TIMELINE_SCOPE.md` §7 success criterion 2: `civ_add_year`/`civ_goto_year`/`civ_remove_year` must reproduce the reference's
//! own snapshot semantics; and the belief layer's and the custom religions' half that stands on [`CivData`]. The tests that also
//! need `civ_merge` or `religion_shares` are in `cartalith-godot`'s `civ_timeline_tests`.

use super::fixtures::{FRESH, OLD, empty_civ, linked_pair, mk_settlement, tagged};
use super::*;
use crate::religion_profile::Membership;

/// Protects: `civ_add_year` on an empty timeline seeds it with the live settlements and claims
/// and moves the cursor to the new year, and the snapshot-load round trip leaves the live claim
/// grid unchanged.
#[test]
fn add_year_on_an_empty_timeline_seeds_it_with_the_live_state_and_jumps_to_it() {
    let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![0, 3, 0]);
    civ.civ_add_year(-1200);
    assert_eq!(civ.year, -1200);
    assert_eq!(civ.timeline.len(), 1);
    let snap = &civ.timeline[0];
    assert_eq!(snap.year, -1200);
    assert_eq!(snap.settlements.len(), 1);
    assert_eq!(snap.settlements[0].name, "Alpha");
    // civGotoYear's own snapshot-load roundtrip must not have altered the
    // live territory it was just captured from.
    assert_eq!(civ.territory, vec![0, 3, 0]);
}

/// Protects: `TIMELINE_SCOPE.md` §7 criterion 2: adding a year first re-snapshots the active
/// year, so a live edit (a new settlement, a repainted cell) made while year 0 was active is in
/// year 0's record, and the live arrays are not rewound.
#[test]
fn add_year_never_loses_the_currently_active_years_live_edits() {
    let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![1, 0, 0]);
    civ.civ_add_year(0); // seeds year 0 with the live state above

    // Live-edit the always-current arrays (simulating manual editing while
    // year 0 is active) -- exactly what civAddYear's own carry-forward
    // step must snapshot before jumping away.
    civ.settlements.push(mk_settlement(2, 9, "Bravo"));
    civ.territory = vec![1, 0, 2];

    civ.civ_add_year(100); // jump to a brand new year
    assert_eq!(civ.year, 100);

    // Year 0's recorded snapshot must reflect the live edit made while it
    // was active, not the stale state from when it was first added --
    // `TIMELINE_SCOPE.md` §7 success criterion 2, verbatim ("adding a
    // year never loses the currently-active year's state").
    let y0 = civ.timeline.iter().find(|s| s.year == 0).unwrap();
    assert_eq!(y0.settlements.len(), 2, "year 0 must carry the Bravo edit");
    // Through the reconstruction since owner ruling 27 -- `territory` is a `TerritoryFrame`
    // now, and what a caller is owed is the raster, not the encoding.
    assert_eq!(
        crate::timeline::civ_territory_at(&civ.timeline, 0).unwrap(),
        vec![1, 0, 2]
    );

    // The live arrays themselves are untouched by any of this -- only
    // `territory` changes on a goto (civGotoYear never touches
    // settlements/ways).
    assert_eq!(civ.settlements.len(), 2);
}

/// Protects: a new year with no recorded year at or before it carries the nearest earlier
/// recorded year forward, and records its territory as an empty delta from that base (owner
/// ruling 27: unchanged years cost no raster copy).
#[test]
fn add_year_carries_forward_from_the_nearest_earlier_recorded_year() {
    let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![7, 7, 7]);
    civ.civ_add_year(0);
    civ.civ_add_year(500); // no year <=500 other than 0 -> carries year 0 forward

    let y500 = civ.timeline.iter().find(|s| s.year == 500).unwrap();
    assert_eq!(y500.settlements.len(), 1);
    assert_eq!(y500.settlements[0].name, "Alpha");
    assert_eq!(
        crate::timeline::civ_territory_at(&civ.timeline, 500).unwrap(),
        vec![7, 7, 7]
    );
    // ...and it carried forward as an EMPTY delta, not a second copy of the raster. This is
    // the ruling's own case ("if a position doesn't change for 50 years that's 50 datapoints
    // we do not need"), asserted on the encoding because that is what the change IS.
    assert_eq!(
        y500.territory,
        crate::timeline::TerritoryFrame::Delta { base_year: 0, cells: Vec::new() }
    );
}

/// Protects: `civ_add_year` records the roster's ag-tech/government and the place
/// overrides with the year (`SAVEFILE_COMPAT.md` §10.1); a government changed after
/// the year was recorded leaves that year's record alone, while the *next* recording
/// of the same year takes the new value; a year created by carry-forward inherits
/// the earlier year's record rather than today's.
#[test]
fn recording_a_year_keeps_its_institutions_and_later_edits_do_not_rewrite_them() {
    let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![1, 1, 1]);
    civ.faction_roster.0[1].government = "monarchy".to_string();
    civ.place_extras.0.insert(1, faction_roster::PlaceExtras { walls: Some(true), ..Default::default() });
    civ.civ_add_year(0);
    let rec0 = civ.timeline[0].record.clone();
    let inst0 = rec0.institutions.as_ref().expect("recorded from live state");
    assert_eq!(inst0[1].government, "monarchy");
    assert_eq!(rec0.place_overrides.as_ref().unwrap()[&1].walls, Some(true));

    // Today's government changes after year 0 was recorded.
    civ.faction_roster.0[1].government = "empire".to_string();
    civ.place_extras.0.clear();
    civ.civ_add_year(100); // re-snapshots the active year 0 from live state, then creates 100
    // The re-snapshot of the ACTIVE year is the documented way to refresh a record, so
    // year 0 now reads "empire"...
    assert_eq!(civ.timeline[0].record.institutions.as_ref().unwrap()[1].government, "empire");
    // ...and year 100, carried forward, holds the live value that was just recorded for
    // year 0, not a value read later.
    assert_eq!(civ.timeline[1].record, civ.timeline[0].record);

    // Now the cursor sits on year 100. Change today's government again and add year 200:
    // year 0 (not the active year) must keep "empire", untouched by the new edit.
    civ.faction_roster.0[1].government = "republic".to_string();
    civ.civ_add_year(200);
    assert_eq!(civ.timeline[0].record.institutions.as_ref().unwrap()[1].government, "empire");
    assert_eq!(civ.timeline[1].record.institutions.as_ref().unwrap()[1].government, "republic");
    assert_eq!(civ.timeline[2].record, civ.timeline[1].record, "200 carries 100's record");
    assert_eq!(civ.timeline[2].record.place_overrides, Some(Default::default()), "recorded: none");
}

/// Protects: adding a year that is already recorded does not duplicate it and does not move the
/// cursor, past re-snapshotting.
#[test]
fn add_year_on_an_already_recorded_year_does_not_duplicate_or_move_the_cursor() {
    let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![0, 0, 0]);
    civ.civ_add_year(0);
    civ.civ_add_year(200);
    civ.civ_goto_year(0); // move the cursor away from 200
    civ.civ_add_year(200); // 200 already exists -- must be a no-op past the resnapshot
    assert_eq!(civ.timeline.len(), 2);
    assert_eq!(
        civ.year, 0,
        "civ_add_year on an existing year must not move the cursor"
    );
}

/// Protects: `civ_goto_year` restores only the territory from the target snapshot and never the
/// live settlements or ways, as the reference's `civGotoYear` does.
#[test]
fn goto_year_never_mutates_settlements_or_ways_only_territory() {
    let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![0, 0, 0]);
    civ.civ_add_year(0); // year 0 snapshot: settlements=[Alpha], territory=[0,0,0]
    civ.civ_add_year(100); // year 100 carries [Alpha]/[0,0,0] forward unchanged; cursor=100

    // Diverge the LIVE arrays from BOTH recorded snapshots, so a goto that
    // incorrectly restored settlements from year 0's snapshot would be
    // caught (year 0's own snapshot still says "Alpha", never "live only").
    civ.settlements[0].name = "live only".to_string();
    civ.territory = vec![9, 9, 9];

    civ.civ_goto_year(0);
    assert_eq!(
        civ.territory,
        vec![0, 0, 0],
        "territory restored from year 0's snapshot"
    );
    assert_eq!(
        civ.settlements[0].name, "live only",
        "goto must never touch the live settlements array"
    );
}

/// Protects: removing the active year moves the cursor to the earliest remaining year (not
/// the next one) and to year 0 when none is left, as the reference's `next?next.year:0`
/// does; removing a year that was never recorded changes neither timeline nor cursor.
#[test]
fn removing_the_active_year_moves_the_cursor_to_the_earliest_left() {
    // (recorded years, the last one active; the year removed; the cursor after; years left)
    for (years, removed, cursor, left) in [
        (&[0, 100, 200][..], 200, 0, 2),
        (&[50], 50, 0, 0),
        (&[50], 9999, 50, 1),
    ] {
        let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha")], vec![0, 0, 0]);
        for &y in years {
            civ.civ_add_year(y);
        }
        assert_eq!(Some(&civ.year), years.last());
        civ.civ_remove_year(removed);
        assert_eq!((civ.year, civ.timeline.len()), (cursor, left), "{removed} out of {years:?}");
    }
}

// ---- RELIGION_DIFFUSION_SCOPE.md milestone 1, the half on `CivData` ----
//
// The model is tested in `cartalith_civ::belief`. What is
// tested here is the wiring: that the roster's two per-faction strings
// reach the model, that the layer is recognised as stale when the
// settlement list changes under it, and that "no layer" and "the model
// ran and found nothing" stay distinguishable. `civ_belief_run` the
// `#[func]` cannot run under `cargo test` (`civ_merge_tests` states why),
// so the `CivData` method it wraps is what is driven.

/// Protects: a fresh world has no belief layer, and `belief_current()` reports "no layer"
/// rather than an all-secular layer: absence is never encoded as a plausible value
/// (`MISTAKES.md`).
#[test]
fn belief_is_absent_until_it_is_run_and_never_defaults() {
    let civ = linked_pair();
    assert!(civ.belief.is_empty(), "compute_civilisation must not build the layer");
    assert!(
        civ.belief_current().is_none(),
        "an empty layer is `no layer`, not `everyone is secular`"
    );
}

/// Protects: a freshly seeded roster carries real default religions (wired 2026-09-23 via
/// `civ_default_religion`), so the first belief run seeds real faith and every settlement's
/// plurality starts as faction 1's `earth_mother`.
///
/// **Re-baselined 2026-09-23**: this used to be named
/// `the_shipped_roster_makes_a_run_report_no_faith_rather_than_an_empty_result`
/// and read "untouched roster: `FactionEntry::default_for` gives every
/// faction religion `\"none\"`" -- true before this date, and false
/// after: `FactionEntry::default_for` now calls
/// `cartalith_civ::roster::civ_default_religion` for every faction but
/// `0`, and `linked_pair`'s faction 1 (culture `"imperial"`, unthemed)
/// lands on `"earth_mother"` -- the second of the seven-way tie,
/// `faction_index % 7 == 1`. A freshly-seeded roster now reports real
/// faith on its very first run. The "no layer" vs "the layer ran and
/// found nothing" distinction this test exists for is now covered
/// explicitly by
/// `an_all_none_roster_still_reports_no_faith_rather_than_an_empty_result`
/// below, which sets `"none"` by hand rather than relying on the shipped
/// default.
#[test]
fn the_shipped_roster_now_seeds_real_faith_from_its_wired_default() {
    let mut civ = linked_pair();
    assert_eq!(civ.faction_roster.0[1].religion, "earth_mother");
    let (n, seeded, any_faith) = civ.civ_belief_run(50, &[]);
    assert_eq!(n, 2);
    assert!(seeded, "the first run seeds");
    assert!(any_faith, "the wired default religion gives faction 1 real faith to spread");
    assert!(civ.belief_current().is_some());
    for s in civ.belief.iter() {
        assert_eq!(crate::belief::religion_key(s.plurality()), Some("earth_mother"));
    }
}

/// Protects: with every faction's religion set to "none" a run reports `any_faith == false` and
/// yields an all-secular layer that still exists, keeping "no layer" and "the model ran and
/// found nothing" distinguishable.
///
/// The "no layer" vs "the layer ran and found nothing" distinction the
/// milestone this module's own comment names exists to preserve --
/// exercised on an explicit all-`"none"` roster now that a freshly
/// seeded one is no longer that case by default (wired 2026-09-23, see
/// [`the_shipped_roster_now_seeds_real_faith_from_its_wired_default`]).
#[test]
fn an_all_none_roster_still_reports_no_faith_rather_than_an_empty_result() {
    let mut civ = linked_pair();
    assert!(civ.faction_roster.set_field(1, "religion", "none"));
    let (n, seeded, any_faith) = civ.civ_belief_run(50, &[]);
    assert_eq!(n, 2);
    assert!(seeded, "the first run seeds");
    assert!(
        !any_faith,
        "with every faction's religion at None there is nothing to spread -- and this \
         `false` is the sentence a surface must show instead of a blank breakdown"
    );
    assert!(civ.belief_current().is_some(), "the layer exists; it is just all-secular");
    for s in civ.belief.iter() {
        assert_eq!(
            crate::belief::religion_key(s.plurality()),
            Some("none")
        );
    }
}

/// Protects: a hand-set faction religion reaches the belief model, seeds its own settlement
/// wholly, and spreads to a neighbouring faction's town down the road network only; with the
/// road removed there is no exposure, proving the graph is the roads and not proximity.
#[test]
fn a_hand_set_faction_religion_reaches_the_model_and_spreads_down_a_road() {
    let mut civ = linked_pair();
    civ.settlements[1].placement.faction = 2;
    assert!(civ.faction_roster.set_field(1, "religion", "sun_cult"));
    assert!(civ.faction_roster.set_field(1, "culture", "desert"));
    assert!(civ.faction_roster.set_field(2, "culture", "desert"));

    let (_, _, any_faith) = civ.civ_belief_run(0, &[]);
    assert!(any_faith, "faction 1's settlement seeds wholly into the sun cult");
    let sun = crate::belief::religion_index("sun_cult").unwrap();
    assert_eq!(civ.belief[0].share[sun], 1.0);
    assert_eq!(civ.belief[1].share[sun], 0.0, "faction 2 starts unaffiliated");

    // Now let it run. The road is the only thing connecting them.
    civ.civ_belief_run(40, &[]);
    assert!(
        civ.belief[1].share[sun] > 0.0,
        "the faith must cross the road into the neighbouring faction's town"
    );
    assert!(civ.belief[0].share[sun] > civ.belief[1].share[sun]);

    // And with the road removed it must not, which is what proves the
    // graph is the road network rather than proximity.
    let mut isolated = linked_pair();
    isolated.settlements[1].placement.faction = 2;
    assert!(isolated.faction_roster.set_field(1, "religion", "sun_cult"));
    isolated.ways.clear();
    isolated.civ_belief_run(40, &[]);
    assert_eq!(
        isolated.belief[1].share[sun], 0.0,
        "with no way between them there is no exposure, so no conversion"
    );
}

/// Protects: FACTION_HUB_DESIGN.md §6 R1's boundary rule. A faction
/// holding a custom religion must give the engine exactly what holding
/// its base religion gives -- the same belief seed and diffusion, the same
/// power-axis flags, the same relations faith column -- and switching
/// between the two must not re-seed a run (same engine input). Editing the
/// custom religion's base must re-seed. If the resolver were bypassed the
/// `custom:` key would read as an unknown faith (no adherents) and every
/// equality here would break.
#[test]
fn a_custom_religion_behaves_exactly_as_its_base_religion() {
    use crate::religion_library::custom_religion_key;
    let base = |civ: &mut CivData| {
        civ.settlements[1].placement.faction = 2;
        assert!(civ.faction_roster.set_field(1, "religion", "sun_cult"));
        assert!(civ.faction_roster.set_field(2, "religion", "old_gods"));
    };
    let mut plain = linked_pair();
    base(&mut plain);
    let mut custom = linked_pair();
    base(&mut custom);
    let id = custom.religions.create("Church of the Dawn", "sun_cult", (200, 150, 40), "").unwrap();
    let key = custom_religion_key(id);
    let CivData { faction_roster, religions, .. } = &mut custom;
    assert!(faction_roster.set_religion(1, &key, religions));
    assert_eq!(custom.faction_roster.0[1].religion, key, "stored as the custom choice");

    // Every engine-facing column is identical.
    assert_eq!(
        custom.faction_roster.engine_religions(&custom.religions),
        plain.faction_roster.engine_religions(&plain.religions)
    );
    assert_eq!(
        custom.faction_roster.has_religion_flags(&custom.religions),
        plain.faction_roster.has_religion_flags(&plain.religions)
    );
    assert_eq!(custom.belief_key(), plain.belief_key());

    // And the model's answer is identical, seed and 40 years of diffusion.
    assert_eq!(custom.civ_belief_run(40, &[]), plain.civ_belief_run(40, &[]));
    assert_eq!(custom.belief, plain.belief);
    let sun = crate::belief::religion_index("sun_cult").unwrap();
    assert!(custom.belief[0].share[sun] > 0.5, "the custom religion's faction seeds its BASE faith");

    // Switching between the custom religion and its own base is the same
    // engine input: the run is kept, not discarded.
    assert!(custom.faction_roster.set_field(1, "religion", "sun_cult"));
    assert!(custom.belief_current().is_some(), "same engine key, no re-seed");
    let CivData { faction_roster, religions, .. } = &mut custom;
    assert!(faction_roster.set_religion(1, &key, religions));
    assert!(custom.belief_current().is_some());

    // Changing the custom religion's base IS a change of engine input.
    custom.religions.edit(id, None, Some("flame_creed"), None, None).unwrap();
    assert!(custom.belief_current().is_none(), "a base edit makes the layer stale");
    let (_, seeded, _) = custom.civ_belief_run(0, &[]);
    assert!(seeded);
    let flame = crate::belief::religion_index("flame_creed").unwrap();
    assert_eq!(custom.belief[0].share[flame], 1.0);
}

/// Protects: a dangling `custom:<id>` (its record gone, as a damaged
/// archive delivers it) behaves as no religion in the engine -- never as
/// a plausible faith -- and never panics anywhere on the belief path.
#[test]
fn a_dangling_custom_religion_behaves_as_none_and_does_not_panic() {
    let mut dangling = linked_pair();
    dangling.faction_roster.0[1].religion = "custom:41".to_string();
    let mut none = linked_pair();
    assert!(none.faction_roster.set_field(1, "religion", "none"));
    for (a, b) in dangling.faction_roster.0.iter_mut().zip(none.faction_roster.0.iter()).skip(2) {
        a.religion = b.religion.clone();
    }
    assert_eq!(
        dangling.faction_roster.engine_religions(&dangling.religions),
        none.faction_roster.engine_religions(&none.religions)
    );
    assert_eq!(dangling.faction_roster.has_religion_flags(&dangling.religions)[1], false);
    assert_eq!(dangling.civ_belief_run(10, &[]), none.civ_belief_run(10, &[]));
    assert_eq!(dangling.belief, none.belief);
    assert_eq!(dangling.religions.display_name("custom:41"), "Missing religion (custom:41)");
}

/// Protects: FH-R1's hover-card half -- `ruler_custom_religion_name` (the
/// source of `get_settlements`' `ruler_religion_name`) names a faction's
/// custom religion by its OWN name, and answers `None` (so the key is
/// omitted) for a built-in, a dangling reference and an out-of-range
/// faction. Display only: the engine column is unchanged. Mutation check:
/// resolving through `engine_key` (the base name) instead of the custom
/// name turns the first assertion red.
#[test]
fn the_ruler_of_a_settlement_reports_a_custom_religions_own_name() {
    let mut civ = linked_pair();
    let id = civ.religions.create("Church of the Dawn", "sun_cult", (200, 150, 40), "").unwrap();
    let key = crate::religion_library::custom_religion_key(id);
    let CivData { faction_roster, religions, .. } = &mut civ;
    assert!(faction_roster.set_religion(1, &key, religions));
    assert_eq!(civ.ruler_custom_religion_name(1), Some("Church of the Dawn"));
    assert_eq!(
        civ.faction_roster.engine_religions(&civ.religions)[1],
        "sun_cult",
        "behaviour is still the base's"
    );
    assert!(civ.faction_roster.set_field(2, "religion", "sun_cult"));
    assert_eq!(civ.ruler_custom_religion_name(2), None, "a built-in has no custom name");
    civ.faction_roster.0[1].religion = "custom:41".to_string();
    assert_eq!(civ.ruler_custom_religion_name(1), None, "a dangling reference is not a name");
    assert_eq!(civ.ruler_custom_religion_name(-1), None);
    assert_eq!(civ.ruler_custom_religion_name(999), None);
}

/// Protects: a religion change on a faction after a run forces a re-seed of
/// the belief layer (and reverting it, or a rename, does not).
///
/// The regression `_belief_probe.gd` found, as a test that runs in CI.
///
/// Setting a faction's religion is the **only** way a religion is ever
/// set in this app, and it always happens after the world exists. A
/// version of `civ_belief_run` that re-seeded on a settlement-count
/// change alone made the entire feature inert: the probe's own line was
/// `after setting faction 1 to sun_cult -> any_faith: false`.
#[test]
fn changing_a_factions_religion_after_a_run_re_seeds_the_layer() {
    let mut civ = linked_pair();
    // Explicit all-None start: the shipped roster is no longer this by
    // default (wired 2026-09-23 -- see
    // `the_shipped_roster_now_seeds_real_faith_from_its_wired_default`),
    // and this test's own claim is about re-seeding on a religion
    // CHANGE, not about what a fresh roster happens to start at.
    assert!(civ.faction_roster.set_field(1, "religion", "none"));
    let (_, _, any_faith) = civ.civ_belief_run(50, &[]);
    assert!(!any_faith, "faction 1 was explicitly set to no religion");

    // The user opens the Faction Inspector and picks a religion.
    assert!(civ.faction_roster.set_field(1, "religion", "sun_cult"));
    assert!(
        civ.belief_current().is_none(),
        "the layer is now stale against the roster it was seeded from, so every reader \
         must see `no layer` rather than the world's previous faith"
    );

    let (_, seeded, any_faith) = civ.civ_belief_run(50, &[]);
    assert!(seeded, "a religion change must force a re-seed");
    assert!(any_faith, "and the new religion must actually reach the model");
    let sun = crate::belief::religion_index("sun_cult").unwrap();
    assert_eq!(civ.belief[0].share[sun], 1.0);

    // Changing it back invalidates again -- the check is on the column,
    // not on a one-way "has ever been edited" flag.
    assert!(civ.faction_roster.set_field(1, "religion", "none"));
    assert!(civ.belief_current().is_none());
    let (_, _, any_faith) = civ.civ_belief_run(10, &[]);
    assert!(!any_faith);

    // A field that is not `religion` must NOT invalidate: re-seeding on
    // every roster touch would silently reset the simulation whenever
    // somebody renamed a faction.
    assert!(civ.faction_roster.set_field(1, "religion", "old_gods"));
    civ.civ_belief_run(5, &[]);
    let before = civ.belief.clone();
    assert!(civ.faction_roster.set_field(1, "name", "The Concord"));
    assert!(civ.belief_current().is_some(), "a rename is not a religion change");
    let (_, seeded, _) = civ.civ_belief_run(0, &[]);
    assert!(!seeded);
    assert_eq!(civ.belief, before, "a rename must not restart the simulation");
}

/// Protects: appending a settlement after a run makes `belief_current()` return "no layer" (a
/// stale layer is wrong information, not partial information) and the next run re-seeds at the
/// new length.
#[test]
fn editing_the_settlement_list_invalidates_a_finished_run() {
    let mut civ = linked_pair();
    assert!(civ.faction_roster.set_field(1, "religion", "old_gods"));
    civ.civ_belief_run(10, &[]);
    assert!(civ.belief_current().is_some());

    // The Settlement tool appends. The layer is now one row short and
    // must read as absent rather than mis-aligning Gamma's adherence
    // onto Beta.
    civ.settlements.push(mk_settlement(3, 20, "Gamma"));
    assert!(
        civ.belief_current().is_none(),
        "a stale layer is wrong information, not partial information"
    );

    // A re-run re-seeds rather than extending, so nothing carries over
    // from a settlement list that no longer exists.
    let (n, seeded, _) = civ.civ_belief_run(0, &[]);
    assert_eq!(n, 3);
    assert!(seeded, "the length mismatch must force a re-seed");
    assert!(civ.belief_current().is_some());
}

/// Protects: two belief runs of 12 then 8 years equal one run of 20 years and the second does
/// not re-seed: advancing the world continues the simulation rather than restarting it.
#[test]
fn a_second_run_continues_rather_than_restarting() {
    let sun = crate::belief::religion_index("sun_cult").unwrap();
    let run_once = |years: u32| -> f64 {
        let mut civ = linked_pair();
        civ.settlements[1].placement.faction = 2;
        civ.faction_roster.set_field(1, "religion", "sun_cult");
        civ.civ_belief_run(years, &[]);
        civ.belief[1].share[sun]
    };
    let mut split = linked_pair();
    split.settlements[1].placement.faction = 2;
    split.faction_roster.set_field(1, "religion", "sun_cult");
    split.civ_belief_run(12, &[]);
    let (_, seeded_again, _) = split.civ_belief_run(8, &[]);
    assert!(!seeded_again, "the second call must not re-seed");
    assert_eq!(
        split.belief[1].share[sun],
        run_once(20),
        "12 years then 8 must equal 20 -- otherwise `advance the world` silently \
         restarts the simulation"
    );
}

/// Tests of how a custom religion's name reaches the UI (`custom_religion_name`).
#[cfg(test)]
mod display_tests {
    use super::*;
    use crate::religion_library::ReligionLibrary;

    /// Protects: `custom_religion_name` answers only for a resolving
    /// `custom:<id>` -- never the base's name, a built-in's label or a
    /// "Missing religion" string. Mutation check: returning the base key for
    /// `Custom` (the old fall-back-to-base display) turns the first assertion
    /// red.
    #[test]
    fn only_a_resolving_custom_key_has_a_custom_name() {
        let mut lib = ReligionLibrary::new();
        let id = lib.create("Church of the Tide", "sea_lords", (1, 2, 3), "").unwrap();
        let key = custom_religion_key(id);
        assert_eq!(custom_religion_name(&lib, &key), Some("Church of the Tide"));
        assert_eq!(custom_religion_name(&lib, "sea_lords"), None);
        assert_eq!(custom_religion_name(&lib, "none"), None);
        assert_eq!(custom_religion_name(&lib, "custom:99"), None);
        assert_eq!(custom_religion_name(&lib, "custom:x"), None);
    }
}

/// Tests of R2-3's bridge logic that need no live engine: the all-or-nothing
/// edit across R1 members and axes.
#[cfg(test)]
mod axes_tests {
    use super::*;

    /// Protects: `religion_edit` is all-or-nothing across both halves. A base
    /// change to `none` with new overrides writes nothing (the name in the
    /// same call included); a base change to `none` that also clears every
    /// override is legal; overrides alone are written.
    #[test]
    fn an_edit_with_axes_is_all_or_nothing() {
        let mut civ = crate::pipeline::fixtures::empty_civ(Vec::new(), Vec::new());
        let id = civ.religions.create("Tide", "sea_lords", (1, 2, 3), "").unwrap();
        let birth = AxisOverrides { membership: Some(Membership::Birth), ..Default::default() };
        civ.religion_edit(id, None, None, None, None, Some(birth.clone())).unwrap();
        assert_eq!(civ.religions.get(id).unwrap().axes, birth);
        let before = civ.religions.clone();
        assert_eq!(
            civ.religion_edit(id, Some("Renamed"), Some("none"), None, None, Some(birth.clone())),
            Err(ReligionError::AxesOnNoReligion)
        );
        assert_eq!(civ.religions, before, "nothing written");
        assert_eq!(civ.religion_edit(id, None, Some("none"), None, None, None), Err(ReligionError::AxesOnNoReligion));
        // The R1 half would succeed alone (a fresh religion has no overrides
        // to block a base change), the axes half fails: nothing is written.
        let fresh = civ.religions.create("Fresh", "sun_cult", (1, 1, 1), "").unwrap();
        let before = civ.religions.clone();
        assert_eq!(
            civ.religion_edit(fresh, Some("Fresher"), Some("none"), None, None, Some(birth.clone())),
            Err(ReligionError::AxesOnNoReligion)
        );
        assert_eq!(civ.religions, before, "the successful R1 half is not kept either");
        civ.religion_edit(id, None, Some("none"), None, None, Some(AxisOverrides::default())).unwrap();
        let d = civ.religions.get(id).unwrap();
        assert_eq!((d.base_key.as_str(), d.axes.is_empty()), ("none", true));
    }
}

/// Protects: a faction's own identity colour is what every map and list draws, and a faction without one, or past the roster, has
/// the palette's. MUTATION: `faction_rgb` that never looks at `color_override`.
#[test]
fn a_factions_own_colour_goes_before_the_palettes() {
    let mut civ = empty_civ(Vec::new(), Vec::new());
    civ.faction_roster.0[2].color_override = Some((10, 20, 30));
    assert_eq!((civ.faction_rgb(2), civ.faction_rgb(1), civ.faction_rgb(99)), ((10, 20, 30), FACTION_RGB[0], faction_rgb_default(99)));
}

/// Protects: a place stands in the recorded year it was founded in and is taken out of the earlier ones only. MUTATION: `f >= y`
/// for `f > y` in `prune_unfounded`.
#[test]
fn a_place_stands_from_the_year_of_its_founding() {
    let mut civ = empty_civ(vec![mk_settlement(1, 0, "Alpha")], vec![0; 4]);
    for y in [100, 200, 300] {
        civ.civ_add_year(y);
    }
    civ.place_extras.set_founded(1, Some(200));
    civ.prune_unfounded();
    assert_eq!(civ.timeline.iter().map(|s| (s.year, s.settlements.len())).collect::<Vec<_>>(), [(100, 0), (200, 1), (300, 1)]);
}

/// Protects: a town under a custom religion gets the building its base religion has. MUTATION: `town_faith` that asks for the rite
/// of the stored `custom:` key, which has none.
#[test]
fn a_custom_religions_town_builds_as_its_base() {
    let mut civ = empty_civ(vec![mk_settlement(1, 0, "Alpha")], Vec::new());
    let id = civ.religions.create("Church of the Tide", "sea_lords", (1, 2, 3), "").unwrap();
    let CivData { faction_roster, religions, .. } = &mut civ;
    assert!(faction_roster.set_religion(1, &custom_religion_key(id), religions));
    assert_eq!(civ.town_faith(&civ.settlements[0]), Some("shrine"));
}

/// Tests of `CivData::belief_regime`, R2-3's bridge from the roster to the
/// belief step.
#[cfg(test)]
mod regime_tests {
    use crate::pipeline::fixtures::{empty_civ, mk_settlement};
    use crate::religion_library::custom_religion_key;
    use crate::religion_profile::{AxisOverrides, Locus, Membership};

    /// Protects: the regime maps a faction's settlements to a variant table
    /// only when that faction holds a custom religion overriding a
    /// belief-read axis; an unedited custom religion, a recorded-only
    /// override and a built-in all leave the regime uniform. Mutation check:
    /// a builder that never maps (`per_faction` all `None`) fails the second
    /// half.
    #[test]
    fn the_regime_maps_only_a_belief_reading_override() {
        let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha"), mk_settlement(2, 9, "Beta")], vec![]);
        civ.settlements[1].placement.faction = 2;
        assert!(civ.belief_regime().is_uniform(), "built-ins only");
        let id = civ.religions.create("Tide", "sea_lords", (1, 2, 3), "").unwrap();
        {
            let crate::pipeline::CivData { faction_roster, religions, .. } = &mut civ;
            assert!(faction_roster.set_religion(1, &custom_religion_key(id), religions));
        }
        assert!(civ.belief_regime().is_uniform(), "unedited custom religion");
        civ.religions
            .set_axes(id, AxisOverrides { locus: Some(Locus::Portable), ..Default::default() })
            .unwrap();
        assert!(civ.belief_regime().is_uniform(), "recorded-only override");
        civ.religions
            .set_axes(id, AxisOverrides { membership: Some(Membership::Birth), ..Default::default() })
            .unwrap();
        let r = civ.belief_regime();
        assert_eq!(r.terms.len(), 1);
        assert_eq!(r.of, vec![Some(0), None], "faction 1's settlement only");
    }

    /// Protects: R2-6's wiring. The default policy (plural) and a policy on a
    /// faction with no state religion leave the regime uniform; a real policy
    /// maps only that faction's settlements, and stacks over a custom
    /// variant's table when both apply (the table carries both the variant's
    /// retention for its own slot and the policy's minority multiplier).
    /// `set_field` refuses Unclaimed and an unknown key. Mutation check: a
    /// builder that ignores the policy fails the second assertion.
    #[test]
    fn a_policy_maps_its_faction_and_plural_maps_nothing() {
        let mut civ = empty_civ(vec![mk_settlement(1, 5, "Alpha"), mk_settlement(2, 9, "Beta")], vec![]);
        civ.settlements[1].placement.faction = 2;
        assert_eq!(civ.faction_roster.0[1].religious_policy, "plural");
        assert!(civ.belief_regime().is_uniform(), "plural everywhere");
        assert!(civ.faction_roster.set_field(1, "religious_policy", "persecuting"));
        let r = civ.belief_regime();
        assert_eq!(r.of, vec![Some(0), None]);
        assert!(!civ.faction_roster.set_field(0, "religious_policy", "persecuting"), "Unclaimed has no ruler");
        assert!(!civ.faction_roster.set_field(1, "religious_policy", "theocratic"));
        assert_eq!(civ.faction_roster.0[1].religious_policy, "persecuting", "a refusal writes nothing");
        // No state religion: nothing to establish.
        assert!(civ.faction_roster.set_field(1, "religion", "none"));
        assert!(civ.belief_regime().is_uniform());
        // Variant plus policy: one table carrying both.
        let id = civ.religions.create("Tide", "sea_lords", (1, 2, 3), "").unwrap();
        {
            let crate::pipeline::CivData { faction_roster, religions, .. } = &mut civ;
            assert!(faction_roster.set_religion(1, &custom_religion_key(id), religions));
        }
        civ.religions
            .set_axes(id, AxisOverrides { membership: Some(Membership::Birth), ..Default::default() })
            .unwrap();
        let r = civ.belief_regime();
        let t = &r.terms[r.of[0].unwrap()];
        let sea = crate::belief::religion_index("sea_lords").unwrap();
        let one = crate::belief::religion_index("one_god").unwrap();
        assert_eq!(t.retention(sea), 0.75, "the variant's own slot keeps its birth retention");
        assert_eq!(t.conversion(one), 0.1, "and a minority takes the persecuting multiplier");
        // An unknown key (a newer archive's) reads as no policy.
        civ.faction_roster.0[1].religious_policy = "future_policy".to_string();
        let r = civ.belief_regime();
        assert_eq!(r.terms[r.of[0].unwrap()].conversion(one), 1.0);
    }
}

/// Protects: a custom religion survives `civ_rebuild`'s two
/// roster-keeping merges with the roster that points into it -- a
/// Recompute must not leave a faction holding a dangling `custom:` key.
#[test]
fn the_religion_library_travels_with_the_roster_through_civ_merge() {
    for mode in [super::CivRebuild::Downstream, super::CivRebuild::Replace] {
        let mut old = linked_pair();
        let id = old.religions.create("Kept Faith", "old_gods", (1, 2, 3), "").unwrap();
        let key = crate::religion_library::custom_religion_key(id);
        let CivData { faction_roster, religions, .. } = &mut old;
        assert!(faction_roster.set_religion(1, &key, religions));
        let (merged, _) = super::civ_merge(mode, linked_pair(), old);
        assert_eq!(merged.faction_roster.0[1].religion, key);
        assert_eq!(merged.religions.engine_key(&key), "old_gods", "{mode:?}: the record came along");
    }
}

// ---- `religion_shares`: the share vector's own export ----
//
// OUTSTANDING_WORK.md §2.2. `get_settlements` itself cannot run here (it
// builds `VarDictionary`s), so what is tested is the decision it
// marshals: which religions are emitted, and which are left out.

/// Builds a `SettlementReligionState` from `(religion key, share)` pairs, panicking on a key
/// that is not in the roster; fixture only.
fn state_of(pairs: &[(&str, f64)]) -> crate::belief::SettlementReligionState {
    let mut share = [0.0f64; crate::belief::CIV_RELIGION_COUNT];
    for (k, v) in pairs {
        share[crate::belief::religion_index(k).expect("roster key")] = *v;
    }
    crate::belief::SettlementReligionState { share }
}

/// Protects: `religion_shares` emits every religion with a nonzero share in roster order and
/// omits exact zeros, while `none` is emitted when held, so an absent key means zero and a
/// present one is real data.
#[test]
fn religion_shares_omits_a_zero_and_keeps_every_real_one() {
    let s = state_of(&[("sun_cult", 0.7), ("old_gods", 0.3)]);
    assert_eq!(
        super::religion_shares(&s),
        vec![("sun_cult", 0.7), ("old_gods", 0.3)],
        "roster order, and the five religions with no share are not emitted as 0.0"
    );
    // The literal that matters: `none` is a roster key like any other and
    // is emitted when it is held, so its absence here is data.
    assert!(
        !super::religion_shares(&s).iter().any(|(k, _)| *k == "none"),
        "a share of exactly zero must not arrive looking like a held share"
    );
    assert_eq!(
        super::religion_shares(&state_of(&[("none", 0.6), ("sea_lords", 0.4)])),
        vec![("none", 0.6), ("sea_lords", 0.4)],
        "`none` is the unaffiliated remainder, not a missing value"
    );
}

/// Protects: a settlement wholly of one faith emits exactly that one religion at share 1.0.
#[test]
fn a_settlement_wholly_of_one_faith_emits_exactly_that_one() {
    let s = crate::belief::SettlementReligionState::wholly(
        crate::belief::religion_index("flame_creed").unwrap(),
    );
    assert_eq!(super::religion_shares(&s), vec![("flame_creed", 1.0)]);
}

/// Protects: at population 0 `adherents` is all zeros while `religion_shares` still carries the
/// real shares, which are population-independent.
///
/// The row's own case, and the reason the key exists: at population 0
/// `adherents` is empty for a settlement whose shares are real.
#[test]
fn population_zero_empties_adherents_and_leaves_the_shares_alone() {
    let s = state_of(&[("sun_cult", 0.75), ("old_gods", 0.25)]);
    assert!(
        s.adherents(0).iter().all(|&n| n == 0),
        "head-counts of nobody are nothing -- this is what makes the dictionary empty"
    );
    assert_eq!(
        super::religion_shares(&s),
        vec![("sun_cult", 0.75), ("old_gods", 0.25)],
        "the shares are population-independent and must survive the same settlement"
    );
}

/// Protects: a minority too small to be one person (1% of 10) is dropped by `adherents`
/// (largest-remainder rounding) yet kept by `religion_shares`, and every religion `adherents`
/// counts is also present in the shares.
///
/// `adherents` rounds; `religion_shares` does not. A minority too small to
/// be one person is present in exactly one of the two.
#[test]
fn a_minority_below_one_person_survives_in_shares_and_not_in_adherents() {
    let s = state_of(&[("none", 0.99), ("sun_cult", 0.01)]);
    let counts = s.adherents(10);
    assert_eq!(counts[crate::belief::religion_index("sun_cult").unwrap()], 0);
    assert_eq!(counts[crate::belief::RELIGION_NONE], 10, "largest remainder gives it all");
    assert_eq!(super::religion_shares(&s), vec![("none", 0.99), ("sun_cult", 0.01)]);
    // Stated as an invariant rather than as this one case: every religion
    // `adherents` counts is one `religion_shares` also carries, for a
    // share vector that sums to 1 -- which is what `belief_step`
    // maintains. The converse is exactly what this test disproves.
    for (r, &n) in counts.iter().enumerate() {
        let key = crate::belief::religion_key(r).unwrap();
        assert!(
            n == 0 || super::religion_shares(&s).iter().any(|(k, _)| *k == key),
            "{key} was counted but not shared"
        );
    }
}

/// Protects: a population-0 settlement linked to a populated one takes up its neighbour's faith
/// as a minority that only `religion_shares` can express; `adherents(0)` is all zeros.
///
/// The row's premise, built rather than assumed: a population-0
/// settlement linked to a populated one **does** take up its neighbour's
/// faith, and that minority is representable in `religion_shares` and in
/// nothing else this boundary emits. (`_shares_probe.gd` measures the
/// other half — on a real world the village add-ons have no populated
/// neighbour, so they stay wholly one faith.)
#[test]
fn a_population_zero_neighbour_holds_a_minority_only_the_shares_can_show() {
    let mut civ = linked_pair();
    civ.settlements[1].pop = 0; // the village add-on's own shape
    civ.settlements[1].placement.faction = 2;
    civ.faction_roster.set_field(1, "religion", "sun_cult");
    civ.faction_roster.set_field(2, "religion", "old_gods");
    civ.civ_belief_run(40, &[]);
    let shares = super::religion_shares(&civ.belief[1]);
    assert!(
        shares.iter().any(|&(k, v)| k == "sun_cult" && v > 0.0),
        "the populated neighbour's faith must reach it: {shares:?}"
    );
    assert!(
        shares.len() >= 2,
        "a settlement of nobody still holds a mixture: {shares:?}"
    );
    assert!(
        civ.belief[1].adherents(0).iter().all(|&n| n == 0),
        "and `adherents` can show none of it -- every head-count is zero"
    );
}

/// Protects: after a real 40-year run the emitted shares of every settlement still sum to 1.0
/// (within 1e-12) and are never empty, so the export loses nothing.
///
/// Not a restatement of `belief_step`'s renormalisation: what is asserted
/// is that the *export* loses nothing, so a shell reading only the
/// emitted keys still sees a whole settlement.
#[test]
fn the_emitted_shares_still_sum_to_one_after_a_real_run() {
    let mut civ = linked_pair();
    civ.settlements[1].placement.faction = 2;
    civ.faction_roster.set_field(1, "religion", "sun_cult");
    civ.faction_roster.set_field(2, "religion", "old_gods");
    civ.civ_belief_run(40, &[]);
    for (i, state) in civ.belief.iter().enumerate() {
        let emitted: f64 = super::religion_shares(state).iter().map(|(_, v)| v).sum();
        assert!(
            (emitted - 1.0).abs() < 1e-12,
            "settlement {i}: emitted shares sum to {emitted}, not 1.0"
        );
        assert!(
            !super::religion_shares(state).is_empty(),
            "settlement {i}: a covered settlement always holds something, even if it is `none`"
        );
    }
}

/// Protects: `civ_merge`'s `Routes` arm leaves the faction roster bit-identical, so a hand edit
/// (religion, government) made before Generate Roads is not overwritten by the fresh pass's
/// default roster.
///
/// `civ_merge`'s `Routes` arm never even names `faction_roster` -- this
/// pins that down rather than trusting the reading. A hand edit made
/// before "Generate Roads" must come out bit-identical, not just
/// unchanged in length.
#[test]
fn routes_never_touches_the_faction_roster() {
    let fresh = tagged(FRESH);
    let mut old = tagged(OLD);
    old.faction_roster.0[1].religion = "old_gods".to_string();
    old.faction_roster.0[1].government = "theocracy".to_string();
    let before = old.faction_roster.clone();

    let (merged, _) = civ_merge(CivRebuild::Routes, fresh, old);
    assert_eq!(merged.faction_roster, before, "never overwrites an existing faction");
}

/// Protects: the `#[func]`'s gate, as literals: the switch off never founds, on founds in recovery only
/// (collapse never). MUTATION: dropping either half of the `&&` turns a line red.
#[test]
fn only_the_switch_on_and_recovery_found_hamlets() {
    use crate::timeline::SimulateMode::{Collapse, Recovery};
    assert!(!junction_founding_on(false, Recovery));
    assert!(!junction_founding_on(false, Collapse));
    assert!(!junction_founding_on(true, Collapse));
    assert!(junction_founding_on(true, Recovery));
}

/// Tests of `province_cell_counts`, the per-province tally behind the Territory tab's "cells" column. Test code only.
#[cfg(test)]
mod province_cell_count_tests {
    use super::province_cell_counts;

    /// Protects: the Territory tab's per-province "cells" figure. Counts are per
    /// id, `0` (no province) and negatives are never reported, and an empty grid
    /// stays empty rather than becoming a plausible "0 cells".
    #[test]
    fn counts_each_province_and_skips_unowned_cells() {
        let grid = [0, 2, 2, 0, 5, 2, -1, 5, 0];
        assert_eq!(province_cell_counts(&grid), vec![(2, 3), (5, 2)]);
        assert_eq!(province_cell_counts(&[]), Vec::<(i32, i64)>::new());
        assert_eq!(province_cell_counts(&[0, 0, 0]), Vec::<(i32, i64)>::new());
    }
}

/// Tests for [`controlling_faction`], the per-cell faction pair `sample_cell` reports, over
/// hand-built rosters (no engine, no Godot types).
#[cfg(test)]
mod controlling_faction_tests {
    use super::{faction_roster::FactionRoster, controlling_faction};

    /// Protects: `sample_cell`'s `controlling_faction` pair staying OMITTED
    /// (`None`) over unclaimed land, ocean, a missing claim grid and an owner
    /// the roster does not hold, and present -- with the roster's own name, not
    /// a defaulted one -- over a claimed land or lake cell. Hand-built: a
    /// `seeded(3)` roster (index 0 = "Unclaimed" plus factions 1..=3, so ids
    /// 0..=3 exist and 4 does not) with factions 1 and 2 renamed, so a name
    /// read from the wrong index, or from the id's digits, fails. Encoding under test is `CivData::territory`'s: `0` unowned.
    #[test]
    fn controlling_faction_is_omitted_unless_a_claimed_non_ocean_cell() {
        let mut roster = FactionRoster::seeded(3);
        assert!(roster.set_field(1, "name", "The Concord"));
        assert!(roster.set_field(2, "name", "Veldmark"));
        let r = Some(&roster);
        // The `water_body` class codes the live map draws, as `Option<u8>`: `0` land, `1` ocean,
        // `2` lake (`build_water_bodies`'s classes; see `sample_water_word`). Spelled as literals
        // so a swapped arm in `controlling_faction` fails.
        const LAND: Option<u8> = Some(0);
        // Live water class `1` = ocean (see `LAND`).
        const OCEAN: Option<u8> = Some(1);
        // Live water class `2` = lake (see `LAND`).
        const LAKE: Option<u8> = Some(2);

        // Claimed land: the id and the roster's name for THAT id.
        assert_eq!(controlling_faction(Some(2), LAND, r), Some((2, "Veldmark".to_string())));
        assert_eq!(controlling_faction(Some(1), LAND, r), Some((1, "The Concord".to_string())));
        // A claimed lake cell stays inside the faction's territory.
        assert_eq!(controlling_faction(Some(1), LAKE, r), Some((1, "The Concord".to_string())));
        // No live water classification (a path with none): the claim alone decides.
        assert_eq!(controlling_faction(Some(2), None, r), Some((2, "Veldmark".to_string())));

        // Unclaimed land: 0 is "unowned", never a faction.
        assert_eq!(controlling_faction(Some(0), LAND, r), None);
        // Ocean, even over a stale owner id in the claim grid.
        assert_eq!(controlling_faction(Some(1), OCEAN, r), None);
        assert_eq!(controlling_faction(Some(0), OCEAN, r), None);
        // No claim grid at all (no civ layer / a grid that is not whole).
        assert_eq!(controlling_faction(None, LAND, r), None);
        // An owner id past the roster's end, and a missing roster.
        assert_eq!(controlling_faction(Some(4), LAND, r), None);
        assert_eq!(controlling_faction(Some(1), LAND, None), None);
        // A negative id is not a faction either.
        assert_eq!(controlling_faction(Some(-1), LAND, r), None);
    }
}

/// Tests for the claim-grid helpers [`claim_grid_known`] and [`faction_claimed_cells`], which
/// separate "the grid is unknown" from "the grid is known and the faction owns nothing".
#[cfg(test)]
mod claim_grid_tests {
    use super::{claim_grid_known, faction_claimed_cells};

    /// Protects: an unknown claim grid (empty, or the wrong size) counts as `None`, never
    /// `Some(0)`; a known grid counts per faction, and a faction owning nothing on a known grid is
    /// a real `Some(0)`.
    ///
    /// An unknown claim grid is `None`, never `Some(0)`; a known one counts,
    /// and a faction that claims nothing on a known grid is a real `Some(0)`.
    #[test]
    fn an_unknown_claim_grid_counts_as_unknown_not_zero() {
        let grid = [0, 2, 2, 1, 0, 2];
        assert_eq!(faction_claimed_cells(&grid, 3, 2, 2), Some(3));
        assert_eq!(faction_claimed_cells(&grid, 3, 2, 1), Some(1));
        assert_eq!(faction_claimed_cells(&grid, 3, 2, 5), Some(0), "known and empty is a real zero");
        assert_eq!(faction_claimed_cells(&[], 3, 2, 2), None, "an unrestored grid");
        assert_eq!(faction_claimed_cells(&grid[..5], 3, 2, 2), None, "a wrong-sized grid");
        assert!(claim_grid_known(&grid, 3, 2));
        assert!(!claim_grid_known(&[], 0, 0), "no world is not a known empty grid");
    }
}
