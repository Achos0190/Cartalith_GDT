//! The custom-religion library's `#[func]` surface -- `FACTION_HUB_DESIGN.md`
//! §6, phase **R1** ("named variants").
//!
//! A custom religion is a [`ReligionDef`] in `CivData::religions`; a faction
//! picks one by storing `custom:<id>` as its religion
//! (`civ_set_faction_field(f, "religion", "custom:3")`). Its engine behaviour
//! is its `base_key`'s: every engine reader resolves through
//! `ReligionLibrary::engine_key` (`FactionRoster::engine_religions` /
//! `has_religion_flags`). **Since FH-R2 R2-3 (2026-10-24)** a custom religion
//! may also override its base's axes ([`axes_from_dict`], the `axes` field of
//! `civ_edit_religion`); the belief layer reads the exclusivity and
//! membership overrides in the holding faction's territory
//! (`CivData::belief_regime`), and nothing else reads any override. An
//! unedited custom religion still changes no generated output.
//!
//! The four funcs follow the roster's `civ_*` naming. Each mutation validates
//! before it writes ([`ReligionLibrary`]'s rule) and answers with a
//! dictionary carrying `ok` and, on refusal, a plain-English `error` -- the
//! shell shows that text rather than inventing its own reason. Before any
//! `generate()` there is no civilisation layer and every call refuses.
//!
//! The logic sits in the pure `CivData` methods of `cartalith_civ::pipeline` so
//! `cargo test` can reach it; a `#[func]` cannot run without a live engine (`lib.rs`'s
//! `civ_merge_tests` states why).

use godot::prelude::*;

pub(crate) use cartalith_civ::pipeline::custom_religion_name;
use cartalith_civ::religion_library::{custom_religion_key, ReligionError};
use cartalith_civ::religion_profile::{
    religion_profile, AxisOverrides, AxisValue, Exclusivity, Institution, Locus, Membership, WorshipObject,
};
use cartalith_civ::roster::CIV_RELIGIONS;

use crate::WorldGen;

/// Answer for a call made before any world exists. Not a library error: there
/// is no library yet, because there is no roster for it to serve.
const NO_CIV: &str = "Generate a world first: custom religions belong to its factions.";

/// A colour channel from GDScript, or `None` outside `0..=255`. Refused rather
/// than clamped: a clamped 300 would store a colour nobody chose.
fn channel(v: i64) -> Option<u8> {
    u8::try_from(v).ok()
}

/// `(r, g, b)` from three GDScript ints, or the refusal text.
fn colour_from(r: i64, g: i64, b: i64) -> Result<(u8, u8, u8), String> {
    match (channel(r), channel(g), channel(b)) {
        (Some(r), Some(g), Some(b)) => Ok((r, g, b)),
        _ => Err("A colour channel must be a whole number from 0 to 255.".to_string()),
    }
}

/// A religion id from GDScript. Ids are `u32` from `1`; anything else names
/// no religion, which the library reports in its own words.
fn id_from(id: i64) -> u32 {
    // 0 is never issued, so an out-of-range id maps to "no such religion".
    u32::try_from(id).unwrap_or(0)
}

/// The editor's names for axes 1-5, in display order: `(field key, label,
/// read by the simulation)`. The third member is what the shell's note says
/// ("belief spread reads exclusivity and membership; the rest are recorded"),
/// so the words cannot drift from `AxisOverrides::touches_belief`.
pub(crate) const AXIS_FIELDS: [(&str, &str, bool); 5] = [
    ("object", "Object of worship", false),
    ("exclusivity", "Exclusivity", true),
    ("membership", "Membership", true),
    ("locus", "Locus", false),
    ("institution", "Institution", false),
];

/// `{axis: value_key}` for the overridden axes of `o` (absent = "as base").
pub(crate) fn axes_dict(o: &AxisOverrides) -> VarDictionary {
    let mut d = VarDictionary::new();
    if let Some(v) = o.object {
        d.set("object", v.key());
    }
    if let Some(v) = o.exclusivity {
        d.set("exclusivity", v.key());
    }
    if let Some(v) = o.membership {
        d.set("membership", v.key());
    }
    if let Some(v) = o.locus {
        d.set("locus", v.key());
    }
    if let Some(v) = o.institution {
        d.set("institution", v.key());
    }
    d
}

/// One axis value from the shell: `""` is "as base" (`Ok(None)`); a known key
/// is `Ok(Some)`; anything else is refused with the axis named.
fn axis_from<T: AxisValue>(axis: &str, v: &str) -> Result<Option<T>, String> {
    if v.is_empty() {
        return Ok(None);
    }
    T::from_key(v).map(Some).ok_or_else(|| format!("\"{v}\" is not a value of {axis}."))
}

/// The shell's `axes` dictionary as overrides. Replaces wholesale: an axis the
/// dictionary does not name is "as base", so the editor always sends all five
/// (an empty string for "as base"). An unknown axis name, a non-text value or
/// an unknown value key refuses the whole edit.
pub(crate) fn axes_from_dict(d: &VarDictionary) -> Result<AxisOverrides, String> {
    let mut o = AxisOverrides::default();
    for (k, v) in d.iter_shared() {
        let k = k.to_string();
        let v = v.try_to::<GString>().map_err(|_| format!("Belief \"{k}\" must be text."))?.to_string();
        match k.as_str() {
            "object" => o.object = axis_from::<WorshipObject>(&k, &v)?,
            "exclusivity" => o.exclusivity = axis_from::<Exclusivity>(&k, &v)?,
            "membership" => o.membership = axis_from::<Membership>(&k, &v)?,
            "locus" => o.locus = axis_from::<Locus>(&k, &v)?,
            "institution" => o.institution = axis_from::<Institution>(&k, &v)?,
            _ => return Err(format!("\"{k}\" is not a religion belief.")),
        }
    }
    Ok(o)
}

/// A built-in religion's own axes as `{axis: value_key}` (locus joined by
/// `+`, e.g. `portable+civic`), omitting every axis its profile leaves
/// unclassified -- what the editor shows as "as base (...)". Empty for `none`.
pub(crate) fn base_axes_dict(key: &str) -> VarDictionary {
    let mut d = VarDictionary::new();
    let Some(p) = religion_profile(key) else { return d };
    if let Some(v) = p.object {
        d.set("object", v.key());
    }
    d.set("exclusivity", p.exclusivity.key());
    if let Some(v) = p.membership {
        d.set("membership", v.key());
    }
    if !p.locus.is_empty() {
        let l: Vec<&str> = p.locus.iter().map(|v| v.key()).collect();
        d.set("locus", l.join("+").as_str());
    }
    if let Some(v) = p.institution {
        d.set("institution", v.key());
    }
    d
}

/// `[{key, label}]` for one axis' values, in `ALL` order.
fn axis_values<T: AxisValue>() -> Array<VarDictionary> {
    T::ALL.iter().map(|v| vdict! { "key" => v.key(), "label" => v.label() }).collect()
}

/// The refusal dictionary every mutation returns on failure.
fn refused(error: impl Into<String>) -> VarDictionary {
    vdict! { "ok" => false, "error" => error.into() }
}

#[godot_api(secondary)]
impl WorldGen {
    /// The project's custom religions, in creation order, as
    /// `{id, key, name, base_key, base_label, color_r, color_g, color_b,
    /// notes, used_by, axes}` -- `key` is the `custom:<id>` a faction stores,
    /// `base_label` the built-in's `CIV_RELIGIONS` label (what it behaves
    /// as), `used_by` the faction ids holding it (a delete is refused while
    /// it is non-empty), `axes` its FH-R2 R2-3 overrides as `{axis: value}`
    /// with only the overridden axes present (empty = behaves as its base).
    /// Empty before any `generate()`.
    #[func]
    fn civ_custom_religions(&self) -> Array<VarDictionary> {
        let Some(civ) = self.civ.as_ref() else { return Array::new() };
        civ.religions
            .defs()
            .iter()
            .map(|d| {
                let base_label = CIV_RELIGIONS
                    .iter()
                    .find(|(k, _)| *k == d.base_key)
                    .map_or(d.base_key.as_str(), |(_, l)| *l);
                let used_by: PackedInt32Array =
                    civ.religion_users(d.id).into_iter().map(|i| i as i32).collect();
                vdict! {
                    "id" => d.id as i64,
                    "key" => custom_religion_key(d.id),
                    "name" => d.name.as_str(),
                    "base_key" => d.base_key.as_str(),
                    "base_label" => base_label,
                    "color_r" => d.colour.0 as i64,
                    "color_g" => d.colour.1 as i64,
                    "color_b" => d.colour.2 as i64,
                    "notes" => d.notes.as_str(),
                    "used_by" => &used_by,
                    "axes" => &axes_dict(&d.axes),
                }
            })
            .collect()
    }

    /// Creates a custom religion behaving as `base_key` (one of the
    /// built-ins). `{ok: true, id, key}` or `{ok: false, error}`; the name is
    /// trimmed and must be unique (case-insensitive) against the built-ins and
    /// the other custom religions. Assigning it to a faction is a separate
    /// `civ_set_faction_field(f, "religion", key)`.
    #[func]
    fn civ_add_religion(
        &mut self,
        name: GString,
        base_key: GString,
        color_r: i64,
        color_g: i64,
        color_b: i64,
        notes: GString,
    ) -> VarDictionary {
        let Some(civ) = self.civ.as_mut() else { return refused(NO_CIV) };
        let colour = match colour_from(color_r, color_g, color_b) {
            Ok(c) => c,
            Err(e) => return refused(e),
        };
        match civ.religions.create(&name.to_string(), &base_key.to_string(), colour, &notes.to_string()) {
            Ok(id) => vdict! { "ok" => true, "id" => id as i64, "key" => custom_religion_key(id) },
            Err(e) => refused(e.to_string()),
        }
    }

    /// Edits custom religion `id`. `fields` may carry `name`, `base_key`,
    /// `notes` (Strings), `color_r`/`color_g`/`color_b` (all three
    /// together) and, since FH-R2 R2-3, `axes`: a Dictionary of the five
    /// beliefs (`object`, `exclusivity`, `membership`, `locus`,
    /// `institution`), each a value key from `civ_religion_axes_vocabulary()`
    /// or `""` for "as base", replacing the overrides wholesale. An unknown
    /// key, a wrongly typed value or a partial colour is refused.
    /// All-or-nothing across every member: `{ok: true}` or
    /// `{ok: false, error}` with nothing written. A new `base_key` changes
    /// what every faction holding it behaves as, and so invalidates a belief
    /// run seeded from the old one (`CivData::belief_key` covers the resolved
    /// column); an axis edit applies from the next run.
    #[func]
    fn civ_edit_religion(&mut self, id: i64, fields: VarDictionary) -> VarDictionary {
        let Some(civ) = self.civ.as_mut() else { return refused(NO_CIV) };
        const KNOWN: [&str; 7] = ["name", "base_key", "notes", "color_r", "color_g", "color_b", "axes"];
        for (k, _) in fields.iter_shared() {
            let k = k.to_string();
            if !KNOWN.contains(&k.as_str()) {
                return refused(format!("\"{k}\" is not a religion field."));
            }
        }
        let get_s = |k: &str| -> Result<Option<String>, String> {
            match fields.get(k) {
                None => Ok(None),
                Some(v) => v
                    .try_to::<GString>()
                    .map(|g| Some(g.to_string()))
                    .map_err(|_| format!("\"{k}\" must be text.")),
            }
        };
        let get_i = |k: &str| -> Result<Option<i64>, String> {
            match fields.get(k) {
                None => Ok(None),
                Some(v) => v.try_to::<i64>().map(Some).map_err(|_| format!("\"{k}\" must be a whole number.")),
            }
        };
        let parsed = (|| -> Result<_, String> {
            let name = get_s("name")?;
            let base = get_s("base_key")?;
            let notes = get_s("notes")?;
            let colour = match (get_i("color_r")?, get_i("color_g")?, get_i("color_b")?) {
                (None, None, None) => None,
                (Some(r), Some(g), Some(b)) => Some(colour_from(r, g, b)?),
                _ => return Err("A colour needs all three channels.".to_string()),
            };
            let axes = match fields.get("axes") {
                None => None,
                Some(v) => {
                    let d = v.try_to::<VarDictionary>().map_err(|_| "\"axes\" must be a dictionary.".to_string())?;
                    Some(axes_from_dict(&d)?)
                }
            };
            Ok((name, base, notes, colour, axes))
        })();
        let (name, base, notes, colour, axes) = match parsed {
            Ok(p) => p,
            Err(e) => return refused(e),
        };
        match civ.religion_edit(id_from(id), name.as_deref(), base.as_deref(), colour, notes.as_deref(), axes) {
            Ok(()) => vdict! { "ok" => true },
            Err(e) => refused(e.to_string()),
        }
    }

    /// FH-R2 R2-3's editor vocabulary: one row per axis 1-5, in display
    /// order, as `{key, label, read, values: [{key, label}]}`. `read` is
    /// whether the simulation reads the axis today (exclusivity and
    /// membership, the belief layer); the other three are recorded and shown
    /// only, and the shell says so rather than implying they do something.
    #[func]
    fn civ_religion_axes_vocabulary(&self) -> Array<VarDictionary> {
        AXIS_FIELDS
            .iter()
            .map(|&(key, label, read)| {
                let values = match key {
                    "object" => axis_values::<WorshipObject>(),
                    "exclusivity" => axis_values::<Exclusivity>(),
                    "membership" => axis_values::<Membership>(),
                    "locus" => axis_values::<Locus>(),
                    _ => axis_values::<Institution>(),
                };
                vdict! { "key" => key, "label" => label, "read" => read, "values" => &values }
            })
            .collect()
    }

    /// Deletes custom religion `id` -- **refused while any faction holds
    /// it**, with `used_by` naming those faction ids so the shell can say
    /// who. `{ok: true}` or `{ok: false, error, used_by?}`. The id is never
    /// issued again in this project.
    #[func]
    fn civ_delete_religion(&mut self, id: i64) -> VarDictionary {
        let Some(civ) = self.civ.as_mut() else { return refused(NO_CIV) };
        match civ.religion_delete(id_from(id)) {
            Ok(_) => vdict! { "ok" => true },
            Err(e) => {
                let mut d = refused(e.to_string());
                if let ReligionError::InUse(users) = &e {
                    let ids: PackedInt32Array = users.iter().map(|&i| i as i32).collect();
                    d.set("used_by", &ids);
                }
                d
            }
        }
    }
}
