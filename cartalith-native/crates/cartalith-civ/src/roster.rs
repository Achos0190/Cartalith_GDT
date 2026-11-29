//! The faction roster's and place editor's **vocabulary tables**, plus the
//! one real function among them (`_civFactionColor`).
//!
//! `PARITY_AUDIT.md` §5 items 3, 9 and 10 name three reference surfaces
//! that had no port at all: the place-edit popup
//! (`_civPopulatePlaceEditor`), the Faction Roster modal
//! (`_civOpenFactionsModal`/`_civPopulateFactionEditor`) and the procedural
//! faction banner (`_civFactionBannerCanvas`). Every one of them is driven
//! by a small fixed list the reference declares once at module load and
//! never computes: traits, specialisations, religions, governments,
//! agricultural-technology levels, and the base faction name/colour table.
//!
//! Those lists live here rather than in `lib.rs` for the same reason
//! `CIV_CULTURES` lives beside `civ_settle_name` there: they are inert
//! lookup data ported verbatim, and a shell that renders a dropdown must
//! read the engine's own table rather than transcribe a second copy into
//! GDScript that can silently drift.
//!
//! ## What is deliberately *not* here
//!
//! - **The roster itself.** `cartalith-civ` is stateless (`ARCHITECTURE.md`),
//!   so the mutable per-faction name/culture/religion/government/ag-tech
//!   arrays (the reference's `civFactionNames`/`civFactionCulture`/
//!   `civFactionReligion`/`civFactionGovernment`/`civFactionAgTech`) live at
//!   the `cartalith-godot` boundary next to `next_tid` and
//!   `territory_base`, exactly as `timeline`'s own module doc argues for
//!   `tid`. This module supplies the *defaults* those arrays are seeded
//!   with and the vocabularies they are constrained to.
//!
//! ## `farmersPerUrbanite`'s consumers -- a stale claim, corrected 2026-09-01
//!
//! This section used to say [`crate::roster::AG_TECH_LEVELS`]'s
//! `farmers_per_urbanite` was as inert as Government/Religion, because the
//! reference's own two readers
//! of it -- `_civFoodShed`/`foodSurplusRatio` (reference line 14811:
//! *"`farmersPerUrbanite` is read by foodSurplusRatio()/_civFoodShed() and
//! genuinely changes a faction's urbanisation ceiling"*) -- had no port.
//! That stopped being true, in two unrelated ways, neither of which touched
//! this file:
//!
//! - `foodSurplusRatio` is [`crate::timeline::food_surplus_ratio`], and
//!   `_civFoodShed` is [`crate::trade::civ_food_shed`] (2026-09-01, closing
//!   `ECONOMY_SCOPE.md` milestone 2 -- see that function's own doc comment
//!   for what this pass found already ported with zero callers, and what
//!   it built). This is the food/trade route the reference itself names.
//! - Separately, `cartalith_civ::manpower::civ_military_manpower`'s
//!   agricultural-labour-ratio term reads
//!   [`crate::roster::AgTechLevel`]'s `farmers_per_urbanite` field directly,
//!   wired at `civ_military_bridge.rs` (`MILITARY_MANPOWER_SCOPE.md`,
//!   2026-08-25).
//!   That route has nothing to do with food logistics -- it is the labour
//!   force behind an army's headcount.
//!
//! **The "still genuinely true" paragraph that stood here is now false too
//! (corrected 2026-09-01, later the same day).** It read: *"nobody at the
//! `cartalith-godot` boundary calls `civ_food_shed`"*, and said a real
//! per-settlement `farmers_per_urbanite` and soil field had yet to be
//! resolved and threaded in from there. All of that was built in the same
//! pass, which is why the sentence above no longer calls the manpower route
//! the only one reachable from Godot: `civ_trade_bridge.rs`'s
//! `food_shed_rows` resolves each settlement's `farmers_per_urbanite`
//! through [`crate::roster::civ_ag_tech_by_key`] -- the same entry point the
//! manpower model uses -- builds the soil field, shares one `RoadComponents`
//! across the sweep, and calls [`crate::trade::civ_food_shed`] once per
//! settlement behind the `#[func] civ_food_shed` binding. The wiring is the
//! shape this paragraph predicted; it simply exists now.
//!
//! What has not changed is why the tables live here: this crate still holds
//! no faction roster (`ARCHITECTURE.md`), so those per-settlement values are
//! still resolved by the caller and threaded in, never read from state this
//! module owns. The table was ported regardless of who reads it, the same
//! reasoning `civ_base_pop_for_kind`'s unreachable `Metropolis` row carries.

/// `CIV_FACTIONS` (reference line 14568), index 0 = "Unclaimed", fixed.
///
/// The reference's own comment calls this list *mutable*:
/// `_civAddFaction`/`_civRemoveFaction` grow and shrink it, and
/// [`civ_faction_color`] colours any index past the hand-picked palette.
/// So this is the **base** table a fresh roster starts from, not a bound.
///
/// The colours are the reference's, kept with the names they belong to.
/// `cartalith-godot`'s own `FACTION_RGB` (an Okabe-Ito colourblind-safe
/// swatch) is what territory actually renders in and is *not* replaced by
/// this -- that divergence predates this module and stays disclosed where
/// it already is.
///
/// Provenance of the seven rows: the names and the RGB triples are the
/// reference's `CIV_FACTIONS` literal, transcribed unchanged (reference-sourced,
/// not a port-side judgement). Never reorder: index 0 must stay "Unclaimed" and
/// indices are what saved faction ids point at.
pub const CIV_FACTION_BASE: [(&str, (u8, u8, u8)); 7] = [
    ("Unclaimed", (60, 60, 60)),
    ("Aurelia", (206, 84, 72)),
    ("Veldmark", (86, 156, 96)),
    ("Korrath", (92, 124, 206)),
    ("Sythe Dominion", (196, 164, 72)),
    ("Mirelle", (166, 96, 186)),
    ("Draumr League", (80, 176, 184)),
];

/// `_civFactionColor` (reference line 14576): golden-angle hue rotation
/// through HSL(h, 0.55, 0.5), so an appended faction index is deterministic
/// and never lands on a nearby hue. Ported verbatim, integer rounding
/// included -- `Math.round` is JS's half-up-toward-+Infinity, which is
/// `f64::round` for the non-negative values this can produce.
///
/// Constants, all the reference's own: 137.508 is the golden angle in degrees
/// (360 * (1 - 1/phi) = 137.5077...), so successive indices spread around the
/// hue wheel without repeating; saturation 0.55 and lightness 0.5 are the
/// reference's fixed HSL pair (reference-sourced; the port records no
/// measurement behind them). The `h < 60/120/...` ladder is the textbook
/// HSL-to-RGB sextant split, one arm per 60-degree sector. Must never gain a
/// parallel palette: this is the single colour rule for appended factions.
pub fn civ_faction_color(i: usize) -> (u8, u8, u8) {
    let h = (i as f64 * 137.508) % 360.0;
    let s: f64 = 0.55;
    let l: f64 = 0.5;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = if h < 60.0 {
        (c, x, 0.0)
    } else if h < 120.0 {
        (x, c, 0.0)
    } else if h < 180.0 {
        (0.0, c, x)
    } else if h < 240.0 {
        (0.0, x, c)
    } else if h < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        ((r + m) * 255.0).round() as u8,
        ((g + m) * 255.0).round() as u8,
        ((b + m) * 255.0).round() as u8,
    )
}

/// `CIV_TRAITS` (reference line 14715) -- `(key, label, glyph)`.
///
/// The reference's own comment is worth carrying: traits are map-glyph
/// *attributes* (a place can have several) and deliberately overlap
/// [`CIV_SPECIALISATIONS`] on `mining`/`trade_hub`; a specialisation is the
/// ONE economic focus, the same word as a trait is just a badge. **Never
/// reorder** -- the reference writes these keys into save files, and
/// `administrative` was appended (v1.28) for exactly that reason.
pub const CIV_TRAITS: [(&str, &str, &str); 7] = [
    ("fortified", "Fortified", "\u{2B22}"),
    ("mining", "Mining", "\u{2692}"),
    ("port", "Port", "\u{2693}"),
    ("trade_hub", "Trade hub", "\u{2663}"),
    ("military", "Military", "\u{2694}"),
    ("religious", "Religious", "\u{271D}"),
    ("administrative", "Administrative", "\u{265C}"),
];

/// `CIV_SPECIALISATIONS` (reference line 14729) -- `(key, label)`. The
/// keys are the ones [`crate::CIV_PRIMARY_SPECIALISATION`] already maps onto
/// named primary sectors; this is the full picker vocabulary that table's
/// five entries are a subset of.
///
/// Order and keys are the reference's literal list (reference-sourced); the
/// "none" row at index 0 is the generic default a place starts with.
pub const CIV_SPECIALISATIONS: [(&str, &str); 10] = [
    ("none", "None / generic"),
    ("fishing", "Fishing"),
    ("grain", "Grain producer"),
    ("pastoral", "Pastoral / herding"),
    ("timber", "Timber / forestry"),
    ("mining", "Mining"),
    ("vineyard", "Vineyard / orchard"),
    ("trade_hub", "Trade hub"),
    ("monastic", "Monastic / temple"),
    ("garrison", "Garrison / fort"),
];

/// `CIV_RELIGIONS` (reference line ~14780) -- `(key, label)`. A per-faction
/// categorical "state religion" attribute; the reference scoped FMG's full
/// spatial religion-spread model down to exactly this list, on purpose.
///
/// The first [`CIV_RELIGIONS_REFERENCE_LEN`] entries are the reference's
/// list, order, keys and labels transcribed unchanged. Keys are written into
/// saves and are what `belief::compat` is looked up with, so never rename or
/// reorder one without a save-compat disclosure.
///
/// **Appended 2026-10-12 (FH-R2 milestone R2-1, Ruling CG item 3):** the seven
/// archetypes of the owner-requested research document
/// `RELIGION_GOVERNMENT_EXPANSION_RESEARCH.md` ("7 new entries (appended, never
/// reordered -- saves store keys by string)"), with that table's keys and
/// labels verbatim and in its order. **Append only**: indices 0-7 are
/// unchanged, so every `share` array position and every saved key keeps its
/// meaning. This table stays a key and a label. The research document's axis
/// profile (object, exclusivity, membership, locus, institution, TYPE) for
/// every entry but `none` is the parallel table
/// [`crate::religion_profile::RELIGION_PROFILES`] (FH-R2 R2-1 remainder,
/// Ruling CJ approved `FH_R2_PLAN.md` Q1 on 2026-10-18), which the belief
/// model's R2-2 terms read. They are never a fresh faction's
/// default ([`civ_default_religion`]); a user reaches them only by picking
/// one. In the belief model they are unthemed (no terrain verdict, as the
/// research document's own "Terrain verdict: None" column says), so
/// `belief::compat` returns its stated neutral for each.
pub const CIV_RELIGIONS: [(&str, &str); 15] = [
    ("none", "None / secular"),
    ("sun_cult", "Sun Cult"),
    ("earth_mother", "Earth Mother"),
    ("sea_lords", "Sea Lords"),
    ("sky_pantheon", "Sky Pantheon"),
    ("ancestor_rites", "Ancestor Rites"),
    ("flame_creed", "Flame Creed"),
    ("old_gods", "Old Gods"),
    // R2-1 (2026-10-12), appended; never reorder above this line.
    ("one_god", "The One God"),
    ("revealed_law", "The Revealed Law"),
    ("covenant_folk", "The Covenant"),
    ("the_path", "The Middle Path"),
    ("mysteries", "The Mysteries"),
    ("spirit_ways", "Spirit Ways"),
    ("god_king", "The Divine Throne"),
];

/// How many leading [`CIV_RELIGIONS`] entries are the reference's own list:
/// `8`, `none` included (`CIV_RELIGIONS`, reference line ~14780). Entries at
/// and past this index were appended by FH-R2 R2-1 on 2026-10-12.
///
/// Two readers, both holding the line Ruling CG item 3 drew ("keep the new
/// religion archetypes out of the default pick so S1 moves nothing"):
///
/// - [`civ_default_religion`] picks only among the first this-many entries, so
///   appending changes no fresh world (proved by
///   `cartalith-godot`'s `fh_r2_baseline` M1 check: 0 of 20 worlds moved).
/// - `religion_library::ReligionLibrary::from_saved` checks a **saved** custom
///   religion's name only against these entries, so a custom religion named
///   e.g. "Spirit Ways" before R2-1 still opens rather than being dropped as a
///   clash with a built-in that did not exist when it was named.
///
/// Must never be raised to include an appended entry without a separately
/// ruled pass (`FH_R2_PLAN.md` Q2): doing so changes generated output.
pub const CIV_RELIGIONS_REFERENCE_LEN: usize = 8;

/// `CIV_GOVERNMENTS` (reference line 14794) -- `(key, label)`.
///
/// **Stale claim, corrected 2026-09-23.** This used to say *"pure flavour:
/// the reference's own comment says no simulation reads or writes this, and
/// nothing in this port does either."* The reference half is still true --
/// but this port's own `manpower::GOVERNMENT_EXTRACTION` and
/// `manpower::CITIZEN_SHARE` are keyed by exactly these strings and are read
/// per faction through `civ_military_bridge.rs` (`entry.government`), so a
/// faction's government genuinely moves its military-manpower ladder and its
/// citizen-population band. **A faction's default government is therefore
/// not inert flavour** -- changing what a fresh faction defaults to changes
/// generated output, the same way changing its default religion would (see
/// [`crate::belief`]'s `faction_has_religion` -> `civ_faction_aggregates`
/// `religious` term).
///
/// **Wired live 2026-09-23** (owner: "Should this go live? — Yes, wire it in
/// now"): a fresh faction's default is no longer uniform `"monarchy"` --
/// `cartalith-godot`'s `FactionEntry::default_for` now calls
/// [`civ_default_government`] for every index but `0`, which stays
/// `"none"`/Unclaimed as before.
///
/// **Appended 2026-10-25 (G1-1 and G1-2, Ruling CZ, `GOVERNMENTS_SCOPE.md`
/// §2):** the six core forms of the research document
/// `RELIGION_GOVERNMENT_EXPANSION_RESEARCH.md` (its Governments table), then
/// its two optional forms (Q3), with that table's keys and labels, in the
/// scope's append order: core first, so the optional pair never renumbers a
/// core form. **Append only**:
/// indices 0-8 are the reference's list and keep their meaning in every save
/// (saves store the key as a string). The first [`CIV_GOVERNMENTS_REFERENCE_LEN`]
/// entries are the reference's; nothing past them is ever a fresh faction's
/// default ([`civ_default_government`]) or part of `manpower`'s two
/// derivations (`SOLDIER_UPKEEP_BY_BRACKET`, `CITIZEN_MODERNISATION`). A user
/// reaches an appended form only by picking it.
///
/// The list mixes two axes, constitution (rule by one, few or many) and
/// territorial scale (city-state against empire). That is documented rather
/// than restructured (the research document's recommendation); the picker
/// groups the forms for display without changing this order (Ruling CZ, Q9).
///
/// `theocracy` keeps its key and label. Read it as **hierocracy**, rule by a
/// priesthood (the Papal States, the prince-bishoprics): the research
/// document's re-documentation, recorded here only (Ruling CZ, Q7: no
/// relabel). A god-king is `sacral_monarchy`, not this.
pub const CIV_GOVERNMENTS: [(&str, &str); 17] = [
    ("none", "None / Unclaimed"),
    ("chiefdom", "Chiefdom"),
    ("tribal_confederacy", "Tribal Confederacy"),
    ("monarchy", "Monarchy"),
    ("oligarchy", "Oligarchy"),
    ("republic", "Republic"),
    ("theocracy", "Theocracy"),
    ("empire", "Empire"),
    ("city_state", "City-State"),
    // G1-1 (2026-10-25, Ruling CZ), appended; never reorder above this line.
    ("merchant_republic", "Merchant Republic"),
    ("city_league", "City League"),
    ("sacral_monarchy", "Sacral Monarchy"),
    ("holy_order", "Holy Order"),
    ("feudal_realm", "Feudal Realm"),
    ("nomad_khanate", "Nomadic Khanate"),
    // G1-2 (2026-10-25, Ruling CZ Q3), the optional pair, appended after the
    // core six; never reorder above this line.
    ("stratocracy", "Military Regime"),
    ("tributary_hegemony", "Tributary Hegemony"),
];

/// How many leading [`CIV_GOVERNMENTS`] entries are the reference's own list:
/// `9`, `none` included (`CIV_GOVERNMENTS`, reference line 14794). Entries at
/// and past this index were appended by G1-1 and G1-2 (Ruling CZ, 2026-10-25).
///
/// Three readers, each holding a line `GOVERNMENTS_SCOPE.md` §4 drew so that
/// appending forms moves no generated output:
///
/// - [`civ_default_government`] picks only among these (§4.3; Ruling CJ:
///   *"exclude the new forms from `civ_default_government` first"*).
/// - `manpower::SOLDIER_UPKEEP_BY_BRACKET` is derived over these minus `none`
///   (§4.2): an appended form is priced *by* the era-band calibration, not
///   *into* it.
/// - `manpower::CITIZEN_MODERNISATION` is derived from the lowest citizen
///   share among these (§4.1).
///
/// Must never be raised to include an appended entry without a separately
/// ruled pass: doing so changes every fresh roster's governments past index 8
/// or every faction's standing army. The mirror of
/// [`CIV_RELIGIONS_REFERENCE_LEN`].
pub const CIV_GOVERNMENTS_REFERENCE_LEN: usize = 9;

/// How the faction hub's Government picker shows one [`CIV_GOVERNMENTS`] form
/// (G1-3, Ruling CZ Q9, `GOVERNMENTS_SCOPE.md` §6). Display prose only: no
/// computation reads it, and the stored keys and their order never change.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct GovernmentDisplay {
    /// The [`CIV_GOVERNMENTS`] key this row describes.
    pub key: &'static str,
    /// The display group, one of [`GOVERNMENT_GROUPS`]; `None` for `none`
    /// (Unclaimed is not a form of government, so it heads the list ungrouped).
    pub group: Option<&'static str>,
    /// One line: what the form is, then what the manpower model reads for it,
    /// including what it does **not** model (Ruling CZ Q8: no economy,
    /// relations, religion or timeline coupling), so a label never claims
    /// behaviour the engine lacks.
    pub hint: &'static str,
    /// For a G1-appended form, the reference row its citizen share is anchored
    /// to (`GOVERNMENTS_SCOPE.md` §3.2); `None` for a reference form, which is
    /// its own grounding. The Military tab names it.
    pub anchor: Option<&'static str>,
}

/// The picker's groups, in display order: the axis the research document
/// says the list mixes, made visible (Ruling CZ Q9).
pub const GOVERNMENT_GROUPS: [&str; 5] =
    ["Kin-based", "Monarchic", "Civic and mercantile", "Religious", "Imperial and military"];

/// One [`GovernmentDisplay`] per [`CIV_GOVERNMENTS`] entry, in the same order
/// (`government_display_covers_the_vocabulary_in_order` holds them together).
/// The hints for `merchant_republic` and `holy_order` say outright that they
/// read as `republic` and `oligarchy` (`GOVERNMENTS_SCOPE.md` §10, "labels
/// without behaviour").
pub const GOVERNMENT_DISPLAY: [GovernmentDisplay; 17] = [
    GovernmentDisplay {
        key: "none",
        group: None,
        hint: "Unclaimed land: no state at all. The manpower model reads the lowest extraction row.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "chiefdom",
        group: Some("Kin-based"),
        hint: "A paramount chief redistributes what he can see. Low extraction; nearly everyone counts as free.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "tribal_confederacy",
        group: Some("Kin-based"),
        hint: "Allied kin groups under a war leader. Low extraction; nearly everyone counts as free.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "monarchy",
        group: Some("Monarchic"),
        hint: "One ruler and an administrative court over free peasants and a tied substrate.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "oligarchy",
        group: Some("Civic and mercantile"),
        hint: "Rule by a few families; a narrow citizen body. The least-grounded citizen row.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "republic",
        group: Some("Civic and mercantile"),
        hint: "Elected magistrates taxing a small area intensively; half the population are citizens.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "theocracy",
        group: Some("Religious"),
        hint: "Rule by a priesthood (the Papal States, the prince-bishoprics). Reads as Monarchy in the manpower model.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "empire",
        group: Some("Imperial and military"),
        hint: "A professional revenue service over conquered subjects; the narrowest citizen body.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "city_state",
        group: Some("Civic and mercantile"),
        hint: "One city and its hinterland, taxed intensively; a slave-holding citizen body.",
        anchor: None,
    },
    GovernmentDisplay {
        key: "merchant_republic",
        group: Some("Civic and mercantile"),
        hint: "Venice, Genoa, Novgorod. Reads as Republic in the manpower model; the trade framing is not modelled yet.",
        anchor: Some("republic"),
    },
    GovernmentDisplay {
        key: "city_league",
        group: Some("Civic and mercantile"),
        hint: "The Hanseatic and Lombard leagues: strong towns, weak centre, no common treasury. Lower extraction than a monarchy.",
        anchor: Some("republic"),
    },
    GovernmentDisplay {
        key: "sacral_monarchy",
        group: Some("Religious"),
        hint: "A ruler whose authority is sacred (Byzantium, the Caliphate). A little more extraction than Monarchy; its religion is not modelled.",
        anchor: Some("monarchy"),
    },
    GovernmentDisplay {
        key: "holy_order",
        group: Some("Religious"),
        hint: "A military-monastic order (the Teutonic Order). Reads as Oligarchy in the manpower model.",
        anchor: Some("oligarchy"),
    },
    GovernmentDisplay {
        key: "feudal_realm",
        group: Some("Monarchic"),
        hint: "Revenue and troops sit with the vassals (Capetian France). A weak centre: lower extraction than Monarchy.",
        anchor: Some("monarchy"),
    },
    GovernmentDisplay {
        key: "nomad_khanate",
        group: Some("Kin-based"),
        hint: "The Mongols, the Turkic khaganates. Low extraction, but its levy of free horsemen reaches further (a levy bonus, no larger standing army).",
        anchor: Some("tribal_confederacy"),
    },
    GovernmentDisplay {
        key: "stratocracy",
        group: Some("Imperial and military"),
        hint: "The army is the state (the Mamluks, the Tokugawa bakufu). High extraction; Empire's citizen body.",
        anchor: Some("empire"),
    },
    GovernmentDisplay {
        key: "tributary_hegemony",
        group: Some("Imperial and military"),
        hint: "Tribute from nominally autonomous subjects (the Aztec Triple Alliance). Extraction without administration; Empire's citizen body.",
        anchor: Some("empire"),
    },
];

/// One `AG_TECH_LEVELS` row (reference line 14816).
///
/// Fields: `key` is the persisted identifier (camelCase, as the reference
/// writes it); `label` and `hint` are display prose for the picker only and
/// never feed a computation.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AgTechLevel {
    pub key: &'static str,
    pub label: &'static str,
    /// The England agricultural-labour-share series (Broadberry & Gardner
    /// 2013; CAMPOP) converted to farmers:urbanite. See this module's own
    /// doc for why nothing in this port reads it yet.
    pub farmers_per_urbanite: f64,
    pub hint: &'static str,
}

/// `AG_TECH_LEVELS` (reference line 14816), in order. Index 1
/// (`traditionalAgrarian`) is the reference's own default for every
/// faction and the fallback [`civ_ag_tech_by_key`] returns.
///
/// Provenance of `farmers_per_urbanite`: each value is the reference's own
/// literal, and each is `f / (1 - f)` for the farming share `f` that the row's
/// `hint` quotes -- 0.95 -> 19.0, 0.90 -> 9.0, 0.80 -> 4.0, 0.50 -> 1.0,
/// 0.31 -> 0.45 (0.45/1.45 = 0.310), 0.13 -> 0.15 (0.15/1.15 = 0.130). The
/// shares themselves come from the England agricultural-labour series the
/// field doc cites (Broadberry & Gardner 2013; CAMPOP); this port did not
/// re-derive them. The rows are ordered by decreasing farmers_per_urbanite;
/// never reorder -- `civ_ag_tech_by_key`'s fallback is index 1.
pub const AG_TECH_LEVELS: [AgTechLevel; 6] = [
    AgTechLevel {
        key: "subsistence",
        label: "Subsistence (hoe, no plow)",
        farmers_per_urbanite: 19.0,
        hint: "~95% of the population farms. No plow — digging-stick/hoe cultivation.",
    },
    AgTechLevel {
        key: "traditionalAgrarian",
        label: "Traditional Agrarian (ard plow)",
        farmers_per_urbanite: 9.0,
        hint: "~90% farms. The pre-v1.54 default for every faction — unchanged old-save behaviour.",
    },
    AgTechLevel {
        key: "advancedAgrarian",
        label: "Advanced Agrarian (heavy plow, 3-field)",
        farmers_per_urbanite: 4.0,
        hint: "~80% farms. Heavy iron plow, three-field rotation, horse collar — high/late medieval.",
    },
    AgTechLevel {
        key: "improvedAgrarian",
        label: "Improved Agrarian — \"mastered the plow\"",
        farmers_per_urbanite: 1.0,
        hint: "~50% farms. Multi-course rotation, drainage, enclosure, selective breeding (England ~1700-1760).",
    },
    AgTechLevel {
        key: "earlyIndustrial",
        label: "Early Industrial — \"barely industrial\"",
        farmers_per_urbanite: 0.45,
        hint: "~31% farms. Steam threshing/reaper, first chemical fertilizer, pre-mass-import (England ~1800).",
    },
    AgTechLevel {
        key: "industrial",
        label: "Industrial",
        farmers_per_urbanite: 0.15,
        hint: "~13% farms. Mechanisation, synthetic nitrogen, rail/steamship grain trade.",
    },
];

/// `_civAgTechByKey` (reference line 14833): the named level, or Traditional
/// Agrarian -- the reference's own pre-v1.54 default -- for anything
/// unrecognised.
pub fn civ_ag_tech_by_key(key: &str) -> &'static AgTechLevel {
    AG_TECH_LEVELS
        .iter()
        .find(|t| t.key == key)
        .unwrap_or(&AG_TECH_LEVELS[1])
}

/// True when `key` names a real entry of `table`'s `(key, label)` rows --
/// the guard every setter at the boundary uses so a typo from GDScript is
/// rejected rather than stored.
///
/// Pure lookup, no normalisation: the comparison is exact and case-sensitive
/// because keys are persisted identifiers. Must never be loosened to a
/// prefix or case-insensitive match -- that would let a typo through the very
/// guard it exists to be.
pub fn has_key(table: &[(&str, &str)], key: &str) -> bool {
    table.iter().any(|&(k, _)| k == key)
}

/// A deterministic, culture-aware religion pick for a **fresh** faction --
/// built 2026-09-23 and **wired live the same day** into
/// `cartalith-godot`'s `FactionEntry::default_for` (owner: "Should this go
/// live? — Yes, wire it in now"), replacing the reference's uniform
/// `"none"` seed for every index but `0` ("Unclaimed", left alone). This is
/// a real behaviour change, not a flavour one: `civ_faction_aggregates`'s
/// `religious` term is `0.0` exactly when `faction_has_religion` is `false`,
/// and every fresh faction used to be `"none"` -- per this repository's own
/// discipline (`MISTAKES.md`, "Change generated output") that change is
/// disclosed here and at the wiring call site, not silently absorbed.
///
/// **Never returns `"none"`** -- the whole point is that a faction gets a
/// religion. `"none"` stays reachable through a hand edit (the
/// `cartalith-godot` boundary's `set_field`), exactly as today.
///
/// Uses [`crate::belief::compat`], not a second opinion about culture-religion
/// fit: for the five terrain-themed cultures (`highland`/`desert`/
/// `riverlands`/`sylvan`/`maritime`) `compat` names exactly one best-fit
/// religion at `value == 1.0` (`CIV_RELIGION_DOMAIN`'s bijection onto the
/// five terrain keys), so the pick is a pure function of culture and carries
/// no randomness. For the two unthemed cultures (`common`/`imperial`) every
/// non-`"none"` religion ties at `belief::NEUTRAL_COMPAT` -- `compat` has no
/// basis to discriminate among them (`belief`'s own module doc, disclosure
/// 1) -- so `faction_index` breaks the tie by cycling through the tied set,
/// which spreads successive same-culture factions across different
/// religions instead of collapsing them onto one.
///
/// **Candidates are the reference's eight only** (`CIV_RELIGIONS[..
/// CIV_RELIGIONS_REFERENCE_LEN]`, minus `"none"`): the seven religions FH-R2
/// R2-1 appended on 2026-10-12 are never a default (Ruling CG item 3,
/// `FH_R2_PLAN.md` Q2). Without this bound the unthemed tie would grow from
/// 7 to 14 and every unthemed faction at index >= 7 would change religion
/// (`FH_R2_PLAN.md` §4.1) -- tested by
/// `default_religion_never_picks_an_appended_religion`.
///
/// Float discipline: every `Compat::value` this module produces is one of
/// the exact literals `0.0`/`0.5`/`1.0` (`belief::compat`'s own doc states
/// this), so comparing them with `==` after a `fold` is exact, not an
/// epsilon question.
pub fn civ_default_religion(culture_key: &str, faction_index: usize) -> &'static str {
    let candidates: Vec<&'static str> = CIV_RELIGIONS[..CIV_RELIGIONS_REFERENCE_LEN]
        .iter()
        .filter(|&&(k, _)| k != "none")
        .map(|&(k, _)| k)
        .collect();
    let best = candidates
        .iter()
        .map(|&k| crate::belief::compat(k, culture_key).value)
        .fold(f64::MIN, f64::max);
    let tied: Vec<&'static str> =
        candidates.into_iter().filter(|&k| crate::belief::compat(k, culture_key).value == best).collect();
    tied[faction_index % tied.len()]
}

/// A deterministic government pick for a **fresh** faction -- built and
/// wired live 2026-09-23, the same day and for the same reason as
/// [`civ_default_religion`]: `manpower::GOVERNMENT_EXTRACTION` and
/// `manpower::CITIZEN_SHARE` are keyed by exactly this vocabulary and read
/// per faction (`civ_military_bridge.rs`), so varying the default changes a
/// fresh world's military-manpower numbers. See [`CIV_GOVERNMENTS`]'s own doc
/// for the correction -- this is no longer "pure flavour".
///
/// **No culture-side correlation** -- unlike religion, nothing in this port
/// gives a culture a civic-structure lean ([`crate::Culture`] is `key`/`syl`/
/// `sfx`, a naming pool only), so inventing one would be exactly the
/// fabrication `belief.rs`'s module doc warns against. This is therefore a
/// plain deterministic spread over [`CIV_GOVERNMENTS`]'s eight real
/// reference forms (excluding `"none"`, which stays Unclaimed-only):
/// `faction_index - 1` walked mod 8, so eight consecutive factions see each
/// form exactly once before the cycle repeats. A future pass correlating this
/// with something real (settlement count, `Rules`) is a refinement on top, not
/// a replacement.
///
/// **Candidates are the reference's nine only** (`CIV_GOVERNMENTS[..
/// CIV_GOVERNMENTS_REFERENCE_LEN]`, minus `"none"`; G1-1, Ruling CZ Q6 and
/// Ruling CJ). Without this bound the modulus would grow with every appended
/// form and every fresh faction at index 9 or above would change government
/// (`GOVERNMENTS_SCOPE.md` §4.3: 16 of 24 factions on a 24-faction world with
/// the six core forms). Tested by
/// `default_government_never_picks_an_appended_form`, and measured by
/// `cartalith-godot`'s `g1_baseline` governments column.
pub fn civ_default_government(faction_index: usize) -> &'static str {
    let candidates: Vec<&'static str> = CIV_GOVERNMENTS[..CIV_GOVERNMENTS_REFERENCE_LEN]
        .iter()
        .filter(|&&(k, _)| k != "none")
        .map(|&(k, _)| k)
        .collect();
    candidates[faction_index.saturating_sub(1) % candidates.len()]
}

/// Unit tests for the roster's vocabulary tables, the faction colour
/// function, and the deterministic religion/government defaults for a
/// fresh faction.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: `civ_faction_color(0)` is exactly (198, 57, 57), indices 7 and 8 give different
    /// colours (only that one pair is compared), and the function returns the same value for the
    /// same index (13).
    #[test]
    fn faction_color_is_deterministic_and_spread() {
        // Index 0 is hue 0 -> pure red at s=0.55, l=0.5.
        assert_eq!(civ_faction_color(0), (198, 57, 57));
        // Two consecutive indices must not land on the same hue.
        assert_ne!(civ_faction_color(7), civ_faction_color(8));
        // Deterministic.
        assert_eq!(civ_faction_color(13), civ_faction_color(13));
    }

    /// Protects: only loosely what its name says. The sector walk is the test's own arithmetic
    /// (`137.508 * k % 360` for k in 0..6, asserted to touch five of the six 60-degree sectors) and
    /// never reads `civ_faction_color`; the code under test is only asked that each of 64 indices
    /// gives a colour whose channels sum above zero.
    #[test]
    fn faction_color_covers_every_hue_branch() {
        // 137.508 * k % 360 walks five of the six 60-degree sectors for k in 0..6 (asserted below).
        let mut sectors = [false; 6];
        for k in 0..6 {
            let h = (k as f64 * 137.508) % 360.0;
            sectors[(h / 60.0) as usize] = true;
        }
        assert_eq!(sectors.iter().filter(|&&s| s).count(), 5);
        // Every produced colour is a real, in-range RGB triple.
        for k in 0..64 {
            let (r, g, b) = civ_faction_color(k);
            assert!(r as u16 + g as u16 + b as u16 > 0);
        }
    }

    /// Protects: `civ_ag_tech_by_key` finds a real key's row (checked
    /// against its exact `farmers_per_urbanite`) and falls back to
    /// `AG_TECH_LEVELS[1]` (Traditional Agrarian), not index 0, for an
    /// unrecognised key.
    #[test]
    fn ag_tech_by_key_falls_back_to_traditional_agrarian() {
        assert_eq!(civ_ag_tech_by_key("industrial").farmers_per_urbanite, 0.15);
        assert_eq!(
            civ_ag_tech_by_key("nonsense").key,
            "traditionalAgrarian",
            "the reference's own fallback is AG_TECH_LEVELS[1], not [0]"
        );
    }

    /// Protects: the vocabulary table lengths (7 traits, 10 specialisations, 15 religions after the
    /// Ruling CG re-baseline with the reference's 8 pinned separately, 15 governments after the
    /// Ruling CZ re-baseline with the reference's 9 pinned separately, 6
    /// agricultural tech levels, 7 faction bases), the trait at index 6 being "administrative"
    /// (appended, never reordered), and `has_key` finding a real religion key and rejecting a
    /// near-miss.
    #[test]
    fn vocabularies_are_the_reference_lengths() {
        assert_eq!(CIV_TRAITS.len(), 7);
        assert_eq!(CIV_SPECIALISATIONS.len(), 10);
        // RE-BASELINED 2026-10-12 under Ruling CG: 8 -> 15 (FH-R2 R2-1 appended
        // seven archetypes). The reference's own length is still pinned, as a
        // literal, through `CIV_RELIGIONS_REFERENCE_LEN` below.
        assert_eq!(CIV_RELIGIONS.len(), 15);
        assert_eq!(CIV_RELIGIONS_REFERENCE_LEN, 8, "the reference's eight, `none` included");
        // RE-BASELINED 2026-10-25 under Ruling CZ: 9 -> 15 (G1-1 appended the
        // six core forms), then 15 -> 17 (G1-2, the optional pair). The
        // reference's own length is still pinned, as a literal, through
        // `CIV_GOVERNMENTS_REFERENCE_LEN` below.
        assert_eq!(CIV_GOVERNMENTS.len(), 17);
        assert_eq!(CIV_GOVERNMENTS_REFERENCE_LEN, 9, "the reference's nine, `none` included");
        assert_eq!(AG_TECH_LEVELS.len(), 6);
        assert_eq!(CIV_FACTION_BASE.len(), 7);
        assert_eq!(CIV_TRAITS[6].0, "administrative", "v1.28 appended, never reordered");
        assert!(has_key(&CIV_RELIGIONS, "old_gods"));
        assert!(!has_key(&CIV_RELIGIONS, "sun_cult_"));
    }

    /// Protects: every `CIV_PRIMARY_SPECIALISATION` key must exist in the full picker
    /// vocabulary -- otherwise the editor could never select the value the
    /// economy layer keys off.
    #[test]
    fn primary_specialisation_keys_are_a_subset() {
        // Protects: every key in `crate::CIV_PRIMARY_SPECIALISATION` is selectable in
        // the editor's full vocabulary, so the economy layer's input is reachable.
        for (k, _) in crate::CIV_PRIMARY_SPECIALISATION {
            assert!(
                CIV_SPECIALISATIONS.iter().any(|&(s, _)| s == k),
                "{k} missing from CIV_SPECIALISATIONS"
            );
        }
    }

    /// Protects: the five terrain-themed cultures each have exactly one best-fit
    /// religion (`CIV_RELIGION_DOMAIN`'s bijection), so the pick must not
    /// depend on `faction_index` at all -- two different factions of the same
    /// themed culture get the same religion, which is the correlation this
    /// function exists to provide.
    #[test]
    fn default_religion_is_forced_for_themed_cultures_regardless_of_index() {
        // Protects: the five terrain-themed cultures always map to their single
        // best-fit religion (exact keys asserted), independent of `faction_index`.
        assert_eq!(civ_default_religion("highland", 2), "sky_pantheon");
        assert_eq!(civ_default_religion("highland", 9), "sky_pantheon");
        assert_eq!(civ_default_religion("desert", 3), "sun_cult");
        assert_eq!(civ_default_religion("riverlands", 4), "earth_mother");
        assert_eq!(civ_default_religion("sylvan", 5), "old_gods");
        assert_eq!(civ_default_religion("maritime", 6), "sea_lords");
    }

    /// Protects: never `"none"`, whatever the culture -- the one hard rule.
    #[test]
    fn default_religion_never_returns_none() {
        // Protects: `civ_default_religion` never returns "none", for any of eight
        // culture keys (including an unknown one) across indices 0..20.
        for culture in ["common", "imperial", "highland", "desert", "riverlands", "sylvan", "maritime", "nonsense"] {
            for i in 0..20 {
                assert_ne!(civ_default_religion(culture, i), "none", "culture={culture} i={i}");
            }
        }
    }

    /// Protects: the two unthemed cultures have no basis to discriminate among the
    /// seven non-`"none"` religions (`belief::compat` ties them all at
    /// `NEUTRAL_COMPAT`), so the tie-break must actually vary with
    /// `faction_index` -- otherwise every "common"-culture faction on the map
    /// would silently converge on the same religion.
    #[test]
    fn default_religion_cycles_the_tie_for_unthemed_cultures() {
        // Protects: for an unthemed culture the tie-break walks all seven candidate
        // religions (distinct), is deterministic, and wraps with period 7.
        let picks: Vec<&str> = (0..7).map(|i| civ_default_religion("common", i)).collect();
        let distinct: std::collections::BTreeSet<&str> = picks.iter().copied().collect();
        assert_eq!(distinct.len(), 7, "seven candidates, seven indices, all distinct: {picks:?}");
        // Deterministic: same index, same culture, same answer.
        assert_eq!(civ_default_religion("common", 3), civ_default_religion("common", 3));
        // And it cycles rather than growing unboundedly.
        assert_eq!(civ_default_religion("common", 0), civ_default_religion("common", 7));
    }

    /// Protects: an unrecognised culture key is `belief::compat`'s `CultureUnthemed`
    /// case for every candidate -- same tie as `common`/`imperial`, not a
    /// panic and not a fabricated verdict.
    #[test]
    fn default_religion_treats_an_unknown_culture_as_unthemed() {
        // Protects: an unrecognised culture key behaves exactly like the unthemed
        // "common" culture rather than panicking or inventing a verdict.
        assert_eq!(civ_default_religion("nonsense", 1), civ_default_religion("common", 1));
    }

    /// Protects: R2-1 is append-only. The reference's eight keep their index,
    /// key and label (a save stores the key; `share` arrays index by
    /// position), and the seven appended entries are the research document's
    /// table (`RELIGION_GOVERNMENT_EXPANSION_RESEARCH.md`, "7 new entries"),
    /// keys and labels verbatim and in its order -- literals, not a
    /// re-reading of the table under test.
    #[test]
    fn religions_are_appended_never_reordered() {
        let reference = [
            ("none", "None / secular"),
            ("sun_cult", "Sun Cult"),
            ("earth_mother", "Earth Mother"),
            ("sea_lords", "Sea Lords"),
            ("sky_pantheon", "Sky Pantheon"),
            ("ancestor_rites", "Ancestor Rites"),
            ("flame_creed", "Flame Creed"),
            ("old_gods", "Old Gods"),
        ];
        let appended = [
            ("one_god", "The One God"),
            ("revealed_law", "The Revealed Law"),
            ("covenant_folk", "The Covenant"),
            ("the_path", "The Middle Path"),
            ("mysteries", "The Mysteries"),
            ("spirit_ways", "Spirit Ways"),
            ("god_king", "The Divine Throne"),
        ];
        assert_eq!(CIV_RELIGIONS[..8], reference);
        assert_eq!(CIV_RELIGIONS[8..], appended);
    }

    /// Protects: Ruling CG item 3's line -- no culture, at any faction index,
    /// ever defaults to an R2-1-appended religion. Without the
    /// `CIV_RELIGIONS_REFERENCE_LEN` bound in `civ_default_religion` the
    /// unthemed tie grows to fourteen and index 8 of `common` lands on
    /// `one_god`, so this fails (and so does the `("common", 0) == ("common",
    /// 7)` period check above).
    #[test]
    fn default_religion_never_picks_an_appended_religion() {
        for culture in ["common", "imperial", "highland", "desert", "riverlands", "sylvan", "maritime", "nonsense"] {
            for i in 0..64 {
                let k = civ_default_religion(culture, i);
                let pos = CIV_RELIGIONS.iter().position(|&(rk, _)| rk == k).expect("a roster key");
                assert!(pos < 8, "culture={culture} i={i} picked appended {k:?}");
            }
        }
    }

    /// Protects: the reference's nine `CIV_GOVERNMENTS` minus `"none"` are eight forms; the cycle must walk
    /// all eight before repeating, and index 1 (the first real faction) must
    /// not land on `"none"`.
    #[test]
    fn default_government_cycles_every_real_form() {
        // Protects: indices 1..=8 yield eight distinct non-"none" governments and
        // the cycle wraps at index 9 (period 8), deterministically.
        let picks: Vec<&str> = (1..=8).map(civ_default_government).collect();
        let distinct: std::collections::BTreeSet<&str> = picks.iter().copied().collect();
        assert_eq!(distinct.len(), 8, "eight non-none forms, eight indices, all distinct: {picks:?}");
        assert!(!picks.contains(&"none"));
        // Wraps at the ninth.
        assert_eq!(civ_default_government(1), civ_default_government(9));
        // Deterministic.
        assert_eq!(civ_default_government(4), civ_default_government(4));
    }

    /// Protects: G1-1 is append-only. The reference's nine keep their index,
    /// key and label (a save stores the key), and the appended forms are
    /// `GOVERNMENTS_SCOPE.md` §2's table, keys and labels verbatim and in its
    /// order -- literals, not a re-reading of the table under test.
    #[test]
    fn governments_are_appended_never_reordered() {
        let reference = [
            ("none", "None / Unclaimed"),
            ("chiefdom", "Chiefdom"),
            ("tribal_confederacy", "Tribal Confederacy"),
            ("monarchy", "Monarchy"),
            ("oligarchy", "Oligarchy"),
            ("republic", "Republic"),
            ("theocracy", "Theocracy"),
            ("empire", "Empire"),
            ("city_state", "City-State"),
        ];
        let appended = [
            ("merchant_republic", "Merchant Republic"),
            ("city_league", "City League"),
            ("sacral_monarchy", "Sacral Monarchy"),
            ("holy_order", "Holy Order"),
            ("feudal_realm", "Feudal Realm"),
            ("nomad_khanate", "Nomadic Khanate"),
            // G1-2, the optional pair.
            ("stratocracy", "Military Regime"),
            ("tributary_hegemony", "Tributary Hegemony"),
        ];
        assert_eq!(CIV_GOVERNMENTS[..9], reference);
        assert_eq!(CIV_GOVERNMENTS[9..], appended);
    }

    /// Protects: Ruling CJ's line and Ruling CZ Q6 -- no faction index ever
    /// defaults to a G1-appended form. Without the
    /// `CIV_GOVERNMENTS_REFERENCE_LEN` bound in `civ_default_government` the
    /// cycle grows to fourteen and index 9 lands on `merchant_republic`, so
    /// this fails (and so does the period-8 check above).
    #[test]
    fn default_government_never_picks_an_appended_form() {
        for i in 0..64 {
            let k = civ_default_government(i);
            let pos = CIV_GOVERNMENTS.iter().position(|&(gk, _)| gk == k).expect("a roster key");
            assert!(pos < 9, "i={i} picked appended {k:?}");
        }
    }

    /// Protects: G1-3's display table: one row per vocabulary key, in the same
    /// order, every group one of the five, Unclaimed alone ungrouped, every
    /// appended form (and only those) naming a reference anchor, and every
    /// hint one non-empty line.
    #[test]
    fn government_display_covers_the_vocabulary_in_order() {
        assert_eq!(GOVERNMENT_DISPLAY.len(), CIV_GOVERNMENTS.len());
        for (i, (d, &(k, _))) in GOVERNMENT_DISPLAY.iter().zip(CIV_GOVERNMENTS.iter()).enumerate() {
            assert_eq!(d.key, k, "row {i}");
            assert_eq!(d.group.is_none(), k == "none", "{k}");
            if let Some(g) = d.group {
                assert!(GOVERNMENT_GROUPS.contains(&g), "{k}: {g}");
            }
            assert_eq!(d.anchor.is_some(), i >= CIV_GOVERNMENTS_REFERENCE_LEN, "{k}");
            if let Some(a) = d.anchor {
                let pos = CIV_GOVERNMENTS.iter().position(|&(rk, _)| rk == a);
                assert!(pos.is_some_and(|p| p > 0 && p < CIV_GOVERNMENTS_REFERENCE_LEN), "{k}: {a}");
            }
            assert!(!d.hint.is_empty() && !d.hint.contains(char::from(10)), "{k}");
        }
        for g in GOVERNMENT_GROUPS {
            assert!(GOVERNMENT_DISPLAY.iter().any(|d| d.group == Some(g)), "{g} is empty");
        }
    }

    /// Protects: `civ_default_government` never returns `"none"` for any
    /// index, matching the "no fresh faction defaults to Unclaimed's form"
    /// rule stated on [`CIV_GOVERNMENTS`].
    #[test]
    fn default_government_never_returns_none() {
        for i in 0..20 {
            assert_ne!(civ_default_government(i), "none", "i={i}");
        }
    }
}
