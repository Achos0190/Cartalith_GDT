//! Tests of [`super`]'s rules on small hand-built worlds: no generate. The whole path through `WorldGen`, item by item on a
//! generated world, is `cartalith-godot`'s `tests/regen_keep_gate.rs` over `_regenkeep_probe.gd`'s archives; the tests that also
//! need `civ_merge`, `civ_clear_places_state` or the log of the ground's edits are its `src/regen_keep_tests.rs`.

use super::fixtures::*;
use super::*;
use crate::pipeline::fixtures::empty_civ;
use crate::{Province, SettlementKind};

/// A second copy of the members these tests read (`CivData` is not `Clone`: the app never holds two).
fn copy(c: &CivData) -> CivData {
    let mut o = empty_civ(c.settlements.clone(), c.territory.clone());
    (o.ways, o.places, o.next_tid) = (c.ways.clone(), c.places.clone(), c.next_tid);
    (o.place_extras, o.village_tids) = (c.place_extras.clone(), c.village_tids.clone());
    o
}

/// The settlement with `tid`, by reference.
fn by_tid(c: &CivData, tid: u64) -> Option<&NamedSettlement> {
    c.settlements.iter().find(|s| s.tid == tid)
}

/// Protects: with nothing changed, a regenerate gives back the same ids, roads and counter, asks for no second pass and
/// parks nothing, twice over (the second equals the first).
#[test]
fn an_unedited_world_comes_back_as_it_was() {
    // The live ids are not 1..=3: this world has been through a regenerate before.
    let mut start = placed(vec![town(21, "Ard", 10, 10), town(22, "Bel", 40, 10), town(23, "Cor", 70, 10)], 30);
    start.ways[0].tid = 25;
    let mut one = placed(generated(), 10);
    let (_, derive) = run(copy(&start), &mut one);
    assert!(!derive, "nothing the roads read has changed");
    assert_eq!(one.settlements, start.settlements);
    assert_eq!((one.ways[0].tid, one.next_tid), (25, 30));
    assert!(one.places.parked.is_empty());
    let mut two = placed(generated(), 10);
    run(copy(&one), &mut two);
    assert_eq!((two.settlements, two.places, two.next_tid), (one.settlements, one.places, one.next_tid));
}

/// Protects: each field a person can change on a place comes across, and only those: the unedited population follows
/// the new world. One assertion a field, so dropping any one turns this red.
#[test]
fn every_edited_field_is_carried_and_unedited_ones_follow_the_new_world() {
    let mut old = placed(generated(), 10);
    {
        let s = &mut old.settlements[0];
        s.name = "Kingsport".into();
        s.pop = 4321;
        s.placement.faction = 3;
        s.placement.kind = SettlementKind::Capital;
        s.placement.capital = true;
    }
    old.place_extras.set_history(1, "Founded by exiles");
    let mut now = generated();
    now[0].pop = 1111;
    now[1].pop = 2222;
    let mut fresh = placed(now, 10);
    let (_, derive) = run(old, &mut fresh);
    let s = by_tid(&fresh, 1).expect("the place is here");
    assert_eq!(s.name, "Kingsport");
    assert_eq!(s.pop, 4321);
    assert_eq!(s.placement.faction, 3);
    assert_eq!((s.placement.kind, s.placement.capital), (SettlementKind::Capital, true));
    assert_eq!(fresh.place_extras.get(1).history, "Founded by exiles");
    assert_eq!(by_tid(&fresh, 2).unwrap().pop, 2222, "an unedited value is generated data");
    assert_eq!(fresh.places.generated.as_ref().unwrap()[0].pop, 1111, "the record is the new placement's, so the edit still shows as one");
    assert!(derive, "a changed tier, polity or population moves roads and territory");
}

/// Protects: a rename alone asks for no second pass (roads and trade do not read a name).
#[test]
fn a_rename_alone_does_not_derive_the_layer_again() {
    let mut old = placed(generated(), 10);
    old.settlements[1].name = "Nareth".into();
    let mut fresh = placed(generated(), 10);
    let (_, derive) = run(old, &mut fresh);
    assert_eq!(by_tid(&fresh, 2).unwrap().name, "Nareth");
    assert!(!derive);
}

/// Protects: the owner's central rule. When the edited place is not in the new world, its edit is parked whole, no other
/// place takes its id or its name, and when the place comes back so does the edit.
#[test]
fn an_edit_without_a_place_is_parked_and_never_lands_on_another() {
    let mut old = placed(generated(), 10);
    old.settlements[1].name = "Nareth".into();
    old.place_extras.set_history(2, "The old crossing");
    // Bel is gone; a new town deals the name "Bel" far away, which is what names in placement order do.
    let mut fresh = placed(vec![town(1, "Ard", 10, 10), town(2, "Bel", 90, 90), town(3, "Cor", 70, 10)], 10);
    let (_, _) = run(old, &mut fresh);
    assert!(by_tid(&fresh, 2).is_none(), "id 2 is Nareth's and names nothing now");
    assert!(fresh.settlements.iter().all(|s| s.name != "Nareth"));
    let far = fresh.settlements.iter().find(|s| s.placement.x == 90).unwrap();
    assert_eq!((far.tid, far.name.as_str()), (10, "Bel"), "a new place gets an id the old world never issued");
    assert_eq!(fresh.places.parked.len(), 1);
    let p = &fresh.places.parked[0];
    assert_eq!((p.tid, p.live.as_ref().unwrap().name.as_str(), p.reason), (2, "Nareth", ParkReason::NoPlace));
    assert_eq!(p.extras.as_ref().unwrap().history, "The old crossing");

    let mut back = placed(generated(), 10);
    run(fresh, &mut back);
    assert_eq!(by_tid(&back, 2).unwrap().name, "Nareth");
    assert_eq!(back.place_extras.get(2).history, "The old crossing");
    assert!(back.places.parked.is_empty());
}

/// Protects: an unedited place that something else is filed against (a link, a conflict, a frozen town) waits too, and
/// one nothing names is simply gone.
#[test]
fn a_place_the_users_data_names_waits_for_its_return() {
    let mut fresh = placed(vec![town(1, "Ard", 10, 10)], 10);
    let old = OldCiv::from(placed(generated(), 10));
    attach(&old, &mut fresh, 5.0, None, &|_| true, &HashSet::from([3]), false);
    assert_eq!(fresh.places.parked.iter().map(|p| p.tid).collect::<Vec<_>>(), vec![3]);
}

/// Protects: a place that moved a little is still the same one; the same name beyond the radius is not, and neither is
/// another name nearby. Across the seam of a wrapped map the short way round counts.
#[test]
fn a_place_is_followed_only_within_the_stop_radius() {
    let was = [town(1, "Ard", 10, 10)];
    let seek = |s| [Seek { stood: vec![s], named: false }];
    let hit = |now: NamedSettlement, wrap| match_places(&seek(&was[0]), &[now], 5.0, wrap)[0];
    assert_eq!(hit(town(1, "Ard", 13, 13), None), Some(0), "4.2 cells off");
    assert_eq!(hit(town(1, "Ard", 14, 13), None), None, "5 cells off: outside");
    assert_eq!(hit(town(1, "Bel", 11, 10), None), None, "a neighbour with another name");
    assert_eq!(hit(town(1, "Bel", 10, 10), None), Some(0), "the same cell is the same place, whatever its name");
    assert_eq!(hit(town(1, "Ard", 98, 10), None), None);
    assert_eq!(hit(town(1, "Ard", 98, 10), Some(100)), None, "12 cells round the seam");
    assert_eq!(match_places(&seek(&town(1, "Ard", 1, 10)), &[town(1, "Ard", 98, 10)], 5.0, Some(100))[0], Some(0), "3 cells round the seam");
}

/// Protects: a deleted settlement stays deleted, with its road, and is not read as an edit that lost its place; the
/// indices of what is left still name the right towns.
#[test]
fn a_deleted_place_stays_deleted() {
    let mut old = placed(generated(), 10);
    old.settlements.remove(0);
    let mut fresh = placed(generated(), 10);
    fresh.ways = vec![way(8, 0, 1), way(9, 1, 2)];
    fresh.province_list = vec![Province { id: 1, faction: 1, name: "P".into(), capital_settlement_index: 2 }];
    let (_, derive) = run(old, &mut fresh);
    assert_eq!(fresh.settlements.iter().map(|s| s.tid).collect::<Vec<_>>(), vec![2, 3]);
    assert_eq!(fresh.ways.iter().map(|w| (w.a_idx, w.b_idx)).collect::<Vec<_>>(), vec![(0, 1)]);
    assert_eq!(fresh.province_list[0].capital_settlement_index, 1);
    assert!(derive);
    // Deleted once is deleted for good.
    let mut again = placed(generated(), 10);
    run(fresh, &mut again);
    assert_eq!(again.settlements.len(), 2);
}

/// Protects: a settlement the user put down keeps its id, name and place-editor row, takes a newly generated one's cell
/// over, and waits (rather than vanishing) while its ground is water.
#[test]
fn a_hand_placed_settlement_is_put_back_or_waits() {
    let mut old = placed(generated(), 10);
    old.settlements.push(town(12, "My Hold", 55, 55));
    old.place_extras.set_name_given(12, true);
    old.next_tid = 13;
    let mut now = generated();
    now.push(town(4, "Intruder", 55, 55));
    let mut fresh = placed(now.clone(), 10);
    let o = OldCiv::from(old);
    assert!(attach(&o, &mut fresh, 5.0, None, &|_| true, &HashSet::new(), false));
    assert_eq!(by_tid(&fresh, 12), Some(&town(12, "My Hold", 55, 55)));
    assert!(fresh.place_extras.get(12).name_given);
    assert!(fresh.settlements.iter().all(|s| s.name != "Intruder"), "one settlement to a cell");

    let mut wet = placed(generated(), 10);
    let o = OldCiv::from(fresh);
    attach(&o, &mut wet, 5.0, None, &|_| false, &HashSet::new(), false);
    assert!(by_tid(&wet, 12).is_none());
    // The displaced Intruder waits too, as a deletion: it stays off the map, which is what the user made of that cell.
    let waiting: Vec<_> = wet.places.parked.iter().filter(|p| p.live.is_some()).map(|p| (p.tid, p.reason)).collect();
    assert_eq!(waiting, vec![(12, ParkReason::Water)]);
    let mut dry = placed(generated(), 10);
    run(wet, &mut dry);
    assert_eq!(by_tid(&dry, 12).map(|s| s.name.as_str()), Some("My Hold"));
}

/// Protects: a project saved before the record. Nothing can prove which values are the user's, so every old value that
/// differs is kept, a zero-suitability place is taken for hand-placed, and an unmatched place waits instead of going.
#[test]
fn without_a_record_the_old_values_win_and_nothing_is_dropped() {
    let mut old = placed(generated(), 10);
    old.places = PlaceRecord::default();
    old.settlements[0].name = "Kingsport".into();
    let mut hand = town(12, "My Hold", 55, 55);
    hand.placement.suit = 0.0;
    old.settlements.push(hand);
    let mut fresh = placed(vec![town(1, "Ard", 10, 10), town(2, "Bel", 40, 10)], 10);
    run(old, &mut fresh);
    assert_eq!(by_tid(&fresh, 1).unwrap().name, "Kingsport");
    assert!(by_tid(&fresh, 12).is_some());
    assert_eq!(fresh.places.parked.iter().map(|p| (p.tid, p.reason)).collect::<Vec<_>>(), vec![(3, ParkReason::Unrecorded)]);
    assert!(fresh.places.generated.is_some(), "from here on it is recorded");
    for r in [ParkReason::NoPlace, ParkReason::Water, ParkReason::Unrecorded] {
        assert_eq!(ParkReason::from_key(r.key()), r, "the saved word reads back");
    }
}

/// Protects: the village flag and the founding year of a generated place follow the new ids, and a year the generator
/// gave is not mistaken for one the user typed.
#[test]
fn flags_and_years_follow_the_new_ids() {
    let year = generation_founding_year(1000);
    let mut old = placed(vec![town(21, "Ard", 10, 10), town(22, "Bel", 40, 10)], 30);
    old.place_extras.set_founded(21, Some(year));
    old.place_extras.set_founded(22, Some(412));
    let mut now = vec![town(1, "Ard", 10, 10), town(2, "Bel", 40, 10)];
    now[0].pop = 90_000;
    let mut fresh = placed(now, 10);
    fresh.village_tids.insert(2);
    fresh.place_extras.set_founded(1, Some(-900));
    fresh.place_extras.set_founded(2, Some(-60));
    run(old, &mut fresh);
    assert_eq!(fresh.place_extras.get(21).founded, Some(-900), "generated then, generated now");
    assert_eq!(fresh.place_extras.get(22).founded, Some(412), "typed");
    assert_eq!(fresh.village_tids, HashSet::from([22]));
}

/// Protects: the roster is the user's, except that a culture or technology nobody changed follows the new parameters,
/// and a raised faction count adds rows without touching the old ones.
#[test]
fn the_kept_roster_follows_a_parameter_only_where_it_was_never_edited() {
    let seeded = FactionRoster::seeded(2);
    let mut made = PlaceRecord::default();
    made.note_factions(&seeded);
    let mut old = seeded.clone();
    assert!(old.set_field(1, "name", "The Concord"));
    assert!(old.set_field(1, "ag_tech", crate::roster::AG_TECH_LEVELS[4].key));
    let fresh = FactionRoster::seeded_with_tech(3, 3);
    let r = merge_roster(&old, &made, &fresh);
    assert_eq!(r.0.len(), 4);
    assert_eq!((r.0[1].name.as_str(), r.0[1].ag_tech.as_str()), ("The Concord", crate::roster::AG_TECH_LEVELS[4].key));
    assert_eq!(r.0[2].ag_tech, crate::roster::AG_TECH_LEVELS[3].key, "untouched, so the dial still works");
    assert_eq!(r.0[3], fresh.0[3]);
    assert_eq!(merge_roster(&old, &PlaceRecord::default(), &fresh).0[2], old.0[2], "not recorded: nothing is taken for untouched");
    assert_eq!(faction_edits(&old, &made.factions), 1);
}

/// Protects: an id the user's note names keeps its meaning or means nothing. The third row is the trap: a different
/// thing now holds a bound number and must give it up.
#[test]
fn a_bound_id_is_never_given_to_another_thing() {
    let bound = BTreeSet::from([3, 5]);
    // Now 1 was 3; now 2 was 7 (not bound); now 3 is new; now 4 was 4.
    let ids = hold_ids(&[(1, Some(3)), (2, Some(7)), (3, None), (4, Some(4))], &bound);
    assert_eq!(ids, BTreeMap::from([(1, 3), (3, 6)]), "3 moves to its own thing, the squatter past every id, 5 names nothing");
    assert!(hold_ids(&[(1, Some(2)), (2, Some(1))], &BTreeSet::new()).is_empty(), "nothing bound, nothing renumbered");
}

/// Protects: provinces keep their identity by seat and landmasses by shape, in the list, the raster and the name.
#[test]
fn provinces_and_landmasses_keep_their_ids_and_names() {
    let land = |id: i32, name: &str, cells: usize| Continent { id, name: name.into(), cells, min_x: 0, min_y: 0, max_x: cells, max_y: 1, cx: 0.0, cy: 0.0, faction: 0 };
    let prov = |id: i32, name: &str, i: usize| Province { id, faction: 1, name: name.into(), capital_settlement_index: i };
    let mut old = placed(generated(), 10);
    old.province_list = vec![prov(1, "Ardmark", 0), prov(2, "Belmark", 1)];
    old.continents = vec![land(1, "Great", 900), land(2, "Small", 90)];
    let mut now = placed(generated(), 10);
    now.province_list = vec![prov(1, "x", 1), prov(2, "y", 2)];
    now.provinces = vec![0, 1, 2, 1];
    now.continents = vec![land(1, "a", 950), land(2, "b", 90)];
    old.province_list.push(prov(3, "Cormark", 2));
    now.settlements[2].name = "Corra".into();
    let old = OldCiv::from(old);
    hold_regions(&old, &mut now, &BTreeSet::from([1, 2]), &BTreeSet::from([1, 2]));
    // Bel's keeps its name. Cor is called something else now, so its province takes the new world's name for it; and its
    // id 2 is bound to Bel's, so it gives it up for one past every id in use (3 is not bound, so it is not restored).
    assert_eq!(now.province_list.iter().map(|p| (p.id, p.name.as_str())).collect::<Vec<_>>(), vec![(2, "Belmark"), (3, "y")]);
    assert_eq!(now.provinces, vec![0, 2, 3, 2]);
    assert_eq!(now.continents.iter().map(|c| (c.id, c.name.as_str())).collect::<Vec<_>>(), vec![(3, "a"), (2, "Small")]);
}

/// Protects: a map without a civilisation gives none of the ids still in use to a new town.
#[test]
fn without_an_old_civilisation_every_id_in_use_stays_free() {
    let mut fresh = placed(generated(), 10);
    attach(&OldCiv::unknown(37), &mut fresh, 5.0, None, &|_| true, &HashSet::from([2, 37]), false);
    assert_eq!(fresh.settlements.iter().map(|s| s.tid).collect::<Vec<_>>(), vec![38, 39, 40]);
    assert!(fresh.ways[0].tid > 40 && fresh.next_tid > fresh.ways[0].tid);

}

/// Protects: a deleted settlement leaves the roads and provinces indexing the longer list, and their identity is still
/// read right; a province keeps its id when the seats before it change.
#[test]
fn a_deletion_moves_no_road_and_no_province_to_another_town() {
    let prov = |id, seat| Province { id, faction: 1, name: String::new(), capital_settlement_index: seat };
    let mut c = placed(generated(), 10);
    c.ways = vec![way(11, 0, 1), way(12, 1, 2)];
    c.province_list = vec![prov(1, 0), prov(2, 1), prov(3, 2)];
    c.provinces = vec![1, 2, 3, 0];
    let roads = road_ids(&c);
    let was = seats(&c);
    c.places.before_delete(&c.settlements);
    c.settlements.remove(0);
    assert_eq!(road_ids(&c), roads);
    assert_eq!(seats(&c).iter().map(|p| (p.id, p.seat)).collect::<Vec<_>>(), was.iter().map(|p| (p.id, p.seat)).collect::<Vec<_>>());

    // The pass that builds them again numbers from 1.
    c.places = PlaceRecord::default();
    c.province_list = vec![prov(1, 0), prov(2, 1)];
    c.provinces = vec![0, 1, 2, 0];
    keep_province_ids(&was, &mut c);
    assert_eq!(c.province_list.iter().map(|p| p.id).collect::<Vec<_>>(), vec![2, 3]);
    assert_eq!(c.provinces, vec![0, 2, 3, 0]);
}

/// Protects: Auto-populate's ids start above every id ever dealt, in every table that holds one.
#[test]
fn new_places_take_no_old_id() {
    let mut c = placed(generated(), 10);
    c.ways[0].tid = 9;
    c.village_tids = HashSet::from([2]);
    c.place_extras.0.insert(3, PlaceExtras::default());
    shift_ids(&mut c, 40);
    assert_eq!(c.settlements.iter().map(|s| s.tid).collect::<Vec<_>>(), vec![41, 42, 43]);
    assert_eq!(c.places.generated.as_ref().unwrap()[0].tid, 41);
    assert_eq!((c.ways[0].tid, c.next_tid), (49, 50));
    assert!(c.village_tids.contains(&42) && c.place_extras.0.contains_key(&43));
}

/// Protects: a value the user set stays the user's when a world in between generates that very value, through the saved
/// words too, for each field; and one nobody set still follows the dial.
#[test]
fn a_value_that_was_generated_in_between_stays_the_users() {
    let mut old = placed(generated(), 10);
    let s = &mut old.settlements[0];
    (s.name, s.pop, s.placement.faction, s.placement.kind) = ("Kingsport".into(), 4321, 3, SettlementKind::City);
    let edited = s.clone();
    // The world in between makes exactly the user's place.
    let mut between = generated();
    between[0] = NamedSettlement { tid: 1, ..edited.clone() };
    between[1].pop = 77;
    let mut away = placed(between, 10);
    run(old, &mut away);
    let set = away.places.set[&1];
    assert!(set.name && set.tier && set.faction && set.pop && !set.founded, "{set:?}");
    assert_eq!(PlaceSet::from_words(&set.words()), set);
    assert_eq!(away.places.set.len(), 1);
    let mut back = placed(generated(), 10);
    run(away, &mut back);
    assert_eq!(by_tid(&back, 1), Some(&edited));
    assert_eq!(by_tid(&back, 2).unwrap().pop, 1000);
}

/// Protects: a road and a lane taken off the map are found and taken off again, wait while the world does not have them,
/// and "all of them" holds for other ones too; a deletion taken back is none.
#[test]
fn removed_roads_and_lanes_stay_removed() {
    let lane = |a: (f64, f64), b: (f64, f64), n: usize| SeaRoute { pts: std::iter::once(a).chain((1..n).map(|_| b)).collect(), brks: vec![], km: 1.0, name: String::new() };
    let laid = || {
        let mut c = placed(generated(), 10);
        c.ways = vec![way(11, 0, 1), way(12, 1, 2), way(13, 0, 1)];
        // Two lanes of one pair, and one from a river mouth.
        c.sea_routes = vec![lane((10.0, 10.0), (40.0, 10.0), 5), lane((40.0, 10.0), (10.0, 10.0), 9), lane((3.5, 3.5), (70.0, 10.0), 4)];
        c.places.network = Some(Network::of(&c.ways, &c.sea_routes, &c.settlements));
        c
    };
    let whole = laid();
    assert_eq!(removals(&whole), 0);
    let mut c = laid();
    c.ways.remove(0);
    c.sea_routes.remove(1);
    c.sea_routes.remove(1);
    assert_eq!(removals(&c), 3);
    let old = OldCiv::from(c);
    assert!(old.held_ids(&BTreeSet::new()).collect::<HashSet<_>>().is_superset(&HashSet::from([1, 2, 3])));
    assert_eq!(old.way_tids.len(), 3, "a removed road still has its id");

    let mut now = laid();
    remove_ways_again(&mut now, &old.removed, false);
    assert_eq!(now.ways.iter().map(|w| w.tid).collect::<Vec<_>>(), vec![12, 13]);
    assert_eq!(now.sea_routes.iter().map(|r| r.pts.len()).collect::<Vec<_>>(), vec![5]);
    assert_eq!(removals(&now), 3);

    // A world without them, and back.
    let mut away = laid();
    (away.ways, away.sea_routes) = (vec![way(12, 1, 2)], vec![]);
    remove_ways_again(&mut away, &OldCiv::from(now).removed, false);
    assert_eq!(away.ways.len(), 1);
    let mut back = laid();
    remove_ways_again(&mut back, &OldCiv::from(away).removed, false);
    assert_eq!((back.ways.len(), back.sea_routes.len()), (2, 1));

    // Deleted one by one, down to the last: another world's are not among them. Cleared at once: they are.
    for cleared in [false, true] {
        let mut none = laid();
        none.ways.clear();
        none.sea_routes.clear();
        let old = OldCiv::from(none);
        let mut other = laid();
        other.ways = vec![way(20, 0, 2)];
        other.sea_routes = vec![lane((10.0, 10.0), (70.0, 10.0), 3)];
        remove_ways_again(&mut other, &old.removed, cleared);
        assert_eq!((other.ways.len(), other.sea_routes.len(), other.places.ways_cleared), if cleared { (0, 0, true) } else { (1, 1, false) });
    }
}

/// Protects: a removed faction stays removed, raising the count still adds, and its settlements are not read as edited.
#[test]
fn a_removed_faction_does_not_come_back() {
    let seeded = FactionRoster::seeded_with_tech;
    let mut c = placed(generated(), 10);
    c.faction_roster = seeded(3, 0);
    c.places.note_factions(&c.faction_roster);
    c.settlements[1].placement.faction = 3;
    c.places.generated = Some(c.settlements.clone());
    c.faction_roster.remove_last(&mut c.settlements, &mut c.territory);
    c.places.faction_removed(3);
    assert!(place_sets(&c).is_empty());
    assert_eq!(removals(&c), 1);
    assert_eq!(merge_roster(&c.faction_roster, &c.places, &seeded(3, 0)).0.len(), 3);
    assert_eq!(merge_roster(&c.faction_roster, &c.places, &seeded(5, 0)).0.len(), 5);
    c.settlements[0].placement.faction = 3;
    assert!(unclaim(&mut c) && c.settlements[0].placement.faction == 0 && !unclaim(&mut c));
}

/// Protects: a town that only a recorded year names comes back under its id, with its road; while it is away it is
/// counted for the years and not called an edit.
#[test]
fn recorded_years_keep_naming_their_towns() {
    let mut old = placed(generated(), 20);
    old.ways = vec![way(9, 0, 1), way(8, 1, 2)];
    old.civ_add_year(100);
    let years = old.timeline.clone();
    let old = OldCiv::from(old);
    let bound: HashSet<u64> = old.held_ids(&BTreeSet::new()).collect();
    let mut away = placed(vec![town(1, "Ard", 10, 10)], 10);
    away.ways.clear();
    attach(&old, &mut away, 5.0, None, &|_| true, &bound, false);
    away.timeline = years;
    assert_eq!(away.places.parked.iter().map(|p| p.tid).collect::<Vec<_>>(), vec![2, 3]);
    assert!(waiting_rows(&away.places).is_empty() && place_edits(&away) == 0);
    assert!(years_row(&away).unwrap().reason.starts_with("2 "));
    let old = OldCiv::from(away);
    let mut back = placed(generated(), 10);
    back.ways = vec![way(1, 0, 1), way(2, 1, 2)];
    attach(&old, &mut back, 5.0, None, &|_| true, &bound, false);
    assert_eq!(back.settlements.iter().map(|s| s.tid).collect::<Vec<_>>(), vec![1, 2, 3]);
    assert_eq!(back.ways.iter().map(|w| w.tid).collect::<Vec<_>>(), vec![9, 8]);
    assert!(back.places.parked.is_empty());
}

/// Protects: a name Rename all gave is kept while its landmass or province is not in the world, reported, and put back
/// when it is; a name taken back, or whose thing the open world's own recompute took away, is not.
#[test]
fn a_given_region_name_waits_for_its_region() {
    let prov = |id, name: &str, seat| Province { id, faction: 1, name: name.into(), capital_settlement_index: seat };
    let land = |name: &str, cells| Continent { id: 1, name: name.into(), cells, min_x: 0, min_y: 0, max_x: 9, max_y: 9, cx: 5.0, cy: 5.0, faction: 1 };
    let world = |name: &str, cells| {
        let mut c = placed(generated(), 10);
        (c.province_list, c.continents) = (vec![prov(1, name, 1)], vec![land(name, cells)]);
        c
    };
    let mut c = world("Given", 90);
    GivenNames::note(&mut c, &[1]);
    let lands = c.continents.clone();
    let none = (&BTreeSet::new(), &BTreeSet::new());

    let mut away = world("Made", 80);
    away.province_list.clear();
    hold_regions(&OldCiv::from(c), &mut away, none.0, none.1);
    assert_eq!(away.continents[0].name, "Made");
    assert_eq!(GivenNames::rows(&away).iter().map(|f| f.kind).collect::<Vec<_>>(), vec!["province", "continent"]);
    // A recompute of that world leaves what waits alone.
    let now = away.continents.clone();
    GivenNames::follow(&mut away, &[], &now);
    assert_eq!(GivenNames::rows(&away).len(), 2);

    let mut back = world("Made", 90);
    hold_regions(&OldCiv::from(away), &mut back, none.0, none.1);
    assert_eq!((back.province_list[0].name.as_str(), back.continents[0].name.as_str()), ("Given", "Given"));
    assert!(GivenNames::rows(&back).is_empty());

    // The open world's own coast moved.
    back.continents = vec![land("Other", 91)];
    GivenNames::follow(&mut back, &[], &lands);
    assert!(GivenNames::rows(&back).is_empty());
    // Taken back.
    back.province_list[0].name = "Made".into();
    assert_eq!(GivenNames::in_force(&back), GivenNames::default());
}

/// Protects: a note on a province and on a landmass finds the very same ones again after two worlds without them (a dial
/// moved, moved further and put back), though every generate numbers from 1; in between nothing else holds their ids. One
/// nothing names is not remembered. Red without [`AwayRegions`], and without the seat in [`OldCiv::held_ids`].
#[test]
fn a_named_region_gets_its_id_back_after_worlds_without_it() {
    let prov = |id, seat| Province { id, faction: 1, name: String::new(), capital_settlement_index: seat };
    // Bel holds province 2 and Cor province 3; the note is on 2, and on landmass 1.
    let home = || {
        let mut c = placed(generated(), 10);
        (c.province_list, c.provinces) = (vec![prov(1, 0), prov(2, 1), prov(3, 2)], vec![1, 2, 3, 0]);
        c.continents = vec![mass(1, 900, 0), mass(2, 90, 40)];
        c
    };
    // Ard alone, and somebody new.
    let away = || {
        let mut c = placed(vec![town(1, "Ard", 10, 10), town(2, "Dun", 40, 70)], 10);
        (c.province_list, c.provinces) = (vec![prov(1, 0), prov(2, 1)], vec![1, 2, 2, 0]);
        c.continents = vec![mass(1, 800, 0), mass(2, 90, 40)];
        c
    };
    let (note, land) = (BTreeSet::from([2]), BTreeSet::from([1]));
    let next = |old: CivData, mut c: CivData| {
        let old = OldCiv::from(old);
        attach(&old, &mut c, 5.0, None, &|_| true, &old.held_ids(&note).collect(), false);
        hold_regions(&old, &mut c, &note, &land);
        c
    };
    let mut c = home();
    for turn in 0..2 {
        c = next(c, away());
        assert!(c.province_list.iter().all(|p| p.id != 2) && !c.provinces.contains(&2) && c.continents.iter().all(|m| m.id != 1), "turn {turn}");
        assert_eq!((&c.places.away.provinces, &c.places.away.continents), (&vec![(2, 2)], &vec![(1, [900, 0, 0, 9, 9])]), "turn {turn}");
    }
    let c = next(c, home());
    let seat = |id| c.province_list.iter().find(|p| p.id == id).map(|p| c.settlements[p.capital_settlement_index].name.as_str());
    assert_eq!(seat(2), Some("Bel"));
    assert_eq!(c.provinces[1], 2, "the raster too");
    assert_eq!(c.continents.iter().find(|m| m.id == 1).map(|m| m.cells), Some(900));
    assert_eq!(c.places.away, AwayRegions::default(), "nothing is away any more");
}

/// Protects: a note never opens on another town than the one it was written on (owner's rule, 2026-12-27), whichever world it
/// was written in, and neither does one on its province. Bel (2, province 2) goes one cell on with its name; then Zed stands
/// on that cell. Zed is no Bel, although it stands where Bel last stood: it gets an id and a province of its own, so a note on
/// it is told apart from one on Bel, and back home each is where it was written or comes off and is listed (seeds 99 and 654:
/// both opened on Bel). Red when a town is asked to be the same as its last place only, or as any one of them.
#[test]
fn an_id_never_passes_to_another_town() {
    let world = |towns: Vec<NamedSettlement>| {
        let seat = |i: usize| Province { id: i as i32 + 1, faction: 1, name: String::new(), capital_settlement_index: i };
        let mut c = placed(towns, 10);
        c.province_list = (0..c.settlements.len()).map(seat).collect();
        c
    };
    // A regenerate with notes on the provinces `notes` and on the towns `named`, over a save.
    let next = |old: CivData, towns: Vec<NamedSettlement>, notes: &[i32], named: &[u64]| {
        let (old, mut c, notes) = (OldCiv::from(old), world(towns), notes.iter().copied().collect());
        attach(&old, &mut c, 5.0, None, &|_| true, &old.held_ids(&notes).chain(named.iter().copied()).collect(), false);
        hold_regions(&old, &mut c, &notes, &BTreeSet::new());
        c
    };
    let (ard, cor) = (|| town(1, "Ard", 10, 10), || town(3, "Cor", 70, 10));
    let bel = |x| town(2, "Bel", x, 10);
    let zed = || town(2, "Zed", 41, 10);
    let name = |c: &CivData, id| by_tid(c, id).map(|s| s.name.clone());
    let seat = |c: &CivData, id| c.province_list.iter().find(|p| p.id == id).map(|p| c.settlements[p.capital_settlement_index].name.clone());
    let waits = |c: &CivData| c.places.parked.iter().map(|q| q.tid).collect::<Vec<_>>();

    // The note on Bel's province; then Zed's world, where a note is written on Zed and on its province as well.
    let one = || next(world(generated()), vec![ard(), bel(41), cor()], &[2], &[]);
    assert_eq!((seat(&one(), 2).as_deref(), &one().places.earlier), (Some("Bel"), &vec![bel(40)]), "the same place; nothing names the others");
    let two = || next(one(), vec![ard(), zed(), cor()], &[2], &[]);
    let (z, zp) = (two().settlements[1].tid, two().province_list[1].id);
    assert!(z > 3 && zp > 3, "Zed has numbers that nobody had: {z}, {zp}");
    assert_eq!((name(&two(), 2), seat(&two(), 2), waits(&two())), (None, None, vec![2]), "Bel's note is off, and waits");
    let home = next(two(), generated(), &[2, zp], &[z]);
    assert_eq!((name(&home, 2).as_deref(), seat(&home, 2).as_deref()), (Some("Bel"), Some("Bel")), "Bel's note is on Bel");
    assert_eq!((name(&home, z), seat(&home, zp), waits(&home)), (None, None, vec![z]), "Zed's is on nobody");
    assert_eq!(home.places.earlier, vec![bel(41), bel(40)], "a note may have been written on Bel there; Zed has stood in one place");
    // A town that gives way to one the user put on its spot still knows every place it stood at.
    let mut put = two();
    put.settlements.push(NamedSettlement { tid: 90, ..town(90, "Mine", 40, 10) });
    let taken = next(put, generated(), &[2], &[]);
    assert_eq!((waits(&taken), &taken.places.earlier), (vec![2], &vec![bel(41), bel(40)]));
    let again = next(home, vec![ard(), zed(), cor()], &[2, zp], &[z]);
    assert_eq!((name(&again, z).as_deref(), seat(&again, zp).as_deref()), (Some("Zed"), Some("Zed")), "and Zed's is back when Zed is");

    // Every world it stood in counts, not only the first and the last; also when the map is turned in between.
    let far = next(one(), vec![ard(), bel(44), cor()], &[2], &[]);
    assert_eq!(far.places.earlier, vec![bel(41), bel(40)]);
    assert_eq!(OldCiv::from(far).with_columns(|x| x + 7).1.earlier, vec![bel(48), bel(47)]);
    let far = next(one(), vec![ard(), bel(46), cor()], &[2], &[]);
    assert_eq!((name(&far, 2), waits(&far)), (None, vec![2]), "5 cells from the last place and 6 from the first");
    // Its own place first, by cell and name, before a town on the cell alone or a nearer one of its name.
    let pick = next(one(), vec![ard(), bel(40), town(2, "Zed", 41, 10), town(4, "Bel", 42, 10), cor()], &[2], &[]);
    assert_eq!(by_tid(&pick, 2).map(|s| s.placement.x), Some(40));
    // One cell under two names binds it to that cell, and a third name adds nothing to remember.
    let mut c = world(generated());
    for other in ["Dun", "Eld", "Fen", "Gor"] {
        c = next(c, vec![ard(), town(2, other, 40, 10), cor()], &[2], &[]);
        assert_eq!(name(&c, 2).as_deref(), Some(other), "the same cell is the same place, whatever its name");
    }
    assert_eq!(c.places.earlier.iter().map(|p| p.name.as_str()).collect::<Vec<_>>(), ["Fen", "Eld"]);

    // An edit is bound to its place in the same way.
    let mut edited = next(world(generated()), vec![ard(), bel(41), cor()], &[], &[2]);
    edited.settlements[1].name = "Kingsport".into();
    let c = next(edited, vec![ard(), zed(), cor()], &[], &[]);
    assert_eq!((name(&c, 2), waits(&c), c.settlements[1].name.as_str()), (None, vec![2], "Zed"), "not on Zed");
    let c = next(c, generated(), &[], &[]);
    assert_eq!((name(&c, 2).as_deref(), waits(&c)), (Some("Kingsport"), vec![]));
    // An unnamed town follows the last place alone, as before, and gives way to a named one.
    let plain = next(next(world(generated()), vec![ard(), bel(41), cor()], &[], &[]), vec![ard(), zed(), cor()], &[], &[]);
    assert_eq!((name(&plain, 2).as_deref(), plain.places.earlier.len()), (Some("Zed"), 0));
    // One whose note was deleted is an unnamed one again.
    let freed = next(one(), vec![ard(), zed(), cor()], &[], &[]);
    assert_eq!((name(&freed, 2).as_deref(), freed.places.earlier.len()), (Some("Zed"), 0));
    let c = next(two(), vec![ard(), bel(41), cor()], &[2], &[]);
    assert_eq!((name(&c, 2).as_deref(), name(&c, z)), (Some("Bel"), None), "Zed had the cell, unnamed");
    let c = next(two(), vec![ard(), bel(41), cor()], &[2], &[z]);
    assert_eq!((name(&c, 2).as_deref(), waits(&c)), (Some("Bel"), vec![z]), "and with a note on Zed too: cell and name before the cell");
    let c = next(next(one(), vec![ard(), bel(45), cor()], &[2], &[]), vec![ard(), bel(43), cor()], &[2], &[]);
    assert_eq!((name(&c, 2).as_deref(), waits(&c)), (Some("Bel"), vec![]), "before the unnamed Bel that stood too far off");
}

/// Protects: a recompute of the open world (Generate roads, Auto-populate, a border redraw) numbers its regions afresh too.
/// It must not give an id that is away to another region, must give it to its own one, and must leave a landmass that is still
/// the same its number when a new island is counted before it. What it takes off the map waits in turn, so that the pass after
/// it gives that number to nobody else either.
#[test]
fn a_recompute_leaves_the_ids_that_are_away_alone() {
    let prov = |id, seat| Province { id, faction: 1, name: String::new(), capital_settlement_index: seat };
    let mut c = placed(generated(), 10);
    c.province_list = vec![prov(1, 0), prov(2, 1), prov(3, 2)];
    c.provinces = vec![1, 2, 3, 0];
    c.places.away = AwayRegions { provinces: vec![(1, 77), (3, 2)], continents: vec![(1, [900, 0, 0, 9, 9]), (2, [500, 20, 0, 29, 9])] };
    // Province 1's own seat (77) is not here; province 3's (Bel, 2) is.
    keep_province_ids(&[], &mut c);
    assert_eq!(c.province_list.iter().map(|p| p.id).collect::<Vec<_>>(), vec![4, 3, 5]);
    assert_eq!(c.provinces, vec![4, 3, 5, 0]);
    assert_eq!(c.places.away.provinces, vec![(1, 77)]);
    // Bel is no seat any more, and the next pass numbers from 1: 3 is nobody's, until Bel is one again.
    for (seat_at, ids) in [(vec![0, 2], vec![4, 5]), (vec![2, 0], vec![5, 4]), (vec![0, 1, 2], vec![4, 3, 5])] {
        let was = seats(&c);
        c.province_list = seat_at.iter().enumerate().map(|(i, &s)| prov(i as i32 + 1, s)).collect();
        c.provinces = vec![0; 4];
        keep_province_ids(&was, &mut c);
        assert_eq!(c.province_list.iter().map(|p| p.id).collect::<Vec<_>>(), ids);
        assert_eq!(c.places.away.provinces, if ids.len() == 2 { vec![(1, 77), (3, 2)] } else { vec![(1, 77)] });
    }

    // Landmass 2 is back, 1 is not. `was` had 90 cells at number 5, and one whose coast has moved a little since at number 6.
    c.continents = vec![mass(1, 70, 60), mass(2, 90, 40), mass(3, 500, 20)];
    keep_landmass_ids(&[mass(5, 90, 40), mass(6, 71, 60)], &mut c);
    assert_eq!(c.continents.iter().map(|m| (m.id, m.cells)).collect::<Vec<_>>(), vec![(6, 70), (5, 90), (2, 500)]);
    assert_eq!(c.places.away.continents, vec![(1, [900, 0, 0, 9, 9])]);
}

/// Protects: a note on a landmass stays on it when its shore was sculpted and the layer computed again, and never changes to
/// another one: when nobody can say which one it is, its number goes to none and waits. Red when the pass's own number is kept
/// (two landmasses that change places in size swapped their notes), when any landmass that is alike will do, and when the old
/// number is not reserved.
#[test]
fn a_landmass_with_a_new_shore_keeps_its_number_or_nobody_gets_it() {
    // `(id, cells, min x, max x)`, all from row 0 to row 9.
    let land = |rows: &[(i32, usize, usize, usize)]| rows.iter().map(|&(id, cells, x0, x1)| Continent { max_x: x1, ..mass(id, cells, x0) }).collect::<Vec<_>>();
    let pass = |was: &[(i32, usize, usize, usize)], now: &[(i32, usize, usize, usize)]| {
        let mut c = placed(generated(), 10);
        c.continents = land(now);
        keep_landmass_ids(&land(was), &mut c);
        let away: Vec<i32> = c.places.away.continents.iter().map(|a| a.0).collect();
        (c.continents.iter().map(|m| (m.id, m.min_x)).collect::<Vec<_>>(), away)
    };
    // The second one grew past the first, so the pass numbers them the other way round.
    let was = [(1, 400, 0, 39), (2, 390, 60, 99)];
    assert_eq!(pass(&was, &[(1, 410, 60, 99), (2, 400, 0, 39)]), (vec![(2, 60), (1, 0)], vec![]));
    assert_eq!(pass(&was, &[(1, 410, 58, 99), (2, 395, 0, 40)]), (vec![(2, 58), (1, 0)], vec![]), "both shores moved");
    // A quarter is the limit, in cells and in each bound (10 of 40 columns).
    assert_eq!(pass(&was, &[(1, 500, 0, 49)]), (vec![(1, 0)], vec![2]));
    assert_eq!(pass(&was, &[(1, 501, 0, 39)]), (vec![(3, 0)], vec![1, 2]));
    assert_eq!(pass(&was, &[(1, 400, 0, 50)]), (vec![(3, 0)], vec![1, 2]));
    // Joined by a land bridge, or two that could both be it: nobody's.
    assert_eq!(pass(&was, &[(1, 800, 0, 99)]), (vec![(3, 0)], vec![1, 2]));
    assert_eq!(pass(&[(1, 400, 0, 39)], &[(1, 390, 1, 39), (2, 380, 0, 38)]), (vec![(3, 1), (2, 0)], vec![1]));
    assert_eq!(pass(&[(1, 400, 0, 39), (2, 380, 2, 39)], &[(1, 390, 1, 39)]), (vec![(3, 1)], vec![1, 2]));
    // One that did not change is itself, whatever is like it.
    assert_eq!(pass(&[(1, 400, 0, 39), (2, 380, 2, 39)], &[(1, 380, 2, 39), (2, 400, 0, 39)]), (vec![(2, 2), (1, 0)], vec![]));
}

/// Protects: a waiting edit put on the map stands there by hand, survives a world without it, becomes the generated
/// place when that is back (never a second one), and every refusal changes nothing.
#[test]
fn a_waiting_edit_is_put_on_the_map_once() {
    let dims = (100, 100);
    let run_kept = |old: CivData, towns: Vec<NamedSettlement>| {
        let mut c = placed(towns, 10);
        run(old, &mut c);
        c
    };
    let mut old = placed(generated(), 10);
    old.settlements[2].name = "Kingsport".into();
    old.place_extras.set_history(3, "note");
    let mut c = run_kept(old, vec![town(1, "Ard", 10, 10)]);
    let before = (c.settlements.clone(), c.places.clone());
    for (tid, dims, dry, word) in [(3, dims, false, "water"), (3, (50, 50), true, "outside"), (7, dims, true, "waits")] {
        assert!(put_on_map(&mut c, tid, dims, &|_, _| dry).unwrap_err().contains(word));
    }
    c.settlements[0].placement.x = 70;
    assert!(put_on_map(&mut c, 3, dims, &|_, _| true).unwrap_err().contains("already"));
    c.settlements[0].placement.x = 10;
    assert_eq!((&c.settlements, &c.places), (&before.0, &before.1));

    assert_eq!(put_on_map(&mut c, 3, dims, &|x, y| (x, y) == (70, 10)), Ok(1));
    assert!(waiting_rows(&c.places).is_empty() && c.places.parked.is_empty());
    assert!(put_on_map(&mut c, 3, dims, &|_, _| true).is_err(), "only once");
    // Still nothing there: it stays, by hand.
    let c = run_kept(c, vec![town(1, "Ard", 10, 10)]);
    assert_eq!(by_tid(&c, 3).map(|s| s.name.as_str()), Some("Kingsport"));
    assert_eq!((c.places.placed.len(), c.places.parked.len()), (1, 0));
    // The place is back, one cell on.
    let mut c = run_kept(c, vec![town(1, "Ard", 10, 10), town(2, "Cor", 71, 10)]);
    assert_eq!(c.settlements.len(), 2);
    let s = by_tid(&c, 3).expect("under its id");
    assert_eq!((s.name.as_str(), s.placement.x), ("Kingsport", 71));
    assert_eq!(c.place_extras.get(3).history, "note");
    assert!(c.places.placed.is_empty());
    // Deleted after that, it is a deletion like any other.
    c.settlements.retain(|s| s.tid != 3);
    assert_eq!(run_kept(c, generated()).settlements.len(), 2);
}

/// Protects: the ends of a sea lane turn with the map: a river mouth's cell does, a settlement's id does not, and the lane
/// is still found among the turned ones; a landmass is found again by its rows and size, and its given name with it.
#[test]
fn a_network_and_the_landmasses_turn_with_the_map() {
    let lane = |a: (f64, f64), b: (f64, f64)| SeaRoute { pts: vec![a, b], brks: vec![], km: 1.0, name: String::new() };
    let towns = |off: usize| generated().into_iter().map(|mut s| { s.placement.x = (s.placement.x + 100 - off) % 100; s }).collect::<Vec<_>>();
    let lanes = |off: f64| [lane((3.5, 3.5), (70.0, 10.0)), lane((10.0, 10.0), (90.5, 8.5))].map(|mut l| { l.pts.iter_mut().for_each(|p| p.0 = (p.0 - off).rem_euclid(100.0)); l });
    let mut net = Network::of(&[], &lanes(0.0), &towns(0));
    net.gone_lanes = BTreeSet::from([net.lanes[0].0]);
    net.turn(|x| (x + 100 - 20) % 100);
    let now = Network::of(&[], &lanes(20.0), &towns(20));
    assert_eq!(net.lanes, now.lanes);
    assert_eq!(net.gone_lanes, BTreeSet::from([now.lanes[0].0]));

    let land = |name: &str, cells, y: usize, x: usize| Continent { id: 1, name: name.into(), cells, min_x: x, min_y: y, max_x: x + 9, max_y: y + 9, cx: 5.0, cy: 5.0, faction: 1 };
    let mut c = placed(generated(), 10);
    c.continents = vec![land("Great", 900, 0, 30), land("Small", 300, 40, 60), land("Gone", 200, 70, 0)];
    GivenNames::note(&mut c, &[]);
    turn_landmasses(&mut c, &[land("", 301, 40, 40), land("", 895, 0, 10), land("", 260, 70, 80)]);
    assert_eq!(c.continents.iter().map(|c| (c.name.as_str(), c.cells, c.min_x)).collect::<Vec<_>>(), vec![("Great", 895, 10), ("Small", 301, 40), ("Gone", 200, 0)]);
    assert_eq!(c.places.given.continents[1], ([301, 40, 40, 49, 49], "Small".to_string()));
}

/// Protects: one settlement a spot. When the place under a settlement the user put down is generated again, theirs stays, and
/// what they had edited there waits and says why.
#[test]
fn a_spot_the_user_built_on_is_not_shared() {
    let mut old = placed(generated(), 10);
    old.settlements[2].name = "Kingsport".into();
    let mut away = placed(vec![town(1, "Ard", 10, 10), town(2, "Bel", 40, 10)], 10);
    run(old, &mut away);
    let mut mine = town(50, "Mine", 70, 10);
    mine.placement.suit = 0.0;
    away.settlements.push(mine);
    away.next_tid = 51;
    let mut back = placed(generated(), 10);
    run(away, &mut back);
    assert_eq!(back.settlements.iter().map(|s| s.name.as_str()).collect::<Vec<_>>(), vec!["Ard", "Bel", "Mine"]);
    assert_eq!(waiting_rows(&back.places)[0].at, Some((70, 10)), "the list says where it stood");
    assert_eq!(waiting_rows(&back.places).iter().map(|f| (f.name.as_str(), f.reason.as_str())).collect::<Vec<_>>(), vec![("Kingsport", ParkReason::Taken.sentence())]);
    // Theirs gone, the edit is back.
    back.settlements.retain(|s| s.tid != 50);
    let mut free = placed(generated(), 10);
    run(back, &mut free);
    assert_eq!(by_tid(&free, 3).unwrap().name, "Kingsport");
}

/// Protects: between a deletion and the next recompute a province's seat is found by the town it was, not by its stored
/// number, which counts one place too far; a deleted seat is no seat, never its neighbour; and the region labels, which
/// take the whole list, stand only on real seats. MUTATION: `seat_now` answering the stored number.
#[test]
fn after_a_deletion_a_province_finds_its_own_seat_or_none() {
    let mut towns = generated();
    towns.push(town(4, "Dun", 90, 10));
    let mut c = placed(towns, 5);
    // Seats: Ard (0), Cor (2) and Dun (3). Bel (1) is no seat.
    c.province_list = [(1, 0), (2, 2), (3, 3)].map(|(id, i)| Province { id, faction: 1, name: format!("P{id}"), capital_settlement_index: i }).to_vec();
    let delete = |c: &mut CivData, i: usize| {
        c.places.before_delete(&c.settlements);
        crate::faction_roster::delete_settlement(&mut c.settlements, i).expect("a town");
    };
    let names = |c: &CivData| c.province_list.iter().map(|p| seat_now(&c.settlements, &c.places.seat_order, p).map(|i| c.settlements[i].name.clone())).collect::<Vec<_>>();
    let shown = |c: &CivData| seated_provinces(c).iter().map(|p| (p.id, c.settlements[p.capital_settlement_index].name.clone())).collect::<Vec<_>>();
    let some = |n: &str| Some(n.to_string());
    assert_eq!(names(&c), [some("Ard"), some("Cor"), some("Dun")]);
    delete(&mut c, 1);
    assert_eq!(names(&c), [some("Ard"), some("Cor"), some("Dun")], "a town that was no seat");
    delete(&mut c, 0);
    assert_eq!(names(&c), [None, some("Cor"), some("Dun")], "a seat");
    assert_eq!(shown(&c), [(2, "Cor".to_string()), (3, "Dun".to_string())]);
    // A number past the list it counts in is no seat either.
    c.province_list[0].capital_settlement_index = 9;
    assert_eq!(names(&c)[0], None);
    c.places.seat_order.clear();
    assert_eq!(names(&c)[0], None, "nor in a list that was never deleted from");
}

/// Protects: the single values a regenerate carries by hand, by both ways to take them. MUTATION: any of them left at its start
/// value in `OldCiv::copy_of` or in `From<CivData>`.
#[test]
fn the_outgoing_layer_keeps_its_single_values() {
    let mut c = placed(generated(), 77);
    (c.year, c.territory_year, c.names_tracked) = (300, Some(200), true);
    for old in [OldCiv::copy_of(&c), OldCiv::from(c)] {
        assert_eq!((old.next_tid, old.year, old.territory_year, old.names_tracked), (77, 300, Some(200), true));
    }
}

/// Protects: "Recompute civilisation" and Auto-populate, the two passes that build the open world's whole layer again, both
/// go through that rule, and the record of what is away survives them for the next regenerate.
#[test]
fn recompute_and_auto_populate_keep_what_is_away() {
    use crate::pipeline::CivRebuild::{Downstream, Replace};
    let away = AwayRegions { provinces: vec![(1, 77)], continents: vec![(1, [900, 0, 0, 9, 9])] };
    // Ard's province is 4 and the landmass 3; both passes number from 1. Auto-populate's Ard is another town, so its province
    // gets a number nobody had, and the old one waits. A town before Ard was deleted since, so the old layer's seats still
    // count in the longer list.
    for (mode, province, waits) in [(Downstream, 4, vec![(1, 77)]), (Replace, 5, vec![(1, 77), (4, 1)])] {
        let layer = |id, land, seat| {
            let mut c = placed(generated(), 10);
            c.province_list = vec![Province { id, faction: 1, name: String::new(), capital_settlement_index: seat }];
            (c.provinces, c.continents) = (vec![id; 100], vec![mass(land, 90, 40)]);
            c
        };
        let mut old = layer(4, 3, 1);
        old.places.seat_order = vec![8, 1, 2, 3];
        old.places.away = away.clone();
        old.places.earlier = vec![town(77, "Bel", 40, 10)];
        old.places.awaited = vec![(3, true, 77)];
        let (now, _) = crate::pipeline::civ_merge(mode, layer(1, 1, 0), old);
        assert_eq!((now.province_list[0].id, now.provinces[0], now.continents[0].id), (province, province, 3));
        assert_eq!(now.places.away, AwayRegions { provinces: waits, ..away.clone() });
        assert_eq!((now.places.earlier, now.places.awaited), (vec![town(77, "Bel", 40, 10)], vec![(3, true, 77)]));
    }
}
