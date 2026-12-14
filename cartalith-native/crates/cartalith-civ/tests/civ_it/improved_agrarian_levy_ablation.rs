//! Scratch measurement for `OUTSTANDING_WORK.md`'s row "Military: DL Q8, the
//! `improvedAgrarian` levy below its band (measure first)" (Ruling DL's note on
//! Q8: *measure whether a bracket-3 levy term would remove the class and what
//! it would move (Kingdom B among them) before any build; no code is to change
//! under this answer*; `ECOLOGICAL_ARMY_TERM_SCOPE.md` section 10.15,
//! 2026-11-30).
//!
//! **Pins nothing and is `#[ignore]`d.** It reads the shipped model over the
//! 284 240-reading driver grid of
//! `manpower::tests::the_ordering_holds_across_the_driver_space_but_one_class`
//! on the `improvedAgrarian` row (bracket 3), and re-prices chain 2
//! **analytically** under candidate bracket-3 levy terms. That is exact
//! because the levy reach is read only by the emergency levy, and the field
//! army is the levy times a share that does not read the reach
//! (`manpower_with_levy_bonus`: `field = emergency * field_share`); chain 1's
//! standing army reads neither. Control: the reach reconstructed from the
//! printed drivers, `clamp(LEVY_BASE + LEVY_STATE s + LEVY_LOGISTICS L
//! (+ the khanate bonus), 0, 0.60)` times the pool, must reproduce the model's
//! `emergency_mobilization` on every reading, or nothing below is read.
//!
//! Every candidate constant is a labelled judgement or a rule's consequence,
//! named where it is computed. The shipped constants are not touched.
//!
//! Run (alone): `cargo test -p cartalith-civ --test civ_it improved_agrarian_levy_ablation:: -- --ignored --nocapture`

use cartalith_civ::manpower::{
    civ_military_manpower, era_for, government_levy_bonus, military_drivers, ManpowerInput, LEVY_BASE,
    LEVY_LOGISTICS, LEVY_STATE, MILITARY_AGE_FRACTION,
};
use cartalith_civ::roster::{civ_ag_tech_by_key, CIV_GOVERNMENTS};

/// One grid reading reduced to what the re-pricing reads.
struct R {
    standing: f64,
    field_share: f64,
    pool: f64,
    raw: f64,
    cit_pop: f64,
    cf: f64,
    l: f64,
    mob_band: (f64, f64),
}

/// The levy reach the model computes, from the drivers (the control's formula).
fn reach_of(raw: f64) -> f64 {
    raw.clamp(0.0, 0.60)
}

/// Candidate D's bracket-3 bonus, derived by the rule
/// `GOVERNMENT_LEVY_BONUS` uses for the khanate
/// (`the_khanate_levy_bonus_is_derived_from_its_era_band`): a median polity
/// (monarchy, capital reach 0.5, logistics 0.5, `E` 1) on `improvedAgrarian`
/// lands at the **centre** of its own era's mobilization band, as a share of
/// its citizens. The government is a labelled choice (the monarchy is the
/// reference vocabulary's first real form); the result is printed.
fn derived_bracket3_bonus() -> (f64, &'static str) {
    let f = civ_ag_tech_by_key("improvedAgrarian").farmers_per_urbanite;
    let input = ManpowerInput {
        nucleated_pop: 100_000.0,
        farmers_per_urbanite: f,
        land_capacity: 100_000.0 * (1.0 + f),
        government: "monarchy",
        capital_road_reach: 0.5,
        road_density: 7.0 / 9.0, // logistics exactly 0.5
        navigable_share: 0.0,
        sea_share: 0.0,
    };
    let d = military_drivers(&input);
    assert!((d.logistics_capacity - 0.5).abs() < 1e-12);
    let era = era_for(&d);
    let centre = (era.mobilization.0 + era.mobilization.1) / 2.0;
    let base = LEVY_BASE + LEVY_STATE * d.state_capacity + LEVY_LOGISTICS * d.logistics_capacity;
    (centre * d.citizen_fraction / MILITARY_AGE_FRACTION - base, era.name)
}

/// Protects: nothing (a measurement): prints, for each candidate bracket-3 levy
/// term, the class count, the mobilization verdicts and Kingdom B's levy and
/// field army, after the control has held on every reading. Must never pin a
/// candidate's number or touch a shipped constant.
#[test]
#[ignore = "scratch measurement; pins nothing; run alone"]
fn improved_agrarian_levy_candidates() {
    let row = civ_ag_tech_by_key("improvedAgrarian");
    let f = row.farmers_per_urbanite;
    let mut rs: Vec<R> = Vec::new();
    for &(gov, _) in CIV_GOVERNMENTS.iter() {
        for ri in 0..=4 {
            for road_i in 0..=10 {
                for nav in [0.0, 1.0] {
                    for sea in [0.0, 1.0] {
                        for ei in 0..=75 {
                            let e = 0.25 + 0.05 * f64::from(ei);
                            let nuc = 100_000.0;
                            let m = civ_military_manpower(&ManpowerInput {
                                nucleated_pop: nuc,
                                farmers_per_urbanite: f,
                                land_capacity: e * nuc * (1.0 + f),
                                government: gov,
                                capital_road_reach: f64::from(ri) * 0.25,
                                road_density: f64::from(road_i) * 0.1,
                                navigable_share: nav,
                                sea_share: sea,
                            });
                            let d = &m.drivers;
                            let raw = LEVY_BASE
                                + LEVY_STATE * d.state_capacity
                                + LEVY_LOGISTICS * d.logistics_capacity
                                + government_levy_bonus(gov).unwrap_or(0.0);
                            let own = m.mobilization_pool * reach_of(raw);
                            assert!(
                                (own - m.emergency_mobilization).abs()
                                    <= 1e-9 * m.emergency_mobilization.max(1.0),
                                "control: {own} vs {}",
                                m.emergency_mobilization
                            );
                            rs.push(R {
                                standing: m.standing_army,
                                field_share: m.field_army / m.emergency_mobilization,
                                pool: m.mobilization_pool,
                                raw,
                                cit_pop: m.citizen_population,
                                cf: d.citizen_fraction,
                                l: d.logistics_capacity,
                                mob_band: m.era_band.mobilization,
                            });
                        }
                    }
                }
            }
        }
    }
    assert_eq!(rs.len(), 284_240);
    let (b3, era) = derived_bracket3_bonus();
    println!("D: derived bracket-3 bonus {b3:.6} (median monarchy, era {era})");
    // (name, reach'(reading)); each is the baseline reach where it does not apply.
    type Cand<'a> = (&'a str, Box<dyn Fn(&R) -> f64 + 'a>);
    let cands: Vec<Cand> = vec![
        ("baseline", Box::new(|r: &R| reach_of(r.raw))),
        ("D  derived bonus (khanate rule), inside the 0.60 cap", Box::new(move |r: &R| reach_of(r.raw + b3))),
        ("D2 half the derived bonus", Box::new(move |r: &R| reach_of(r.raw + 0.5 * b3))),
        ("S  0.10 x D, the smallest scanned share that clears the class", Box::new(move |r: &R| reach_of(r.raw + 0.1 * b3))),
        (
            "F  floor at the band's lower edge (fitted to the bar)",
            Box::new(|r: &R| reach_of(r.raw).max(r.mob_band.0 * r.cf / MILITARY_AGE_FRACTION)),
        ),
    ];
    for (name, rp) in &cands {
        let (mut w, mut a, mut b) = (0usize, 0usize, 0usize);
        let (mut unordered, mut moved, mut capped) = (0usize, 0usize, 0usize);
        let mut l_max = 0.0f64;
        for r in &rs {
            let reach = rp(r);
            if (reach - reach_of(r.raw)).abs() > 1e-12 {
                moved += 1;
            }
            if reach >= 0.60 - 1e-12 {
                capped += 1;
            }
            let levy = r.pool * reach;
            let field = levy * r.field_share;
            if !(r.standing < field && field < levy) {
                unordered += 1;
                l_max = l_max.max(r.l);
            }
            let share = levy / r.cit_pop;
            if share > r.mob_band.1 {
                a += 1;
            } else if share < r.mob_band.0 {
                b += 1;
            } else {
                w += 1;
            }
        }
        println!(
            "DS {name}: unordered {unordered} (largest L {l_max:.3}); mobilization within / above / below {w} / {a} / {b}; readings moved {moved}; at the 0.60 cap {capped}"
        );
    }
    // The smallest share of D's bonus that clears the class, scanned by 0.05 (a
    // scan, not a candidate: it says how much levy the class needs).
    for k in 1..=10 {
        let x = 0.05 * f64::from(k);
        let (mut unordered, mut a, mut b) = (0usize, 0usize, 0usize);
        for r in &rs {
            let levy = r.pool * reach_of(r.raw + x * b3);
            let field = levy * r.field_share;
            if !(r.standing < field && field < levy) {
                unordered += 1;
            }
            let share = levy / r.cit_pop;
            if share > r.mob_band.1 {
                a += 1;
            } else if share < r.mob_band.0 {
                b += 1;
            }
        }
        println!("SCAN bonus {x:.2} x D ({:.4}): unordered {unordered}, mobilization above {a} below {b}", x * b3);
    }
    // Kingdom B (`manpower::tests::kingdom_b`, alpha 0.55, bracket 3), re-priced the same way.
    let kb = ManpowerInput {
        nucleated_pop: 450_000.0,
        farmers_per_urbanite: 11.0 / 9.0,
        land_capacity: 1_050_000.0,
        government: "empire",
        capital_road_reach: 0.90,
        road_density: 0.70,
        navigable_share: 0.60,
        sea_share: 0.50,
    };
    let m = civ_military_manpower(&kb);
    let d = &m.drivers;
    let raw = LEVY_BASE + LEVY_STATE * d.state_capacity + LEVY_LOGISTICS * d.logistics_capacity;
    let fs = m.field_army / m.emergency_mobilization;
    for (name, reach) in [
        ("baseline", reach_of(raw)),
        ("D", reach_of(raw + b3)),
        ("D2", reach_of(raw + 0.5 * b3)),
        ("S", reach_of(raw + 0.1 * b3)),
        ("F", reach_of(raw).max(m.era_band.mobilization.0 * d.citizen_fraction / MILITARY_AGE_FRACTION)),
    ] {
        let levy = m.mobilization_pool * reach;
        println!(
            "Kingdom B {name}: levy {levy:.0} ({:.2} % of citizens, band {:.0}-{:.0} %, {}), field {:.0} (stated 40 000-60 000), standing {:.0}",
            100.0 * levy / m.citizen_population,
            100.0 * m.era_band.mobilization.0,
            100.0 * m.era_band.mobilization.1,
            m.era_band.name,
            levy * fs,
            m.standing_army
        );
    }
}
