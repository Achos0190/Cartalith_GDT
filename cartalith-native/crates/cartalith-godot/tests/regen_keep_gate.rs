//! **FX-08a's gate: a same-seed regenerate keeps every item of the user's own data, by value** (`REFACTOR_PLAN.md`
//! §4.5; owner Ruling LC items 3, 10 and 12).
//!
//! `godot-project/_regenkeep_probe.gd` makes the archives through the app's own `#[func]`s (its header lists them);
//! this test reads them, because only Rust here can read a Zstd raster. `#[ignore]`d for that reason: it needs the
//! probe's output in `REGEN_KEEP_OUT`. The rules on their own are tested in every run by `src/regen_keep_tests.rs` and by `cartalith-civ`'s `src/regen_keep/tests.rs`.
//!
//! What it holds:
//! 1. **Nothing changed, nothing moves.** Every member of the archive saved after a regenerate equals the one saved
//!    before it, byte for byte after decompression: the user's data and the generated world alike. The exceptions are
//!    listed in [`FRESH`] with their reasons. The same for a second regenerate, and for save, reopen, regenerate, save.
//! 2. **Each item is really there** ([`every_kind_is_in_the_edited_world`]): equality of two archives that both lack an
//!    item proves nothing.
//! 3. **A dial moved and put back loses nothing**, and while it is away the edits that lost their place are stored, not
//!    dropped, and no reference names another place.
//! 4. **A save from before the placement record** keeps its data too.
//!
//! Commands: `docs/evidence/refactor-r1.5-fx08a-2026-12-22/README.md`.

use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Read;

/// An archive's members, decompressed, by name.
type Members = BTreeMap<String, Vec<u8>>;

/// Members that may differ although nothing was changed, and why. Everything else must be equal.
///
/// `entities/landmarks.json`: landmarks are generated output and wait for their own pass (`REFACTOR_PLAN.md` §7, NQ-2),
/// so the run is gone; [`landmark_names_and_settings`] compares the user's half of the document.
const FRESH: &[&str] = &["entities/landmarks.json"];

/// The probe's output directory.
fn out_dir() -> std::path::PathBuf {
    std::env::var_os("REGEN_KEEP_OUT").expect("REGEN_KEEP_OUT names _regenkeep_probe.gd's --out directory").into()
}

/// Every member of `<out>/<name>.ctl`.
fn read(name: &str) -> Members {
    let p = out_dir().join(format!("{name}.ctl"));
    let f = std::fs::File::open(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
    let mut z = zip::ZipArchive::new(f).expect("a zip archive");
    (0..z.len())
        .map(|i| {
            let mut m = z.by_index(i).expect("a member");
            let mut b = Vec::new();
            m.read_to_end(&mut b).expect("decompressed bytes");
            (m.name().expect("a readable member name").to_string(), b)
        })
        .collect()
}

/// A JSON member, `Null` when the archive does not have it.
fn json(m: &Members, name: &str) -> Value {
    m.get(name).map_or(Value::Null, |b| serde_json::from_slice(b).unwrap_or_else(|e| panic!("{name}: {e}")))
}

/// The names of the members whose bytes differ between `a` and `b`, or that only one has, without [`FRESH`].
fn differing(a: &Members, b: &Members) -> Vec<String> {
    let names: BTreeSet<&String> = a.keys().chain(b.keys()).collect();
    names.into_iter().filter(|n| !FRESH.contains(&n.as_str()) && a.get(*n) != b.get(*n)).cloned().collect()
}

/// The user's half of the landmark document: the caps and switches, the names and the chosen kinds.
fn landmark_names_and_settings(m: &Members) -> [Value; 3] {
    let d = json(m, "entities/landmarks.json");
    ["settings", "user_names", "kind_overrides"].map(|k| d[k].clone())
}

/// The settlement with id `tid` in `entities/settlements.json`'s list `key`.
fn place(m: &Members, tid: u64) -> Option<Value> {
    json(m, "entities/settlements.json")["settlements"].as_array()?.iter().find(|s| s["id"] == tid).cloned()
}

/// Every settlement of `before` with an edit is in `after` under its own id with every edited value, or waits under it and is in the
/// report `flagged`; and no id names a place that stands elsewhere (beyond the stop radius `regen_keep::match_places`
/// allows). Returns how many wait.
fn nothing_is_lost(before: &Members, after: &Members, flagged: &[(String, String)]) -> usize {
    let doc = json(after, "entities/settlements.json");
    let none = Vec::new();
    let parked = doc["parked"].as_array().unwrap_or(&none);
    let radius = (256.0f64 / 90.0).max(3.0);
    let was = json(before, "entities/settlements.json");
    for s in was["settlements"].as_array().unwrap() {
        let id = s["id"].as_u64().unwrap();
        let waiting = parked.iter().any(|p| p["id"] == id);
        let made = was["generated"]["places"].as_array().unwrap().iter().find(|g| g["id"] == id);
        let fields: Vec<&str> = ["name", "population", "faction", "kind", "capital"].into_iter().filter(|k| made.is_none_or(|g| g[k] != s[k])).collect();
        let typed: Vec<&str> = ["history", "traits", "walls", "name_given"].into_iter().filter(|k| !s["extras"][k].is_null()).collect();
        let edited = !fields.is_empty() || typed.iter().any(|k| s["extras"][k].as_str() != Some("") && s["extras"][k].as_array().is_none_or(|a| !a.is_empty()));
        match place(after, id) {
            Some(now) => {
                let d = |k: &str| now[k].as_f64().unwrap() - s[k].as_f64().unwrap();
                assert!(d("x").hypot(d("y")) < radius, "id {id} names another place now: {s} -> {now}");
                assert!(!waiting);
                for k in fields {
                    assert_eq!(now[k], s[k], "id {id} kept its edited {k}");
                }
                for k in typed {
                    assert_eq!(now["extras"][k], s["extras"][k], "id {id} kept its {k}");
                }
            }
            None => assert!(waiting || !edited, "the edit of {s} is neither on the map nor waiting"),
        }
    }
    for p in parked.iter().filter(|p| !p["place"].is_null()) {
        assert!(flagged.contains(&("place".into(), p["id"].to_string())), "{p} is not reported");
    }
    parked.len()
}

/// Protects point 3 for Auto-populate: placing the settlements again keeps every edit, and what is filed by id.
#[test]
#[ignore = "needs _regenkeep_probe.gd's archives in REGEN_KEEP_OUT"]
fn auto_populate_keeps_the_edits_too() {
    let (before, after) = (read("back"), read("populated"));
    nothing_is_lost(&before, &after, &rows("populated"));
    for n in ["entities/conflicts.json", "vault.json", "entities/town_layouts.json", "history/timeline.json", "entities/factions.json", "entities/religions.json"] {
        assert!(before.contains_key(n) && before[n] == after[n], "{n}");
    }
    let paint = |m: &Members| json(m, "entities/settlements.json")["claim_paint"].clone();
    assert_eq!(paint(&before), paint(&after));
}

/// The report rows the probe wrote for run `name`, as `(kind, id)`.
fn rows(name: &str) -> Vec<(String, String)> {
    let v: Value = serde_json::from_slice(&std::fs::read(out_dir().join("rows.json")).expect("rows.json")).expect("json");
    let text = |v: &Value| v.as_str().unwrap_or_default().to_string();
    v[name].as_array().expect("a run's rows").iter().map(|r| (text(&r["kind"]), text(&r["id"]))).collect()
}

/// Protects point 2: every kind of user data §4.5 and NQ-2 list, and each this step's inventory added, is in the edited
/// world, with the value the probe gave it. One line an item, so a probe that stops making one fails here by name.
#[test]
#[ignore = "needs _regenkeep_probe.gd's archives in REGEN_KEEP_OUT"]
fn every_kind_is_in_the_edited_world() {
    let m = read("before");
    let len = |v: &Value| v.as_array().map_or(0, Vec::len);
    let labels = json(&m, "annotations/labels.json");
    assert_eq!(labels["labels"][0]["name"], "Fixture Reach");
    assert_eq!(labels["auto_overrides"][0]["label"]["name"], "My Words");
    assert_eq!(len(&json(&m, "annotations/icons.json")["icons"]), 1);
    let pois = json(&m, "annotations/pois.json");
    assert_eq!((len(&pois["pois"]), len(&pois["custom_pins"])), (2, 1), "{pois}");
    assert_eq!(len(&json(&m, "entities/town_layouts.json")["towns"]), 1);
    assert!(m.contains_key("appearance_paint.json"), "colour paint");
    assert!(m["rasters/forced_lakes.u8"].iter().any(|&b| b != 0), "forced lakes");
    let paint = json(&m, "drafts/paint.json");
    assert!(len(&paint["biome"]) > 0, "painted biome: {paint}");
    let sculpt = json(&m, "drafts/sculpt.json");
    assert_eq!((len(&sculpt["baked"]), len(&sculpt["stamps"]), &sculpt["committed"]), (3, 1, &Value::Bool(true)), "three commits (the undone one is not a fourth) and a draft");
    let ways = json(&m, "entities/ways.json");
    assert_eq!((len(&ways["manual"]), len(&ways["routes"])), (1, 1));
    assert!(m.contains_key("annotations/regions.json") || m.keys().any(|k| k.contains("region")), "the marquee");
    assert_eq!(json(&m, "entities/journeys.json")["journeys"][0]["name"], "The long way");
    let conflicts = json(&m, "entities/conflicts.json");
    assert_eq!(conflicts["conflicts"][0]["name"], "Siege of Kingsport");
    let vault = json(&m, "vault.json");
    assert_eq!((len(&vault["links"]), vault["snapshots"].as_object().map_or(0, |o| o.len()), len(&vault["timelines"])), (4, 1, 1), "{vault}");
    assert_eq!((&vault["tl_start"], &vault["tl_end"]), (&Value::from(90), &Value::from(200)));
    assert!(m.keys().any(|k| k.contains("events")), "imported timeline events");
    let time = json(&m, "history/timeline.json");
    assert_eq!((len(&time["years"]), &time["year"]), (2, &Value::from(250)));
    let factions = json(&m, "entities/factions.json");
    assert_eq!(factions["factions"][1]["name"], "The Concord");
    assert_eq!(factions["factions"][3]["user_color"], serde_json::json!([12, 200, 90]));
    assert!(factions["factions"][1]["tariffs"].as_object().is_some_and(|t| !t.is_empty()));
    assert_eq!(json(&m, "entities/religions.json")["religions"][0]["name"], "Way of the Reed");
    let s = json(&m, "entities/settlements.json");
    let live = s["settlements"].as_array().unwrap();
    let named = |n: &str| live.iter().find(|s| s["name"] == n).unwrap_or_else(|| panic!("no {n}"));
    assert_eq!(named("Kingsport")["extras"]["history"], "Founded by exiles");
    assert_eq!(named("Handmade")["suitability"], 0.0);
    let made: BTreeSet<u64> = s["generated"]["places"].as_array().unwrap().iter().filter_map(|p| p["id"].as_u64()).collect();
    let ids: BTreeSet<u64> = live.iter().filter_map(|p| p["id"].as_u64()).collect();
    assert_eq!(made.difference(&ids).count(), 1, "the deleted place");
    assert_eq!(ids.difference(&made).count(), 1, "the hand-placed one");
    assert!(len(&s["claim_paint"]) >= 3, "a painted border");
    assert_eq!(live.iter().filter(|s| s["population"] == 7654 && s["kind"] == "city" && s["faction"] == 2).count(), 1);
    assert_eq!(live.iter().filter(|s| s["extras"]["founded"] == 312).count(), 1);
    assert!(json(&m, "entities/landmarks.json")["user_names"].as_object().is_some_and(|o| o.values().any(|v| v == "Old Smoky")));
    assert!(m.contains_key("entities/belief.json"), "a faith simulation");
    let world = &json(&m, "project.json")["world"];
    assert_eq!(world["name"], "Eldra", "the renamed world");
    assert_eq!(json(&m, "params.json")["cartalith"]["world_name_typed"], true, "and that the user typed it");
}

/// Protects point 1, the whole keep set at once: with no parameter changed, a regenerate gives back the archive it
/// started from. A dropped, shifted or re-bound item, a renumbered settlement, province or road, a sculpt stroke baked
/// in another order: each changes a member and is named here.
#[test]
#[ignore = "needs _regenkeep_probe.gd's archives in REGEN_KEEP_OUT"]
fn a_regenerate_with_nothing_changed_gives_back_every_member() {
    let before = read("before");
    assert!(before.len() > 40, "a whole archive, not a stub: {} members", before.len());
    for run in ["again", "twice", "reopened"] {
        let mut after = read(run);
        if run == "reopened" {
            // An entry this build does not know, put into the archive before it was opened, is carried through.
            assert_eq!(after.remove("future/thing.bin").as_deref(), Some(&b"written by a newer build"[..]));
        }
        assert_eq!(differing(&before, &after), Vec::<String>::new(), "{run}");
        assert_eq!(landmark_names_and_settings(&before), landmark_names_and_settings(&after), "{run}");
        assert_eq!(rows(run), Vec::new(), "{run}: everything fitted");
    }
}

/// Protects point 3. While the climate is another one, what the user made is stored whole and nothing is re-bound: every
/// edited place is on the map under its own id or parked under it, and each id still in use stands where that place
/// stood (or within the stop radius, which `regen_keep::match_places` allows). When the dial is back, so is everything.
#[test]
#[ignore = "needs _regenkeep_probe.gd's archives in REGEN_KEEP_OUT"]
fn a_dial_moved_and_put_back_loses_nothing() {
    let (before, away) = (read("before"), read("away"));
    let user_only = ["annotations/labels.json", "annotations/icons.json", "annotations/pois.json", "entities/town_layouts.json", "appearance_paint.json", "rasters/forced_lakes.u8", "drafts/paint.json", "drafts/sculpt.json", "entities/conflicts.json", "vault.json", "entities/factions.json", "entities/religions.json", "history/timeline.json"];
    for n in user_only {
        assert!(before.contains_key(n), "{n} is in the edited world");
        assert!(before[n] == away[n], "{n} changed while the dial was away");
    }
    assert_eq!(json(&before, "entities/ways.json")["manual"], json(&away, "entities/ways.json")["manual"]);
    assert_eq!(json(&before, "project.json")["world"]["name"], json(&away, "project.json")["world"]["name"]);
    assert_eq!(json(&away, "params.json")["cartalith"]["world_name_typed"], true);
    let waits = &json(&away, "entities/settlements.json")["away_provinces"];
    assert!(waits.as_array().is_some_and(|w| !w.is_empty()), "premise: a province with a note waits, in the save: {waits}");

    assert!(nothing_is_lost(&before, &away, &rows("away")) > 0, "premise: this climate moves places, so some edits wait");

    // In the open world, and from the save made while the dial was away.
    for run in ["back", "back_reopened"] {
        everything_is_back(&before, run);
    }
}

/// `run`, made after the dial was put back, equals `before` but for what the time away may leave.
fn everything_is_back(before: &Members, run: &str) {
    let back = read(run);
    // Ids drawn while away are never drawn again, so the counter is allowed to have moved on.
    let mut differ = differing(before, &back);
    // A faith simulation run over other places is not this world's, so it was dropped while away, and reported.
    assert!(rows("away").contains(&("belief".into(), String::new())));
    differ.retain(|n| !["entities/settlements.json", "entities/ways.json", "entities/belief.json"].contains(&n.as_str()));
    assert_eq!(differ, Vec::<String>::new(), "{run}");
    // A road that was not there while the dial was away is a new road when it returns, with a new id. Everything else
    // about it is the same.
    let roads_without_ids = |m: &Members| {
        let mut d = json(m, "entities/ways.json");
        d["roads"].as_array_mut().unwrap().iter_mut().for_each(|r| drop(r.as_object_mut().unwrap().remove("id")));
        d
    };
    assert_eq!(roads_without_ids(before), roads_without_ids(&back), "{run}");
    // Where each named town has stood is what the time away must leave: a note written there, on the same id, has to come
    // off when a later world gives that id's town another place. It names towns of the user's, and nothing else.
    let stood = json(&back, "entities/settlements.json")["earlier"].clone();
    let ids = |v: &Value| -> BTreeSet<u64> { v.as_array().into_iter().flatten().filter_map(|p| p["id"].as_u64()).collect() };
    let mine = ids(&json(before, "entities/settlements.json")["settlements"]);
    assert!(!ids(&stood).is_empty() && ids(&stood).is_subset(&mine), "{run}: {stood}");
    let without_counter = |m: &Members| {
        let mut d = json(m, "entities/settlements.json");
        d.as_object_mut().unwrap().remove("next_id");
        d.as_object_mut().unwrap().remove("earlier");
        // `[identity, id]`: the new ids just named.
        for r in d["network"]["roads"].as_array_mut().unwrap() {
            r.as_array_mut().unwrap().pop();
        }
        d
    };
    assert_eq!(without_counter(before), without_counter(&back), "{run}");
    assert_eq!(rows(run), Vec::new(), "{run}");
}

/// Without a record of the placement nothing proves which names are the user's, so every settlement of `before` must be
/// in `after` with its id and name, on the map or waiting.
fn every_named_place_is_somewhere(before: &Members, after: &Members) {
    let doc = json(after, "entities/settlements.json");
    let named = |v: &Value| (v["id"].as_u64(), v["name"].as_str().map(str::to_string));
    let mut there: BTreeSet<_> = doc["settlements"].as_array().unwrap().iter().map(named).collect();
    there.extend(doc["parked"].as_array().into_iter().flatten().map(|p| named(&p["place"])));
    let was = json(before, "entities/settlements.json");
    let was = was["settlements"].as_array().unwrap();
    assert!(!was.is_empty());
    for s in was {
        assert!(there.contains(&named(s)), "{s} is gone");
    }
}

/// Protects point 4 for the two fixtures that open without their hydrology: the 2026-09-24 project and the flat legacy
/// export. Regenerating is what gives them the full world back, and today it is also what discards their data.
#[test]
#[ignore = "needs _regenkeep_probe.gd's archives in REGEN_KEEP_OUT"]
fn a_save_without_its_hydrology_keeps_its_data() {
    for leg in ["presub", "legacy"] {
        let (before, after) = (read(&format!("{leg}_before")), read(&format!("{leg}_again")));
        every_named_place_is_somewhere(&before, &after);
        for n in ["annotations/labels.json", "annotations/icons.json", "entities/factions.json", "vault.json", "entities/conflicts.json"] {
            assert!(before.get(n) == after.get(n), "{leg}: {n}");
        }
        assert!(leg == "presub" || before.contains_key("annotations/labels.json"), "the legacy export brings labels; the older project has none");
        let tracked = |m: &Members| json(m, "entities/name_styles.json")["names_tracked"] == true;
        assert!(!tracked(&before) && !tracked(&after), "{leg}: names it never recorded as typed must not start to read as generated");
        assert!(after.keys().any(|k| k.contains("flow_discharge")), "{leg}: the full world is back");
    }
}

/// Protects point 4: the committed populated fixture was saved before the placement record and before the sculpt log. Its
/// data comes across unchanged, and what cannot is reported, nothing else: the strokes nobody recorded, and each place of
/// it that finds no room.
///
/// Two legs. `plain`: the R1.5 fixes switched off, so the ground is the one it was saved on; every place fits and the report
/// is exactly the three rows. `old`: as a user gets it. The fixes are on in saved worlds too (owner, Ruling LC item 1), so
/// the ground moves, the settlements are placed elsewhere on it, and [`WAITING_IN_THE_OLD_SAVE`] wait, no other.
#[test]
#[ignore = "needs _regenkeep_probe.gd's archives in REGEN_KEEP_OUT"]
fn a_save_from_before_the_record_keeps_its_data() {
    for leg in ["plain", "old"] {
        let (before, after) = (read(&format!("{leg}_before")), read(&format!("{leg}_again")));
        for n in ["annotations/labels.json", "annotations/icons.json", "annotations/pois.json", "entities/town_layouts.json", "appearance_paint.json", "rasters/forced_lakes.u8", "vault.json", "entities/factions.json"] {
            assert!(before.contains_key(n), "{leg}: {n} is in the fixture");
            assert!(before[n] == after[n], "{leg}: {n}");
        }
        every_named_place_is_somewhere(&before, &after);
        assert_eq!((&json(&before, "history/timeline.json")["year"], &json(&after, "history/timeline.json")["year"]), (&Value::from(40), &Value::from(40)), "{leg}");

        // Every place is on the map or waits (`every_named_place_is_somewhere`, by id and name); which ones wait is pinned;
        // and the report is one row for each of them and the three others, in this order, nothing else.
        let want: &[(u64, &str)] = if leg == "old" { &WAITING_IN_THE_OLD_SAVE } else { &[] };
        let settlements = json(&after, "entities/settlements.json");
        let parked: Vec<&Value> = settlements["parked"].as_array().into_iter().flatten().collect();
        assert_eq!(parked.iter().map(|p| (p["id"].as_u64().unwrap(), p["place"]["name"].as_str().unwrap())).collect::<Vec<_>>(), want, "{leg}: the places that wait");
        let places = want.iter().map(|w| ("place".to_string(), w.0.to_string()));
        let rest = ["terrain", "removals", "borders"].map(|k| (k.to_string(), String::new()));
        assert_eq!(rows(&format!("{leg}_again")), places.chain(rest).collect::<Vec<_>>(), "{leg}: the report");

        // Each of them waits with cause: the new world has nothing on its cell.
        let cell = |v: &Value| (v["x"].as_u64().unwrap(), v["y"].as_u64().unwrap());
        let taken: Vec<_> = settlements["settlements"].as_array().unwrap().iter().map(cell).collect();
        assert!(parked.iter().all(|p| !taken.contains(&cell(&p["place"]))), "{leg}: a place waits though a settlement stands on its cell");
    }
}

/// The settlements of the 2026-12-21 fixture that the world it regenerates to today has no place for, by id: seven of its
/// nine. The two others stand where they were (Arcjunjunlucforum) or one cell away under the same name (Ushirsrest). None
/// waited when the fixture was made, four after the new order of the causal stages (C-2, C-5 and C-6a, `805a023f6`), these seven
/// since the sediments, the lifted beds and towns that read the world's own rock (`975861b36`). **A change that moves the ground may change this list; then say here which change did,
/// after looking at the new world. A change that moves no ground must not**: that is a place the regenerate lost its hold of.
const WAITING_IN_THE_OLD_SAVE: [(u64, &str); 7] = [
    (3, "Florbrynflorulavale"),
    (4, "Grimkarcairn"),
    (5, "Taela'elorashade"),
    (6, "Dagrdagrkrunstokward"),
    (7, "Vannyornnordskerry"),
    (8, "Octcoriana"),
    (9, "Saeilyylrest"),
];
