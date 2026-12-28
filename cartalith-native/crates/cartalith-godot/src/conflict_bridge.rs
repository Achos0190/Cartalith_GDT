//! `STORY_PLANNING_SCOPE.md` SP-4 -- the conflict overlay's Godot surface
//! over [`cartalith_civ::conflict`].
//!
//! The store is `WorldGen::conflicts`. Its lifecycle, decided here because
//! Ruling AO left it open ("behaviour on the referenced entity's
//! deletion/regenerate needs deciding by whoever builds it"):
//!
//! - **A new world** (`absorb`: generate, import) **or a closed project**
//!   (`load_save`, which `project_open` runs before restoring) **empties the
//!   store**, exactly as it empties knowledge links and landmarks. `tid`s
//!   restart at 1 in a new world, so a kept anchor would silently re-bind to
//!   an unrelated town; and free geometry drawn over the previous world's
//!   grid means nothing over the new one.
//! - **Auto-populate and Clear places** (`civ_populate`, `civ_clear_places`)
//!   replace every settlement on the *same* grid, and reissue `tid`s. The
//!   conflicts are kept -- the terrain they were drawn over is unchanged --
//!   but every anchor is **detached** first, baking the shape in where it is
//!   drawn ([`ConflictStore::detach_all`]).
//! - **One settlement deleted** (`civ_delete_settlement`), or a province
//!   whose seed stops being a seed after a recompute: the anchor is kept and
//!   reported `anchor_resolved: false`; the shape stays where it was attached.
//!   If the `tid` resolves again, it re-attaches.
//!
//! Saved in `entities/conflicts.json` (engine-owned; `project_bridge.rs`).

use cartalith_civ::conflict::{Conflict, ConflictAnchor, ConflictError, ConflictKind, ConflictStore};
use godot::prelude::*;

use crate::{CivData, WorldGen};

/// Where `a` is now, in grid cells (continuous, cell-*centre* convention --
/// see below), or `None` when it no longer resolves.
///
/// **Cell centre, not corner.** `s.placement.{x,y}` is the settlement's
/// integer cell index (the corner, `map_overlay.gd`'s `_cell_to_screen`
/// convention: it adds `+0.5` before projecting). A conflict's `points`,
/// though, are continuous grid coordinates drawn straight through
/// `_point_to_screen`, which adds nothing -- the same convention the free
/// (unanchored) test fixture in `campaign.rs` uses (`(0.5, 0.5)` for the cell
/// at index `(0, 0)`). Returning the raw index here put an anchored siege's
/// ring, and SP-4's own marker, half a cell up and left of the settlement's
/// pin. `+0.5` puts the anchor where the pin actually draws.
pub(crate) fn anchor_pos(civ: &CivData, a: ConflictAnchor) -> Option<(f64, f64)> {
    let tid = match a {
        ConflictAnchor::Settlement(t) => t,
        ConflictAnchor::Province(t) => {
            // Still a province seed? Otherwise the province it named is gone.
            province_of_seed(civ, t)?;
            t
        }
    };
    civ.settlements
        .iter()
        .find(|s| s.tid == tid)
        .map(|s| (s.placement.x as f64 + 0.5, s.placement.y as f64 + 0.5))
}

/// The province whose seed (capital) settlement carries `seed_tid`, or `None`
/// when no province is seeded there any more. A province anchor is stored as
/// its seed's `tid` ([`ConflictAnchor::Province`]), so this is how that name is
/// resolved against the live list; it never guesses a nearby province.
fn province_of_seed(civ: &CivData, seed_tid: u64) -> Option<&cartalith_civ::Province> {
    civ.province_list
        .iter()
        .find(|p| crate::regen_keep::seat_now(&civ.settlements, &civ.places.seat_order, p).is_some_and(|i| civ.settlements[i].tid == seed_tid))
}

/// Display name of the place `a` names, or `None` when it no longer resolves
/// (so the readout omits `anchor_name` rather than showing a stale or empty one).
fn anchor_name(civ: &CivData, a: ConflictAnchor) -> Option<String> {
    match a {
        ConflictAnchor::Settlement(t) => civ.settlements.iter().find(|s| s.tid == t).map(|s| s.name.clone()),
        ConflictAnchor::Province(t) => province_of_seed(civ, t).map(|p| p.name.clone()),
    }
}

/// SP-5's "the conflicts that touched" settlement `tid`: every anchor that
/// names this place -- the settlement itself, and the province it lies in
/// (by the live per-cell province raster, referenced as its seed's `tid`,
/// the way [`ConflictAnchor::Province`] stores it). When `tid` is itself a
/// province seed, that province is included even if the raster no longer
/// puts the seed's own cell in it. Empty for a `tid` no settlement carries.
/// With no province raster (a reopened archive that did not carry one) the
/// cell's province is unknown and only the seed rule can match -- `get`
/// finds nothing, which is not read as a province.
fn anchors_touching(
    settlements: &[cartalith_civ::NamedSettlement],
    provinces: &[i32],
    province_list: &[cartalith_civ::Province],
    // `PlaceRecord::seat_order`: the list the stored seats count in after a deletion.
    seat_order: &[u64],
    gw: usize,
    tid: u64,
) -> Vec<ConflictAnchor> {
    let Some(s) = settlements.iter().find(|s| s.tid == tid) else { return Vec::new() };
    let seed_tid = |p: &cartalith_civ::Province| crate::regen_keep::seat_now(settlements, seat_order, p).map(|i| settlements[i].tid);
    let mut out = vec![ConflictAnchor::Settlement(tid)];
    // Province ids are 1-based; the raster's 0 ("no province") matches none.
    let here = provinces.get(s.placement.y * gw + s.placement.x).copied().unwrap_or(0);
    if let Some(t) = province_list.iter().find(|p| p.id == here).and_then(seed_tid) {
        out.push(ConflictAnchor::Province(t));
    }
    if province_list.iter().any(|p| seed_tid(p) == Some(tid)) && !out.contains(&ConflictAnchor::Province(tid)) {
        out.push(ConflictAnchor::Province(tid));
    }
    out
}

/// The wire form of an anchor: a `(kind, tid)` pair of the strings the
/// dictionaries and the saved `entities/conflicts.json` use. Inverse of
/// [`anchor_from_key`]; the two must stay in step.
pub(crate) fn anchor_key(a: ConflictAnchor) -> (&'static str, u64) {
    match a {
        ConflictAnchor::Settlement(t) => ("settlement", t),
        ConflictAnchor::Province(t) => ("province", t),
    }
}

/// Parses [`anchor_key`]'s pair. `None` for an unknown kind or for `tid == 0`:
/// `tid`s start at 1, so 0 is the "no value" the GDScript side sends and must
/// never be read as a real anchor.
pub(crate) fn anchor_from_key(kind: &str, tid: u64) -> Option<ConflictAnchor> {
    match kind {
        "settlement" if tid > 0 => Some(ConflictAnchor::Settlement(tid)),
        "province" if tid > 0 => Some(ConflictAnchor::Province(tid)),
        _ => None,
    }
}

/// The player-facing sentence for a [`ConflictError`], shown in the dock's
/// error line. Wording only; carries no behaviour.
fn error_text(e: &ConflictError) -> String {
    match e {
        ConflictError::TooFewPoints { kind, need, got } => {
            format!("A {} needs at least {need} point(s); it has {got}.", kind.key())
        }
        ConflictError::EndBeforeStart => "The end year is before the start year.".into(),
        ConflictError::BadSide(f) => format!("Faction {f} cannot be a side."),
        ConflictError::NonFinitePoint => "A point is not a finite position.".into(),
        ConflictError::NoSuchConflict(id) => format!("No conflict #{id}."),
    }
}

/// Builds the `{ok, id, error?}` reply every mutating conflict `#[func]`
/// returns. `error` is **omitted** when empty (callers use `has("error")`),
/// never sent as an empty string.
fn result(ok: bool, id: u64, error: &str) -> VarDictionary {
    let mut d = vdict! { "ok" => ok, "id" => id as i64 };
    if !error.is_empty() {
        d.set("error", error);
    }
    d
}

/// Applies `fields` to `c`. Anchor changes are returned rather than applied,
/// because resolving one needs the civ layer. `Err` names the bad field.
fn apply_fields(c: &mut Conflict, fields: &VarDictionary) -> Result<Option<Option<ConflictAnchor>>, String> {
    let get_s = |k: &str| fields.get(k).and_then(|v| v.try_to::<GString>().ok()).map(|g| g.to_string());
    let get_i = |k: &str| fields.get(k).and_then(|v| v.try_to::<i64>().ok());
    if let Some(n) = get_s("name") {
        c.name = n.trim().to_string();
    }
    if let Some(k) = get_s("kind") {
        c.kind = ConflictKind::from_key(&k).ok_or_else(|| format!("Unknown conflict kind '{k}'."))?;
    }
    if let Some(y) = get_i("start_year") {
        c.start_year = y;
    }
    if fields.get("ongoing").and_then(|v| v.try_to::<bool>().ok()) == Some(true) {
        c.end_year = None;
    } else if let Some(y) = get_i("end_year") {
        c.end_year = Some(y);
    }
    if let Some(o) = get_s("outcome") {
        c.outcome = o.trim().to_string();
    }
    if let Some(v) = fields.get("sides") {
        let sides: Vec<i32> = if let Ok(p) = v.try_to::<PackedInt32Array>() {
            p.to_vec()
        } else if let Ok(a) = v.try_to::<VarArray>() {
            a.iter_shared().filter_map(|x| x.try_to::<i64>().ok()).map(|x| x as i32).collect()
        } else {
            return Err("'sides' must be an array of faction indices.".into());
        };
        c.sides = sides;
    }
    if let Some(v) = fields.get("points") {
        let p = v.try_to::<PackedVector2Array>().map_err(|_| "'points' must be a PackedVector2Array.".to_string())?;
        c.points = p.as_slice().iter().map(|v| (f64::from(v.x), f64::from(v.y))).collect();
    }
    Ok(match get_s("anchor_kind") {
        None => None,
        Some(k) if k == "none" || k.is_empty() => Some(None),
        Some(k) => {
            let tid = get_i("anchor_tid").unwrap_or(0).max(0) as u64;
            Some(Some(anchor_from_key(&k, tid).ok_or_else(|| format!("Bad anchor '{k}' #{tid}."))?))
        }
    })
}

impl WorldGen {
    /// Where anchor `a` resolves in the live civ layer, or `None` before any
    /// `generate()` or when the place is gone. Thin wrapper over [`anchor_pos`].
    fn conflict_anchor_now(&self, a: ConflictAnchor) -> Option<(f64, f64)> {
        self.civ.as_ref().and_then(|civ| anchor_pos(civ, a))
    }

    /// `apply_fields` then the anchor change, resolved against the live civ
    /// layer. Attaching to a place that does not resolve is refused -- only a
    /// place that exists now can be attached to.
    fn conflict_apply(&self, c: &mut Conflict, fields: &VarDictionary) -> Result<(), String> {
        let before = c.resolved_points(c.anchor.and_then(|a| self.conflict_anchor_now(a)));
        let had_points = fields.contains_key("points");
        let anchor_change = apply_fields(c, fields)?;
        let drawn = if had_points { c.points.clone() } else { before };
        if let Some(sides_bad) = c.sides.iter().find(|&&f| {
            !self.civ.as_ref().is_some_and(|civ| civ.faction_roster.is_assignable(f))
        }) {
            return Err(format!("Faction {sides_bad} is not a real faction in this world."));
        }
        match anchor_change {
            None => {
                // Newly drawn geometry under an existing, resolving anchor:
                // re-base it on where the anchor is now. (Unresolved: the new
                // points are already stored and draw as given.)
                if let Some(a) = c.anchor.filter(|_| had_points)
                    && let Some(at) = self.conflict_anchor_now(a)
                {
                    c.set_anchor(Some(a), at, drawn);
                }
            }
            Some(None) => c.set_anchor(None, (0.0, 0.0), drawn),
            Some(Some(a)) => {
                let at = self.conflict_anchor_now(a).ok_or_else(|| {
                    let (k, t) = anchor_key(a);
                    format!("No {k} #{t} in this world to attach to.")
                })?;
                c.set_anchor(Some(a), at, drawn);
            }
        }
        Ok(())
    }

    /// One conflict as the dictionary [`Self::conflict_list`] documents. Points
    /// are the **resolved** ones (translated by however far the anchor moved
    /// since attachment). `end_year` and the anchor keys are omitted rather than
    /// given a sentinel; `active` is judged at the Timeline cursor's year, `0`
    /// before a civ layer exists.
    fn conflict_dict(&self, c: &Conflict) -> VarDictionary {
        let now = c.anchor.and_then(|a| self.conflict_anchor_now(a));
        let pts: PackedVector2Array =
            c.resolved_points(now).iter().map(|&(x, y)| Vector2::new(x as f32, y as f32)).collect();
        let sides: PackedInt32Array = c.sides.iter().copied().collect();
        let year = self.civ.as_ref().map_or(0, |civ| civ.year);
        let mut d = vdict! {
            "id" => c.id as i64,
            "name" => c.name.as_str(),
            "kind" => c.kind.key(),
            "start_year" => c.start_year,
            "sides" => &sides,
            "outcome" => c.outcome.as_str(),
            "points" => &pts,
            "active" => c.active_in(year),
        };
        // An open-ended conflict has no end year: omitted, never a sentinel.
        if let Some(e) = c.end_year {
            d.set("end_year", e);
        }
        if let Some(a) = c.anchor {
            let (k, t) = anchor_key(a);
            d.set("anchor_kind", k);
            d.set("anchor_tid", t as i64);
            d.set("anchor_resolved", now.is_some());
            if let Some(n) = self.civ.as_ref().and_then(|civ| anchor_name(civ, a)) {
                d.set("anchor_name", n.as_str());
            }
        }
        d
    }
}

#[godot_api(secondary)]
impl WorldGen {
    /// The four drawable kinds, in tool order: `front`, `arrow` (polylines,
    /// two points or more), `siege`, `battle` (one-point markers).
    #[func]
    fn conflict_kinds() -> PackedStringArray {
        ConflictKind::ALL.iter().map(|k| GString::from(k.key())).collect()
    }

    /// Adds a conflict. `fields`: `name`, `kind`, `start_year`, `end_year`
    /// (or `ongoing: true`), `sides` (faction indices), `outcome`, `points`
    /// (`PackedVector2Array`, grid cells), and optionally `anchor_kind`
    /// (`"settlement"`/`"province"`/`"none"`) with `anchor_tid` (the
    /// settlement's `tid`, or the province's seed settlement's `tid`).
    /// Returns `{ok, id, error?}`.
    #[func]
    fn conflict_add(&mut self, fields: VarDictionary) -> VarDictionary {
        let mut c = Conflict {
            id: 0,
            name: String::new(),
            kind: ConflictKind::Front,
            start_year: self.civ.as_ref().map_or(0, |civ| civ.year),
            end_year: None,
            sides: Vec::new(),
            outcome: String::new(),
            points: Vec::new(),
            anchor: None,
            anchor_at: (0.0, 0.0),
        };
        if let Err(e) = self.conflict_apply(&mut c, &fields) {
            return result(false, 0, &e);
        }
        match self.conflicts.add(c) {
            Ok(id) => result(true, id, ""),
            Err(e) => result(false, 0, &error_text(&e)),
        }
    }

    /// Changes the fields present in `fields` (same keys as
    /// [`Self::conflict_add`]); absent keys are left alone. Nothing changes
    /// on a refusal. Returns `{ok, id, error?}`.
    #[func]
    fn conflict_update(&mut self, id: i64, fields: VarDictionary) -> VarDictionary {
        let id = id.max(0) as u64;
        let Some(mut c) = self.conflicts.get(id).cloned() else {
            return result(false, id, &error_text(&ConflictError::NoSuchConflict(id)));
        };
        if let Err(e) = self.conflict_apply(&mut c, &fields) {
            return result(false, id, &e);
        }
        match self.conflicts.replace(c) {
            Ok(()) => result(true, id, ""),
            Err(e) => result(false, id, &error_text(&e)),
        }
    }

    /// Deletes conflict `id`; `true` if one was removed, `false` for an unknown
    /// id (a negative id is floored to 0, which no conflict carries).
    #[func]
    fn conflict_delete(&mut self, id: i64) -> bool {
        self.conflicts.remove(id.max(0) as u64)
    }

    /// Every conflict, in creation order. Each: `id`, `name`, `kind`,
    /// `start_year`, `end_year` (absent when ongoing), `sides`
    /// (`PackedInt32Array`), `outcome`, `points` (**resolved**: translated by
    /// however far the anchor has moved), `active` (in the Timeline cursor's
    /// year, `get_civ_year()`), and when anchored `anchor_kind`, `anchor_tid`,
    /// `anchor_resolved`, and `anchor_name` (absent when unresolved).
    #[func]
    fn conflict_list(&self) -> Array<VarDictionary> {
        self.conflicts.conflicts.iter().map(|c| self.conflict_dict(c)).collect()
    }

    /// One conflict as [`Self::conflict_list`] describes it; empty for an
    /// unknown id.
    #[func]
    fn conflict_get(&self, id: i64) -> VarDictionary {
        self.conflicts.get(id.max(0) as u64).map_or_else(VarDictionary::new, |c| self.conflict_dict(c))
    }

    /// "What conflicts happened here" (Ruling AO): ids of the conflicts
    /// attached to settlement `tid` (`kind == "settlement"`) or to the
    /// province seeded by settlement `tid` (`kind == "province"`).
    #[func]
    fn conflicts_attached_to(&self, kind: GString, tid: i64) -> PackedInt64Array {
        anchor_from_key(&kind.to_string(), tid.max(0) as u64)
            .map_or_else(Vec::new, |a| self.conflicts.attached_to(a))
            .into_iter()
            .map(|i| i as i64)
            .collect()
    }

    /// SP-5: every conflict that touched settlement `tid` -- attached to it,
    /// or to the province it lies in (`anchors_touching`) -- as
    /// [`Self::conflict_list`] describes each, plus `via` (`"settlement"` /
    /// `"province"`: which anchor matched). Ordered by `start_year`, then
    /// creation order. Empty before any `generate()`, for `tid <= 0`, and for
    /// a `tid` no live settlement carries.
    #[func]
    fn conflicts_touching_settlement(&self, tid: i64) -> Array<VarDictionary> {
        let Some(civ) = self.civ.as_ref().filter(|_| tid > 0) else { return Array::new() };
        let anchors =
            anchors_touching(&civ.settlements, &civ.provinces, &civ.province_list, &civ.places.seat_order, self.gw.max(0) as usize, tid as u64);
        let mut hits: Vec<&Conflict> =
            self.conflicts.conflicts.iter().filter(|c| c.anchor.is_some_and(|a| anchors.contains(&a))).collect();
        hits.sort_by_key(|c| c.start_year);
        hits.iter()
            .map(|c| {
                let mut d = self.conflict_dict(c);
                d.set("via", c.anchor.map_or("", |a| anchor_key(a).0));
                d
            })
            .collect()
    }

    /// SP-4's "reads the numbers": one row per side, in side order --
    /// `faction`, `name`, and when the world has a manpower row for it,
    /// `standing_army`, `professional_core`, `field_army`,
    /// `emergency_mobilization`, `field_duration_days`,
    /// `emergency_duration_days`, `era`. The figures are
    /// `cartalith_civ::manpower`'s, through the same pass CIVIL ▸ Military
    /// shows (`manpower_by_faction`), so the two can never disagree.
    ///
    /// **They are the world as it stands, not the conflict's year.** The
    /// model reads the live settlement list and roster; `civ_goto_year`
    /// swaps only territory. So scrubbing to a conflict's year changes the
    /// territory term and nothing else -- stated in the readout, not hidden.
    /// A side with no row carries no manpower keys (absent, never zero).
    #[func]
    fn conflict_sides_manpower(&self, id: i64) -> Array<VarDictionary> {
        let Some(c) = self.conflicts.get(id.max(0) as u64) else { return Array::new() };
        let rows = self.manpower_by_faction();
        cartalith_civ::conflict::side_manpower(&c.sides, &rows)
            .iter()
            .map(|s| {
                let name = self
                    .civ
                    .as_ref()
                    .and_then(|civ| civ.faction_roster.0.get(s.faction as usize))
                    .map_or_else(String::new, |e| e.name.clone());
                let mut d = vdict! { "faction" => s.faction as i64, "name" => name.as_str() };
                if let Some(m) = s.manpower {
                    d.set("standing_army", m.standing_army);
                    d.set("professional_core", m.professional_core);
                    d.set("field_army", m.field_army);
                    d.set("emergency_mobilization", m.emergency_mobilization);
                    d.set("field_duration_days", m.field_duration_days);
                    d.set("emergency_duration_days", m.emergency_duration_days);
                    d.set("era", m.era_band.name);
                }
                d
            })
            .collect()
    }
}

/// Used by the passes that reissue every `tid` (see this module's doc).
pub(crate) fn detach_all(store: &mut ConflictStore, civ: Option<&CivData>) {
    store.detach_all(|a| civ.and_then(|c| anchor_pos(c, a)));
}

/// Unit tests for the anchor resolution and touching rules; the `#[func]`
/// surface needs a live `WorldGen` (a cdylib `GodotClass`) and is not
/// constructible here.
#[cfg(test)]
mod tests {
    use super::{anchor_name, anchor_pos, anchors_touching};
    use crate::CivData;
    use cartalith_civ::conflict::ConflictAnchor::{Province as P, Settlement as S};
    use cartalith_civ::{NamedSettlement, Province, SettlementKind, SettlementPlacement};

    /// A one-cell `y == 0` village `tid` at column `x`; every other field is a
    /// fixed arbitrary value the tests below do not read.
    fn town(tid: u64, x: usize) -> NamedSettlement {
        NamedSettlement {
            tid,
            placement: SettlementPlacement {
                x,
                y: 0,
                suit: 0.5,
                faction: 1,
                capital: false,
                kind: SettlementKind::Village,
                coastal: false,
            },
            name: format!("T{tid}"),
            pop: 100,
        }
    }

    /// A minimal `CivData` over `settlements` and (optionally) `province_list`
    /// -- everything else empty/default, matching `lib.rs`'s own test-only
    /// `empty_civ` helper (private to that module, so duplicated here rather
    /// than shared across files).
    fn civ(settlements: Vec<NamedSettlement>, province_list: Vec<Province>) -> CivData {
        CivData {
            rock_column: false,
            provinces_follow_terrain: false,
            settlements,
            ways: Vec::new(),
            sea_routes: Vec::new(),
            road_edges: Vec::new(),
            territory: Vec::new(),
            provinces: Vec::new(),
            province_list,
            continents: Vec::new(),
            trade_balances: Vec::new(),
            explanations: Vec::new(),
            water_bodies: Vec::new(),
            next_tid: 1,
            timeline: Vec::new(),
            year: 0,
            dens: Vec::new(),
            faction_roster: crate::civ_roster_bridge::FactionRoster::seeded(6),
            religions: Default::default(),
            place_extras: crate::civ_roster_bridge::PlaceExtrasTable::default(),
            village_tids: Default::default(),
            belief: Vec::new(),
            belief_seed_key: Vec::new(),
            places: Default::default(),
            territory_year: None,
            names_tracked: false,
        }
    }

    /// `OUTSTANDING_WORK.md` §2.11, "Anchored conflict marks sit half a cell
    /// off their settlement" -- `s.placement.{x,y}` is the settlement's
    /// integer cell (the corner: `map_overlay.gd::_cell_to_screen` puts the
    /// pin at `cell + 0.5`), so the anchor must resolve to `cell + 0.5` too,
    /// or a siege ring/SP-4 marker anchored to it draws half a cell off the
    /// pin (`_point_to_screen`, which a conflict's points go through, adds
    /// nothing). Old expectation: `(4.0, 0.0)` (the corner); new: `(4.5, 0.5)`
    /// (the centre).
    ///
    /// Protects: the half-cell fix -- an unknown `tid` stays unresolved rather
    /// than being guessed.
    #[test]
    fn a_settlement_anchor_resolves_to_the_cell_centre_not_the_corner() {
        let mut t = town(7, 4);
        t.placement.y = 0;
        let world = civ(vec![t], Vec::new());
        assert_eq!(anchor_pos(&world, S(7)), Some((4.5, 0.5)));
        // No such settlement: unresolved, not a guess.
        assert_eq!(anchor_pos(&world, S(99)), None);
    }

    /// A province anchor resolves through its seed settlement, the same
    /// cell-centre way.
    ///
    /// Protects: that a province anchor resolves only while its seed is still a
    /// province capital, and then to the seed's cell centre.
    #[test]
    fn a_province_anchor_resolves_through_its_seed_settlements_centre() {
        let world = civ(
            vec![town(7, 4)],
            vec![Province { id: 1, faction: 1, name: String::new(), capital_settlement_index: 0 }],
        );
        assert_eq!(anchor_pos(&world, P(7)), Some((4.5, 0.5)));
        // Not a seed of any province: unresolved.
        let world2 = civ(vec![town(7, 4)], Vec::new());
        assert_eq!(anchor_pos(&world2, P(7)), None);
    }

    /// Protects: a province anchor between a deletion and the next recompute. The stored seat numbers count one place too
    /// far then: read as they stand, the anchor of a province would jump to the neighbouring town's province, and a
    /// deleted seat would hand its province to another town. MUTATION: the stored number in `province_of_seed` or in
    /// `anchors_touching`.
    #[test]
    fn a_province_anchor_stays_on_its_seat_after_a_town_is_deleted() {
        let towns = vec![town(7, 0), town(8, 2), town(9, 3)];
        let list = vec![
            Province { id: 1, faction: 1, name: "of 8".into(), capital_settlement_index: 1 },
            Province { id: 2, faction: 1, name: "of 9".into(), capital_settlement_index: 2 },
        ];
        let mut world = civ(towns, list);
        world.places.before_delete(&world.settlements);
        world.settlements.remove(0);
        assert_eq!(anchor_name(&world, P(8)).as_deref(), Some("of 8"));
        assert_eq!(anchor_name(&world, P(9)).as_deref(), Some("of 9"));
        let touching = |w: &CivData, tid| anchors_touching(&w.settlements, &[0; 4], &w.province_list, &w.places.seat_order, 4, tid);
        assert_eq!(touching(&world, 8), vec![S(8), P(8)]);
        // Now the seat itself goes: its province has none, and no other town takes it.
        world.settlements.remove(0);
        assert_eq!(anchor_name(&world, P(8)), None);
        assert_eq!(anchor_name(&world, P(9)).as_deref(), Some("of 9"));
        assert_eq!(touching(&world, 9), vec![S(9), P(9)]);
    }

    /// Protects: SP-5's "touching" anchor set -- own settlement, then the
    /// province the raster puts the cell in, then the province it seeds -- in
    /// that order, with no duplicate, and nothing for an unknown `tid`.
    #[test]
    fn a_settlement_is_touched_by_itself_and_the_province_it_lies_in() {
        // Four cells in a row; tids 7 and 9 seed provinces 1 and 2, and
        // tid 8 lies in province 2 (cell 2). Province ids are deliberately
        // not the list positions' seed tids, so a mix-up cannot pass.
        let towns = [town(7, 0), town(8, 2), town(9, 3)];
        let raster = [1, 1, 2, 2];
        let list = [
            Province { id: 1, faction: 1, name: String::new(), capital_settlement_index: 0 },
            Province { id: 2, faction: 1, name: String::new(), capital_settlement_index: 2 },
        ];
        assert_eq!(anchors_touching(&towns, &raster, &list, &[], 4, 8), vec![S(8), P(9)]);
        assert_eq!(anchors_touching(&towns, &raster, &list, &[], 4, 7), vec![S(7), P(7)]);
        // A seed whose own cell the raster now puts elsewhere still owns its
        // province, alongside the one it lies in.
        let moved = [2, 1, 2, 2];
        assert_eq!(anchors_touching(&towns, &moved, &list, &[], 4, 7), vec![S(7), P(9), P(7)]);
        // Unowned cell: the settlement alone. Unknown tid: nothing.
        assert_eq!(anchors_touching(&towns, &[1, 1, 0, 2], &list, &[], 4, 8), vec![S(8)]);
        assert!(anchors_touching(&towns, &raster, &list, &[], 4, 99).is_empty());
    }
}
