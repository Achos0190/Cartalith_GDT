//! `LABEL_MANAGER_SCOPE.md` LM-3, LM-5 and LM-6 (Ruling JK, Ruling JL): the Label manager's style, placement and lock
//! calls across the gdext boundary, and the helper every label row producer uses to put the resolved style on its rows
//! (`labels_render_list`, `settlement_name_rows`, `river_name_rows`), so the shell draws what it is handed and keeps no
//! copy of the precedence (scope 4.4).
//!
//! Every write is **one undo step** (`anno_scope` over the labels store, whose snapshot holds the style store and the class
//! slots); a slider's samples merge into one step inside an `annotation_stream_begin` / `_end` gesture (the stream key is
//! the scope and field). A child module of `label_bridge` for the reason `generate.rs` gives. Must never change what the
//! generator emits or touch a label's own fields.

use godot::prelude::*;

use cartalith_civ::labels::{LabelClass, LabelTypography, MapLabel, LABEL_TYPOGRAPHY_DEFAULTS};

use super::style::{self, LabelStyle, RowStyle, StyleValue};
use super::{LabelBridge, LabelKind};
use crate::annotation_undo::AnnoStore;
use crate::WorldGen;

/// A Godot value as a style value: `null` unsets, a bool is a flag, a number a number, a string a string; anything else
/// is `None` (refused by the caller).
fn style_value(v: &Variant) -> Option<StyleValue> {
    match v.get_type() {
        VariantType::NIL => Some(StyleValue::Unset),
        VariantType::BOOL => v.try_to::<bool>().ok().map(StyleValue::Flag),
        VariantType::INT => v.try_to::<i64>().ok().map(|x| StyleValue::Num(x as f64)),
        VariantType::FLOAT => v.try_to::<f64>().ok().map(StyleValue::Num),
        VariantType::STRING | VariantType::STRING_NAME => Some(StyleValue::Text(v.to_string())),
        _ => None,
    }
}

/// The category named `key`, or `None`.
fn kind_of(key: &str) -> Option<LabelKind> {
    LabelKind::ALL.iter().copied().find(|k| k.key() == key)
}

/// A style's set fields as a dictionary (absent fields absent).
fn style_dict(s: &LabelStyle) -> VarDictionary {
    let mut d = VarDictionary::new();
    if let Some(v) = &s.font {
        d.set("font", v.as_str());
    }
    if let Some(v) = s.size {
        d.set("size", v);
    }
    if let Some(v) = &s.color {
        d.set("color", v.as_str());
    }
    if let Some(v) = s.halo {
        d.set("halo", v);
    }
    if let Some(v) = s.tracking {
        d.set("tracking", v);
    }
    if let Some(v) = s.italic {
        d.set("italic", v);
    }
    if let Some(v) = &s.case {
        d.set("case", v.as_str());
    }
    d
}

/// The class row a category draws over when no tier speaks: its class's live slot (a hand label's is the settlement
/// slot, its class's default), the range's the landmark slot.
fn base_class(kind: LabelKind) -> LabelClass {
    match kind {
        LabelKind::Continental => LabelClass::Continental,
        LabelKind::Region => LabelClass::Region,
        LabelKind::Settlement | LabelKind::Hand => LabelClass::Settlement,
        LabelKind::Lake | LabelKind::River => LabelClass::Water,
        LabelKind::Range | LabelKind::Landmark => LabelClass::Landmark,
    }
}

/// Puts `rs` on a renderer row `d` whose drawn name is `name`: each key only when the style sets it, so a row with no
/// style is exactly the row it was (the scope's switch-off equality, 4.8). The drawn text takes the case rule; the name
/// itself is never changed (the row keeps it as `name` when the case changed it, for any reader that needs the name).
pub(crate) fn put_row_style(d: &mut VarDictionary, rs: &RowStyle, name: &str) {
    if let Some(v) = &rs.font {
        d.set("font", v.as_str());
    }
    if let Some(v) = &rs.color {
        d.set("color", v.as_str());
        // The shell's preset treatment mixes a generated row's class ink toward its own; a style colour is the user's.
        d.set("own_ink", true);
    }
    if let Some(v) = rs.size {
        d.set("size", v);
    }
    if let Some(v) = rs.halo_em {
        d.set("halo_em", v);
    }
    if let Some(v) = rs.tracking_em {
        d.set("tracking_em", v);
    }
    if let Some(v) = rs.italic {
        d.set("italic", v);
    }
    if let Some(c) = &rs.case {
        let drawn = style::apply_case(name, Some(c.as_str()));
        if drawn != name {
            d.set("name", name);
            d.set("text", drawn.as_str());
        }
        d.set("case", c.as_str());
    }
}

/// Puts category `kind`'s placement `p` on a renderer row, each key only when set (LM-5, LM-6): `place` the fixed grid
/// place of a point category (landmark, settlement), `line_off` the line offset in em and `line_other` "try other places
/// along the line" of a line category (lake, river, range). A row of a category with nothing set is unchanged.
pub(crate) fn put_row_place(d: &mut VarDictionary, p: &style::LabelPlace, kind: LabelKind) {
    if let Some(pos) = &p.pos
        && matches!(kind, LabelKind::Landmark | LabelKind::Settlement)
    {
        d.set("place", pos.as_str());
    }
    if matches!(kind, LabelKind::Lake | LabelKind::River | LabelKind::Range) {
        if let Some(off) = p.off {
            d.set("line_off", off);
        }
        if p.other == Some(true) {
            d.set("line_other", true);
        }
    }
}

impl LabelBridge {
    /// The style row `lb` (category `kind`, its generated base `base` for a generated row, `None` for a hand row) draws
    /// with: the label's own font, colour and size win (scope 4.4 tier 1). A generated label carries its class's ink as
    /// its colour (`generate_labels` stamps it), so a colour equal to that ink is not the user's own; an override's size is
    /// its own only when it differs from the generated row's.
    pub(crate) fn row_style(&self, kind: LabelKind, lb: &MapLabel, base: Option<&MapLabel>) -> RowStyle {
        let class = self.typography[lb.class.index()];
        let own_font = lb.font.is_some();
        let own_color = match base {
            None => lb.color.is_some(),
            Some(_) => lb.color.as_deref().is_some_and(|c| c != class.ink),
        };
        let own_size = match base {
            None => true,
            Some(b) => lb.size != b.size,
        };
        self.style.resolve_row(kind, &self.typography, &class, own_font, own_color, own_size)
    }

    /// The keys of every generated row that is a range's name (Ruling JI: a landmark row at a `ranges` anchor).
    pub(crate) fn range_keys(&self) -> std::collections::HashSet<String> {
        self.generated
            .iter()
            .flat_map(|g| g.labels.iter())
            .filter(|g| LabelKind::of_generated(g.class, g.x, g.y, &self.ranges) == LabelKind::Range)
            .map(super::auto_key)
            .collect()
    }

    /// The category of a generated row by its key and class (a range by `ranges`, a lake by its Water class).
    pub(crate) fn kind_of_generated_key(&self, key: &str, class: LabelClass, ranges: &std::collections::HashSet<String>) -> LabelKind {
        match class {
            LabelClass::Landmark if ranges.contains(key) => LabelKind::Range,
            c => LabelKind::of_generated(c, f64::NAN, f64::NAN, &[]),
        }
    }

    /// Every manager key of category `kind` (the records a Lock of that category owns).
    fn keys_of_kind(&self, kind: LabelKind) -> Vec<String> {
        self.manager_rows().into_iter().filter(|r| r.kind == kind).map(|r| r.key).collect()
    }
}

#[godot_api(secondary)]
impl WorldGen {
    /// `LABEL_MANAGER_SCOPE.md` LM-3: the style panel's state. `global` and `kinds` (category key to the fields that scope
    /// sets itself; for a category that is a class, its slot's size, halo and spacing when they differ from the shipped
    /// table), `effective` (scope to every field's value in force, for the controls: the tiers under the scope down to the
    /// class row, `font` `""` for the default face and `case` `""` for as written), `place` (category to `{pos, off, other,
    /// lock}`, each in force: `pos` `"auto"` when unset, `off` today's offset when unset), `locked_n` (category to its
    /// lock records), and the vocabularies `fonts`, `cases`, `positions`, `offset_range`. Empty before any world. Reads only.
    #[func]
    fn label_style_state(&self) -> VarDictionary {
        let Some(b) = self.labels.as_ref() else { return VarDictionary::new() };
        let st = &b.style;
        let mut kinds = VarDictionary::new();
        let mut effective = VarDictionary::new();
        let mut place = VarDictionary::new();
        let mut locked_n = VarDictionary::new();
        let full = |s: &LabelStyle, t: &LabelTypography, ink: &str| -> VarDictionary {
            let mut d = VarDictionary::new();
            d.set("font", s.font.clone().unwrap_or_default().as_str());
            d.set("size", s.size.unwrap_or(t.size));
            d.set("color", s.color.clone().unwrap_or_else(|| ink.to_string()).as_str());
            d.set("halo", s.halo.unwrap_or(t.halo));
            d.set("tracking", s.tracking.unwrap_or(t.tracking));
            d.set("italic", s.italic.unwrap_or(t.italic));
            d.set("case", s.case.clone().unwrap_or_default().as_str());
            d
        };
        let rows = b.manager_rows();
        for k in LabelKind::ALL {
            let c = base_class(k);
            let t = b.typography[c.index()];
            let ink = if k == LabelKind::Hand { cartalith_civ::labels::DEFAULT_LABEL_COLOR } else { t.ink };
            let mut own = style_dict(&st.kind_style(k));
            if let Some(cc) = style::class_of_kind(k) {
                let (now, shipped) = (b.typography[cc.index()], LABEL_TYPOGRAPHY_DEFAULTS[cc.index()]);
                for (f, a, z) in [("size", now.size, shipped.size), ("halo", now.halo, shipped.halo), ("tracking", now.tracking, shipped.tracking)] {
                    if a != z {
                        own.set(f, a);
                    }
                }
            }
            kinds.set(k.key(), &own);
            effective.set(k.key(), &full(&st.layered(k, &b.typography), &t, ink));
            let p = st.kind_place(k);
            let mut pd = VarDictionary::new();
            pd.set("pos", p.pos.clone().unwrap_or_else(|| "auto".into()).as_str());
            pd.set("off", p.off.unwrap_or_else(|| style::default_line_offset(k)));
            pd.set("other", p.other.unwrap_or(false));
            pd.set("lock", p.lock);
            place.set(k.key(), &pd);
            let n = rows.iter().filter(|r| r.kind == k && b.lock_of(&r.key).is_some()).count();
            locked_n.set(k.key(), n as i64);
        }
        let settlement = b.typography[LabelClass::Settlement.index()];
        effective.set("global", &full(&st.global, &settlement, settlement.ink));
        let fonts: PackedStringArray = style::LABEL_FONTS.iter().map(|s| GString::from(*s)).collect();
        let cases: PackedStringArray = style::LABEL_CASES.iter().map(|s| GString::from(*s)).collect();
        let positions: PackedStringArray = style::PLACE_POSITIONS.iter().map(|s| GString::from(*s)).collect();
        let mut out = vdict! { "global" => &style_dict(&st.global), "kinds" => &kinds, "effective" => &effective,
            "place" => &place, "locked_n" => &locked_n, "fonts" => &fonts, "cases" => &cases, "positions" => &positions };
        out.set("offset_range", &varray![style::LINE_OFFSET_RANGE.0, style::LINE_OFFSET_RANGE.1]);
        out
    }

    /// `LABEL_MANAGER_SCOPE.md` LM-3: writes one style field of `scope` (`"global"` or a category key) to `value` (`null`
    /// unsets it: the scope inherits again). A continent's, region's or settlement's size, halo and spacing are their
    /// class slot (Q4), shared with the CARTO dock's dials; a class size change re-stamps the generated rows at once. One
    /// undo step; inside an `annotation_stream_begin` gesture a slider's samples on one field merge into one. Returns
    /// `{ok, changed, reason}`; `reason` says why a value was refused (an unbundled face, a malformed colour, ...).
    #[func]
    fn label_style_set(&mut self, scope: GString, field: GString, value: Variant) -> VarDictionary {
        let (scope, field) = (scope.to_string(), field.to_string());
        let Some(v) = style_value(&value) else {
            return vdict! { "ok" => false, "changed" => false, "reason" => format!("{field} does not take that value") };
        };
        if self.labels.is_none() {
            return vdict! { "ok" => false, "changed" => false, "reason" => "There is no world to style yet." };
        }
        let what = if scope == "global" { "all labels".to_string() } else { format!("{} labels", scope) };
        let label = format!("Style {what}: {field}");
        let res = self.anno_scope(AnnoStore::Labels, label, Some(format!("style:{scope}:{field}")), None, |s| {
            // FX-06, cannot fire: `labels` was checked above and `anno_scope` runs this closure before anything else that writes.
            let b = s.labels.as_mut().expect("checked above");
            let sizes = b.typography.map(|t| t.size);
            let r = b.style.set_style(&scope, &field, v, &mut b.typography);
            if b.typography.map(|t| t.size) != sizes {
                b.restamp_class_sizes();
            }
            r
        });
        match res {
            Ok(changed) => vdict! { "ok" => true, "changed" => changed, "reason" => "" },
            Err(reason) => vdict! { "ok" => false, "changed" => false, "reason" => reason },
        }
    }

    /// `LABEL_MANAGER_SCOPE.md` LM-3: "Reset this scope" (`scope` a category or `"global"`) or "Reset all styles"
    /// (`"all"`). Placements and locks are kept (they have their own toggles); one undo step. Returns whether anything
    /// changed.
    #[func]
    fn label_style_reset(&mut self, scope: GString) -> bool {
        let scope = scope.to_string();
        if self.labels.is_none() {
            return false;
        }
        let label = if scope == "all" { "Reset all label styles".to_string() } else { format!("Reset label style: {scope}") };
        self.anno_scope(AnnoStore::Labels, label, None, None, |s| {
            // FX-06, cannot fire: as in `label_style_set`.
            let b = s.labels.as_mut().expect("checked above");
            let sizes = b.typography.map(|t| t.size);
            let changed = b.style.reset_style(&scope, &mut b.typography);
            if b.typography.map(|t| t.size) != sizes {
                b.restamp_class_sizes();
            }
            changed
        })
    }

    /// `LABEL_MANAGER_SCOPE.md` LM-5 and LM-6: writes one placement field of category `kind`: `pos` (a grid place, or
    /// `"auto"`), `off` (the line offset in em), `other` (try other places along the line). One undo step (a slider's
    /// samples merge inside a gesture). Returns `{ok, changed, reason}`.
    #[func]
    fn label_place_set(&mut self, kind: GString, field: GString, value: Variant) -> VarDictionary {
        let (kind_s, field) = (kind.to_string(), field.to_string());
        let (Some(k), Some(v)) = (kind_of(&kind_s), style_value(&value)) else {
            return vdict! { "ok" => false, "changed" => false, "reason" => format!("no placement {field} for {kind_s:?}") };
        };
        if self.labels.is_none() {
            return vdict! { "ok" => false, "changed" => false, "reason" => "There is no world yet." };
        }
        let label = format!("Placement of {kind_s} labels: {field}");
        let res = self.anno_scope(AnnoStore::Labels, label, Some(format!("place:{kind_s}:{field}")), None, |s| {
            // FX-06, cannot fire: as in `label_style_set`.
            s.labels.as_mut().expect("checked above").style.set_place(k, &field, v)
        });
        match res {
            Ok(changed) => vdict! { "ok" => true, "changed" => changed, "reason" => "" },
            Err(reason) => vdict! { "ok" => false, "changed" => false, "reason" => reason },
        }
    }

    /// `LABEL_MANAGER_SCOPE.md` LM-5, Lock per category (Q7 at its default): `on` records where each label of category
    /// `kind` stands now, `points` (manager key to a `Vector2` in grid cells, as the shell measured it: the engine cannot
    /// know a live-shifted place); off deletes the category's records. A locked label is placed by hand in the live pass
    /// (never moved, never suppressed) across regenerates and a save. One undo step. Returns how many records the category
    /// holds after the call.
    #[func]
    fn label_lock_set(&mut self, kind: GString, on: bool, points: VarDictionary) -> i64 {
        let Some(k) = kind_of(&kind.to_string()) else { return 0 };
        if self.labels.is_none() {
            return 0;
        }
        let pts: Option<Vec<(String, (f64, f64))>> = on.then(|| {
            points
                .iter_shared()
                .filter_map(|(key, p)| p.try_to::<Vector2>().ok().map(|p| (key.to_string(), (p.x as f64, p.y as f64))))
                .collect()
        });
        let label = format!("{} {} labels", if on { "Lock" } else { "Unlock" }, k.key());
        self.anno_scope(AnnoStore::Labels, label, None, None, |s| {
            // FX-06, cannot fire: as in `label_style_set`.
            let b = s.labels.as_mut().expect("checked above");
            let keys = b.keys_of_kind(k);
            // A lake's lock can be stored under a key of another run (OG-11d), so all of the category go.
            let mut old = if k == LabelKind::Lake { b.lake_locks() } else { Vec::new() };
            // And those kept under a key one of the category had before the two sides of the date line had one name.
            old.extend(b.old_locks().into_iter().filter(|o| keys.contains(&o.1)).map(|o| o.0));
            b.style.set_lock(k, pts, &[&keys[..], &old].concat());
            b.settle_lakes();
            keys.iter().filter(|key| b.lock_of(key).is_some()).count() as i64
        })
    }

    /// `cartalith_civ::labels::line_label_layouts` for one stretch (LM-6, "try other places along the line"): up to `max`
    /// placements in rank order, each `[x, y, angle, ...]` per glyph as `line_label_layout` answers one. Empty when none.
    /// Pure.
    #[func]
    fn line_label_layouts(&self, points: PackedVector2Array, advances: PackedFloat64Array, offset: f64, max: i64) -> Array<PackedFloat64Array> {
        let line: Vec<(f64, f64)> = points.as_slice().iter().map(|p| (p.x as f64, p.y as f64)).collect();
        cartalith_civ::labels::line_label_layouts(&line, advances.as_slice(), offset, max.max(0) as usize)
            .into_iter()
            .map(|g| g.iter().flat_map(|c| [c.x, c.y, c.angle]).collect::<PackedFloat64Array>())
            .collect()
    }
}

/// Unit tests for the Godot-free helpers above.
#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_civ::labels::{LabelCandidate, LabelClass};

    /// A bridge holding two generated rows, a lake and a region, placed with the
    /// cull off so both survive; the tests below find each by its class.
    fn world() -> LabelBridge {
        let mut b = LabelBridge::new();
        let cands = vec![
            LabelCandidate { class: LabelClass::Water, name: "Lake Ora".into(), x: 10.5, y: 10.5, weight: 5.0 },
            LabelCandidate { class: LabelClass::Region, name: "Vael".into(), x: 40.5, y: 40.5, weight: 5.0 },
        ];
        b.gen_settings.cull = None;
        b.place(&cands);
        b
    }

    /// Protects: the row style's own-edit tier on a generated row. the class ink a generated row carries is not the
    /// user's colour (a category colour reaches it), and an override that changed the size keeps it against a category
    /// size. MUTATION: `own_color` for a generated row as `lb.color.is_some()` and the category colour never reaches a
    /// generated lake; this goes red.
    #[test]
    fn a_generated_rows_class_ink_is_not_an_own_colour() {
        let mut b = world();
        let mut typo = b.typography;
        b.style.set_style("lake", "color", StyleValue::Text("#ff0000".into()), &mut typo).unwrap();
        b.style.set_style("lake", "size", StyleValue::Num(20.0), &mut typo).unwrap();
        let lake = b.generated.as_ref().unwrap().labels.iter().find(|l| l.class == LabelClass::Water).unwrap().clone();
        let rs = b.row_style(LabelKind::Lake, &lake, Some(&lake));
        assert_eq!((rs.color.as_deref(), rs.size), (Some("#ff0000"), Some(20.0)));
        let mut edited = lake.clone();
        edited.size = 9.0;
        edited.color = Some("#00ff00".into());
        let rs = b.row_style(LabelKind::Lake, &edited, Some(&lake));
        assert_eq!((rs.color, rs.size), (None, None), "the user's own colour and size stand");
    }

    /// Protects: the restamp a class-size write makes (Q4). the generated region row's size follows its slot at once.
    /// MUTATION: `restamp_class_sizes`' body emptied and this goes red.
    #[test]
    fn a_class_size_write_restamps_the_generated_rows() {
        let mut b = world();
        let mut typo = b.typography;
        b.style.set_style("region", "size", StyleValue::Num(24.0), &mut typo).unwrap();
        b.typography = typo;
        b.restamp_class_sizes();
        let region = b.generated.as_ref().unwrap().labels.iter().find(|l| l.class == LabelClass::Region).unwrap();
        assert_eq!(region.size, 24.0);
    }
}
