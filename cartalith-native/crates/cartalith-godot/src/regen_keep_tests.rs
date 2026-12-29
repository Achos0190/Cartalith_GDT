//! Tests of [`super`]'s rules, and of the two passes of this crate that `cartalith_civ::regen_keep`'s rules are called from
//! (`civ_merge`, `civ_clear_places_state`), on small hand-built worlds: no Godot runtime and no generate. The rules' own tests are
//! in that crate. The whole path through `WorldGen`, item by item on a generated world, is `tests/regen_keep_gate.rs` over
//! `_regenkeep_probe.gd`'s archives.

use super::*;
use cartalith_civ::regen_keep::fixtures::{generated, mass, placed, run, town};
use cartalith_civ::Province;
use cartalith_terrain::sculpt::{Feature, Point};

/// Protects: §4.5's rule for "the same world": every one of the five identity parts refuses on its own, an imported or
/// a cut-out world refuses at its own seed, and an origin an old archive never recorded does not.
#[test]
fn only_the_same_seed_grid_width_and_type_keep_the_data() {
    let w = WorldId { seed: 7, gw: 256, gh: 164, map_width_km: 800.0, world: false };
    assert_eq!(keep_refusal(Some(w), Some("gen"), w), None);
    assert_eq!(keep_refusal(Some(w), None, w), None);
    for other in [WorldId { seed: 8, ..w }, WorldId { gw: 255, ..w }, WorldId { gh: 163, ..w }, WorldId { map_width_km: 801.0, ..w }, WorldId { world: true, ..w }] {
        assert!(keep_refusal(Some(w), Some("gen"), other).is_some(), "{other:?} is another world");
    }
    assert!(keep_refusal(None, None, w).is_some(), "no world to keep anything of");
    assert!(keep_refusal(Some(w), Some("import"), w).is_some());
    assert!(keep_refusal(Some(w), Some("region"), w).is_some());
}

/// Protects: the parser that finds which entity a stored snapshot key names, on both key forms and on near misses.
#[test]
fn an_entity_key_gives_its_number_only_for_its_own_kind() {
    assert_eq!(key_id("settlement:42", "settlement"), Some(42));
    assert_eq!(key_id("settlement:42|local", "settlement"), Some(42));
    assert_eq!(key_id("province:42|local", "settlement"), None);
    assert_eq!(key_id("settlement:x", "settlement"), None);
}

/// One stamp of `f` along a dense stroke at row `y` of a 64 x 64 field.
fn stamp(f: Feature, y: f64) -> SculptStamp {
    let mut s = SculptStamp::new(f, 1234, (0..=22).map(|k| Point::new(10.0 + f64::from(k) * 2.0, y)).collect(), 0.5);
    s.globals.brush_size = 12.0;
    s
}

/// Protects: the log follows the undo stack (an undone commit is not baked again, a redone one is, a new commit ends the
/// redo), reports what cannot be applied, and forgets that report once the ground is new.
#[test]
fn the_height_log_follows_undo_and_reports_what_it_cannot_apply() {
    let mut log = HeightLog::default();
    log.commit(HeightOp::Sculpt(vec![stamp(Feature::Mountains, 20.0)]));
    log.commit(HeightOp::Other("Carve fjords".into()));
    log.undo("Carve fjords");
    assert!(log.lost().is_empty(), "undone, so there is nothing to miss");
    log.undo(SCULPT_LABEL);
    assert_eq!(log.sculpts().count(), 0);
    log.redo(SCULPT_LABEL);
    assert_eq!(log.sculpts().count(), 1);
    log.commit(HeightOp::Other("Erode (droplet)".into()));
    log.commit(HeightOp::Other("Erode (droplet)".into()));
    log.redo("Carve fjords");
    assert_eq!(log.ops.len(), 3, "a new edit ended the redo");
    log.undo("Sculpt commit");
    assert_eq!(log.ops.len(), 3, "an undo of an edit the log does not hold on top changes nothing");
    log.unlogged = true;
    let lost = log.lost();
    assert_eq!(lost.iter().map(|f| (f.name.as_str(), f.stored)).collect::<Vec<_>>(), vec![("Erode (droplet)", false), (SCULPT_LABEL, false)]);
    assert!(lost[0].reason.contains("2 times"));
    let after = log.after_regenerate();
    assert_eq!((after.sculpts().count(), after.lost().len()), (1, 0));
}

/// Protects: baking the log again gives, bit for bit, the ground, the river locks and the lake mask the user's own
/// commits gave, and doing it again on a fresh ground gives the same (the second regenerate equals the first). The river
/// is committed before the mountains that cross it, so a replay that merged the two commits fails here.
#[test]
fn replaying_the_log_reproduces_the_commits_exactly() {
    let ground: Vec<f32> = (0..64 * 64).map(|i| ((((i * 37) % 101) as f64) / 200.0 + 0.2) as f32).collect();
    let commits = [vec![stamp(Feature::River, 32.0)], vec![stamp(Feature::Mountains, 32.0), stamp(Feature::Lake, 50.0)]];
    let mut by_hand = SculptEditor::new(64, 64, None, None, 1);
    let mut want = ground.clone();
    let mut log = HeightLog::default();
    for c in &commits {
        for s in c {
            by_hand.draft.push(s.clone());
        }
        by_hand.commit(&mut want, 0.5, "sculpt");
        log.commit(HeightOp::Sculpt(c.clone()));
    }
    assert!(by_hand.water.river_any && by_hand.water.lake_mask.is_some(), "premise: both hooks ran");
    assert_ne!(ground_hash(&want), ground_hash(&ground));
    for _ in 0..2 {
        let mut ed = SculptEditor::new(64, 64, None, None, 1);
        ed.draft.push(stamp(Feature::Mountains, 10.0));
        let mut got = ground.clone();
        assert_eq!(replay_sculpt(&mut ed, &mut got, &log.ops, 0.5), 3);
        assert_eq!(ground_hash(&got), ground_hash(&want));
        assert_eq!(ed.water, by_hand.water);
        assert!(ed.committed);
        assert_eq!(ed.draft.len(), 1, "the draft in progress is not the log's");
    }
}

/// Protects: which edits belong before the last turn, the total of two turns, and that the turns stay in the log of a
/// regenerated world while what is not made again leaves it.
#[test]
fn the_log_knows_what_belongs_before_a_turn() {
    let mut log = HeightLog::default();
    assert!(!log.turned() && log.after_last_turn().is_empty());
    log.commit(HeightOp::Other("Carve fjords".into()));
    log.commit(HeightOp::Turn { offset: 100 });
    log.commit(HeightOp::Turn { offset: 30 });
    log.commit(HeightOp::Sculpt(vec![stamp(Feature::Hills, 50.0)]));
    assert_eq!((log.until_last_turn().len(), log.after_last_turn().len(), log.total_offset()), (3, 1, 130));
    assert_eq!(log.lost().iter().map(|f| (f.name.as_str(), f.count)).collect::<Vec<_>>(), vec![("Carve fjords", 1)]);
    let after = log.after_regenerate();
    assert_eq!((after.ops.len(), after.total_offset(), after.lost().len()), (3, 130, 0));
}

/// Protects: "Recompute civilisation" and Auto-populate, the two passes that build the open world's whole layer again, both
/// go through that rule, and the record of what is away survives them for the next regenerate.
#[test]
fn recompute_and_auto_populate_keep_what_is_away() {
    use crate::CivRebuild::{Downstream, Replace};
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
        let (now, _) = crate::civ_merge(mode, layer(1, 1, 0), old);
        assert_eq!((now.province_list[0].id, now.provinces[0], now.continents[0].id), (province, province, 3));
        assert_eq!(now.places.away, AwayRegions { provinces: waits, ..away.clone() });
        assert_eq!((now.places.earlier, now.places.awaited), (vec![town(77, "Bel", 40, 10)], vec![(3, true, 77)]));
    }
}

/// Protects: a world whose settlements the user cleared stays without, twice over, with only what the user put down since
/// and no id used up; an empty list alone is no such wish.
#[test]
fn a_cleared_world_stays_empty() {
    let mut c = placed(generated(), 10);
    crate::civ_clear_places_state(&mut c, None);
    assert_eq!(removals(&c), 1);
    let mut mine = town(10, "Mine", 40, 10);
    mine.placement.suit = 0.0;
    c.settlements.push(mine.clone());
    c.next_tid = 11;
    for _ in 0..2 {
        let mut now = placed(generated(), 10);
        let (_, derive) = run(c, &mut now);
        assert!(derive);
        assert_eq!(now.settlements, vec![mine.clone()]);
        assert_eq!((now.places.places_cleared, now.next_tid), (true, 11));
        c = now;
    }
    // Barren, not cleared.
    let mut now = placed(generated(), 10);
    run(placed(Vec::new(), 1), &mut now);
    assert_eq!(now.settlements.len(), 3);
}

/// Protects: a save from before the app recorded the network says before the run that removals come back; no other does.
#[test]
fn an_older_save_says_that_removals_come_back() {
    let mut p = placed(generated(), 10).places;
    let kinds = |p: &PlaceRecord| lost_rows(&HeightLog::default(), Some(p)).iter().map(|f| f.kind).collect::<Vec<_>>();
    assert_eq!(kinds(&p), vec!["removals"]);
    p.network = Some(Network::default());
    assert!(kinds(&p).is_empty());
    assert!(lost_rows(&HeightLog::default(), None).is_empty(), "no settlement layer, nothing to say");
}
