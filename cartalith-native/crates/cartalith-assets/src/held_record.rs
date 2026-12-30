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
//! * a slot, a rule, a tag, a pack field, a picture's name and slot are what the project said, unless the user changed them since
//!   the open; a picture that stands in another slot by then is also where the library has it once the user changed that slot;
//! * what this build does not know (a field, a kind of slot) stays, and a document it cannot read is written back as it was;
//! * what the user deletes stays deleted, and a renamed slot takes its record with it;
//! * a slot of the device's library that holds no picture, that the project does not know and that nobody touched is left out:
//!   until 2026-12-30 an open left its project's empty slots in the device's library for good (now it only lends them,
//!   `AssetDB::own`), and they are not the next project's.
//!
//! **One picture is one record.** Each picture of the project is looked for in the library once, at the open, and what is not
//! there once more whenever a picture comes in ([`HeldRecord::arrived`]). What is found stays found: from then on the library's
//! picture is the project's, followed by its hash through a rename and a move, and when it is gone the user deleted it. A record
//! tells a picture by its key only when the file embeds it, and by nothing but its name and slot when not, so the library
//! remembers what each of its pictures was called before (`LibraryItem::former`). A picture that this cannot find either (called
//! otherwise on another device, or renamed by a build before 2026-12-30) counts as missing: its record stays beside the library's
//! own, once. The other way round, another picture of the device that has or had that name in that slot is taken for the project's
//! missing one, and then the record follows it; without a key nothing tells the two apart.
//!
//! It must never put any of this into the device's library or its store: a [`HeldRecord`] stands beside the [`AssetDB`] and only
//! reads it. Nor may it outlive its project: `WorldGen::load_save` and `absorb` (every new world, an import too) replace it, and only
//! a Generate that keeps the user's data carries it over (`regen_bridge.rs`).
//!
//! Numbers come back as the file had them: this crate asks `serde_json` for correctly rounded floats.

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};

use serde_json::Value;

use crate::library::{AssetDB, LibraryItem, SlotRecord, make_uid, parse_library_json};
use crate::{Family, slug_id};

/// The key of the picture behind item `index` of the slot `uid`, by which a record names an embedded picture (`"h"`); `None` when
/// there is no picture. The library's model holds none itself, so whoever has them lends this.
pub type PictureKey<'a> = &'a dyn Fn(&str, usize) -> Option<String>;

/// The record of a project whose file holds none, and of a world that came from no file.
const NONE: &str = "{}";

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
    /// The pictures those slots name, in the record's order.
    items: Vec<HeldItem>,
    /// The project's slots this build has no place for: another version's, or a second record of one slot.
    unplaced: Vec<Value>,
    /// The library's slots that the project does not know, as they were right after the open ([`unnumbered`]).
    strangers: HashMap<String, Value>,
    /// The embedded pictures that did not go into the library (refused, or the device's own pin stands there), by key.
    art: BTreeMap<String, Vec<u8>>,
}

/// One slot of the project's record beside the same slot of the library, both without their items.
#[derive(Debug, Clone, PartialEq)]
struct HeldSlot {
    /// The project's record of it.
    was: Value,
    /// The library's right after the open.
    base: Value,
}

/// One picture of the project's record.
#[derive(Debug, Clone, PartialEq)]
struct HeldItem {
    /// The project's record of it.
    was: Value,
    /// The slot the project has it in.
    uid: String,
    /// The library's picture that it is, once one was found; `None` as long as it is not on this device.
    here: Option<Here>,
}

/// The library's picture that an item of the project is.
#[derive(Debug, Clone, PartialEq)]
struct Here {
    /// The slot of the library it stands in: another one than the project's when it was moved while the project was closed.
    uid: String,
    /// Its hash.
    hash: String,
    /// The library's record of it right after the open ([`unnumbered`]); `Null` for one that came in later.
    base: Value,
}

/// Takes the list `key` out of the object `v`; empty when there is none.
fn take(v: &mut Value, key: &str) -> Vec<Value> {
    match v.as_object_mut().and_then(|o| o.remove(key)) {
        Some(Value::Array(list)) => list,
        _ => Vec::new(),
    }
}

/// The record `v` of an item, or of a slot with its items, without the numbers (`img`): they follow from what stands before it in
/// the document, so they say nothing about the item.
fn unnumbered(mut v: Value) -> Value {
    if let Some(o) = v.as_object_mut() {
        o.remove("img");
        for item in o.get_mut("items").and_then(Value::as_array_mut).into_iter().flatten() {
            *item = unnumbered(item.take());
        }
    }
    v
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

/// The names of the collections in `all`, the `collections` of a record, that list the slot `uid`.
fn collections_of<'a>(all: &'a Value, uid: &str) -> HashSet<&'a str> {
    let all = all.as_object().into_iter().flatten();
    all.filter(|(_, uids)| uids.as_array().is_some_and(|uids| uids.iter().any(|u| u == uid))).map(|(name, _)| name.as_str()).collect()
}

/// Whether `it` once stood in the slot `uid` under the name `name`: a record that says so is found again on this device.
fn known(it: &LibraryItem, uid: &str, name: &Value) -> bool {
    it.former.iter().any(|(slot, called)| slot == uid && name == called.as_str())
}

impl HeldItem {
    /// Whether it is the picture at `index` of the library's slot `uid`: by its key where the record has one, else by its name,
    /// which is all the record says of a picture that was not embedded.
    fn is(&self, db: &AssetDB, key_of: PictureKey, uid: &str, index: usize) -> bool {
        self.uid == uid
            && match self.was.get("h").and_then(Value::as_str) {
                Some(key) => key_of(uid, index).is_some_and(|k| k == key),
                None => self.was.get("name").and_then(Value::as_str) == db.items(uid).get(index).map(|it| it.name.as_str()),
            }
    }

    /// How many changes of its name or slot ago the picture at `index` of the library's slot `uid` was this one: 0 when it is it now
    /// ([`Self::is`]), `None` when it never was. An item with a key is never looked for by a name.
    fn ago(&self, db: &AssetDB, key_of: PictureKey, uid: &str, index: usize) -> Option<usize> {
        if self.is(db, key_of, uid, index) {
            return Some(0);
        }
        let name = self.was.get("name").and_then(Value::as_str).filter(|_| self.was.get("h").is_none())?;
        let latest_first = db.items(uid).get(index)?.former.iter().rev();
        latest_first.into_iter().position(|(slot, called)| *slot == self.uid && called == name).map(|n| n + 1)
    }

    /// Whether it is the picture `hash` of the library's slot `uid`.
    fn stands(&self, uid: &str, hash: &str) -> bool {
        self.here.as_ref().is_some_and(|h| h.uid == uid && h.hash == hash)
    }

    /// The record of it for a save; `it` is the library's picture, which stands at `here`, and `now` the library's record of it.
    fn merged(&self, here: &Here, it: &LibraryItem, now: Value) -> Value {
        let mut was = self.was.clone();
        if let Some(fields) = was.as_object_mut() {
            fields.remove("h"); // whether a picture is embedded is for the save that is being written to say
        }
        let mut rec = keep(&was, &here.base, now);
        // The project's name for it, but only where the next open finds the picture by it: the library's own when it never had
        // that name in this slot (it was renamed before the open and moved after it).
        if rec["h"].is_null() && !known(it, &here.uid, &rec["name"]) {
            rec["name"] = it.name.as_str().into();
        }
        rec
    }
}

impl HeldRecord {
    /// Keeps `text`, the `library/assets.json` of the project being opened (empty when it has none, and for a new world). Call it
    /// once the record is merged into the library `db` and `art`, the pictures the file embeds, are restored: what is not in the
    /// library by then is not on this device. Changes nothing in `db`.
    pub fn new(text: &str, mut art: BTreeMap<String, Vec<u8>>, db: &AssetDB, key_of: PictureKey) -> Self {
        let text = if text.is_empty() { NONE } else { text };
        let mut held = HeldRecord { text: text.to_string(), ..HeldRecord::default() };
        let (Ok(_), Ok(mut was @ Value::Object(_))) = (parse_library_json(text.as_bytes()), serde_json::from_str(text)) else { return held };
        // Of a copy: writing the record out gives a custom slot without a rule its default one, and this must change nothing.
        let mut base = serde_json::to_value(db.clone().to_library_file()).unwrap_or_default();
        let mut library: HashMap<String, Value> = take(&mut base, "slots").into_iter().filter_map(|r| Some((uid_of(&r)?, r))).collect();
        // The library's pictures that are none of the project's yet: slot, place in it, record.
        let mut free: Vec<(String, usize, Value)> = Vec::new();
        for uid in db.uids_in_order() {
            let items = library.get(&uid).and_then(|r| r["items"].as_array()).into_iter().flatten();
            free.extend(items.enumerate().map(|(i, item)| (uid.clone(), i, unnumbered(item.clone()))));
        }
        for mut rec in take(&mut was, "slots") {
            let known_shape = rec.get("items").is_none_or(Value::is_array);
            match uid_of(&rec) {
                Some(uid) if known_shape && db.get(&uid).is_some() && !held.slots.contains_key(&uid) => {
                    let mut base = library.remove(&uid).unwrap_or_else(|| blank(db, &uid));
                    take(&mut base, "items");
                    held.items.extend(take(&mut rec, "items").into_iter().map(|was| HeldItem { was, uid: uid.clone(), here: None }));
                    held.slots.insert(uid, HeldSlot { was: rec, base });
                }
                _ => held.unplaced.push(rec),
            }
        }
        // A key is worked out from the pixels, so once for a picture.
        let keys = RefCell::new(HashMap::new());
        let key_of = |uid: &str, i: usize| -> Option<String> { keys.borrow_mut().entry((uid.to_string(), i)).or_insert_with(|| key_of(uid, i)).clone() };
        // What is called so now goes first, then what was so latest: a name can have gone from one picture to another.
        let mut pairs = Vec::new();
        for (n, item) in held.items.iter().enumerate() {
            pairs.extend(free.iter().enumerate().filter_map(|(f, (uid, i, _))| Some((item.ago(db, &key_of, uid, *i)?, n, f))));
        }
        pairs.sort_unstable();
        let mut free: Vec<_> = free.into_iter().map(Some).collect();
        for (_, n, f) in pairs {
            if held.items[n].here.is_none()
                && let Some((uid, i, base)) = free[f].take()
            {
                held.items[n].here = Some(Here { hash: db.items(&uid)[i].hash.clone(), uid, base });
            }
        }
        held.strangers = library.into_iter().map(|(uid, rec)| (uid, unnumbered(rec))).collect();
        art.retain(|key, _| held.absent().any(|item| item["h"] == key.as_str()));
        (held.was, held.base, held.art) = (was, base, art);
        held
    }

    /// Whether the file's document is one this build cannot read. It is then written back as it was, and what the user adds to
    /// the library has no record in the project.
    pub fn unreadable(&self) -> bool {
        self.was.is_null()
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
        self.items.iter().filter(|item| item.here.is_none()).map(|item| &item.was).chain(unplaced)
    }

    /// Whether the project names a picture for the slot `uid` that does not stand in it.
    pub fn misses_one_in(&self, uid: &str) -> bool {
        self.items.iter().any(|item| item.uid == uid && item.here.as_ref().is_none_or(|h| h.uid != uid))
    }

    /// A picture came into the library, at `index` of the slot `uid`. When the project names one for this slot that is not here,
    /// by its key or by its name, that is this one from now on, whatever the user does with it next.
    pub fn arrived(&mut self, db: &AssetDB, key_of: PictureKey, uid: &str, index: usize) {
        let Some(hash) = db.items(uid).get(index).map(|it| it.hash.clone()) else { return };
        let copies = db.items(uid).iter().filter(|it| it.hash == hash).count();
        if self.items.iter().filter(|item| item.stands(uid, &hash)).count() >= copies {
            return; // the user took this very picture out and puts it back: it is the item it was
        }
        if let Some(item) = self.items.iter_mut().find(|item| item.here.is_none() && item.is(db, key_of, uid, index)) {
            item.here = Some(Here { uid: uid.to_string(), hash, base: Value::Null });
        }
    }

    /// The user moved a picture from the slot `from` to `to`, where it is at `index` now: the project has it there too.
    pub fn moved(&mut self, db: &AssetDB, key_of: PictureKey, from: &str, to: &str, index: usize) {
        let Some(hash) = db.items(to).get(index).map(|it| it.hash.clone()) else { return };
        match self.beyond(db, from, &hash) {
            Some(item) => (item.uid, item.here.as_mut().unwrap().uid) = (to.to_string(), to.to_string()),
            None => self.arrived(db, key_of, to, index),
        }
    }

    /// The app took back a picture it had made itself (the Undo of a REFINE verb), `hash` in the slot `uid`: a missing one that it
    /// had been taken for ([`Self::arrived`]) is missing again.
    pub fn undone(&mut self, db: &AssetDB, uid: &str, hash: &str) {
        if let Some(item) = self.beyond(db, uid, hash).filter(|item| item.here.as_ref().is_some_and(|h| h.base.is_null())) {
            item.here = None;
        }
    }

    /// An item of the project that is the picture `hash` of the slot `uid`, when the slot has fewer of them left than items.
    fn beyond(&mut self, db: &AssetDB, uid: &str, hash: &str) -> Option<&mut HeldItem> {
        let left = db.items(uid).iter().filter(|it| it.hash == hash).count();
        self.items.iter_mut().filter(|item| item.stands(uid, hash)).nth(left)
    }

    /// The user renamed the custom slot `old`, which is `new` now.
    pub fn renamed(&mut self, old: &str, new: &str) {
        if let Some(slot) = self.slots.remove(old) {
            self.slots.insert(new.to_string(), slot);
        }
        let uids = self.items.iter_mut().flat_map(|item| [Some(&mut item.uid), item.here.as_mut().map(|h| &mut h.uid)]).flatten();
        uids.filter(|uid| *uid == old).for_each(|uid| *uid = new.to_string());
    }

    /// The user deleted the slot `uid`, or everything in it.
    pub fn deleted(&mut self, uid: &str) {
        self.slots.remove(uid);
        self.items.retain(|item| item.uid != uid);
    }

    /// The user cleared the library. What this build cannot show the user, it does not take for deleted.
    pub fn cleared(&mut self) {
        self.slots.clear();
        self.items.clear();
    }

    /// The whole record for a save; `now` is the library's own.
    fn merged(&self, db: &AssetDB, mut now: Value) -> Value {
        let mut library: HashMap<String, Value> = take(&mut now, "slots").into_iter().filter_map(|r| Some((uid_of(&r)?, r))).collect();
        // A collection the user made or changed since the open is the user's doing, and so are the slots in it.
        let (was, base) = (&self.was["collections"], &self.base["collections"]);
        let all = now["collections"].as_object().into_iter().flatten().filter(|(name, uids)| base.get(name) != Some(uids));
        let collected: HashSet<String> = all.filter_map(|(_, uids)| uids.as_array()).flatten().filter_map(Value::as_str).map(str::to_string).collect();
        // Whether the user changed the slot `uid` itself since the open, whatever it holds: its name, tags, rule or collections.
        let bare = |rec: &Value| {
            let mut rec = rec.clone();
            take(&mut rec, "items");
            rec
        };
        let changed = |uid: &str| {
            let at_open = self.slots.get(uid).map(|slot| slot.base.clone()).or_else(|| self.strangers.get(uid).map(bare));
            library.get(uid).map(bare) != at_open || collections_of(&now["collections"], uid) != collections_of(base, uid)
        };
        // What to write for a picture of the library that is one of the project's: nothing where the project's own record, in the
        // project's own slot, stays (`own`). That is so for one that is not here, and for a picture that stands in another slot
        // since before the open, that is still found by that record, and of which nobody touched the picture or that slot. An item
        // whose picture is gone was deleted by the user, and is in neither.
        let uids = db.uids_in_order();
        let mut own: HashMap<&str, Vec<Value>> = HashMap::new();
        let mut of: HashMap<(&str, usize), Option<Value>> = HashMap::new();
        for item in &self.items {
            let Some(here) = &item.here else {
                own.entry(&item.uid).or_default().push(item.was.clone());
                continue;
            };
            let there = db.items(&here.uid).iter().enumerate();
            let Some((i, it)) = there.into_iter().find(|(i, it)| it.hash == here.hash && !of.contains_key(&(here.uid.as_str(), *i))) else { continue };
            let now = library.get(&here.uid).map(|rec| rec["items"][i].clone()).unwrap_or_default();
            let stays = here.uid != item.uid && unnumbered(now.clone()) == here.base && known(it, &item.uid, &item.was["name"]) && !changed(&here.uid);
            if stays {
                own.entry(&item.uid).or_default().push(item.was.clone());
            }
            of.insert((&here.uid, i), (!stays).then(|| item.merged(here, it, now)));
        }
        let mut slots = Vec::new();
        let mut written = HashSet::new();
        for uid in &uids {
            let (held, rec) = (self.slots.get(uid), library.remove(uid));
            if held.is_none() && rec.is_none() {
                continue;
            }
            let mut rec = rec.unwrap_or_else(|| blank(db, uid));
            let touched = collected.contains(uid) || self.strangers.get(uid) != Some(&unnumbered(rec.clone()));
            let mut items = Vec::new();
            for (i, item) in take(&mut rec, "items").into_iter().enumerate() {
                items.extend(of.remove(&(uid.as_str(), i)).unwrap_or(Some(item)));
            }
            items.extend(own.remove(uid.as_str()).unwrap_or_default());
            if items.is_empty() && !touched {
                continue; // a slot of the project is none of the strangers, so it is not left out here
            }
            if let Some(held) = held {
                rec = keep(&held.was, &held.base, rec);
            }
            rec["items"] = items.into();
            slots.push(rec);
            written.insert(uid.as_str());
        }
        slots.extend(self.unplaced.iter().cloned());
        // `img` only tells the items of one document apart (`world_art::restore_art`), so it is dealt anew over all of them.
        let items = slots.iter_mut().filter_map(|s| s.get_mut("items")?.as_array_mut()).flatten();
        for (n, img) in items.filter_map(|item| item.get_mut("img")).enumerate() {
            *img = n.into();
        }
        if let Some(all) = now.get_mut("collections").and_then(Value::as_object_mut) {
            // The rule for a slot the project does not know, for a collection: of one nobody touched, what is written.
            all.retain(|name, uids| {
                if was.get(name).is_some() || base.get(name) != Some(&*uids) {
                    return true;
                }
                let Some(list) = uids.as_array_mut() else { return false };
                list.retain(|uid| uid.as_str().is_some_and(|uid| written.contains(uid)));
                !list.is_empty()
            });
        }
        let mut out = keep(&self.was, &self.base, now);
        out["slots"] = slots.into();
        out
    }
}

/// The `library/assets.json` a save writes, or `""` for none. `now` is the record of the library `db` as it stands, with the keys
/// of the pictures this save embeds, and `own` the text of it; `held` is the open project's, `None` before the first world. See the
/// module's own text for what goes into it. A project whose record the library already says in full gets `own`, byte for byte, and
/// one of which nothing is here gets its own text back.
pub fn document(held: Option<&HeldRecord>, db: &AssetDB, now: &Value, own: String) -> String {
    if held.is_none_or(|h| h.text == NONE) && db.total_items() == 0 {
        return String::new(); // the reference writes no record of a library without a picture
    }
    let Some(held) = held else { return own };
    if held.unreadable() {
        return held.text.clone();
    }
    let merged = held.merged(db, now.clone());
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
            self.tell(|held, db, key_of| held.arrived(db, key_of, uid, db.items(uid).len() - 1));
        }

        /// Tells the open project's record of a change, as `AssetLibrarySession::tell_held` does.
        fn tell(&mut self, change: impl FnOnce(&mut HeldRecord, &AssetDB, PictureKey)) {
            if let Some(held) = &mut self.held {
                change(held, &self.db, &|uid, i| self.db.items(uid).get(i).map(|it| it.hash.clone()));
            }
        }

        /// A new name for one picture (the app's Batch rename does all of a slot).
        fn rename(&mut self, uid: &str, i: usize, name: &str) {
            let item = self.db.item_mut(uid, i).unwrap();
            item.remember(uid);
            item.name = name.into();
        }

        /// Moves one picture to the end of another slot, as `AssetLibrarySession::move_item` does.
        fn move_to(&mut self, from: &str, i: usize, to: &str) {
            let mut item = self.db.remove_item(from, i).unwrap();
            item.remember(from);
            assert!(self.db.add_item(to, item));
            self.tell(|held, db, key_of| held.moved(db, key_of, from, to, db.items(to).len() - 1));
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
            document(self.held.as_ref(), &self.db, &now, own)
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

        // One of that name in another slot, now or before, is another picture.
        for name in ["oak2", "peak"] {
            device.import("icons:mountain", "oak2", "z");
            device.rename("icons:mountain", 0, name);
            device.open(&project());
            let saved = device.save();
            assert_eq!((items(slot(&saved, "Oak")), items(slot(&saved, "Mountain"))), (vec!["oak1", "oak2"], vec![name]));
            device.db.remove_item("icons:mountain", 0);
        }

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
        device.rename(OAK, 1, "old oak");
        device.db.pack.author = "Me".into();
        let mut want: Value = serde_json::from_str(&project()).unwrap();
        let of = want["slots"].as_array().unwrap().iter().position(|s| s["name"] == "Oak").unwrap();
        want["slots"][of]["meta"]["tags"] = json!([]);
        want["slots"][of]["items"][1]["name"] = json!("old oak");
        want["pack"]["author"] = json!("Me");
        assert_eq!(device.save(), want);

        // Also in a slot that the user renames: only its name is the user's.
        let mut device = device_with(0.125);
        device.db.item_mut(OAK, 1).unwrap().transform.scale = 3.0;
        device.open(&project());
        let elm = device.db.rename_custom_slot(OAK, "Elm");
        device.held().renamed(OAK, &elm);
        assert_eq!(slot(&device.save(), "Elm")["items"][1]["t"]["scale"], 1.75);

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

    /// Protects: what an open before 2026-12-30 left in the device's library (a project's empty slots, its collection) is not written into the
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
        for no_record in [NONE, ""] {
            device.open(NONE);
            device.hold(no_record, BTreeMap::new());
            assert_eq!(device.text(), "", "a file without a record, and a new world");
        }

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
        // A new world on this device: its pictures, and nothing of the slots and the collection the two projects left.
        device.db.collections.add("Green", &["icons:hill".into()]);
        device.hold("", BTreeMap::new());
        let new = device.save();
        assert_eq!(new["slots"].as_array().unwrap().iter().map(items).collect::<Vec<_>>(), [vec!["rock"], vec!["mine"]]);
        assert_eq!(new["collections"], json!({"Own": [conifer], "Green": ["icons:hill"]}), "of the first project's own, what is in the file");
        device.open(&second);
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
        let mut text: Value = serde_json::from_str(&project()).unwrap();
        let of = text["slots"].as_array().unwrap().iter().position(|s| s["name"] == "Oak").unwrap();
        text["slots"][of]["shadow"] = json!(true);
        device.open(&text.to_string());
        device.db.remove_item(OAK, 0);
        assert_eq!(items(slot(&device.save(), "Oak")), ["oak2"]);
        let elm = device.db.rename_custom_slot(OAK, "Elm");
        device.held().renamed(OAK, &elm);
        let saved = device.save();
        assert_eq!((slot(&saved, "Oak"), items(slot(&saved, "Elm"))), (&Value::Null, vec!["oak2"]));
        assert_eq!(slot(&saved, "Elm")["shadow"], true, "what this build does not know of the slot goes along");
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
        device.import("icons:hill", "mine", "f");
        assert_eq!(items(slot(&device.save(), "Hill")), ["mine"], "the cleared slot's missing picture does not come back with it");
    }

    /// Protects: once the user brings a missing picture back it is the project's again for good: what is done to it next (deleted,
    /// replaced, renamed, moved) is what the file says, at every later save, and its old record is not written beside it. Told by its
    /// name, and by its key where the record has one; a second copy is a second picture, and one that is taken out and put back is
    /// the same.
    #[test]
    fn a_picture_that_came_back_is_the_users_to_change() {
        let hill = "icons:hill";
        let keyed = {
            let mut text: Value = serde_json::from_str(&project()).unwrap();
            text["slots"][0]["items"][0]["h"] = json!("c");
            text["slots"][0]["items"][0]["tint"] = json!("later");
            text.to_string()
        };
        for (project, name) in [(project(), "hill1"), (keyed, "found")] {
            let back = || {
                let mut device = Device::new();
                device.open(&project);
                device.import(hill, name, "c");
                device
            };
            let after = |mut device: Device, on_hill: &[&str], on_mountain: &[&str]| {
                for _ in 0..2 {
                    let saved = device.save();
                    assert_eq!(items(slot(&saved, "Hill")), on_hill);
                    assert_eq!(slot(&saved, "Mountain")["items"].as_array().map_or(vec![], |_| items(slot(&saved, "Mountain"))), on_mountain);
                    assert_eq!(items(slot(&saved, "Oak")), ["oak1", "oak2"], "what is still missing stays");
                    device.open(&saved.to_string());
                }
            };
            after(back(), &[name], &[]);
            let mut device = back();
            device.db.remove_item(hill, 0);
            after(device, &[], &[]);
            let mut device = back();
            device.import(hill, "better", "z");
            device.db.remove_item(hill, 0);
            after(device, &["better"], &[]);
            let mut device = back();
            device.rename(hill, 0, "Village");
            after(device, &["Village"], &[]);
            let mut device = back();
            device.move_to(hill, 0, "icons:mountain");
            after(device, &[], &[name]);
            let mut device = back();
            device.move_to(hill, 0, "icons:mountain");
            device.rename("icons:mountain", 0, "peak");
            device.move_to("icons:mountain", 0, hill);
            after(device, &["peak"], &[]);
            let mut device = back();
            device.import(hill, name, "c");
            after(device, &[name, name], &[]);
            let mut device = back();
            device.db.remove_item(hill, 0);
            device.import(hill, "again", "c");
            after(device, &["again"], &[]);
        }
        // Moved into the slot the project has it in, it came back too; its unknown fields go where it goes.
        let mut device = Device::new();
        device.open(&project());
        device.import("icons:mountain", "hill1", "c");
        device.move_to("icons:mountain", 0, hill);
        assert_eq!(items(slot(&device.save(), "Hill")), ["hill1"]);
        // What this build does not know of an item goes where the user moves its picture.
        let mut text: Value = serde_json::from_str(&project()).unwrap();
        text["slots"][0]["items"][0]["tint"] = json!("later");
        device.open(&text.to_string());
        device.move_to(hill, 0, "icons:mountain");
        assert_eq!(slot(&device.save(), "Mountain")["items"][0]["tint"], "later");
    }

    /// Protects: a picture put back when the project names two of one name: the one that was here is itself again, and the record of
    /// the other, which never was, stays.
    #[test]
    fn a_picture_put_back_is_not_taken_for_a_missing_one() {
        let mut text: Value = serde_json::from_str(&project()).unwrap();
        let twin = text["slots"][0]["items"][0].clone();
        text["slots"][0]["items"].as_array_mut().unwrap().push(twin);
        let mut device = Device::new();
        device.import("icons:hill", "hill1", "c");
        device.open(&text.to_string());
        device.db.remove_item("icons:hill", 0);
        device.import("icons:hill", "hill1", "c");
        assert_eq!(items(slot(&device.save(), "Hill")), ["hill1", "hill1"]);
        device.import("icons:hill", "hill1", "z");
        assert_eq!(items(slot(&device.save(), "Hill")), ["hill1", "hill1"], "and this one is the other");

        // The same picture twice in the project, one of them here: the second copy that comes in is the second record.
        let mut device = Device::new();
        device.import("icons:hill", "hill1", "c");
        device.open(&text.to_string());
        device.import("icons:hill", "hill1", "c");
        assert_eq!(items(slot(&device.save(), "Hill")), ["hill1", "hill1"]);

        // One picture twice: each has a record of its own, and a copy that is moved takes the last one's.
        let mut device = Device::new();
        for (n, tint) in ["first", "second"].iter().enumerate() {
            text["slots"][0]["items"][n]["tint"] = json!(tint);
            device.import("icons:hill", "hill1", "c");
        }
        device.open(&text.to_string());
        let tint = |saved: &Value, name: &str, n: usize| slot(saved, name)["items"][n]["tint"].clone();
        let saved = device.save();
        assert_eq!((tint(&saved, "Hill", 0), tint(&saved, "Hill", 1)), (json!("first"), json!("second")));
        device.move_to("icons:hill", 0, "icons:mountain");
        let saved = device.save();
        assert_eq!((tint(&saved, "Hill", 0), tint(&saved, "Mountain", 0)), (json!("first"), json!("second")));
    }

    /// Protects: a picture this device calls otherwise than the project does. When the file embeds it, its key finds it again, and
    /// the project's name stays; when not, the name is all there is, so the library's is written, which the next open looks for.
    #[test]
    fn a_name_the_picture_never_had_here_needs_the_key() {
        let mut text: Value = serde_json::from_str(&project()).unwrap();
        text["slots"][0]["items"][0]["h"] = json!("c");
        let mut device = Device::new();
        device.import("icons:hill", "other", "c");
        device.open(&text.to_string());
        assert_eq!(items(slot(&device.save(), "Hill")), ["other"]);
        let mut now = serde_json::to_value(device.db.to_library_file()).unwrap();
        let own = device.own();
        now["slots"][0]["items"][0]["h"] = json!("c");
        let saved: Value = serde_json::from_str(&document(device.held.as_ref(), &device.db, &now, own)).unwrap();
        assert_eq!((items(slot(&saved, "Hill")), &slot(&saved, "Hill")["items"][0]["h"]), (vec!["hill1"], &json!("c")));
        // Two of one slot, each by its own key.
        for (n, key) in ["a", "b"].iter().enumerate() {
            text["slots"][1]["items"][n]["h"] = json!(key);
        }
        let mut device = maker();
        device.open(&text.to_string());
        assert_eq!(items(slot(&device.save(), "Oak")), ["oak1", "oak2"]);
    }

    /// Protects: the Undo of a verb that made a variant leaves the project as it was before the verb: a missing picture the variant
    /// had been taken for is missing again, once the last copy of it is undone; one that was here at the open and is taken out is not.
    #[test]
    fn an_undone_variant_leaves_the_missing_record() {
        let mut device = Device::new();
        device.db.add_custom_slot("Oak", Some("Trees"));
        device.import(OAK, "oak1", "a");
        device.open(&project());
        let undo = |device: &mut Device, i: usize| {
            let hash = device.db.remove_item(OAK, i).unwrap().hash;
            device.tell(|held, db, _| held.undone(db, OAK, &hash));
        };
        device.import(OAK, "oak2", "b");
        device.import(OAK, "oak2", "b");
        undo(&mut device, 2);
        device.db.item_mut(OAK, 1).unwrap().transform.scale = 0.5;
        let saved = device.save();
        assert_eq!(items(slot(&saved, "Oak")), ["oak1", "oak2"]);
        assert_eq!(slot(&saved, "Oak")["items"][1]["t"]["scale"], 0.5, "the first copy is still the project's");
        undo(&mut device, 1);
        let saved = device.save();
        assert_eq!((items(slot(&saved, "Oak")), &slot(&saved, "Oak")["items"][1]["t"]["scale"]), (vec!["oak1", "oak2"], &json!(1.75)));
        undo(&mut device, 0);
        assert_eq!(items(slot(&device.save(), "Oak")), ["oak2"]);
    }

    /// Protects: pictures renamed, moved or refiled under another slot name while the project was closed are still its pictures:
    /// the file does not grow, and it says what the project said until the user touches one; then it says that, once.
    #[test]
    fn a_picture_changed_while_the_project_was_closed_is_one_record() {
        let mut device = maker();
        let mut text = project();
        let project: Value = serde_json::from_str(&text).unwrap();
        for round in 0..3 {
            device.hold("", BTreeMap::new());
            for (uid, i) in [(OAK, 0), (OAK, 1), ("icons:hill", 0)] {
                device.rename(uid, i, &format!("name {round} {i}"));
            }
            device.open(&text);
            text = device.text();
            assert_eq!(serde_json::from_str::<Value>(&text).unwrap(), project);
        }
        let grove = device.db.rename_custom_slot(OAK, "Grove");
        device.move_to("icons:hill", 0, "icons:mountain");
        device.open(&text);
        assert!(device.db.items(OAK).is_empty() && device.db.items("icons:hill").is_empty());
        assert_eq!(device.save(), project, "each picture where the project has it, and no slot it does not know");

        // Another picture of the device in such a slot is written as ever, and what the user now does counts.
        device.import("icons:mountain", "mine", "m");
        let saved = device.save();
        assert_eq!((items(slot(&saved, "Hill")), items(slot(&saved, "Mountain"))), (vec!["hill1"], vec!["mine"]));
        device.db.item_mut("icons:mountain", 0).unwrap().transform.scale = 2.0;
        device.move_to(&grove, 0, "icons:mountain");
        device.db.remove_item(&grove, 0);
        let saved = device.save();
        assert_eq!((items(slot(&saved, "Hill")), items(slot(&saved, "Oak"))), (vec![], vec![]));
        let names = ["name 2 0", "mine", "name 2 0"];
        assert_eq!(items(slot(&saved, "Mountain")), names, "the library's names: the next open looks for these two in this slot");
        device.open(&saved.to_string());
        assert_eq!(items(slot(&device.save(), "Mountain")), names);
        assert!(items(slot(&saved, "Grove")).is_empty(), "a slot the user emptied is one the user touched");
    }

    /// Protects: a slot that was renamed while the project was closed and that the user then changes with it open: from then on its
    /// picture stands in it, with the slot's values, and not under the slot's old name; as long as the slot is left alone, or only
    /// another one is changed, the project's record stays.
    #[test]
    fn a_changed_slot_has_its_pictures() {
        /// What the user does with the slot, whose uid it is given.
        type Edit<'a> = &'a dyn Fn(&mut Device, &str);
        let edits: [(&str, Edit); 8] = [
            ("left alone", &|_, _| ()),
            ("another slot", &|d, _| {
                d.db.collections.add("Mine", &["icons:hill".into()]);
                d.db.collections.add("Woods", &["icons:hill".into()]);
                d.db.slot_meta_mut("icons:hill").unwrap().tags.clear();
            }),
            ("tagged", &|d, beech| d.db.slot_meta_mut(beech).unwrap().tags.push("tall".into())),
            ("collected", &|d, beech| d.db.collections.add("Mine", &[beech.into()])),
            ("collected with others", &|d, beech| d.db.collections.add("Own", &[beech.into()])),
            ("taken out of a collection", &|d, _| d.db.collections.drop_collection("Woods")),
            ("its collection renamed", &|d, beech| {
                d.db.collections.drop_collection("Woods");
                d.db.collections.add("Forests", &[beech.into()]);
            }),
            ("renamed", &|d, beech| {
                let elm = d.db.rename_custom_slot(beech, "Elm");
                d.held().renamed(beech, &elm);
            }),
        ];
        for (what, edit) in edits {
            let mut device = maker();
            let beech = device.db.rename_custom_slot(OAK, "Beech");
            device.db.collections.add("Woods", std::slice::from_ref(&beech));
            device.db.collections.add("Own", &["icons:hill".into()]);
            device.open(&project());
            edit(&mut device, &beech);
            let mut saved = device.save();
            for _ in 0..2 {
                let of = |name| slot(&saved, name)["items"].as_array().map_or(vec![], |_| items(slot(&saved, name)));
                let own = ["left alone", "another slot"].contains(&what);
                let (oak, new) = (of("Oak"), of(if what == "renamed" { "Elm" } else { "Beech" }));
                assert_eq!((oak, new), if own { (vec!["oak1", "oak2"], vec![]) } else { (vec![], vec!["oak1", "oak2"]) }, "{what}");
                device.open(&saved.to_string());
                saved = device.save();
            }
            if what == "tagged" {
                assert_eq!(slot(&saved, "Beech")["meta"]["tags"], json!(["leaf", "tall"]));
                // Deleted, it is gone, and so are its pictures: they were here.
                device.db.remove_custom_slot(&beech);
                device.held().deleted(&beech);
                assert_eq!((slot(&device.save(), "Beech"), items(slot(&device.save(), "Oak"))), (&Value::Null, vec![]));
            }
        }
        // Deleted before the project has it: the pictures the project names were these, and the user took them out.
        let mut device = maker();
        let beech = device.db.rename_custom_slot(OAK, "Beech");
        device.open(&project());
        device.db.remove_custom_slot(&beech);
        device.held().deleted(&beech);
        let saved = device.save();
        assert_eq!((slot(&saved, "Beech"), items(slot(&saved, "Oak"))), (&Value::Null, vec![]));
    }

    /// Protects: the picture that has a name now is found before one that had it once, an item with a key is not taken for a picture
    /// that only had its name, and a slot the user renames or deletes takes the pictures along that stood elsewhere.
    #[test]
    fn a_former_name_comes_after_a_present_one() {
        let mut device = Device::new();
        for (name, picture) in [("hill1", "old"), ("hill1", "c")] {
            device.import("icons:hill", name, picture);
            if picture == "old" {
                device.rename("icons:hill", 0, "before");
            }
        }
        device.open(&project());
        device.db.remove_item("icons:hill", 1);
        assert_eq!(items(slot(&device.save(), "Hill")), ["before"], "the user deleted the project's");

        let mut text: Value = serde_json::from_str(&project()).unwrap();
        text["slots"][0]["items"][0]["h"] = json!("c");
        device.open(&text.to_string());
        assert_eq!(items(slot(&device.save(), "Hill")), ["before", "hill1"]);

        let mut device = maker();
        device.move_to(OAK, 0, "icons:mountain");
        device.open(&project());
        assert!(device.held().misses_one_in(OAK));
        let saved = device.save();
        assert_eq!((items(slot(&saved, "Oak")), slot(&saved, "Mountain")), (vec!["oak2", "oak1"], &Value::Null));
        // Under the slot's new name the next open would not find it, as it never stood in a slot of that name.
        let elm = device.db.rename_custom_slot(OAK, "Elm");
        device.held().renamed(OAK, &elm);
        for _ in 0..2 {
            let saved = device.save();
            assert_eq!((items(slot(&saved, "Elm")), items(slot(&saved, "Mountain"))), (vec!["oak2"], vec!["oak1"]));
            device.open(&saved.to_string());
        }
        device.open(&project());
        device.db.remove_custom_slot(OAK);
        device.held().deleted(OAK);
        assert_eq!(items(slot(&device.save(), "Mountain")), ["oak1"], "the library has it, so it is the user's own");
    }

    /// Protects: a name that went from one picture to another. The project says `b` and `hill1`; since then the first is called
    /// `c`, and the second, which took over neither, `d`: both are found, each by what it was called last.
    #[test]
    fn a_name_two_pictures_had_goes_to_the_one_that_had_it_last() {
        let hill = "icons:hill";
        let mut device = Device::new();
        device.import(hill, "hill1", "x");
        device.rename(hill, 0, "b");
        device.import(hill, "hill1", "y");
        let project = device.text();
        device.rename(hill, 0, "c");
        device.rename(hill, 1, "d");
        device.open(&project);
        assert_eq!(device.save(), serde_json::from_str::<Value>(&project).unwrap());
        // And a name that came back is the latest one again.
        device.rename(hill, 1, "hill1");
        device.rename(hill, 1, "e");
        let former: Vec<_> = device.db.items(hill)[1].former.iter().map(|(_, name)| name.as_str()).collect();
        assert_eq!(former, ["d", "hill1"], "and stands once in the list, which must not grow with every change");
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
