//! The open project's own `library/assets.json`, kept from the open to every later save.
//!
//! A project's record of the asset library names pictures; the pictures are the device's (`user://asset_library/`, Ruling FR), and
//! a save holds only those its world places (Ruling GW, `cartalith-godot`'s `world_art.rs`). So on another device a slot can
//! stand empty. Until 2026-12-30 a save wrote what the device's library held and nothing else: opening a project and saving it
//! lost the record of every picture that was not on that device, and with no picture at all the whole document.
//!
//! **What a save writes** ([`document`]) is the device's library, as before, with the project's record over it:
//!
//! * a picture the project names and this device does not have keeps its record, whole, after the ones that are there;
//! * a slot, a rule, a tag, a pack field says what the project said, unless the user changed it since the open;
//! * what this build does not know (a field, a kind of slot) stays, and a document it cannot read is written back as it was;
//! * what the user deletes stays deleted, and a renamed slot takes its record with it;
//! * a slot of the device's library that holds no picture, that the project does not know and that nobody touched is left out:
//!   an open leaves its project's empty slots in the device's library, and they are not the next project's.
//!
//! It must never put any of this into the device's library or its store: a [`HeldRecord`] stands beside the [`AssetDB`] and only
//! reads it. Nor may it outlive its project: `WorldGen::load_save` and `absorb` (every new world, an import too) drop it, and only a
//! Generate that keeps the user's data carries it over (`regen_bridge.rs`).
//!
//! Numbers come back as the file had them: this crate asks `serde_json` for correctly rounded floats.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::Value;

use crate::library::{AssetDB, SlotRecord, make_uid, parse_library_json};
use crate::{Family, slug_id};

/// The key of the picture behind item `index` of the slot `uid`, by which a record names an embedded picture (`"h"`); `None` when
/// there is no picture. The library's model holds none itself, so whoever has them lends this.
pub type PictureKey<'a> = &'a dyn Fn(&str, usize) -> Option<String>;

/// The record of a project whose file holds none.
pub const NONE: &str = "{}";

/// The open project's record, and the device's library as it stood right after the open: what differs from that at a save is the
/// user's doing.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct HeldRecord {
    /// The document as the file has it.
    text: String,
    /// The same, read, without its slots; `Null` when this build cannot read it.
    was: Value,
    /// The library's record right after the open, without its slots.
    base: Value,
    /// The project's slots that the library has too, by uid. Every known slot is one: the open makes those that are missing.
    slots: HashMap<String, HeldSlot>,
    /// The project's slots this build has no place for: another version's, or a second record of one slot.
    unplaced: Vec<Value>,
    /// The library's slots without a picture that the project does not know, as they were right after the open.
    strangers: HashMap<String, Value>,
    /// The embedded pictures that did not go into the library (refused, or the device's own pin stands there), by key.
    art: BTreeMap<String, Vec<u8>>,
}

/// One slot of the project's record beside the same slot of the library.
#[derive(Debug, Clone, PartialEq)]
struct HeldSlot {
    /// The project's record of it, without its items.
    was: Value,
    /// The library's right after the open, without its items.
    base: Value,
    /// The project's items that the library has: the picture's hash, the library's record of it, the project's.
    here: Vec<(String, Value, Value)>,
    /// The project's items that it has not.
    absent: Vec<Value>,
}

/// Takes the list `key` out of the object `v`; empty when there is none.
fn take(v: &mut Value, key: &str) -> Vec<Value> {
    match v.as_object_mut().and_then(|o| o.remove(key)) {
        Some(Value::Array(list)) => list,
        _ => Vec::new(),
    }
}

/// The uid under which the library files the slot record `rec`, by the rule `AssetDB::merge_library_file` follows: a custom slot
/// by the slugs of its set and its name, any other by its id. `None` for a family this build does not know, and for something
/// that is no slot record.
fn uid_of(rec: &Value) -> Option<String> {
    let text = |key| rec.get(key).and_then(Value::as_str);
    let (fam, id) = (text("fam")?, text("id")?);
    let family = Family::from_key(fam)?;
    if family != Family::Custom {
        return Some(make_uid(family, None, id));
    }
    let name = text("name").filter(|s| !s.is_empty()).unwrap_or(id);
    let set = text("set").filter(|s| !s.trim().is_empty()).unwrap_or("Default");
    Some(make_uid(family, Some(&slug_id(set)), &slug_id(name)))
}

/// The record of the library's slot `uid` with no items: a built-in slot with nothing in it is left out of the library's record.
fn blank(db: &AssetDB, uid: &str) -> Value {
    let Some(s) = db.get(uid) else { return Value::Null };
    let rec = SlotRecord {
        fam: s.family.key().to_string(),
        id: s.id.clone(),
        name: s.name.clone(),
        meta: s.meta.clone(),
        items: Vec::new(),
        set: s.set.clone(),
        rules: s.rules.clone(),
    };
    serde_json::to_value(&rec).unwrap_or_default()
}

/// Whether the project's item `item` is the picture at `index` of the library's slot `uid`: by its key where the record has one,
/// else by its name, which is all the record says of a picture that was not embedded.
fn is_item(item: &Value, db: &AssetDB, key_of: PictureKey, uid: &str, index: usize) -> bool {
    match item.get("h").and_then(Value::as_str) {
        Some(key) => key_of(uid, index).is_some_and(|k| k == key),
        None => item.get("name").and_then(Value::as_str) == db.items(uid).get(index).map(|it| it.name.as_str()),
    }
}

/// What a save writes for one value: the project's (`was`), unless the user changed it since the open, that is, unless the
/// library's (`now`) is no longer what it was then (`base`). Objects go key by key: a key only `was` has is one this build does
/// not know and stays; one the library had at the open and has no more was taken out by the user and goes.
fn keep(was: &Value, base: &Value, now: Value) -> Value {
    match (was, now) {
        (Value::Object(was), Value::Object(mut now)) => {
            for (key, was) in was {
                match (now.remove(key), base.get(key)) {
                    (Some(n), base) => {
                        now.insert(key.clone(), keep(was, base.unwrap_or(&Value::Null), n));
                    }
                    (None, None) => {
                        now.insert(key.clone(), was.clone());
                    }
                    (None, Some(_)) => {}
                }
            }
            Value::Object(now)
        }
        (was, now) if now == *base => was.clone(),
        (_, now) => now,
    }
}

impl HeldSlot {
    /// Sorts the items of the project's record `was` into those the library's slot `uid` holds and those it does not; `base` is
    /// the library's record of the slot.
    fn new(db: &AssetDB, key_of: PictureKey, uid: &str, mut was: Value, mut base: Value) -> Self {
        let mut library: Vec<(usize, Value)> = take(&mut base, "items").into_iter().enumerate().collect();
        let (mut here, mut absent) = (Vec::new(), Vec::new());
        for mut item in take(&mut was, "items") {
            match library.iter().position(|(i, _)| is_item(&item, db, key_of, uid, *i)) {
                Some(p) => {
                    let (i, base) = library.remove(p);
                    // Whether a picture is embedded is for the save that is being written to say.
                    if let Some(fields) = item.as_object_mut() {
                        fields.remove("h");
                    }
                    here.push((db.items(uid)[i].hash.clone(), base, item));
                }
                None => absent.push(item),
            }
        }
        HeldSlot { was, base, here, absent }
    }

    /// The slot's record for a save; `now` is the library's record of it.
    fn merged(&self, db: &AssetDB, key_of: PictureKey, uid: &str, mut now: Value) -> Value {
        let mut here: Vec<_> = self.here.iter().collect();
        let mut absent: Vec<_> = self.absent.iter().collect();
        let mut items = Vec::new();
        for (i, item) in take(&mut now, "items").into_iter().enumerate() {
            // By hash, so that an item the user renamed or scaled is still the one it was.
            if let Some(p) = here.iter().position(|(hash, ..)| *hash == db.items(uid)[i].hash) {
                let (_, base, was) = here.remove(p);
                items.push(keep(was, base, item));
            } else if let Some(p) = absent.iter().position(|a| is_item(a, db, key_of, uid, i)) {
                // The user brought the missing picture back.
                items.push(keep(absent.remove(p), &Value::Null, item));
            } else {
                items.push(item);
            }
        }
        items.extend(absent.into_iter().cloned());
        let mut rec = keep(&self.was, &self.base, now);
        rec["items"] = items.into();
        rec
    }
}

impl HeldRecord {
    /// Keeps `text`, the `library/assets.json` of the project being opened ([`NONE`] when it has none). Call it once the record
    /// is merged into the library `db` and `art`, the pictures the file embeds, are restored: what is not in the library by then
    /// is not on this device. Changes nothing in `db`.
    pub fn new(text: &str, mut art: BTreeMap<String, Vec<u8>>, db: &AssetDB, key_of: PictureKey) -> Self {
        let mut held = HeldRecord { text: text.to_string(), ..HeldRecord::default() };
        if let (Ok(_), Ok(mut was @ Value::Object(_))) = (parse_library_json(text.as_bytes()), serde_json::from_str(text)) {
            // Of a copy: writing the record out gives a custom slot without a rule its default one, and this must change nothing.
            let mut base = serde_json::to_value(db.clone().to_library_file()).unwrap_or_default();
            let mut library: HashMap<String, Value> = take(&mut base, "slots").into_iter().filter_map(|r| Some((uid_of(&r)?, r))).collect();
            for rec in take(&mut was, "slots") {
                let known_shape = rec.get("items").is_none_or(Value::is_array);
                match uid_of(&rec) {
                    Some(uid) if known_shape && db.get(&uid).is_some() && !held.slots.contains_key(&uid) => {
                        let base = library.remove(&uid).unwrap_or_else(|| blank(db, &uid));
                        let slot = HeldSlot::new(db, key_of, &uid, rec, base);
                        held.slots.insert(uid, slot);
                    }
                    _ => held.unplaced.push(rec),
                }
            }
            library.retain(|_, rec| rec["items"].as_array().is_some_and(Vec::is_empty));
            held.strangers = library;
            art.retain(|key, _| held.absent().any(|item| item["h"] == key.as_str()));
            (held.was, held.base, held.art) = (was, base, art);
        }
        held
    }

    /// The embedded pictures of the project that this device's library did not take, by key, for the next save: their records
    /// stay, so their pictures do. Empty as a rule.
    pub fn art(&self) -> BTreeMap<String, Vec<u8>> {
        let keys = self.absent().filter_map(|item| item["h"].as_str());
        keys.filter_map(|key| Some((key.to_string(), self.art.get(key)?.clone()))).collect()
    }

    /// Every item of the project that is not in the library, those of the slots this build has no place for included.
    fn absent(&self) -> impl Iterator<Item = &Value> {
        let unplaced = self.unplaced.iter().filter_map(|s| s.get("items")?.as_array()).flatten();
        self.slots.values().flat_map(|s| &s.absent).chain(unplaced)
    }

    /// Whether the project names a picture for the slot `uid` that is not in the library.
    pub fn misses_one_in(&self, uid: &str) -> bool {
        self.slots.get(uid).is_some_and(|s| !s.absent.is_empty())
    }

    /// The user renamed the custom slot `old`, which is `new` now.
    pub fn renamed(&mut self, old: &str, new: &str) {
        if let Some(slot) = self.slots.remove(old) {
            self.slots.insert(new.to_string(), slot);
        }
    }

    /// The user deleted the slot `uid`, or everything in it.
    pub fn deleted(&mut self, uid: &str) {
        self.slots.remove(uid);
    }

    /// The user cleared the library. What this build cannot show the user, it does not take for deleted.
    pub fn cleared(&mut self) {
        self.slots.clear();
    }

    /// The whole record for a save; `now` is the library's own.
    fn merged(&self, db: &AssetDB, key_of: PictureKey, mut now: Value) -> Value {
        let mut library: HashMap<String, Value> = take(&mut now, "slots").into_iter().filter_map(|r| Some((uid_of(&r)?, r))).collect();
        // A collection the user made or changed since the open is the user's doing, and so are the slots in it.
        let (was, base) = (&self.was["collections"], &self.base["collections"]);
        let all = now["collections"].as_object().into_iter().flatten().filter(|(name, uids)| base.get(name) != Some(uids));
        let collected: HashSet<String> = all.filter_map(|(_, uids)| uids.as_array()).flatten().filter_map(Value::as_str).map(str::to_string).collect();
        let mut slots = Vec::new();
        let mut written = HashSet::new();
        for uid in db.uids_in_order() {
            let slot = match (self.slots.get(&uid), library.remove(&uid)) {
                (Some(held), rec) => held.merged(db, key_of, &uid, rec.unwrap_or_else(|| blank(db, &uid))),
                (None, Some(rec)) if self.strangers.get(&uid) != Some(&rec) || collected.contains(&uid) => rec,
                _ => continue,
            };
            slots.push(slot);
            written.insert(uid);
        }
        slots.extend(self.unplaced.iter().cloned());
        // `img` only tells the items of one document apart (`world_art::restore_art`), so it is dealt anew over all of them.
        let items = slots.iter_mut().filter_map(|s| s.get_mut("items")?.as_array_mut()).flatten();
        for (n, img) in items.filter_map(|item| item.get_mut("img")).enumerate() {
            *img = n.into();
        }
        if let Some(all) = now.get_mut("collections").and_then(Value::as_object_mut) {
            let of_written = |uids: &Value| uids.as_array().is_some_and(|l| l.iter().filter_map(Value::as_str).any(|u| written.contains(u)));
            // The rule for a slot the project does not know, for a collection.
            all.retain(|name, uids| was.get(name).is_some() || base.get(name) != Some(&*uids) || of_written(uids));
        }
        let mut out = keep(&self.was, &self.base, now);
        out["slots"] = slots.into();
        out
    }
}

/// The `library/assets.json` a save writes, or `""` for none. `now` is the record of the library `db` as it stands, with the keys
/// of the pictures this save embeds, and `own` the text of it; `held` is what the open project brought, `None` for a world that
/// came from no file. See the module's own text for what goes into it. A project whose record the library already says in full
/// gets `own`, byte for byte, and one of which nothing is here gets its own text back.
pub fn document(held: Option<&HeldRecord>, db: &AssetDB, key_of: PictureKey, now: &Value, own: String) -> String {
    if held.is_none_or(|h| h.text == NONE) && db.total_items() == 0 {
        return String::new(); // the reference writes no record of a library without a picture
    }
    let Some(held) = held else { return own };
    if held.was.is_null() {
        return held.text.clone();
    }
    let merged = held.merged(db, key_of, now.clone());
    // An open reads a blank licence as CC0 (`parse_library_json`, after the reference), and a project that is all here has
    // always been saved so; where the project's record is written, a blank one stays blank.
    let mut read = merged.clone();
    if read["pack"]["license"] == "" {
        read["pack"]["license"] = "CC0".into();
    }
    if read == *now {
        own
    } else if serde_json::from_str(&held.text).is_ok_and(|was: Value| was == merged) {
        held.text.clone()
    } else {
        merged.to_string()
    }
}

/// Tests of what a save writes about the asset library after an open: one device's project on another device. The session's own
/// part (its renames and deletions, pictures and pins) is tested in `cartalith-godot`'s `world_art.rs`. Test code only.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ItemTransform, LibraryItem, PackInfo};
    use serde_json::json;

    const OAK: &str = "custom:trees/oak";

    /// A device: its library, and the open project's record. A picture is a word here, its hash and its key alike.
    struct Device {
        db: AssetDB,
        held: Option<HeldRecord>,
    }

    impl Device {
        fn new() -> Self {
            Device { db: AssetDB::new(), held: None }
        }

        /// An import: the item `name` with the picture `picture`.
        fn import(&mut self, uid: &str, name: &str, picture: &str) {
            assert!(self.db.add_item(uid, LibraryItem::new(name, picture)), "{uid}");
        }

        /// An open, as `WorldGen::asset_library_restore_document` does it for a file that embeds nothing the device takes.
        fn open_with(&mut self, text: &str, art: BTreeMap<String, Vec<u8>>) {
            self.db.merge_library_file(&parse_library_json(text.as_bytes()).unwrap());
            self.hold(text, art);
        }

        fn open(&mut self, text: &str) {
            self.open_with(text, BTreeMap::new());
        }

        fn hold(&mut self, text: &str, art: BTreeMap<String, Vec<u8>>) {
            self.held = Some(HeldRecord::new(text, art, &self.db, &|uid, i| self.db.items(uid).get(i).map(|it| it.hash.clone())));
        }

        /// The library's own record, as every save wrote it before the project's was kept.
        fn own(&mut self) -> String {
            serde_json::to_string(&self.db.to_library_file()).unwrap()
        }

        /// The document a save writes for a world that places none of the library's pictures.
        fn text(&mut self) -> String {
            let now = serde_json::to_value(self.db.to_library_file()).unwrap();
            let own = self.own();
            document(self.held.as_ref(), &self.db, &|uid, i| self.db.items(uid).get(i).map(|it| it.hash.clone()), &now, own)
        }

        fn save(&mut self) -> Value {
            serde_json::from_str(&self.text()).unwrap()
        }

        /// The open project's record, for the edits the session tells it of.
        fn held(&mut self) -> &mut HeldRecord {
            self.held.as_mut().unwrap()
        }
    }

    /// The slot named `name` of a record, `Null` when it has none.
    fn slot<'a>(record: &'a Value, name: &str) -> &'a Value {
        record["slots"].as_array().unwrap().iter().find(|s| s["name"] == name).unwrap_or(&Value::Null)
    }

    /// The names of a slot's items, in the record's order.
    fn items(slot: &Value) -> Vec<&str> {
        slot["items"].as_array().unwrap().iter().map(|i| i["name"].as_str().unwrap()).collect()
    }

    /// A device with a custom slot of two pictures, a built-in icon slot of one, a collection, a pack name, author and licence,
    /// and the scatter rules' density `density`: they come in through a record, the app has no other way to set one.
    fn device_with(density: f64) -> Device {
        let mut a = Device::new();
        a.db.add_custom_slot("Oak", Some("Trees"));
        for (uid, tag) in [(OAK, "leaf"), ("icons:hill", "high")] {
            a.db.slot_meta_mut(uid).unwrap().tags = vec![tag.into()];
        }
        let mut file = a.db.to_library_file();
        file.slots.iter_mut().for_each(|s| s.rules.as_mut().unwrap().density = density);
        a.db.apply_library_file(&file);
        a.import(OAK, "oak1", "a");
        a.import(OAK, "oak2", "b");
        a.db.item_mut(OAK, 1).unwrap().transform = ItemTransform { scale: 1.75, ..ItemTransform::default() };
        a.import("icons:hill", "hill1", "c");
        a.db.collections.add("Green", &[OAK.into()]);
        a.db.pack = PackInfo { name: "Maker's pack".into(), author: "The maker".into(), license: "CC-BY".into() };
        a
    }

    /// The device [`project`] was made on.
    fn maker() -> Device {
        device_with(0.375)
    }

    /// The project [`maker`] saves; its world places none of the pictures, so none is embedded.
    fn project() -> String {
        maker().text()
    }

    /// Protects: the found loss. On a device with none of the pictures the next save, and every one after it, writes the record
    /// as the project had it, byte for byte.
    #[test]
    fn a_project_of_which_nothing_is_here_keeps_its_record() {
        for license in ["CC-BY", ""] {
            let mut maker = maker();
            maker.db.pack.license = license.into();
            let mut device = Device::new();
            device.open(&maker.text());
            assert_eq!(device.db.total_items(), 0, "nothing of it is on this device");
            for _ in 0..2 {
                assert_eq!(device.text(), maker.text(), "a blank licence stays blank");
            }
        }
    }

    /// Protects: a slot of which the device has one picture keeps the other's record, name and scale, and an item is told by its
    /// name when the record has nothing better.
    #[test]
    fn a_missing_picture_keeps_its_record_beside_one_that_is_here() {
        let mut device = Device::new();
        device.db.add_custom_slot("Oak", Some("Trees"));
        device.import(OAK, "oak1", "a");
        device.open(&project());
        let saved = device.save();
        assert_eq!(items(slot(&saved, "Oak")), ["oak1", "oak2"]);
        assert_eq!(slot(&saved, "Oak")["items"][1]["t"]["scale"], 1.75);

        // The user imports the missing picture: it is one item again, and what the user gives it now counts.
        device.import(OAK, "oak2", "b");
        device.db.item_mut(OAK, 1).unwrap().transform.scale = 0.5;
        let saved = device.save();
        assert_eq!(items(slot(&saved, "Oak")), ["oak1", "oak2"]);
        assert_eq!(slot(&saved, "Oak")["items"][1]["t"]["scale"], 0.5);
        let all = saved["slots"].as_array().unwrap().iter().flat_map(|s| s["items"].as_array().unwrap());
        assert_eq!(all.map(|i| i["img"].as_u64().unwrap()).collect::<Vec<_>>(), [0, 1, 2], "every item has a number of its own");
    }

    /// Protects: a device that has every picture writes its library as it always did, to the byte; also when the project's
    /// licence is blank, which an open reads as CC0.
    #[test]
    fn a_project_whose_pictures_are_all_here_is_written_as_the_library_has_it() {
        for license in ["CC-BY", ""] {
            let mut device = maker();
            device.db.pack.license = license.into();
            let project = device.text();
            device.open(&project);
            assert_eq!(device.text(), device.own());
        }
    }

    /// Protects: a record of the project finds the slot the merge filed it under, also with a name or a set that is odd or missing.
    #[test]
    fn a_record_is_found_where_the_merge_files_it() {
        for rec in [
            json!({"fam": "custom", "id": "x", "name": " Wind Mill!! ", "set": " My Set "}),
            json!({"fam": "custom", "id": "x", "name": "  ", "set": "  "}),
            json!({"fam": "custom", "id": "x", "name": ""}),
        ] {
            let mut db = AssetDB::new();
            let text = json!({"slots": [&rec]}).to_string();
            assert_eq!(db.merge_library_file(&parse_library_json(text.as_bytes()).unwrap()), 1);
            assert_eq!(uid_of(&rec).as_ref(), db.uids_in_order().last(), "{rec}");
        }
    }

    /// Protects: a device with the same slots under other rules, tags and scales, and with a pack name of its own, does not write
    /// them into the project; what the user changes after the open is written, and nothing else is.
    #[test]
    fn the_project_keeps_its_own_values_until_the_user_changes_one() {
        let mut device = device_with(0.125);
        device.db.slot_meta_mut(OAK).unwrap().tags = vec!["mine".into()];
        device.db.item_mut(OAK, 1).unwrap().transform.scale = 3.0;
        device.db.pack.name = "My pack".into();
        device.open(&project());
        assert_eq!(device.save(), serde_json::from_str::<Value>(&project()).unwrap());
        assert_eq!(device.db.pack.name, "My pack", "the device keeps its own");

        device.db.slot_meta_mut(OAK).unwrap().tags.clear();
        device.db.item_mut(OAK, 1).unwrap().name = "old oak".into();
        device.db.pack.author = "Me".into();
        let mut want: Value = serde_json::from_str(&project()).unwrap();
        let of = want["slots"].as_array().unwrap().iter().position(|s| s["name"] == "Oak").unwrap();
        want["slots"][of]["meta"]["tags"] = json!([]);
        want["slots"][of]["items"][1]["name"] = json!("old oak");
        want["pack"]["author"] = json!("Me");
        assert_eq!(device.save(), want);

        // A built-in slot with nothing in it is not in the library's own record; a tag puts it there, with the device's rule.
        let mut untagged: Value = serde_json::from_str(&project()).unwrap();
        assert_eq!(untagged["slots"][0]["meta"]["tags"].take(), json!(["high"]));
        untagged["slots"][0]["meta"]["tags"] = json!([]);
        let mut device = device_with(0.125);
        device.db.remove_item("icons:hill", 0);
        device.db.slot_meta_mut("icons:hill").unwrap().tags.clear();
        device.open(&untagged.to_string());
        device.db.slot_meta_mut("icons:hill").unwrap().tags.push("steep".into());
        let saved = device.save();
        let hill = slot(&saved, "Hill");
        assert_eq!((&hill["meta"]["tags"], &hill["rules"]["density"]), (&json!(["steep"]), &json!(0.375)));
    }

    /// Protects: what the first project left in the device's library (its empty slots, its collection) is not written into the
    /// second one, while what the device holds itself, and what the user makes of a left slot, is; a project without a record
    /// gets none, and neither does a new world on a device without a picture.
    #[test]
    fn the_first_projects_record_does_not_reach_the_second() {
        let conifer = "icons:tree_conifer";
        let mut second = Device::new();
        second.import(conifer, "tree1", "d");
        let second = second.text();
        let mut device = Device::new();
        device.open(&project());
        device.open(&second);
        assert_eq!(device.text(), second);
        device.open(NONE);
        assert_eq!(device.text(), "");
        device.held = None;
        assert_eq!(device.text(), "");

        let bare = device.db.add_custom_slot("Bare", None).uid.clone();
        device.db.collections.add("Own", &[conifer.into()]);
        device.import(conifer, "mine", "e");
        device.import("icons:hill", "rock", "g");
        device.open(&second);
        assert!(device.db.get(&bare).unwrap().rules.is_none(), "keeping the record changes nothing in the library");
        let saved = device.save();
        assert_eq!(saved["slots"].as_array().unwrap().len(), 2);
        assert_eq!(items(slot(&saved, "Hill")), ["rock"], "what the device has a picture for is written, as it always was");
        assert_eq!(items(&saved["slots"][1]), ["mine", "tree1"]);
        assert_eq!(saved["collections"], json!({"Own": [conifer]}));
        // The user makes a slot and two collections, one of a slot that was here before, and tags the first project's.
        device.db.add_custom_slot("Mine", Some("Trees"));
        device.db.collections.add("Later", std::slice::from_ref(&bare));
        device.db.collections.add("Peaks", &["icons:mountain".into()]);
        device.db.slot_meta_mut(OAK).unwrap().tags.push("mine now".into());
        let saved = device.save();
        assert_eq!(slot(&saved, "Mine")["set"], "Trees");
        assert_eq!(slot(&saved, "Oak")["meta"]["tags"], json!(["leaf", "mine now"]));
        assert_eq!((&saved["collections"]["Later"], &slot(&saved, "Bare")["id"]), (&json!([bare]), &json!("bare")));
        assert_eq!(saved["collections"]["Peaks"], json!(["icons:mountain"]), "also of a slot with nothing to write");
    }

    /// Protects: what the user deletes is not brought back by the record (a picture, a built-in slot's contents, a slot, all of
    /// it), and a slot the user renames is one slot in the file, under its new name, with the missing pictures' records.
    #[test]
    fn what_the_user_deletes_or_renames_stays_so() {
        let mut device = Device::new();
        device.db.add_custom_slot("Oak", Some("Trees"));
        device.import(OAK, "oak1", "a");
        device.open(&project());
        device.db.remove_item(OAK, 0);
        assert_eq!(items(slot(&device.save(), "Oak")), ["oak2"]);
        let elm = device.db.rename_custom_slot(OAK, "Elm");
        device.held().renamed(OAK, &elm);
        let saved = device.save();
        assert_eq!((slot(&saved, "Oak"), items(slot(&saved, "Elm"))), (&Value::Null, vec!["oak2"]));
        assert_eq!(saved["collections"]["Green"], json!([elm]));
        device.held().deleted("icons:hill");
        assert!(items(slot(&device.save(), "Hill")).is_empty(), "its tags are the library's own, and stay");
        device.db.remove_custom_slot(&elm);
        device.held().deleted(&elm);
        let saved = device.save();
        assert_eq!((slot(&saved, "Elm"), &saved["collections"]), (&Value::Null, &json!({})));

        device.open(&project());
        assert_eq!(device.save()["slots"].as_array().unwrap().len(), 2);
        device.db.clear();
        device.held().cleared();
        let saved = device.save();
        assert_eq!((&saved["slots"], &saved["pack"]["name"]), (&json!([]), &json!("Maker's pack")));
    }

    /// Protects: what this build does not know, at every level of the record, is still there after a save that also changes
    /// something; so is a second record of one slot, a clear does not take away what it could not show, and a document of another
    /// shape is written back as it was.
    #[test]
    fn what_this_build_does_not_know_is_kept() {
        let mut text: Value = serde_json::from_str(&project()).unwrap();
        text["later"] = json!({"a": 1});
        text["pack"]["site"] = json!("x");
        text["collections"]["Spans"] = json!(["bridges:stone"]);
        for s in text["slots"].as_array_mut().unwrap() {
            s["shadow"] = json!(true);
            s["items"][0]["tint"] = json!("#123456");
        }
        let mut twin = slot(&text, "Oak").clone();
        twin["meta"]["notes"] = json!("second");
        let foreign = json!({"fam": "bridges", "id": "stone", "items": [{"img": 9, "name": "b"}]});
        let reshaped = json!({"fam": "icons", "id": "mountain", "items": {"img": 10}});
        text["slots"].as_array_mut().unwrap().extend([foreign, reshaped, twin]);

        let mut device = maker();
        device.open(&text.to_string());
        device.db.pack.author = "Me".into();
        let (mut saved, mut want) = (device.save(), text.clone());
        want["pack"]["author"] = json!("Me");
        for record in [&mut saved, &mut want] {
            // The numbers are dealt anew, over the records that have one.
            let slots = record["slots"].as_array_mut().unwrap();
            slots.iter_mut().filter_map(|s| s["items"].as_array_mut()).flatten().for_each(|i| i["img"] = json!(0));
        }
        assert_eq!(saved, want);
        device.db.clear();
        device.held().cleared();
        assert_eq!(device.save()["slots"].as_array().unwrap().len(), 3, "those this build had no place for");

        device.import("icons:hill", "mine", "f");
        for odd in [r#"{"version":9,"slots":{"oak":[]}}"#, "[]"] {
            device.hold(odd, BTreeMap::new());
            assert_eq!(device.text(), odd);
        }
    }

    /// Protects: an embedded picture that is not in the library is handed back with its record, by its key and not by its name;
    /// one that is there is not, and neither is one whose slot the user deleted.
    #[test]
    fn an_embedded_picture_that_is_not_here_is_kept() {
        let mut text: Value = serde_json::from_str(&project()).unwrap();
        for (s, i, key) in [(0, 0, "x"), (1, 0, "a"), (1, 1, "y")] {
            text["slots"][s]["items"][i]["h"] = json!(key);
        }
        text["slots"].as_array_mut().unwrap().push(json!({"fam": "bridges", "id": "stone", "items": [{"h": "w", "img": 9}]}));
        let mut device = maker();
        device.open_with(&text.to_string(), ["w", "x", "a", "y", "z"].map(|k| (k.to_string(), k.as_bytes().to_vec())).into());
        assert_eq!(device.held().art().into_keys().collect::<Vec<_>>(), ["w", "x", "y"], "the device's hill1 and oak2 are other pictures");
        let saved = device.save();
        assert_eq!(items(slot(&saved, "Oak")), ["oak1", "oak2", "oak2"]);
        let keys: Vec<_> = slot(&saved, "Oak")["items"].as_array().unwrap().iter().map(|i| i["h"].as_str()).collect();
        assert_eq!(keys, [None, None, Some("y")], "only an item whose picture is in the file names it");
        device.held().deleted(OAK);
        assert_eq!(device.held().art().into_keys().collect::<Vec<_>>(), ["w", "x"]);
    }
}
