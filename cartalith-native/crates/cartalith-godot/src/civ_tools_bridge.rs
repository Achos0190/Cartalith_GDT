//! The CIVIL tool group's Godot-facing bridge state — `UNIFIED_TOOL_PLAN.md`
//! milestone F, `DCC_SHELL_SPEC.md` §4.5.3's Settlement and Territory tools.
//!
//! Deliberately **free of any `godot` dependency**, the same isolation
//! `sculpt_bridge.rs`'s own module doc argues for: `lib.rs` owns the thin
//! `Variant`<->`f64`/`String` conversion and the `#[func]` surface; this
//! module owns the actual state (the territory-paint draft, the manual-
//! placement name/population RNG stream) and the pure helper functions that
//! stand between `cartalith-civ`'s tested primitives (`tools.rs`:
//! `civ_pick_place_at`, `civ_drop_place`, `merge_territory_paint`) and a
//! Godot method signature — with its own `#[cfg(test)]` suite below,
//! exercised by `cargo test -p cartalith-godot`'s ordinary unit-test pass,
//! no Godot runtime involved.
//!
//! ## §4.5.3 is a superset of what `cartalith-civ` actually models
//!
//! Two gaps found while binding this, both real and both reported rather
//! than papered over:
//!
//! - **POI is not a ported SETTLEMENT-TOOL concept** (Ruling EW item 4, 2026-11-14, reversed CV-01 for *user-placed* points of
//!   interest, which live in `cartalith-civ/src/poi.rs` and `poi_bridge.rs`, outside this tool group). `cartalith-civ/src/tools.rs` ports
//!   Settlement (`civ_drop_place`) and Territory (`merge_territory_paint`)
//!   only; its own doc comment for `civ_place_pick_weight` says outright
//!   that "the reference's POI branch ... is likewise absent because this
//!   port has no POI concept." `_civDropPOI` has no Rust counterpart
//!   anywhere in the workspace. This module therefore binds Settlement and
//!   Territory only — no `civ_drop_poi`, no fabricated POI record type.
//! - **"Metropolis" IS a placeable kind, as of 2026-08-20.** It used not to
//!   be: `SettlementKind` carried only the five tiers `place_settlements`
//!   produces, and [`kind_from_str`] rejected `"metropolis"` like any other
//!   unknown string, leaving §4.5.3's own class list ("metropolis / city /
//!   town / village / hamlet") one tier wider than the engine. Porting
//!   `_civSelectMetropolises` (owner decision, 2026-08-20) added
//!   `SettlementKind::Metropolis` with the reference's real rank-5 tables,
//!   so the dropdown and the engine now agree exactly and this is no longer
//!   a gap (`GUI_GAP_REGISTER.md` CV-04). The **special** kinds (monastery/
//!   fortress/university/industrial) are still not modelled.
//!
//! ## Territory paint needs a draft, and needs one more thing besides
//!
//! `merge_territory_paint(territory: &mut [i32], paint: &[u8])` merges
//! in place and is not itself an undo-friendly primitive: once a stroke is
//! merged into `civ.territory`, the pre-paint value at every touched cell is
//! gone. Milestone C's own precedent — territory paint is `PaintStamp`/
//! `PaintLayer`, unchanged — supplies the missing piece: `PaintStamp`
//! implements `cartalith_spatial::pass::Stamp`, so it gets
//! `PassBuffer<PaintStamp>`'s draft/preview/discard for one in-progress
//! stroke for free, the same way `sculpt_bridge::SculptEditor` gets it for
//! `SculptStamp`.
//!
//! That alone would still make **subtract** (⇧, §4.5.3) a one-way street:
//! a subtract dab has to mean "let the computed base show through again,"
//! not merely "write faction 0," because a cell already painted by an
//! *earlier, already-committed* stroke has no `0` in `civ.territory` to
//! fall back to — that value was overwritten at the earlier commit. So this
//! module keeps two more things past the draft: [`CivTools::territory_base`]
//! (a pristine, once-only snapshot of `assign_territory`'s own output,
//! captured in `WorldGen::absorb`) and [`CivTools::territory_paint`], a
//! **persistent** `PaintLayer` that accumulates every committed stroke
//! (not just the most recent one). Every commit rebuilds `civ.territory`
//! from scratch as `territory_base` merged with the full accumulated
//! `territory_paint` — so an "erase" dab (`value = 0`) genuinely restores
//! the algorithmic answer at that cell, however many strokes came before it.
//!
//! ## The manual-placement name/population RNG needs its own stream
//!
//! `cartalith_civ::civ_name_rng()` is a **pure function of a fixed
//! constant** (`CIV_NAME_RNG_SEED_INPUT`) — calling it fresh on every click
//! would hand every unnamed settlement of a session the identical name and
//! population. `tools.rs`'s own doc comment on `civ_drop_place` anticipates
//! exactly this call site: naming/populating a hand-placed settlement is
//! "the caller's explicit choice, not a hidden one," specifically so it
//! does not steal draws from the auto-populate pass's own stream. This
//! bridge is that caller: [`CivTools::name_rng`] is seeded once (also in
//! `WorldGen::absorb`, via `civ_name_rng()`) and advances across every
//! manual placement made against one generated world, so repeated blank-name
//! drops still get distinct names — its own independent stream, never
//! shared with `compute_civilisation`'s. A save records its position
//! (`SAVEFILE_COMPAT.md` §9.1 `name_stream`) and a reopen resumes it
//! (`project_bridge.rs::civ_tools_for_reopen`), so the stream also runs on
//! across a save instead of restarting at the seed.
//!
//! ## "Contested cell" has no reference meaning — this bridge's own reading
//!
//! `DCC_SHELL_SPEC.md` §4.5.3 asks the Territory right dock for "a
//! contested-cell warning," but `assign_territory` produces a strict
//! single-owner-per-cell raster with no ambiguity or overlap representation
//! at all. [`contested_cell_count`] is this bridge's own reading, flagged as
//! an addition rather than parity (`DECISIONS.md` §7d): a claimed cell
//! counts as contested when it is 4-adjacent to a *different* faction's
//! claimed cell — a border-cell heuristic computed from data that already
//! exists, not a re-run of the cost-distance Voronoi. `cartalith_civ`
//! separately computes a genuine per-cell contested *fraction*
//! (`territory_influence`'s `TerritoryInfluence::contested`, the runner-up
//! ratio from the same Dijkstra sweep `assign_territory` runs) — a
//! different, continuous measure this bridge's own count does not read.

// `civ_drop_place`/`DropPlace`/`merge_territory_paint`/the pick-radius
// helpers live in `cartalith_civ::tools` (a real submodule, `pub mod
// tools;` -- not re-exported at the crate root), unlike
// `civ_base_pop_for_kind`/`civ_settle_name`/`NamedSettlement`/
// `SettlementKind`, which are declared directly in `cartalith-civ/src/
// lib.rs` itself. Two different paths into the same crate, kept separate
// below rather than glossed over with a blanket `cartalith_civ::*`.
use cartalith_civ::tools::{civ_drop_place, DropPlace};
use cartalith_civ::{civ_base_pop_for_kind, civ_settle_name, Culture, NamedSettlement, SettlementKind};
use cartalith_spatial::{DirtyTracker, PaintLayer, PaintStamp, PassBuffer};

/// Tile granularity for the territory-paint draft's `PassBuffer`/
/// `DirtyTracker` pair. Same reasoning as `sculpt_bridge::SCULPT_TILE_SIZE`
/// (no reference tiling concept to match — the reference paints straight
/// into `civTerritory` with no draft at all): a **labelled judgement**, the
/// same 64 as `SCULPT_TILE_SIZE`, small enough that one dab at the reference's
/// default `_civTerRadius` (5 cells, `cartalith_civ::tools::TERRITORY_BRUSH_RADIUS`)
/// or a few times it touches a handful of tiles, not one giant tile or
/// hundreds of tiny ones. (This comment used to cite a 20-cell "maximum" in
/// that constant's doc; the doc gives only the 5-cell initial value.)
pub const TERRITORY_TILE_SIZE: usize = 64;

/// `§4.5.3`'s Settlement class dropdown, resolved against the six tiers
/// `SettlementKind` actually has. Case-insensitive (a shell's own combo box
/// choice, not reference JS text). The exact inverse of
/// `journey_bridge::settlement_kind_key`; `None` for anything unrecognised
/// (the monastery/fortress/university/industrial special kinds included —
/// see this module's own doc comment).
pub fn kind_from_str(s: &str) -> Option<SettlementKind> {
    match s.to_ascii_lowercase().as_str() {
        "metropolis" => Some(SettlementKind::Metropolis),
        "capital" => Some(SettlementKind::Capital),
        "city" => Some(SettlementKind::City),
        "town" => Some(SettlementKind::Town),
        "village" => Some(SettlementKind::Village),
        "hamlet" => Some(SettlementKind::Hamlet),
        _ => None,
    }
}

/// The nearest **water-edge** cell to `(gx, gy)` within `max_r` cells: a
/// dry-land, non-water-body cell with sea, lake or river (`flow > flow_thresh`)
/// in its 8-neighbourhood, the test `cartalith_civ::civ_snap_to_water_edge`
/// uses for generated sites. `(gx, gy)` itself if it already qualifies; `None`
/// if nothing in range does (or `(gx, gy)` is out of bounds).
///
/// F37 (owner, 2026-11-21): this used to return the nearest *dry* cell, so the
/// "Snap to water" toggle only rescued a click that landed in water and never
/// moved a dry-land click to the shore, the opposite of its name. The nearest
/// land cell to a water click is itself a water-edge cell, so the rescue is kept.
/// Not a ported function: the reference has no hand-placement snap (`_civDropPlace`
/// refuses water). A full box scan keeps the true nearest when a diagonal and an
/// axis candidate tie on ring but not on distance; `max_r` is a handful of cells.
#[allow(clippy::too_many_arguments)]
pub fn nearest_water_edge_cell(gx: usize, gy: usize, gw: usize, gh: usize, field: &[f32], water_bodies: &[u8], flow: &[f32], flow_thresh: f64, sea: f64, max_r: f64) -> Option<(usize, usize)> {
    if gw == 0 || gh == 0 || gx >= gw || gy >= gh {
        return None;
    }
    let waterish = |x: isize, y: isize| {
        if x < 0 || y < 0 || x as usize >= gw || y as usize >= gh {
            return false;
        }
        let i = y as usize * gw + x as usize;
        (field[i] as f64) < sea || water_bodies[i] != 0 || flow.get(i).is_some_and(|&f| (f as f64) > flow_thresh)
    };
    let is_edge = |x: usize, y: usize| {
        let i = y * gw + x;
        if (field[i] as f64) < sea || water_bodies[i] != 0 {
            return false;
        }
        let (xi, yi) = (x as isize, y as isize);
        (-1..=1).any(|dy| (-1..=1).any(|dx| (dx != 0 || dy != 0) && waterish(xi + dx, yi + dy)))
    };
    if is_edge(gx, gy) {
        return Some((gx, gy));
    }
    let r = max_r.floor().max(0.0) as isize;
    let (cx, cy) = (gx as isize, gy as isize);
    let mut best: Option<(usize, usize, f64)> = None;
    for dy in -r..=r {
        for dx in -r..=r {
            let (x, y) = (cx + dx, cy + dy);
            if x < 0 || y < 0 || x as usize >= gw || y as usize >= gh {
                continue;
            }
            let d2 = (dx * dx + dy * dy) as f64;
            if d2 > max_r * max_r {
                continue;
            }
            let (xu, yu) = (x as usize, y as usize);
            if !is_edge(xu, yu) {
                continue;
            }
            if best.is_none_or(|(_, _, bd)| d2 < bd) {
                best = Some((xu, yu, d2));
            }
        }
    }
    best.map(|(x, y, _)| (x, y))
}

/// `civ_drop_place`'s `name: ""` default, resolved: a blank shell-supplied
/// name gets a real one from `civ_settle_name` (advancing `rng`); a
/// non-blank one is used verbatim. Trimmed before the blank check so a
/// shell that sends whitespace by accident still gets a generated name
/// rather than a settlement literally named " ".
///
/// `culture` is the settlement's faction's culture as the roster holds it
/// (`cartalith_civ::civ_faction_culture` over `FactionRoster::cultures`), so
/// a culture the user reassigned names the next drop -- the reference's own
/// `civFactionCulture[faction]` read.
pub fn manual_settlement_name(name: &str, culture: &Culture, rng: &mut cartalith_rng::Mulberry32) -> String {
    if name.trim().is_empty() {
        civ_settle_name(rng, culture)
    } else {
        name.to_string()
    }
}

/// `civ_drop_place`'s `pop: 1000` placeholder, resolved into the same
/// "properly named, tier-populated result" `tools.rs`'s own doc comment
/// invites a caller to build: `name_and_populate_settlements_with_rng`'s
/// exact formula (`base * (0.7 + suit*0.8) * (0.8 + rng*0.4)`), reused
/// rather than re-derived so a manual drop's population follows the same
/// curve an auto-populated one does. `suit` is `0.0` here (this bridge
/// samples no suitability raster at the click, same honesty `civ_drop_place`
/// itself already documents for its own `suit` field), which the formula's
/// own `0.7 + suit*0.8` folds down to a flat `x0.7`.
pub fn manual_settlement_pop(kind: SettlementKind, suit: f64, rng: &mut cartalith_rng::Mulberry32) -> u32 {
    let base = civ_base_pop_for_kind(kind);
    (base * (0.7 + suit * 0.8) * (0.8 + rng.next_f64() * 0.4)).round() as u32
}

/// `_civDropPlace` (via `cartalith_civ::civ_drop_place`) plus this bridge's
/// own naming/population resolution, in one call so `lib.rs`'s `#[func]`
/// stays thin. Returns the index the shell should select (an existing
/// settlement's, or the newly-appended one's) or `None` for every refusal
/// (`DropPlace::OutOfBounds`/`DropPlace::Water`) — `lib.rs` reports `None`
/// as `-1`, matching the rest of this crate's index-or-`-1` convention
/// (`explain_settlement`, etc).
#[allow(clippy::too_many_arguments)]
pub fn drop_settlement(
    settlements: &mut Vec<NamedSettlement>,
    next_tid: &mut u64,
    name_rng: &mut cartalith_rng::Mulberry32,
    gx: usize,
    gy: usize,
    pick_r: f64,
    field: &[f32],
    water_bodies: &[u8],
    gw: usize,
    gh: usize,
    sea: f64,
    world: bool,
    faction: i32,
    culture: &Culture,
    kind: SettlementKind,
    name: &str,
) -> Option<usize> {
    match civ_drop_place(settlements, gx, gy, pick_r, field, water_bodies, gw, gh, sea, world, faction, kind, 0.0) {
        DropPlace::Selected(i) => Some(i),
        DropPlace::Placed(mut s) => {
            s.name = manual_settlement_name(name, culture, name_rng);
            s.pop = manual_settlement_pop(kind, 0.0, name_rng);
            // `TIMELINE_SCOPE.md` milestone 1: a hand-placed settlement is
            // exactly the "placement time" this port's `tid` design assigns
            // at -- see `cartalith_civ::timeline`'s module doc.
            s.tid = cartalith_civ::timeline::civ_assign_tid(s.tid, next_tid);
            settlements.push(*s);
            Some(settlements.len() - 1)
        }
        DropPlace::OutOfBounds | DropPlace::Water => None,
    }
}

/// A claimed cell counts as contested when it borders (4-connected) a
/// *different* nonzero faction's claimed cell. See this module's own doc
/// comment: not a reference or engine concept, this bridge's own heuristic.
///
/// `faction == 0` ("Unclaimed", `assign_territory`'s own sentinel, never a
/// real assignable id -- `FactionAggregatesInput`'s own doc comment: index
/// 0 "never accumulates territory") always answers `0` rather than counting
/// unclaimed cells that happen to border a claimed one -- "how contested is
/// the unclaimed pool" is a category error this function refuses to
/// dignify with a number, the same way `assign_territory` itself never
/// treats `0` as an owner.
pub fn contested_cell_count(territory: &[i32], faction: i32, gw: usize, gh: usize) -> usize {
    // `territory.len() != gw * gh`: no whole claim grid (a reopened archive
    // that did not carry one) has no borders to count, and must not index.
    if faction == 0 || gw == 0 || gh == 0 || territory.len() != gw * gh {
        return 0;
    }
    let mut n = 0;
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            if territory[i] != faction {
                continue;
            }
            let mut bordered = false;
            if x > 0 {
                bordered |= is_other_faction(territory[i - 1], faction);
            }
            if x + 1 < gw {
                bordered |= is_other_faction(territory[i + 1], faction);
            }
            if y > 0 {
                bordered |= is_other_faction(territory[i - gw], faction);
            }
            if y + 1 < gh {
                bordered |= is_other_faction(territory[i + gw], faction);
            }
            if bordered {
                n += 1;
            }
        }
    }
    n
}

/// Whether `cell` is claimed (non-zero) by a faction other than `faction`.
/// Unclaimed `0` is never "other", which is what keeps open ground from
/// counting as a border in [`contested_cell_count`].
fn is_other_faction(cell: i32, faction: i32) -> bool {
    cell != 0 && cell != faction
}

/// The Territory lasso's rasteriser (owner request, 2026-09-23): a `gw*gh`
/// mask, `1` for every cell whose **centre** `(x + 0.5, y + 0.5)` lies inside
/// `ring`, `0` elsewhere. `ring` is in grid coordinates, the space the shell's
/// map clicks and `tool_overlay.gd`'s drawn ring share (cell `x` spans
/// `[x, x+1)` on screen), implicitly closed.
///
/// Even-odd rule, scanline with half-open edge crossings, so a
/// self-intersecting ring fills its lobes and not the overlap, and a vertex
/// exactly on a scanline is counted once. Fewer than three points, a
/// non-finite coordinate or a zero-area ring gives an all-zero mask. Cells off
/// the grid are clipped, never wrapped.
pub fn polygon_cell_mask(ring: &[(f64, f64)], gw: usize, gh: usize) -> Vec<u8> {
    let mut mask = vec![0u8; gw * gh];
    if ring.len() < 3 || ring.iter().any(|&(x, y)| !x.is_finite() || !y.is_finite()) {
        return mask;
    }
    let mut xs: Vec<f64> = Vec::new();
    for y in 0..gh {
        let cy = y as f64 + 0.5;
        xs.clear();
        for i in 0..ring.len() {
            let (x0, y0) = ring[i];
            let (x1, y1) = ring[(i + 1) % ring.len()];
            if (y0 <= cy) != (y1 <= cy) {
                xs.push(x0 + (cy - y0) / (y1 - y0) * (x1 - x0));
            }
        }
        xs.sort_by(f64::total_cmp);
        for pair in xs.chunks_exact(2) {
            // Cells whose centre x + 0.5 lies in [pair[0], pair[1]).
            let a = (pair[0] - 0.5).ceil().max(0.0);
            let b = (pair[1] - 0.5).ceil().min(gw as f64);
            let row = y * gw;
            for x in (a as usize)..(b.max(a) as usize) {
                mask[row + x] = 1;
            }
        }
    }
    mask
}

/// The `PaintLayer` value one territory stroke writes: `0` for subtract ("fall
/// through to the computed base", whatever `faction` says), otherwise the
/// faction id -- or `None` when the id does not fit the layer's `u8`. Refused,
/// never clamped: a clamp would paint a *different* faction (300 as 255) or
/// turn an add into an erase (-1 as 0), and neither is what was asked for.
fn paint_value(faction: i32, subtract: bool) -> Option<u8> {
    if subtract { Some(0) } else { u8::try_from(faction).ok() }
}

/// The live CIVIL-tool-group state for one generated world: the territory
/// paint draft/accumulator pair, and the manual-placement name/population
/// RNG stream. See this module's own doc comment for why each exists.
pub struct CivTools {
    /// One in-progress territory stroke, not yet baked in.
    pub territory_draft: PassBuffer<PaintStamp>,
    pub territory_tracker: DirtyTracker,
    /// Every committed stroke this session, accumulated (not just the most
    /// recent commit) — see the module doc's "needs one more thing besides"
    /// section for why a single-stroke draft is not enough on its own to
    /// make subtract restore the computed base.
    pub territory_paint: PaintLayer,
    /// `assign_territory`'s own output, captured once in `WorldGen::absorb`
    /// before any paint touches it. Re-anchored only by [`CivTools::rebase`],
    /// when a civ recompute produces a new computed answer for it to be.
    pub territory_base: Vec<i32>,
    /// The manual-placement name/population stream, seeded once per world.
    /// See the module doc's RNG section.
    pub name_rng: cartalith_rng::Mulberry32,
}

impl CivTools {
    /// `gw x gh` must match the world's own grid — `territory_base.len()`
    /// is asserted against it defensively (`compute_civilisation` always
    /// produces a full-length `territory`, but this guards the same
    /// resolution-mismatch class of bug `PaintLayer::cells_mut`'s own
    /// reallocate-on-mismatch guard exists for).
    pub fn new(gw: usize, gh: usize, territory_base: Vec<i32>, seed: u32) -> Self {
        debug_assert_eq!(territory_base.len(), gw * gh, "territory_base must be gw*gh -- caller's own assign_territory output");
        let draft = PassBuffer::new(gw, gh, TERRITORY_TILE_SIZE);
        let tracker = DirtyTracker::new(draft.tile_count());
        // `civ_name_rng()` is a pure function of a fixed constant -- calling
        // it fresh per placement would repeat one name forever (see the
        // module doc). `seed` folds this world's own generation seed in so
        // two different worlds' manual-placement streams diverge too,
        // rather than every world's first hand-placed settlement sharing
        // one fixed name.
        let mut name_rng = cartalith_civ::civ_name_rng();
        // `% 17`: a labelled judgement, not a reference value -- a small prime
        // modulus that skips 0..=16 draws, enough to diverge worlds' first
        // names while keeping the burn-in loop trivially cheap. Two seeds that
        // agree mod 17 share a stream; accepted, since names are cosmetic.
        for _ in 0..(seed % 17) {
            name_rng.next_f64();
        }
        Self { territory_draft: draft, territory_tracker: tracker, territory_paint: PaintLayer::new(), territory_base, name_rng }
    }

    /// One dab, `subtract` selecting erase (`value = 0`, "fall through to
    /// the computed base") over paint (`value = faction`).
    ///
    /// Returns `false` and stages **nothing** when an add dab names a faction
    /// the layer cannot hold ([`paint_value`]: negative, or past `u8::MAX`)
    /// -- the refusal the GeoJSON import already makes
    /// (`geojson_apply::apply_territory`). This used to clamp, so faction 300
    /// silently painted faction 255 and faction -1 silently erased. A
    /// subtract dab writes no faction, so its `faction` is not read.
    pub fn paint_at(&mut self, gx: f64, gy: f64, faction: i32, radius: f64, subtract: bool) -> bool {
        let Some(value) = paint_value(faction, subtract) else { return false };
        self.territory_draft.push(PaintStamp::ungated(gx.round() as i64, gy.round() as i64, radius, value));
        true
    }

    /// The Territory lasso: stages `ring`'s interior ([`polygon_cell_mask`])
    /// into the same draft [`CivTools::paint_at`] feeds, as **one** stamp — a
    /// disc covering the ring's cell bounding box, gated by the inverted
    /// mask through `PaintStamp::mask` (skip where non-zero). One stamp, not
    /// one per cell, because `PassBuffer::push` snapshots the whole entry
    /// stack for draft undo, so per-cell pushes would be quadratic in area.
    /// Commit, discard, rebase and subtract-restores-the-base are therefore
    /// exactly the brush's. Returns the number of cells staged; `Some(0)`
    /// pushes nothing. `None` is a refusal, not an empty ring: an add ring
    /// naming a faction the layer cannot hold, exactly as
    /// [`CivTools::paint_at`] refuses it, with nothing staged.
    pub fn paint_polygon(&mut self, ring: &[(f64, f64)], faction: i32, subtract: bool) -> Option<usize> {
        let value = paint_value(faction, subtract)?;
        let (gw, gh) = (self.territory_draft.width(), self.territory_draft.height());
        let inside = polygon_cell_mask(ring, gw, gh);
        let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
        let mut n = 0;
        for (i, _) in inside.iter().enumerate().filter(|&(_, &v)| v != 0) {
            let (x, y) = (i % gw, i / gw);
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
            n += 1;
        }
        if n == 0 {
            return Some(0);
        }
        let (cx, cy) = (((x0 + x1) / 2) as i64, ((y0 + y1) / 2) as i64);
        let (dx, dy) = ((x1 as i64 - cx).max(cx - x0 as i64), (y1 as i64 - cy).max(cy - y0 as i64));
        // +1 so the inclusive `hypot > R` gate can never shave a bbox corner.
        let radius = ((dx * dx + dy * dy) as f64).sqrt() + 1.0;
        let gate: std::sync::Arc<[u8]> = inside.iter().map(|&v| (v == 0) as u8).collect();
        self.territory_draft.push(PaintStamp::new(cx, cy, radius, value, gate));
        Some(n)
    }

    /// Bakes the in-progress draft into `territory_paint`, then rebuilds
    /// `territory` in place from `territory_base` merged with the *whole*
    /// accumulated `territory_paint` -- not just this stroke. Returns
    /// `false` (a no-op) when there is nothing to commit, so a caller can
    /// skip the O(gw*gh) rebuild on a spurious commit with no dabs pending.
    pub fn commit(&mut self, territory: &mut Vec<i32>) -> bool {
        if self.territory_draft.is_empty() {
            return false;
        }
        let n = self.territory_base.len();
        self.territory_draft.commit(self.territory_paint.cells_mut(n), &mut self.territory_tracker, "territory_painted");
        self.recompose(territory);
        true
    }

    /// Rebuilds `territory` as `territory_base` merged with the whole
    /// accumulated `territory_paint` -- [`CivTools::commit`]'s tail, and the
    /// step a writer that fills `territory_paint` directly (the GeoJSON
    /// import, `geojson_apply::apply_geojson`) runs afterwards so the claim
    /// grid shows what it wrote.
    pub fn recompose(&self, territory: &mut Vec<i32>) {
        let mut rebuilt = self.territory_base.clone();
        if let Some(cells) = self.territory_paint.cells() {
            cartalith_civ::tools::merge_territory_paint(&mut rebuilt, cells);
        }
        *territory = rebuilt;
    }

    /// Re-anchors onto a freshly recomputed `assign_territory` output
    /// (`WorldGen::recompute_civilisation`, `GUI_GAP_REGISTER.md` SG-02):
    /// the new computed answer becomes `territory_base`, and every
    /// already-committed dab is merged back on top of it.
    ///
    /// Needed because [`CivTools::commit`] is driven by the *draft* and
    /// returns early when it is empty -- which it always is at recompute
    /// time. Without this the recompute would hand back a pristine
    /// `assign_territory` raster and silently erase every hand-painted
    /// border, while `territory_base` still described the pre-edit world so
    /// the *next* subtract stroke would restore stale cells.
    ///
    /// `territory` must be an **unpainted** computed answer. Handing it a grid
    /// that already carries the paint makes every painted cell part of the
    /// "computed" base, so a later subtract restores the paint instead of the
    /// computed owner -- which is why `lib.rs::civ_rebase_territory_paint`
    /// does not call this for Generate Roads, whose territory is the
    /// pre-run, already-painted grid.
    pub fn rebase(&mut self, territory: &mut Vec<i32>) {
        self.territory_base = territory.clone();
        if let Some(cells) = self.territory_paint.cells() {
            cartalith_civ::tools::merge_territory_paint(territory, cells);
        }
    }

    /// Drops the in-progress stroke. `territory_paint`/`territory` are
    /// untouched -- discard only ever affects what has not been committed.
    pub fn discard(&mut self) {
        self.territory_draft.discard();
    }
}

/// Unit tests for the CIVIL bridge: kind parsing, snap-to-land, manual
/// naming/population, drop refusals and `tid` assignment, the contested-cell
/// heuristic, the territory draft/commit/subtract life cycle, the lasso
/// rasteriser and the faction-id refusal. Pure Rust; no Godot runtime.
#[cfg(test)]
mod tests {
    use super::*;

    // ---------- kind_from_str ----------

    /// Protects: the six real tier names parse to their `SettlementKind` regardless of case.
    #[test]
    fn kind_from_str_accepts_the_six_real_tiers_case_insensitively() {
        assert_eq!(
            kind_from_str("Metropolis"),
            Some(SettlementKind::Metropolis)
        );
        assert_eq!(kind_from_str("Capital"), Some(SettlementKind::Capital));
        assert_eq!(kind_from_str("CITY"), Some(SettlementKind::City));
        assert_eq!(kind_from_str("town"), Some(SettlementKind::Town));
        assert_eq!(kind_from_str("Village"), Some(SettlementKind::Village));
        assert_eq!(kind_from_str("hamlet"), Some(SettlementKind::Hamlet));
    }

    /// Protects: the special kinds the engine does not model, and the empty string, are refused rather than mapped to a nearest tier.
    #[test]
    fn kind_from_str_rejects_the_unported_special_kinds_and_garbage() {
        assert_eq!(kind_from_str("monastery"), None);
        assert_eq!(kind_from_str("fortress"), None);
        assert_eq!(kind_from_str("university"), None);
        assert_eq!(kind_from_str("industrial"), None);
        assert_eq!(kind_from_str(""), None);
    }

    /// Protects: `kind_from_str` stays the exact inverse of `journey_bridge::settlement_kind_key` for every tier.
    /// `kind_from_str` and `journey_bridge::settlement_kind_key` must stay
    /// exact inverses -- `map_overlay.gd` keys its per-tier dicts on the
    /// latter's output and the Settlement tool feeds the former.
    #[test]
    fn kind_from_str_round_trips_every_settlement_kind_key() {
        for k in [
            SettlementKind::Metropolis,
            SettlementKind::Capital,
            SettlementKind::City,
            SettlementKind::Town,
            SettlementKind::Village,
            SettlementKind::Hamlet,
        ] {
            let key = crate::journey_bridge::settlement_kind_key(k);
            assert_eq!(kind_from_str(key), Some(k), "round trip for {key}");
        }
    }

    // ---------- nearest_water_edge_cell ----------

    /// Test fixture: a `w x h` world of water (height `0.2`, water body `1`) with a
    /// vertical land strip (height `0.6`, body `0`) over the columns `land_cols`.
    /// Paired with sea level `0.42` by the callers.
    fn strip_world(w: usize, h: usize, land_cols: std::ops::Range<usize>) -> (Vec<f32>, Vec<u8>) {
        let mut field = vec![0.2f32; w * h];
        let mut wb = vec![1u8; w * h];
        for y in 0..h {
            for x in land_cols.clone() {
                field[y * w + x] = 0.6;
                wb[y * w + x] = 0;
            }
        }
        (field, wb)
    }

    /// Protects: F37: a click in the strip's dry interior (x=9 of 6..12) snaps to the
    /// nearest shore cell (x=11, 2 away; the other shore is 3 away), not stays put as the old nearest-land rule did.
    #[test]
    fn nearest_water_edge_cell_moves_a_dry_click_to_the_shore() {
        let (field, wb) = strip_world(16, 16, 6..12);
        let flow = vec![0.0f32; 256];
        assert_eq!(nearest_water_edge_cell(9, 8, 16, 16, &field, &wb, &flow, 5.0, 0.42, 5.0), Some((11, 8)));
    }

    /// Protects: a click already on the shore stays put.
    #[test]
    fn nearest_water_edge_cell_keeps_a_shore_click() {
        let (field, wb) = strip_world(16, 16, 6..10);
        let flow = vec![0.0f32; 256];
        assert_eq!(nearest_water_edge_cell(6, 8, 16, 16, &field, &wb, &flow, 5.0, 0.42, 5.0), Some((6, 8)));
    }

    /// Protects: a water click within range lands on the nearest shore cell (the old rescue).
    #[test]
    fn nearest_water_edge_cell_finds_the_closest_shore_cell() {
        let (field, wb) = strip_world(16, 16, 6..10);
        let flow = vec![0.0f32; 256];
        assert_eq!(nearest_water_edge_cell(2, 8, 16, 16, &field, &wb, &flow, 5.0, 0.42, 10.0), Some((6, 8)));
    }

    /// Protects: a river counts as water. All land, one river column at x=12 (flow 9 > 5):
    /// a click at (8, 8) goes to x=11, the dry bank beside it, and the river cell itself is never chosen.
    #[test]
    fn nearest_water_edge_cell_snaps_to_a_river_bank() {
        let (w, h) = (16usize, 16usize);
        let field = vec![0.6f32; w * h];
        let wb = vec![0u8; w * h];
        let mut flow = vec![0.0f32; w * h];
        for y in 0..h {
            flow[y * w + 12] = 9.0;
        }
        assert_eq!(nearest_water_edge_cell(8, 8, w, h, &field, &wb, &flow, 5.0, 0.42, 5.0), Some((11, 8)));
    }

    /// Protects: nothing in range returns `None`, so the caller keeps the click (land) or refuses (water).
    #[test]
    fn nearest_water_edge_cell_returns_none_when_nothing_is_in_range() {
        let (field, wb) = strip_world(16, 16, 6..10);
        let flow = vec![0.0f32; 256];
        assert_eq!(nearest_water_edge_cell(0, 0, 16, 16, &field, &wb, &flow, 5.0, 0.42, 2.0), None);
    }

    // ---------- manual naming / population ----------

    /// Protects: a non-blank shell-supplied name is used exactly as given.
    #[test]
    fn manual_settlement_name_uses_the_given_name_verbatim_when_not_blank() {
        let mut rng = cartalith_civ::civ_name_rng();
        assert_eq!(manual_settlement_name("Port Callis", cartalith_civ::civ_default_culture(1), &mut rng), "Port Callis");
    }

    /// Protects: blank and whitespace-only names both get a generated one, and the shared RNG advances so two blank drops differ.
    #[test]
    fn manual_settlement_name_generates_one_when_blank_or_whitespace() {
        let mut rng = cartalith_civ::civ_name_rng();
        let a = manual_settlement_name("", cartalith_civ::civ_default_culture(1), &mut rng);
        let b = manual_settlement_name("   ", cartalith_civ::civ_default_culture(1), &mut rng);
        assert!(!a.is_empty());
        assert!(!b.is_empty());
        assert_ne!(a, b, "the stream must have advanced between the two calls, not repeated");
    }

    /// Protects: a manual drop's population is the auto-populate formula with `suit = 0`, i.e. `base * 0.7 * (0.8 + rng * 0.4)`, rounded -- recomputed independently from a second identical stream.
    #[test]
    fn manual_settlement_pop_matches_the_auto_populate_formula() {
        let mut rng_a = cartalith_civ::civ_name_rng();
        let mut rng_b = cartalith_civ::civ_name_rng();
        let expected = (civ_base_pop_for_kind(SettlementKind::Town) * 0.7 * (0.8 + rng_a.next_f64() * 0.4)).round() as u32;
        let got = manual_settlement_pop(SettlementKind::Town, 0.0, &mut rng_b);
        assert_eq!(got, expected);
    }

    // ---------- drop_settlement ----------

    /// Test fixture: an 8x8 world, empty settlement list, columns 0..3 water and
    /// the rest land, sea level `0.42`. Returns `(places, field, water_bodies, gw,
    /// gh, sea)`.
    fn drop_fixture() -> (Vec<NamedSettlement>, Vec<f32>, Vec<u8>, usize, usize, f64) {
        let (gw, gh) = (8usize, 8usize);
        let mut field = vec![0.6f32; gw * gh];
        let mut wb = vec![0u8; gw * gh];
        for y in 0..gh {
            for x in 0..3 {
                field[y * gw + x] = 0.2;
                wb[y * gw + x] = 1;
            }
        }
        (Vec::new(), field, wb, gw, gh, 0.42)
    }

    /// Protects: a land click appends one settlement, index 0, with a generated name and the requested faction.
    #[test]
    fn drop_settlement_appends_and_names_a_blank_placement() {
        let (mut places, field, wb, gw, gh, sea) = drop_fixture();
        let mut rng = cartalith_civ::civ_name_rng();
        let mut next_tid = 1u64;
        let idx = super::drop_settlement(&mut places, &mut next_tid, &mut rng, 5, 2, 5.0, &field, &wb, gw, gh, sea, false, 2, cartalith_civ::civ_default_culture(2), SettlementKind::Town, "");
        assert_eq!(idx, Some(0));
        assert_eq!(places.len(), 1);
        assert!(!places[0].name.is_empty());
        assert_eq!(places[0].placement.faction, 2);
    }

    /// Protects: water and out-of-grid clicks return `None` and add nothing to the settlement list.
    #[test]
    fn drop_settlement_refuses_water_and_out_of_bounds() {
        let (mut places, field, wb, gw, gh, sea) = drop_fixture();
        let mut rng = cartalith_civ::civ_name_rng();
        let mut next_tid = 1u64;
        assert_eq!(super::drop_settlement(&mut places, &mut next_tid, &mut rng, 1, 1, 5.0, &field, &wb, gw, gh, sea, false, 1, cartalith_civ::civ_default_culture(1), SettlementKind::Town, ""), None);
        assert_eq!(super::drop_settlement(&mut places, &mut next_tid, &mut rng, 99, 1, 5.0, &field, &wb, gw, gh, sea, false, 1, cartalith_civ::civ_default_culture(1), SettlementKind::Town, ""), None);
        assert!(places.is_empty());
    }

    /// Protects: clicking where a settlement already is selects it and does not stack a second one.
    #[test]
    fn drop_settlement_selects_an_existing_place_instead_of_stacking() {
        let (mut places, field, wb, gw, gh, sea) = drop_fixture();
        let mut rng = cartalith_civ::civ_name_rng();
        let mut next_tid = 1u64;
        let first = super::drop_settlement(&mut places, &mut next_tid, &mut rng, 5, 2, 5.0, &field, &wb, gw, gh, sea, false, 1, cartalith_civ::civ_default_culture(1), SettlementKind::Town, "First").unwrap();
        let second = super::drop_settlement(&mut places, &mut next_tid, &mut rng, 5, 2, 5.0, &field, &wb, gw, gh, sea, false, 1, cartalith_civ::civ_default_culture(1), SettlementKind::Town, "");
        assert_eq!(second, Some(first));
        assert_eq!(places.len(), 1, "clicking an existing place must not stack a second settlement");
    }

    /// Protects: a hand-placed settlement gets the next nonzero `tid`, and reselecting never advances the counter.
    /// `TIMELINE_SCOPE.md` milestone 1: a hand-placed settlement gets a
    /// real, nonzero, monotonically-increasing `tid` from the shared
    /// counter -- not the crate's `0` "unassigned" sentinel -- and re-
    /// clicking an existing settlement (the `Selected` branch) never
    /// consumes the counter.
    #[test]
    fn drop_settlement_assigns_a_real_tid_and_reuses_the_counter_across_drops() {
        let (mut places, field, wb, gw, gh, sea) = drop_fixture();
        let mut rng = cartalith_civ::civ_name_rng();
        let mut next_tid = 1u64;
        let first = super::drop_settlement(&mut places, &mut next_tid, &mut rng, 5, 2, 5.0, &field, &wb, gw, gh, sea, false, 1, cartalith_civ::civ_default_culture(1), SettlementKind::Town, "First").unwrap();
        assert_eq!(places[first].tid, 1);
        assert_eq!(next_tid, 2);
        let second = super::drop_settlement(&mut places, &mut next_tid, &mut rng, 7, 2, 1.0, &field, &wb, gw, gh, sea, false, 1, cartalith_civ::civ_default_culture(1), SettlementKind::Village, "Second").unwrap();
        assert_eq!(places[second].tid, 2);
        assert_eq!(next_tid, 3);
        // Re-clicking the first settlement selects it (no new tid drawn).
        let reselect = super::drop_settlement(&mut places, &mut next_tid, &mut rng, 5, 2, 5.0, &field, &wb, gw, gh, sea, false, 1, cartalith_civ::civ_default_culture(1), SettlementKind::Town, "");
        assert_eq!(reselect, Some(first));
        assert_eq!(next_tid, 3, "reselecting an existing settlement must not advance the counter");
    }

    // ---------- contested_cell_count ----------

    /// Protects: a claimed cell counts only when 4-adjacent to a different faction's claimed cell.
    #[test]
    fn contested_counts_only_cells_bordering_a_different_faction() {
        // 3x1: faction 1, faction 2, unclaimed.
        let territory = vec![1i32, 2, 0];
        assert_eq!(contested_cell_count(&territory, 1, 3, 1), 1);
        assert_eq!(contested_cell_count(&territory, 2, 3, 1), 1);
    }

    /// Protects: open ground between two cells of one faction is not a border.
    #[test]
    fn contested_ignores_unclaimed_neighbours() {
        // 3x1: faction 1, unclaimed, faction 1 -- neither claimed cell
        // touches a *different* faction, only open ground.
        let territory = vec![1i32, 0, 1];
        assert_eq!(contested_cell_count(&territory, 1, 3, 1), 0);
    }

    /// Protects: faction `0` (unclaimed) always answers `0`, never a count of the cells that border claims.
    #[test]
    fn contested_cell_count_of_an_unclaimed_faction_id_is_zero() {
        let territory = vec![1i32, 2, 3, 0];
        assert_eq!(contested_cell_count(&territory, 0, 4, 1), 0);
    }

    // ---------- CivTools: territory draft/commit/discard ----------

    /// Protects: a fresh `CivTools` has an empty draft, an unallocated paint layer and exactly the base it was given.
    #[test]
    fn new_civ_tools_has_no_pending_draft_and_the_given_base() {
        let base = vec![0i32; 16];
        let tools = CivTools::new(4, 4, base.clone(), 7);
        assert!(tools.territory_draft.is_empty());
        assert!(tools.territory_paint.is_unallocated());
        assert_eq!(tools.territory_base, base);
    }

    /// Protects: discarding a staged dab leaves nothing to commit and the territory unchanged.
    #[test]
    fn discard_leaves_the_committed_territory_untouched() {
        let base = vec![0i32; 16];
        let mut tools = CivTools::new(4, 4, base.clone(), 1);
        tools.paint_at(1.0, 1.0, 3, 1.0, false);
        tools.discard();
        assert!(tools.territory_draft.is_empty());
        let mut territory = base.clone();
        assert!(!tools.commit(&mut territory), "nothing left to commit after a discard");
        assert_eq!(territory, base);
    }

    /// Protects: a committed dab claims exactly its cell and every other cell keeps the base.
    #[test]
    fn commit_paints_over_the_base_and_leaves_unpainted_cells_alone() {
        let base = vec![0i32; 16]; // 4x4, all unclaimed
        let mut tools = CivTools::new(4, 4, base.clone(), 1);
        tools.paint_at(1.0, 1.0, 5, 0.0, false); // faction 5, radius 0 -> exactly cell (1,1)
        let mut territory = base.clone();
        assert!(tools.commit(&mut territory));
        assert_eq!(territory[1 * 4 + 1], 5);
        assert_eq!(territory[0], 0, "cells outside the dab fall through to the base");
    }

    /// Protects: subtract in a later commit falls through to the computed base (faction 9), not to unclaimed -- the reason `territory_base` exists.
    #[test]
    fn a_later_subtract_restores_the_base_even_across_two_commits() {
        let base = vec![9i32; 16]; // every cell pre-claimed by faction 9
        let mut tools = CivTools::new(4, 4, base.clone(), 1);
        tools.paint_at(1.0, 1.0, 3, 0.0, false); // faction 3 paints (1,1)
        let mut territory = base.clone();
        tools.commit(&mut territory);
        assert_eq!(territory[1 * 4 + 1], 3);

        // Second stroke, subtract at the same cell: must restore the
        // BASE's faction 9, not a bare 0 -- the whole reason this module
        // keeps `territory_base` instead of merging directly into the live
        // `territory` array every commit.
        tools.paint_at(1.0, 1.0, 3, 0.0, true);
        tools.commit(&mut territory);
        assert_eq!(territory[1 * 4 + 1], 9, "subtract must fall through to the computed base, not to unclaimed");
    }

    // ---------- Territory lasso: polygon_cell_mask / paint_polygon ----------

    /// Test helper: the `(x, y)` of every non-zero mask cell, in row-major order.
    fn cells_of(mask: &[u8], gw: usize) -> Vec<(usize, usize)> {
        mask.iter().enumerate().filter(|&(_, &v)| v != 0).map(|(i, _)| (i % gw, i / gw)).collect()
    }

    /// Protects: `polygon_cell_mask` fills the cells whose centres lie inside, and no others.
    #[test]
    fn lasso_square_fills_exactly_the_cells_whose_centres_it_encloses() {
        let m = polygon_cell_mask(&[(1.0, 1.0), (3.0, 1.0), (3.0, 3.0), (1.0, 3.0)], 5, 5);
        assert_eq!(cells_of(&m, 5), vec![(1, 1), (2, 1), (1, 2), (2, 2)]);
    }

    /// Protects: cells off the grid are clipped (full cover = 25 cells; an edge ring fills only the in-grid cells).
    #[test]
    fn lasso_running_off_the_grid_is_clipped_not_wrapped() {
        let all = polygon_cell_mask(&[(-2.0, -2.0), (7.0, -2.0), (7.0, 7.0), (-2.0, 7.0)], 5, 5);
        assert_eq!(all.iter().filter(|&&v| v != 0).count(), 25);
        let edge = polygon_cell_mask(&[(3.0, -1.0), (10.0, -1.0), (10.0, 2.0), (3.0, 2.0)], 5, 5);
        assert_eq!(cells_of(&edge, 5), vec![(3, 0), (4, 0), (3, 1), (4, 1)]);
    }

    /// Protects: a sub-cell ring takes a cell only if it encloses that cell's centre.
    #[test]
    fn lasso_smaller_than_a_cell_takes_the_one_centre_it_holds_or_none() {
        let one = polygon_cell_mask(&[(1.3, 1.3), (1.7, 1.3), (1.5, 1.7)], 4, 4);
        assert_eq!(cells_of(&one, 4), vec![(1, 1)]);
        let none = polygon_cell_mask(&[(1.1, 1.1), (1.4, 1.1), (1.4, 1.4)], 4, 4);
        assert!(cells_of(&none, 4).is_empty());
    }

    /// Protects: fewer than three points, a collinear (zero-area) ring, a NaN coordinate and an empty ring all give an empty mask.
    #[test]
    fn lasso_degenerate_rings_fill_nothing() {
        assert!(cells_of(&polygon_cell_mask(&[(0.0, 0.0), (4.0, 4.0)], 4, 4), 4).is_empty());
        assert!(cells_of(&polygon_cell_mask(&[(0.0, 0.0), (2.0, 2.0), (4.0, 4.0)], 4, 4), 4).is_empty());
        assert!(cells_of(&polygon_cell_mask(&[(0.0, 0.0), (f64::NAN, 3.0), (3.0, 3.0)], 4, 4), 4).is_empty());
        assert!(cells_of(&polygon_cell_mask(&[], 4, 4), 4).is_empty());
    }

    /// Protects: half-open edge crossings: a vertex exactly on a row's centre line counts once, so the row's span does not collapse.
    #[test]
    fn lasso_vertex_exactly_on_a_centre_row_is_crossed_once() {
        // The left vertex sits on row 1's centre line (y = 1.5): its two
        // edges must count as one crossing, or the row's span collapses.
        let m = polygon_cell_mask(&[(0.2, 1.5), (3.8, 0.2), (3.8, 2.8)], 4, 3);
        assert_eq!(&m[4..8], &[1, 1, 1, 1]);
    }

    /// Protects: the even-odd rule: a self-intersecting ring fills its lobes and leaves the wedges empty.
    #[test]
    fn lasso_self_intersecting_bowtie_fills_its_lobes_not_the_wedges() {
        // Edges (0,0)-(4,4), (4,4)-(4,0), (4,0)-(0,4), (0,4)-(0,0): left and
        // right lobes, the top and bottom wedges outside (even-odd).
        let m = polygon_cell_mask(&[(0.0, 0.0), (4.0, 4.0), (4.0, 0.0), (0.0, 4.0)], 4, 4);
        assert_eq!(m[1], 0, "top wedge (1,0)");
        assert_eq!(m[3 * 4 + 1], 0, "bottom wedge (1,3)");
        assert_eq!(m[2 * 4], 1, "left lobe (0,2)");
        assert_eq!(m[2 * 4 + 3], 1, "right lobe (3,2)");
    }

    /// Protects: a lasso commit paints only inside the ring (9 cells), and a subtract over the same ring restores the base exactly.
    #[test]
    fn lasso_commits_inside_only_and_a_subtract_ring_restores_the_base() {
        let base = vec![9i32; 36]; // 6x6, all faction 9
        let mut tools = CivTools::new(6, 6, base.clone(), 1);
        let ring = [(1.0, 1.0), (4.0, 1.0), (4.0, 4.0), (1.0, 4.0)];
        assert_eq!(tools.paint_polygon(&ring, 3, false), Some(9));
        let mut territory = base.clone();
        assert!(tools.commit(&mut territory));
        for y in 0..6 {
            for x in 0..6 {
                let want = if (1..4).contains(&x) && (1..4).contains(&y) { 3 } else { 9 };
                assert_eq!(territory[y * 6 + x], want, "cell ({x},{y})");
            }
        }
        assert_eq!(tools.paint_polygon(&ring, 3, true), Some(9));
        assert!(tools.commit(&mut territory));
        assert_eq!(territory, base, "a subtract lasso over the same ring falls through to the base");
    }

    /// Protects: the single covering stamp's radius reaches both ends of a long thin ring (the bbox-corner `+ 1.0` margin).
    #[test]
    fn lasso_one_stamp_reaches_the_ends_of_a_long_thin_ring() {
        // A 6x1 strip: the covering disc must reach both bbox corners.
        let base = vec![0i32; 18];
        let mut tools = CivTools::new(6, 3, base.clone(), 1);
        assert_eq!(tools.paint_polygon(&[(0.0, 0.2), (6.0, 0.2), (6.0, 0.8), (0.0, 0.8)], 2, false), Some(6));
        let mut territory = base.clone();
        tools.commit(&mut territory);
        assert_eq!(&territory[..6], &[2; 6]);
        assert!(territory[6..].iter().all(|&t| t == 0));
    }

    /// Protects: an empty-interior ring stages nothing (`Some(0)`), and discard drops a staged ring.
    #[test]
    fn lasso_enclosing_no_centre_pushes_nothing_and_discard_drops_a_staged_ring() {
        let base = vec![0i32; 16];
        let mut tools = CivTools::new(4, 4, base.clone(), 1);
        assert_eq!(tools.paint_polygon(&[(1.1, 1.1), (1.4, 1.1), (1.4, 1.4)], 2, false), Some(0));
        assert!(tools.territory_draft.is_empty());
        tools.paint_polygon(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0)], 2, false);
        tools.discard();
        let mut territory = base.clone();
        assert!(!tools.commit(&mut territory));
        assert_eq!(territory, base);
    }

    /// Protects: `OUTSTANDING_WORK.md` §2.11: faction ids outside `u8` (256, -1) are refused by `paint_at` and `paint_polygon` with nothing staged, 255 is accepted, and a subtract never reads the id.
    /// `OUTSTANDING_WORK.md` §2.11: a faction id the layer cannot hold is
    /// refused, the way `geojson_apply::apply_territory` refuses it -- not
    /// clamped to 255 (another faction) or 0 (an erase). The base is faction
    /// 9 everywhere, so any dab that did land would show as a non-9 cell.
    #[test]
    fn paint_refuses_a_faction_past_the_layer_and_stages_nothing() {
        let base = vec![9i32; 16];
        let mut tools = CivTools::new(4, 4, base.clone(), 1);
        assert!(!tools.paint_at(1.0, 1.0, 256, 1.0, false), "256 must be refused");
        assert!(!tools.paint_at(1.0, 1.0, -1, 1.0, false), "-1 must be refused, not read as an erase");
        assert_eq!(tools.paint_polygon(&[(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)], 256, false), None);
        assert!(tools.territory_draft.is_empty(), "a refused dab or ring stages nothing");
        let mut territory = base.clone();
        assert!(!tools.commit(&mut territory), "nothing to commit");
        assert_eq!(territory, vec![9i32; 16]);
        assert!(tools.territory_paint.is_unallocated());

        // The edge of the range is accepted, and a subtract never reads the id.
        assert!(tools.paint_at(1.0, 1.0, 255, 0.0, false));
        assert!(tools.commit(&mut territory));
        assert_eq!(territory[1 * 4 + 1], 255);
        assert!(tools.paint_at(1.0, 1.0, 256, 0.0, true), "a subtract writes no faction");
        assert!(tools.commit(&mut territory));
        assert_eq!(territory[1 * 4 + 1], 9);
    }

    /// Protects: `rebase` makes the recomputed grid the new base, keeps committed dabs on top, and a later subtract falls through to the NEW base.
    #[test]
    fn rebase_keeps_painted_cells_and_adopts_the_new_computed_answer() {
        let base = vec![9i32; 16];
        let mut tools = CivTools::new(4, 4, base.clone(), 1);
        tools.paint_at(1.0, 1.0, 3, 0.0, false);
        let mut territory = base.clone();
        tools.commit(&mut territory);

        // `recompute_civilisation`'s fresh `assign_territory` output: every
        // cell now belongs to faction 4 instead of 9.
        let mut recomputed = vec![4i32; 16];
        tools.rebase(&mut recomputed);
        assert_eq!(recomputed[1 * 4 + 1], 3, "the hand-painted cell survives a civ recompute");
        assert_eq!(recomputed[0], 4, "every other cell takes the newly computed answer");
        assert_eq!(tools.territory_base, vec![4i32; 16], "the base is the new computed answer, unpainted");

        // And the next subtract falls through to the NEW base, not the old.
        tools.paint_at(1.0, 1.0, 3, 0.0, true);
        tools.commit(&mut recomputed);
        assert_eq!(recomputed[1 * 4 + 1], 4);
    }
}
