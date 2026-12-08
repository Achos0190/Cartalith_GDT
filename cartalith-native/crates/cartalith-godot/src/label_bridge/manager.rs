//! `LABEL_MANAGER_SCOPE.md` LM-1 and LM-2 (Ruling JK, owner 2026-12-07): the Label manager's read model and its bulk verbs
//! across the gdext boundary.
//!
//! **One read model** (scope section 4.1): [`WorldGen::label_manager_rows`] lists every label the map can show once, with
//! its category ([`LabelKind`]) and its faction ([`label_bridge::row_faction`]), as **columns** rather than a `Dictionary`
//! per row, because a per-row `Dictionary` marshal is the cost that grows with the label count (LM-0 measured both; see
//! the scope's evidence). It reads and never writes: it is not a fourth store, only a view over the three the bridge
//! already holds (the generated run with its overrides, the pin and river name rows, the hand-placed list).
//!
//! **The verbs** (scope section 4.3): Hide / Show, Reset (generated rows: drop the override) and Delete (hand-placed rows
//! only) take a list of manager keys and are **one undo step each, whatever the count** (`anno_scope` over the labels
//! store). They never delete a generated row (a regenerate would bring it back, so "delete" would be a lie) and never
//! touch a settlement, province, river or lake record: only labels.
//!
//! A child module of `label_bridge` for the reason `generate.rs` gives: `label_bridge.rs` stays free of `godot`, and
//! `lib.rs` is shared with other lanes.

use godot::prelude::*;

use crate::label_bridge::{self, parse_hand_key, LabelKind};
use crate::WorldGen;

/// Bit of `label_manager_rows`' `flags` column: the row is hidden (listed so it can be shown again).
pub const FLAG_HIDDEN: u8 = 1;
/// Bit of `flags`: a generated row the user edited (an override exists), so Reset has something to drop.
pub const FLAG_EDITED: u8 = 2;
// Bit 4 was `FLAG_ON_LINE`, set for every river and range row. Retired 2026-12-07 (the verifier's defect D13): whether
// a name is laid along its line is decided per label by the map's own pass at the current zoom (a lake's name can be, a
// range's can fail to be), so the window asks the map (`map_overlay.gd::laid_line_keys`) and the category bit, which
// disagreed with it, is gone. The value 4 stays unused so an old reader of the column never mistakes a new bit for it.
/// Bit of `flags`: a faction holds the row, so its `faction` entry is a real faction id. **Absent means Unclaimed**, and
/// the `faction` entry is then `-1`, never `0` (`MISTAKES.md`: never encode "no value" as a plausible value).
pub const FLAG_CLAIMED: u8 = 8;

#[godot_api(secondary)]
impl WorldGen {
    /// `LABEL_MANAGER_SCOPE.md` LM-1: every label the map can show, once each
    /// ([`label_bridge::LabelBridge::manager_rows`]), as columns of equal length:
    ///
    /// - `keys` (`PackedStringArray`): a generated row's `auto_key` (the key `auto_label_set` / `auto_label_reset` take), a
    ///   hand-placed row's `h:<label_list index>`;
    /// - `kind` (`PackedByteArray`): the category, an index into `kind_keys`;
    /// - `text` (`PackedStringArray`): the name as it is drawn (an edited name is found by what is on the map);
    /// - `x`, `y` (`PackedFloat64Array`): where the label stands, in grid cells (the override's point for a moved one);
    /// - `flags` (`PackedByteArray`): [`FLAG_HIDDEN`], [`FLAG_EDITED`], [`FLAG_CLAIMED`];
    /// - `faction` (`PackedInt32Array`): the faction id when `FLAG_CLAIMED` is set, else `-1` (Unclaimed, never `0`);
    ///
    /// plus `kind_keys` (`PackedStringArray`, [`LabelKind::ALL`] in group order) and `count`. Empty columns (and `count` 0)
    /// before any world. Reads only; deterministic over the bridge (the same world and edits give byte-identical columns).
    /// Must never write a label, an override or a selection.
    #[func]
    fn label_manager_rows(&self) -> VarDictionary {
        let mut keys = PackedStringArray::new();
        let mut kind = PackedByteArray::new();
        let mut text = PackedStringArray::new();
        let mut xs = PackedFloat64Array::new();
        let mut ys = PackedFloat64Array::new();
        let mut flags = PackedByteArray::new();
        let mut faction = PackedInt32Array::new();
        // Q12 (the LM-2 leftover D9): the generator's within-class rank (`MapLabel::weight`: a settlement's population, a
        // continent's or lake's area, a landmark's importance), for the list's "sort by weight" choice. Read off the base
        // row, so an edit does not move it; a hand label's is 0, meaningless and never compared across classes.
        let mut weight = PackedFloat64Array::new();
        if let Some(b) = self.labels.as_ref() {
            let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
            let territory: &[i32] = self.civ.as_ref().map_or(&[][..], |c| c.territory.as_slice());
            let provinces = self.civ.as_ref().map_or(&[][..], |c| c.province_list.as_slice());
            for row in b.manager_rows() {
                let province = (row.kind == LabelKind::Region)
                    .then(|| label_bridge::province_faction(provinces.iter().map(|p| (p.name.as_str(), p.faction)), &row.base.name))
                    .flatten();
                let f = label_bridge::row_faction(&row, province, territory, gw, gh);
                let mut bits = 0u8;
                if row.hidden {
                    bits |= FLAG_HIDDEN;
                }
                if row.edited {
                    bits |= FLAG_EDITED;
                }
                if f.is_some() {
                    bits |= FLAG_CLAIMED;
                }
                keys.push(row.key.as_str());
                kind.push(row.kind.code());
                text.push(row.label.name.as_str());
                xs.push(row.label.x);
                ys.push(row.label.y);
                flags.push(bits);
                faction.push(f.unwrap_or(-1));
                weight.push(row.base.weight);
            }
        }
        let kind_keys: PackedStringArray = LabelKind::ALL.iter().map(|k| GString::from(k.key())).collect();
        let count = keys.len() as i64;
        vdict! {
            "keys" => &keys, "kind" => &kind, "text" => &text, "x" => &xs, "y" => &ys, "flags" => &flags,
            "faction" => &faction, "weight" => &weight, "kind_keys" => &kind_keys, "count" => count,
        }
    }

    /// `LABEL_MANAGER_SCOPE.md` section 4.3, Hide / Show over manager `keys` (one row or a bulk selection): a generated row
    /// gets (or keeps) an override with `hidden` set, exactly what `auto_label_set({hidden})` writes, and stays listed; a
    /// hand-placed row's `MapLabel::hidden` is set (Q3). **One undo step for the whole list.** Returns how many rows
    /// changed. A key the current world does not hold is skipped. Never deletes anything.
    #[func]
    fn label_manager_hide(&mut self, keys: PackedStringArray, hidden: bool) -> i64 {
        let keys: Vec<String> = keys.as_slice().iter().map(|k| k.to_string()).collect();
        let label = self.manager_step_label(if hidden { "Hide" } else { "Show" }, &keys);
        self.anno_scope(crate::annotation_undo::AnnoStore::Labels, label, None, None, |s| {
            s.labels.as_mut().map_or(0, |b| b.manager_set_hidden(&keys, hidden) as i64)
        })
    }

    /// `LABEL_MANAGER_SCOPE.md` section 4.3, Reset over manager `keys`: every generated row in the list that has an
    /// override loses it (its label returns to where and how the generator made it, and is shown again); hand-placed rows
    /// are skipped (they have nothing to reset to). **One undo step.** Returns how many overrides were dropped. Never
    /// deletes a row: the row is listed after it, unedited.
    #[func]
    fn label_manager_reset(&mut self, keys: PackedStringArray) -> i64 {
        let keys: Vec<String> = keys.as_slice().iter().map(|k| k.to_string()).collect();
        let label = self.manager_step_label("Restore", &keys);
        self.anno_scope(crate::annotation_undo::AnnoStore::Labels, label, None, None, |s| {
            s.labels.as_mut().map_or(0, |b| b.manager_reset(&keys) as i64)
        })
    }

    /// `LABEL_MANAGER_SCOPE.md` section 4.3, Delete over manager `keys`: removes the **hand-placed** labels in the list, in
    /// descending index order inside **one undo step** (so no index shifts under a later one), and ends the Label tool's
    /// selection. A generated row in the list is left alone and counted: `{deleted, skipped}`, so a mixed bulk delete can say
    /// how many it left (use Hide or Reset for those). Indices are read from the keys as given, so a caller must re-read
    /// the rows after any mutation (the window does: it never holds an index across a call).
    #[func]
    fn label_manager_delete(&mut self, keys: PackedStringArray) -> VarDictionary {
        let keys: Vec<String> = keys.as_slice().iter().map(|k| k.to_string()).collect();
        let hand: Vec<String> = keys.iter().filter(|k| parse_hand_key(k).is_some()).cloned().collect();
        let skipped = (keys.len() - hand.len()) as i64;
        let label = self.manager_step_label("Delete", &hand);
        let deleted = self.anno_scope(crate::annotation_undo::AnnoStore::Labels, label, None, None, |s| {
            s.labels.as_mut().map_or(0, |b| b.manager_delete(&keys) as i64)
        });
        vdict! { "deleted" => deleted, "skipped" => skipped }
    }

    /// The undo row's words for a manager step over `keys`: `"<verb> label “<name>”"` for one row (the existing rows'
    /// wording, `annotation_bridge::row_label`), `"<verb> <n> labels"` for several.
    fn manager_step_label(&self, verb: &str, keys: &[String]) -> String {
        match keys {
            [one] => {
                let name = match parse_hand_key(one) {
                    Some(i) => self.anno_label_name(i as i64).unwrap_or_default(),
                    None => self.labels.as_ref().and_then(|b| b.auto_all().find(|(k, ..)| k == one).map(|(_, lb, _)| lb.name.clone())).unwrap_or_default(),
                };
                crate::annotation_bridge::row_label(verb, "label", &name)
            }
            _ => format!("{verb} {} labels", keys.len()),
        }
    }
}
