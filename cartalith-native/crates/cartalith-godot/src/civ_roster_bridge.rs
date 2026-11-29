//! The mutable civ **roster** state — `PARITY_AUDIT.md` §5 items 2, 3, 7, 9
//! and 10, and `GUI_GAP_REGISTER.md` CV-07/MS-13/ED-03.
//!
//! Deliberately **free of any `godot` dependency**, the same isolation
//! `civ_tools_bridge.rs` and `sculpt_bridge.rs` argue for: `lib.rs` owns
//! the thin `Variant` conversion and the `#[func]` surface, this module
//! owns the state and the pure helpers, with its own `#[cfg(test)]` suite
//! exercised by `cargo test -p cartalith-godot`.
//!
//! ## Why the roster lives here and not in `cartalith-civ`
//!
//! Because `cartalith-civ` is stateless (`ARCHITECTURE.md`), exactly as
//! `next_tid` and `CivTools::territory_base` already are. The reference
//! keeps six parallel arrays — `CIV_FACTIONS`, `civFactionNames`,
//! `civFactionCulture`, `civFactionReligion`, `civFactionGovernment`,
//! `civFactionAgTech` — all mutated in place by `_civAddFaction` /
//! `_civRemoveFaction` (reference lines 14644-14672). One [`FactionEntry`]
//! per index replaces the five arrays; the *vocabularies* those fields are
//! constrained to are the reference's own tables in
//! `cartalith_civ::roster`, read from there rather than transcribed.
//!
//! ## Why place edits live here too, keyed by `tid`
//!
//! `_civPopulatePlaceEditor` (reference 16694) edits nine things. Four —
//! name, kind, faction, population — are real `NamedSettlement` fields and
//! are written straight onto it. The other five — specialisation,
//! traits, history, an `umAge` override and an `umWalls` override — have no
//! field on `NamedSettlement` at all, and adding them would touch every one
//! of the ~15 places that struct is constructed (mostly tests in three
//! crates) for data the engine does not read.
//!
//! So they go in [`PlaceExtras`], a side table keyed by **`tid`**, not by
//! index: an index is invalidated by the very delete this module exists to
//! add, while `tid` is the stable identity `TIMELINE_SCOPE.md` milestone 1
//! already built for exactly this reason.
//!
//! **What that costs, stated rather than hidden:** an edited
//! `specialisation` does *not* reach `civ_faction_aggregates`' sector
//! output, even though `FactionPlace::specialisation` is a field it reads.
//! Wiring it would change already-golden economy numbers on a user edit,
//! which is a decision, not a detail — see `GUI_GAP_REGISTER.md` ED-03.
//! An edited `umWalls`/`umAge`, by contrast, **does** reach the engine, and
//! this paragraph said the opposite until 2026-09-03. Its reason -- "their
//! only consumers are urban-morphology functions (`_umWallSpec`,
//! `_umInferAge`) that milestones 8-17 have not ported" -- stopped being
//! true when those milestones landed. Both are read today by
//! `civ_military_bridge::defences` (`um_wall_spec`/`um_infer_walls` per
//! settlement) and by `urban_bridge::urban_layouts` and
//! `::settlement_diagnostics`, the last of which hands them to
//! `cartalith_civ::urban_adapter::settlement_layout_with` as
//! `PlaceOverrides::walls_override`/`age_override`, so an ED-03 edit changes
//! the generated town.

use std::collections::HashMap;

use cartalith_civ::NamedSettlement;
use cartalith_civ::religion_library::{ReligionChoice, ReligionLibrary};
use cartalith_civ::roster::{
    AG_TECH_LEVELS, CIV_FACTION_BASE, CIV_GOVERNMENTS, CIV_RELIGIONS, CIV_SPECIALISATIONS,
    CIV_TRAITS, civ_default_government, civ_default_religion, civ_faction_color, has_key,
};

/// One roster row. Index 0 is the reference's fixed "Unclaimed" entry and
/// is never removable.
#[derive(Debug, Clone, PartialEq)]
pub struct FactionEntry {
    /// `civFactionNames[i]`.
    pub name: String,
    /// `civFactionCulture[i]` — a `cartalith_civ::CIV_CULTURES` key.
    pub culture: String,
    /// `civFactionReligion[i]`. The reference always seeds `"none"`; this
    /// port instead assigns a real default via
    /// [`cartalith_civ::roster::civ_default_religion`] for every index but
    /// `0` ("Unclaimed" stays `"none"`), authorised 2026-09-23 — see
    /// [`FactionEntry::default_for`].
    pub religion: String,
    /// `civFactionGovernment[i]`. The reference seeds index 0 `"none"` and
    /// every other index `"monarchy"` (line 14805); this port instead
    /// spreads a real default across [`CIV_GOVERNMENTS`] via
    /// [`cartalith_civ::roster::civ_default_government`] for every index but
    /// `0`, authorised 2026-09-23 — see [`FactionEntry::default_for`].
    pub government: String,
    /// `civFactionAgTech[i]`, default `"traditionalAgrarian"`.
    pub ag_tech: String,
    /// `CIV_FACTIONS[i][1]` for the base seven, `_civFactionColor(i)` past
    /// them — the reference's own rule, so an appended faction stays
    /// visually distinct without a colour picker.
    pub color: (u8, u8, u8),
    /// The user's own identity colour for this faction, or `None` for
    /// "whatever the palette rule gives it" — `GUI_GAP_REGISTER.md`
    /// **CV-21**, and v3's CIVIL-owns-the-colour half.
    ///
    /// **Why this is a second field rather than a write into [`color`]
    /// above.** `color` is the *reference's* table, and this port does not
    /// render in it: `lib.rs`'s `FACTION_RGB` (Okabe-Ito, colourblind-safe)
    /// is what territory and the political-control field actually draw,
    /// a divergence that predates this module and is disclosed at both
    /// ends. Overwriting `color` would silently make the reference table
    /// the render palette for edited factions and not for unedited ones —
    /// two rules in one roster. So the override is its own field, the
    /// render rule is untouched at rest, and `None` is exactly today's
    /// behaviour.
    pub color_override: Option<(u8, u8, u8)>,
    /// IN-13 tariffs this faction levies **as importer**, keyed by the
    /// exporting faction's id: rate `0..=1` (Ruling AE,
    /// `LARGE_ITEM_RULINGS.md`). Its own relationship field, deliberately
    /// not `civ_faction_relations`' score, which is documented as not
    /// diplomacy. Stored on the importer's row because a tariff is the
    /// importer's policy; `(a, b)` and `(b, a)` are independent.
    ///
    /// Empty is the default and the untariffed match. A row is never kept
    /// at `0.0` — [`FactionRoster::set_tariff`] removes it — so an
    /// unedited roster saves exactly as it did before this field existed.
    pub tariffs: std::collections::BTreeMap<usize, f64>,
    /// This faction's own currency (Ruling R, kept by AR; Ruling AU: the
    /// user types the rate, the engine only converts). See
    /// [`FactionCurrency`] for what an unset member means.
    pub currency: FactionCurrency,
    /// FH-R2 R2-6: this faction's religious policy, a
    /// [`cartalith_civ::religious_policy::CIV_RELIGIOUS_POLICIES`] key.
    /// `"plural"` (the neutral default, `FH_R2_PLAN.md` Q7's default) for
    /// every row a fresh world or a pre-R2-6 archive makes. Kept as the
    /// stored string, like `religion`: a key this build does not know (a
    /// newer archive's) is preserved on write-back and read by the belief
    /// layer as no modifier, never rewritten to a known one.
    pub religious_policy: String,
}

/// A faction's currency: its name, its symbol, and the rate it is quoted at
/// against Ruling AB's world price index -- units of this currency per one
/// index unit (`cartalith_civ::currency`'s own doc says why every rate is
/// quoted against that one unit).
///
/// **Every member is `None` until the user types it, and `None` is kept
/// distinct from any value.** A fresh faction has no currency anyone chose,
/// so nothing here pretends it does; readers show the derived stand-in
/// *as* a default ([`FactionCurrency::effective_rate`] and friends say
/// which), and a save writes no key for a member nobody set. The
/// stand-ins, and why:
///
/// - **name** -- `"<faction name> currency"`. Derived from the faction so
///   it follows a rename and cannot be mistaken for an authored coin name.
/// - **symbol** -- `"¤"`, the generic currency sign, which means exactly
///   "a currency not otherwise specified". A letter taken from the faction
///   name would collide between factions and read as a real symbol.
/// - **rate** -- `1.0`, *at par with the world index*: a readout in an
///   unset currency shows the index value itself, so nothing is invented,
///   and the label says "at par (default)" rather than printing `1` as if
///   someone had typed it.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct FactionCurrency {
    /// The user-typed currency name, or `None` for the derived stand-in.
    pub name: Option<String>,
    /// The user-typed symbol (at most [`CURRENCY_SYMBOL_MAX`] characters), or `None` for `¤`.
    pub symbol: Option<String>,
    /// The user-typed rate (valid per `cartalith_civ::currency::valid_rate`), or `None` for par.
    pub rate: Option<f64>,
}

/// The symbol an unset currency is shown with: `¤`, "a currency not
/// otherwise specified".
pub const DEFAULT_CURRENCY_SYMBOL: &str = "¤";
/// The rate an unset currency is shown at: par with the world price index.
pub const DEFAULT_CURRENCY_RATE: f64 = 1.0;

/// Read-side defaults for an unset currency; each accessor pairs the value with a
/// "this is the default" flag so a UI can label it rather than present it as typed.
impl FactionCurrency {
    /// The name to show, and whether it is the derived default.
    pub fn effective_name(&self, faction_name: &str) -> (String, bool) {
        match &self.name {
            Some(n) => (n.clone(), false),
            None => (format!("{faction_name} currency"), true),
        }
    }

    /// The symbol to show, and whether it is the default `¤`.
    pub fn effective_symbol(&self) -> (String, bool) {
        match &self.symbol {
            Some(s) => (s.clone(), false),
            None => (DEFAULT_CURRENCY_SYMBOL.to_string(), true),
        }
    }

    /// The rate conversions use, and whether it is the default par rate.
    pub fn effective_rate(&self) -> (f64, bool) {
        match self.rate {
            Some(r) => (r, false),
            None => (DEFAULT_CURRENCY_RATE, true),
        }
    }
}

/// Construction of a roster row; the one place roster defaults are decided.
impl FactionEntry {
    /// Index `i`'s defaults, whether it is one of the seven base rows or an
    /// appended one.
    ///
    /// **Wired 2026-09-23** (owner: "Should this go live? — Yes, wire it in
    /// now"), replacing the reference's own uniform `religion: "none"` /
    /// `government: "monarchy"` seed for index >= 1 with
    /// [`cartalith_civ::roster::civ_default_religion`] and
    /// [`cartalith_civ::roster::civ_default_government`] — both pure,
    /// RNG-free functions of `culture`/`i` that were built and golden-tested
    /// against `belief::compat` before this call was added (see their own
    /// doc comments in `cartalith_civ::roster` for the culture-fit and
    /// index-cycling rules). Index `0` ("Unclaimed") is unaffected: it stays
    /// `"none"`/`"none"`, the one case neither function is asked about.
    ///
    /// This is a real generated-output change, not a flavour one —
    /// `CIV_GOVERNMENTS`'s own doc comment on this crate's `cartalith-civ`
    /// side explains why (`manpower::GOVERNMENT_EXTRACTION`/`CITIZEN_SHARE`
    /// and `belief::faction_has_religion` both key off these fields).
    pub fn default_for(i: usize) -> Self {
        let (name, color) = match CIV_FACTION_BASE.get(i) {
            Some(&(n, c)) => (n.to_string(), c),
            None => (format!("Faction {i}"), civ_faction_color(i)),
        };
        let culture = cartalith_civ::civ_default_culture(i as i32).key.to_string();
        let (religion, government) = if i == 0 {
            ("none".to_string(), "none".to_string())
        } else {
            (civ_default_religion(&culture, i).to_string(), civ_default_government(i).to_string())
        };
        FactionEntry {
            name,
            culture,
            religion,
            government,
            ag_tech: "traditionalAgrarian".to_string(),
            color,
            color_override: None,
            tariffs: Default::default(),
            currency: FactionCurrency::default(),
            religious_policy: "plural".to_string(),
        }
    }
}

/// The whole roster, index 0 = "Unclaimed". `len() - 1` is the reference's
/// `CIV_FACTIONS.length - 1`, i.e. the number of real assignable factions.
#[derive(Debug, Clone, PartialEq)]
pub struct FactionRoster(pub Vec<FactionEntry>);

/// The roster's mutation and read surface. Every validating mutator returns `false` and
/// changes nothing on a refusal, so a bad call from GDScript can never half-apply.
impl FactionRoster {
    /// A roster of `count` real factions plus Unclaimed at index 0.
    pub fn seeded(count: usize) -> Self {
        FactionRoster((0..=count).map(FactionEntry::default_for).collect())
    }

    /// [`Self::seeded`], with every real faction (index 1 and up) starting at the agricultural-technology level
    /// `base_ag_tech` -- an index into [`cartalith_civ::roster::AG_TECH_LEVELS`], the `civ.base_ag_tech` parameter
    /// (owner request 2026-11-13: a world-wide base tech level in New World). Index 0 ("Unclaimed") is not a faction and
    /// keeps the reference default, like its religion and government.
    ///
    /// An index outside the table (negative, or past its last row) is read as **the reference's own default**,
    /// `traditionalAgrarian`, not clamped to an end of the table: a value no row owns must not silently become the most or
    /// least advanced level. The parameter row clamps to `0..=5` before it gets here, so this is the second guard.
    /// `seeded_with_tech(n, 1)` equals `seeded(n)` exactly, which is what keeps a default world bit-identical.
    pub fn seeded_with_tech(count: usize, base_ag_tech: i32) -> Self {
        let mut r = Self::seeded(count);
        let key = usize::try_from(base_ag_tech)
            .ok()
            .and_then(|i| cartalith_civ::roster::AG_TECH_LEVELS.get(i))
            .map_or("traditionalAgrarian", |l| l.key);
        for e in r.0.iter_mut().skip(1) {
            e.ag_tech = key.to_string();
        }
        r
    }

    /// Real assignable factions (`1..=n`), excluding Unclaimed.
    pub fn count(&self) -> usize {
        self.0.len().saturating_sub(1)
    }

    /// Every faction's ag-tech and government keys, indexed by faction id (so
    /// index 0 is the "Unclaimed" row and the index IS the id) -- the roster half of a
    /// year's [`cartalith_civ::timeline::YearRecord`] (`MILITARY_MANPOWER_SCOPE.md`
    /// §5.7). Keys are copied verbatim, never validated or defaulted here.
    pub fn institutions_record(&self) -> Vec<cartalith_civ::timeline::YearFactionInstitutions> {
        self.0
            .iter()
            .map(|e| cartalith_civ::timeline::YearFactionInstitutions {
                ag_tech: e.ag_tech.clone(),
                government: e.government.clone(),
            })
            .collect()
    }

    /// The `culture` column indexed by faction id -- the reference's
    /// `civFactionCulture` -- in the shape settlement naming reads it
    /// (`cartalith_civ::civ_faction_culture`).
    pub fn cultures(&self) -> Vec<&str> {
        self.0.iter().map(|e| e.culture.as_str()).collect()
    }

    /// `_civAddFaction` (reference 14644): append one at the next index
    /// with the reference's own defaults. Returns its id.
    pub fn add(&mut self) -> usize {
        let i = self.0.len();
        self.0.push(FactionEntry::default_for(i));
        i
    }

    /// `_civRemoveFaction` (reference 14657), including its two real side
    /// effects: nothing may be left pointing at the removed index, so every
    /// settlement and every territory cell using it reverts to Unclaimed
    /// (`0`) rather than dangling.
    ///
    /// Refuses (returns `false`, changing nothing) only when no real faction
    /// is left: Unclaimed (index 0) is never removable. **Ruling GI**
    /// (owner, 2026-11-21) removed the reference's floor of Unclaimed plus
    /// one faction (`CIV_FACTIONS.length <= 2`): every faction may be
    /// deleted, and a world with none is all loose settlements, each with
    /// its own garrison (`civ_military_bridge::garrisons_for`).
    ///
    /// The reference also splices the removed index out of its
    /// `mapFilter.factionsOff` visibility set; this port's per-faction map
    /// filtering does not exist yet, so there is no equivalent set to
    /// clean, and none is fabricated.
    pub fn remove_last(
        &mut self,
        settlements: &mut [NamedSettlement],
        territory: &mut [i32],
    ) -> bool {
        if self.0.len() <= 1 {
            return false;
        }
        let idx = (self.0.len() - 1) as i32;
        for s in settlements.iter_mut() {
            if s.placement.faction == idx {
                s.placement.faction = 0;
            }
        }
        for t in territory.iter_mut() {
            if *t == idx {
                *t = 0;
            }
        }
        self.0.pop();
        // A tariff on the removed faction's goods would otherwise outlive
        // it and silently re-apply to whatever `add()` later puts at `idx`.
        for e in self.0.iter_mut() {
            e.tariffs.remove(&(idx as usize));
        }
        true
    }

    /// Sets the rate `importer` levies on goods from `exporter`. Refuses
    /// (returning `false`, changing nothing) an unknown faction on either
    /// side, Unclaimed as importer (it has no government to levy with), a
    /// faction taxing itself, and a rate outside `0..=1` or `NaN`. Rate
    /// `0.0` removes the row, so "no tariff" has exactly one encoding.
    pub fn set_tariff(&mut self, importer: usize, exporter: usize, rate: f64) -> bool {
        let n = self.0.len();
        if importer == 0 || importer >= n || exporter >= n || importer == exporter {
            return false;
        }
        if !(0.0..=1.0).contains(&rate) {
            return false;
        }
        let row = &mut self.0[importer].tariffs;
        if rate == 0.0 {
            row.remove(&exporter);
        } else {
            row.insert(exporter, rate);
        }
        true
    }

    /// Every nonzero tariff, as the engine's sparse rows.
    pub fn tariff_rows(&self) -> Vec<cartalith_civ::trade::Tariff> {
        self.0
            .iter()
            .enumerate()
            .flat_map(|(i, e)| {
                e.tariffs.iter().map(move |(&x, &rate)| cartalith_civ::trade::Tariff {
                    importer: i as i32,
                    exporter: x as i32,
                    rate,
                })
            })
            .collect()
    }

    /// Writes one member of faction `fid`'s currency (Ruling AU). `key` is
    /// `"name"`, `"symbol"` or `"rate"`; a blank `value` (after trimming)
    /// **clears** the member back to its default, so "unset" has exactly one
    /// encoding and the user can always get back to it.
    ///
    /// Returns `false`, changing nothing, for faction `0` (Unclaimed has no
    /// government to issue a currency; flows into it read in index units),
    /// an unknown faction, an unknown key, and a rate that is not a number
    /// or fails [`cartalith_civ::currency::valid_rate`] (zero, negative,
    /// `NaN`, infinite) -- refused, never stored and never replaced by `1`.
    /// A symbol longer than [`CURRENCY_SYMBOL_MAX`] characters is refused
    /// too: it is drawn beside every amount.
    pub fn set_currency(&mut self, fid: usize, key: &str, value: &str) -> bool {
        if fid == 0 {
            return false;
        }
        let Some(entry) = self.0.get_mut(fid) else {
            return false;
        };
        let v = value.trim();
        let cur = &mut entry.currency;
        match key {
            "name" => cur.name = (!v.is_empty()).then(|| v.to_string()),
            "symbol" => {
                if v.chars().count() > CURRENCY_SYMBOL_MAX {
                    return false;
                }
                cur.symbol = (!v.is_empty()).then(|| v.to_string());
            }
            "rate" => {
                if v.is_empty() {
                    cur.rate = None;
                } else {
                    match v.parse::<f64>() {
                        Ok(r) if cartalith_civ::currency::valid_rate(r) => cur.rate = Some(r),
                        _ => return false,
                    }
                }
            }
            _ => return false,
        }
        true
    }

    /// The rate conversions use for faction `fid`, and whether it is the
    /// default. `None` for Unclaimed and an unknown faction: they have no
    /// currency, which is not the same as a currency at par.
    pub fn currency_rate(&self, fid: usize) -> Option<(f64, bool)> {
        if fid == 0 {
            return None;
        }
        self.0.get(fid).map(|e| e.currency.effective_rate())
    }

    /// `1..=count()` — a real, assignable faction id.
    pub fn is_assignable(&self, fid: i32) -> bool {
        fid >= 1 && (fid as usize) < self.0.len()
    }

    /// Writes one editable field. Returns `false` (changing nothing) for an
    /// unknown faction, an unknown field key, or a value outside that
    /// field's own reference vocabulary — a typo from GDScript is rejected,
    /// never stored. `name` is free text and only rejected when blank
    /// (trimmed), matching the reference's own `oninput` which stores
    /// whatever is typed but never has an empty roster label to fall back
    /// to.
    pub fn set_field(&mut self, fid: usize, key: &str, value: &str) -> bool {
        let Some(entry) = self.0.get_mut(fid) else {
            return false;
        };
        match key {
            "name" => {
                if value.trim().is_empty() {
                    return false;
                }
                entry.name = value.to_string();
            }
            "culture" => {
                // Ruling FZ: a registered name style (`style:<id>`) is a culture too.
                if !cartalith_civ::CIV_CULTURES.iter().any(|c| c.key == value) && cartalith_civ::name_style::style_for_key(value).is_none() {
                    return false;
                }
                entry.culture = value.to_string();
            }
            "religion" => {
                if !has_key(&CIV_RELIGIONS, value) {
                    return false;
                }
                entry.religion = value.to_string();
            }
            "government" => {
                if !has_key(&CIV_GOVERNMENTS, value) {
                    return false;
                }
                entry.government = value.to_string();
            }
            "ag_tech" => {
                if !AG_TECH_LEVELS.iter().any(|t| t.key == value) {
                    return false;
                }
                entry.ag_tech = value.to_string();
            }
            // FH-R2 R2-6. Refused for Unclaimed (index 0: no ruler to hold a
            // policy) and for a key outside the vocabulary.
            "religious_policy" => {
                if fid == 0 || cartalith_civ::religious_policy::ReligiousPolicy::from_key(value).is_none() {
                    return false;
                }
                entry.religious_policy = value.to_string();
            }
            _ => return false,
        }
        true
    }

    /// Sets (`Some`) or clears (`None`) faction `fid`'s identity colour —
    /// `GUI_GAP_REGISTER.md` **CV-21**. Returns `false`, changing nothing,
    /// for an unknown faction and for index 0: "Unclaimed" is not a faction
    /// and nothing renders it, so a colour for it would be a control with no
    /// output.
    pub fn set_color(&mut self, fid: usize, color: Option<(u8, u8, u8)>) -> bool {
        if fid == 0 {
            return false;
        }
        let Some(entry) = self.0.get_mut(fid) else {
            return false;
        };
        entry.color_override = color;
        true
    }

    /// Whether any faction carries a user colour. The renderer's own cheap
    /// "is this world still on the default palette?" question, and what the
    /// dock's *Reset all* row gates on.
    pub fn any_color_override(&self) -> bool {
        self.0.iter().any(|e| e.color_override.is_some())
    }

    /// `civFactionReligion[f] !== 'none'` per faction — the one roster field
    /// `cartalith_civ::civ_faction_aggregates` actually reads
    /// (`FactionAggregatesInput::faction_has_religion`). Built here so a
    /// caller that wires that function up does not re-derive the rule.
    ///
    /// Reads each faction's religion **through the custom-religion library**
    /// (`FACTION_HUB_DESIGN.md` §6 R1): a `custom:<id>` counts as its base
    /// religion, a dangling one as `"none"`. The library is a required
    /// argument on purpose, so no caller can ask this question of the raw,
    /// unresolved column.
    pub fn has_religion_flags(&self, religions: &ReligionLibrary) -> Vec<bool> {
        self.engine_religions(religions).into_iter().map(|k| k != "none").collect()
    }

    /// Every faction's religion as the **engine** must read it, in roster
    /// order: [`ReligionLibrary::engine_key`] applied to each stored value.
    /// The single source for `belief_seed`, the relations faith term, the
    /// power axis and the belief staleness key -- none of them may see a raw
    /// `custom:` key. For a roster with no custom religion this is the stored
    /// column unchanged, so generated output does not move.
    pub fn engine_religions<'a>(&'a self, religions: &'a ReligionLibrary) -> Vec<&'a str> {
        self.0.iter().map(|e| religions.engine_key(&e.religion)).collect()
    }

    /// Sets faction `fid`'s religion to a built-in key or to an **existing**
    /// custom religion's `custom:<id>` key. Returns `false`, changing
    /// nothing, for an unknown faction, an unknown key, and a `custom:` key
    /// the library has no record for -- a dangling reference can arrive
    /// from a damaged archive, but this function never creates one.
    pub fn set_religion(&mut self, fid: usize, value: &str, religions: &ReligionLibrary) -> bool {
        match religions.choice(value) {
            ReligionChoice::Custom(_) => match self.0.get_mut(fid) {
                Some(entry) => {
                    entry.religion = value.to_string();
                    true
                }
                None => false,
            },
            ReligionChoice::Missing(_) => false,
            ReligionChoice::Builtin(_) => self.set_field(fid, "religion", value),
        }
    }

    /// **Ruling V** (`LARGE_ITEM_RULINGS.md`, 2026-09-21): a GeoJSON import
    /// feature naming a faction this roster doesn't have creates it, rather
    /// than being remapped to the nearest existing name or dropped into
    /// "unclaimed." This is the resolve-or-create step both `geojson_apply`
    /// call sites (settlement, territory) share.
    ///
    /// Matching is **exact**, after trimming — never fuzzy, never
    /// case-folded. The ruling explicitly rules out a fuzzy remap, and a
    /// case-fold is the same hazard at a smaller scale (an importer that
    /// meant two distinct factions named "Aurelia" and "AURELIA" would
    /// silently lose one). `name` blank (after trimming) resolves to
    /// faction `0` ("Unclaimed") and creates nothing — the reference's own
    /// "no faction on this feature" case, not an unknown name to invent a
    /// faction for.
    ///
    /// Returns `(fid, Some(name))` when a new faction was appended — the
    /// imported name verbatim, so a caller can report exactly what was
    /// created — or `(fid, None)` when an existing row matched (including
    /// the blank/"Unclaimed" case, `fid == 0`).
    ///
    /// A created faction gets [`FactionEntry::default_for`]'s ordinary
    /// defaults (culture/religion/government/ag-tech, and a colour via
    /// [`civ_faction_color`] at its new index — guaranteed distinct from
    /// every earlier index by that function's own golden-angle hue
    /// rotation) with only `name` overridden to the imported string. Its
    /// territory is whatever the caller paints afterward; nothing here
    /// claims a cell.
    pub fn find_or_create_by_name(&mut self, name: &str) -> (usize, Option<String>) {
        let trimmed = name.trim();
        if trimmed.is_empty() || trimmed.eq_ignore_ascii_case("unclaimed") {
            return (0, None);
        }
        if let Some(i) = self.0.iter().position(|e| e.name == trimmed) {
            return (i, None);
        }
        let i = self.0.len();
        self.0.push(FactionEntry { name: trimmed.to_string(), ..FactionEntry::default_for(i) });
        (i, Some(trimmed.to_string()))
    }
}

/// The longest currency symbol [`FactionRoster::set_currency`] accepts, in
/// characters. Long enough for `"lb."`, `"SPQR"` or `"dn"`; a symbol is drawn
/// beside every amount, so anything longer is a name. The 6 is a labelled judgement, not a
/// reference value.
pub const CURRENCY_SYMBOL_MAX: usize = 6;

/// The place-editor fields `NamedSettlement` has no room for: the reference's five
/// (specialisation, traits, history, age, walls) plus Ruling J's three town-plan fields
/// (culture, rules preset, variant). See this module's own doc comment for why they live
/// beside the settlement rather than on it, and what that costs.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct PlaceExtras {
    /// `p.specialisation`, a `CIV_SPECIALISATIONS` key. Empty means the
    /// reference's own `'none'` default.
    pub specialisation: String,
    /// `p.traits`, `CIV_TRAITS` keys, insertion-ordered like the
    /// reference's own array (it `push`es and `splice`s, never sorts).
    pub traits: Vec<String>,
    /// `p.history` — free text, `v0.62`.
    pub history: String,
    /// `p.umAge`: `None` = the reference's "auto (infer from population)".
    /// Clamped `30..=1000` exactly as the reference's own `oninput` does.
    pub age: Option<u32>,
    /// `p.umWalls`: `None` = the reference's indeterminate "auto" state,
    /// which its own checkbox visualises and cannot be returned to by
    /// clicking.
    pub walls: Option<bool>,
    /// Ruling J: a `cartalith_urban::CULTURE_PROFILES` id. Empty = the
    /// world-level `medieval` every town took before this field.
    pub culture: String,
    /// Ruling J: empty = the world's active rules (the Generation rules
    /// window); `"default"` = `DEFAULT_RULES`; else a `RULES_PRESETS` id.
    pub rules_preset: String,
    /// Ruling J's "regenerate": 0 = the position-derived seed.
    pub variant: u32,
    /// Ruling FO item 1: the year the settlement was founded, on the civilisation timeline's own
    /// year axis (year 0 is the generated world; a negative year is before it). **`None` is
    /// "unknown", never a stand-in year** (`MISTAKES.md`, "never encode no value as a plausible
    /// value"): a world made without `civ.founding_year`, an old save, and a place whose year the
    /// user cleared all read `None`, and the shell shows a dash with the reason. Stamped by
    /// [`PlaceExtrasTable::stamp_founded`] at generation and at a hand drop; edited by
    /// [`PlaceExtrasTable::set_founded`]. Saved as `extras.founded` (`SAVEFILE_COMPAT.md` 9.1).
    pub founded: Option<i64>,
    /// Ruling FZ item 4: **the name was given by hand** (typed in the place editor, or a hand drop that
    /// was given one), so "Rename all" never touches it. `false` is "generated, or unknown": whether an
    /// older save's names were hand-given is not recorded anywhere, which is what
    /// `CivData::names_tracked` says; with it `false` nothing is assumed generated. A re-roll
    /// (`civ_reroll_settlement_name`) clears it, because the user asked for a generated name.
    /// Saved as `extras.name_given` (`SAVEFILE_COMPAT.md` 9.1), omitted when `false`.
    pub name_given: bool,
}

/// Every place edit, keyed by the settlement's stable `tid`.
#[derive(Debug, Clone, Default)]
pub struct PlaceExtrasTable(pub HashMap<u64, PlaceExtras>);

/// The founding year a generation gives a settlement of `pop` people (Ruling FO item 1,
/// `civ.founding_year`): **minus the engine's own inferred age**, `um_infer_age` over the same
/// floored population the town generator and the place editor's "Auto" age read (`max(pop, 20)`,
/// `civ_settlement_details`' `age_inferred`), so the year a place is "founded" and the age its town
/// is drawn at are one fact, not two clocks. Year 0 is the generated world, so the result is in
/// `-1000..=-60` (`um_infer_age` reads `max(1, pop / 100)`, so nothing is under 60 years old; its
/// `30..=1000` clamp is the reference's own). A larger settlement is
/// older (the model is monotone in population), which is the growth order the timeline and the
/// reference's own age inference already assume. It draws no random number.
pub fn generation_founding_year(pop: u32) -> i64 {
    -(cartalith_civ::urban_adapter::um_infer_age((pop as f64).max(20.0)) as i64)
}

/// The place extras a fresh generation starts with: with `founding_year` on, one row per
/// settlement carrying only its [`generation_founding_year`]; with it off, the empty table every
/// generation started with before Ruling FO (so a world made without the switch is unchanged).
pub fn generation_place_extras(
    settlements: &[cartalith_civ::NamedSettlement],
    founding_year: bool,
) -> PlaceExtrasTable {
    let mut t = PlaceExtrasTable::default();
    if founding_year {
        for s in settlements {
            t.stamp_founded(s.tid, generation_founding_year(s.pop));
        }
    }
    t
}

/// Edits and reads of the per-`tid` place extras. A `tid` with no row reads as
/// [`PlaceExtras::default`]; only a setter ever creates a row, and [`Self::forget`] removes it.
impl PlaceExtrasTable {
    /// The extras for `tid`, cloned; an unedited (or deleted) `tid` reads as defaults and
    /// this read never inserts a row, so merely viewing a place cannot grow the table.
    pub fn get(&self, tid: u64) -> PlaceExtras {
        self.0.get(&tid).cloned().unwrap_or_default()
    }

    /// The place-editor half of a year's [`cartalith_civ::timeline::YearRecord`]: the
    /// military-relevant overrides ([`PlaceExtras`]' `walls`, `age`, `traits`,
    /// `specialisation`) of every settlement in `tids` that has any non-default one.
    /// A settlement with none is left out, and within the recorded map that absence means
    /// "recorded: no override". Edits to other tids (a settlement not in `tids`) are
    /// never captured. `MILITARY_MANPOWER_SCOPE.md` §5.7.
    pub fn override_record(
        &self,
        tids: impl IntoIterator<Item = u64>,
    ) -> std::collections::BTreeMap<u64, cartalith_civ::timeline::YearPlaceOverride> {
        let mut out = std::collections::BTreeMap::new();
        for tid in tids {
            let Some(e) = self.0.get(&tid) else { continue };
            let rec = cartalith_civ::timeline::YearPlaceOverride {
                walls: e.walls,
                age: e.age,
                traits: e.traits.clone(),
                specialisation: e.specialisation.clone(),
            };
            if rec != cartalith_civ::timeline::YearPlaceOverride::default() {
                out.insert(tid, rec);
            }
        }
        out
    }

    /// The overrides `tid` reads in a military reading: the live table's when `recorded` is
    /// `None` ("not recorded: today's", the pre-record behaviour byte for byte), else the
    /// recorded map's entry -- and a `tid` absent from a recorded map is the **default**
    /// (a recorded "no override"), never today's live value. Only the four fields the
    /// military reading consumes are meaningful in the result; the rest stay default.
    pub fn resolve_for_reading(
        &self,
        recorded: Option<&std::collections::BTreeMap<u64, cartalith_civ::timeline::YearPlaceOverride>>,
        tid: u64,
    ) -> PlaceExtras {
        match recorded {
            None => self.get(tid),
            Some(map) => match map.get(&tid) {
                Some(r) => PlaceExtras {
                    walls: r.walls,
                    age: r.age,
                    traits: r.traits.clone(),
                    specialisation: r.specialisation.clone(),
                    ..PlaceExtras::default()
                },
                None => PlaceExtras::default(),
            },
        }
    }

    /// Toggles one trait key on/off, mirroring the reference's own
    /// `indexOf`/`splice`/`push`. Returns `false` for an unknown key.
    pub fn toggle_trait(&mut self, tid: u64, key: &str) -> bool {
        if !CIV_TRAITS.iter().any(|&(k, _, _)| k == key) {
            return false;
        }
        let e = self.0.entry(tid).or_default();
        match e.traits.iter().position(|t| t == key) {
            Some(i) => {
                e.traits.remove(i);
            }
            None => e.traits.push(key.to_string()),
        }
        true
    }

    /// Returns `false` for an unknown specialisation key, changing nothing.
    pub fn set_specialisation(&mut self, tid: u64, key: &str) -> bool {
        if !has_key(&CIV_SPECIALISATIONS, key) {
            return false;
        }
        self.0.entry(tid).or_default().specialisation = key.to_string();
        true
    }

    /// Stores `text` as the settlement's free-text history, unvalidated (the reference's
    /// field is free text), creating the row if needed.
    pub fn set_history(&mut self, tid: u64, text: &str) {
        self.0.entry(tid).or_default().history = text.to_string();
    }

    /// Records the founding year of `tid` **only if it has none yet** (a hand-set or earlier stamp
    /// wins), creating the row if needed. Returns whether it wrote. The generation pass and a
    /// hand drop are the only callers; a user's edit goes through [`Self::set_founded`].
    pub fn stamp_founded(&mut self, tid: u64, year: i64) -> bool {
        let e = self.0.entry(tid).or_default();
        if e.founded.is_some() {
            return false;
        }
        e.founded = Some(year);
        true
    }

    /// Sets (`Some`) or clears (`None`, back to unknown) the founding year of `tid`. Clearing a
    /// row that does not exist creates none, so merely clearing never grows the table.
    pub fn set_founded(&mut self, tid: u64, year: Option<i64>) {
        match year {
            Some(y) => self.0.entry(tid).or_default().founded = Some(y),
            None => {
                if let Some(e) = self.0.get_mut(&tid) {
                    e.founded = None;
                }
            }
        }
    }

    /// Ruling FZ item 4: record that `tid`'s name was given by hand (`true`) or generated (`false`). Clearing a
    /// row that does not exist creates none, so a re-roll never grows the table.
    pub fn set_name_given(&mut self, tid: u64, given: bool) {
        if given {
            self.0.entry(tid).or_default().name_given = true;
        } else if let Some(e) = self.0.get_mut(&tid) {
            e.name_given = false;
        }
    }

    /// `age < 0` means "back to auto" (`p.umAge = null`); anything else is
    /// clamped to the reference's own `30..=1000`.
    pub fn set_age(&mut self, tid: u64, age: i64) {
        self.0.entry(tid).or_default().age = if age < 0 {
            None
        } else {
            Some(age.clamp(30, 1000) as u32)
        };
    }

    /// `walls < 0` means "back to auto" (`p.umWalls = null`) — an option the
    /// reference's own native checkbox cannot offer, added here because a
    /// `Variant` boundary can carry the third state a DOM checkbox cannot.
    pub fn set_walls(&mut self, tid: u64, walls: i64) {
        self.0.entry(tid).or_default().walls = match walls {
            w if w < 0 => None,
            0 => Some(false),
            _ => Some(true),
        };
    }

    /// Ruling J's town-plan fields. Validates first and returns `false`,
    /// changing nothing, for an unknown culture or rules-preset id.
    pub fn set_town_plan(
        &mut self,
        tid: u64,
        culture: Option<&str>,
        rules_preset: Option<&str>,
        variant: Option<u32>,
    ) -> bool {
        use cartalith_civ::urban_adapter::{CULTURE_PROFILES, rules_preset as preset};
        if culture.is_some_and(|c| !c.is_empty() && !CULTURE_PROFILES.iter().any(|p| p.id == c)) {
            return false;
        }
        if rules_preset.is_some_and(|r| !r.is_empty() && r != "default" && preset(r).is_none()) {
            return false;
        }
        let e = self.0.entry(tid).or_default();
        if let Some(c) = culture {
            e.culture = c.to_string();
        }
        if let Some(r) = rules_preset {
            e.rules_preset = r.to_string();
        }
        if let Some(v) = variant {
            e.variant = v;
        }
        true
    }

    /// Drops the row for a deleted settlement so the table cannot grow
    /// unboundedly across a session of place edits and deletes.
    pub fn forget(&mut self, tid: u64) {
        self.0.remove(&tid);
    }
}

/// `_civPopulatePlaceEditor`'s Delete button (reference 16776-16784), minus
/// its `confirm()` — the shell owns the confirmation dialog, the same split
/// `timeline_bridge::run_collapse_simulation`'s
/// `CollapseSimOutcome::NeedsConfirmation` already uses. Returns the deleted settlement's `tid`, or `None` for an
/// out-of-range index.
pub fn delete_settlement(settlements: &mut Vec<NamedSettlement>, index: usize) -> Option<u64> {
    if index >= settlements.len() {
        return None;
    }
    Some(settlements.remove(index).tid)
}

/// Unit tests for the roster and place-extras state; they run under plain
/// `cargo test -p cartalith-godot`, with no Godot runtime.
#[cfg(test)]
mod tests {
    /// Protects: Ruling FO item 1's year model against **literals worked out by hand** from the reference's
    /// `_umInferAge` (`60 + 240 log10(max(1, pop / 100))`, rounded, clamped `30..=1000`): 100 people are 60 years
    /// old, 1 000 are 300, 10 000 are 540, 100 000 are 780, and 10 000 000 clamp at 1 000; a hamlet below 100 (and
    /// the 20-person floor) is 60. The year is the **minus** of the age. MUTATION: the sign, the 240 or the 60
    /// turns a row red. (The floor of 20 is equivalent to no floor under this formula, because everything under 100
    /// reads 60; it is kept to read the same population the town generator and the place editor read.)
    #[test]
    fn the_generation_founding_year_is_minus_the_inferred_age() {
        for (pop, year) in [(0u32, -60i64), (5, -60), (20, -60), (100, -60), (1_000, -300), (10_000, -540), (100_000, -780), (10_000_000, -1000)] {
            assert_eq!(generation_founding_year(pop), year, "pop {pop}");
        }
    }

    /// Protects: the table's three rules for the year: [`PlaceExtrasTable::stamp_founded`] never overwrites an existing
    /// year (a hand-set one beats a later stamp) and reports whether it wrote; **year 0 is a year, not "unknown"**
    /// (`Some(0)` survives a stamp attempt); [`PlaceExtrasTable::set_founded`] `None` returns a place to unknown but
    /// creates no row for a `tid` that never had one; and `generation_place_extras` writes nothing when the switch is
    /// off. MUTATION: stamping over an existing year, reading `0` as absent, or creating a row on clear turns it red.
    #[test]
    fn the_founded_year_is_stamped_once_and_year_zero_is_not_unknown() {
        let mut t = PlaceExtrasTable::default();
        assert!(t.stamp_founded(1, -120));
        assert!(!t.stamp_founded(1, -500), "an existing year is kept");
        assert_eq!(t.get(1).founded, Some(-120));
        assert!(t.stamp_founded(2, 0));
        assert!(!t.stamp_founded(2, 40), "year 0 is a year, so it is kept too");
        assert_eq!(t.get(2).founded, Some(0));
        t.set_founded(1, None);
        assert_eq!(t.get(1).founded, None, "cleared back to unknown");
        assert!(t.stamp_founded(1, 77), "a cleared place can be stamped again");
        t.set_founded(9, None);
        assert!(!t.0.contains_key(&9), "clearing a place with no row creates none");
        t.set_founded(9, Some(15));
        assert_eq!(t.get(9).founded, Some(15));

        let s = |tid: u64, pop: u32| cartalith_civ::NamedSettlement {
            tid,
            placement: cartalith_civ::SettlementPlacement { x: 1, y: 1, suit: 0.5, faction: 1, capital: false, kind: cartalith_civ::SettlementKind::Town, coastal: false },
            name: format!("S{tid}"),
            pop,
        };
        let places = [s(3, 1_000), s(4, 10_000)];
        let on = generation_place_extras(&places, true);
        assert_eq!((on.get(3).founded, on.get(4).founded), (Some(-300), Some(-540)));
        assert!(generation_place_extras(&places, false).0.is_empty(), "the off path stamps nothing");
    }

    use super::*;
    use cartalith_civ::{SettlementKind, SettlementPlacement};

    /// Test fixture: a Town of pop 100 named "T" at (1, 1) owned by `faction`, keyed by `tid`.
    fn settlement(tid: u64, faction: i32) -> NamedSettlement {
        NamedSettlement {
            tid,
            placement: SettlementPlacement {
                x: 1,
                y: 1,
                suit: 0.5,
                faction,
                capital: false,
                kind: SettlementKind::Town,
                coastal: false,
            },
            name: "T".to_string(),
            pop: 100,
        }
    }

    /// Protects: the seeded roster's rows -- Unclaimed stays "none"/"none", the base names and
    /// the culture cycle follow the reference tables, and the 2026-09-23 wired religion and
    /// government defaults land on the pinned literals (a changed default moves generated output).
    #[test]
    fn seeded_roster_matches_the_reference_base_table() {
        let r = FactionRoster::seeded(6);
        assert_eq!(r.count(), 6);
        assert_eq!(r.0[0].name, "Unclaimed");
        assert_eq!(r.0[0].government, "none");
        assert_eq!(r.0[0].religion, "none", "Unclaimed is untouched by the 2026-09-23 wiring");
        assert_eq!(r.0[1].name, "Aurelia");
        // The reference's own uniform "monarchy" is gone (wired 2026-09-23,
        // `MISTAKES.md` "Change generated output"): `civ_default_government`
        // walks `faction_index - 1` mod the eight non-"none" reference forms (never a G1-appended one, Ruling CZ Q6), so index
        // 1 lands on the first of them, "chiefdom".
        assert_eq!(r.0[1].government, "chiefdom");
        // `civ_default_culture(1)` is "imperial", one of the two unthemed
        // cultures, so `civ_default_religion` cycles the seven-way tie by
        // `faction_index`: index 1 -> the second candidate, "earth_mother".
        assert_eq!(r.0[1].religion, "earth_mother");
        assert_eq!(r.0[6].name, "Draumr League");
        // Culture follows `_civDefaultCulture(i)` == CIV_CULTURES[i % 7].
        assert_eq!(r.0[0].culture, "common");
        assert_eq!(r.0[1].culture, "imperial");
    }

    /// Protects: `civ.base_ag_tech` reaches the roster -- each of the six levels, by LITERAL key (not by reading the table
    /// back), lands on factions 1..=n and not on Unclaimed; the default index equals `seeded` exactly (so a default world is
    /// bit-identical); and an index no row owns (negative, 6, 99) is the reference default, never an end of the table.
    #[test]
    fn base_ag_tech_seeds_every_real_faction_and_the_default_is_a_no_op() {
        let literal = ["subsistence", "traditionalAgrarian", "advancedAgrarian", "improvedAgrarian", "earlyIndustrial", "industrial"];
        for (i, key) in literal.iter().enumerate() {
            let r = FactionRoster::seeded_with_tech(6, i as i32);
            assert_eq!(r.0[0].ag_tech, "traditionalAgrarian", "Unclaimed is not a faction (level {i})");
            for f in 1..=6 {
                assert_eq!(r.0[f].ag_tech, *key, "faction {f} at level {i}");
            }
        }
        assert_eq!(FactionRoster::seeded_with_tech(6, 1), FactionRoster::seeded(6), "the default index changes nothing");
        for bad in [-1, 6, 99, i32::MIN, i32::MAX] {
            assert_eq!(FactionRoster::seeded_with_tech(3, bad), FactionRoster::seeded(3), "{bad} is no row, so it is the reference default");
        }
    }

    /// Protects: every new faction (`seeded`, `add`, GeoJSON import) gets a real, non-uniform
    /// religion and government, and index 0 is never touched.
    /// The wiring boundary itself, built and authorised 2026-09-23: every
    /// entry point onto [`FactionEntry::default_for`] -- `seeded`, `add`,
    /// and (via [`FactionRoster::find_or_create_by_name`], its own tests
    /// below) GeoJSON import -- must hand a genuinely new faction a real
    /// religion and government, never the reference's uniform
    /// `"none"`/`"monarchy"`, and never touch index `0`.
    #[test]
    fn a_freshly_added_faction_gets_a_real_non_uniform_religion_and_government() {
        let mut r = FactionRoster::seeded(0); // just Unclaimed
        assert_eq!(r.0[0].religion, "none");
        assert_eq!(r.0[0].government, "none");

        let id1 = r.add(); // index 1, culture "imperial" -- unthemed
        let id2 = r.add(); // index 2, culture "highland" -- themed
        assert_eq!((id1, id2), (1, 2));

        for &i in &[id1, id2] {
            assert_ne!(r.0[i].religion, "none", "index {i} must get a real religion");
            assert_ne!(r.0[i].government, "none", "index {i} must get a real government");
            assert!(has_key(&CIV_RELIGIONS, &r.0[i].religion));
            assert!(has_key(&CIV_GOVERNMENTS, &r.0[i].government));
        }
        // Not a collapse onto one value regardless of culture: the themed
        // index 2 ("highland") is forced onto "sky_pantheon" by
        // `belief::compat`'s bijection, which the unthemed index 1
        // ("imperial") cannot land on by construction (`civ_default_religion`
        // only returns a themed culture's forced pick for that culture).
        assert_eq!(r.0[2].religion, "sky_pantheon");
        assert_ne!(r.0[1].religion, r.0[2].religion);
        // Government has no culture correlation, but must still vary with
        // faction index rather than repeating the old uniform "monarchy".
        assert_ne!(r.0[1].government, r.0[2].government);

        // Unclaimed stays exactly as it was.
        assert_eq!(r.0[0].religion, "none");
        assert_eq!(r.0[0].government, "none");
    }

    /// Protects: a fresh roster carries no colour override, a set colour is reversible with `None`
    /// without touching the reference table, and Unclaimed or an unknown id refuse one.
    /// `GUI_GAP_REGISTER.md` **CV-21**. The two things worth pinning are
    /// that a fresh roster is *empty* of overrides (so the render palette is
    /// bit-identical to what it was before this field existed) and that
    /// Unclaimed refuses one.
    #[test]
    fn an_identity_colour_is_opt_in_and_reversible() {
        let mut r = FactionRoster::seeded(6);
        assert!(!r.any_color_override(), "a fresh roster renders on the palette rule, unchanged");
        assert!(r.0.iter().all(|e| e.color_override.is_none()));

        assert!(r.set_color(2, Some((10, 20, 30))));
        assert_eq!(r.0[2].color_override, Some((10, 20, 30)));
        assert!(r.any_color_override());
        // The reference table underneath is untouched -- it is not the
        // render palette and this does not make it one.
        assert_eq!(r.0[2].color, CIV_FACTION_BASE[2].1);

        assert!(r.set_color(2, None), "clearing is the same call");
        assert!(!r.any_color_override());

        assert!(!r.set_color(0, Some((1, 2, 3))), "Unclaimed is not a faction");
        assert_eq!(r.0[0].color_override, None);
        assert!(!r.set_color(99, Some((1, 2, 3))), "unknown faction");
    }

    /// Protects: `add` appends at the next index with the generated "Faction N" name, the
    /// `civ_faction_color` colour and the wrapped default culture, and `is_assignable` excludes
    /// Unclaimed and out-of-range ids.
    #[test]
    fn add_faction_appends_with_a_generated_name_and_colour() {
        let mut r = FactionRoster::seeded(6);
        let id = r.add();
        assert_eq!(id, 7);
        assert_eq!(r.count(), 7);
        assert_eq!(r.0[7].name, "Faction 7");
        assert_eq!(r.0[7].color, civ_faction_color(7));
        // `_civDefaultCulture(7)` wraps to index 0 -- CIV_CULTURES has 7 entries.
        assert_eq!(r.0[7].culture, "common");
        assert!(r.is_assignable(7));
        assert!(!r.is_assignable(8));
        assert!(!r.is_assignable(0), "Unclaimed is never assignable");
    }

    /// Protects: removing the last faction reverts its settlements and territory cells to 0 and
    /// leaves other factions' cells alone.
    #[test]
    fn remove_faction_reverts_its_settlements_and_territory_to_unclaimed() {
        let mut r = FactionRoster::seeded(6);
        let mut s = vec![settlement(1, 6), settlement(2, 3)];
        let mut terr = vec![6, 3, 0, 6];
        assert!(r.remove_last(&mut s, &mut terr));
        assert_eq!(r.count(), 5);
        assert_eq!(s[0].placement.faction, 0, "the removed faction's settlement reverts");
        assert_eq!(s[1].placement.faction, 3, "an untouched faction stays");
        assert_eq!(terr, vec![0, 3, 0, 0]);
    }

    /// Protects: tariff validation (Unclaimed importer, self-tax, unknown ids, out-of-range or NaN
    /// rates all refused without change) and that rate 0 removes the row so "no tariff" has one
    /// encoding.
    #[test]
    fn set_tariff_validates_and_zero_removes_the_row() {
        let mut r = FactionRoster::seeded(3);
        assert!(r.tariff_rows().is_empty(), "a fresh roster levies nothing");
        assert!(r.set_tariff(2, 1, 0.25));
        assert!(r.set_tariff(2, 0, 0.5), "goods from Unclaimed land may be taxed");
        assert!(!r.set_tariff(0, 1, 0.25), "Unclaimed has no government to levy with");
        assert!(!r.set_tariff(2, 2, 0.25), "a faction cannot tax itself");
        assert!(!r.set_tariff(4, 1, 0.25), "unknown importer");
        assert!(!r.set_tariff(2, 4, 0.25), "unknown exporter");
        assert!(!r.set_tariff(2, 1, 1.5));
        assert!(!r.set_tariff(2, 1, -0.1));
        assert!(!r.set_tariff(2, 1, f64::NAN));
        assert_eq!(r.0[2].tariffs.get(&1), Some(&0.25), "refusals changed nothing");
        let rows = r.tariff_rows();
        assert_eq!(rows.len(), 2);
        assert!(rows.contains(&cartalith_civ::trade::Tariff { importer: 2, exporter: 1, rate: 0.25 }));
        assert!(r.set_tariff(2, 1, 0.0));
        assert!(r.set_tariff(2, 0, 0.0));
        assert!(r.0[2].tariffs.is_empty(), "rate 0 is the absence of a row, not a stored 0");
        assert_eq!(r, FactionRoster::seeded(3));
    }

    /// Protects: tariffs naming a removed faction (as importer or exporter) are dropped, so a later
    /// `add` cannot inherit them.
    #[test]
    fn removing_a_faction_drops_every_tariff_on_its_goods() {
        let mut r = FactionRoster::seeded(3);
        assert!(r.set_tariff(1, 3, 0.4));
        assert!(r.set_tariff(2, 3, 0.4));
        assert!(r.set_tariff(1, 2, 0.1));
        let (mut s, mut t): (Vec<NamedSettlement>, Vec<i32>) = (vec![], vec![]);
        assert!(r.remove_last(&mut s, &mut t));
        let _ = r.add(); // a new faction at index 3 must not inherit them
        let rows = r.tariff_rows();
        assert_eq!(rows, vec![cartalith_civ::trade::Tariff { importer: 1, exporter: 2, rate: 0.1 }]);
    }

    /// Protects: Ruling GI (owner, 2026-11-21): the last real faction can be removed, its
    /// settlement and cells go to Unclaimed (0, never a stand-in faction id), only Unclaimed
    /// itself is refused, and `add` works again from zero (it gets id 1). MUTATION: restore the
    /// `len <= 2` floor and the first `assert!` fails.
    #[test]
    fn remove_faction_reaches_zero_factions_and_add_works_again() {
        let mut r = FactionRoster::seeded(1);
        let mut s = vec![settlement(1, 1)];
        let mut t: Vec<i32> = vec![1, 0, 1];
        assert!(r.remove_last(&mut s, &mut t), "Ruling GI: the last faction may go");
        assert_eq!(r.count(), 0);
        assert_eq!(r.0.len(), 1, "Unclaimed stays");
        assert_eq!(s[0].placement.faction, 0);
        assert_eq!(t, vec![0, 0, 0]);
        assert!(!r.remove_last(&mut s, &mut t), "Unclaimed is never removable");
        assert_eq!(r.0.len(), 1);
        assert_eq!(r.add(), 1, "re-adding starts again at id 1");
        assert_eq!(r.count(), 1);
    }

    /// Protects: `set_field` accepts only keys in each field's reference vocabulary (and a
    /// non-blank name), rejects unknown field keys and factions, and a rejection changes nothing.
    #[test]
    fn set_field_rejects_values_outside_the_reference_vocabulary() {
        let mut r = FactionRoster::seeded(2);
        assert!(r.set_field(1, "religion", "sea_lords"));
        assert_eq!(r.0[1].religion, "sea_lords");
        assert!(!r.set_field(1, "religion", "cargo_cult"));
        assert_eq!(r.0[1].religion, "sea_lords", "a rejected value changes nothing");
        assert!(r.set_field(1, "government", "republic"));
        assert!(!r.set_field(1, "government", "technocracy"));
        assert!(r.set_field(1, "culture", "maritime"));
        assert!(!r.set_field(1, "culture", "atlantean"));
        assert!(r.set_field(1, "ag_tech", "earlyIndustrial"));
        assert!(!r.set_field(1, "ag_tech", "fusion"));
        assert!(r.set_field(1, "name", "Thalassa"));
        assert!(!r.set_field(1, "name", "   "), "blank names are refused");
        assert_eq!(r.0[1].name, "Thalassa");
        assert!(!r.set_field(1, "colour", "red"), "unknown field key");
        assert!(!r.set_field(99, "name", "X"), "unknown faction");
    }

    /// Protects: Ruling V -- an unknown imported faction name appends a new faction (name
    /// verbatim, ordinary defaults) and a repeat of the same name matches instead of duplicating.
    /// Ruling V (2026-09-21): the core case this method exists for. Seeded
    /// past the 7-row `CIV_FACTION_BASE` table so the appended index
    /// exercises `civ_faction_color`'s hue-rotation branch, not the base
    /// table's own hand-picked colours — `FactionEntry::default_for`'s own
    /// rule, unchanged by this method (only `name` is overridden).
    #[test]
    fn find_or_create_by_name_makes_a_new_faction_for_an_unknown_import_name() {
        let mut r = FactionRoster::seeded(7);
        let (fid, created) = r.find_or_create_by_name("Whitestone Confederacy");
        assert_eq!(fid, 8, "appended past Unclaimed + the seeded 7");
        assert_eq!(created, Some("Whitestone Confederacy".to_string()));
        assert_eq!(r.0[8].name, "Whitestone Confederacy");
        assert_eq!(r.count(), 8);
        // Its colour is the ordinary appended-index rule, distinct by
        // construction, and it starts with the ordinary defaults --
        // `civ_default_government`/`civ_default_religion`, wired
        // 2026-09-23, not the reference's uniform "monarchy"/"none". Index
        // 8's culture is `civ_default_culture(8)` == CIV_CULTURES[8 % 7] ==
        // "imperial" (unthemed), the same tie as index 1, and
        // `civ_default_government(8)` walks to the eighth (last) non-"none"
        // form.
        assert_eq!(r.0[8].color, civ_faction_color(8));
        assert_eq!(r.0[8].government, "city_state");
        assert_eq!(r.0[8].religion, "earth_mother");

        // A second feature naming the SAME faction matches, not duplicates.
        let (fid2, created2) = r.find_or_create_by_name("Whitestone Confederacy");
        assert_eq!(fid2, 8);
        assert_eq!(created2, None, "an existing exact match creates nothing");
        assert_eq!(r.count(), 8, "no duplicate appended");
    }

    /// Protects: an existing name matches exactly (after trimming) with nothing created, and
    /// a near-miss makes its own faction rather than being fuzzy-remapped (Ruling V).
    #[test]
    fn find_or_create_by_name_matches_an_existing_faction_exactly_not_fuzzily() {
        let mut r = FactionRoster::seeded(6);
        let (fid, created) = r.find_or_create_by_name("Aurelia");
        assert_eq!(fid, 1, "matches CIV_FACTION_BASE[1] exactly");
        assert_eq!(created, None);
        assert_eq!(r.count(), 6, "no faction appended for an existing name");

        // A near-miss is NOT fuzzy-matched -- it creates its own faction,
        // exactly the "do not remap by fuzzy name match" half of the ruling.
        let (fid2, created2) = r.find_or_create_by_name("Aurelia ");
        assert_eq!(fid2, 1, "trimmed, so the trailing space is not a mismatch");
        assert_eq!(created2, None);
        let (fid3, created3) = r.find_or_create_by_name("Aurelian Remnant");
        assert_ne!(fid3, 1);
        assert!(created3.is_some(), "a genuinely different name is a genuinely different faction");
        assert_eq!(r.count(), 7);
    }

    /// Protects: blank and any-case "Unclaimed" names resolve to faction 0 and create nothing.
    #[test]
    fn find_or_create_by_name_resolves_blank_and_unclaimed_without_creating() {
        let mut r = FactionRoster::seeded(3);
        for input in ["", "   ", "Unclaimed", "unclaimed", " UNCLAIMED "] {
            let (fid, created) = r.find_or_create_by_name(input);
            assert_eq!(fid, 0, "{input:?}");
            assert_eq!(created, None, "{input:?}");
        }
        assert_eq!(r.count(), 3, "none of the above appended a faction");
    }

    /// Protects: the religion flags track the field's current value (not whether it was ever
    /// touched): Unclaimed false, seeded factions true, a hand edit to "none" clears and a later
    /// edit sets again.
    #[test]
    fn has_religion_flags_track_the_one_field_aggregates_read() {
        let mut r = FactionRoster::seeded(2);
        let lib = ReligionLibrary::new();
        // Wired 2026-09-23: every real faction (index >= 1) now defaults to
        // a non-"none" religion (`civ_default_religion`) -- only Unclaimed
        // stays "none". An explicit hand edit to "none" must still clear the
        // flag, and a later edit away from it must still set it -- the flag
        // tracks the field's current value, not whether it was ever touched.
        assert_eq!(r.has_religion_flags(&lib), vec![false, true, true]);
        r.set_field(1, "religion", "none");
        assert_eq!(r.has_religion_flags(&lib), vec![false, false, true]);
        r.set_field(2, "religion", "old_gods");
        assert_eq!(r.has_religion_flags(&lib), vec![false, false, true]);
        r.set_field(1, "religion", "sea_lords");
        assert_eq!(r.has_religion_flags(&lib), vec![false, true, true]);
    }

    /// Protects: R1's roster half -- a faction may hold an existing custom
    /// religion, never a dangling one; the power-axis flag and the engine
    /// column read a custom religion as its base and a dangling one as
    /// "none", so no consumer of either sees a `custom:` key.
    #[test]
    fn custom_religions_resolve_to_their_base_for_every_engine_reader() {
        let mut r = FactionRoster::seeded(3);
        let mut lib = ReligionLibrary::new();
        let id = lib.create("Hearth Path", "none", (1, 2, 3), "").unwrap();
        let tide = lib.create("Church of the Tide", "sea_lords", (1, 2, 3), "").unwrap();
        let hearth = cartalith_civ::religion_library::custom_religion_key(id);
        let tide = cartalith_civ::religion_library::custom_religion_key(tide);
        assert!(!r.set_religion(1, "custom:99", &lib), "never creates a dangling reference");
        assert!(!r.set_religion(9, &tide, &lib), "unknown faction");
        assert!(!r.set_religion(1, "cargo_cult", &lib), "unknown built-in still refused");
        assert!(r.set_religion(1, &tide, &lib));
        assert!(r.set_religion(2, &hearth, &lib));
        assert_eq!(r.0[1].religion, tide, "the stored choice is the custom key");
        assert_eq!(r.engine_religions(&lib)[1..], ["sea_lords", "none", r.0[3].religion.as_str()]);
        assert_eq!(r.has_religion_flags(&lib), vec![false, true, false, true]);
        // A dangling reference (as a damaged archive delivers it) reads as no
        // religion, never as a plausible faith.
        r.0[1].religion = "custom:77".to_string();
        assert_eq!(r.engine_religions(&lib)[1], "none");
        assert_eq!(r.has_religion_flags(&lib)[1], false);
        assert!(r.engine_religions(&lib).iter().all(|k| !k.starts_with("custom:")));
    }

    /// Protects: `toggle_trait` adds and removes in insertion order (never sorted) and rejects an
    /// unknown key without changing the list.
    #[test]
    fn traits_toggle_on_and_off_and_reject_unknown_keys() {
        let mut t = PlaceExtrasTable::default();
        assert!(t.toggle_trait(7, "port"));
        assert!(t.toggle_trait(7, "mining"));
        assert_eq!(t.get(7).traits, vec!["port", "mining"], "insertion order, not sorted");
        assert!(t.toggle_trait(7, "port"));
        assert_eq!(t.get(7).traits, vec!["mining"]);
        assert!(!t.toggle_trait(7, "haunted"));
        assert_eq!(t.get(7).traits, vec!["mining"], "a rejected key changes nothing");
    }

    /// Protects: an unknown `tid` reads as defaults, specialisation validates its key, age
    /// clamps to the reference's 30..=1000 with negative meaning auto, walls is a tri-state, and
    /// history round-trips.
    #[test]
    fn extras_defaults_and_clamps_match_the_reference() {
        let mut t = PlaceExtrasTable::default();
        assert_eq!(t.get(1), PlaceExtras::default(), "unknown tid reads as defaults");
        assert!(t.set_specialisation(1, "vineyard"));
        assert!(!t.set_specialisation(1, "cheese"));
        assert_eq!(t.get(1).specialisation, "vineyard");
        t.set_age(1, 5);
        assert_eq!(t.get(1).age, Some(30), "clamped to the reference's own 30 floor");
        t.set_age(1, 5000);
        assert_eq!(t.get(1).age, Some(1000), "clamped to the reference's own 1000 ceiling");
        t.set_age(1, -1);
        assert_eq!(t.get(1).age, None, "negative means back to auto");
        t.set_walls(1, 1);
        assert_eq!(t.get(1).walls, Some(true));
        t.set_walls(1, 0);
        assert_eq!(t.get(1).walls, Some(false));
        t.set_walls(1, -1);
        assert_eq!(t.get(1).walls, None);
        t.set_history(1, "Founded in fire.");
        assert_eq!(t.get(1).history, "Founded in fire.");
    }

    /// Protects: `set_town_plan` validates culture and rules-preset ids before writing anything
    /// (a bad id applies not even the valid fields), accepts "" and "default", and never creates a
    /// row for an unedited settlement.
    #[test]
    fn set_town_plan_validates_before_writing() {
        let mut t = PlaceExtrasTable::default();
        assert!(t.set_town_plan(4, Some("venus"), Some("market_town"), Some(2)));
        assert_eq!(
            (t.get(4).culture.as_str(), t.get(4).rules_preset.as_str(), t.get(4).variant),
            ("venus", "market_town", 2)
        );
        // An unknown id in either field applies nothing, not even the valid rest.
        assert!(!t.set_town_plan(4, Some("atlantis"), None, Some(9)));
        assert!(!t.set_town_plan(4, None, Some("no_such_preset"), Some(9)));
        assert_eq!(t.get(4).variant, 2);
        // "" and "default" are the two non-preset rule choices; "" unsets culture.
        assert!(t.set_town_plan(4, Some(""), Some("default"), None));
        assert_eq!((t.get(4).culture.as_str(), t.get(4).rules_preset.as_str()), ("", "default"));
        // A never-edited settlement stays absent from the table.
        assert!(!t.0.contains_key(&5));
    }

    /// Protects: `delete_settlement` removes exactly the indexed settlement, returns its `tid`,
    /// and an out-of-range index deletes nothing and returns `None`.
    #[test]
    fn delete_settlement_removes_exactly_one_and_reports_its_tid() {
        let mut s = vec![settlement(11, 1), settlement(22, 2), settlement(33, 3)];
        assert_eq!(delete_settlement(&mut s, 1), Some(22));
        assert_eq!(s.len(), 2);
        assert_eq!(s[0].tid, 11);
        assert_eq!(s[1].tid, 33);
        assert_eq!(delete_settlement(&mut s, 9), None, "out of range deletes nothing");
        assert_eq!(s.len(), 2);
    }

    /// Protects: `forget` drops a settlement's extras so a deleted `tid` reads as defaults.
    #[test]
    fn extras_are_forgotten_with_their_settlement() {
        let mut t = PlaceExtrasTable::default();
        t.set_history(42, "gone");
        t.forget(42);
        assert_eq!(t.get(42).history, "");
    }

    /// Protects: Ruling AU -- a fresh faction's currency is entirely unset, reading as the derived
    /// name, `¤` and par rate with the default flag true, while Unclaimed and unknown factions
    /// have no currency at all (`None`, not par).
    /// Ruling AU: a fresh faction has no currency anyone chose, and says so.
    #[test]
    fn a_fresh_faction_currency_is_unset_and_reads_as_default() {
        let r = FactionRoster::seeded(3);
        for e in &r.0 {
            assert_eq!(e.currency, FactionCurrency::default());
        }
        let c = &r.0[1].currency;
        assert_eq!(c.effective_name("Aurelia"), ("Aurelia currency".to_string(), true));
        assert_eq!(c.effective_symbol(), ("\u{a4}".to_string(), true));
        assert_eq!(c.effective_rate(), (1.0, true));
        assert_eq!(r.currency_rate(1), Some((1.0, true)));
        assert_eq!(r.currency_rate(0), None, "Unclaimed has no currency, not one at par");
        assert_eq!(r.currency_rate(9), None);
    }

    /// Protects: `set_currency` trims, refuses zero/negative/NaN/infinite/unparseable rates, over-long
    /// symbols, Unclaimed, unknown factions and keys without change, and a blank value clears a
    /// member back to exactly the unset state.
    #[test]
    fn set_currency_validates_refuses_bad_rates_and_blank_clears() {
        let mut r = FactionRoster::seeded(3);
        assert!(r.set_currency(2, "name", "  Aurelian denarius "));
        assert!(r.set_currency(2, "symbol", "dn"));
        assert!(r.set_currency(2, "rate", "12.5"));
        assert_eq!(r.0[2].currency.name.as_deref(), Some("Aurelian denarius"), "trimmed");
        assert_eq!(r.currency_rate(2), Some((12.5, false)));
        assert_eq!(r.0[2].currency.effective_name("x"), ("Aurelian denarius".to_string(), false));

        for bad in ["0", "-1", "NaN", "inf", "-inf", "abc", "1,5"] {
            assert!(!r.set_currency(2, "rate", bad), "{bad}");
        }
        assert_eq!(r.currency_rate(2), Some((12.5, false)), "a refusal changes nothing");
        assert!(!r.set_currency(2, "symbol", "SEVENCH"), "longer than CURRENCY_SYMBOL_MAX");
        assert!(r.set_currency(2, "symbol", "SIXCHR"));
        assert!(!r.set_currency(0, "rate", "2"), "Unclaimed issues no currency");
        assert!(!r.set_currency(4, "rate", "2"), "unknown faction");
        assert!(!r.set_currency(2, "colour", "red"), "unknown key");

        assert!(r.set_currency(2, "rate", "  "), "blank clears");
        assert_eq!(r.currency_rate(2), Some((1.0, true)));
        assert!(r.set_currency(2, "name", ""));
        assert!(r.set_currency(2, "symbol", ""));
        assert_eq!(r, FactionRoster::seeded(3), "cleared is exactly unset, one encoding");
    }

    /// Protects: `institutions_record` copies every faction's two keys by id (index 0
    /// included), and `override_record` keeps only the four military-relevant fields of
    /// settlements in the asked-for list that carry a non-default override -- an
    /// untouched settlement, a history-only edit and an unlisted tid all stay out.
    #[test]
    fn year_record_captures_roster_institutions_verbatim_and_only_non_default_overrides() {
        let mut r = FactionRoster::seeded(3);
        r.0[2].government = "empire".to_string();
        let rec = r.institutions_record();
        assert_eq!(rec.len(), 4, "seeded(3) is the Unclaimed row plus three factions");
        assert_eq!(rec[2].government, "empire");
        assert_eq!(rec[1].government, r.0[1].government);
        assert_eq!(rec[0].ag_tech, r.0[0].ag_tech);

        let mut t = PlaceExtrasTable::default();
        t.0.insert(7, PlaceExtras { walls: Some(true), age: Some(400), ..Default::default() });
        t.0.insert(8, PlaceExtras { history: "only prose".to_string(), ..Default::default() });
        t.0.insert(9, PlaceExtras { walls: Some(false), ..Default::default() });
        let o = t.override_record([7, 8, 10]);
        assert_eq!(o.len(), 1, "8 is history-only, 9 is not asked for, 10 has no edit");
        assert_eq!(o[&7].walls, Some(true));
        assert_eq!(o[&7].age, Some(400));
    }

    /// Protects: `None` reads the live table (the pre-record behaviour); a recorded map
    /// wins over a later live edit; and a tid a recorded map omits reads "no override"
    /// (default), not today's -- the difference between "not recorded" and "recorded as
    /// none".
    #[test]
    fn resolve_for_reading_uses_today_only_when_the_year_recorded_no_overrides() {
        let mut live = PlaceExtrasTable::default();
        live.0.insert(7, PlaceExtras { walls: Some(true), ..Default::default() });
        live.0.insert(8, PlaceExtras { walls: Some(true), ..Default::default() });
        assert_eq!(live.resolve_for_reading(None, 7).walls, Some(true));

        // Recorded when 7 was unwalled and 8 had no override at all.
        let recorded = std::collections::BTreeMap::from([(
            7,
            cartalith_civ::timeline::YearPlaceOverride {
                walls: Some(false),
                ..Default::default()
            },
        )]);
        assert_eq!(live.resolve_for_reading(Some(&recorded), 7).walls, Some(false));
        assert_eq!(live.resolve_for_reading(Some(&recorded), 8), PlaceExtras::default());
        // A recorded, empty map is "recorded: none anywhere", still not today's.
        let empty = std::collections::BTreeMap::new();
        assert_eq!(live.resolve_for_reading(Some(&empty), 7).walls, None);
    }
}
