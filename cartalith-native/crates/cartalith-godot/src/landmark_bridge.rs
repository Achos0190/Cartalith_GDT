//! The Landmark Generation dock's thin `Variant`-adjacent helpers over
//! `cartalith_civ::landmark` — `LANDMARK_UI_DESIGN.md` §9's wiring table.
//!
//! ## Almost everything here already lives in `cartalith_civ::landmark`
//!
//! That module's own doc states why: *"the panel must not own the
//! vocabulary, or the 49 keys, ranges and labels get hardcoded a second time
//! on the GDScript side and drift."* [`cartalith_civ::landmark::LandmarkStore`]
//! already bundles the settings a panel writes and the last run's result it
//! reads; [`cartalith_civ::landmark::LandmarkSettings`] already has
//! `Default`, `cap`/`is_armed`/`set_cap`/`set_armed`/`radius_km`; every enum
//! (`LandmarkClass`, `LandmarkFamily`, `LandmarkLimit`) already has its own
//! `as_str()`. `WorldGen` in `lib.rs` holds exactly one new field —
//! `landmark_store: cartalith_civ::landmark::LandmarkStore` — and the
//! `#[func]` surface there converts it to/from `Variant` types directly
//! against that crate's own accessors, not against anything reinvented here.
//!
//! ## What this module actually adds
//!
//! Two things the crate deliberately does **not** provide:
//!
//! 1. **Unknown-key rejection.** `LandmarkSettings::set_cap`/`set_armed`
//!    insert unconditionally — reasonable for a crate that trusts its
//!    caller, wrong for a boundary that takes a raw `String` off the wire.
//!    A typo'd key from GDScript must be refused, not silently turned into a
//!    fiftieth landmark type. [`set_cap`]/[`set_armed`] add that check via
//!    [`cartalith_civ::landmark::kind_spec`], which already exists for
//!    exactly this kind of lookup.
//! 2. **`class_key` string -> [`LandmarkClass`].** The crate has
//!    `LandmarkClass::as_str()`/`LandmarkClass::all()` but no reverse
//!    lookup (it never needs one internally); `landmark_set_class_radius`'s
//!    `class_key: String` argument does. [`class_from_key`] is that lookup,
//!    built from the same `as_str()`/`all()` pair so it can never disagree
//!    with them.
//!
//! Crowding is clamped to `[0, 3]`, not the `LANDMARK_UI_DESIGN.md` §4.1
//! dial copy's `0.25×..2.00×` — `LandmarkSettings::crowding`'s own doc
//! comment states the field's real valid range as `0..3` (`ScatterRule::
//! density`'s own range, "Higher packs tighter"), which is what this bridge
//! defers to; the UI's dial travel is a separate, later decision that can
//! narrow the *slider*, not the *value the engine accepts*.
//!
//! ## Style
//!
//! Deliberately **free of any `godot` dependency**, the isolation
//! `cartalith_civ::faction_roster` and the engine's `params.rs` both argue for. `lib.rs` owns the
//! `WorldGen` field, the `Variant`/Dictionary conversion, the `LandmarkInputs`
//! assembly, and the `#[func]` surface itself.

/// The rejected-candidate list's own `#[godot_api(secondary)]` surface —
/// `LARGE_ITEM_RULINGS.md`'s Landmark-funnel ruling, second half.
///
/// A submodule rather than more of this file precisely because of the "Style"
/// note above: that isolation is worth keeping, and a `#[func]` cannot be
/// written without `godot`. Same split as `label_bridge.rs` /
/// `label_bridge/generate.rs`.
mod rejects;

use cartalith_civ::landmark::{kind_spec, LandmarkClass, LandmarkSettings};

/// [`LandmarkSettings::crowding`]'s own documented range.
pub const CROWDING_MIN: f64 = 0.0;
/// Upper bound of the same range. `3.0` is `LandmarkSettings::crowding`'s own
/// documented maximum (`ScatterRule::density`'s range), not a value chosen here.
pub const CROWDING_MAX: f64 = 3.0;

/// Writes one type's cap. Returns `false`, changing nothing, for a key
/// [`cartalith_civ::landmark::kinds`] does not carry — a typo from GDScript
/// is rejected, never silently turned into a fiftieth type. Floored at zero;
/// negative caps have no meaning.
pub fn set_cap(settings: &mut LandmarkSettings, key: &str, v: i64) -> bool {
    if kind_spec(key).is_none() {
        return false;
    }
    settings.set_cap(key, v.max(0) as u32);
    true
}

/// Arms/disarms one type. Same unknown-key rejection as [`set_cap`].
pub fn set_armed(settings: &mut LandmarkSettings, key: &str, on: bool) -> bool {
    if kind_spec(key).is_none() {
        return false;
    }
    settings.set_armed(key, on);
    true
}

/// Always succeeds — clamped to [`CROWDING_MIN`]..[`CROWDING_MAX`] (and to
/// `1.0`, the field's own default, for a non-finite input — the same
/// NaN-hazard discipline `LandmarkSettings::radius_km`'s own doc comment
/// states for the same field). There is no value this can reject.
pub fn set_crowding(settings: &mut LandmarkSettings, v: f64) -> bool {
    settings.crowding = if v.is_finite() { v.clamp(CROWDING_MIN, CROWDING_MAX) } else { 1.0 };
    true
}

/// The reverse of [`LandmarkClass::as_str`] — see this module's own doc for
/// why the crate does not carry this lookup itself.
fn class_from_key(key: &str) -> Option<LandmarkClass> {
    LandmarkClass::all().into_iter().find(|c| c.as_str() == key)
}

/// Writes one class's radius. Returns `false` for a `class_key` outside
/// `"continental"`/`"regional"`/`"local"`/`"cultural"`. Floored at zero km
/// (and at a non-finite input) — a negative or NaN separation has no
/// meaning and would corrupt [`LandmarkSettings::radius_km`]'s own division.
pub fn set_class_radius(settings: &mut LandmarkSettings, class_key: &str, km: f64) -> bool {
    let Some(class) = class_from_key(class_key) else { return false };
    settings.class_radius_km[class.index()] = if km.is_finite() { km.max(0.0) } else { 0.0 };
    true
}

/// Always succeeds — a plain boolean has nothing to reject.
pub fn set_cross_competition(settings: &mut LandmarkSettings, on: bool) -> bool {
    settings.cross_type_competition = on;
    true
}

/// [`cartalith_civ::landmark::LandmarkInputs::settlements`]'s own element —
/// this pass reads three numbers off a settlement, not the whole record
/// (see that field's own doc comment). Pure mapping, kept here so
/// `landmark_run()` in `lib.rs` reads as assembly rather than conversion.
pub fn settlement_to_site(s: &cartalith_civ::NamedSettlement) -> cartalith_civ::landmark::LandmarkSite {
    cartalith_civ::landmark::LandmarkSite {
        x: s.placement.x,
        y: s.placement.y,
        population: s.pop as f64,
    }
}

/// [`cartalith_civ::landmark::LandmarkInputs::civ_sites`]' own element (Ruling IW, N1): the
/// settlement's cell, people, faction, tier, `tid`, name and founding year. `founded` is the
/// place-extras table's own `Option` (Ruling FO item 1), passed through: `None` stays `None`,
/// never a year 0. `belief` is this settlement's row of the current belief layer
/// (`CivData::belief_current`), `None` when there is none; its plurality becomes `belief_faith`
/// (Ruling IW Q7), and `None` stays `None` rather than being filled from the faction's faith.
pub fn civ_site(
    s: &cartalith_civ::NamedSettlement,
    extras: &crate::civ_roster_bridge::PlaceExtrasTable,
    belief: Option<&cartalith_civ::belief::SettlementReligionState>,
) -> cartalith_civ::landmark::CivSite {
    cartalith_civ::landmark::CivSite {
        x: s.placement.x,
        y: s.placement.y,
        population: s.pop as f64,
        faction: s.placement.faction,
        kind: s.placement.kind,
        tid: s.tid,
        name: s.name.clone(),
        founded: extras.0.get(&s.tid).and_then(|e| e.founded),
        belief_faith: belief.and_then(|b| cartalith_civ::belief::religion_key(b.plurality())),
    }
}

/// [`cartalith_civ::landmark::LandmarkInputs::manual_icons`]'s own element,
/// and the origin filter that field's doc requires — owner ruling 14's
/// spacing half, the reason the ruling chose one collection over two.
///
/// `None` for a [`IconOrigin::Generated`] icon, which is not an oversight and
/// not a degradation: after ruling 14 one collection holds both origins, and
/// a generated icon **is** a landmark's own glyph. Feeding it back into the
/// pass that placed it would make generation avoid itself — every re-run
/// would place fewer than the last. Only a hand-placed icon is an obstacle.
///
/// Pure mapping like [`settlement_to_site`] beside it, and for the same
/// reason: two numbers, so `landmark_run()` in `lib.rs` reads as assembly.
/// Coordinate hygiene is deliberately **not** repeated here — a non-finite
/// mark is skipped by `cartalith_civ::landmark::generate`'s own seeding loop,
/// one copy, so this boundary and that pass cannot disagree about which icons
/// are in force.
pub fn icon_to_mark(
    icon: &cartalith_assets::manual::ManualIcon,
) -> Option<cartalith_civ::landmark::ManualIconMark> {
    match icon.origin {
        cartalith_assets::manual::IconOrigin::Manual => {
            Some(cartalith_civ::landmark::ManualIconMark { x: icon.x, y: icon.y })
        }
        cartalith_assets::manual::IconOrigin::Generated => None,
    }
}

/// The per-row snowline the Glacial feature landmark gates on, or `None` for the one share-of-the-peak height
/// (owner Ruling JQ item 4). `Some` only for a world whose glacial pass ran (`passes.glacial`) **and** whose
/// `WorldParams::glacier_ela_draw` is on: the rows are the latitude's equilibrium line in metres
/// (`cartalith_engine::glacial_ela_rows_at`), the line that pass carved at. Pure so the wiring in `landmark_run()`
/// can be tested without Godot. Must never invent rows for a world whose pass did not run: `pool_glacial` then keeps
/// reporting `NoTerrain`.
pub fn glacial_snow_rows(rp: &cartalith_engine::WorldParams, gh: usize, world: bool, sea: f64) -> Option<Vec<f64>> {
    (rp.passes.glacial && rp.glacier_ela_draw)
        .then(|| cartalith_engine::glacial_ela_rows_at(gh, world, sea, rp.climate.lat_n, rp.climate.lat_s, rp.peak_m))
}

/// Unit tests for the settings setters and the pure mappings above; none
/// needs Godot, which is the point of keeping this module free of it.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: Ruling JQ item 4's landmark wiring. The rows exist only with both the glacial pass and the switch on,
    /// are the metres line (equator 4 500 m at a 4 000 m peak is above the whole 0.58 range, so its row is above 1.0,
    /// a pole's row is the sea), and one per grid row. MUTATION: `&&` to `||`, or dropping either operand, turns an
    /// `is_none` assertion red; the latitude arguments swapped turns the pole assertion red.
    #[test]
    fn the_glacial_snow_rows_need_the_pass_and_the_switch() {
        let mut rp = cartalith_engine::WorldParams::defaults(16, 181, 1);
        rp.peak_m = 4000.0;
        rp.passes.glacial = true;
        rp.glacier_ela_draw = true;
        let rows = glacial_snow_rows(&rp, 181, true, 0.42).expect("both on");
        assert_eq!(rows.len(), 181);
        assert!(rows[90] > 1.0, "the equator's 4 500 m is over a 4 000 m peak: {}", rows[90]);
        assert!((rows[0] - 0.42).abs() < 1e-12 && (rows[180] - 0.42).abs() < 1e-12, "the poles sit at the sea");
        rp.glacier_ela_draw = false;
        assert!(glacial_snow_rows(&rp, 181, true, 0.42).is_none(), "the switch off keeps the one height");
        rp.glacier_ela_draw = true;
        rp.passes.glacial = false;
        assert!(glacial_snow_rows(&rp, 181, true, 0.42).is_none(), "no pass, no claim about ice");
    }

    /// Protects: unknown-key rejection -- a typo'd key must not grow `caps` into a
    /// fiftieth landmark type.
    #[test]
    fn set_cap_rejects_an_unknown_key_without_creating_it() {
        let mut s = LandmarkSettings::default();
        let n = s.caps.len();
        assert!(!set_cap(&mut s, "not_a_real_kind", 5), "an unknown key must be refused");
        assert_eq!(s.caps.len(), n, "a rejected key changes nothing, including its own count");
    }

    /// Protects: a known key is written, and a negative cap is floored at zero
    /// rather than wrapped through the `as u32` cast.
    #[test]
    fn set_cap_writes_a_known_key_and_floors_negative_at_zero() {
        let mut s = LandmarkSettings::default();
        let key = s.caps.keys().next().cloned().expect("kinds() must not be empty");
        assert!(set_cap(&mut s, &key, 12));
        assert_eq!(s.caps[&key], 12);
        assert!(set_cap(&mut s, &key, -5), "a known key is still accepted, just clamped");
        assert_eq!(s.caps[&key], 0);
    }

    /// Protects: unknown-key rejection for `armed`, and that both `true` and
    /// `false` round-trip on a known key.
    #[test]
    fn set_armed_rejects_an_unknown_key_and_writes_a_known_one() {
        let mut s = LandmarkSettings::default();
        assert!(!set_armed(&mut s, "not_a_real_kind", true));
        let key = s.armed.keys().next().cloned().expect("kinds() must not be empty");
        assert!(set_armed(&mut s, &key, false));
        assert_eq!(s.armed[&key], false);
        assert!(set_armed(&mut s, &key, true));
        assert_eq!(s.armed[&key], true);
    }

    /// Protects: the `[CROWDING_MIN, CROWDING_MAX]` clamp (checked against the
    /// constants and the in-range value 1.5 untouched) and that NaN falls back to
    /// the default `1.0` instead of poisoning the field.
    #[test]
    fn crowding_clamps_to_the_documented_range_and_survives_non_finite_input() {
        let mut s = LandmarkSettings::default();
        assert!(set_crowding(&mut s, 10.0));
        assert_eq!(s.crowding, CROWDING_MAX);
        assert!(set_crowding(&mut s, -1.0));
        assert_eq!(s.crowding, CROWDING_MIN);
        assert!(set_crowding(&mut s, 1.5));
        assert_eq!(s.crowding, 1.5);
        assert!(set_crowding(&mut s, f64::NAN));
        assert_eq!(s.crowding, 1.0, "a non-finite write falls back to the field's own default");
    }

    /// Protects: `class_from_key` rejection of an unknown class (state unchanged),
    /// that the right `class_radius_km` slot is written, and the floor at zero.
    #[test]
    fn class_radius_rejects_an_unknown_class_and_writes_the_right_slot() {
        let mut s = LandmarkSettings::default();
        let before = s.class_radius_km;
        assert!(!set_class_radius(&mut s, "continentalx", 10.0));
        assert_eq!(s.class_radius_km, before, "a rejected class changes nothing");
        assert!(set_class_radius(&mut s, "local", 9.5));
        assert_eq!(s.class_radius_km[LandmarkClass::Local.index()], 9.5);
        assert!(set_class_radius(&mut s, "continental", -3.0), "still accepted, just floored");
        assert_eq!(s.class_radius_km[LandmarkClass::Continental.index()], 0.0);
    }

    /// Protects: the "always succeeds" contract of the plain boolean setter, both
    /// directions.
    #[test]
    fn cross_competition_always_succeeds() {
        let mut s = LandmarkSettings::default();
        assert!(set_cross_competition(&mut s, true));
        assert!(s.cross_type_competition);
        assert!(set_cross_competition(&mut s, false));
        assert!(!s.cross_type_competition);
    }

    /// Protects: the settlement-to-site mapping (grid cell and population as
    /// `f64`), the only conversion `landmark_run` does for settlements.
    #[test]
    fn settlement_to_site_maps_position_and_population() {
        use cartalith_civ::{NamedSettlement, SettlementKind, SettlementPlacement};
        let s = NamedSettlement {
            tid: 1,
            placement: SettlementPlacement {
                x: 7,
                y: 9,
                suit: 0.5,
                faction: 1,
                capital: false,
                kind: SettlementKind::Town,
                coastal: false,
            },
            name: "Test".to_string(),
            pop: 4200,
        };
        let site = settlement_to_site(&s);
        assert_eq!(site.x, 7);
        assert_eq!(site.y, 9);
        assert_eq!(site.population, 4200.0);
    }

    /// Builds a test icon at (`x`, `y`) with the given origin; every other field
    /// is an arbitrary fixed value, as the filter under test reads only `origin`
    /// and the position.
    fn icon_at(x: f64, y: f64, origin: cartalith_assets::manual::IconOrigin)
        -> cartalith_assets::manual::ManualIcon
    {
        cartalith_assets::manual::ManualIcon {
            x,
            y,
            family: cartalith_assets::manual::ManualIconFamily::Poi,
            slot: "shrine".to_string(),
            set: None,
            scale: 1.0,
            origin,
        }
    }

    /// The filter owner ruling 14's one-collection choice makes necessary:
    /// only a hand-placed icon is an obstacle, because a generated one is a
    /// landmark's own glyph and the pass would otherwise avoid itself.
    ///
    /// Protects: the origin filter itself -- Manual maps (at the exact click
    /// position), Generated yields `None`.
    #[test]
    fn only_a_manual_icon_becomes_an_obstacle() {
        use cartalith_assets::manual::IconOrigin;
        let m = icon_to_mark(&icon_at(7.5, 9.25, IconOrigin::Manual))
            .expect("a hand-placed icon is an obstacle");
        assert_eq!((m.x, m.y), (7.5, 9.25), "the click position, not a rounded cell");
        assert!(
            icon_to_mark(&icon_at(7.5, 9.25, IconOrigin::Generated)).is_none(),
            "a generated icon must not make generation avoid its own output"
        );
    }

    /// The list is partitioned by origin, not thinned by it — the count that
    /// reaches the pass is exactly the hand-placed count.
    ///
    /// Protects: that a mixed collection is partitioned, not thinned (2 of 4,
    /// order kept).
    #[test]
    fn a_mixed_collection_yields_only_its_manual_half() {
        use cartalith_assets::manual::IconOrigin;
        let icons = [
            icon_at(1.0, 1.0, IconOrigin::Manual),
            icon_at(2.0, 2.0, IconOrigin::Generated),
            icon_at(3.0, 3.0, IconOrigin::Manual),
            icon_at(4.0, 4.0, IconOrigin::Generated),
        ];
        let marks: Vec<_> = icons.iter().filter_map(icon_to_mark).collect();
        assert_eq!(marks.len(), 2, "{marks:?}");
        assert_eq!(marks.iter().map(|m| m.x).collect::<Vec<_>>(), vec![1.0, 3.0]);
    }
}
