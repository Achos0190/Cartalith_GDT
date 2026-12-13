//! `LABEL_MANAGER_SCOPE.md` LM-3, LM-5 and LM-6 (Ruling JK, owner 2026-12-07; Q1-Q13 at their defaults; Ruling JL): the
//! Label manager's per-world style, placement and lock store, and the **one** resolver every label draw path reads.
//!
//! **What it holds.** Only what the user set: a field a scope has not set is absent (`None`), never a default value, so
//! "inherits" and "is set to the shipped value" stay different states (scope 4.4) and a world that never touched any of
//! this serialises to nothing (`annotations/labels.json` re-saves byte-identical; [`LabelStyleStore::is_empty`]).
//!
//! **Precedence** (scope 4.4), highest first: a label's own edit (a hand label's or an override's own `font` / `color` /
//! `size`), then its **category** style ([`LabelKind`]), then the **global** style, then the shipped default: Ruling JL's
//! range default ([`range_default`]) for a range name, else its class's `LabelTypography` row, which every row already
//! carries. [`LabelStyleStore::layered`] answers the middle tiers as one `LabelStyle` of set fields only, and
//! [`LabelStyleStore::resolve_row`] puts a row's own edit over it; the shell draws what it is handed and holds no copy
//! of the precedence (the scope's "one resolution function, in Rust").
//!
//! **One source for the five classes** (Q4 at its default): for a category that *is* a class (continent, region,
//! settlement) the manager's size, halo and spacing are the class's own `LabelBridge::typography` slot, the slot the CARTO
//! dock's Role defaults dials write; they are never held here. [`StyleDoc`] carries the slots that differ from the shipped
//! table into the save (`classes`), which is how a reopened world keeps them (the scope's finding 4).
//!
//! Pure Rust, no `godot`: the `#[func]` surface is `style_api.rs`. Must never change what the generator emits, never
//! hold a label, and never answer a field the user did not set (Ruling JL's range default aside, which is a shipped value
//! of its own tier).

use std::collections::BTreeMap;

use cartalith_civ::labels::{LabelClass, LabelTypography, LABEL_CLASSES, LABEL_TYPOGRAPHY_DEFAULTS};
use serde::{Deserialize, Serialize};

use super::LabelKind;

/// The faces a style may name (scope 4.4, Q5 at its default): the four the project bundles in `godot-project/fonts/`
/// (`Cinzel-Regular.ttf`, `FiraCode-Regular.ttf`, `FiraSans-Regular.ttf`, `IBMPlexMono-Regular.ttf`). A face the
/// project does not bundle is refused: no system-font picker, since the culler's glyph measurement is per font.
pub const LABEL_FONTS: [&str; 4] = ["Cinzel", "Fira Code", "Fira Sans", "IBM Plex Mono"];
/// The case rules (the mockup's `fCase`): absent is "as written". Case changes only the drawn string, never the name.
pub const LABEL_CASES: [&str; 3] = ["upper", "lower", "title"];
/// The nine fixed places of the placement grid (scope 4.5, LM-5): a 3 x 3 around the point, read row by row. Absent is
/// Automatic (today's candidate order), the tenth cell of the mockup's grid.
pub const PLACE_POSITIONS: [&str; 9] = ["tl", "t", "tr", "l", "c", "r", "bl", "b", "br"];
/// The line offset's domain in em of the label's own height (scope 4.5, LM-6): a labelled judgement, the scope's.
pub const LINE_OFFSET_RANGE: (f64, f64) = (-1.5, 1.5);
/// Today's line offset per line category, in em (scope 4.5: "the default equals today's value per category"): a river
/// name sits `map_overlay.gd::RIVER_LABEL_OFFSET_EM` 0.75 above its line, a lake's and a range's on theirs.
pub fn default_line_offset(kind: LabelKind) -> f64 {
    if kind == LabelKind::River { 0.75 } else { 0.0 }
}

/// One scope's style: the seven fields of the owner's list, each absent until the user sets it. `halo` is in px at the
/// label's own nominal size (as `LabelTypography::halo`), `tracking` in em, `color` `#rrggbb`, `font` one of
/// [`LABEL_FONTS`], `case` one of [`LABEL_CASES`].
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LabelStyle {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub font: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub color: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halo: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub italic: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub case: Option<String>,
}

/// A value to write into one field of a [`LabelStyle`] or [`LabelPlace`]: `Unset` removes the field (the scope reverts
/// to inheriting).
#[derive(Debug, Clone, PartialEq)]
pub enum StyleValue {
    Unset,
    Num(f64),
    Text(String),
    Flag(bool),
}

impl LabelStyle {
    /// True when no field is set.
    pub fn is_empty(&self) -> bool {
        *self == LabelStyle::default()
    }

    /// Each field of `self`, else of `under`: `self` over `under`.
    pub fn over(&self, under: &LabelStyle) -> LabelStyle {
        LabelStyle {
            font: self.font.clone().or_else(|| under.font.clone()),
            size: self.size.or(under.size),
            color: self.color.clone().or_else(|| under.color.clone()),
            halo: self.halo.or(under.halo),
            tracking: self.tracking.or(under.tracking),
            italic: self.italic.or(under.italic),
            case: self.case.clone().or_else(|| under.case.clone()),
        }
    }

    /// Writes `field` (`font`, `size`, `color`, `halo`, `tracking`, `italic`, `case`), validated and clamped to the
    /// design's domains (`LABEL_CLASS_SIZE_RANGE`, `_HALO_RANGE`, `_TRACKING_RANGE`, the class dials' own). `Ok(changed)`;
    /// `Err` with the reason for an unknown field, a wrong type, a non-finite number, an unbundled face, an unknown case
    /// or a colour that is not `#rrggbb`. Never stores a value it refused.
    pub fn set(&mut self, field: &str, v: StyleValue) -> Result<bool, String> {
        use cartalith_civ::labels::{LABEL_CLASS_HALO_RANGE, LABEL_CLASS_SIZE_RANGE, LABEL_CLASS_TRACKING_RANGE};
        let before = self.clone();
        let num = |v: &StyleValue, r: (f64, f64)| -> Result<Option<f64>, String> {
            match v {
                StyleValue::Unset => Ok(None),
                StyleValue::Num(x) if x.is_finite() => Ok(Some(x.clamp(r.0, r.1))),
                _ => Err(format!("{field} takes a finite number")),
            }
        };
        match field {
            "size" => self.size = num(&v, LABEL_CLASS_SIZE_RANGE)?,
            "halo" => self.halo = num(&v, LABEL_CLASS_HALO_RANGE)?,
            "tracking" => self.tracking = num(&v, LABEL_CLASS_TRACKING_RANGE)?,
            "italic" => {
                self.italic = match v {
                    StyleValue::Unset => None,
                    StyleValue::Flag(b) => Some(b),
                    _ => return Err("italic takes true or false".into()),
                }
            }
            "font" | "case" | "color" => {
                let s = match v {
                    StyleValue::Unset => None,
                    StyleValue::Text(s) if s.is_empty() => None,
                    StyleValue::Text(s) => Some(s),
                    _ => return Err(format!("{field} takes a string")),
                };
                if let Some(s) = s.as_deref() {
                    let ok = match field {
                        "font" => LABEL_FONTS.contains(&s),
                        "case" => LABEL_CASES.contains(&s),
                        _ => is_hex_colour(s),
                    };
                    if !ok {
                        return Err(format!("{field} does not accept {s:?}"));
                    }
                }
                match field {
                    "font" => self.font = s,
                    "case" => self.case = s,
                    _ => self.color = s,
                }
            }
            _ => return Err(format!("no style field {field:?}")),
        }
        Ok(*self != before)
    }
}

/// True for `#rrggbb` (the colour form the Label tool's own picker writes).
fn is_hex_colour(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s[1..].chars().all(|c| c.is_ascii_hexdigit())
}

/// One category's placement (scope 4.5): `pos` a fixed place of the grid (point categories; absent = Automatic), `off`
/// the line offset in em (line categories; absent = today's, [`default_line_offset`]), `other` "try other places along the
/// line" (line categories; absent = off, today's), `lock` the category's Lock (the records are [`LabelStyleStore::locks`]).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct LabelPlace {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pos: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub off: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub other: Option<bool>,
    #[serde(default, skip_serializing_if = "std::ops::Not::not")]
    pub lock: bool,
}

impl LabelPlace {
    /// True when nothing is set.
    pub fn is_empty(&self) -> bool {
        *self == LabelPlace::default()
    }
}

/// Ruling JL (owner, 2026-12-07, *"I agree"*): a mountain range's name has a shipped style of its own, larger, in spaced
/// capitals and with a stronger halo, so it reads on snow. It is the shipped default of the range category, under the
/// user's global and category styles and over the landmark class row. Range rows exist only with `labels_follow_lines`
/// on (Ruling JI; `LabelBridge::ranges` is empty with it off), the hidden §7p switch that is off for a save without the
/// key, so an older world draws exactly as before. The figures are labelled judgements against the landmark class's
/// 11 px / 1.2 px / 0.06 em (`LABEL_TYPOGRAPHY_DEFAULTS`): 16 px is the Water class's 15 plus one, so a range reads as
/// a feature name above a lake's; 0.30 em is between the Region (0.20) and Continental (0.28 to 0.30) spacing a large
/// area name takes; a 2.5 px halo at 16 px is the Continental ratio (2.5 / 26) raised for snow, where the dark outline is
/// the only contrast.
pub fn range_default() -> LabelStyle {
    LabelStyle { size: Some(16.0), halo: Some(2.5), tracking: Some(0.30), case: Some("upper".into()), ..Default::default() }
}

/// The class a category is (scope 4.4): continent, region and settlement are one class each, so their size, halo and
/// spacing live in the class slot. `None` for a category that splits a class (lake and river, range and landmark) or
/// spans all of them (hand-placed).
pub fn class_of_kind(kind: LabelKind) -> Option<LabelClass> {
    match kind {
        LabelKind::Continental => Some(LabelClass::Continental),
        LabelKind::Region => Some(LabelClass::Region),
        LabelKind::Settlement => Some(LabelClass::Settlement),
        _ => None,
    }
}

/// True for a field the class slot holds (`LabelTypography::set_field`'s three dials).
pub fn is_slot_field(field: &str) -> bool {
    matches!(field, "size" | "halo" | "tracking")
}

/// The style store of one world: the global style, each category's, each category's placement, and the lock records
/// (`auto_key` to the point, in grid cells, where the label stood when its category was locked). A `BTreeMap` so the save
/// and the undo snapshot compare in a stable order.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LabelStyleStore {
    pub global: LabelStyle,
    pub kinds: BTreeMap<String, LabelStyle>,
    pub place: BTreeMap<String, LabelPlace>,
    pub locks: BTreeMap<String, (f64, f64)>,
}

impl LabelStyleStore {
    /// True when nothing is set: the store then adds nothing to the save (with the class slots at their defaults).
    pub fn is_empty(&self) -> bool {
        self.global.is_empty() && self.kinds.is_empty() && self.place.is_empty() && self.locks.is_empty()
    }

    /// The category's own style (empty when none).
    pub fn kind_style(&self, kind: LabelKind) -> LabelStyle {
        self.kinds.get(kind.key()).cloned().unwrap_or_default()
    }

    /// The category's placement (empty when none).
    pub fn kind_place(&self, kind: LabelKind) -> LabelPlace {
        self.place.get(kind.key()).cloned().unwrap_or_default()
    }

    /// The style tiers between a label's own edit and its class row, for category `kind`: the category's own fields, then
    /// the global ones, then Ruling JL's range default ([`range_default`]) for a range. Only set fields. **For a category
    /// that is a class** ([`class_of_kind`]) the size, halo and spacing tiers are the class slot `typo`: a slot that differs
    /// from the shipped table is already what the row carries, so the field is left out (the global style must not
    /// override a class the user set); a slot at the shipped value lets the global field through. Pure.
    pub fn layered(&self, kind: LabelKind, typo: &[LabelTypography; 5]) -> LabelStyle {
        let mut s = self.kind_style(kind).over(&self.global);
        if kind == LabelKind::Range {
            s = s.over(&range_default());
        }
        if let Some(c) = class_of_kind(kind) {
            let (now, shipped) = (typo[c.index()], LABEL_TYPOGRAPHY_DEFAULTS[c.index()]);
            if now.size != shipped.size {
                s.size = None;
            }
            if now.halo != shipped.halo {
                s.halo = None;
            }
            if now.tracking != shipped.tracking {
                s.tracking = None;
            }
        }
        s
    }

    /// Writes one style field of `scope` (`"global"` or a [`LabelKind::key`]). A category that is a class takes its size,
    /// halo and spacing into the class slot `typo` (Q4: one source with the CARTO dock's dials); `Unset` puts the slot back
    /// to the shipped value. `Ok(changed)`, or the refusal's reason. Drops a category entry left empty.
    pub fn set_style(&mut self, scope: &str, field: &str, v: StyleValue, typo: &mut [LabelTypography; 5]) -> Result<bool, String> {
        if scope != "global" && !LabelKind::ALL.iter().any(|k| k.key() == scope) {
            return Err(format!("no label category {scope:?}"));
        }
        if let Some(c) = LabelKind::ALL.iter().find(|k| k.key() == scope).and_then(|k| class_of_kind(*k)).filter(|_| is_slot_field(field)) {
            let slot = &mut typo[c.index()];
            let before = *slot;
            let value = match v {
                StyleValue::Unset => match field {
                    "size" => LABEL_TYPOGRAPHY_DEFAULTS[c.index()].size,
                    "halo" => LABEL_TYPOGRAPHY_DEFAULTS[c.index()].halo,
                    _ => LABEL_TYPOGRAPHY_DEFAULTS[c.index()].tracking,
                },
                StyleValue::Num(x) => x,
                _ => return Err(format!("{field} takes a finite number")),
            };
            slot.set_field(field, value).ok_or_else(|| format!("{field} takes a finite number"))?;
            return Ok(*slot != before);
        }
        let changed = if scope == "global" {
            self.global.set(field, v)?
        } else {
            let e = self.kinds.entry(scope.to_string()).or_default();
            let changed = e.set(field, v)?;
            if e.is_empty() {
                self.kinds.remove(scope);
            }
            changed
        };
        Ok(changed)
    }

    /// "Reset this scope" (`scope` a category or `"global"`): removes that scope's fields and, for a category that is a
    /// class, puts its slot back to the shipped values. "Reset all styles" (`scope` `"all"`): every category and the
    /// global style, and every class slot. Placements and locks are never touched (they have their own toggles; the
    /// mockup's confirm says so). Returns whether anything changed.
    pub fn reset_style(&mut self, scope: &str, typo: &mut [LabelTypography; 5]) -> bool {
        let before = (self.clone(), *typo);
        let reset_class = |typo: &mut [LabelTypography; 5], c: LabelClass| typo[c.index()] = LABEL_TYPOGRAPHY_DEFAULTS[c.index()];
        match scope {
            "all" => {
                self.global = LabelStyle::default();
                self.kinds.clear();
                *typo = LABEL_TYPOGRAPHY_DEFAULTS;
            }
            "global" => self.global = LabelStyle::default(),
            k => {
                self.kinds.remove(k);
                if let Some(c) = LabelKind::ALL.iter().find(|x| x.key() == k).and_then(|x| class_of_kind(*x)) {
                    reset_class(typo, c);
                }
            }
        }
        (self.clone(), *typo) != before
    }

    /// Writes one placement field of category `kind`: `pos` (a [`PLACE_POSITIONS`] entry, `Unset` or `"auto"` = Automatic),
    /// `off` (clamped to [`LINE_OFFSET_RANGE`]; a value equal to today's default is stored as absent so an untouched
    /// category stays absent), `other` (a flag; `false` is today's and stored as absent). `Ok(changed)` or the reason.
    pub fn set_place(&mut self, kind: LabelKind, field: &str, v: StyleValue) -> Result<bool, String> {
        let mut e = self.kind_place(kind);
        let before = e.clone();
        match (field, v) {
            ("pos", StyleValue::Unset) => e.pos = None,
            ("pos", StyleValue::Text(s)) if s == "auto" || s.is_empty() => e.pos = None,
            ("pos", StyleValue::Text(s)) if PLACE_POSITIONS.contains(&s.as_str()) => e.pos = Some(s),
            ("off", StyleValue::Unset) => e.off = None,
            ("off", StyleValue::Num(x)) if x.is_finite() => {
                let x = x.clamp(LINE_OFFSET_RANGE.0, LINE_OFFSET_RANGE.1);
                e.off = ((x - default_line_offset(kind)).abs() > 1e-9).then_some(x);
            }
            ("other", StyleValue::Unset) | ("other", StyleValue::Flag(false)) => e.other = None,
            ("other", StyleValue::Flag(true)) => e.other = Some(true),
            (f, v) => return Err(format!("placement field {f:?} does not take {v:?}")),
        }
        let changed = e != before;
        if e.is_empty() {
            self.place.remove(kind.key());
        } else {
            self.place.insert(kind.key().to_string(), e);
        }
        Ok(changed)
    }

    /// Locks category `kind` at `points` (each label's key and where it stands now, grid cells) or, with `points` `None`,
    /// unlocks it and deletes its records (`keys_of_kind` names the records that are the category's). Returns whether
    /// anything changed. A locked label is a reservation the live pass reads, never a change to what the engine emits.
    pub fn set_lock(&mut self, kind: LabelKind, points: Option<Vec<(String, (f64, f64))>>, keys_of_kind: &[String]) -> bool {
        let before = self.clone();
        for k in keys_of_kind {
            self.locks.remove(k);
        }
        let mut e = self.kind_place(kind);
        e.lock = points.is_some();
        if e.is_empty() {
            self.place.remove(kind.key());
        } else {
            self.place.insert(kind.key().to_string(), e);
        }
        for (k, p) in points.into_iter().flatten() {
            if p.0.is_finite() && p.1.is_finite() {
                self.locks.insert(k, p);
            }
        }
        *self != before
    }

    /// Drops every lock record whose key `live` does not hold (a label renamed or gone after a regenerate). Returns how many
    /// went, so the caller can say so (scope risk 4: "a lock whose key vanishes is dropped").
    pub fn prune_locks(&mut self, live: &std::collections::HashSet<String>) -> usize {
        let n = self.locks.len();
        self.locks.retain(|k, _| live.contains(k));
        n - self.locks.len()
    }
}

/// What a row draws with once its own edit is put over the layered style ([`LabelStyleStore::layered`]): the keys a
/// renderer row should carry, each only when it differs from what the row carries without a style.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct RowStyle {
    /// The face, when the label has no face of its own and a tier names one.
    pub font: Option<String>,
    /// The fill, when the label has no colour of its own and a tier names one.
    pub color: Option<String>,
    /// The nominal size, for a generated row nobody edited (an edited or hand row keeps its own).
    pub size: Option<f64>,
    /// Halo in em of the drawn size (`halo px / nominal size`), when a tier sets a halo or a size.
    pub halo_em: Option<f64>,
    /// Letter spacing in em, when a tier sets it.
    pub tracking_em: Option<f64>,
    pub italic: Option<bool>,
    /// The case rule, when a tier sets one; the drawn text is [`apply_case`] of the name.
    pub case: Option<String>,
}

impl LabelStyleStore {
    /// The style a row of category `kind` draws with: `layered` with the label's own edit `own` (its own `font`, `color`
    /// and, when `own_size` is true, its size) left in place, `class` its class row (for the halo ratio when a tier sets
    /// a size but not a halo). Pure; empty for a world with no style (Ruling JL's range default aside).
    pub fn resolve_row(&self, kind: LabelKind, typo: &[LabelTypography; 5], class: &LabelTypography, own_font: bool, own_color: bool, own_size: bool) -> RowStyle {
        let s = self.layered(kind, typo);
        let size = if own_size { None } else { s.size };
        let nominal = size.unwrap_or(class.size);
        // The halo travels with the size as a ratio of the nominal size (`LabelTypography::halo_px`'s rule).
        let halo_em = match (s.halo, size) {
            (Some(h), _) if nominal > 0.0 => Some(h / nominal),
            (None, Some(_)) if nominal > 0.0 => Some(class.halo / nominal),
            _ => None,
        };
        RowStyle {
            font: if own_font { None } else { s.font },
            color: if own_color { None } else { s.color },
            size,
            halo_em,
            tracking_em: s.tracking,
            italic: s.italic,
            case: s.case,
        }
    }
}

/// `name` in case rule `case` (`upper`, `lower`, `title`: each word's first letter raised, the rest kept); `name` itself
/// for no rule or an unknown one. Applied to the drawn string only, never to `MapLabel::name`.
pub fn apply_case(name: &str, case: Option<&str>) -> String {
    match case {
        Some("upper") => name.to_uppercase(),
        Some("lower") => name.to_lowercase(),
        Some("title") => {
            let mut out = String::with_capacity(name.len());
            let mut start = true;
            for ch in name.chars() {
                if start && ch.is_alphabetic() {
                    out.extend(ch.to_uppercase());
                } else {
                    out.push(ch);
                }
                start = ch.is_whitespace() || ch == '-';
            }
            out
        }
        _ => name.to_string(),
    }
}

/// The saved form, `annotations/labels.json`'s `style` member (scope 4.4): `classes` the class slots that differ from the
/// shipped table (set fields only), the rest the store's maps. Written only when non-empty, so an older save re-saves
/// byte-identical.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct StyleDoc {
    #[serde(default = "style_doc_version")]
    pub v: u32,
    #[serde(default, skip_serializing_if = "LabelStyle::is_empty")]
    pub global: LabelStyle,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub classes: BTreeMap<String, ClassDials>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub kinds: BTreeMap<String, LabelStyle>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub place: BTreeMap<String, LabelPlace>,
    #[serde(default, skip_serializing_if = "BTreeMap::is_empty")]
    pub locks: BTreeMap<String, [f64; 2]>,
}

/// The version the style member is written at.
fn style_doc_version() -> u32 {
    1
}

/// One class slot's dials that differ from the shipped table (set fields only).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
pub struct ClassDials {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub size: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub halo: Option<f64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking: Option<f64>,
}

impl StyleDoc {
    /// The saved form of `store` and the class slots `typo`, or `None` when there is nothing to save (no style and every
    /// slot at the shipped value): the caller then writes no `style` member at all.
    pub fn from_store(store: &LabelStyleStore, typo: &[LabelTypography; 5]) -> Option<StyleDoc> {
        let mut classes = BTreeMap::new();
        for c in LABEL_CLASSES {
            let (now, shipped) = (typo[c.index()], LABEL_TYPOGRAPHY_DEFAULTS[c.index()]);
            let d = ClassDials {
                size: (now.size != shipped.size).then_some(now.size),
                halo: (now.halo != shipped.halo).then_some(now.halo),
                tracking: (now.tracking != shipped.tracking).then_some(now.tracking),
            };
            if d != ClassDials::default() {
                classes.insert(c.key().to_string(), d);
            }
        }
        if store.is_empty() && classes.is_empty() {
            return None;
        }
        Some(StyleDoc {
            v: 1,
            global: store.global.clone(),
            classes,
            kinds: store.kinds.clone(),
            place: store.place.clone(),
            locks: store.locks.iter().map(|(k, p)| (k.clone(), [p.0, p.1])).collect(),
        })
    }

    /// The store and the class slots this document restores. Unknown categories, faces, cases and colours are dropped
    /// field by field (each through the same setter a user's write takes, so a hand-edited file cannot store what the
    /// window could not); the class dials are clamped by `LabelTypography::set_field`.
    pub fn into_store(self) -> (LabelStyleStore, [LabelTypography; 5]) {
        let mut typo = LABEL_TYPOGRAPHY_DEFAULTS;
        for (k, d) in &self.classes {
            if let Some(c) = LabelClass::from_key(k) {
                for (f, v) in [("size", d.size), ("halo", d.halo), ("tracking", d.tracking)] {
                    if let Some(v) = v {
                        typo[c.index()].set_field(f, v);
                    }
                }
            }
        }
        let clean = |s: &LabelStyle| {
            let mut out = LabelStyle::default();
            for (f, v) in [
                ("font", s.font.clone().map(StyleValue::Text)),
                ("size", s.size.map(StyleValue::Num)),
                ("color", s.color.clone().map(StyleValue::Text)),
                ("halo", s.halo.map(StyleValue::Num)),
                ("tracking", s.tracking.map(StyleValue::Num)),
                ("italic", s.italic.map(StyleValue::Flag)),
                ("case", s.case.clone().map(StyleValue::Text)),
            ] {
                if let Some(v) = v {
                    let _ = out.set(f, v);
                }
            }
            out
        };
        let kind_ok = |k: &str| LabelKind::ALL.iter().any(|x| x.key() == k);
        let store = LabelStyleStore {
            global: clean(&self.global),
            kinds: self.kinds.iter().filter(|(k, _)| kind_ok(k)).map(|(k, s)| (k.clone(), clean(s))).filter(|(_, s)| !s.is_empty()).collect(),
            place: self.place.into_iter().filter(|(k, p)| kind_ok(k) && !p.is_empty()).collect(),
            locks: self.locks.into_iter().filter(|(_, p)| p[0].is_finite() && p[1].is_finite()).map(|(k, p)| (k, (p[0], p[1]))).collect(),
        };
        (store, typo)
    }
}

/// Unit tests for the style store, its resolver and its saved form.
#[cfg(test)]
mod tests {
    use super::*;

    /// The `LabelKind` whose key is `k`; panics on an unknown key, so a test
    /// that names a kind the store no longer has fails loudly instead of
    /// testing a different kind.
    fn kind(k: &str) -> LabelKind {
        *LabelKind::ALL.iter().find(|x| x.key() == k).unwrap()
    }

    /// Protects: LM-5's lock records. locking a category keeps each named label's point (a non-finite one is refused),
    /// unlocking deletes that category's records and no other's, and a prune drops a key a regenerate no longer holds.
    /// MUTATIONS (each turns this red): the `keys_of_kind` removal loop dropped (an unlock leaves its records); the
    /// finite check dropped; `retain(|k, _| live.contains(k))` keeping everything.
    #[test]
    fn a_lock_records_points_and_an_unlock_or_prune_drops_them() {
        let mut st = LabelStyleStore::default();
        let region = kind("region");
        let keys = vec!["r1".to_string(), "r2".to_string()];
        assert!(st.set_lock(region, Some(vec![("r1".into(), (3.0, 4.0)), ("r2".into(), (f64::NAN, 1.0))]), &keys));
        assert_eq!(st.locks.get("r1"), Some(&(3.0, 4.0)));
        assert!(!st.locks.contains_key("r2"), "a non-finite point is refused");
        assert!(st.kind_place(region).lock);
        st.locks.insert("lake1".into(), (1.0, 1.0));
        assert!(st.set_lock(region, None, &keys));
        assert!(!st.locks.contains_key("r1") && !st.kind_place(region).lock);
        assert!(st.locks.contains_key("lake1"), "unlocking one category leaves the others");
        let live: std::collections::HashSet<String> = ["r1".to_string()].into_iter().collect();
        assert_eq!(st.prune_locks(&live), 1);
        assert!(st.locks.is_empty());
    }

    /// Protects: the four tiers of scope 4.4, one mutant each. A lake row (no class slot) with every tier set reads the
    /// label's own font, then the category's size, then the global colour, and the class row where no tier speaks.
    /// MUTATIONS (each turns this red): own edit ignored (`own_font` treated as false); category under global
    /// (`self.kind_style(kind).over(&self.global)` -> `self.global.over(&self.kind_style(kind))`); global ignored
    /// (`.over(&self.global)` -> `.over(&LabelStyle::default())`); the class default overridden (a row with no tier
    /// set reads a halo).
    #[test]
    fn each_tier_wins_over_the_tiers_under_it() {
        let mut st = LabelStyleStore::default();
        let mut typo = LABEL_TYPOGRAPHY_DEFAULTS;
        st.set_style("global", "font", StyleValue::Text("Cinzel".into()), &mut typo).unwrap();
        st.set_style("global", "size", StyleValue::Num(20.0), &mut typo).unwrap();
        st.set_style("global", "color", StyleValue::Text("#112233".into()), &mut typo).unwrap();
        st.set_style("lake", "size", StyleValue::Num(12.0), &mut typo).unwrap();
        st.set_style("lake", "font", StyleValue::Text("Fira Sans".into()), &mut typo).unwrap();
        let water = LABEL_TYPOGRAPHY_DEFAULTS[LabelClass::Water.index()];
        // The label has a face of its own: kept (tier 1).
        let r = st.resolve_row(kind("lake"), &typo, &water, true, false, false);
        assert_eq!(r.font, None);
        // Category over global (tier 2): 12, not 20; and the category's face when the label has none.
        assert_eq!(r.size, Some(12.0));
        assert_eq!(st.resolve_row(kind("lake"), &typo, &water, false, false, false).font.as_deref(), Some("Fira Sans"));
        // Global where the category is silent (tier 3).
        assert_eq!(r.color.as_deref(), Some("#112233"));
        // The class row where nothing speaks (tier 4): no halo, no spacing, no italic handed over, the halo ratio
        // follows the new size from the class's own 1.5 px.
        assert_eq!(r.tracking_em, None);
        assert_eq!(r.italic, None);
        assert!((r.halo_em.unwrap() - 1.5 / 12.0).abs() < 1e-12);
        let plain = LabelStyleStore::default().resolve_row(kind("lake"), &typo, &water, false, false, false);
        assert_eq!(plain, RowStyle::default(), "no style: the row draws as before");
    }

    /// Protects: Q4 (one source). a continent's size, halo and spacing written through the manager land in the class
    /// slot the dock's dials write, never in the category store; Unset puts the slot back to the shipped 26 px; a slot
    /// the user set keeps a global size from overriding it. MUTATION: drop the slot branch of `set_style` and the
    /// slot reads 26 after the write.
    #[test]
    fn a_class_category_writes_the_class_slot_and_shadows_the_global_size() {
        let mut st = LabelStyleStore::default();
        let mut typo = LABEL_TYPOGRAPHY_DEFAULTS;
        assert_eq!(st.set_style("continental", "size", StyleValue::Num(30.0), &mut typo), Ok(true));
        assert_eq!(typo[LabelClass::Continental.index()].size, 30.0);
        assert!(st.kinds.is_empty(), "never a second copy: {:?}", st.kinds);
        st.set_style("global", "size", StyleValue::Num(14.0), &mut typo).unwrap();
        assert_eq!(st.layered(kind("continental"), &typo).size, None, "the slot the user set wins over global");
        assert_eq!(st.layered(kind("region"), &typo).size, Some(14.0), "a slot at the shipped value lets global through");
        st.set_style("continental", "size", StyleValue::Unset, &mut typo).unwrap();
        assert_eq!(typo[LabelClass::Continental.index()].size, 26.0);
    }

    /// Protects: Ruling JL. A range name's shipped style is larger (16 px against the landmark class's 11), upper case,
    /// spaced 0.30 em and haloed 2.5 px; a landmark's is untouched; the user's category and global styles win over it.
    /// MUTATION: the `if kind == LabelKind::Range` arm removed and this goes red.
    #[test]
    fn a_range_name_has_its_own_shipped_style_under_the_users() {
        let mut st = LabelStyleStore::default();
        let mut typo = LABEL_TYPOGRAPHY_DEFAULTS;
        let r = st.layered(kind("range"), &typo);
        assert_eq!((r.size, r.halo, r.tracking, r.case.as_deref()), (Some(16.0), Some(2.5), Some(0.30), Some("upper")));
        assert!(st.layered(kind("landmark"), &typo).is_empty());
        st.set_style("global", "case", StyleValue::Text("title".into()), &mut typo).unwrap();
        st.set_style("range", "size", StyleValue::Num(13.0), &mut typo).unwrap();
        let r = st.layered(kind("range"), &typo);
        assert_eq!((r.size, r.case.as_deref()), (Some(13.0), Some("title")));
    }

    /// Protects: the setter's refusals. an unbundled face, an unknown case, a colour that is not `#rrggbb`, a NaN and an
    /// unknown field are refused and nothing is stored; a size past the design's 34 px is clamped.
    #[test]
    fn the_setter_refuses_what_the_window_cannot_offer() {
        let mut s = LabelStyle::default();
        assert!(s.set("font", StyleValue::Text("Comic Sans".into())).is_err());
        assert!(s.set("case", StyleValue::Text("shout".into())).is_err());
        assert!(s.set("color", StyleValue::Text("red".into())).is_err());
        assert!(s.set("size", StyleValue::Num(f64::NAN)).is_err());
        assert!(s.set("weight", StyleValue::Num(700.0)).is_err());
        assert!(s.is_empty());
        assert_eq!(s.set("size", StyleValue::Num(99.0)), Ok(true));
        assert_eq!(s.size, Some(34.0));
    }

    /// Protects: the saved form. Nothing set saves nothing (`None`, so an older save re-saves byte-identical); a style,
    /// a class dial, a placement and a lock survive a JSON round trip exactly; a hand-edited unknown face is dropped on
    /// load. MUTATION: `if store.is_empty() && classes.is_empty() { return None }` removed and the first assert goes red.
    #[test]
    fn the_style_member_round_trips_and_is_absent_when_unset() {
        let mut typo = LABEL_TYPOGRAPHY_DEFAULTS;
        let mut st = LabelStyleStore::default();
        assert_eq!(StyleDoc::from_store(&st, &typo), None);
        st.set_style("global", "font", StyleValue::Text("Cinzel".into()), &mut typo).unwrap();
        st.set_style("region", "halo", StyleValue::Num(3.0), &mut typo).unwrap();
        st.set_style("river", "italic", StyleValue::Flag(false), &mut typo).unwrap();
        st.set_place(kind("landmark"), "pos", StyleValue::Text("tr".into())).unwrap();
        st.set_place(kind("river"), "off", StyleValue::Num(-0.5)).unwrap();
        st.set_lock(kind("lake"), Some(vec![("water|Lake A|1.50|2.50".into(), (3.25, 4.75))]), &[]);
        let doc = StyleDoc::from_store(&st, &typo).unwrap();
        let text = serde_json::to_string(&doc).unwrap();
        assert!(text.contains("\"classes\":{\"region\":{\"halo\":3.0}}"), "{text}");
        let (back, typo2) = serde_json::from_str::<StyleDoc>(&text).unwrap().into_store();
        assert_eq!(back, st);
        assert_eq!(typo2, typo);
        let bad: StyleDoc = serde_json::from_str(r#"{"v":1,"global":{"font":"Comic Sans","size":12.0},"kinds":{"moons":{"size":3.0}}}"#).unwrap();
        let (b, _) = bad.into_store();
        assert_eq!(b.global, LabelStyle { size: Some(12.0), ..Default::default() });
        assert!(b.kinds.is_empty());
    }

    /// Protects: LM-5/LM-6 placement storage. a value equal to today's is stored as absent (an untouched category stays
    /// absent, so "Automatic and no setting give today's digest"), the offset is clamped to the scope's -1.5..1.5, and an
    /// unlock deletes the category's records only. MUTATION: `.then_some(x)` -> `Some(x)` stores the river's 0.75 and
    /// the first assert goes red.
    #[test]
    fn placement_stores_only_departures_from_today() {
        let mut st = LabelStyleStore::default();
        st.set_place(kind("river"), "off", StyleValue::Num(0.75)).unwrap();
        st.set_place(kind("landmark"), "pos", StyleValue::Text("auto".into())).unwrap();
        st.set_place(kind("lake"), "other", StyleValue::Flag(false)).unwrap();
        assert!(st.is_empty(), "{st:?}");
        st.set_place(kind("lake"), "off", StyleValue::Num(9.0)).unwrap();
        assert_eq!(st.kind_place(kind("lake")).off, Some(1.5));
        assert!(st.set_place(kind("lake"), "pos", StyleValue::Text("zz".into())).is_err());
        st.set_lock(kind("lake"), Some(vec![("a".into(), (1.0, 1.0))]), &[]);
        st.set_lock(kind("range"), Some(vec![("b".into(), (2.0, 2.0))]), &[]);
        st.set_lock(kind("lake"), None, &["a".to_string()]);
        assert_eq!(st.locks.keys().cloned().collect::<Vec<_>>(), vec!["b".to_string()]);
        assert!(!st.kind_place(kind("lake")).lock);
    }

    /// Protects: `apply_case`, which changes the drawn string only; title case raises each word's first letter and keeps the rest.
    #[test]
    fn case_rules_change_the_drawn_string() {
        assert_eq!(apply_case("Lake of the north", Some("upper")), "LAKE OF THE NORTH");
        assert_eq!(apply_case("Lake of the north", Some("title")), "Lake Of The North");
        assert_eq!(apply_case("Aelel'ashade", Some("lower")), "aelel'ashade");
        assert_eq!(apply_case("Aelel'ashade", None), "Aelel'ashade");
    }
}
