//! Ruling GW (`LARGE_ITEM_RULINGS.md`, owner 2026-11-22; `SAVEFILE_COMPAT.md` §16.5): a save carries the art its world uses.
//!
//! The device library (`user://asset_library/`, Ruling FR) holds the pictures; a world's `library/assets.json` holds only the
//! records. So a world opened on another device drew from a library that lacked its images. Now the writer embeds, under
//! `library/art/<key>.png`, **only the pictures of slots the world actually uses** -- a slot a hand-placed or generated icon
//! names (`annotations/icons.json`), or a custom pin a point of interest uses (`annotations/pois.json`) -- and tags each
//! embedded item in `library/assets.json` with `"h": "<key>"`, the same per-item field the device store's `index.json` uses.
//! `key` is the store's own [`content_key`] (`<16 hex content hash>-<w>x<h>`), so equal keys are equal pixels.
//!
//! # Opening
//!
//! [`restore_art`] runs after the record is merged ([`AssetDB::merge_library_file`](cartalith_assets::AssetDB)). It **only
//! adds**: an item is added to its slot when the slot has no item with that key. It never replaces, edits or removes a device
//! item, so there is nothing to ask about; because a key is a hash of the pixels, "an existing key with different bytes" cannot
//! arise except by a 64-bit collision or a tampered file, and a picture whose bytes do not hash to the key it is filed under is
//! refused and reported, never added. A pin slot the device already has (it holds a picture) is left as the device's own: the
//! world still draws its pin from the copy in `annotations/pois.json`. No `library/art/` means [`restore_art`] does nothing.
//! A picture it did not add is still the project's: `cartalith_assets::held_record` keeps it, with its record, for the next save.

use std::collections::{BTreeMap, HashMap, HashSet};

use cartalith_assets::held_record::{self, HeldRecord};
use cartalith_assets::pins::PINS_SET;
use cartalith_assets::{Family, decode_png, encode_png, parse_library_json};
use cartalith_civ::poi::Poi;

use crate::asset_bridge::AssetLibrarySession;
use crate::asset_bridge::store::content_key;

/// Where an embedded picture lives in the archive: `library/art/<key>.png`.
pub const ART_PREFIX: &str = "library/art/";

/// The library slots a world draws from: each slot a placed icon names (family, slot id, and for the open `custom` family the set
/// name), and each slot whose pin a point of interest uses. Never includes a slot nothing places.
pub fn used_slots(session: &AssetLibrarySession, icons: &[cartalith_assets::manual::ManualIcon], pois: &[Poi]) -> HashSet<String> {
    let mut used = HashSet::new();
    for icon in icons {
        let family = icon.family.pack_family();
        for slot in session.db.slots_in_family(family) {
            if slot.id == icon.slot && (family != Family::Custom || slot.set == icon.set) {
                used.insert(slot.uid.clone());
            }
        }
    }
    if pois.iter().any(|p| p.kind.starts_with("custom")) {
        for pin in session.pin_catalog() {
            if pois.iter().any(|p| p.kind == pin.kind) {
                used.insert(pin.uid);
            }
        }
    }
    used
}

/// What the writer embeds for `used`: the `img` number (the running counter `AssetDB::to_library_file` gives every item) of
/// each embedded item mapped to its key, and the PNGs by key. An item without a decoded picture is skipped, not invented.
pub fn art_of(session: &AssetLibrarySession, used: &HashSet<String>) -> (HashMap<usize, String>, BTreeMap<String, Vec<u8>>) {
    let mut key_of_img = HashMap::new();
    let mut art = BTreeMap::new();
    let mut n = 0usize;
    for uid in session.db.uids_in_order() {
        for i in 0..session.db.items(&uid).len() {
            if used.contains(&uid)
                && let Some(img) = session.image(&uid, i)
                && let Ok(png) = encode_png(img)
            {
                let key = content_key(img);
                key_of_img.insert(n, key.clone());
                art.insert(key, png);
            }
            n += 1;
        }
    }
    (key_of_img, art)
}

/// `record` (the serialised `LibraryFile`) with `"h": "<key>"` added to every item [`art_of`] embedded. The same text when none was.
pub fn tag_record(record: serde_json::Value, key_of_img: &HashMap<usize, String>) -> serde_json::Value {
    let mut v = record;
    for slot in v.get_mut("slots").and_then(serde_json::Value::as_array_mut).into_iter().flatten() {
        for it in slot.get_mut("items").and_then(serde_json::Value::as_array_mut).into_iter().flatten() {
            let Some(img) = it.get("img").and_then(serde_json::Value::as_u64) else { continue };
            if let (Some(k), Some(obj)) = (key_of_img.get(&(img as usize)), it.as_object_mut()) {
                obj.insert("h".to_string(), serde_json::Value::String(k.clone()));
            }
        }
    }
    v
}

/// What [`restore_art`] did, for the open's notes.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ArtReport {
    /// Pictures added to the device library.
    pub added: usize,
    /// Pictures the device already had (same slot, same key), or a pin slot the device already fills.
    pub present: usize,
    /// One sentence per embedded picture that was refused (unreadable, or its bytes do not hash to its key).
    pub refused: Vec<String>,
}

/// Adds the embedded pictures `art` (`library/art/<key>.png` entries, key -> PNG bytes) that the device library lacks, using
/// the `h`-tagged record `record_text` to say which slot each belongs to and under what name and transform. Call after the
/// record has been merged so its custom slots exist. See the module doc for the rules; nothing is ever replaced.
pub fn restore_art(session: &mut AssetLibrarySession, record_text: &str, art: &BTreeMap<String, Vec<u8>>) -> ArtReport {
    let mut report = ArtReport::default();
    if art.is_empty() {
        return report;
    }
    let Ok(file) = parse_library_json(record_text.as_bytes()) else { return report };
    let raw: serde_json::Value = serde_json::from_str(record_text).unwrap_or_default();
    let mut key_of_img: HashMap<usize, String> = HashMap::new();
    for slot in raw.get("slots").and_then(serde_json::Value::as_array).into_iter().flatten() {
        for it in slot.get("items").and_then(serde_json::Value::as_array).into_iter().flatten() {
            if let (Some(img), Some(h)) = (it.get("img").and_then(serde_json::Value::as_u64), it.get("h").and_then(serde_json::Value::as_str)) {
                key_of_img.insert(img as usize, h.to_string());
            }
        }
    }
    for rec in &file.slots {
        let Some(family) = Family::from_key(&rec.fam) else { continue };
        let Some(uid) = session.db.slots_in_family(family).into_iter().find(|s| s.id == rec.id && s.set == rec.set).map(|s| s.uid.clone()) else {
            continue;
        };
        let is_pin = family == Family::Custom && rec.set.as_deref() == Some(PINS_SET);
        for item in &rec.items {
            let Some(key) = key_of_img.get(&item.img) else { continue };
            let Some(bytes) = art.get(key) else { continue };
            let n = session.db.items(&uid).len();
            let have = (0..n).any(|i| session.image(&uid, i).is_some_and(|img| &content_key(img) == key));
            if have || (is_pin && n > 0) {
                report.present += 1;
                continue;
            }
            match decode_png(bytes) {
                Ok(img) if &content_key(&img) == key => match session.insert_decoded(&uid, item.name.clone(), img) {
                    Ok(_) => {
                        if let Some(it) = session.db.item_mut(&uid, n) {
                            it.transform = item.t.clone();
                        }
                        report.added += 1;
                    }
                    Err(e) => report.refused.push(format!("{ART_PREFIX}{key}.png: {e}")),
                },
                Ok(_) => report.refused.push(format!("{ART_PREFIX}{key}.png does not hold the picture its name says; not added")),
                Err(e) => report.refused.push(format!("{ART_PREFIX}{key}.png is not a readable PNG ({e}); not added")),
            }
        }
    }
    report
}

/// Keeps the opened project's `library/assets.json` (`text`, empty when it has none and for a new world) beside the library, with
/// those of its embedded pictures `art` that are not in it (`HeldRecord::new`), until the next world. Call it after the merge and
/// [`restore_art`].
pub fn hold(session: &mut AssetLibrarySession, text: &str, art: BTreeMap<String, Vec<u8>>) {
    session.held = Some(HeldRecord::new(text, art, &session.db, &|uid, i| session.image(uid, i).map(content_key)));
}

/// Another world takes the open project's place: its empty slots and collections leave the library with it (`AssetDB::own`), and
/// its record ends. A Generate that keeps the user's data has taken the record out before (`regen_bridge.rs`): the project stays
/// open then, and so do its slots.
pub fn let_go(session: &mut AssetLibrarySession) {
    if session.held.is_some() {
        session.db = session.db.own();
    }
    hold(session, "", BTreeMap::new());
}

/// The `library/assets.json` a save writes, or `""` for none (`held_record::document`); `used` are the slots the world places.
pub fn document(session: &mut AssetLibrarySession, used: &HashSet<String>) -> String {
    let (keys, _) = art_of(session, used);
    let file = session.db.to_library_file();
    let now = tag_record(serde_json::to_value(&file).unwrap_or_default(), &keys);
    let own = if keys.is_empty() { serde_json::to_string(&file).unwrap_or_default() } else { now.to_string() };
    held_record::document(session.held.as_ref(), &session.db, &now, own)
}

/// Tests of the world-art picture store (import, dedupe and normalisation). Test code only.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_assets::DecodedImage;

    /// A small opaque PNG whose pixels depend on `seed`, so two seeds are two different pictures.
    fn png(seed: u8) -> Vec<u8> {
        let rgba: Vec<u8> = (0..16 * 16).flat_map(|i| [seed.wrapping_mul(7).wrapping_add(i as u8), seed, 200, 255]).collect();
        encode_png(&DecodedImage { w: 16, h: 16, rgba }).unwrap()
    }

    /// Builds device A: one custom pin and one custom icon slot with two pictures, only one icon of which the world places.
    fn device_a() -> (AssetLibrarySession, HashSet<String>) {
        let mut a = AssetLibrarySession::new();
        let pin = a.pin_add("Beacon", "#ff0000", &png(1)).unwrap();
        let slot = a.add_custom_slot("Oak", Some("Trees"));
        a.import_item(&slot, "oak1".into(), &png(2)).unwrap();
        a.import_item(&slot, "oak2".into(), &png(3)).unwrap();
        let unused = a.add_custom_slot("Unused", Some("Trees"));
        a.import_item(&unused, "u".into(), &png(4)).unwrap();
        (a, HashSet::from([pin, slot]))
    }

    /// Protects: the round trip GW exists for: the used slots' pictures (and only those) are written, and an empty device B
    /// ends up with the same pictures under the same names, transforms and slots after the record is merged and the art restored.
    #[test]
    fn art_written_from_device_a_arrives_on_an_empty_device_b() {
        let (mut a, used) = device_a();
        let oak_a = used.iter().find(|u| u.ends_with("/oak")).unwrap().clone();
        a.db.item_mut(&oak_a, 1).unwrap().transform.scale = 1.75; // a transform the default would not give
        let (key_of_img, art) = art_of(&a, &used);
        assert_eq!(art.len(), 3, "pin + two oak pictures, not the unused slot's");
        let file = a.db.to_library_file();
        let record = tag_record(serde_json::to_value(&file).unwrap(), &key_of_img).to_string();

        let mut b = AssetLibrarySession::new();
        let parsed = parse_library_json(record.as_bytes()).unwrap();
        b.db.merge_library_file(&parsed);
        assert_eq!(b.db.total_items(), 0, "the merge alone adds no picture (Ruling FR)");
        let r = restore_art(&mut b, &record, &art);
        assert_eq!(r, ArtReport { added: 3, present: 0, refused: vec![] });
        assert_eq!(b.db.total_items(), 3, "the unused slot's picture was never embedded");
        let oak = b.db.slots_in_family(Family::Custom).into_iter().find(|s| s.id == "oak").unwrap().uid.clone();
        assert_eq!(b.db.items(&oak).iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["oak1", "oak2"]);
        for i in 0..2 {
            assert_eq!(content_key(b.image(&oak, i).unwrap()), content_key(a.image(&used.iter().find(|u| u.ends_with("/oak")).unwrap().clone(), i).unwrap()));
        }
        assert_eq!(b.db.items(&oak)[1].transform.scale, 1.75, "the item's transform came with it");
        assert_eq!(b.pin_catalog().len(), 1, "the pin is now in B's palette");
        assert_eq!(b.pin_catalog()[0].kind, a.pin_catalog()[0].kind, "and under the same kind id");

        // Opening again changes nothing: nothing is added twice.
        let again = restore_art(&mut b, &record, &art);
        assert_eq!((again.added, again.present), (0, 3));
        assert_eq!(b.db.total_items(), 3);
    }

    /// Protects: "never replace": a device that already holds a different picture in the slot keeps it, and the world's picture
    /// is added beside it only when it is not already there; a pin slot the device fills is left alone.
    #[test]
    fn a_device_picture_is_never_replaced_and_a_filled_pin_slot_is_left_alone() {
        let (mut a, used) = device_a();
        let (key_of_img, art) = art_of(&a, &used);
        let record = tag_record(serde_json::to_value(a.db.to_library_file()).unwrap(), &key_of_img).to_string();
        let mut b = AssetLibrarySession::new();
        b.pin_add("Beacon", "#00ff00", &png(9)).unwrap();
        let slot = b.add_custom_slot("Oak", Some("Trees"));
        b.import_item(&slot, "mine".into(), &png(5)).unwrap();
        b.db.merge_library_file(&parse_library_json(record.as_bytes()).unwrap());
        let before = content_key(b.image(&slot, 0).unwrap());
        let r = restore_art(&mut b, &record, &art);
        assert_eq!(content_key(b.image(&slot, 0).unwrap()), before, "the device's own picture is untouched");
        assert_eq!(r.added, 2, "the two oak pictures are added beside it");
        assert!(r.present >= 1, "the pin slot the device fills is left as its own");
        assert_eq!(b.pin_catalog().len(), 1);
        assert_eq!(b.pin_catalog()[0].color, "#00ff00", "the device's pin keeps its colour");
    }

    /// Protects: the integrity rule: bytes filed under a key they do not hash to are refused and reported, not added.
    #[test]
    fn a_picture_that_does_not_match_its_key_is_refused() {
        let (mut a, used) = device_a();
        let (key_of_img, mut art) = art_of(&a, &used);
        let record = tag_record(serde_json::to_value(a.db.to_library_file()).unwrap(), &key_of_img).to_string();
        let k = art.keys().next().unwrap().clone();
        art.insert(k, png(77));
        let mut b = AssetLibrarySession::new();
        b.db.merge_library_file(&parse_library_json(record.as_bytes()).unwrap());
        let r = restore_art(&mut b, &record, &art);
        assert_eq!((r.added, r.refused.len()), (2, 1));
    }

    /// Protects: what "the world uses" means: a slot a placed icon names (matched on family, slot id and, for `custom`, the set) and a
    /// pin a point of interest uses are used; a same-named slot in another set, an unplaced slot and an unused pin are not.
    #[test]
    fn used_slots_are_those_an_icon_or_a_pin_places() {
        use cartalith_assets::manual::{IconOrigin, ManualIcon, ManualIconFamily};
        let mut a = AssetLibrarySession::new();
        let oak = a.add_custom_slot("Oak", Some("Trees"));
        let oak_other = a.add_custom_slot("Oak", Some("Elsewhere"));
        let _idle = a.add_custom_slot("Idle", Some("Trees"));
        let pin = a.pin_add("Beacon", "#ff0000", &png(1)).unwrap();
        let _unused_pin = a.pin_add("Spare", "#00ff00", &png(2)).unwrap();
        let icon = ManualIcon { x: 1.0, y: 1.0, family: ManualIconFamily::Custom, slot: "oak".into(), set: Some("Trees".into()), scale: 1.0, origin: IconOrigin::Manual };
        let kind = a.pin_catalog().into_iter().find(|p| p.uid == pin).unwrap().kind;
        let poi = Poi { id: 1, x: 1.0, y: 1.0, kind, free_label: String::new(), name: String::new() };
        let plain_poi = Poi { id: 2, x: 2.0, y: 2.0, kind: "inn".into(), free_label: String::new(), name: String::new() };
        assert_eq!(used_slots(&a, &[icon], &[poi, plain_poi]), HashSet::from([oak.clone(), pin]));
        assert!(!used_slots(&a, &[], &[]).contains(&oak) && !used_slots(&a, &[], &[]).contains(&oak_other));
    }

    /// Protects: the archive leg end to end (GW's test, with the real format-3 writer and reader): device A's used art goes into a
    /// real `.zip` as `library/art/<key>.png` entries beside a `h`-tagged `library/assets.json`, and an empty device B that reads that
    /// archive ends with the same pictures; a save that embeds nothing carries no `library/art/` entry.
    #[test]
    fn a_real_archive_carries_the_art_to_an_empty_device() {
        use cartalith_io::project::{ProjectWrite, read_project, write_project};
        use cartalith_io::{SaveFields, SaveParams};
        use std::io::Cursor;
        let (mut a, used) = device_a();
        let (keys, art) = art_of(&a, &used);
        let record = tag_record(serde_json::to_value(a.db.to_library_file()).unwrap(), &keys).to_string();
        let n = 16;
        let params = SaveParams { gw: 4, gh: 4, seed: 1, map_width_km: 100.0, sea_level: 0.4, world: false, origin: None, name: None };
        let fields = SaveFields {
            heightmap: std::sync::Arc::new(vec![0.5; n]),
            temperature: std::sync::Arc::new(vec![10.0; n]),
            rainfall: std::sync::Arc::new(vec![1.0; n]),
            volcanic_field: vec![0.0; n],
            impact_field: vec![0.0; n],
            strahler_order: vec![0; n],
        };
        let mut w = ProjectWrite::new(&params, &fields);
        w.documents.insert("library/assets.json".to_string(), record.clone());
        for (k, png) in &art {
            w.foreign.insert(format!("{ART_PREFIX}{k}.png"), png.clone());
        }
        let mut buf = Vec::new();
        write_project(Cursor::new(&mut buf), &w).unwrap();

        let data = read_project(Cursor::new(&buf)).unwrap();
        assert_eq!(data.format_version, 3);
        let from_zip: BTreeMap<String, Vec<u8>> =
            data.foreign.iter().filter_map(|(n, b)| Some((n.strip_prefix(ART_PREFIX)?.strip_suffix(".png")?.to_string(), b.clone()))).collect();
        assert_eq!(from_zip, art, "the three pictures came back byte for byte");
        let mut b = AssetLibrarySession::new();
        b.db.merge_library_file(&parse_library_json(data.text_of("library/assets.json").unwrap().as_bytes()).unwrap());
        assert_eq!(restore_art(&mut b, data.text_of("library/assets.json").unwrap(), &from_zip).added, 3);
        assert_eq!(b.db.total_items(), 3);

        let mut none = ProjectWrite::new(&params, &fields);
        none.documents.insert("library/assets.json".to_string(), "{}".to_string());
        let mut buf2 = Vec::new();
        write_project(Cursor::new(&mut buf2), &none).unwrap();
        assert!(read_project(Cursor::new(&buf2)).unwrap().foreign.keys().all(|k| !k.starts_with(ART_PREFIX)));
    }

    /// Protects: "a save without `library/art/` opens as today": no art, no change.
    #[test]
    fn no_art_changes_nothing() {
        let mut b = AssetLibrarySession::new();
        assert_eq!(restore_art(&mut b, "{}", &BTreeMap::new()), ArtReport::default());
    }

    /// What the shell does with an opened project (`asset_library_restore_document`), without Godot.
    fn open(device: &mut AssetLibrarySession, text: &str, art: &BTreeMap<String, Vec<u8>>) -> ArtReport {
        device.db.merge_library_file(&parse_library_json(text.as_bytes()).unwrap());
        let report = restore_art(device, text, art);
        hold(device, text, art.clone());
        report
    }

    /// Protects: Ruling LC item 80 from one project to the next. The first one's empty slots go with it, those that got a picture
    /// stay, whether the picture came out of the file or from the user; the missing picture's record finds it, with the
    /// project's name for the slot; and a Generate that keeps the user's data (it takes the record out first) lets nothing go.
    #[test]
    fn a_projects_empty_slots_go_with_it() {
        let (mut a, used) = device_a();
        let (keys, art) = art_of(&a, &used);
        let project = tag_record(serde_json::to_value(a.db.to_library_file()).unwrap(), &keys).to_string();
        let slots = |b: &AssetLibrarySession| b.db.slots_in_family(Family::Custom).iter().map(|s| s.name.clone()).collect::<Vec<_>>().join(" ");
        let mut b = AssetLibrarySession::new();
        open(&mut b, &project, &art);
        let_go(&mut b);
        assert_eq!(slots(&b), "Beacon Oak", "without Unused, whose picture the file does not hold");
        let uses: [fn(&mut AssetLibrarySession); 2] =
            [|b| _ = b.add_custom_slot("Unused", Some("Trees")), |b| b.batch_collect("Mine", &["custom:trees/unused".into()])];
        for act in uses {
            let mut b = AssetLibrarySession::new();
            open(&mut b, &project, &BTreeMap::new());
            act(&mut b);
            let_go(&mut b);
            assert_eq!(slots(&b), "Unused", "the one the user asked for by name or collected");
        }

        let mut b = AssetLibrarySession::new();
        open(&mut b, &project, &BTreeMap::new());
        assert_eq!(slots(&b), "Beacon Oak Unused");
        let held = b.held.take();
        let_go(&mut b);
        b.held = held;
        assert_eq!(slots(&b), "Beacon Oak Unused", "the same project, generated again");
        b.import_item("custom:trees/unused", "u".into(), &png(4)).unwrap();
        assert_eq!(saved(&mut b)["Unused"], [("u".to_string(), None)], "one record: the import is the missing picture");
        let_go(&mut b);
        assert_eq!(slots(&b), "Unused");
    }

    /// The items each slot of the next save's record has, by the slot's name: `(name, key)`.
    fn saved(device: &mut AssetLibrarySession) -> BTreeMap<String, Vec<(String, Option<String>)>> {
        let record: serde_json::Value = serde_json::from_str(&document(device, &HashSet::new())).unwrap();
        let text = |v: &serde_json::Value| v.as_str().map(str::to_string);
        let items = |s: &serde_json::Value| s["items"].as_array().unwrap().iter().map(|i| (text(&i["name"]).unwrap(), text(&i["h"]))).collect();
        record["slots"].as_array().unwrap().iter().map(|s| (text(&s["name"]).unwrap(), items(s))).collect()
    }

    /// Protects: what the open project says of a slot follows the session's own edits of it, so that a save neither brings back
    /// what the user deleted nor leaves a missing picture's record under a name the slot no longer has.
    #[test]
    fn the_kept_record_follows_the_users_edits() {
        let mut a = device_a().0;
        a.import_item("icons:hill", "hill1".into(), &png(6)).unwrap();
        let project = document(&mut a, &HashSet::new());
        let mut b = AssetLibrarySession::new();
        open(&mut b, &project, &BTreeMap::new());
        assert_eq!(document(&mut b, &HashSet::new()), project, "nothing of it is on this device");
        assert_eq!(project, serde_json::to_string(&a.db.to_library_file()).unwrap(), "with nothing embedded, the text it always was");
        b.batch_rename(&["custom:trees/oak".into()], "Elm");
        b.pin_update("custom:pins/beacon", "Lighthouse", "#ff0000").unwrap();
        b.batch_delete(&["custom:trees/unused".into(), "icons:hill".into()]);
        let now = saved(&mut b);
        let names = |of: &str| now[of].iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>();
        assert_eq!(now.keys().collect::<Vec<_>>(), ["Elm_01", "Lighthouse"]);
        assert_eq!((names("Elm_01"), names("Lighthouse")), (vec!["oak1", "oak2"], vec!["beacon.png"]));
        open(&mut b, &project, &BTreeMap::new());
        assert!(!saved(&mut b)["Hill"].is_empty());
        // A slot made anew under a deleted one's name is a new slot.
        b.batch_delete(&["custom:trees/oak".into()]);
        let oak = b.add_custom_slot("Oak", Some("Trees"));
        b.import_item(&oak, "new".into(), &png(7)).unwrap();
        assert_eq!(saved(&mut b)["Oak"], [("new".to_string(), None)]);
        b.clear();
        assert!(saved(&mut b).is_empty());
    }

    /// Protects: moving the last picture here out of a ground candidate, which removes an empty one, leaves a candidate of which
    /// the project still names a picture.
    #[test]
    fn a_ground_candidate_with_a_missing_picture_is_not_removed() {
        let mut a = AssetLibrarySession::new();
        let from = a.add_custom_slot("Moss", Some(cartalith_assets::GROUND_CANDIDATES_SET));
        a.import_item(&from, "moss1".into(), &png(5)).unwrap();
        a.import_item(&from, "moss2".into(), &png(6)).unwrap();
        let project = document(&mut a, &HashSet::new());
        assert!(a.remove_item(&from, 1));
        open(&mut a, &project, &BTreeMap::new());
        assert_eq!(a.move_item(&from, 0, "textures:grass"), Ok((0, false)));
        assert_eq!(saved(&mut a)["Moss"], [("moss2".to_string(), None)]);
    }

    /// Protects: the bytes of an embedded picture the device did not take (its own pin fills the slot, or the bytes do not match
    /// the key) stay in the project beside the record that names them, until the user deletes the slot; one that was taken is
    /// not written twice.
    #[test]
    fn an_embedded_picture_the_device_did_not_take_stays_in_the_project() {
        let (mut a, used) = device_a();
        let (_, mut art) = art_of(&a, &used);
        let project = document(&mut a, &used);
        let key = |uid: &str, i: usize| content_key(a.image(uid, i).unwrap());
        let (pin, oak1, oak2) = (key("custom:pins/beacon", 0), key("custom:trees/oak", 0), key("custom:trees/oak", 1));
        art.insert(oak2.clone(), png(77));

        let mut b = AssetLibrarySession::new();
        b.pin_add("Beacon", "#00ff00", &png(9)).unwrap();
        let report = open(&mut b, &project, &art);
        assert_eq!((report.added, report.present, report.refused.len()), (1, 1, 1));
        let kept = b.held.as_ref().unwrap().art();
        assert_eq!(kept.keys().collect::<HashSet<_>>(), HashSet::from([&pin, &oak2]), "not {oak1}, which is in the library now");
        assert_eq!(kept[&oak2], png(77));
        let now = saved(&mut b);
        assert_eq!(now["Oak"], [("oak1".to_string(), None), ("oak2".to_string(), Some(oak2))]);
        assert_eq!(now["Beacon"].iter().map(|(_, h)| h.clone()).collect::<Vec<_>>(), [None, Some(pin.clone())]);
        // The user brings the damaged picture itself: it is the project's item again, told by its key.
        b.import_item("custom:trees/oak", "found".into(), &png(3)).unwrap();
        assert_eq!(saved(&mut b)["Oak"].iter().map(|(n, _)| n.as_str()).collect::<Vec<_>>(), ["oak1", "found"]);
        b.batch_delete(&["custom:trees/oak".into()]);
        assert_eq!(b.held.as_ref().unwrap().art().into_keys().collect::<Vec<_>>(), [pin], "a deleted slot's pictures go with it");
    }

    /// Protects: every way a picture comes into the library brings the project's missing one back, for good: what the user then
    /// deletes is not written again. The Undo of a verb that made one is no deletion.
    #[test]
    fn a_missing_picture_comes_back_by_every_way_in() {
        use crate::asset_bridge::{PackImportMode, RefineVerb};
        let hill = "icons:hill";
        let mut a = AssetLibrarySession::new();
        a.import_item(hill, "hill".into(), &png(6)).unwrap();
        let (_, pack) = a.export_pack_bytes().unwrap();
        a.batch_duplicate(&[hill.into()]);
        a.refine_variant(hill, 0, RefineVerb::Flip, &[]).unwrap();
        let project = document(&mut a, &HashSet::new());
        let count = |b: &mut AssetLibrarySession| saved(b).values().map(Vec::len).sum::<usize>();
        let there = |b: &mut AssetLibrarySession| {
            open(b, &project, &BTreeMap::new());
            assert_eq!((count(b), b.db.total_items()), (3, 0));
        };
        let ways: [&dyn Fn(&mut AssetLibrarySession); 2] = [
            &|b| b.import_item(hill, "hill".into(), &png(6)).map(|_| ()).unwrap(),
            &|b| assert_eq!(b.import_pack(&pack, "pack", PackImportMode::KeepExisting).map(|_| ()), Ok(())),
        ];
        for way in ways {
            let mut b = AssetLibrarySession::new();
            there(&mut b);
            way(&mut b);
            assert_eq!((count(&mut b), b.db.total_items()), (3, 1));
            b.batch_duplicate(&[hill.into()]);
            assert_eq!((count(&mut b), b.db.total_items()), (3, 2), "the copy the project named");
            let made = b.refine_variant(hill, 0, RefineVerb::Flip, &[]).unwrap().index.unwrap();
            assert_eq!((count(&mut b), b.db.total_items()), (3, 3), "and the variant");
            assert!(b.undo_item(hill, made));
            assert_eq!((count(&mut b), b.db.total_items()), (3, 2), "the variant is missing again");
            assert!(b.remove_item(hill, 0));
            assert_eq!(count(&mut b), 2, "the user deleted the picture, not the variant");
        }

        // A move is told too: what this build does not know of an item goes along.
        let mut b = AssetLibrarySession::new();
        open(&mut b, &project.replace(r#""name":"hill","#, r#""name":"hill","tint":7,"#), &BTreeMap::new());
        b.import_item(hill, "hill".into(), &png(6)).unwrap();
        b.move_item(hill, 0, "icons:mountain").unwrap();
        let record: serde_json::Value = serde_json::from_str(&document(&mut b, &HashSet::new())).unwrap();
        let mountain = record["slots"].as_array().unwrap().iter().find(|s| s["name"] == "Mountain").unwrap();
        assert_eq!(mountain["items"][0]["tint"], 7);

        // A copy is a picture of its own: with its original deleted, the project does not take it for that.
        let mut b = AssetLibrarySession::new();
        b.import_item(hill, "hill".into(), &png(6)).unwrap();
        let project = document(&mut b, &HashSet::new());
        b.batch_rename(&[hill.into()], "peak");
        b.batch_duplicate(&[hill.into()]);
        assert!(b.remove_item(hill, 0));
        open(&mut b, &project, &BTreeMap::new());
        assert_eq!(count(&mut b), 2, "the project's missing one, and the copy");
    }

    /// One device and one project, and beside them what a person who can tell every picture apart would know. A picture is a
    /// number here, the one [`png`] was given; the session has only hashes and names.
    struct Walk {
        device: AssetLibrarySession,
        file: String,
        /// What the open project says: picture, slot, name. Empty while another world is open.
        project: Vec<(u8, String, String)>,
        /// Of those, the pictures that are not on the device, and those the user brought back or renamed since the open.
        missing: HashSet<u8>,
        renamed: HashSet<u8>,
        /// The slots the user tagged or renamed since the open: their pictures stand in them.
        touched: HashSet<String>,
        /// Every slot and name each picture of the device has had: a record that says one of them is found.
        been: HashSet<(u8, String, String)>,
        /// Pictures and names made so far.
        made: u8,
    }

    impl Walk {
        /// The device's pictures: picture, slot, name, place in the slot.
        fn library(&self) -> Vec<(u8, String, String, usize)> {
            let of = |uid: &String| self.device.db.items(uid).iter().enumerate().map(|(i, it)| (self.device.image(uid, i).unwrap().rgba[1], uid.clone(), it.name.clone(), i)).collect::<Vec<_>>();
            self.device.db.uids_in_order().iter().flat_map(of).collect()
        }

        /// What a save has to write, as `(slot, name)`: every picture once. One that is missing, or that stands elsewhere since
        /// before the open, in a slot nobody touched, and is still found by its record, as the project has it; any other where the
        /// device has it.
        fn want(&self) -> Vec<(String, String)> {
            let library = self.library();
            let is = |n: u8, slot: &str, name: &str| self.been.contains(&(n, slot.to_string(), name.to_string()));
            let mut out: Vec<_> = self.project.iter().filter(|p| self.missing.contains(&p.0)).map(|p| (p.1.clone(), p.2.clone())).collect();
            for (n, slot, name, _) in library {
                out.push(match self.project.iter().find(|p| p.0 == n && !self.renamed.contains(&n)) {
                    Some((_, its, called)) if *its != slot && !self.touched.contains(&slot) && is(n, its, called) => (its.clone(), called.clone()),
                    Some((_, _, called)) if is(n, &slot, called) => (slot, called.clone()),
                    _ => (slot, name),
                });
            }
            out.sort();
            out
        }

        /// Notes what the device's pictures are called now.
        fn note(&mut self) {
            let now: Vec<_> = self.library().into_iter().map(|(n, slot, name, _)| (n, slot, name)).collect();
            self.been.extend(now);
        }

        /// A picture nobody has seen, in the slot `uid`.
        fn import(&mut self, uid: &str) {
            self.made += 1;
            self.device.import_item(uid, format!("p{}", self.made), &png(self.made)).unwrap();
        }

        /// Saves, checks the file, and opens it again when `reopen`.
        fn save(&mut self, reopen: bool, at: &str) {
            let text = document(&mut self.device, &HashSet::new());
            let record: serde_json::Value = serde_json::from_str(if text.is_empty() { r#"{"slots":[]}"# } else { &text }).unwrap();
            let mut have = Vec::new();
            for s in record["slots"].as_array().unwrap() {
                let slots = self.device.db.uids_in_order().into_iter();
                let uid = slots.filter_map(|u| self.device.db.get(&u)).find(|d| s["name"] == d.name.as_str()).unwrap().uid.clone();
                have.extend(s["items"].as_array().unwrap().iter().map(|i| (uid.clone(), i["name"].as_str().unwrap().to_string())));
            }
            have.sort();
            assert_eq!(have, self.want(), "{at}");
            // Whose each record is, by the names: they are given once, so the next open's truth follows from the file alone.
            let who = |slot: &str, name: &str| {
                let of_device = self.library().into_iter().map(|p| p.0).find(|n| self.been.contains(&(*n, slot.to_string(), name.to_string())));
                of_device.or_else(|| self.project.iter().find(|p| p.1 == slot && p.2 == name).map(|p| p.0)).unwrap()
            };
            let project: Vec<_> = have.iter().map(|(slot, name)| (who(slot, name), slot.clone(), name.clone())).collect();
            assert_eq!(project.iter().map(|p| p.0).collect::<HashSet<_>>().len(), project.len(), "{at}: no picture twice");
            self.file = text;
            if reopen {
                self.open(project);
            }
        }

        /// Opens the project's file, which says `project`.
        fn open(&mut self, project: Vec<(u8, String, String)>) {
            let file = if self.file.is_empty() { "{}".to_string() } else { self.file.clone() };
            open(&mut self.device, &file, &BTreeMap::new());
            let here: HashSet<u8> = self.library().into_iter().map(|p| p.0).collect();
            self.missing = project.iter().map(|p| p.0).filter(|n| !here.contains(n)).collect();
            self.renamed.clear();
            self.touched.clear();
            self.project = project;
        }
    }

    /// Protects: whatever the user does with the device's pictures, in any order, with the project open or with another world, a
    /// save holds each picture once: a missing one's record until it is brought back, and from then on what the user made of it.
    #[test]
    fn every_order_of_edits_opens_and_saves_keeps_one_record_a_picture() {
        let (mut back, mut tagged) = (0, 0);
        for seed in 0..50u64 {
            // The project is made on another device: two pictures in each of three slots, none of them here.
            let mut a = AssetLibrarySession::new();
            let slots = ["icons:hill".to_string(), a.add_custom_slot("Oak", Some("Trees")), "icons:mountain".to_string()];
            let mut project = Vec::new();
            for (n, uid) in (1..=6).zip(slots.iter().cycle()) {
                a.import_item(uid, format!("p{n}"), &png(n)).unwrap();
                project.push((n, uid.clone(), format!("p{n}")));
            }
            let mut w = Walk {
                file: document(&mut a, &HashSet::new()),
                device: AssetLibrarySession::new(),
                project: vec![],
                missing: HashSet::new(),
                renamed: HashSet::new(),
                touched: HashSet::new(),
                been: HashSet::new(),
                made: 6,
            };
            w.open(project.clone());
            let mut closed = None; // what the file says while another world is open
            let mut state = seed + 1;
            let mut roll = |n: usize| {
                state = state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); // Knuth's MMIX generator
                (state >> 33) as usize % n
            };
            for step in 0..40 {
                let at = format!("walk {seed}, step {step}");
                let library = w.library();
                let slot = {
                    let all = w.device.db.uids_in_order();
                    let mine: Vec<_> = all.into_iter().filter(|u| slots.contains(u) || u.starts_with("custom:")).collect();
                    mine[roll(mine.len())].clone()
                };
                let picture = (!library.is_empty()).then(|| library[roll(library.len())].clone());
                match (roll(10), picture) {
                    (0..=2, _) if closed.is_none() && !w.missing.is_empty() => {
                        let gone: Vec<_> = w.project.iter().filter(|p| w.missing.contains(&p.0)).cloned().collect();
                        let (n, uid, name) = gone[roll(gone.len())].clone();
                        w.device.import_item(&uid, name, &png(n)).unwrap();
                        let last = w.device.db.items(&uid).len() - 1;
                        if roll(4) == 0 {
                            assert!(w.device.undo_item(&uid, last));
                        } else {
                            w.missing.remove(&n);
                            w.renamed.insert(n);
                            back += 1;
                        }
                    }
                    (3, _) => w.import(&slot),
                    (4, Some((_, uid, _, i))) => assert!(w.device.remove_item(&uid, i)),
                    (5, Some((_, uid, ..))) => {
                        w.import(&uid);
                        assert!(w.device.remove_item(&uid, 0));
                    }
                    (6, _) => {
                        w.made += 1;
                        let (_, remap) = w.device.batch_rename(std::slice::from_ref(&slot), &format!("r{}", w.made));
                        match remap.first() {
                            Some((old, new)) => {
                                w.touched.insert(new.clone());
                                w.project.iter_mut().filter(|p| p.1 == *old).for_each(|p| p.1 = new.clone());
                            }
                            None => w.renamed.extend(library.iter().filter(|p| p.1 == slot).map(|p| p.0)),
                        }
                    }
                    (7, Some((n, uid, _, i))) if uid != slot => {
                        w.device.move_item(&uid, i, &slot).unwrap();
                        w.project.iter_mut().filter(|p| p.0 == n).for_each(|p| p.1 = slot.clone());
                    }
                    (8, _) if roll(3) == 0 => {
                        w.device.batch_delete(std::slice::from_ref(&slot));
                        w.project.retain(|p| p.1 != slot);
                        w.missing.retain(|n| w.project.iter().any(|p| p.0 == *n));
                    }
                    (8, _) => match closed.take() {
                        Some(project) => {
                            w.open(project);
                            w.save(false, &at);
                            // Then the user tags a slot whose picture the project has elsewhere, if there is one; chance came to none.
                            let elsewhere = |p: &&(u8, String, String, usize)| w.project.iter().any(|q| q.0 == p.0 && q.1 != p.1);
                            if let Some((_, uid, ..)) = library.iter().find(elsewhere) {
                                w.device.batch_tag(std::slice::from_ref(uid), &["mine".to_string()]);
                                w.touched.insert(uid.clone());
                                tagged += 1;
                            }
                        }
                        None => {
                            w.save(true, &at);
                            closed = Some(std::mem::take(&mut w.project));
                            w.missing.clear();
                            hold(&mut w.device, "", BTreeMap::new());
                        }
                    },
                    _ if closed.is_none() => {
                        w.save(false, &at);
                        w.save(roll(2) == 0, &at);
                    }
                    _ => {}
                }
                w.note();
            }
        }
        assert!(back > 200, "the walks do bring pictures back: {back}");
        assert!(tagged > 0, "and do tag a slot that was renamed or filled while the project was closed: {tagged}");
    }
}
