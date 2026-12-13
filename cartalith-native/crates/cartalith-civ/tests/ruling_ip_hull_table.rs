//! Ruling IP (owner, 2026-11-30; `HULL_TABLE_SCOPE.md` at its defaults plus the Raft):
//! the rebalanced river hull table behind the journey's own `JpPlan::hull_table_io`.
//! Every figure asserted here is a literal from the scope's §4 table or its bars
//! (H3-H5), never the constant read back.

use cartalith_civ::river_stretch::{JpVesselRank, jp_builtin_hulls, jp_hulls_for, jp_rank_river_vessels};
use cartalith_civ::{
    JpPlan, JpStage, JpUpstream, JpWaterCalc, jp_calc_water_ex, jp_hull_io, jp_ship_stats, jp_ship_stats_io,
};

/// A 100 km Calm River stage with a measured current `vc` km/h and depth `d` m.
fn stage(vc: Option<f64>, d: Option<f64>) -> JpStage {
    JpStage {
        km: 100.0,
        cat: "river".into(),
        terrain: "Calm River".into(),
        route_cond: "Neutral".into(),
        infra: "Stable Settlements".into(),
        biome: "Temperate Forest".into(),
        current_kmh: vc,
        depth_m: d,
        ..JpStage::default()
    }
}

/// A light party (so every hull's hold takes it) on hull `v`, with the switch `io`.
fn plan(v: &str, io: bool) -> JpPlan {
    let mut p = JpPlan {
        vessel: v.into(),
        pace: "Standard Pace".into(),
        weather_override: Some("Clear".into()),
        hull_table_io: io,
        river_current_im: true,
        ..JpPlan::default()
    };
    p.party.group_size = 2;
    p.party.cargo_kg = 0.0;
    p
}

/// The water calculation of `st` on vessel `v` with the Ruling IP hull table on or off (`io`), its error as the refusal's text.
fn calc(st: &JpStage, v: &str, io: bool) -> Result<JpWaterCalc, String> {
    jp_calc_water_ex(st, &plan(v, io), None).map_err(|b| b.reason)
}

/// Protects: the §4 table at its literals (HQ1, HQ2, HQ3, HQ4, HQ6), and that the
/// reference's `JP_SHIPS` rows are untouched (H6). MUTATION: any figure in
/// `jp_hull_io` or `jp_ship_stats_io` changed turns its row red.
#[test]
fn the_rebalanced_table_holds_the_scopes_figures() {
    let io = |n: &str| jp_hull_io(n).expect(n);
    assert_eq!((io("Longship").river_kmh, io("Longship").draft_m), (Some(5.5), 0.8));
    assert_eq!((io("River Galley").river_kmh, io("River Galley").draft_m), (None, 0.8));
    assert_eq!(io("Keelboat").draft_m, 0.9);
    assert_eq!((io("River Barge").draft_m, io("River Barge").upstream), (1.2, JpUpstream::Towed));
    assert_eq!((io("Flatboat").draft_m, io("Flatboat").upstream), (0.7, JpUpstream::Never));
    assert_eq!((io("Raft").draft_m, io("Raft").upstream), (0.3, JpUpstream::Never));
    assert_eq!((io("Dugout").draft_m, io("Dugout").upstream), (0.3, JpUpstream::Own));
    assert!(jp_hull_io("Cog").is_none() && jp_hull_io("Dhow").is_none(), "HQ7: no sea hull is modelled on a river");
    let s = |n: &str| jp_ship_stats_io(n).expect(n);
    assert_eq!(s("Keelboat").cargo_kg, 12000.0, "HQ6");
    assert_eq!((s("River Barge").speed_kmh, s("River Barge").crew), (3.0, 6));
    assert_eq!((s("Flatboat").speed_kmh, s("Flatboat").cargo_kg, s("Flatboat").crew), (1.0, 40000.0, 4));
    assert_eq!((s("Raft").speed_kmh, s("Raft").cargo_kg, s("Raft").crew), (0.5, 3000.0, 3));
    assert_eq!((s("Dugout").speed_kmh, s("Dugout").cargo_kg, s("Dugout").crew), (5.0, 600.0, 3));
    assert!(["Flatboat", "Raft", "Dugout"].iter().all(|n| !s(n).sea), "none of the new hulls goes to sea");
    assert_eq!(s("Longship").speed_kmh, 11.0, "the Longship keeps 11 km/h at sea");
    // The reference's rows, switch off.
    assert_eq!(jp_ship_stats("Keelboat").unwrap().cargo_kg, 8000.0);
    assert_eq!(jp_ship_stats("River Barge").unwrap().speed_kmh, 2.0);
    assert!(jp_ship_stats("Flatboat").is_none());
    assert_eq!(jp_hulls_for(false), jp_builtin_hulls());
    assert_eq!(jp_hulls_for(true).len(), jp_builtin_hulls().len() + 3);
}

/// Protects: HQ1: on a river stage the Longship moves at its rowed 5.5 km/h, said in
/// the trace's base row; with the switch off it is the reference's 11. MUTATION: read
/// `ship.speed_kmh` instead of `speed_kmh` in the chain and the 5.5 row goes red.
#[test]
fn the_longship_is_rowed_on_a_river() {
    let st = stage(Some(0.0), Some(3.0));
    let on = calc(&st, "Longship", true).unwrap();
    let off = calc(&st, "Longship", false).unwrap();
    let base = |w: &JpWaterCalc| w.trace.iter().find(|t| t.key == "base").unwrap().clone();
    assert_eq!(base(&on).factor, 5.5);
    assert!(base(&on).detail.contains("rowed on a river (11.0 km/h at sea)"), "{}", base(&on).detail);
    assert_eq!(base(&off).factor, 11.0);
    assert!((off.daily_km / on.daily_km - 2.0).abs() < 1e-9, "{} {}", off.daily_km, on.daily_km);
}

/// Protects: HQ2 / bar H3: a hull is refused where the depth is under 1.5 x its draft,
/// and the refusal names both; at the gate it sails, and the trace names the depth.
/// The Keelboat draws 0.9 m, so it needs 1.35 m. Off, no depth is read. MUTATION:
/// `DRAFT_MARGIN` 1.5 -> 1.0, or `<` -> `>`, turns a row red.
#[test]
fn the_draft_gate_refuses_shallow_water_and_says_why() {
    let shallow = calc(&stage(Some(0.0), Some(1.3)), "Keelboat", true).unwrap_err();
    assert!(shallow.contains("Too shallow for the Keelboat") && shallow.contains("about 1.3 m deep") && shallow.contains("draws 0.9 m"), "{shallow}");
    let ok = calc(&stage(Some(0.0), Some(1.36)), "Keelboat", true).expect("deep enough");
    let depth = ok.trace.iter().find(|t| t.key == "depth").expect("a depth row");
    assert_eq!(depth.factor, 1.0, "the depth row never changes the chain's product");
    assert!(depth.detail.contains("draws 0.9 m"), "{}", depth.detail);
    assert!(calc(&stage(Some(0.0), Some(1.3)), "Keelboat", false).is_ok(), "switch off: no draft");
    // A 0.3 m hull needs 0.45 m; no measured depth refuses nothing.
    assert!(calc(&stage(Some(0.0), Some(0.46)), "Dugout", true).is_ok());
    assert!(calc(&stage(Some(0.0), Some(0.44)), "Dugout", true).is_err());
    assert!(calc(&stage(Some(0.0), None), "Keelboat", true).is_ok());
}

/// Protects: HQ3 / bars H4 and H5: a Flatboat or Raft sails only with the current
/// (refused upstream, on still water and without a measured current, with its
/// reason), and a Flatboat's day on a 1 m/s river is 60-90 km (the cited 64-84). A
/// Keelboat's tracked upstream day stays 18 km (Ruling IM). MUTATION: `vc > 0.0` ->
/// `vc >= 0.0`, or `DRIFT_HOURS` 16 -> 12 (55.2 km), turns a row red.
#[test]
fn downstream_only_hulls_drift_with_the_current() {
    let down = calc(&stage(Some(3.6), Some(2.0)), "Flatboat", true).expect("downstream");
    assert!(down.daily_km >= 60.0 && down.daily_km <= 90.0, "{}", down.daily_km);
    assert!((down.daily_km - 73.6).abs() < 1e-9, "(1.0 + 3.6) km/h x 16 h: {}", down.daily_km);
    let up = calc(&stage(Some(-3.6), Some(2.0)), "Flatboat", true).unwrap_err();
    assert!(up.contains("only goes downstream"), "{up}");
    assert!(calc(&stage(Some(0.0), Some(2.0)), "Raft", true).unwrap_err().contains("only goes downstream"));
    assert!(calc(&stage(None, None), "Raft", true).unwrap_err().contains("no measured current"));
    assert!(calc(&stage(Some(3.6), Some(2.0)), "Raft", true).is_ok());
    let k = calc(&stage(Some(-5.0), Some(2.0)), "Keelboat", true).unwrap();
    assert!(k.tracking && (k.daily_km - 18.0).abs() < 1e-9, "{}", k.daily_km);
    assert!(calc(&stage(Some(3.6), Some(2.0)), "Flatboat", false).is_err(), "switch off: no such hull");
}

/// Protects: HQ4: upstream the River Barge is towed at 3 km/h over its sailing window,
/// whatever the current, and the trace says there is no towpath model; switch off it is
/// the reference's 2 km/h hull, tracked at Ruling IM's 18 km a day. MUTATION: drop the
/// `towed` branch and the barge is tracked (18 km) instead of towed.
#[test]
fn the_barge_is_towed_upstream() {
    let t = calc(&stage(Some(-6.0), Some(2.0)), "River Barge", true).expect("towed");
    assert!(t.tracking);
    assert!((t.daily_km - 3.0 * t.sailing_window_h).abs() < 1e-9, "{} {}", t.daily_km, t.sailing_window_h);
    let route = t.trace.iter().find(|x| x.key == "route").unwrap();
    assert!(route.detail.contains("towed from the bank at 3.0 km/h") && route.detail.contains("no towpath model"), "{}", route.detail);
    let off = calc(&stage(Some(-6.0), Some(2.0)), "River Barge", false).unwrap();
    assert!((off.daily_km - 18.0).abs() < 1e-9, "{}", off.daily_km);
    assert!((t.daily_km - 18.0).abs() > 1.0, "towed is not tracked: {}", t.daily_km);
    // Downstream it moves at 3 km/h plus the current.
    let d = calc(&stage(Some(2.0), Some(2.0)), "River Barge", true).unwrap();
    assert!(!d.tracking && (d.daily_km - 5.0 * d.sailing_window_h).abs() < 1e-9);
}

/// Protects: HQ5: with the switch, a hull's cost adds the party's own days (group size x
/// days x 1.0 day-wage), so a slower hull pays for its days; without it the cost is
/// crew and cargo only. MUTATION: drop the `if eff.hull_table_io` term and the delta
/// row goes red.
#[test]
fn the_party_s_days_are_priced_into_a_hull() {
    let st = stage(Some(0.0), Some(3.0));
    let mut p = plan("Keelboat", true);
    p.party.group_size = 10;
    let names = vec!["Keelboat".to_string()];
    let cost = |io: bool| -> (f64, f64) {
        let ranks: Vec<JpVesselRank> = jp_rank_river_vessels(&[(st.clone(), JpPlan { hull_table_io: io, ..p.clone() })], &names, None);
        *ranks[0].fit.as_ref().unwrap()
    };
    let ((d_on, c_on), (d_off, c_off)) = (cost(true), cost(false));
    assert_eq!(d_on, d_off, "the Keelboat's table speed is the same either way");
    assert!((c_on - c_off - 10.0 * d_on).abs() < 1e-9, "{c_on} {c_off} {d_on}");
}

/// Protects: the Ruling IP follow-up (the hull census over party size and cargo, 2026-12-07): with
/// `JpPlan::hull_pax_io` the people aboard weigh 70 kg each against the hold, on a river stage of a
/// hull the table models. Switch off, a 3-crew 600 kg Dugout took a 150-person party on a 6 km
/// stretch (its food and water for 0.3 days came to under 600 kg), and the census recommended it;
/// on, it is refused, and the Dugout's own limit on this 6 km stage is 8 passengers (8 x 70 = 560 kg plus
/// 4.7 kg of food and water, under 600; 9 x 70 = 630, over). A sea hull stage and a hull the table does not model are not touched, and the
/// Keelboat's 12 t takes the 150 (a literal here: 150 x 70 = 10.5 t plus its food and water).
/// MUTATION: drop `pax_kg` from either `total_load`, or `JP_PERSON_KG` 70 -> 60 (9 then fits), turns a row red.
#[test]
fn the_people_aboard_weigh_on_the_hold() {
    let st = JpStage { km: 6.0, ..stage(Some(0.0), Some(3.0)) };
    let party = |v: &str, people: i64, pax: bool| -> Result<JpWaterCalc, String> {
        let mut p = JpPlan { hull_pax_io: pax, ..plan(v, true) };
        p.party.group_size = people;
        jp_calc_water_ex(&st, &p, None).map_err(|b| b.reason)
    };
    assert!(party("Dugout", 150, false).is_ok(), "switch off: the weight-only hold took 150 people (the defect)");
    let e = party("Dugout", 150, true).unwrap_err();
    assert!(e.contains("Hold overloaded") && e.contains("150 aboard at 70 kg each"), "{e}");
    assert!(party("Dugout", 8, true).is_ok());
    assert!(party("Dugout", 9, true).unwrap_err().contains("Hold overloaded"));
    assert!(party("Keelboat", 150, true).is_ok(), "12 t takes 150 people (10.5 t) and their food");
    assert!(party("Longship", 150, true).is_err(), "5 t does not");
    // The mass slows a hull that carries it: the Keelboat at 150 people is slower than at 2 on the same stage.
    let (full, light) = (party("Keelboat", 150, true).unwrap(), party("Keelboat", 2, true).unwrap());
    assert!(full.daily_km < light.daily_km, "{} {}", full.daily_km, light.daily_km);
    // The readout's own load ratio counts them too: 150 x 70 = 10 500 kg of the Keelboat's 12 000 is 0.875 before food and water.
    assert!(full.load_ratio > 0.875 && full.load_ratio < 0.95, "{}", full.load_ratio);
    // A hull the table does not model on a river is not gated by it (a sea hull on a river stage is refused anyway).
    let mut cog = JpPlan { hull_pax_io: true, ..plan("Cog", true) };
    cog.party.group_size = 150;
    assert!(!jp_calc_water_ex(&st, &cog, None).unwrap_err().reason.contains("aboard"));
}

/// Protects: owner Ruling JQ item 2's rule in `jp_recommend` on ranks written by hand. Days 1.00 / 0.95 / 0.90 / 0.90
/// at costs 10 / 20 / 30 / 25, plus a hull that does not fit and claims nothing. Without `speed_first` the cheapest within
/// 10 % of 0.90 d (so up to 0.99 d) is the 0.95 d hull at 20; with it the fastest is picked and, of the two hulls at 0.90 d,
/// the cheaper (25); the 1.00 d hull is never picked either way, and no fit at all answers `None`.
/// MUTATION: ignore `speed_first`, or set `RECOMMEND_MARGIN_SPEED_FIRST` to 0.10, and the speed-first assertion is red.
#[test]
fn speed_first_recommends_the_fastest_hull_and_cost_only_breaks_a_tie_in_days() {
    use cartalith_civ::river_stretch::jp_recommend;
    let rank = |n: &str, fit: Result<(f64, f64), String>| JpVesselRank { name: n.into(), fit };
    let ranks = vec![
        rank("Slow", Ok((1.00, 10.0))),
        rank("Mid", Ok((0.95, 20.0))),
        rank("FastDear", Ok((0.90, 30.0))),
        rank("FastCheap", Ok((0.90, 25.0))),
        rank("Refused", Err("too shallow".into())),
    ];
    assert_eq!(jp_recommend(&ranks, false).map(|r| r.name.as_str()), Some("Mid"));
    assert_eq!(jp_recommend(&ranks, true).map(|r| r.name.as_str()), Some("FastCheap"));
    assert!(jp_recommend(&[rank("Refused", Err("no".into()))], true).is_none());
}

/// Protects: owner Ruling JY item 5 (2026-12-12) and its follow-up (2026-12-13, "Wider, 6-40"): the Longship is offered,
/// and so recommended, only to a party of 6 to 40 people (`LONGSHIP_PARTY_MIN`/`MAX`; the range is the owner's decision,
/// `LARGE_ITEM_RULINGS.md`). The edges are literals taken from that decision, not read back from the constants: 5 refused,
/// 6 offered, 40 offered, 41 refused (the first build's 11/12/30/31 rows are what this replaces). Its table speed is read
/// from the ranks' days (unchanged: the Longship still takes the fewest days on this stage when offered), a hull
/// other than the Longship is not gated, the switch off (`hull_pax_io` false) offers it to any party, and a leg that
/// is already saved with a Longship still plans it for any party (the rule lives in the ranking, not the water
/// calculation).
/// MUTATION: remove the check in `jp_rank_river_vessels` (or set `LONGSHIP_PARTY_MIN` 6 -> 5, `MAX` 40 -> 41) turns the edge rows red.
#[test]
fn the_longship_is_offered_only_to_the_party_sizes_it_suits() {
    use cartalith_civ::river_stretch::jp_recommend;
    let st = JpStage { km: 6.0, ..stage(Some(0.0), Some(3.0)) };
    let names: Vec<String> = ["Longship", "River Galley", "Keelboat"].iter().map(|s| s.to_string()).collect();
    let ranks = |people: i64, pax: bool| {
        let mut p = JpPlan { hull_pax_io: pax, ..plan("Keelboat", true) };
        p.party.group_size = people;
        jp_rank_river_vessels(&[(st.clone(), p)], &names, None)
    };
    let longship = |r: &[JpVesselRank]| r.iter().find(|x| x.name == "Longship").unwrap().fit.clone();
    for (people, offered) in [(1, false), (4, false), (5, false), (6, true), (12, true), (20, true), (30, true), (40, true), (41, false), (50, false), (150, false)] {
        assert_eq!(longship(&ranks(people, true)).is_ok(), offered, "{people} people");
    }
    let why = longship(&ranks(50, true)).unwrap_err();
    assert!(why.contains("party of 50") && why.contains("6 to 40"), "{why}");
    // The recommendation: the fastest fitting hull is the Longship for 20 (5.5 against 5.0 km/h), never for 50.
    let r20 = ranks(20, true);
    assert_eq!(jp_recommend(&r20, true).map(|r| r.name.as_str()), Some("Longship"));
    let r50 = ranks(50, true);
    assert_ne!(jp_recommend(&r50, true).map(|r| r.name.as_str()), Some("Longship"));
    assert!(jp_recommend(&r50, true).is_some(), "another hull is still offered");
    // Speed untouched: the Longship's days on this stage are the same for the 20-party as for a 6-party and as the table gives it.
    let days = |r: &[JpVesselRank]| r.iter().find(|x| x.name == "Longship").unwrap().fit.clone().unwrap().0;
    assert_eq!(days(&r20), days(&ranks(6, true)));
    // The other hulls are not gated by it.
    assert!(r50.iter().filter(|x| x.name != "Longship").any(|x| x.fit.is_ok()));
    // Switch off: a party outside the range (3 and 50) is still offered the Longship (Ruling IP as shipped).
    assert!(longship(&ranks(3, false)).is_ok());
    assert!(longship(&ranks(50, false)).is_ok());
    // A saved leg with a Longship: the water calculation still plans it for a party outside the range.
    for people in [4, 50] {
        let mut p = JpPlan { hull_pax_io: true, ..plan("Longship", true) };
        p.party.group_size = people;
        assert!(jp_calc_water_ex(&st, &p, None).is_ok(), "{people} people");
    }
}
