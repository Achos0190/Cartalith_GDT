//! F3 / F4 (owner findings 2026-11-21) — the Godot surface for editing **generated** labels.
//!
//! Until now only hand-placed labels could be renamed, moved or removed, because every edit call addresses
//! `LabelBridge::labels` by index and a generated label lives in `LabelBridge::generated`, which a regenerate rebuilds.
//! These calls address a generated label by its [`crate::label_bridge::auto_key`] and write an *override over it*
//! (`LabelBridge::overrides`): the override replaces the generated label where it is drawn and picked, so there is never a
//! second label, and it survives a regenerate because the key is built from what the generator itself produced.
//!
//! Every write is one undo step through `anno_scope` (the override map is part of the `AnnoSnap::Labels` snapshot) and is
//! saved with the labels (`annotations/labels.json`'s `auto_overrides`).

use godot::prelude::*;

use crate::{label_bridge, variant_to_num, variant_to_string, WorldGen};

/// One generated label's state as the panel and the drag need it: `label_dict`'s fields plus `key`, `class`, `hidden`,
/// `edited` (an override exists).
fn row(key: &str, lb: &cartalith_civ::labels::MapLabel, hidden: bool, edited: bool) -> VarDictionary {
    let mut d = crate::label_dict(lb);
    d.set("key", key);
    d.set("class", lb.class.key());
    d.set("hidden", hidden);
    d.set("edited", edited);
    d
}

#[godot_api(secondary)]
impl WorldGen {
    /// Every generated label, hidden ones included, each with its `key`, `hidden` and `edited` flags. Empty before the
    /// labelling pass has run.
    #[func]
    fn auto_label_list(&self) -> Array<VarDictionary> {
        let Some(b) = self.labels.as_ref() else { return Array::new() };
        b.auto_all().map(|(k, lb, hidden)| row(&k, lb, hidden, b.edit_of(&k).is_some())).collect()
    }

    /// Ruling IF (owner, 2026-11-29: *"I want the auto placed ones to follow the same editable logic"*): every named
    /// settlement's name as its pin should draw it, one row per settlement of the last labelling run: `auto_label_get`'s
    /// shape (`key`, `text`, `x`, `y`, `size`, `size_mode`, `hidden`, `edited`, ...) plus `tid` (the settlement it names)
    /// and `anchor_x`, `anchor_y`, `base_text` (the unedited row's point and name, so the pin can tell a moved name from
    /// one left where the pin puts it, and that the row is still this settlement's). Empty before the labelling pass.
    /// `map_overlay.gd::set_settlement_names` reads it; the pin keeps its own placement, size and ink unless the user
    /// moved, resized, renamed or hid the name. Never edits anything.
    #[func]
    fn settlement_name_rows(&self) -> Array<VarDictionary> {
        let Some(b) = self.labels.as_ref() else { return Array::new() };
        let place = b.style.kind_place(label_bridge::LabelKind::Settlement);
        b.pin_names()
            .map(|(tid, key, lb, hidden, edited, base)| {
                let mut d = row(&key, lb, hidden, edited);
                d.set("tid", tid);
                d.set("anchor_x", base.x);
                d.set("anchor_y", base.y);
                d.set("base_text", base.name.as_str());
                // LM-3 (scope 4.4): the settlement category's style for the name the pin draws. Its size is the pin's own
                // (from the pin's radius) unless the user resized the name, so a style size travels as `style_size`, not
                // `size`, which the pin reads only for a resize; every other key only when a tier sets it.
                let mut rs = b.row_style(label_bridge::LabelKind::Settlement, lb, Some(base));
                if let Some(sz) = rs.size.take() {
                    d.set("style_size", sz);
                }
                super::style_api::put_row_style(&mut d, &rs, &lb.name);
                // LM-5: a fixed grid place, and a lock (the name stands where it stood when the category was locked, the
                // pin's rule for a name the user moved).
                super::style_api::put_row_place(&mut d, &place, label_bridge::LabelKind::Settlement);
                if let Some(&(x, y)) = b.style.locks.get(&key) {
                    d.set("x", x);
                    d.set("y", y);
                    d.set("locked", true);
                }
                d
            })
            .collect()
    }

    /// One generated label by `key` (`{}` when the current run does not hold it).
    #[func]
    fn auto_label_get(&self, key: GString) -> VarDictionary {
        let key = key.to_string();
        let Some(b) = self.labels.as_ref() else { return VarDictionary::new() };
        b.auto_all().find(|(k, ..)| *k == key).map_or_else(VarDictionary::new, |(k, lb, hidden)| {
            row(&k, lb, hidden, b.edit_of(&k).is_some())
        })
    }

    /// The topmost visible generated label under `(gx, gy)`, as its `key`, or `""` on a miss. Selects nothing; same box
    /// model and arguments as `label_hit_test`, plus `skip`: the keys (`labels_render_list`'s `key`) of generated rows the
    /// shell's live collision cull suppressed, which are not on the map and so are not hit.
    ///
    /// **Not the Label tool's pick any more** (owner report 2026-11-28): its font-height square is about 6 px on screen on a
    /// 2048-class world, in the middle of a name 100-300 px wide, so the shell picks the box it draws instead
    /// (`MapOverlay.generated_label_key_at`). Kept for `labels_hit_drive.gd` and the bridge's own tests.
    #[func]
    fn auto_label_hit(&self, gx: f64, gy: f64, px_per_cell: f64, zoom: f64, skip: PackedStringArray) -> GString {
        let skip: Vec<String> = skip.as_slice().iter().map(|s| s.to_string()).collect();
        let hit = self.labels.as_ref().and_then(|b| b.auto_hit(gx, gy, px_per_cell, zoom, &skip));
        GString::from(hit.unwrap_or_default().as_str())
    }

    /// Edits generated label `key`: `text`, `x`, `y`, `size`, `size_mode`, `arc`, `angle`, `font`, `color` (as
    /// `label_set`) and `hidden` (bool). Returns `label_set`'s `{ok, rejected, clamped}`; `ok` is false for a key the
    /// current run does not hold.
    #[func]
    fn auto_label_set(&mut self, key: GString, values: VarDictionary) -> VarDictionary {
        let name = self.auto_label_name(&key.to_string());
        let mut keys: Vec<String> = values.keys_array().iter_shared().map(|k| k.to_string()).collect();
        keys.sort();
        let verb = if values.contains_key("hidden") {
            "Hide or show"
        } else if values.contains_key("text") {
            "Rename"
        } else if keys.iter().all(|k| k == "x" || k == "y") {
            "Move"
        } else {
            "Edit"
        };
        let label = crate::annotation_bridge::row_label(verb, "label", &name);
        let stream = Some(format!("auto:{key}:{}", keys.join(",")));
        self.anno_scope(crate::annotation_undo::AnnoStore::Labels, label, stream, None, |s| s.auto_label_set_inner(&key.to_string(), values))
    }

    /// [`Self::auto_label_set`]'s mutation.
    fn auto_label_set_inner(&mut self, key: &str, values: VarDictionary) -> VarDictionary {
        let mut rejected = PackedStringArray::new();
        let mut clamped = PackedStringArray::new();
        let not_ok = |r: &PackedStringArray, c: &PackedStringArray| dict! { "ok" => false, "rejected" => r, "clamped" => c };
        let Some(b) = self.labels.as_mut() else { return not_ok(&rejected, &clamped) };
        // OG-11d: a lake has one name, held by the edit of either side of the date line (`LabelBridge::rename_lake`).
        let text = values.get("text").filter(|_| b.is_lake_label(key));
        if let Some(t) = text.as_ref() {
            match variant_to_string(t) {
                Some(s) => b.rename_lake(key, &s),
                None => rejected.push(&GString::from("text")),
            }
            if values.len() == 1 {
                return dict! { "ok" => true, "rejected" => &rejected, "clamped" => &clamped };
            }
        }
        let Some(o) = b.auto_edit(key) else { return not_ok(&rejected, &clamped) };
        for (k, v) in values.iter_shared() {
            let k = k.to_string();
            if k == "text" && text.is_some() {
                continue;
            }
            let lb = &mut o.label;
            let outcome = match k.as_str() {
                "text" => variant_to_string(&v).map_or(label_bridge::Outcome::Rejected, |s| label_bridge::set_text(lb, s)),
                "font" => variant_to_string(&v).map_or(label_bridge::Outcome::Rejected, |s| label_bridge::set_font(lb, s)),
                "color" => variant_to_string(&v).map_or(label_bridge::Outcome::Rejected, |s| label_bridge::set_color(lb, s)),
                "size_mode" => variant_to_string(&v).map_or(label_bridge::Outcome::Rejected, |s| label_bridge::set_size_mode(lb, &s)),
                "size" => variant_to_num(&v).map_or(label_bridge::Outcome::Rejected, |n| label_bridge::set_size(lb, n)),
                "arc" => variant_to_num(&v).map_or(label_bridge::Outcome::Rejected, |n| label_bridge::set_arc(lb, n)),
                "angle" => variant_to_num(&v).map_or(label_bridge::Outcome::Rejected, |n| label_bridge::set_angle(lb, n)),
                "x" | "y" => match variant_to_num(&v).filter(|n| n.is_finite()) {
                    Some(n) => {
                        if k == "x" { lb.x = n } else { lb.y = n }
                        label_bridge::Outcome::Applied
                    }
                    None => label_bridge::Outcome::Rejected,
                },
                "hidden" => match v.try_to::<bool>() {
                    Ok(h) => {
                        o.hidden = h;
                        label_bridge::Outcome::Applied
                    }
                    Err(_) => label_bridge::Outcome::Rejected,
                },
                _ => label_bridge::Outcome::Rejected,
            };
            match outcome {
                label_bridge::Outcome::Applied => {}
                label_bridge::Outcome::Clamped => clamped.push(&GString::from(&k)),
                label_bridge::Outcome::Rejected => rejected.push(&GString::from(&k)),
            }
        }
        b.settle_lakes();
        // A Show that leaves the override saying nothing (shown, equal to the generated label) drops it, so the dock's
        // show/hide toggle agrees with the Label manager's (`LabelBridge::auto_prune`). Only on a `hidden` write: an
        // edit that happens to restore every field is left for Reset, as before.
        if values.contains_key("hidden") {
            b.auto_prune(key);
        }
        dict! { "ok" => true, "rejected" => &rejected, "clamped" => &clamped }
    }

    /// Returns generated label `key` to how the generator made it (drops the override). `false` if it had none.
    #[func]
    fn auto_label_reset(&mut self, key: GString) -> bool {
        let label = crate::annotation_bridge::row_label("Restore", "label", &self.auto_label_name(&key.to_string()));
        self.anno_scope(crate::annotation_undo::AnnoStore::Labels, label, None, None, |s| {
            s.labels.as_mut().is_some_and(|b| b.auto_reset(&key.to_string()))
        })
    }

    /// Drops every override (one undo step); returns how many there were.
    #[func]
    fn auto_label_reset_all(&mut self) -> i64 {
        self.anno_scope(crate::annotation_undo::AnnoStore::Labels, "Restore all generated labels".to_string(), None, None, |s| {
            s.labels.as_mut().map_or(0, |b| {
                let n = std::mem::take(&mut b.overrides).len() as i64;
                b.settle_lakes();
                n
            })
        })
    }

    /// Ruling IF: settlement `i`'s name row follows a rename or an add made outside the labelling pass
    /// ([`label_bridge::LabelBridge::sync_pin`]), so the pin draws the new name, the Label tool picks it at once and an
    /// edit keeps its key. `added`: the settlement was just appended; its anchor is computed as the labelling pass
    /// computes it (`settlement_points`, Ruling HM; the cell centre with `civ.bank_sites` off), so the next run finds the
    /// same key. That builds the markers' table in place when it is stale (about 0.8 s at 236 settlements, Ruling HQ's
    /// `marker_cost.txt`), once per add; a rename reuses the row's own anchor and costs nothing. Called by
    /// `civ_edit_settlement` (a `name` key), `civ_reroll_settlement_name` and `civ_drop_settlement`. Never renames the
    /// settlement record.
    pub(crate) fn sync_pin_name(&mut self, i: usize, added: bool) {
        let Some(s) = self.civ.as_ref().and_then(|c| c.settlements.get(i)) else { return };
        let (tid, name, pop) = (s.tid as i64, s.name.clone(), s.pop as f64);
        let cell = (s.placement.x as f64 + cartalith_civ::labels::CELL_CENTRE, s.placement.y as f64 + cartalith_civ::labels::CELL_CENTRE);
        let at = added.then(|| self.settlement_points().get(i).copied().unwrap_or(cell));
        if let Some(b) = self.labels.as_mut() {
            b.sync_pin(tid, &name, at, pop);
        }
    }

    /// The text generated label `key` currently shows, for an undo row's name; `""` when unknown.
    fn auto_label_name(&self, key: &str) -> String {
        self.labels.as_ref().and_then(|b| b.auto_all().find(|(k, ..)| k == key).map(|(_, lb, _)| lb.name.clone())).unwrap_or_default()
    }
}
