//! Tests of the civilisation pass ([`super::compute_civilisation_with`]) on real generated worlds and on hand-drawn ground.
//! Those that also need the shell's drawn road line or the Territory tool are in `cartalith-godot`'s `civ_pipeline_tests`.

use super::fixtures::{GW, civ, civ_on, drawn_planet, key, world, world_of};
use super::*;
use crate::timeline::CollapsePlace;
use crate::{HierarchicalNetworkResult, NamedSettlement, RoadEdge, SettlementKind, SettlementPlacement, Way, WayType};
use std::collections::HashSet;

/// Protects: `civ.base_ag_tech` through the real `compute_civilisation`: a world generated with level 5 has every faction at
/// "industrial" and level 0 at "subsistence" (literals), the default level 1 is `seeded(n)` byte for byte and moves no
/// settlement, and the level moves no settlement either (it is roster data, read by the manpower and trade bridges only).
#[test]
fn base_ag_tech_seeds_the_generated_roster_and_moves_no_settlement() {
    let base = world().1.clone();
    let default_civ = civ(&base, &[]);
    assert_eq!(default_civ.faction_roster, faction_roster::FactionRoster::seeded(base.civ.factions.max(1) as usize));
    for (level, key) in [(0, "subsistence"), (5, "industrial")] {
        let mut p = base.clone();
        p.civ.base_ag_tech = level;
        let c = civ(&p, &[]);
        let n = p.civ.factions.max(1) as usize;
        assert_eq!(c.faction_roster.0.len(), n + 1);
        for f in 1..=n {
            assert_eq!(c.faction_roster.0[f].ag_tech, key, "faction {f} at level {level}");
        }
        let at = |c: &CivData| c.settlements.iter().map(|s| (s.placement, s.pop)).collect::<Vec<_>>();
        assert_eq!(at(&c), at(&default_civ), "the level is roster data: no settlement moves");
    }
}

/// Protects: Ruling FO item 1 through the real `compute_civilisation`: with `civ.founding_year` on every settlement
/// has exactly one stamped year, equal to the minus of the reference's age formula worked out here independently
/// (`60 + 240 log10(max(1, max(pop, 20) / 100))`, rounded, clamped `30..=1000`), a bigger place is never founded
/// later than a smaller one, and the years are strictly before year 0; with it off the table is empty (so a world
/// made without the switch writes what it wrote before) and **no settlement, name or population moves** either way
/// (the stamp reads no random number). MUTATION: dropping the minus sign, stamping `0`, stamping on the off path,
/// or drawing a random number turns this red.
#[test]
fn founding_years_are_stamped_from_the_age_model_and_move_nothing() {
    let on = world().1.clone();
    assert!(on.civ.founding_year, "premise: the app ships the switch on");
    let mut off = on.clone();
    off.civ.founding_year = false;
    let (a, b) = (civ(&on, &[]), civ(&off, &[]));
    assert!(a.settlements.len() > 8, "premise: a world with settlements to stamp");
    assert!(b.place_extras.0.is_empty(), "the off path writes no row at all");
    assert_eq!(a.place_extras.0.len(), a.settlements.len(), "one row per settlement");
    let at = |c: &CivData| c.settlements.iter().map(|s| (s.placement, s.pop, s.name.clone())).collect::<Vec<_>>();
    assert_eq!(at(&a), at(&b), "the switch moves no settlement, name or population");
    let age = |pop: u32| (60.0 + 240.0 * ((pop.max(20) as f64) / 100.0).max(1.0).log10()).round().clamp(30.0, 1000.0) as i64;
    let mut by_pop: Vec<(u32, i64)> = Vec::new();
    for s in &a.settlements {
        let y = a.place_extras.0.get(&s.tid).and_then(|e| e.founded).expect("every settlement has a year");
        assert_eq!(y, -age(s.pop), "{} (pop {})", s.name, s.pop);
        assert!((-1000..=-60).contains(&y), "{y}");
        by_pop.push((s.pop, y));
    }
    by_pop.sort();
    assert!(by_pop.windows(2).all(|w| w[0].1 >= w[1].1), "a bigger place is never founded later: {by_pop:?}");
    assert!(by_pop.first().unwrap().1 > by_pop.last().unwrap().1, "the years are not all one value");
}

/// Protects: A2: a roster at its defaults names settlements exactly as no roster does, and
/// editing one faction's culture renames only that faction's settlements (from the new
/// culture's name pool) while moving no settlement's position, population or faction.
///
/// A2. Auto-populate names from the roster's cultures: a roster at its
/// defaults names exactly as no roster does, and an edited culture
/// renames that faction's settlements (villages included) and nothing
/// else -- positions and populations do not move, because a name draws
/// the same number of values whatever its culture.
#[test]
fn auto_populate_names_from_the_roster_culture() {
    let mut p = world().1.clone();
    p.civ.villages = true;
    let names = |c: &CivData| c.settlements.iter().map(key).collect::<Vec<_>>();
    let bare = civ(&p, &[]);
    let roster = faction_roster::FactionRoster::seeded(p.civ.factions.max(1) as usize);
    assert_eq!(names(&bare), names(&civ(&p, &roster.cultures())), "an unedited roster must name as no roster");

    let f = bare.settlements.iter().map(|s| s.placement.faction).find(|&f| f > 0).expect("a claimed settlement");
    let new_key = if roster.0[f as usize].culture == "desert" { "maritime" } else { "desert" };
    let mut edited = roster.clone();
    assert!(edited.set_field(f as usize, "culture", new_key));
    let renamed = civ(&p, &edited.cultures());
    assert_eq!(bare.settlements.len(), renamed.settlements.len());
    let pool = crate::civ_culture_by_key(new_key);
    let mut moved = 0;
    for (a, b) in bare.settlements.iter().zip(&renamed.settlements) {
        assert_eq!((a.placement, a.pop), (b.placement, b.pop), "{} moved or re-populated", a.name);
        if a.placement.faction == f {
            moved += usize::from(a.name != b.name);
            assert!(pool.sfx.iter().any(|s| b.name.ends_with(s)), "{} is not from the {new_key} pool", b.name);
        } else {
            assert_eq!(a.name, b.name, "faction {} was not edited", a.placement.faction);
        }
    }
    assert!(moved > 0, "the edited faction's names never changed");
}

/// `compute_civilisation` on the keep path, as `civ_rebuild` drives it for
/// SG-02's Recompute: `settlements` held fixed, and `from`'s counter,
/// villages and way tids handed across.
fn recompute(p: &cartalith_engine::WorldParams, from: &CivData, settlements: Vec<NamedSettlement>) -> CivData {
    recompute_seeding(p, from, settlements, false)
}

/// [`recompute`] with F24's `seed_villages` flag: the keep path with the village pass run over `settlements`.
fn recompute_seeding(p: &cartalith_engine::WorldParams, from: &CivData, settlements: Vec<NamedSettlement>, seed_villages: bool) -> CivData {
    let ws = &world().0;
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, p);
    let keep = super::KeptCiv {
        rock_column: from.rock_column,
        seed_villages,
        settlements,
        next_tid: from.next_tid,
        village_tids: from.village_tids.clone(),
        way_tids: crate::timeline::civ_way_tid_index(&from.ways, &from.settlements),
    };
    compute_civilisation_with(
        &|_| {}, ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], Some(keep), (&o, &w),
        None, p.lake_balance, p.lake_inflow_fill,
    )
}

/// Year `year`'s `civ_year_diff` over a timeline holding `before` at
/// year `year - 10` and `after` at `year`.
fn diff(before: &CivData, after: &CivData, year: i64) -> crate::timeline::YearDiff {
    let mut tl = Vec::new();
    for (y, c) in [(year - 10, before), (year, after)] {
        crate::timeline::civ_snapshot_save(&mut tl, y, c.territory.clone(), c.settlements.clone(), c.ways.clone());
    }
    crate::timeline::civ_year_diff(&tl, year)
}

/// Protects: F24 (2026-11-21, village seeding only existed inside the first generation): the keep path
/// with `seed_villages` adds hamlet villages to a world generated WITHOUT them. Premise: the fixture's
/// `civ.villages` is off, so 0 villages exist. After one seeding: `added > 0` (literal bound below),
/// every old settlement kept with its tid and name, the new ones tid-unique, in `village_tids`, hamlets
/// and with a track each; the same call again on the same input is identical (deterministic); a second
/// seeding over the result is not a replay of the first's names; and removing exactly the added tids and
/// recomputing gives back the original settlement list (the undo's contract).
#[test]
fn seeding_villages_after_generation_adds_only_villages_and_is_deterministic_and_reversible() {
    let mut p = world().1.clone();
    p.civ.villages = false;
    p.civ.junction_settlements = false; // F27 founds village-flagged hamlets itself; the premise is about the village pass
    let base = civ(&p, &[]);
    assert!(base.village_tids.is_empty(), "premise: no village exists before the action");
    let n0 = base.settlements.len();

    let once = recompute_seeding(&p, &base, base.settlements.clone(), true);
    let added: Vec<&NamedSettlement> = once.settlements.iter().filter(|s| !base.settlements.iter().any(|b| b.tid == s.tid)).collect();
    assert!(added.len() >= 3, "a 256-wide world has room for villages, got {}", added.len());
    assert_eq!(once.settlements.len(), n0 + added.len());
    for (a, b) in base.settlements.iter().zip(once.settlements.iter()) {
        assert_eq!((a.tid, &a.name, a.placement.x, a.placement.y), (b.tid, &b.name, b.placement.x, b.placement.y), "an old place moved or was renamed");
    }
    let mut tids: Vec<u64> = once.settlements.iter().map(|s| s.tid).collect();
    tids.sort_unstable();
    tids.dedup();
    assert_eq!(tids.len(), once.settlements.len(), "tids must stay unique");
    assert!(added.iter().all(|s| s.tid > 0 && once.village_tids.contains(&s.tid) && s.placement.kind == crate::SettlementKind::Hamlet && s.pop == 0));
    assert_eq!(once.village_tids.len(), added.len());
    // A village gets its dirt-track connector (`civ_connect_village_addons`), so ways grew over the base.
    assert!(once.ways.len() > base.ways.len(), "villages were not connected: {} ways vs {}", once.ways.len(), base.ways.len());

    let twice = recompute_seeding(&p, &base, base.settlements.clone(), true);
    let key = |c: &CivData| c.settlements.iter().map(|s| (s.tid, s.name.clone(), s.placement.x, s.placement.y)).collect::<Vec<_>>();
    assert_eq!(key(&once), key(&twice), "seeding is not deterministic");

    let again = recompute_seeding(&p, &once, once.settlements.clone(), true);
    let new2: Vec<&NamedSettlement> = again.settlements.iter().filter(|s| !once.settlements.iter().any(|b| b.tid == s.tid)).collect();
    // Not a replay of the first draw. Village names are drawn per culture with no check against the names
    // already on the map (the reference's `_civSeedVillages` / `settleName`), so a single repeat is a draw, not
    // a replay: Ruling IJ's world (2026-11-29) repeats one name (Ushtazdune). A replay would repeat them all.
    let repeats = new2.iter().filter(|s| once.settlements.iter().any(|o| o.name == s.name)).count();
    assert!(!new2.is_empty() && repeats * 4 <= new2.len(), "a second seeding replayed the first's names ({repeats} of {})", new2.len());

    // The undo's contract: drop exactly the added tids, recompute, and the settlement list is the original.
    let back_list: Vec<NamedSettlement> = once.settlements.iter().filter(|s| !once.village_tids.contains(&s.tid)).cloned().collect();
    let mut from = once;
    from.village_tids.clear();
    let back = recompute(&p, &from, back_list);
    assert_eq!(key(&back), key(&base), "removing the added villages did not restore the settlement list");
}

/// Protects: the fix for `OUTSTANDING_WORK.md` §2.3's row
/// "`recompute_civilisation` re-issues every way's tid", through the real
/// pipeline on a real world. A recompute that changes nothing must give
/// every way its old tid back, so the timeline diff across it is empty
/// (before the fix every way was both removed and added). Then the same
/// pipeline must still see real change: recomputing with one road-bearing
/// settlement removed removes every way that touched it, and putting it
/// back adds ways at it again -- while ways away from it keep their tids.
#[test]
fn a_recompute_keeps_unchanged_way_tids_and_marks_only_real_change() {
    let p = world().1.clone();
    let fresh = civ(&p, &[]);
    assert!(fresh.ways.len() > 3, "premise: the fixture world has a road network");
    let tids = |c: &CivData| c.ways.iter().map(|w| w.tid).collect::<Vec<_>>();

    let again = recompute(&p, &fresh, fresh.settlements.clone());
    assert_eq!(tids(&again), tids(&fresh), "an unchanged recompute re-issued way tids");
    assert_eq!(again.next_tid, fresh.next_tid, "an unchanged recompute drew fresh tids");
    let d = diff(&fresh, &again, 10);
    assert!(d.added.is_empty() && d.removed.is_empty(), "unchanged recompute marked {d:?}");
    assert!(d.present.len() > fresh.ways.len(), "premise: the diff saw the places and ways");

    // Real removal: the settlement at one end of the first way.
    let victim = fresh.ways[0].a_idx;
    let victim_tid = fresh.settlements[victim].tid;
    let touching = |c: &CivData| -> Vec<u64> {
        c.ways
            .iter()
            .filter(|w| c.settlements[w.a_idx].tid == victim_tid || c.settlements[w.b_idx].tid == victim_tid)
            .map(|w| w.tid)
            .collect()
    };
    let gone_ways = touching(&fresh);
    let mut fewer = fresh.settlements.clone();
    fewer.remove(victim);
    let without = recompute(&p, &fresh, fewer);
    let d = diff(&fresh, &without, 10);
    assert!(d.removed.contains(&victim_tid), "the settlement itself reads as removed");
    for t in &gone_ways {
        assert!(d.removed.contains(t), "way {t} at the removed settlement did not read as removed");
    }
    let kept = tids(&without).into_iter().filter(|t| tids(&fresh).contains(t)).count();
    assert!(kept > 0, "no way kept its tid across a one-settlement change");

    // Real addition: the settlement comes back, tid and all.
    let back = recompute(&p, &without, fresh.settlements.clone());
    let d = diff(&without, &back, 20);
    assert!(d.added.contains(&victim_tid), "the returning settlement reads as added");
    let new_ways = touching(&back);
    assert!(!new_ways.is_empty(), "premise: the returning settlement is joined again");
    for t in &new_ways {
        assert!(d.added.contains(t), "way {t} at the returning settlement did not read as added");
    }
}

/// Protects: Ruling EX's wiring (owner report 2026-11-14) on a real world
/// (the 256 x 192 app fixture): `civ.river_front` reaches placement through
/// `compute_civilisation`'s suitability context, so switching it off moves
/// towns, and with it on (the fixture's own setting, the app's) the
/// settlements' own suitability is higher on average (the term only adds).
/// MUTATION: building `river_front` as `None` in `compute_civilisation`
/// makes the two worlds identical.
#[test]
fn river_frontage_reaches_placement() {
    // Not the shared world: there the towns with the term are 1.6 % less suited on average, on 24 of 26 seeds they are better (C-10's
    // `measure/switch_seeds.txt`): the mean is over two different sets of towns.
    let own = world_of(31337);
    let on_p = own.1.clone();
    assert!(on_p.civ.river_front, "premise: the app fixture has the term on");
    let mut off_p = on_p.clone();
    off_p.civ.river_front = false;
    let (on, off) = (civ_on(&own.0, &on_p, &[]), civ_on(&own.0, &off_p, &[]));
    let cells = |c: &CivData| c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
    assert!(cells(&off).len() > 5, "premise: the fixture places towns");
    assert_ne!(cells(&on), cells(&off), "the term moved no town: it never reached placement");
    let mean = |c: &CivData| c.settlements.iter().map(|s| s.placement.suit).sum::<f64>() / c.settlements.len() as f64;
    assert!(mean(&on) > mean(&off), "the term only adds: {} vs {}", mean(&on), mean(&off));
}

/// Protects: Ruling EX's follow-up (owner 2026-11-14: *"per town placement is
/// critical. If it misses it just looks silly"*) on a real world (the
/// 256 x 192 app fixture, villages on): with `civ.river_front` on, the
/// settlements whose proxy square (`um_site_kind_radius_cells`) holds the
/// map's river (the world's own traced network through `build_river_on`)
/// sit on it, nineteen in twenty or better, and every one of the network
/// towns (placement's own call, apart from village seeding's); with it off
/// a measurable share sit beside it, so the bar measures something. Every
/// network town still has a way. Read with Ruling FI's shore nudge off; with
/// it on, a network river town off its river must be a harbour the nudge
/// moved to the coast. MUTATION: passing `None` for the
/// constraint to placement, or building it from the civ pass's rebuilt
/// network, fails a bar.
#[test]
fn river_towns_sit_on_the_maps_river() {
    let (ws, base) = world();
    let (gw, gh) = (base.gw, base.gh);
    let mut on_p = base.clone();
    on_p.civ.villages = true;
    assert!(on_p.civ.river_front, "premise: the app has the constraint on");
    // Ruling FI (2026-11-16): the shore nudge (`civ.port_shore`) may take a
    // river-mouth port off its river to the coast, the trade item 3 asks
    // for. This bar is Ruling EX's, so it is read with the nudge off; the
    // nudge's own towns are checked at the end.
    on_p.civ.port_shore = false;
    let mut off_p = on_p.clone();
    off_p.civ.river_front = false;
    let order = ws.stream_order.as_ref().expect("premise: a river network");
    let recv = &ws.channels.as_ref().expect("premise: channels").recv;
    let polys = cartalith_hydrology::trace_river_polylines(order, recv, gw, gh, 1);
    let on_cells = crate::build_river_on(&polys, gw, gh, base.map_width_km * 1000.0 / gw as f64);
    let reach = crate::urban_adapter::um_site_kind_radius_cells(gw, base.map_width_km) as usize;
    // `network`: only the placed towns (not the villages), whose constraint
    // is a separate call (`place_settlements_on_rivers`).
    let share_of = |c: &CivData, network: bool| {
        let (mut cand, mut sat) = (0usize, 0usize);
        for s in c.settlements.iter().filter(|s| !network || !c.village_tids.contains(&s.tid)) {
            let (x, y) = (s.placement.x, s.placement.y);
            let near = (y.saturating_sub(reach)..=(y + reach).min(gh - 1))
                .any(|yy| (x.saturating_sub(reach)..=(x + reach).min(gw - 1)).any(|xx| on_cells[yy * gw + xx]));
            if near {
                cand += 1;
                sat += on_cells[y * gw + x] as usize;
            }
        }
        (cand, sat)
    };
    let share = |c: &CivData| share_of(c, false);
    let (on, off) = (civ(&on_p, &[]), civ(&off_p, &[]));
    let ((c_on, s_on), (c_off, s_off)) = (share(&on), share(&off));
    let ((n_on, t_on), (n_off, t_off)) = (share_of(&on, true), share_of(&off, true));
    // Measured 2026-11-14: all settlements 210 of 212 on, 112 of 207 off;
    // the network towns 15 of 15 on, 7 of 15 off.
    assert!(n_on >= 10, "premise: network river towns to measure, got {n_on}");
    assert_eq!(t_on, n_on, "every network river town on the map's river (off: {t_off} of {n_off})");
    assert!(c_on >= 20, "premise: river towns to measure, got {c_on}");
    assert!(s_on * 20 >= c_on * 19, "on: {s_on} of {c_on} river towns on the map's river");
    assert!(s_off * 10 < c_off * 9, "control: off already has {s_off} of {c_off} on it, so the bar measures nothing");
    // With the nudge on (the app): a network river town is off its river
    // only where the nudge made it a harbour.
    let mut shore_p = on_p.clone();
    shore_p.civ.port_shore = true;
    let shore = civ(&shore_p, &[]);
    for s in shore.settlements.iter().filter(|s| !shore.village_tids.contains(&s.tid)) {
        let (x, y) = (s.placement.x, s.placement.y);
        let near = (y.saturating_sub(reach)..=(y + reach).min(gh - 1))
            .any(|yy| (x.saturating_sub(reach)..=(x + reach).min(gw - 1)).any(|xx| on_cells[yy * gw + xx]));
        assert!(!near || on_cells[y * gw + x] || s.placement.coastal, "nudge on: a river town at ({x}, {y}) off its river and no harbour");
    }
    for (i, s) in on.settlements.iter().enumerate() {
        if on.village_tids.contains(&s.tid) {
            continue;
        }
        let (sx, sy) = (s.placement.x as f64, s.placement.y as f64);
        assert!(
            on.ways.iter().any(|w| w.a_idx == i || w.b_idx == i || w.pts.iter().any(|&(qx, qy)| (qx - sx).powi(2) + (qy - sy).powi(2) <= 2.25)),
            "network town {i} at ({sx}, {sy}) has no way"
        );
    }
}

/// Protects: Ruling FF item 5 (owner 2026-11-15) on a real world (the 256 x
/// 192 app fixture): with `civ.map_rivers` on, the network the civ pass sites
/// towns and prices roads on is the map's own (`WorldState::stream_order`):
/// every settlement's panel `river_order` reading is the map's order at its
/// cell, and `civ_river_network` hands back exactly the map's order and
/// polylines. Off, it is the rebuild (`fresh_river_network_with`), which on
/// this world differs from the map's (premise), so the panel reads the
/// rebuild and the towns or roads move; and with Ruling EX's frontage term
/// off the map's network is still the one read. MUTATION: the helper
/// ignoring the switch, `compute_civilisation` passing `false`, or tracing
/// the map's network only for the frontage term, fails a bar.
#[test]
fn towns_and_roads_read_the_maps_rivers() {
    let (ws, base) = world();
    let (gw, gh) = (base.gw, base.gh);
    assert!(base.civ.map_rivers, "premise: the app reads the map's rivers");
    let map = map_river_network(ws, gw, gh).expect("premise: the fixture has a map network");
    let (on_o, on_p) = civ_river_network(ws, gw, gh, ws.sea_level, base.world, base.river_density, base.map_width_km, true, Some(&map));
    assert_eq!(on_o.as_slice(), map.1, "on: the map's order");
    assert_eq!(on_p, map.0, "on: the map's polylines");
    let (off_o, _) = civ_river_network(ws, gw, gh, ws.sea_level, base.world, base.river_density, base.map_width_km, false, Some(&map));
    let rebuilt = crate::fresh_river_network_with(&ws.field, &ws.flow_discharge, gw, gh, ws.sea_level, base.world, base.river_density, base.map_width_km, ws.integrated_drainage, cartalith_engine::routing_roughness_of(ws.routing_roughness, gw, gh, base.world).as_ref(), cartalith_engine::fill_tilt_of(ws.basin_routing)).0;
    assert_eq!(off_o, rebuilt, "off: the rebuild");
    assert_ne!(off_o.as_slice(), map.1, "premise: the rebuild is not the map's network on this world");
    let (no_o, _) = civ_river_network(ws, gw, gh, ws.sea_level, base.world, base.river_density, base.map_width_km, true, None);
    assert_eq!(no_o, rebuilt, "on with no map network (a loaded save): the rebuild");

    let mut off_p = base.clone();
    off_p.civ.map_rivers = false;
    let (on, off) = (civ(base, &[]), civ(&off_p, &[]));
    let reads = |c: &CivData, order: &[i16]| {
        c.settlements.iter().zip(&c.explanations).all(|(s, e)| e.river_order == order[s.placement.y * gw + s.placement.x])
    };
    assert!(reads(&on, map.1), "on: every settlement reads the map's order");
    assert!(reads(&off, &rebuilt), "off: every settlement reads the rebuild");
    // On with Ruling EX's frontage term off: the map's network is still traced for siting.
    let mut nofront_p = base.clone();
    nofront_p.civ.river_front = false;
    assert!(reads(&civ(&nofront_p, &[]), map.1), "on, frontage off: every settlement reads the map's order");
    let cells = |c: &CivData| c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
    let paths = |c: &CivData| c.ways.iter().map(|w| w.pts.clone()).collect::<Vec<_>>();
    assert!(cells(&on) != cells(&off) || paths(&on) != paths(&off), "the switch moved no town and no road");
}

/// Protects: Ruling FF item 6 (owner 2026-11-15): `harbour_badge` keeps a
/// radius badge only with sea in the town box and never makes one, on a
/// synthetic coast (sea west of `x = 10` on a 64-cell, 800 km grid, a cell
/// 12.5 km); and on the 256 x 192 app fixture, with `civ.harbour_box` on,
/// the towns stand where they stood with it off and the badged set is
/// exactly the radius badges whose box holds sea (premise: at least one
/// radius badge has none), and the sea lanes do not grow. Read with Ruling
/// FK's `civ.port_reach` off (2026-11-16): within its 4 km radius every
/// badged town of this fixture has sea in its box, so the gate would have
/// nothing to drop; this bar is the gate's, on the reference radius.
/// MUTATION: dropping the `radius_badge &&`, the box test, or the gate in
/// `compute_civilisation` fails a bar.
#[test]
fn a_harbour_needs_sea_in_the_town_box() {
    let (gw, gh) = (64usize, 64usize);
    let field: Vec<f32> = (0..gw * gh).map(|i| if i % gw < 10 { 0.2 } else { 0.6 }).collect();
    let wb: Vec<u8> = (0..gw * gh).map(|i| u8::from(i % gw < 10)).collect();
    // Cell 9 is sea (its box straddles the shore); cell 12 is 2 cells inland.
    assert!(harbour_badge(true, &field, &wb, gw, gh, 0.42, 800.0, 9, 30), "sea in the box: kept");
    assert!(!harbour_badge(true, &field, &wb, gw, gh, 0.42, 800.0, 12, 30), "no sea in the box: dropped");
    assert!(!harbour_badge(false, &field, &wb, gw, gh, 0.42, 800.0, 9, 30), "never makes a badge");

    let (ws, app) = world();
    assert!(app.civ.harbour_box, "premise: the app gates the badge");
    let mut base = app.clone();
    base.civ.port_reach = false;
    let base = &base;
    let mut off_p = base.clone();
    off_p.civ.harbour_box = false;
    let (on, off) = (civ(base, &[]), civ(&off_p, &[]));
    let cells = |c: &CivData| c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
    assert_eq!(cells(&on), cells(&off), "the gate moves no town: it runs after placement");
    let badged = |c: &CivData| c.settlements.iter().filter(|s| s.placement.coastal).map(|s| (s.placement.x, s.placement.y)).collect::<HashSet<_>>();
    let (b_on, b_off) = (badged(&on), badged(&off));
    let sea = |&(x, y): &(usize, usize)| {
        crate::urban_adapter::um_box_has_sea(&ws.field, &off.water_bodies, base.gw, base.gh, ws.sea_level, base.map_width_km, x as f64, y as f64)
    };
    let kept: HashSet<_> = b_off.iter().copied().filter(sea).collect();
    assert!(b_off.len() > kept.len(), "premise: the radius badges a town with no sea in its box ({} badges, {} with sea)", b_off.len(), kept.len());
    assert_eq!(b_on, kept, "on: exactly the radius badges whose box holds sea");
    assert!(on.sea_routes.len() <= off.sea_routes.len(), "fewer ports, no more lanes: {} vs {}", on.sea_routes.len(), off.sea_routes.len());
}

/// Protects: Ruling FI items 1 and 3 (owner 2026-11-16) on the 256 x 192 app
/// fixture: with `civ.port_shore` on (and `civ.harbour_box`, as shipped),
/// at least one town moves (premise), every town that moved is within
/// `SHORE_NUDGE_KM` of where it stood with the switch off, every harbour
/// has sea in its box, and there are more harbours than with it off. With
/// it off the towns stand where Ruling FF left them. MUTATION: the
/// placement call passing `false` fails the harbour-count bar. A wider
/// reach (`shore_reach` floored at 12 cells, 2026-11-29) does not fail
/// here: every town this fixture nudges finds sea one cell away, so the
/// reach itself is held by `civ_settle_on_shore`'s own unit test.
///
/// Only the placed towns are paired, by index: villages and Ruling GL's
/// junction hamlets (both in `village_tids`) are founded later from the
/// road network, which follows the towns, so a nudged town may move one
/// of them by more than the nudge. On Ruling IH's remapped fixture a
/// junction hamlet did (9.22 cells, its capital nudged one cell); the
/// placed towns all stayed within the reach.
#[test]
fn port_candidates_move_onto_the_shore() {
    // A world of its own: the shared one lost its only port without sea in its box when R1.5's fixes went on (SW-1, 2026-12-23). Seed 1
    // had two until the towns read the world's own rock (SW-2, the same day); of 26 seeds tried 31337 serves this and `river_frontage_reaches_placement`.
    let own = world_of(31337);
    let (ws, base) = (&own.0, &own.1);
    assert!(base.civ.port_shore && base.civ.harbour_box, "premise: the app nudges ports and gates the badge");
    let mut off_p = base.clone();
    off_p.civ.port_shore = false;
    let (on, off) = (civ_on(ws, base, &[]), civ_on(ws, &off_p, &[]));
    let placed = |c: &CivData| c.settlements.iter().filter(|s| !c.village_tids.contains(&s.tid)).cloned().collect::<Vec<_>>();
    let (on_t, off_t) = (placed(&on), placed(&off));
    // Placed towns only; on Ruling II's world (`hypsometry_ii`, 2026-11-29) this fixture founds no village or
    // junction hamlet (15 of 15 placed), so the filter is not exercised here and is not a premise.
    assert!(on_t.len() > 1, "premise: placed towns ({} of {})", on_t.len(), on.settlements.len());
    assert_eq!(on_t.len(), off_t.len(), "the nudge adds and drops no town");
    let cell_km = base.map_width_km / base.gw as f64;
    let mut moved = 0usize;
    for (a, b) in on_t.iter().zip(&off_t) {
        let d = ((a.placement.x as f64 - b.placement.x as f64).powi(2) + (a.placement.y as f64 - b.placement.y as f64).powi(2)).sqrt();
        if d > 0.0 {
            moved += 1;
            let reach = (crate::SHORE_NUDGE_KM / cell_km).floor().max(1.0);
            assert!(d <= reach, "a town moved {d:.2} cells, past the {reach} the nudge may");
        }
    }
    assert!(moved > 0, "premise: the fixture has a port candidate with no sea in its box");
    let sea = |s: &crate::NamedSettlement| {
        crate::urban_adapter::um_box_has_sea(&ws.field, &on.water_bodies, base.gw, base.gh, ws.sea_level, base.map_width_km, s.placement.x as f64, s.placement.y as f64)
    };
    assert!(on.settlements.iter().filter(|s| s.placement.coastal).all(sea), "every harbour has sea in its box");
    let ports = |c: &CivData| c.settlements.iter().filter(|s| s.placement.coastal).count();
    assert!(ports(&on) > ports(&off), "the nudge recovers harbours: {} vs {}", ports(&on), ports(&off));
}

/// Protects: Ruling FK item 2 (owner 2026-11-16) on the 256 x 192 app
/// fixture, with the shore nudge and the box gate off so the badge is the
/// radius test alone and no town moves: with `civ.port_reach` on, the
/// badged towns are a strict subset of those badged with it off (premise:
/// the fixture has a town with ocean between about 4 and 12.5 km), every
/// town stands where it did, and every badged town has an ocean cell
/// within `civ_port_radius_cells` of it. MUTATION: `compute_civilisation`
/// passing `false` for `port_reach` fails the subset bar.
#[test]
fn ports_are_only_towns_within_about_4_km_of_the_ocean() {
    let (_ws, base) = world();
    assert!(base.civ.port_reach, "premise: the app shrinks the port reach");
    let mut on_p = base.clone();
    on_p.civ.port_shore = false;
    on_p.civ.harbour_box = false;
    let mut off_p = on_p.clone();
    off_p.civ.port_reach = false;
    let (on, off) = (civ(&on_p, &[]), civ(&off_p, &[]));
    let at = |c: &CivData| c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
    assert_eq!(at(&on), at(&off), "the reach moves no town");
    let badged = |c: &CivData| c.settlements.iter().filter(|s| s.placement.coastal).map(|s| (s.placement.x, s.placement.y)).collect::<HashSet<_>>();
    let (b_on, b_off) = (badged(&on), badged(&off));
    assert!(b_on.is_subset(&b_off) && b_on.len() < b_off.len(), "on: fewer port candidates, all of them candidates off ({} vs {})", b_on.len(), b_off.len());
    let r = crate::civ_port_radius_cells(base.gw, base.map_width_km / base.gw as f64, true) as i64;
    let (gw, gh) = (base.gw as i64, base.gh as i64);
    for &(x, y) in &b_on {
        let ocean = (-r..=r).any(|dy| (-r..=r).any(|dx| {
            let (xx, yy) = (x as i64 + dx, y as i64 + dy);
            dx * dx + dy * dy <= r * r && xx >= 0 && yy >= 0 && xx < gw && yy < gh && on.water_bodies[(yy * gw + xx) as usize] == 1
        }));
        assert!(ocean, "a port candidate at ({x}, {y}) with no ocean within {r} cells");
    }
}

/// Protects: Ruling FI item 2 (owner 2026-11-16) on the 256 x 192 app
/// fixture: `civ.map_crossings` moves no town (it prices roads only, after
/// placement) and changes the road network (premise: the fixture's roads
/// cross rivers the map draws below the flow threshold), and with it on
/// every drawn crossing of the pricing network's rivers is charged in the
/// cost grid's own term (`civ_crossing_charge_map`), which it is not with it
/// off; with Ruling EU's trunk merge off too, so the network build alone
/// carries it. MUTATION: `compute_civilisation` passing `false` to the
/// network fails the merge-off bar.
#[test]
fn every_drawn_river_crossing_costs_the_road_network() {
    let (ws, base) = world();
    assert!(base.civ.map_crossings, "premise: the app charges every drawn crossing");
    // F27's junction hamlets sit on the roads this rule re-prices, so they are held off: the claim is about placement.
    let mut on_p = base.clone();
    on_p.civ.junction_settlements = false;
    let mut off_p = on_p.clone();
    off_p.civ.map_crossings = false;
    let (on, off) = (civ(&on_p, &[]), civ(&off_p, &[]));
    let cells = |c: &CivData| c.settlements.iter().map(|s| (s.placement.x, s.placement.y)).collect::<Vec<_>>();
    assert_eq!(cells(&on), cells(&off), "the crossing rule moves no town");
    let paths = |c: &CivData| c.ways.iter().map(|w| w.pts.clone()).collect::<Vec<_>>();
    assert_ne!(paths(&on), paths(&off), "the crossing rule changed no road");
    // With Ruling EU's trunk merge off, so only the network build carries the switch.
    let mut on_nm = base.clone();
    on_nm.civ.merge_ways = false;
    let mut off_nm = on_nm.clone();
    off_nm.civ.map_crossings = false;
    assert_ne!(paths(&civ(&on_nm, &[])), paths(&civ(&off_nm, &[])), "merge off: the network build ignored the crossing rule");
    let map = map_river_network(ws, base.gw, base.gh).expect("premise: a map network");
    let charge = |mc: bool| {
        crate::civ_crossing_charge_map(&ws.field, &on.water_bodies, &ws.flow_discharge, map.1, base.gw, base.gh, ws.sea_level, base.map_width_km, mc)
    };
    let (c_on, c_off) = (charge(true), charge(false));
    let land_river = |i: usize| map.1[i] >= 1 && (ws.field[i] as f64) >= ws.sea_level && on.water_bodies[i] == 0;
    let river_cells: Vec<usize> = (0..map.1.len()).filter(|&i| land_river(i)).collect();
    assert!(river_cells.iter().all(|&i| c_on[i] > 0.0), "on: every land cell of a drawn river is charged");
    assert!(river_cells.iter().any(|&i| c_off[i] == 0.0), "premise: off, some drawn river cell is free");
}

/// A minimal road `Way` joining settlement indices `a` and `b`, named `"a-b"`, so the remap
/// test can read endpoints and names back.
fn way(a: usize, b: usize) -> Way {
    Way {
        tid: 0,
        pts: vec![(0.0, 0.0), (1.0, 1.0)],
        brks: Vec::new(),
        km: 1.0,
        name: format!("{a}-{b}"),
        way_type: WayType::Road,
        a_idx: a,
        b_idx: b,
        hidden: false,
    }
}

/// Protects: `recovery_index_map` plus `remap_after_recovery` on a hand-built case (settlement
/// 1 of 4 abandoned): surviving edges and ways are re-pointed to the new indices, everything
/// touching the abandoned place is removed, and the network ways are rebuilt from the
/// re-pointed topology.
///
/// The remap itself on a hand-built case: settlement 1 of 4 abandoned.
#[test]
fn remap_repoints_survivors_and_removes_what_touched_the_abandoned() {
    let place = |i: u64| CollapsePlace {
        tid: i,
        x: 0,
        y: 0,
        kind: SettlementKind::Town,
        pop: 100.0,
        fortified: false,
        ruins: false,
        port: false,
    };
    let map = recovery_index_map(4, &[place(0), place(2), place(3)]);
    assert_eq!(map, vec![Some(0), None, Some(1), Some(2)]);

    let edge = |a, b| RoadEdge { a, b, path: Vec::new() };
    let mut topology = HierarchicalNetworkResult {
        edges: vec![edge(0, 2), edge(1, 3), edge(2, 3), edge(0, 1)],
        usage_count: Vec::new(),
        degree_of: Vec::new(),
    };
    // Four network ways, then two village connectors.
    let ways = vec![way(0, 2), way(1, 3), way(2, 3), way(0, 1), way(3, 1), way(3, 0)];
    let out = remap_after_recovery(&map, &mut topology, ways, 4, |t| t.edges.iter().map(|e| way(e.a, e.b)).collect());
    let edges: Vec<(usize, usize)> = topology.edges.iter().map(|e| (e.a, e.b)).collect();
    assert_eq!(edges, vec![(0, 1), (1, 2)], "old 0-2 and 2-3, re-pointed; both edges touching 1 gone");
    let ways: Vec<(usize, usize, &str)> = out.iter().map(|w| (w.a_idx, w.b_idx, w.name.as_str())).collect();
    assert_eq!(ways, vec![(0, 1, "0-1"), (1, 2, "1-2"), (2, 0, "3-0")], "network rebuilt, connector 3-1 gone, 3-0 re-pointed");
}

/// Protects: Ruling BO's civ half: a recompute keeps the forced lakes
/// (`compute_civilisation`'s `forced_lakes`), so the civ layer reads the
/// water the map draws. The mask covers the 3 x 3 around a settlement
/// the unforced run placed -- land by construction -- and the forced run
/// must classify it lake and place nothing on it. `None` must reproduce
/// the unforced classification exactly (no golden moves).
#[test]
fn a_recompute_keeps_the_forced_lakes_and_builds_nothing_on_them() {
    let mut p = cartalith_engine::params::defaults();
    p.gw = 192;
    p.gh = 128;
    p.tect.seed = 4242;
    p.use_gpu = false;
    let ws = cartalith_engine::generate_terrain(&p);
    let run = |forced: Option<&[u8]>| {
        let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, ws.sea_floor_settled, &p);
        compute_civilisation_with(&|_| {}, &ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), forced, p.lake_balance, p.lake_inflow_fill)
    };
    let plain = run(None);
    let s = plain.settlements.first().expect("premise: the fixture world places settlements");
    let (sx, sy) = (s.placement.x, s.placement.y);
    assert_eq!(plain.water_bodies[sy * p.gw + sx], 0, "premise: a settlement stands on land");
    let mut mask = vec![0u8; p.gw * p.gh];
    let mut block = Vec::new();
    for y in sy.saturating_sub(1)..=(sy + 1).min(p.gh - 1) {
        for x in sx.saturating_sub(1)..=(sx + 1).min(p.gw - 1) {
            mask[y * p.gw + x] = 1;
            block.push((x, y));
        }
    }
    let forced = run(Some(&mask));
    for &(x, y) in &block {
        assert_eq!(forced.water_bodies[y * p.gw + x], 2, "forced cell ({x}, {y}) is lake in the civ layer");
        assert!(
            !forced.settlements.iter().any(|t| (t.placement.x, t.placement.y) == (x, y)),
            "a settlement was placed on forced lake cell ({x}, {y})"
        );
    }
    assert_eq!(run(None).water_bodies, plain.water_bodies, "no mask, no change");
}

/// Protects: Recompute civilisation on a planet asks the village tracks for the slope across the date line. Flat land
/// with a step between the last column and the first. A village in column 0 has a town 20 cells down that column and
/// another 21 cells east on the flat. Seen across the line the first column is steep, and the track goes east; with the
/// line taken as a map edge the nearer town down the column wins.
/// MUTATION: `wrap_slope: false` in `compute_civilisation`'s village-track `RouteContext`.
#[test]
fn a_village_track_on_a_planet_counts_the_step_at_the_date_line() {
    // Heights 0.5 and 1.0: both land; across the line the first column is four times as dear as flat ground.
    let (ws, p) = drawn_planet(|x, _| if x < GW / 2 { 0.5 } else { 1.0 });
    let place = |tid: u64, x: usize, y: usize, kind, capital| NamedSettlement {
        tid,
        placement: SettlementPlacement { x, y, suit: 0.5, faction: 1, capital, kind, coastal: false },
        name: format!("T{tid}"),
        pop: 1_000,
    };
    let keep = KeptCiv {
        rock_column: false,
        seed_villages: false,
        settlements: vec![place(1, 0, 6, SettlementKind::Capital, true), place(2, 0, 26, SettlementKind::Hamlet, false), place(3, 21, 26, SettlementKind::Town, false)],
        next_tid: 4,
        village_tids: [2].into_iter().collect(),
        way_tids: Default::default(),
    };
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, true, ws.sea_level, ws.sea_floor_settled, &p);
    let civ = compute_civilisation_with(&|_| {}, &ws, p.gw, p.gh, true, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], Some(keep), (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
    let tracks: Vec<u64> = civ.ways.iter().filter(|w| w.way_type == WayType::Ancient).map(|w| civ.settlements[w.b_idx].tid).collect();
    assert_eq!(tracks, [3], "one track, to the town on the flat");
}

/// Protects: placement on a planet measures a site's distance to the ocean across the date line, and near the ocean it
/// looks 30 km for a water's edge, not 12. The sea is the last three columns and a river runs down column 4, three
/// cells of 5 km from the first column: only the ocean across the line lets a town at column 0 move to the river bank.
/// MUTATIONS: `false` for `world` after `opts.port_reach` in `compute_civilisation`'s placement call; `false` for
/// `wrap_ocean` at `civ_ocean_dist_field` in `cartalith-civ`.
#[test]
fn a_town_by_the_date_line_reaches_a_river_bank_because_the_ocean_is_near() {
    // Sea level is 0.42; the land rises slowly from the first column, so nothing on it is a lake.
    let (mut ws, p) = drawn_planet(|x, _| if x >= GW - 3 { 0.3 } else { 0.55 + 0.002 * x as f32 });
    ws.flow_discharge = std::sync::Arc::new((0..ws.field.len()).map(|i| if i % GW == 4 { 1.0e4 } else { 0.0 }).collect());
    let (o, w) = coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, true, ws.sea_level, ws.sea_floor_settled, &p);
    let civ = compute_civilisation_with(&|_| {}, &ws, p.gw, p.gh, true, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
    let by_the_line: Vec<usize> = civ.settlements.iter().map(|s| s.placement.x).filter(|&x| x < 8).collect();
    assert!(!by_the_line.is_empty(), "premise: towns between the date line and the river");
    assert!(by_the_line.iter().all(|&x| x == 3 || x == 5), "each beside the river: columns {by_the_line:?}");
}
