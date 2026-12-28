//! VA-6 of `VOLCANO_APPEARANCE_RESEARCH.md`: new volcano kinds, placed only
//! where the existing volcano table says the geology makes them.
//!
//! # What this is
//!
//! Five kinds the edifice model could not make (research §4.5, gap G8), each
//! derived from the edifices the stampers already placed -- their kind,
//! setting, age and position -- and from the ground under them, **never from a
//! new random draw and never spread for variety** (the owner's binding rule,
//! 2026-10-25, filed under the VA-6 row of `OUTSTANDING_WORK.md`: "placement
//! must follow tectonics, magma supply and geological history"):
//!
//! - **caldera with a resurgent dome** ([`reprofile_calderas`]): the summit of
//!   an *old* arc stratocone collapses into a caldera with a dome rising from
//!   its floor; a young one keeps a summit crater. It replaces VA-5's
//!   hash-picked caldera share ([`crate::STRATO_CALDERA_SHARE`]), which chose
//!   one stratocone in five by position alone;
//! - **lava dome** ([`late_kinds`]): viscous dacite on the upper flank of an
//!   active or dormant arc stratocone;
//! - **maar** ([`late_kinds`]): a phreatomagmatic crater cut below the ground
//!   beside a scoria cone, only where groundwater is plausible (a wet climate
//!   or the coast close by);
//! - **supervolcano** ([`supervolcano_site`], [`stamp_supervolcano`],
//!   [`record_supervolcano`]): at most one per world, only where a hotspot
//!   sits under continental crust with its caldera and apron on land (the
//!   Yellowstone setting), drawn as an old quiet caldera with an ash apron;
//! - **flood basalt** ([`flood_basalt_row`]): a province at the old end of a
//!   continental hotspot track (a plume head's arrival), **render-only**.
//!
//! # What was measured, and what ships (2026-10-25)
//!
//! Each kind was measured first on six census worlds against owner Ruling
//! CX's bars (`volcano_cx_bars.rs`; numbers in `STATUS.md`). Ruling DG built
//! the dome. Owner **Ruling DJ** then answered the five questions: the
//! caldera age rule ships as a disclosed re-baseline (it moves settlements,
//! outlets and small lakes near old stratocones); the maar ships with its
//! site rule relaxed to the crater and its lake kept under the lake-area
//! floor; the supervolcano ships, exempted from the bars as a rare feature;
//! the flood basalt ships as a render-only trap plateau (the terraced
//! height-field prototype, which failed every bar, is gone). Each is on in
//! `cartalith_engine::params::defaults` and off in `WorldParams::defaults`.
//!
//! # Why the steps sit where they sit in `generate_terrain`
//!
//! The caldera and the supervolcano are old landforms that erosion should
//! act on, so they are applied to the field right after the sea level is
//! settled and before the geology column and erosion. Applied any earlier, a
//! World Structure world's sea level (solved from the height histogram)
//! would move with them, and every coast with it; applied there, the sea
//! level is unchanged by construction, as under
//! `TectonicParams::high_ceiling`. The supervolcano's table row is written
//! late, after the geology column has read the stamped rows. The dome and the
//! maar are young landforms below the grid's erosion scale (a dome is a few
//! hundred metres across), so they are stamped on the finished field like
//! `lava_flows::lava_benches`, where nothing re-cuts them; each keeps its
//! footprint (a maar its crater) off river cells, so no drawn river runs over
//! one. The flood basalt moves no cell: its row is placed last.
//!
//! # What it must never do
//!
//! - Draw a random number, or move a draw the stampers make: every choice is a
//!   rule on the table or a hash of a position.
//! - Change the sea level, or lower or raise a cell outside the feature it
//!   stamps.
//! - Place a kind its rule does not admit, for interest: a world with no old
//!   arc stratocone has no caldera, one with no continental hotspot no
//!   supervolcano.

use crate::{edifice_shape, Edifice, EdificeKind, PlacedEdifice, VolcanicSetting};
use crate::volcano_age;
use crate::volcano_attr::{activity, years, Activity};
use crate::volcano_piles::{change, is_old, Cone, Room};
use cartalith_jsmath::{js_atan2, js_cos, js_hypot, js_log, js_sin};

// ===========================================================================
// Caldera with a resurgent dome
// ===========================================================================

/// The youngest an arc stratocone can be and still have collapsed into a
/// caldera, in years (the edifice's recorded age). A labelled judgement:
/// research §6.2's age bands put the stratocone's stage 2-3 (gullied,
/// greening) at 10-500 ka, and a caldera-forming eruption ends a long-lived
/// system (composite systems last up to about 500 ka, Davidson & De Silva
/// 2000, research §2.2); younger cones keep a summit crater.
pub const CALDERA_MIN_YEARS: f64 = 10_000.0;

/// The resurgent dome's radius as a fraction of the caldera's flat floor
/// radius. A labelled judgement: Yellowstone's two resurgent domes (Mallard
/// Lake, Sour Creek; NPS, research §2.2) each cover a minority of the
/// caldera floor.
pub const RESURGENT_RADIUS_OF_FLOOR: f64 = 0.6;

/// The resurgent dome's height as a fraction of the collapse depth (the
/// stamp's `depth × h`). A labelled judgement: resurgence lifts the floor
/// back by a fraction of the collapse; the research cites no ratio.
pub const RESURGENT_HEIGHT_OF_DEPTH: f64 = 0.3;

/// Whether an edifice is an old arc stratocone, the only edifice VA-6 gives a
/// caldera: kind `Strato`, setting `Arc`, at least [`CALDERA_MIN_YEARS`] old.
/// Every stratocone the stampers build comes from the two large size classes
/// (`edifice_kind`: a size roll of 0.70 or more, radius 10-80 km), so "old
/// large stratovolcano" (the owner's co-occurrence note) is "old" here.
pub fn is_caldera_cone(e: &PlacedEdifice) -> bool {
    e.kind == Some(EdificeKind::Strato) && e.setting == VolcanicSetting::Arc && years(e) >= CALDERA_MIN_YEARS
}

/// What [`reprofile_calderas`] did, for a census.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CalderaReport {
    /// Stratocones given a caldera and a resurgent dome.
    pub calderas: usize,
    /// Stratocones that had VA-5's hash-picked caldera and now, being young,
    /// keep a summit crater instead.
    pub to_crater: usize,
    /// Stratocones whose summit did not change (already a crater and young).
    pub unchanged: usize,
}

/// The summit shape an edifice was stamped with: its recorded VA-5 crater
/// (`floor`, `rim`, [`crate::STRATO_CRATER_DEPTH`]) or its kind's table.
pub(crate) fn stamped_shape(e: &PlacedEdifice) -> Option<crate::EdificeShape> {
    let mut s = edifice_shape(e.kind?);
    if let Some((floor, rim)) = e.crater {
        s.floor = floor;
        s.rim = rim;
        s.depth = crate::STRATO_CRATER_DEPTH;
    }
    Some(s)
}

/// VA-5's summit crater for a stratocone of radius `r_cells` at `cell_km`,
/// as `place_sized_volcano` computes it (`STRATO_CRATER_KM` over the radius,
/// clamped to the caldera's rim). The stamp computed it from the radius in km
/// before the grid clamp; the clamp binds only for radii above a fifth of
/// the map's short side, which no stratocone draw reaches on an 800 km map.
fn crater_of(r_cells: f64, cell_km: f64) -> (f64, f64) {
    let rim = (crate::STRATO_CRATER_KM / (r_cells * cell_km).max(1e-6)).clamp(0.03, edifice_shape(EdificeKind::Strato).rim);
    (rim * 0.45, rim)
}

/// **VA-6 calderas (switch `VolcanismParams::kind_caldera`).** Re-profiles the
/// summit of every arc stratocone by the age rule ([`is_caldera_cone`]):
/// an old one gets the stratocone table's collapse caldera (rim 0.24 of the
/// radius: 4.8-38 km across for radii 10-80 km, against the cited 1.6-24 km
/// of USGS's "1 to 15 miles", research §2.2) with a resurgent dome on its
/// floor; a young one gets VA-5's summit crater. The difference between the
/// new profile and the one stamped is added to the field, so the result is
/// the stamp the edifice would have had, up to the soft ceiling's
/// saturation, which acts only near the world's top (a caldera lowers a
/// summit). Updates each row's `crater` to the shape now in the field.
///
/// `aged` (C-5, CO-3; the same switch the stamps read): both profiles are the
/// aged ones (`Edifice::aged`), so an old caldera has a filled floor and a worn
/// rim. It must be what the stamp was given, or the difference is not the
/// stamp's. A row without its years is re-profiled age-blind.
///
/// `wrap` (LC-32, `WorldParams::seam_fit`): the disc goes on across a planet's date line. Like `aged`, it must be what the
/// stamp was given.
///
/// `room`: what the stamps joined the volcanoes in ([`crate::volcano_piles`]). The difference is then that of all the volcanoes on the cell, so a caldera
/// takes from a pile what it would have taken had it been stamped with it. A sum of single differences would dig through it: each cone's whole summit, out of a pile that never held them all.
///
/// Must never: touch an edifice that is not a stratocone, or a cell outside
/// a re-profiled edifice's disc; raise a cell above `top` or below 0.
#[allow(clippy::too_many_arguments)] // the stamp's own scalars and grids, as `stamp_supervolcano`
pub fn reprofile_calderas(gw: usize, gh: usize, field: &mut [f32], edifices: &mut [PlacedEdifice], cell_km: f64, top: f32, aged: bool, wrap: bool, room: Option<Room>) -> CalderaReport {
    let mut rep = CalderaReport::default();
    // With `room`: the volcanoes that keep their summit, those that change it as stamped and as they are now, and the resurgent domes by cell.
    let (mut stay, mut before, mut after, mut domes) = (Vec::new(), Vec::new(), Vec::new(), std::collections::HashMap::new());
    for e in edifices.iter_mut() {
        if e.kind != Some(EdificeKind::Strato) {
            // A scoria cone lies on the others in full, whatever they do under it.
            if room.is_some() && e.kind == Some(EdificeKind::Shield) {
                stay.extend(Cone::of(e, aged, None));
            }
            continue;
        }
        let Some(old_s) = stamped_shape(e) else { continue };
        let caldera = is_caldera_cone(e);
        let mut new_s = edifice_shape(EdificeKind::Strato);
        let new_crater = if caldera {
            None
        } else {
            let (f, rim) = crater_of(e.r, cell_km);
            new_s.floor = f;
            new_s.rim = rim;
            new_s.depth = crate::STRATO_CRATER_DEPTH;
            Some((f, rim))
        };
        match (e.crater.is_none(), caldera) {
            (false, false) => {
                rep.unchanged += 1;
                if room.is_some() {
                    stay.extend(Cone::of(e, aged, None));
                }
                continue;
            }
            (true, false) => rep.to_crater += 1,
            _ => rep.calderas += 1,
        }
        // The shape with (`collapse`) a caldera or a summit crater, and the share of its depth still open.
        let shape = |s: crate::EdificeShape, collapse: bool| match e.years.filter(|_| aged) {
            Some(y) => {
                let w = volcano_age::weathering(EdificeKind::Strato, collapse, y);
                (Edifice::aged(s, EdificeKind::Strato, w, e.h, e.r, e.cx, e.cy), w.crater)
            }
            None => (Edifice::new(s, e.h, e.r, e.cx, e.cy, e.age), 1.0),
        };
        let (old, _) = shape(old_s, e.crater.is_none());
        let (new, open) = shape(new_s, caldera);
        // The resurgent dome: a smooth bump centred on the floor, `(1-u^2)^2`
        // so it meets the floor with zero slope at its edge.
        let dome_r = new_s.floor * RESURGENT_RADIUS_OF_FLOOR;
        // Buried with the floor it stands on as an aged caldera fills (`open`).
        let dome_h = if caldera { RESURGENT_HEIGHT_OF_DEPTH * new_s.depth * new.h * open } else { 0.0 };
        let dome = |t: f64| {
            let u = t / dome_r;
            dome_h * (1.0 - u * u).powi(2)
        };
        let r = e.r;
        if room.is_some() {
            let cone = |profile| Cone { kind: EdificeKind::Strato, cx: e.cx, cy: e.cy, r, profile, old: is_old(years(e)) };
            let new = cone(new);
            for (y, (x, _, t)) in (0..gh).flat_map(|y| new.row(y, gw, wrap).map(move |c| (y, c))).filter(|(_, c)| dome_h > 0.0 && c.2 < dome_r) {
                *domes.entry(y * gw + x).or_insert(0.0) += dome(t);
            }
            before.push(cone(old));
            after.push(new);
            e.crater = new_crater;
            continue;
        }
        let y0 = (((e.cy - r) as i64).max(0)) as usize;
        let y1 = (((e.cy + r) as i64).min(gh as i64 - 1)).max(0) as usize;
        for y in y0..=y1 {
            for at in (e.cx - r) as i64..=(e.cx + r) as i64 {
                let Some(x) = column(at, gw, wrap) else { continue };
                let (dx, dy) = (at as f64 - e.cx, y as f64 - e.cy);
                let d = js_hypot(dx, dy);
                if d > r {
                    continue;
                }
                let t = d / r;
                let th = js_atan2(dy, dx);
                let mut delta = new.add_at(t, th, at as f64, y as f64) - old.add_at(t, th, at as f64, y as f64);
                if dome_h > 0.0 && t < dome_r {
                    delta += dome(t);
                }
                let i = y * gw + x;
                field[i] = ((field[i] as f64 + delta) as f32).clamp(0.0, top);
            }
        }
        e.crater = new_crater;
    }
    if let Some(room) = room {
        change(gw, gh, wrap, room, &stay, &before, &after, |i, rise, _| {
            let rise = rise + domes.get(&i).copied().unwrap_or(0.0);
            field[i] = ((f64::from(field[i]) + rise) as f32).clamp(0.0, top);
        });
    }
    rep
}

/// **The caldera floors under the sea** (C-9, `WorldParams::collapse_below_sea`): each cell inside a caldera's rim that
/// [`reprofile_calderas`] or [`stamp_supervolcano`] lowered to the sea or under it, with its height before. In cell order, each once.
///
/// `before` is the field those two were handed. A flank outside the rim that sank a few metres with the same collapse is not in it:
/// that is coast, which the coast hold keeps (Ruling IH). Moves nothing; [`settle_calderas`] does.
#[allow(clippy::too_many_arguments)] // the two stamps' own scalars and grids
pub fn calderas_below_the_sea(gw: usize, gh: usize, field: &[f32], before: &[f32], edifices: &[PlacedEdifice], site: Option<&SuperSite>, sea: f64, wrap: bool) -> Vec<(usize, f32)> {
    // Every rim as an ellipse: centre, half-axes, angle.
    let rim = edifice_shape(EdificeKind::Strato).rim;
    let rims = edifices.iter().filter(|e| is_caldera_cone(e)).map(|e| (e.cx, e.cy, e.r * rim, e.r * rim, 0.0)).chain(site.map(|s| (s.cx, s.cy, s.a, s.b, s.angle)));
    let mut inside = vec![false; gw * gh];
    for (cx, cy, a, b, angle) in rims {
        let (ca, sa) = (js_cos(angle), js_sin(angle));
        for y in (cy - a).ceil().max(0.0) as usize..=(cy + a).floor().clamp(0.0, gh as f64 - 1.0) as usize {
            for at in (cx - a).ceil() as i64..=(cx + a).floor() as i64 {
                let (dx, dy) = (at as f64 - cx, y as f64 - cy);
                if ((dx * ca + dy * sa) / a).powi(2) + ((dy * ca - dx * sa) / b).powi(2) < 1.0
                    && let Some(x) = column(at, gw, wrap)
                {
                    inside[y * gw + x] = true;
                }
            }
        }
    }
    (0..gw * gh).filter(|&i| inside[i] && f64::from(field[i]) <= sea && field[i] < before[i]).map(|i| (i, before[i])).collect()
}

/// The deepest a caldera floor lies under the sea, metres ([`settle_calderas`]): **the owner's choice** (Ruling LC item 51, 2026-12-23:
/// "Yes, but shallower", of a first 600 m). Real ones, flooded by the sea: Krakatoa about 250 m (history.com, "Krakatoa"),
/// Santorini 290 m in its southern and 385 m in its northern basin (Nature Geoscience 2024, s41561-024-01392-7). Caldera lakes, from the
/// water's surface: Toba 505 m (lakepedia.com), Crater Lake 594 m (USGS).
pub const CALDERA_SEA_DEPTH_M: f64 = 300.0;

/// Down to this depth a caldera floor keeps the depth the collapse gave it, metres ([`settle_calderas`]). Judgement: a third of
/// [`CALDERA_SEA_DEPTH_M`], so that shallow lakes are not flattened by a deep one elsewhere and the deep ones still differ.
pub const CALDERA_KEPT_DEPTH_M: f64 = 100.0;

/// **Gives the floors of [`calderas_below_the_sea`] a real caldera's depth** (C-9). A world whose deepest floor lies at most
/// [`CALDERA_SEA_DEPTH_M`] under the sea keeps them all. In another the deepest is set at that depth, and the rest between it and
/// [`CALDERA_KEPT_DEPTH_M`] by the logarithm of their own: a deeper floor stays the deeper, the resurgent dome and the wall keep their
/// place, and none sinks.
///
/// **Why.** The collapse takes the drop of the cone as it was stamped, but by then the ground has been pressed under the world's ceiling
/// and levelled (S10, S12), and cones stand on each other, so each takes its drop from the same ground (not with the height limit: [`crate::volcano_piles`]): floors lay 5 km under the sea
/// in the median and nearly 8 km at most (archipelago 24601). While the coast hold lifted them, nobody saw it.
/// Why not a flat limit: nearly every floor would lie at it, and be flat.
///
/// Must never: move a cell that stands above the sea by now; raise one over the sea; raise a sea floor over what it was
/// before the collapse; lower any.
pub fn settle_calderas(field: &mut [f32], floors: &[(usize, f32)], sea: f64, m_per_unit: f64) {
    let (keep, limit) = (CALDERA_KEPT_DEPTH_M, CALDERA_SEA_DEPTH_M);
    let depth = |h: f32| (sea - f64::from(h)) * m_per_unit;
    let deepest = floors.iter().map(|f| depth(field[f.0])).fold(0.0, f64::max);
    let per_log = (limit - keep) / js_log(deepest / keep);
    for &(i, before) in floors {
        let d = depth(field[i]);
        if d > keep {
            // The `max`: just past `keep`, and all along in a world whose deepest floor is no deeper than `limit`, the curve runs deeper than the
            // floor itself, which then stays.
            let to = keep + per_log * js_log(d / keep);
            field[i] = ((sea - to / m_per_unit).min(f64::from(before)) as f32).max(field[i]);
        }
    }
}

// ===========================================================================
// Lava domes and maars (late: on the finished field)
// ===========================================================================

/// A lava dome's height range, metres: Novarupta 200 ft (about 60 m) to
/// Peléan spines of 300-350 m (research §2.2, cited); the draw is a hash of
/// the dome's position inside 100-300 m (a judgement inside the cited span).
/// The upper end is a cap on every world (owner Ruling LC item 35,
/// 2026-12-22), whatever width the grid forces on the dome.
pub const DOME_H_M: (f64, f64) = (100.0, 300.0);
/// A growing dome's height over its width: 0.125-0.35 (Mori & Oshima 2013, 9
/// domes; research §2.2). The hash picks inside 0.15-0.30, a judgement that
/// keeps clear of both cited ends. A dome the grid widens past what 300 m can
/// carry is flatter than this ([`DOME_H_M`]'s cap).
pub const DOME_ASPECT: (f64, f64) = (0.15, 0.30);
/// The fewest grid cells a dome or a maar crater spans across. A labelled
/// judgement, the grid's resolution floor (as `CINDER_MIN_RADIUS_CELLS` for
/// scoria cones): narrower, a feature is one or two cells and reads as noise.
pub const MIN_ACROSS_CELLS: f64 = 3.0;
/// Where on its stratocone a dome sits, as a fraction of the cone's radius:
/// the upper flank, outside the summit zone (`edifice_pits::SUMMIT_T`, 0.4) so
/// it never fills a crater lake. A judgement: domes grow in craters and on
/// flanks (research §2.2); the flank is the one the grid can show apart from
/// the crater.
pub const DOME_T: (f64, f64) = (0.42, 0.65);

/// A maar crater's diameter, km: several hundred metres to a few km, Lake
/// Purrumbete 2.8 km (Frontiers 2017 review, research §2.2). Drawn inside
/// 1.0-2.8 km by hash, never under [`MIN_ACROSS_CELLS`] cells.
pub const MAAR_DIAMETER_KM: (f64, f64) = (1.0, 2.8);
/// A maar's depth below the surrounding ground, metres: "tens to ~200 m"
/// (same source). Drawn inside 60-150 m by hash (a judgement inside it).
pub const MAAR_DEPTH_M: (f64, f64) = (60.0, 150.0);
/// The tuff ring's height above the ground, metres. A labelled judgement:
/// a maar's ring is low (Pike & Clow: a maar cuts below grade, a tuff ring
/// "rarely does"); the research cites no height.
pub const MAAR_RING_M: (f64, f64) = (15.0, 40.0);
/// The tuff ring's outer edge in crater radii (the record's radius). A
/// judgement: the ring is narrow against the crater.
pub const MAAR_OUTER: f64 = 1.6;
/// Rain above which groundwater is plausible anywhere, mm a year
/// (`volcano_look::RAIN_MM_FULL`'s 3 000 mm scale). A labelled judgement: the
/// Eifel and Auvergne maar fields lie at roughly 700-1 000 mm.
pub const MAAR_WET_MM: f64 = 800.0;
/// Within this distance of the sea, km, groundwater is plausible whatever the
/// rain (a coastal water table). A labelled judgement.
pub const MAAR_COAST_KM: f64 = 5.0;
/// The rainfall field's `0..=1` in mm a year (`volcano_look::RAIN_MM_FULL`,
/// the Köppen classifier's `max_rain_mm` default), restated: `cartalith-godot`
/// depends on this crate, not the other way round.
const RAIN_MM_FULL: f64 = 3000.0;

/// With `LateKinds::maar_water`: open water (a river cell or the sea) within
/// this distance of a maar site, km, makes the ground wet and ranks the site.
/// A labelled judgement on the cited setting: maars form where rising magma
/// meets groundwater (Lorenz 1975, 1986, via Ross et al. 2011's Pali Aike
/// review), and the Eifel and Massif Central maars formed where fissures
/// opened "at the bottom of older valleys", letting stream water reach the
/// magma (Lorenz 1973, Bull. Volcanol. 37, abstract as indexed by Springer;
/// full text not read). 3 km is a valley floor's reach from its stream on
/// an 800 km map (8 cells at 0.39 km a cell).
pub const MAAR_WATER_KM: f64 = 3.0;
/// With `LateKinds::maar_water`: the ring-plain radii a maar site is tried
/// at, in cone radii. The first two span the earlier rule's 1.3-2.0 (Davidson
/// & De Silva 2000: maars "often on the lower flanks or ring plain", research
/// §2.2); 2.6 reaches the plain beyond a cone's foot. A labelled judgement.
pub const MAAR_SITE_T: [f64; 3] = [1.3, 2.0, 2.6];
/// With `LateKinds::maar_water`: bearings tried at each radius (every
/// 22.5 degrees, from the cone's hashed bearing). A labelled judgement: twice
/// the earlier rule's 8, so a river valley a few cells wide is found.
pub const MAAR_SITE_BEARINGS: usize = 16;

/// Which of the late kinds [`late_kinds`] places.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct LateKinds {
    pub dome: bool,
    pub maar: bool,
    /// `VolcanismParams::maar_water_sites`: a maar's site chosen by water
    /// (see [`late_kinds`]); `false` is the eight-bearing rule bit for bit.
    pub maar_water: bool,
    /// `VolcanismParams::age_weathering` (C-5, CO-5): each dome and maar is
    /// weathered by its parent's years (`volcano_age::weathering`). Which are
    /// placed, and where, does not change. `false` is the fresh form.
    pub aged: bool,
    /// The map is a planet whose left and right edges meet, and a site, its
    /// distances and its stamp may cross that seam (NQ-6, owner Ruling LC item
    /// 19). `false` is a map with edges, which refuses a site there.
    pub wrap: bool,
}

/// `x` as a column of a map `gw` wide: wrapped round a planet, `None` off a map
/// with edges.
pub(crate) fn column(x: i64, gw: usize, wrap: bool) -> Option<usize> {
    if wrap { Some(x.rem_euclid(gw as i64) as usize) } else { (x >= 0 && x < gw as i64).then_some(x as usize) }
}

/// The distance in cells between two points on a map `gw` wide, the short way
/// round on a planet.
fn apart(ax: f64, ay: f64, bx: f64, by: f64, gw: usize, wrap: bool) -> f64 {
    let dx = (ax - bx).abs();
    js_hypot(if wrap { dx.min(gw as f64 - dx) } else { dx }, ay - by)
}

/// The distance in cells from `(sx, sy)` to the nearest open water -- a
/// river cell of `chan` or a sea cell -- within `reach` cells, or `None`
/// when there is none in reach (never a stand-in distance). A disc scan;
/// `reach` is a few cells, so it is cheap per site.
#[allow(clippy::too_many_arguments)]
fn nearest_water(field: &[f32], gw: usize, gh: usize, sea: f64, chan: Option<&[u8]>, sx: f64, sy: f64, reach: f64, wrap: bool) -> Option<f64> {
    let r = reach.ceil() as i64;
    let (cx, cy) = (sx as i64, sy as i64);
    let mut best: Option<f64> = None;
    for dy in -r..=r {
        for dx in -r..=r {
            let y = cy + dy;
            let Some(x) = column(cx + dx, gw, wrap) else { continue };
            if y < 0 || y >= gh as i64 {
                continue;
            }
            let d = ((dx * dx + dy * dy) as f64).sqrt();
            if d > reach || best.is_some_and(|b| b <= d) {
                continue;
            }
            let i = y as usize * gw + x;
            if (field[i] as f64) < sea || chan.is_some_and(|c| c.get(i).is_some_and(|&v| v != 0)) {
                best = Some(d);
            }
        }
    }
    best
}

/// What [`late_kinds`] placed, for a census.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct LateReport {
    pub domes: usize,
    pub maars: usize,
    /// Candidate cones refused, by reason: (no site off rivers and the sea,
    /// no groundwater).
    pub refused_site: usize,
    pub refused_dry: usize,
    /// Maar sites refused because the ground falls across the crater by more
    /// than half its cut (a notch in a slope, not a crater below grade).
    pub refused_steep: usize,
    /// Cells a dome raised and the pocket cells upslope of a dome that the
    /// local fill raised so no new closed hollow is left behind.
    pub pocket_cells: usize,
    /// Maars only, a diagnostic: every refused **site** (one cone may refuse
    /// several), by reason, indexed by [`MaarRefusal`]. Counts candidate
    /// sites, not cones, so it says which rule does the refusing. Moves no
    /// cell and changes no placement.
    pub maar_site_refusals: [usize; MaarRefusal::COUNT],
}

/// Why a maar site was refused: the index into
/// [`LateReport::maar_site_refusals`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MaarRefusal {
    /// The site's crater (plus one cell) leaves the grid.
    Edge = 0,
    /// The site's centre is sea.
    SeaAtCentre,
    /// A river (channel raster) cell lies inside the crater.
    RiverInCrater,
    /// A sea cell lies inside the crater.
    SeaInCrater,
    /// The crater overlaps another edifice's summit zone.
    Summit,
    /// No groundwater: rain under [`MAAR_WET_MM`] and no sea within [`MAAR_COAST_KM`].
    Dry,
    /// The ground falls across the crater by more than half its cut.
    Steep,
}

impl MaarRefusal {
    /// How many reasons there are (the histogram's length).
    pub const COUNT: usize = 7;
    /// A short key for census output, in index order.
    pub const KEYS: [&'static str; Self::COUNT] = ["edge", "sea_centre", "river", "sea_crater", "summit", "dry", "steep"];
}

/// A 32-bit hash of `(cx, cy)` and a salt in `0..1`, the stamp's own
/// `cartalith_noise::hash` on the centre at 1/16-cell resolution (as VA-5's
/// caldera pick reads it). Never an RNG draw.
fn h01(cx: f64, cy: f64, salt: i32) -> f64 {
    cartalith_noise::hash((cx * 16.0) as i32, (cy * 16.0) as i32, salt)
}

/// The value at fraction `u` along the range `r` (`u` = 0 is `r.0`, 1 is `r.1`); no clamping.
fn lerp(r: (f64, f64), u: f64) -> f64 {
    r.0 + (r.1 - r.0) * u
}

/// **VA-6 lava domes and maars (switches `VolcanismParams::kind_dome`,
/// `kind_maar`).** Stamps them on the finished field and appends one row per
/// feature to `edifices` (after every stamped edifice, so no existing row's
/// index moves), each carrying its parent's setting, age and years.
///
/// - A **dome** on every active or dormant arc stratocone (under 500 ka):
///   where young, viscous magma is (the owner's note: "a lava dome is often
///   on or near a stratovolcano"); a low flat-topped dome on the upper flank,
///   its bearing a hash of the cone's centre. Extinct cones get none: a dome
///   older than the system is eroded into its flank.
/// - A **maar** beside every scoria cone whose ground holds water: rain of
///   at least [`MAAR_WET_MM`], or the sea within [`MAAR_COAST_KM`] (the
///   owner's rule "maar only where water table is plausible"). It sits on the
///   ring plain, 1.3-2 cone radii out, at a hashed bearing.
///
/// A site on the sea, on a river cell (`chan`, the channel raster) or on a
/// bigger edifice's summit zone is refused, and each next bearing tried (8 in
/// all) before the cone is skipped.
///
/// **`which.maar_water`** (switch `VolcanismParams::maar_water_sites`, the
/// "Volcano leftovers" row, 2026-12-13): measured on the six census worlds,
/// the eight-bearing rule placed one maar in six worlds because most of its
/// few sites fell on a river, the sea or a steep slope, so maar density came
/// from accidental refusals. Now a maar's ground counts as wet also where
/// open water (a river cell or the sea) lies within [`MAAR_WATER_KM`] of the
/// site -- the phreatomagmatic setting, magma meeting the groundwater of a
/// valley floor or shore -- and every site of [`MAAR_SITE_BEARINGS`] bearings
/// at each of the [`MAAR_SITE_T`] radii is tried; of the admissible ones
/// (the same refusals: on the grid, the crater on land, off rivers and other
/// summits, not steep) the one nearest open water is kept, then the lowest.
/// The crater still never sits on a river (owner Ruling DJ item 2).
///
/// A dome on a slope can wall off a pocket
/// upslope: those pocket cells, and only cells that were not already in a
/// closed hollow, are raised to the pocket's spill level, so a dome leaves
/// no new pond behind it.
///
/// **`which.aged`** (C-5, CO-5): the form is weathered by the parent's years. A
/// dome lowers a little and its steep margin becomes a talus slope; a maar's
/// floor rises as it silts up (its walls stay, so it fills from the bottom)
/// and its ring wears down with it. The site rules read the fresh form, so
/// the count and the sites do not change with age. A parent without recorded
/// years gives the fresh form.
///
/// **`which.wrap`** (NQ-6): on a planet a site, the ground it is tested
/// against and its stamp cross the date line; its row's centre is on the map.
#[allow(clippy::too_many_arguments)]
pub fn late_kinds(
    which: LateKinds,
    edifices: &mut Vec<PlacedEdifice>,
    field: &mut [f32],
    gw: usize,
    gh: usize,
    sea: f64,
    rain: &[f32],
    chan: Option<&[u8]>,
    cell_km: f64,
    m_per_unit: f64,
    top: f32,
) -> LateReport {
    let mut rep = LateReport::default();
    let n0 = edifices.len();
    let m2n = |m: f64| m / m_per_unit.max(1e-6);
    let wrap = which.wrap;
    let in_grid = |x: f64, y: f64, pad: f64| (wrap || (x >= pad && x < gw as f64 - 1.0 - pad)) && y >= pad && y < gh as f64 - 1.0 - pad;
    let land_at = |f: &[f32], x: f64, y: f64| f[(y as usize) * gw + x as usize] as f64 >= sea;
    let river_at = |x: usize, y: usize| chan.is_some_and(|c| c.get(y * gw + x).is_some_and(|&v| v != 0));
    for k in 0..n0 {
        let p = edifices[k];
        let Some(kind) = p.kind else { continue };
        let want_dome = which.dome && kind == EdificeKind::Strato && p.setting == VolcanicSetting::Arc && activity(&p) != Activity::Extinct;
        let want_maar = which.maar && kind == EdificeKind::Cinder;
        if !(want_dome || want_maar) {
            continue;
        }
        // Size, from the hash of the parent's centre.
        let (r_cells, h_n, depth_n, ring_n, t_rng, salt) = if want_dome {
            let hm = lerp(DOME_H_M, h01(p.cx, p.cy, 0x0D01));
            let aspect = lerp(DOME_ASPECT, h01(p.cx, p.cy, 0x0D02));
            let w_km = (hm / 1000.0 / aspect).max(MIN_ACROSS_CELLS * cell_km);
            // The width floor keeps the aspect, so a floored dome is taller, but never over the cited height: on a grid of
            // 20 km a cell the aspect alone made domes of 9 to 11 km (owner Ruling LC item 35: 300 m on every world).
            let hm = (aspect * w_km * 1000.0).min(DOME_H_M.1);
            (w_km / cell_km / 2.0, m2n(hm), 0.0, 0.0, DOME_T, 0x0D10)
        } else {
            let d_km = lerp(MAAR_DIAMETER_KM, h01(p.cx, p.cy, 0x3A01)).max(MIN_ACROSS_CELLS * cell_km);
            let depth = m2n(lerp(MAAR_DEPTH_M, h01(p.cx, p.cy, 0x3A02)));
            let ring = m2n(lerp(MAAR_RING_M, h01(p.cx, p.cy, 0x3A03)));
            // The record's radius is the ring's outer edge.
            (d_km / cell_km / 2.0 * MAAR_OUTER, 0.0, depth, ring, (1.3, 2.0), 0x3A10)
        };
        // The disc a site must keep clear of rivers, the sea, the map edge and
        // other summits. A dome: its whole footprint. A maar: its crater only
        // (owner Ruling DJ item 2, 2026-10-25, "relax the site rule"); its
        // low tuff ring may then reach a river or the shore, and the stamp
        // below never raises a river or sea cell, so it dams neither.
        let clear_r = if want_dome { r_cells } else { r_cells / MAAR_OUTER };
        // The site: 8 bearings from the hash's own, the first that admits.
        // With `maar_water` a maar instead tries every site of
        // `MAAR_SITE_BEARINGS` bearings at each of `MAAR_SITE_T` radii and
        // keeps the admissible one nearest open water (see the doc).
        let b0 = h01(p.cx, p.cy, salt) * std::f64::consts::TAU;
        let tt = lerp(t_rng, h01(p.cx, p.cy, salt + 1));
        let by_water = want_maar && which.maar_water;
        let sites: Vec<(f64, f64)> = if by_water {
            MAAR_SITE_T
                .iter()
                .flat_map(|&t| (0..MAAR_SITE_BEARINGS).map(move |j| (t, b0 + j as f64 * std::f64::consts::TAU / MAAR_SITE_BEARINGS as f64)))
                .map(|(t, b)| (p.cx + js_cos(b) * t * p.r, p.cy + js_sin(b) * t * p.r))
                .collect()
        } else {
            (0..8).map(|j| b0 + j as f64 * std::f64::consts::TAU / 8.0).map(|b| (p.cx + js_cos(b) * tt * p.r, p.cy + js_sin(b) * tt * p.r)).collect()
        };
        // Why the last bearing tried was refused (0 site, 1 dry, 2 steep).
        let mut why = 0u8;
        let mut site = None;
        // `by_water`: the best admissible site so far, (water distance in
        // cells, ground height, site).
        let mut best: Option<(f64, f64, (f64, f64))> = None;
        for &(sx, sy) in &sites {
            // On the map: `rem_euclid` rounds a tiny negative up to `gw` itself, which is column 0.
            let sx = if wrap { Some(sx.rem_euclid(gw as f64)).filter(|&x| x < gw as f64).unwrap_or(0.0) } else { sx };
            // The maar diagnostic: one refused site, by reason.
            let tally = |rep: &mut LateReport, r: MaarRefusal| {
                if want_maar {
                    rep.maar_site_refusals[r as usize] += 1;
                }
            };
            if !in_grid(sx, sy, clear_r + 1.0) || !land_at(field, sx, sy) {
                tally(&mut rep, if in_grid(sx, sy, clear_r + 1.0) { MaarRefusal::SeaAtCentre } else { MaarRefusal::Edge });
                why = 0;
                continue;
            }
            let rr = clear_r.ceil() as i64;
            let mut bad = None;
            'cells: for dy in -rr..=rr {
                for dx in -rr..=rr {
                    if ((dx * dx + dy * dy) as f64).sqrt() > clear_r {
                        continue;
                    }
                    // `in_grid` cleared the disc of every edge that does not wrap.
                    let Some(x) = column(sx as i64 + dx, gw, wrap) else { continue };
                    let y = (sy as i64 + dy) as usize;
                    if river_at(x, y) {
                        bad = Some(MaarRefusal::RiverInCrater);
                        break 'cells;
                    }
                    if (field[y * gw + x] as f64) < sea {
                        bad = Some(MaarRefusal::SeaInCrater);
                        break 'cells;
                    }
                }
            }
            // Never on another edifice's summit zone (a crater or caldera).
            if bad.is_none()
                && edifices[..n0].iter().enumerate().any(|(q, o)| {
                    q != k && crate::volcano_attr::summit_zone_t(o).is_some_and(|zt| apart(sx, sy, o.cx, o.cy, gw, wrap) < o.r * zt + clear_r)
                })
            {
                bad = Some(MaarRefusal::Summit);
            }
            if let Some(r) = bad {
                tally(&mut rep, r);
                why = 0;
                continue;
            }
            if want_maar {
                // Groundwater: a wet climate at the site, or the sea within
                // `MAAR_COAST_KM`.
                let wet = rain.get((sy as usize) * gw + sx as usize).is_some_and(|&r| r as f64 * RAIN_MM_FULL >= MAAR_WET_MM);
                let reach = (MAAR_COAST_KM / cell_km).ceil() as i64;
                let coast = !wet && {
                    let mut c = false;
                    'scan: for dy in -reach..=reach {
                        for dx in -reach..=reach {
                            let y = sy as i64 + dy;
                            let Some(x) = column(sx as i64 + dx, gw, wrap) else { continue };
                            if y < 0 || y >= gh as i64 || ((dx * dx + dy * dy) as f64).sqrt() * cell_km > MAAR_COAST_KM {
                                continue;
                            }
                            if (field[y as usize * gw + x] as f64) < sea {
                                c = true;
                                break 'scan;
                            }
                        }
                    }
                    c
                };
                // `maar_water`: the nearest open water (a river cell or the
                // sea) within `MAAR_WATER_KM` of the site, in cells -- the
                // phreatomagmatic setting (see the doc); it also makes the
                // site wet.
                let water = if by_water { nearest_water(field, gw, gh, sea, chan, sx, sy, MAAR_WATER_KM / cell_km, wrap) } else { None };
                if !(wet || coast || water.is_some()) {
                    tally(&mut rep, MaarRefusal::Dry);
                    why = 1;
                    continue;
                }
                // A maar is a crater cut below the ground: where the ground
                // falls across the crater by more than half the cut, the
                // downhill wall stands below the floor and the crater is a
                // notch in a slope, not a maar.
                let rc = r_cells / MAAR_OUTER;
                let (mut hi, mut lo) = (f64::MIN, f64::MAX);
                let rr = rc.ceil() as i64;
                for dy in -rr..=rr {
                    for dx in -rr..=rr {
                        if ((dx * dx + dy * dy) as f64).sqrt() > rc {
                            continue;
                        }
                        let Some(x) = column(sx as i64 + dx, gw, wrap) else { continue };
                        let v = field[(sy as i64 + dy) as usize * gw + x] as f64;
                        hi = hi.max(v);
                        lo = lo.min(v);
                    }
                }
                if hi - lo > 0.5 * depth_n {
                    tally(&mut rep, MaarRefusal::Steep);
                    why = 2;
                    continue;
                }
                if by_water {
                    // Nearest water first; with none in reach (a wet climate
                    // alone), the lowest ground (the valley floor, where the
                    // water table is shallowest); the first site tried wins a
                    // tie. `f64::INFINITY` is "no water in reach", never a
                    // distance.
                    let key = (water.unwrap_or(f64::INFINITY), lo);
                    if best.is_none_or(|b| key.0 < b.0 || (key.0 == b.0 && key.1 < b.1)) {
                        best = Some((key.0, key.1, (sx, sy)));
                    }
                    continue;
                }
            }
            site = Some((sx, sy));
            break;
        }
        if by_water {
            site = best.map(|b| b.2);
        }
        let Some((sx, sy)) = site else {
            match why {
                0 => rep.refused_site += 1,
                1 => rep.refused_dry += 1,
                _ => rep.refused_steep += 1,
            }
            continue;
        };
        // Stamp.
        let before: Vec<(usize, f32)>;
        let win = (r_cells + 4.0).ceil() as i64;
        {
            let mut b = Vec::new();
            for dy in -win..=win {
                for dx in -win..=win {
                    let y = sy as i64 + dy;
                    if let Some(x) = column(sx as i64 + dx, gw, wrap)
                        && y >= 0
                        && y < gh as i64
                    {
                        b.push((y as usize * gw + x, field[y as usize * gw + x]));
                    }
                }
            }
            before = b;
        }
        // C-5, CO-5: the form left after the parent's years.
        let made = if want_dome { EdificeKind::Dome } else { EdificeKind::Maar };
        let w = p.years.filter(|_| which.aged).map_or(volcano_age::Weathering::FRESH, |y| volcano_age::weathering(made, false, y));
        let (h_n, ring_n) = (h_n * w.height, ring_n * w.crater);
        let rr = r_cells.ceil() as i64 + 1;
        for dy in -rr..=rr {
            for dx in -rr..=rr {
                let (x, y) = (sx.round() as i64 + dx, sy.round() as i64 + dy);
                let Some(xi) = column(x, gw, wrap) else { continue };
                if y < 0 || y >= gh as i64 {
                    continue;
                }
                let t = js_hypot(x as f64 - sx, y as f64 - sy) / r_cells;
                if t > 1.0 {
                    continue;
                }
                let add = if want_dome {
                    // A low dome (Blake's "torta", OSU Volcano World): flat
                    // top, steep margins.
                    let fresh = (1.0 - t.powi(4)).max(0.0).sqrt();
                    // The talus slope an old dome's margin crumbles to: never above the fresh dome.
                    let talus = (1.0 - t * t).max(0.0).powi(2);
                    h_n * if w.crater < 1.0 { talus + (fresh - talus) * w.crater } else { fresh }
                } else {
                    // In crater radii: a parabolic bowl below grade, a low
                    // ring crest just outside the crater rim.
                    let s = t * MAAR_OUTER;
                    // Silted up to `w.crater` of its depth: a flat floor between the fresh walls.
                    let bowl = if s < 1.0 { -(depth_n * (1.0 - s * s)).min(depth_n * w.crater) } else { 0.0 };
                    let u = (s - 1.1) / 0.5;
                    let ring = if u.abs() < 1.0 { ring_n * (1.0 - u * u).powi(2) } else { 0.0 };
                    bowl + ring
                };
                let i = y as usize * gw + xi;
                // Ruling DJ item 2: a maar's ring, which may now reach past its
                // cleared crater, never raises a river cell (it would dam the
                // river the drawn channel follows) or a sea cell (it would
                // make new land). Maars only: a dome keeps its stamp exactly
                // as before the ruling (its whole disc was cleared).
                if !want_dome && add > 0.0 && (river_at(xi, y as usize) || (field[i] as f64) < sea) {
                    continue;
                }
                // Bounded by the world's ceiling (`world_top`: 1, or Ruling
                // DB's higher top), like every stamp before it.
                field[i] = ((field[i] as f64 + add) as f32).clamp(0.0, top);
            }
        }
        if want_dome {
            rep.pocket_cells += fill_new_pockets(field, gw, sea, &before, sx, sy, r_cells, wrap);
            rep.domes += 1;
        } else {
            rep.maars += 1;
        }
        edifices.push(PlacedEdifice {
            setting: p.setting,
            cx: sx,
            cy: sy,
            r: r_cells,
            h: if want_dome { h_n } else { ring_n },
            kind: Some(made),
            age: p.age,
            years: p.years,
            crater: if want_dome { None } else { Some((0.3 / MAAR_OUTER, 1.0 / MAAR_OUTER)) },
            rift_bearing: None,
        });
    }
    rep
}

/// Raises the cells of a window that a dome turned into a new closed hollow
/// to the hollow's spill level. `before` holds the window's cells and their
/// heights before the dome; a window-local priority flood from its border
/// gives each cell's spill level before and after. A cell is raised only
/// where the dome made it a pit (pooled after, not before), and never one
/// inside the dome's own disc. `wrap`: the window may cross a planet's seam.
/// Returns the cells raised.
///
/// Its own small flood, not one of the map's (REFACTOR_PLAN.md D-9): it compares two spill levels, before and after the
/// dome, inside one window, and must not touch a hollow that was there already. The whole-map floods fill every hollow.
#[allow(clippy::too_many_arguments)]
fn fill_new_pockets(field: &mut [f32], gw: usize, sea: f64, before: &[(usize, f32)], sx: f64, sy: f64, r_cells: f64, wrap: bool) -> usize {
    use std::cmp::Reverse;
    use std::collections::{BinaryHeap, HashMap};
    let pos: HashMap<usize, usize> = before.iter().enumerate().map(|(k, &(i, _))| (i, k)).collect();
    // The window position of `i`'s neighbour one step along `(dx, dy)`, `None` outside the window or the map.
    let next = |i: usize, dx: i64, dy: i64| -> Option<usize> {
        let x = column((i % gw) as i64 + dx, gw, wrap)?;
        let y = usize::try_from((i / gw) as i64 + dy).ok()?;
        pos.get(&(y * gw + x)).copied()
    };
    const STEPS: [(i64, i64); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];
    let flood = |h: &dyn Fn(usize) -> f32| -> Vec<f32> {
        let n = before.len();
        let mut lvl: Vec<f32> = (0..n).map(|k| h(before[k].0)).collect();
        let mut closed = vec![false; n];
        let mut heap = BinaryHeap::new();
        for (k, &(i, _)) in before.iter().enumerate() {
            let border = STEPS.iter().any(|&(dx, dy)| next(i, dx, dy).is_none());
            if border || (lvl[k] as f64) < sea {
                closed[k] = true;
                heap.push(Reverse((lvl[k].max(0.0).to_bits(), k)));
            }
        }
        while let Some(Reverse((hb, k))) = heap.pop() {
            let hc = f32::from_bits(hb);
            let i = before[k].0;
            for (dx, dy) in STEPS {
                let Some(j) = next(i, dx, dy) else { continue };
                if closed[j] {
                    continue;
                }
                closed[j] = true;
                if lvl[j] < hc {
                    lvl[j] = hc;
                }
                heap.push(Reverse((lvl[j].max(0.0).to_bits(), j)));
            }
        }
        lvl
    };
    let lv_before = flood(&|i| before[pos[&i]].1);
    let snapshot: Vec<f32> = before.iter().map(|&(i, _)| field[i]).collect();
    let lv_after = flood(&|i| snapshot[pos[&i]]);
    let mut raised = 0;
    for (k, &(i, h0)) in before.iter().enumerate() {
        let (x, y) = ((i % gw) as f64, (i / gw) as f64);
        if apart(x, y, sx, sy, gw, wrap) <= r_cells {
            continue;
        }
        let was_pit = lv_before[k] > h0;
        if !was_pit && lv_after[k] > snapshot[k] {
            // Just above the spill level, so the classifier's flat-fill
            // step finds no depth to pool.
            field[i] = lv_after[k];
            raised += 1;
        }
    }
    raised
}

// ===========================================================================
// Supervolcano and flood basalt (owner Ruling DJ items 3 and 4, 2026-10-25)
// ===========================================================================

/// A supervolcano caldera's semi-major axis range, km: Yellowstone 45 x 85
/// km (USGS/NPS, research §2.2) is 42 km; Long Valley's 17 x 32 km is 16 km.
/// Drawn inside 20-42 km by a hash (a judgement inside the cited span).
pub const SUPER_SEMI_MAJOR_KM: (f64, f64) = (20.0, 42.0);
/// The caldera's minor over major axis: Yellowstone 45/85 = 0.53 (cited).
pub const SUPER_ASPECT: f64 = 0.53;
/// The caldera floor's depth below the ground around it, metres. A labelled
/// judgement: the research cites no figure; collapse calderas keep a few
/// hundred metres of wall after post-collapse filling.
pub const SUPER_DEPTH_M: f64 = 300.0;
/// The ash apron (the ignimbrite sheet): its thickness at the caldera rim,
/// metres, thinning to nothing at [`SUPER_APRON_OUT`] caldera radii. A
/// labelled judgement.
pub const SUPER_APRON_M: f64 = 150.0;
/// See [`SUPER_APRON_M`].
pub const SUPER_APRON_OUT: f64 = 2.2;
/// The years since a supervolcano's last caldera-forming eruption, which its
/// row records: Yellowstone's last, the Lava Creek Tuff, "about 631-640 ka"
/// (research §2.2, cited USGS/NPS), taken at its younger end. Older than
/// `volcano_attr::DORMANT_LIMIT_YEARS` (500 ka), so the row reads
/// **extinct**: no glow, no stain, its caldera lake kept and plain, its ground
/// greening by its climate -- the owner's "an old quiet caldera with an ash
/// apron, not an active vent" (Ruling DJ item 3). A parent older than this
/// keeps its own years.
pub const SUPER_LAST_ERUPTION_YEARS: f64 = 631_000.0;

/// Where a supervolcano goes and its shape: centre, the semi-axes in cells,
/// the long axis's angle, whether the hotspot rule chose it (`true`) or the
/// measurement forced it (`false`), and the table row of the hotspot edifice
/// it sits on (`None` when forced).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SuperSite {
    pub cx: f64,
    pub cy: f64,
    pub a: f64,
    pub b: f64,
    pub angle: f64,
    pub by_rule: bool,
    pub parent: Option<usize>,
}

impl SuperSite {
    /// Whether the collapse may have taken the ground at the cell `(x, y)`: [`stamp_supervolcano`] replaces what stands inside its ring fault, and
    /// only adds ash outside it. Read at the widest the scallops can push the fault out, so a few cells it left alone answer yes. `planet`: the
    /// cells round a planet whose stamps cross the date line (LC-32), else `None`.
    pub(crate) fn may_take(&self, x: f64, y: f64, planet: Option<usize>) -> bool {
        let x = planet.map_or(x, |gw| crate::volcano_attr::beside(x, self.cx, gw));
        let (dx, dy) = (x - self.cx, y - self.cy);
        let (ca, sa) = (js_cos(self.angle), js_sin(self.angle));
        js_hypot((dx * ca + dy * sa) / self.a, (-dx * sa + dy * ca) / self.b) <= 1.0 + SCALLOP_DEPTH.1 + RIM_ROUGH
    }
}

/// The ring of points at `k` times an ellipse's size, all on land.
fn ellipse_on_land(field: &[f32], gw: usize, gh: usize, sea: f64, s: &SuperSite, k: f64) -> bool {
    (0..48).all(|j| {
        let th = j as f64 * std::f64::consts::TAU / 48.0;
        let (u, v) = (js_cos(th) * s.a * k, js_sin(th) * s.b * k);
        let (x, y) = (s.cx + u * js_cos(s.angle) - v * js_sin(s.angle), s.cy + u * js_sin(s.angle) + v * js_cos(s.angle));
        x >= 0.0 && y >= 0.0 && x < gw as f64 && y < gh as f64 && field[(y as usize) * gw + x as usize] as f64 >= sea
    })
}

/// **The supervolcano rule (switch `VolcanismParams::kind_supervolcano`).**
/// The youngest hotspot edifice whose centre lies on continental crust
/// (`crust > 0`, the plate's `base`) with its whole caldera and apron on
/// land: a plume under a continent, the Yellowstone setting (the owner's
/// note: "placed by tectonics (a hotspot or a continental silicic
/// setting)"). The long axis follows the plate's drift at the centre (the
/// Snake River Plain track runs along the plate's motion over the plume).
/// `None` -- the usual case -- when no hotspot sits so, so a world has zero
/// or one, never more. `force` (measurement only) falls back to the land
/// cell on continental crust farthest from the sea.
#[allow(clippy::too_many_arguments)]
pub fn supervolcano_site(
    edifices: &[PlacedEdifice],
    field: &[f32],
    crust: &[f32],
    gw: usize,
    gh: usize,
    sea: f64,
    cell_km: f64,
    drift: &dyn Fn(f64, f64) -> f64,
    force: bool,
) -> Option<SuperSite> {
    let mut best: Option<(f64, SuperSite)> = None;
    for (k, e) in edifices.iter().enumerate().filter(|(_, e)| e.setting == VolcanicSetting::Hotspot) {
        let (x, y) = (e.cx as usize, e.cy as usize);
        if x >= gw || y >= gh || crust[y * gw + x] <= 0.0 || (field[y * gw + x] as f64) < sea {
            continue;
        }
        let a = lerp(SUPER_SEMI_MAJOR_KM, h01(e.cx, e.cy, 0x5B01)) / cell_km;
        let s = SuperSite { cx: e.cx, cy: e.cy, a, b: a * SUPER_ASPECT, angle: drift(e.cx, e.cy), by_rule: true, parent: Some(k) };
        if !ellipse_on_land(field, gw, gh, sea, &s, SUPER_APRON_OUT) {
            continue;
        }
        let yv = years(e);
        if best.as_ref().is_none_or(|(by, _)| yv < *by) {
            best = Some((yv, s));
        }
    }
    if best.is_none() && force {
        // The interior: the land cell on continental crust farthest from the
        // sea, by a coarse scan (every 4th cell, the distance to the nearest
        // sea cell on the same coarse lattice).
        let sea_pts: Vec<(f64, f64)> = (0..gh).step_by(4).flat_map(|y| (0..gw).step_by(4).map(move |x| (x, y))).filter(|&(x, y)| (field[y * gw + x] as f64) < sea).map(|(x, y)| (x as f64, y as f64)).collect();
        let mut far: Option<(f64, f64, f64)> = None;
        for y in (0..gh).step_by(4) {
            for x in (0..gw).step_by(4) {
                if crust[y * gw + x] <= 0.0 || (field[y * gw + x] as f64) < sea {
                    continue;
                }
                let d = sea_pts.iter().map(|&(a, b)| js_hypot(a - x as f64, b - y as f64)).fold(f64::INFINITY, f64::min);
                if far.is_none_or(|f| d > f.2) {
                    far = Some((x as f64, y as f64, d));
                }
            }
        }
        let (cx, cy, _) = far?;
        let a = lerp(SUPER_SEMI_MAJOR_KM, 0.5) / cell_km;
        return Some(SuperSite { cx, cy, a, b: a * SUPER_ASPECT, angle: drift(cx, cy), by_rule: false, parent: None });
    }
    best.map(|b| b.1)
}

/// How many landslide scallops the scalloped rim carries, at even bearings
/// with jitter. A labelled judgement on the cited shapes: Crater Lake's wall
/// is scalloped by debris-avalanche embayments, "hummocky topography ...
/// below many of the embayments" (Bacon et al. 2002, GSA Bulletin,
/// "Morphology, volcanism, and mass wasting in Crater Lake, Oregon"; NPS
/// "Volcanic Processes -- Landslides": landslides make its "distinctive
/// scalloped caldera walls"), and Toba's 100 x 30 km outline is four
/// overlapping calderas (NASA Earth Observatory, "Toba Caldera"), so a large
/// caldera's plan is a chain of arcs, not one ellipse. Nine bites on a
/// 20-42 km caldera are 7-15 km of rim each.
pub const SCALLOPS: usize = 9;
/// A scallop's depth into the wall, in normalised caldera radius. A labelled
/// judgement: Crater Lake's embayments are a few kilometres deep on a
/// caldera of 4-5 km radius (Bacon et al. 2002's bathymetry, read, not
/// measured here); 0.05-0.15 of the radius keeps the bites visible at x4
/// without merging the caldera with its apron.
pub const SCALLOP_DEPTH: (f64, f64) = (0.05, 0.15);
/// A scallop's half-width, radians of the normalised bearing. A labelled
/// judgement: with [`SCALLOPS`] at 0.70 rad spacing, 0.18-0.42 leaves some
/// bites overlapping (a cusp between them, the promontory Crater Lake's
/// rim shows between embayments) and some apart (a stretch of the plain
/// ring fault between them).
pub const SCALLOP_HALF_WIDTH: (f64, f64) = (0.18, 0.42);
/// The rim's fine roughness, normalised radius either way, from 6-octave
/// value noise whose base wavelength is half the caldera's semi-minor axis.
/// A labelled judgement: enough to break the arcs into an irregular shore
/// at x16 without turning the wall into noise.
pub const RIM_ROUGH: f64 = 0.04;

/// How far the scalloped rim stands out from the stamp's ellipse at a cell,
/// in normalised radius (the ring fault sits at `q = 1 + rim_push`): the
/// deepest of the [`SCALLOPS`] circular bites covering the cell's bearing
/// (each `depth * sqrt(1 - (dphi / half_width)^2)`, an arc in plan), plus
/// [`RIM_ROUGH`] value noise over the cell's position. Every draw is a hash
/// of the site's centre (`h01`), never an RNG. `u`, `v` are the cell's
/// offsets along and across the long axis, in cells. Never below
/// `-RIM_ROUGH`, so the divided radius stays monotonic along a ray.
fn rim_push(s: &SuperSite, u: f64, v: f64, x: f64, y: f64) -> f64 {
    use std::f64::consts::{PI, TAU};
    let phi = js_atan2(v / s.b, u / s.a);
    let mut bite = 0.0f64;
    for k in 0..SCALLOPS {
        let k32 = k as i32;
        let c = (k as f64 + 0.8 * (h01(s.cx, s.cy, 0x5C00 + k32) - 0.5)) * TAU / SCALLOPS as f64;
        let w = lerp(SCALLOP_HALF_WIDTH, h01(s.cx, s.cy, 0x5C20 + k32));
        let d = lerp(SCALLOP_DEPTH, h01(s.cx, s.cy, 0x5C40 + k32));
        let t = ((phi - c + PI).rem_euclid(TAU) - PI) / w;
        if t.abs() < 1.0 {
            bite = bite.max(d * (1.0 - t * t).sqrt());
        }
    }
    let l = (s.b / 2.0).max(1.0);
    let salt = (h01(s.cx, s.cy, 0x5C60) * 1.0e6) as i32;
    bite + RIM_ROUGH * 2.0 * (cartalith_noise::fbm(x / l, y / l, salt) - 0.5)
}

/// Stamps a supervolcano at `s`: an elliptical collapse [`SUPER_DEPTH_M`]
/// deep with a smooth ring-fault wall, two resurgent domes on the long axis,
/// and an ash apron thinning outward to [`SUPER_APRON_OUT`] radii. Raises
/// `volcanic_field` over the apron so the geology column reads it as
/// volcanic ground. Returns the cells touched.
///
/// The caldera floor is set **relative to the ground at its rim** (the
/// median height of the ring `q` 1.0-1.1 before the stamp), not to the
/// ground it replaces: the collapse removes whatever stood inside, the
/// hotspot edifice it sits on included. A first build offset the floor by
/// `-SUPER_DEPTH_M` from the old ground and left the parent shield's summit
/// and crater standing inside the caldera (s314159's x4 frame, 2026-10-25),
/// which read as an active vent -- what owner Ruling DJ item 3 rules out.
/// Inside, the floor blends into the offset profile across the ring-fault
/// wall, so the stamp is continuous at the rim.
///
/// `scalloped` (switch `VolcanismParams::super_scalloped_rim`, the
/// "Volcano leftovers" row, 2026-12-13): the ring fault no longer follows
/// the exact ellipse. Every cell's normalised radius is divided by
/// `1 + rim_push(..) * fade(q)` ([`rim_push`]: landslide scallops plus a
/// kilometre-scale roughness), so the wall, the floor's edge and the lake
/// that fills the floor all follow a scalloped, noisy rim; `fade` is 1 inside
/// the caldera and falls to 0 at the apron's edge, so the stamp still ends at
/// exactly [`SUPER_APRON_OUT`] and nothing outside it moves. `false` is the
/// exact ellipse, bit for bit.
///
/// `aged` (C-5, CO-3) is the row's years ([`super_years`]), `None` for the
/// age-blind stamp. [`SUPER_DEPTH_M`] and [`SUPER_APRON_M`] already describe a
/// caldera [`SUPER_LAST_ERUPTION_YEARS`] old after its filling, so only the
/// years past that lower them; the ring-fault wall, stamped as if fresh, is
/// worn back by its whole age, and the rim's scallops soften with it.
///
/// So a caldera far past that age fills until it holds no lake, while one at it
/// keeps its lake: the exception owner Ruling LC item 35 (2026-12-22) makes to
/// Ruling DJ item 3 (`cartalith-civ`'s
/// `an_old_supervolcano_may_lose_its_lake_and_a_younger_one_keeps_it`).
///
/// `wrap` (LC-32, `WorldParams::seam_fit`): the caldera goes on across a planet's date line; `false` cuts it off at the edge.
#[allow(clippy::too_many_arguments)]
pub fn stamp_supervolcano(field: &mut [f32], volcanic_field: &mut [f32], gw: usize, gh: usize, s: &SuperSite, m_per_unit: f64, top: f32, scalloped: bool, aged: Option<f64>, wrap: bool) -> usize {
    let open = |y: f64| volcano_age::weathering(EdificeKind::Supervolcano, true, y).crater;
    // The rim's crispness, the relief left past the age the constants describe, and the wall's inner edge.
    let (crisp, left) = aged.map_or((1.0, 1.0), |y| (open(y), open(y) / open(SUPER_LAST_ERUPTION_YEARS)));
    let worn_wall = SUPER_WORN_WALL * (1.0 - crisp);
    let (wall_in, wall_w) = (0.85 - worn_wall, 0.15 + worn_wall);
    let m2n = |m: f64| m * left / m_per_unit.max(1e-6);
    let (ca, sa) = (js_cos(s.angle), js_sin(s.angle));
    let reach = s.a * SUPER_APRON_OUT + 1.0;
    // The columns of the stamp, as the site sees them: past the edge of the map where a planet's surface goes on.
    let columns = (s.cx - reach).floor() as i64..=(s.cx + reach).ceil() as i64;
    let (y0, y1) = (((s.cy - reach).floor().max(0.0)) as usize, ((s.cy + reach).ceil() as usize).min(gh - 1));
    let q_at = |x: i64, y: usize| {
        let (dx, dy) = (x as f64 - s.cx, y as f64 - s.cy);
        let (u, v) = (dx * ca + dy * sa, -dx * sa + dy * ca);
        ((u / s.a).powi(2) + (v / s.b).powi(2)).sqrt()
    };
    // The rim ground: the median of the ring just outside the caldera.
    let mut ring: Vec<f32> = (y0..=y1)
        .flat_map(|y| columns.clone().map(move |at| (at, y)))
        .filter(|&(at, y)| (1.0..=1.1).contains(&q_at(at, y)))
        .filter_map(|(at, y)| Some(field[y * gw + column(at, gw, wrap)?]))
        .collect();
    ring.sort_by(|a, b| a.total_cmp(b));
    let rim_ground = ring.get(ring.len() / 2).map(|&v| v as f64);
    let mut n = 0;
    for y in y0..=y1 {
        for at in columns.clone() {
            let Some(x) = column(at, gw, wrap) else { continue };
            let (dx, dy) = (at as f64 - s.cx, y as f64 - s.cy);
            let (u, v) = (dx * ca + dy * sa, -dx * sa + dy * ca);
            let q = ((u / s.a).powi(2) + (v / s.b).powi(2)).sqrt();
            if q > SUPER_APRON_OUT {
                continue;
            }
            // The scalloped rim (see the doc): the same profile on a
            // normalised radius pushed out by the rim's bites, the push
            // fading to nothing at the apron's edge.
            let q = if scalloped {
                let fade = if q <= 1.0 { 1.0 } else { (SUPER_APRON_OUT - q) / (SUPER_APRON_OUT - 1.0) };
                q / (1.0 + rim_push(s, u, v, at as f64, y as f64) * fade * crisp)
            } else {
                q
            };
            // The ring-fault wall: a smoothstep over the caldera's outer
            // 15 % (q 0.85..1), the floor inside it (a judgement: a wall of
            // a few kilometres on a 20-42 km caldera).
            let wall = {
                let w = ((q - wall_in) / wall_w).clamp(0.0, 1.0);
                w * w * (3.0 - 2.0 * w)
            };
            let mut add = -SUPER_DEPTH_M * (1.0 - wall);
            if q >= 1.0 {
                let o = (q - 1.0) / (SUPER_APRON_OUT - 1.0);
                add += SUPER_APRON_M * (1.0 - o).powi(2);
            } else {
                add += SUPER_APRON_M * wall;
            }
            // Two resurgent domes on the long axis at 0.4 of the semi-major
            // axis, each 0.22 of it in radius and lifting 0.8 of the
            // collapse (judgements on Yellowstone's Mallard Lake and Sour
            // Creek domes, NPS, research §2.2).
            for side in [-1.0, 1.0] {
                let du = (u - side * 0.4 * s.a) / (0.22 * s.a);
                let dv = v / (0.22 * s.a);
                let dd = du * du + dv * dv;
                if dd < 1.0 {
                    add += 0.8 * SUPER_DEPTH_M * (1.0 - dd).powi(2);
                }
            }
            let i = y * gw + x;
            let offset = field[i] as f64 + m2n(add);
            // Inside the wall the floor follows the rim ground, not the
            // ground it replaced (see the doc); the wall weight blends the
            // two, so at the rim it is the offset profile exactly.
            let h = match rim_ground {
                Some(g) if q < 1.0 => g + m2n(add) + (offset - (g + m2n(add))) * wall,
                _ => offset,
            };
            field[i] = (h as f32).clamp(0.0, top);
            let vf = (1.0 - q / SUPER_APRON_OUT) as f32;
            if vf > volcanic_field[i] {
                volcanic_field[i] = vf;
            }
            n += 1;
        }
    }
    n
}

/// How far inward the ring-fault wall is worn back once nothing of it is
/// crisp, in caldera radii: from the fresh wall's outer 15 % to its outer 40 %.
/// A labelled judgement: Long Valley's boundary was "enlarged by landslides,
/// glaciation, and rapid erosion" (USGS); no source gives a width.
pub const SUPER_WORN_WALL: f64 = 0.25;

/// The years a supervolcano's row records: its parent's, but at least
/// [`SUPER_LAST_ERUPTION_YEARS`]. One rule for the row and for the stamp.
pub fn super_years(edifices: &[PlacedEdifice], s: &SuperSite) -> f64 {
    s.parent.and_then(|k| edifices.get(k)).map_or(SUPER_LAST_ERUPTION_YEARS, |p| years(p).max(SUPER_LAST_ERUPTION_YEARS))
}

/// **Ruling DJ item 3: the supervolcano's row.** The hotspot edifice the
/// caldera was stamped on (`s.parent`) becomes the supervolcano -- its
/// summit is gone into the collapse, so the table names what the field now
/// holds: kind [`EdificeKind::Supervolcano`], the radius the ash apron's
/// reach along the long axis (`a × SUPER_APRON_OUT`), the caldera's rim and
/// wall in `crater` (`1 / SUPER_APRON_OUT`, `0.85` of that), the apron's
/// thickness as its height, and at least [`SUPER_LAST_ERUPTION_YEARS`] of
/// years, so it reads as an old quiet caldera and never as an active vent.
/// It keeps the parent's index, setting and age draw, so no other row
/// moves. A forced site (measurement only) has no parent and is appended.
/// The row is circular; the caldera in the field is the ellipse (the look
/// reads the circle, a judgement the frames show).
///
/// Must never: change the height field (the stamp already did), or touch a
/// row but the parent.
pub fn record_supervolcano(edifices: &mut Vec<PlacedEdifice>, s: &SuperSite, m_per_unit: f64) {
    let base = s.parent.and_then(|k| edifices.get(k).copied());
    let yrs = super_years(edifices, s);
    let row = PlacedEdifice {
        setting: VolcanicSetting::Hotspot,
        cx: s.cx,
        cy: s.cy,
        r: s.a * SUPER_APRON_OUT,
        h: SUPER_APRON_M / m_per_unit.max(1e-6),
        kind: Some(EdificeKind::Supervolcano),
        age: base.map_or(1.0, |p| p.age),
        years: Some(yrs),
        crater: Some((0.85 / SUPER_APRON_OUT, 1.0 / SUPER_APRON_OUT)),
        rift_bearing: None,
    };
    match s.parent {
        Some(k) if k < edifices.len() => edifices[k] = row,
        _ => edifices.push(row),
    }
}

/// The smallest area of a flood-basalt province, km^2: a large igneous
/// province is at least 100 000 km^2 by definition (Bryan & Ernst 2008); the
/// Columbia River basalts cover about 164 000 km^2 (research §2.2).
pub const FLOOD_MIN_AREA_KM2: f64 = 100_000.0;
/// The height of one step of the trap topography, metres, which the
/// renderer draws (`volcano_look::trap_riser`); the height field is never
/// terraced (Ruling DJ item 4). A labelled judgement: Columbia River flows
/// are 10 to over 90 m thick (USGS, research §2.2); one drawn step stands for
/// a few flows.
pub const FLOOD_STEP_M: f64 = 60.0;
/// The youngest a flood basalt's row records, years: `10^6.5`, the top of
/// the age map (Ruling CW's 3 Myr ceiling, `volcano_attr::AGE_LOG10_*`). A
/// judgement: a province is older than the edifices of the track that grew
/// from its plume, and every large igneous province is millions of years
/// old; the row then reads extinct, greening by its climate.
pub const FLOOD_MIN_YEARS: f64 = 3_162_277.660_168_379;

/// **The flood-basalt rule (switch `VolcanismParams::kind_flood_basalt`).**
/// The oldest hotspot edifice on continental crust and land (a plume head
/// arrives at the old end of its track). Returns the province's centre and
/// radius in cells for [`FLOOD_MIN_AREA_KM2`], capped at 0.45 of the map's
/// short side, and the parent's table row; `None` when no hotspot edifice
/// with a morphology sits on a continent.
#[allow(clippy::too_many_arguments)]
pub fn flood_basalt_site(edifices: &[PlacedEdifice], field: &[f32], crust: &[f32], gw: usize, gh: usize, sea: f64, cell_km: f64) -> Option<(f64, f64, f64, usize)> {
    let r = ((FLOOD_MIN_AREA_KM2 / std::f64::consts::PI).sqrt() / cell_km).min(gw.min(gh) as f64 * 0.45);
    edifices
        .iter()
        .enumerate()
        .filter(|(_, e)| {
            let (x, y) = (e.cx as usize, e.cy as usize);
            e.setting == VolcanicSetting::Hotspot
                && matches!(e.kind, Some(EdificeKind::Cinder | EdificeKind::Strato | EdificeKind::Shield))
                && x < gw
                && y < gh
                && crust[y * gw + x] > 0.0
                && (field[y * gw + x] as f64) >= sea
        })
        .max_by(|a, b| years(a.1).total_cmp(&years(b.1)))
        .map(|(k, e)| (e.cx, e.cy, r, k))
}

/// **Ruling DJ item 4: the flood basalt's row, render-only.** One row of
/// kind [`EdificeKind::FloodBasalt`] at [`flood_basalt_site`]'s province:
/// height 0 (nothing was stamped), the parent's setting and age draw, at
/// least [`FLOOD_MIN_YEARS`] of years, no crater. The caller appends it after
/// every other row, so no index moves. Satellite relief draws it as a dark
/// basalt plateau with trap steps (`volcano_look`), under every other
/// edifice (`volcano_attr::owner_value`).
///
/// Must never: move the height field, `volcanic_field` or any other row.
#[allow(clippy::too_many_arguments)]
pub fn flood_basalt_row(edifices: &[PlacedEdifice], field: &[f32], crust: &[f32], gw: usize, gh: usize, sea: f64, cell_km: f64) -> Option<PlacedEdifice> {
    let (cx, cy, r, k) = flood_basalt_site(edifices, field, crust, gw, gh, sea, cell_km)?;
    let p = edifices[k];
    Some(PlacedEdifice {
        setting: p.setting,
        cx,
        cy,
        r,
        h: 0.0,
        kind: Some(EdificeKind::FloodBasalt),
        age: p.age,
        years: Some(years(&p).max(FLOOD_MIN_YEARS)),
        crater: None,
        rift_bearing: None,
    })
}

/// Tests of the caldera, dome, maar, supervolcano and flood-basalt rules against literal values from the research, on small synthetic grids.
#[cfg(test)]
mod tests {
    use super::*;

    // Test grid width: small enough to run fast, large enough for an edifice of a few cells' radius with its flank. Test geometry, not a tuned value.
    const GW: usize = 96;
    // Test grid height; see `GW`.
    const GH: usize = 96;
    // The sea level the census worlds use (0.42), so the heights here match the app's.
    const SEA: f64 = 0.42;
    /// 0.39 km a cell, the census worlds' (800 km over 2048 cells).
    const KPC: f64 = 0.390625;
    /// Metres per normalised unit at sea 0.42 and a 4 000 m peak.
    const MPU: f64 = 4000.0 / 0.58;

    /// An edifice of `kind` and `setting` at (cx, cy) with radius `r` cells, height 0.2, age 0.1 and the given age in years; no crater and no rift bearing.
    fn ed(kind: EdificeKind, setting: VolcanicSetting, years: f64, cx: f64, cy: f64, r: f64) -> PlacedEdifice {
        PlacedEdifice { setting, cx, cy, r, h: 0.2, kind: Some(kind), age: 0.1, years: Some(years), crater: None, rift_bearing: None }
    }

    /// Protects (C-9): which cells are a caldera's floor under the sea: inside a rim (0.24 of the cone's radius: 7.2 cells here), lowered, at or
    /// under the sea now. Not the flank that sank outside the rim, not a young cone, not a cell the collapse left alone, and each once where two calderas
    /// share it. Over a planet's date line with `wrap` and not without; a supervolcano by its own turned ellipse.
    /// MUTATIONS: `< 1.0` as `< 2.0`; `is_caldera_cone(e)` as `true`; `field[i] < before[i]` left out; `wrap` as `false`; `sa` as `-sa`; red.
    #[test]
    fn calderas_below_the_sea_are_found_inside_their_rims() {
        let old = |cx: f64| ed(EdificeKind::Strato, VolcanicSetting::Arc, 50_000.0, cx, 48.0, 30.0);
        let (before, sunk) = (vec![0.6f32; GW * GH], vec![0.3f32; GW * GH]);
        let find = |rows: &[PlacedEdifice], site, wrap| calderas_below_the_sea(GW, GH, &sunk, &before, rows, site, SEA, wrap);
        let one = find(&[old(48.0)], None, false);
        assert_eq!(one.len(), 161, "the cells less than 7.2 from the middle");
        assert!(one.iter().all(|&(i, b)| b == 0.6 && ((i % GW) as f64 - 48.0).hypot((i / GW) as f64 - 48.0) < 7.2));
        assert_eq!(find(&[old(48.0), old(48.0)], None, false), one, "a cell of two calderas once");
        assert!(find(&[ed(EdificeKind::Strato, VolcanicSetting::Arc, 9_000.0, 48.0, 48.0, 30.0)], None, false).is_empty(), "a young cone");
        let cut = find(&[old(1.0)], None, false);
        let whole = find(&[old(1.0)], None, true);
        assert_eq!((whole.len(), whole.iter().filter(|c| c.0 % GW < 48).count()), (161, cut.len()), "the date line");
        let site = SuperSite { cx: 48.0, cy: 48.0, a: 20.0, b: 5.0, angle: std::f64::consts::FRAC_PI_4, by_rule: true, parent: None };
        let long: Vec<usize> = find(&[], Some(&site), false).iter().map(|c| c.0).collect();
        assert!(long.contains(&(58 * GW + 58)) && !long.contains(&(38 * GW + 58)), "the long axis runs down and right");
        let mut f = sunk.clone();
        (f[48 * GW + 48], f[48 * GW + 49]) = (0.5, 0.6);
        let mut b = before.clone();
        b[48 * GW + 47] = 0.3;
        assert_eq!(calderas_below_the_sea(GW, GH, &f, &b, &[old(48.0)], None, SEA, false).len(), 158, "above the sea, untouched, already as low");
    }

    /// Protects (C-9, Ruling LC item 51): the depth of such a floor, against literals: the deepest, 5 400 m, comes to 300; 600 m to 189.8
    /// (100 + 200 ln 6 / ln 54) and 100 and 3 m stay, so the order holds; a sea floor that lay at 1 000 m goes back there and not above; a cell above the sea by
    /// now, and one not listed, stay. A world whose deepest is 299 m does not change; in one of 320 m no floor sinks.
    /// MUTATIONS: the limit at 600; the kept depth at 50; `.max(field[i])` or `.min(before)` left out; red.
    #[test]
    fn a_caldera_floor_gets_a_real_calderas_depth() {
        let run = |deep: &[f64], floors: &[(usize, f64)]| -> Vec<f64> {
            let at = |m: f64| (SEA - m / MPU) as f32;
            let mut f: Vec<f32> = deep.iter().map(|&m| at(m)).collect();
            settle_calderas(&mut f, &floors.iter().map(|&(i, m)| (i, at(m))).collect::<Vec<_>>(), SEA, MPU);
            f.iter().map(|&h| (SEA - f64::from(h)) * MPU).collect()
        };
        let near = |got: Vec<f64>, want: &[f64]| assert!(got.len() == want.len() && got.iter().zip(want).all(|(g, w)| (g - w).abs() < 0.05), "{got:?}");
        let land = |n: usize| (0..n).map(|i| (i, -500.0)).collect::<Vec<_>>();
        near(run(&[5_400.0, 600.0, 100.0, 3.0, -20.0], &land(5)), &[300.0, 189.8, 100.0, 3.0, -20.0]);
        near(run(&[5_400.0, 5_400.0, 2_500.0], &[(0, 1_000.0), (1, 100.0)]), &[1_000.0, 300.0, 2_500.0]);
        near(run(&[299.0, 200.0, 110.0], &land(3)), &[299.0, 200.0, 110.0]);
        near(run(&[320.0, 200.0, 110.0], &land(3)), &[300.0, 200.0, 110.0]);
    }

    /// Protects: the caldera age rule against literals: an arc stratocone at
    /// 10 000 years qualifies, at 9 999 it does not; a rift stratocone, a
    /// shield and a cinder cone never do.
    #[test]
    fn only_old_arc_stratocones_take_a_caldera() {
        assert!(is_caldera_cone(&ed(EdificeKind::Strato, VolcanicSetting::Arc, 10_000.0, 0.0, 0.0, 30.0)));
        assert!(!is_caldera_cone(&ed(EdificeKind::Strato, VolcanicSetting::Arc, 9_999.0, 0.0, 0.0, 30.0)));
        assert!(!is_caldera_cone(&ed(EdificeKind::Strato, VolcanicSetting::Rift, 1.0e6, 0.0, 0.0, 30.0)));
        assert!(!is_caldera_cone(&ed(EdificeKind::Shield, VolcanicSetting::Arc, 1.0e6, 0.0, 0.0, 30.0)));
        assert!(!is_caldera_cone(&ed(EdificeKind::Cinder, VolcanicSetting::Arc, 1.0e6, 0.0, 0.0, 30.0)));
    }

    /// Protects the calderas of a pile (`crate::volcano_piles`): three old stratocones on one place, a young one, a shield and a scoria cone, stamped joined and re-profiled, are the pile that joins them with their
    /// calderas in it, and the domes on top; and the pile holds: no caldera reaches the ground under it, where the sum of the three single changes would dig 2 km under. MUTATIONS: `stay` without the shield or the
    /// unchanged cone; the domes left out; each cone's own difference added; red.
    #[test]
    fn calderas_cut_a_pile_as_if_stamped_with_it() {
        let room = Room::of(crate::EdificeModel::Morphometric { m_per_unit: 10_000.0, cinder_grid_law: true, gully_by_kind: false, cinder_floor_cull: false, age_weathering: true, height_limit: true });
        let row = |kind, x: f64, y: f64, r: f64, h: f64, years: f64| {
            let mut e = PlacedEdifice { h, ..ed(kind, VolcanicSetting::Arc, years, x, y, r) };
            e.crater = (kind == EdificeKind::Strato).then(|| crater_of(r, KPC));
            e
        };
        let mut rows = vec![
            row(EdificeKind::Strato, 48.0, 48.0, 30.0, 0.44, 20_000.0),
            row(EdificeKind::Strato, 50.0, 47.0, 28.0, 0.46, 30_000.0),
            row(EdificeKind::Strato, 47.0, 50.0, 27.0, 0.42, 40_000.0),
            row(EdificeKind::Strato, 60.0, 48.0, 20.0, 0.3, 500.0),
            row(EdificeKind::Shield, 40.0, 40.0, 30.0, 0.2, 90_000.0),
            row(EdificeKind::Cinder, 52.0, 52.0, 5.0, 0.05, 900.0),
        ];
        let stamp = |rows: &[PlacedEdifice]| {
            let mut f = vec![0.3f32; GW * GH];
            let cones: Vec<_> = rows.iter().map(|e| Cone::of(e, true, None).unwrap()).collect();
            change(GW, GH, false, room.unwrap(), &[], &[], &cones, |i, rise, _| f[i] = (f64::from(f[i]) + rise) as f32);
            f
        };
        let mut field = stamp(&rows);
        let rep = reprofile_calderas(GW, GH, &mut field, &mut rows, KPC, 2.0, true, false, room);
        assert_eq!((rep.calderas, rep.unchanged), (3, 1));
        let want = stamp(&rows);
        let (mut domed, mut low) = (0, f32::MAX);
        for i in 0..GW * GH {
            let dome: f64 = rows[..3].iter().map(|e| {
                // 0.11: the caldera's floor; 0.6, 0.3 and 0.35: the dome's share of it, of the depth, and the depth's of the height.
                let t = ((i % GW) as f64 - e.cx).hypot((i / GW) as f64 - e.cy) / e.r / (0.11 * 0.6);
                let w = volcano_age::weathering(EdificeKind::Strato, true, e.years.unwrap());
                if t < 1.0 { 0.3 * 0.35 * e.h / w.height * w.crater * (1.0 - t * t).powi(2) } else { 0.0 }
            }).sum();
            assert!((f64::from(field[i]) - f64::from(want[i]) - dome).abs() < 1e-6, "cell {i}: {} for {} and a dome of {dome}", field[i], want[i]);
            domed += usize::from(dome > 0.01);
            if ((i % GW) as f64 - 48.0).hypot((i / GW) as f64 - 48.0) < 8.0 { low = low.min(field[i]); }
        }
        assert!(domed > 10, "premise: {domed} cells of domes");
        assert!(low > 0.35, "the calderas dug to {low}, the ground at 0.3");
    }

    /// Protects: `reprofile_calderas`' arithmetic: a stratocone stamped with
    /// VA-5's crater, re-profiled when old, equals the caldera stamp plus the
    /// resurgent dome cell for cell; the row records no crater; nothing
    /// outside the disc moves; a young crater cone is left alone.
    #[test]
    fn an_old_crater_cone_becomes_the_caldera_stamp_with_a_resurgent_dome() {
        let mut e = ed(EdificeKind::Strato, VolcanicSetting::Arc, 50_000.0, 48.0, 48.0, 30.0);
        let (f, rim) = crater_of(e.r, KPC);
        e.crater = Some((f, rim));
        let old = Edifice::new(stamped_shape(&e).unwrap(), e.h, e.r, e.cx, e.cy, e.age);
        let new = Edifice::new(edifice_shape(EdificeKind::Strato), e.h, e.r, e.cx, e.cy, e.age);
        let stamp = |ed: &Edifice| {
            let mut fl = vec![0.3f32; GW * GH];
            for y in 0..GH {
                for x in 0..GW {
                    let (dx, dy) = (x as f64 - 48.0, y as f64 - 48.0);
                    let d = dx.hypot(dy);
                    if d <= 30.0 {
                        fl[y * GW + x] = (0.3 + ed.add_at(d / 30.0, js_atan2(dy, dx), x as f64, y as f64)) as f32;
                    }
                }
            }
            fl
        };
        let mut field = stamp(&old);
        let want = stamp(&new);
        let mut rows = vec![e];
        let rep = reprofile_calderas(GW, GH, &mut field, &mut rows, KPC, 2.0, false, false, None);
        assert_eq!(rep.calderas, 1);
        assert_eq!(rows[0].crater, None, "the row names the shape now in the field");
        let floor = edifice_shape(EdificeKind::Strato).floor;
        // Literals, not the constants: 0.3 of the collapse depth (0.35 of
        // the 0.2 height).
        let dome_h = 0.3 * 0.35 * 0.2;
        for y in 0..GH {
            for x in 0..GW {
                let i = y * GW + x;
                let t = (x as f64 - 48.0).hypot(y as f64 - 48.0) / 30.0;
                let dome = if t < floor * 0.6 { dome_h * (1.0 - (t / (floor * 0.6)).powi(2)).powi(2) } else { 0.0 };
                assert!((field[i] as f64 - (want[i] as f64 + dome)).abs() < 1e-5, "cell {x},{y}");
            }
        }
        assert!(field[48 * GW + 48] as f64 > want[48 * GW + 48] as f64 + 0.9 * dome_h, "the resurgent dome rises at the centre");
        assert_eq!(field[0], 0.3, "outside the disc nothing moves");
        // A young cone that already has a crater: unchanged, field and row.
        let mut young = ed(EdificeKind::Strato, VolcanicSetting::Arc, 500.0, 48.0, 48.0, 30.0);
        young.crater = Some((f, rim));
        let mut fy = vec![0.3f32; GW * GH];
        let mut ry = vec![young];
        assert_eq!(reprofile_calderas(GW, GH, &mut fy, &mut ry, KPC, 2.0, false, false, None).unchanged, 1);
        assert!(fy.iter().all(|&v| v == 0.3) && ry[0].crater == Some((f, rim)));
    }

    /// A flat world at `h`, rain 0.5 (1 500 mm) everywhere.
    fn flat(h: f32) -> (Vec<f32>, Vec<f32>) {
        (vec![h; GW * GH], vec![0.5; GW * GH])
    }

    /// Protects: the dome rule: a dormant arc stratocone gets one dome (a new
    /// row after the stamped rows, kind `Dome`, the parent's age), at least
    /// `MIN_ACROSS_CELLS` cells wide with relief over width inside the cited
    /// 0.125-0.35, on the upper flank; the same on a second run (no random
    /// draw); an extinct cone gets none; a river under every bearing refuses
    /// it and nothing is stamped.
    #[test]
    fn a_dormant_arc_cone_grows_one_dome_inside_the_cited_aspect() {
        let (mut f, rain) = flat(0.5);
        let mut rows = vec![ed(EdificeKind::Strato, VolcanicSetting::Arc, 20_000.0, 48.0, 48.0, 30.0)];
        let rep = late_kinds(LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap: false }, &mut rows, &mut f, GW, GH, SEA, &rain, None, KPC, MPU, 2.0);
        assert_eq!((rep.domes, rows.len()), (1, 2));
        let d = rows[1];
        assert_eq!(d.kind, Some(EdificeKind::Dome));
        assert_eq!((d.age, d.years), (rows[0].age, rows[0].years));
        let w_km = 2.0 * d.r * KPC;
        // Literals: three cells across at least; the upper flank 0.42-0.65.
        assert!(w_km >= 3.0 * KPC - 1e-9, "width {w_km}");
        let h_m = (f.iter().copied().fold(f32::MIN, f32::max) as f64 - 0.5) * MPU;
        let hw = h_m / (w_km * 1000.0);
        assert!((0.125..=0.35).contains(&hw), "H/W {hw}");
        let t = (d.cx - 48.0).hypot(d.cy - 48.0) / 30.0;
        assert!((0.42..=0.65).contains(&t), "on the upper flank, t {t}");
        let (mut f2, _) = flat(0.5);
        let mut rows2 = vec![rows[0]];
        late_kinds(LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap: false }, &mut rows2, &mut f2, GW, GH, SEA, &rain, None, KPC, MPU, 2.0);
        assert_eq!((f2, rows2[1]), (f.clone(), d));
        let (mut f3, _) = flat(0.5);
        let mut ext = vec![ed(EdificeKind::Strato, VolcanicSetting::Arc, 900_000.0, 48.0, 48.0, 30.0)];
        assert_eq!(late_kinds(LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap: false }, &mut ext, &mut f3, GW, GH, SEA, &rain, None, KPC, MPU, 2.0).domes, 0);
        let (mut f4, _) = flat(0.5);
        let chan = vec![1u8; GW * GH];
        let mut r4 = vec![rows[0]];
        let rep4 = late_kinds(LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap: false }, &mut r4, &mut f4, GW, GH, SEA, &rain, Some(&chan), KPC, MPU, 2.0);
        assert_eq!((rep4.domes, rep4.refused_site, r4.len()), (0, 1, 1));
        assert!(f4.iter().all(|&v| v == 0.5));
    }

    /// Protects: the maar rule: beside a scoria cone on wet level ground, a
    /// maar row whose crater is cut below grade by about 60-150 m (cited
    /// "tens to ~200 m") across 1.0-2.8 km; on dry ground far from the sea
    /// none (`refused_dry`); with the sea within 5 km a maar again whatever
    /// the rain; on a slope falling more than half the cut across the crater
    /// none (`refused_steep`).
    #[test]
    fn a_maar_needs_groundwater_and_level_ground() {
        let cone = ed(EdificeKind::Cinder, VolcanicSetting::Rift, 3_000.0, 48.0, 48.0, 4.0);
        let (mut f, rain) = flat(0.5);
        let mut rows = vec![cone];
        let rep = late_kinds(LateKinds { dome: false, maar: true, maar_water: false, aged: false, wrap: false }, &mut rows, &mut f, GW, GH, SEA, &rain, None, KPC, MPU, 2.0);
        assert_eq!(rep.maars, 1);
        let m = rows[1];
        assert_eq!(m.kind, Some(EdificeKind::Maar));
        let cut = (0.5 - f.iter().copied().fold(f32::MAX, f32::min) as f64) * MPU;
        assert!((50.0..=150.0).contains(&cut), "cut {cut} m below grade");
        let d_km = 2.0 * m.r / MAAR_OUTER * KPC;
        assert!((MAAR_DIAMETER_KM.0 - 1e-9..=MAAR_DIAMETER_KM.1 + 1e-9).contains(&d_km), "diameter {d_km} km");
        let (mut fd, _) = flat(0.5);
        let dry = vec![0.1f32; GW * GH];
        let mut rd = vec![cone];
        let repd = late_kinds(LateKinds { dome: false, maar: true, maar_water: false, aged: false, wrap: false }, &mut rd, &mut fd, GW, GH, SEA, &dry, None, KPC, MPU, 2.0);
        assert_eq!((repd.maars, repd.refused_dry), (0, 1));
        assert!(fd.iter().all(|&v| v == 0.5));
        let (mut fc, _) = flat(0.5);
        for y in 0..GH {
            for x in 64..GW {
                fc[y * GW + x] = 0.3;
            }
        }
        let mut rc = vec![PlacedEdifice { cx: 54.0, ..cone }];
        assert_eq!(late_kinds(LateKinds { dome: false, maar: true, maar_water: false, aged: false, wrap: false }, &mut rc, &mut fc, GW, GH, SEA, &dry, None, KPC, MPU, 2.0).maars, 1);
        // Wet but steep: 0.01 a cell is 69 m a cell, past half any cut.
        let mut fs: Vec<f32> = (0..GW * GH).map(|i| 0.45 + 0.01 * (i % GW) as f32).collect();
        let mut rs = vec![cone];
        let reps = late_kinds(LateKinds { dome: false, maar: true, maar_water: false, aged: false, wrap: false }, &mut rs, &mut fs, GW, GH, SEA, &rain, None, KPC, MPU, 2.0);
        assert_eq!((reps.maars, reps.refused_steep), (0, 1));
    }

    /// Protects: the dome's pocket fill: a dome stamped across a gentle slope
    /// walls a pocket upslope, which is raised, and no one-cell pit is left
    /// anywhere.
    #[test]
    fn a_dome_on_a_slope_leaves_no_pond_behind_it() {
        // Where the dome goes (its site depends on the cone, not the slope),
        // then a valley along x whose floor runs through the site.
        let cone = ed(EdificeKind::Strato, VolcanicSetting::Arc, 20_000.0, 48.0, 48.0, 30.0);
        let (mut f0, rain) = flat(0.5);
        let mut r0 = vec![cone];
        late_kinds(LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap: false }, &mut r0, &mut f0, GW, GH, SEA, &rain, None, KPC, MPU, 2.0);
        let sy = r0[1].cy;
        let mut f: Vec<f32> = (0..GW * GH).map(|i| (0.45 + 0.0008 * (i % GW) as f64 + 0.002 * ((i / GW) as f64 - sy).abs()) as f32).collect();
        let mut rows = vec![cone];
        let rep = late_kinds(LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap: false }, &mut rows, &mut f, GW, GH, SEA, &rain, None, KPC, MPU, 2.0);
        assert_eq!(rep.domes, 1);
        assert!(rep.pocket_cells > 0, "the slope walls a pocket behind the dome, which is filled");
        for y in 1..GH - 1 {
            for x in 1..GW - 1 {
                let i = y * GW + x;
                let v = f[i];
                assert!(!(v < f[i - 1] && v < f[i + 1] && v < f[i - GW] && v < f[i + GW]), "pit at {x},{y}");
            }
        }
    }

    /// Protects owner Ruling LC item 35: a lava dome is at most 300 m high whatever the grid, in the table and on the ground:
    /// at 0.39 km a cell (an 800 km map), 1.56 km and 19.6 km (a planet), where the shape rule alone made it 9 to 18 km. Where
    /// the grid does not widen it (0.1 km a cell) the cap changes nothing: domes of many heights, 100 m up.
    /// MUTATION: `.min(DOME_H_M.1)` dropped.
    #[test]
    fn a_dome_is_at_most_300_m_on_every_grid() {
        for cell_km in [0.1, KPC, 1.5625, 19.57] {
            let mut heights = Vec::new();
            for k in 0..24 {
                let (mut f, rain) = flat(0.5);
                let mut rows = vec![ed(EdificeKind::Strato, VolcanicSetting::Arc, 5_000.0, 40.0 + k as f64 * 0.7, 48.0, 30.0)];
                let which = LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap: false };
                assert_eq!(late_kinds(which, &mut rows, &mut f, GW, GH, SEA, &rain, None, cell_km, MPU, 2.0).domes, 1);
                let ground = (f.iter().copied().fold(f32::MIN, f32::max) as f64 - 0.5) * MPU;
                let row = rows[1].h * MPU;
                assert!(row <= 300.0 + 1e-6 && ground <= 300.1 && ground > 50.0, "{cell_km} km a cell: row {row}, ground {ground}");
                heights.push(row);
            }
            let (lo, hi) = heights.iter().fold((f64::MAX, 0.0f64), |(l, h), &v| (l.min(v), h.max(v)));
            if cell_km < 0.2 {
                assert!((100.0..150.0).contains(&lo) && hi > 250.0, "unwidened domes {lo} to {hi}");
            } else if cell_km > 1.0 {
                assert!((lo - 300.0).abs() < 1e-6, "a widened dome {lo}");
            }
        }
    }

    /// Protects CO-5: with `aged`, the same domes and maars stand at the same sites whatever the parent's age; an old
    /// parent's dome is lower and its maar shallower and without its ring, and a parent under 10 000 years gives the form the
    /// age-blind stamp gives, bit for bit. A parent without years is not weathered.
    /// MUTATION: `depth_n * w.crater` as `depth_n` leaves an old maar as deep as a new one.
    #[test]
    fn late_kinds_are_weathered_by_their_parent() {
        // 0.05 km a cell: a maar tens of cells across, so its floor and its ring are both resolved.
        const K: f64 = 0.05;
        for (kind, r) in [(EdificeKind::Strato, 30.0), (EdificeKind::Cinder, 12.0)] {
            let run = |years: Option<f64>, aged: bool| {
                let (mut f, rain) = flat(0.5);
                let mut rows = vec![PlacedEdifice { years, ..ed(kind, VolcanicSetting::Arc, 0.0, 48.0, 48.0, r) }];
                let which = LateKinds { dome: true, maar: true, maar_water: false, aged, wrap: false };
                late_kinds(which, &mut rows, &mut f, GW, GH, SEA, &rain, None, K, MPU, 2.0);
                assert_eq!(rows.len(), 2, "one dome or maar beside {kind:?}");
                (rows[1], f)
            };
            let span = |f: &[f32]| (f.iter().copied().fold(f32::MAX, f32::min) as f64 - 0.5, f.iter().copied().fold(f32::MIN, f32::max) as f64 - 0.5);
            let (young, fy) = run(Some(5_000.0), true);
            assert_eq!((young, &fy), (run(Some(5_000.0), false).0, &run(Some(5_000.0), false).1), "a young parent's form is the fresh one");
            let (old, fo) = run(Some(4.0e5), true);
            assert_eq!((old.cx, old.cy, old.r), (young.cx, young.cy, young.r), "age moved a site");
            let ((ly, hy), (lo, ho)) = (span(&fy), span(&fo));
            if kind == EdificeKind::Strato {
                assert!(ho < 0.95 * hy && ho > 0.5 * hy, "dome {ho} of {hy}");
                let raised = |f: &[f32]| f.iter().map(|&v| v as f64 - 0.5).sum::<f64>();
                assert!(raised(&fo) < 0.8 * raised(&fy), "its margin is still steep");
            } else {
                assert!(lo > 0.01 * ly && ho < 0.01 * hy, "maar floor {lo} of {ly}, ring {ho} of {hy}");
            }
            assert!(run(None, true).1 == run(None, false).1, "an unknown age was weathered");
        }
    }

    /// Protects NQ-6: on a planet every dome whose cone stands by the date line is sited (the edge refuses some of them on
    /// a map with edges), its row's centre is on the map, and its stamp stands whole across the seam: every raised cell is
    /// within the dome's radius the short way round. MUTATION: `column`'s wrap arm as `None` off the grid leaves half a dome.
    #[test]
    fn a_late_kind_crosses_a_planets_seam() {
        let (mut domes, mut across) = ([0usize; 2], 0usize);
        for k in 0..24 {
            for (n, wrap) in [false, true].into_iter().enumerate() {
                let cx = if k % 2 == 0 { 0.3 + k as f64 * 0.4 } else { GW as f64 - 1.2 - k as f64 * 0.4 };
                let (mut f, rain) = flat(0.5);
                let mut rows = vec![ed(EdificeKind::Strato, VolcanicSetting::Arc, 20_000.0, cx, 30.0 + k as f64, 14.0)];
                let which = LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap };
                domes[n] += late_kinds(which, &mut rows, &mut f, GW, GH, SEA, &rain, None, KPC, MPU, 2.0).domes;
                if !wrap {
                    continue;
                }
                let d = rows[1];
                assert!((0.0..GW as f64).contains(&d.cx), "the row's centre {} is off the map", d.cx);
                let up: Vec<(usize, usize)> = (0..GW * GH).filter(|&i| f[i] > 0.5).map(|i| (i % GW, i / GW)).collect();
                assert!(up.iter().all(|&(x, y)| apart(x as f64, y as f64, d.cx, d.cy, GW, true) <= d.r + 1e-9));
                // The disc's cells, counted the short way round: none missing (the margin itself adds nothing).
                let disc = (0..GW * GH).filter(|&i| apart((i % GW) as f64, (i / GW) as f64, d.cx, d.cy, GW, true) < d.r * 0.95).count();
                assert!(up.len() >= disc, "{} of {disc} cells raised", up.len());
                across += usize::from(up.iter().any(|&(x, _)| x < 8) && up.iter().any(|&(x, _)| x > GW - 8));
            }
        }
        assert_eq!(domes[1], 24, "a cone by the seam lost its dome");
        assert!(across > 0, "no dome crossed the seam: the fixture proves nothing");
        assert_eq!((column(-1, 96, true), column(96, 96, true), column(-1, 96, false), column(96, 96, false)), (Some(95), Some(0), None, None));
        assert_eq!(apart(1.0, 5.0, 95.0, 5.0, 96, true), 2.0);
    }

    /// Protects NQ-6 where the ground is read: on a planet a maar finds the river on the other side of the date line. Dry
    /// ground, cones on column 8 to 11 and a river 12 cells west of each, over the seam: every cone gets its maar within
    /// `MAAR_WATER_KM` of the river, the short way round, and none does on a map with edges, which has no water in reach. MUTATION: `nearest_water` told `false`
    /// for `wrap`; red.
    #[test]
    fn a_maar_finds_water_across_the_seam() {
        let dry = vec![0.1f32; GW * GH];
        let mut from_this_side = 0;
        for k in 0..12 {
            let cx = 8.2 + 0.3 * k as f64;
            let rx = (cx as usize + GW - 12) % GW;
            let chan: Vec<u8> = (0..GW * GH).map(|i| u8::from(i % GW == rx)).collect();
            let run = |wrap: bool| {
                let (mut f, _) = flat(0.5);
                let mut rows = vec![ed(EdificeKind::Cinder, VolcanicSetting::Rift, 3_000.0, cx, 48.0, 4.0)];
                let which = LateKinds { dome: false, maar: true, maar_water: true, aged: false, wrap };
                late_kinds(which, &mut rows, &mut f, GW, GH, SEA, &dry, Some(&chan), KPC, MPU, 2.0);
                rows.get(1).copied()
            };
            assert!(run(false).is_none(), "cone at {cx}: a map with edges has no water there");
            let m = run(true).unwrap_or_else(|| panic!("cone at {cx}: no maar"));
            let to_river = apart(m.cx, 0.0, rx as f64, 0.0, GW, true);
            assert!(to_river <= 7.68 + 1.0, "cone at {cx}: {to_river} cells from the river");
            from_this_side += usize::from(m.cx < 20.0);
        }
        assert!(from_this_side >= 3, "only {from_this_side} maars look across the seam: the fixture proves little");
    }

    /// Protects NQ-6 in the dome's pocket fill: a dome that walls a pocket off beside a planet's seam leaves no pond there. The
    /// valley of `a_dome_on_a_slope_leaves_no_pond_behind_it`, its slope measured from the dome the short way round, under cones
    /// placed all about the date line. MUTATION: `fill_new_pockets` told `false` for `wrap`; red.
    #[test]
    fn a_dome_by_the_seam_leaves_no_pond_behind_it() {
        let which = LateKinds { dome: true, maar: false, maar_water: false, aged: false, wrap: true };
        let mut by_seam = 0;
        for k in 0..24 {
            let cone = ed(EdificeKind::Strato, VolcanicSetting::Arc, 20_000.0, (84.0 + k as f64) % GW as f64, 48.0, 30.0);
            let (mut f0, rain) = flat(0.5);
            let mut r0 = vec![cone];
            late_kinds(which, &mut r0, &mut f0, GW, GH, SEA, &rain, None, KPC, MPU, 2.0);
            let (dx, dy) = (r0[1].cx, r0[1].cy);
            // How far east of the dome a cell lies, the short way: -48..48.
            let east = |x: usize| (x as f64 - dx + 1.5 * GW as f64).rem_euclid(GW as f64) - 0.5 * GW as f64;
            let mut f: Vec<f32> = (0..GW * GH).map(|i| (0.5 + 0.0008 * east(i % GW) + 0.002 * ((i / GW) as f64 - dy).abs()) as f32).collect();
            let mut rows = vec![cone];
            assert!(late_kinds(which, &mut rows, &mut f, GW, GH, SEA, &rain, None, KPC, MPU, 2.0).pocket_cells > 0, "cone {k}: no pocket");
            by_seam += usize::from(east(0).abs() < rows[1].r + 4.0);
            for y in 1..GH - 1 {
                for x in (0..GW).filter(|&x| east(x).abs() < 40.0) {
                    let (v, west, next) = (f[y * GW + x], f[y * GW + (x + GW - 1) % GW], f[y * GW + (x + 1) % GW]);
                    assert!(!(v < west && v < next && v < f[(y - 1) * GW + x] && v < f[(y + 1) * GW + x]), "cone {k}: pit at {x},{y}");
                }
            }
        }
        assert!(by_seam >= 3, "only {by_seam} domes stand by the seam");
    }

    /// Protects CO-3 on the supervolcano: at the age its constants describe (631 000 years) its floor stays where the
    /// age-blind stamp puts it and only its wall is worn back; a far older one is shallower too. MUTATION: `left` as `crisp`
    /// takes 44 % off the floor at 631 000 years; `* fade * crisp` without `* crisp` keeps the scallops as sharp as new.
    #[test]
    fn a_supervolcanos_rim_is_worn_and_its_filled_depth_is_not_counted_twice() {
        const N: usize = 200;
        let s = SuperSite { cx: 100.0, cy: 100.0, a: 40.0, b: 21.2, angle: 0.0, by_rule: true, parent: None };
        let stamp = |years: Option<f64>| {
            let (mut f, mut vf) = (vec![0.6f32; N * N], vec![0f32; N * N]);
            stamp_supervolcano(&mut f, &mut vf, N, N, &s, MPU, 2.0, false, years, false);
            // The centre (between the resurgent domes) and a cell on the inner wall (q 0.8, across the long axis).
            (f[100 * N + 100] as f64, f[117 * N + 100] as f64, f)
        };
        let (c0, w0, _) = stamp(None);
        let (c1, w1, _) = stamp(Some(631_000.0));
        let (c2, _, _) = stamp(Some(3.0e6));
        assert!((c1 - c0).abs() < 1e-6, "floor {c1} against {c0}");
        assert!(w1 > w0 + 5.0 / MPU, "the wall's foot is no higher: {w1} against {w0}");
        assert!(c2 > c0 + 100.0 / MPU, "an older caldera is as deep");
        assert_eq!(super_years(&[], &s), 631_000.0);
        // The scalloped outline softens too. Outside the rim only the scallops tell the two stamps apart, by the push times how
        // crisp the rim still is: exp(-0.621 / 1.1) = 0.569 of it at 631 000 years.
        let bites = |years: Option<f64>| -> f64 {
            let [a, b] = [false, true].map(|scalloped| {
                let (mut f, mut vf) = (vec![0.6f32; N * N], vec![0f32; N * N]);
                stamp_supervolcano(&mut f, &mut vf, N, N, &s, MPU, 2.0, scalloped, years, false);
                f
            });
            let outside = |i: usize| (((i % N) as f64 - 100.0) / 40.0).hypot(((i / N) as f64 - 100.0) / 21.2) > 1.2;
            (0..N * N).filter(|&i| outside(i)).map(|i| f64::from((a[i] - b[i]).abs())).sum()
        };
        let share = bites(Some(631_000.0)) / bites(None);
        assert!((share - 0.569).abs() < 0.03, "the scallops keep {share} of their bite");
    }

    /// Protects CO-3 on a caldera: re-profiled with `aged`, an old cone's caldera is the one the aged stamp would have made
    /// (so the difference added is the stamp's own), and is shallower than a 10 000-year one's.
    /// Its resurgent dome is buried with the floor it stands on.
    /// MUTATIONS: `aged` not passed to the old profile (`shape(old_s, ..)` built with `Edifice::new`); `dome_h` without `* open`.
    #[test]
    fn an_old_caldera_is_the_aged_stamps() {
        let depth = |years: f64| {
            let (f, rim) = crater_of(30.0, KPC);
            let w = |c: bool| volcano_age::weathering(EdificeKind::Strato, c, years);
            let row = PlacedEdifice { h: 0.4 * w(false).height, crater: Some((f, rim)), ..ed(EdificeKind::Strato, VolcanicSetting::Arc, years, 48.0, 48.0, 30.0) };
            let build = |s: crate::EdificeShape, c: bool| Edifice::aged(s, EdificeKind::Strato, w(c), row.h, row.r, row.cx, row.cy);
            let at = |e: &Edifice, x: usize, y: usize| {
                let (dx, dy) = (x as f64 - 48.0, y as f64 - 48.0);
                let t = dx.hypot(dy) / 30.0;
                if t <= 1.0 { e.add_at(t, js_atan2(dy, dx), x as f64, y as f64) } else { 0.0 }
            };
            let (was, want) = (build(stamped_shape(&row).unwrap(), false), build(edifice_shape(EdificeKind::Strato), true));
            let mut field: Vec<f32> = (0..GW * GH).map(|i| (0.3 + at(&was, i % GW, i / GW)) as f32).collect();
            let mut rows = vec![row];
            assert_eq!(reprofile_calderas(GW, GH, &mut field, &mut rows, KPC, 2.0, true, false, None).calderas, 1);
            for (i, &h) in field.iter().enumerate() {
                let (x, y) = (i % GW, i / GW);
                // Off the resurgent dome (0.6 of the floor's 0.11): the aged caldera exactly.
                if (x as f64 - 48.0).hypot(y as f64 - 48.0) / 30.0 >= 0.066 {
                    assert!((h as f64 - 0.3 - at(&want, x, y)).abs() < 1e-5, "cell {x},{y} at {years}");
                }
            }
            // Rim ground over the floor's edge (t 0.1: inside the floor, off the dome), over the fresh summit height; and the
            // resurgent dome's height at the middle of the floor, over the same.
            let dome = f64::from(field[48 * GW + 48]) - 0.3 - at(&want, 48, 48);
            ((want.add_at(0.24, 0.0, 55.2, 48.0) - want.add_at(0.1, 0.0, 51.0, 48.0)) / want.h, dome / want.h)
        };
        let ((young, dome0), (old, dome1)) = (depth(10_000.0), depth(6.0e5));
        // The caldera's own law, 1.1 Myr: exp(-0.59 / 1.1) = 0.585 of the dome still stands clear of the fill.
        assert!(dome0 > 0.05 && (dome1 / dome0 - 0.585).abs() < 0.002, "the resurgent dome: {dome1} of {dome0}");
        assert!((young - 0.35).abs() < 0.01, "{young}");
        assert!(old < 0.65 * young && old > 0.3 * young, "{old} of {young}");
    }

    /// Protects: the dry-crater exclusion: Ruling CX item 6 dries an active
    /// cone's pooled crater, but never an active maar's (a phreatomagmatic
    /// pit holds groundwater, not magma). Control: the same pit under an
    /// active scoria cone is dried.
    #[test]
    fn an_active_maar_keeps_its_water() {
        let mut f = vec![0.5f32; GW * GH];
        for y in 46..=50 {
            for x in 46..=50 {
                f[y * GW + x] = 0.48;
            }
        }
        let maar = PlacedEdifice { crater: Some((0.3 / MAAR_OUTER, 1.0 / MAAR_OUTER)), ..ed(EdificeKind::Maar, VolcanicSetting::Rift, 20.0, 48.0, 48.0, 6.0) };
        let mut fm = f.clone();
        let r = crate::edifice_pits::dry_active_craters(GW, GH, false, false, &mut fm, SEA, None, false, &[maar]);
        assert_eq!((r.craters, fm == f), (0, true), "an active maar is not dried");
        let cone = ed(EdificeKind::Cinder, VolcanicSetting::Rift, 20.0, 48.0, 48.0, 6.0);
        let mut fc = f.clone();
        crate::edifice_pits::dry_active_craters(GW, GH, false, false, &mut fc, SEA, None, false, &[cone]);
        assert_ne!(fc, f, "control: an active cone's pit is dried");
    }

    /// Protects: the owner rule for VA-6 rows: a dome on its parent's flank
    /// owns its whole disc (it was stamped on top), out to its rim, while the
    /// parent keeps everything else; a table without VA-6 rows answers by
    /// `(1 - t)(1 - age)` exactly (a literal case).
    #[test]
    fn a_dome_owns_its_whole_disc_over_its_parent() {
        use crate::volcano_attr::{owner_value, VolcanoIndex};
        let parent = ed(EdificeKind::Strato, VolcanicSetting::Arc, 20_000.0, 48.0, 48.0, 30.0);
        let dome = PlacedEdifice { cx: 60.0, cy: 48.0, r: 2.0, ..ed(EdificeKind::Dome, VolcanicSetting::Arc, 20_000.0, 0.0, 0.0, 2.0) };
        let idx = VolcanoIndex::new(&[parent, dome], GW, GH);
        assert_eq!(idx.winner_at(60.0, 48.0).map(|h| h.index), Some(1));
        assert_eq!(idx.winner_at(61.9, 48.0).map(|h| h.index), Some(1), "out to the dome's rim");
        assert_eq!(idx.winner_at(62.5, 48.0).map(|h| h.index), Some(0), "past it, the parent");
        assert!((owner_value(&parent, 0.5) - 0.45).abs() < 1e-12, "(1 - 0.5)(1 - 0.1)");
    }

    /// Protects: Ruling DJ item 2's relaxed maar site: a scoria cone whose
    /// maar crater sits clear of a river but whose tuff ring would cross it
    /// is admitted now (the whole-ring rule refused it), the river cells are
    /// never raised by the ring, and a river through the crater itself still
    /// refuses the site.
    #[test]
    fn a_maar_needs_only_its_crater_clear_and_never_dams_a_river() {
        // 0.1 km a cell, so the tuff ring is several cells wide (at the
        // census grid's 0.39 km it is under one cell and rounding hides it).
        const K: f64 = 0.1;
        let cone = ed(EdificeKind::Cinder, VolcanicSetting::Rift, 3_000.0, 48.0, 48.0, 8.0);
        // Where the maar goes on open ground, and its crater radius.
        let (mut f0, rain) = flat(0.5);
        let mut r0 = vec![cone];
        late_kinds(LateKinds { dome: false, maar: true, maar_water: false, aged: false, wrap: false }, &mut r0, &mut f0, GW, GH, SEA, &rain, None, K, MPU, 2.0);
        let m = r0[1];
        let crater_r = m.r / 1.6;
        // A one-cell river column outside the crater, inside the ring.
        let rx = (m.cx + crater_r + 0.5 * (m.r - crater_r)).round() as usize;
        assert!((rx as f64 - m.cx) > crater_r + 1.0 && (rx as f64 - m.cx) < m.r - 1.0, "the river column lies on the ring: {rx} against {} / {crater_r} / {}", m.cx, m.r);
        let mut chan = vec![0u8; GW * GH];
        for y in 0..GH {
            chan[y * GW + rx] = 1;
        }
        let (mut f, _) = flat(0.5);
        let mut rows = vec![cone];
        let rep = late_kinds(LateKinds { dome: false, maar: true, maar_water: false, aged: false, wrap: false }, &mut rows, &mut f, GW, GH, SEA, &rain, Some(&chan), K, MPU, 2.0);
        assert_eq!(rep.maars, 1, "a river across the ring no longer refuses the site");
        assert_eq!((rows[1].cx, rows[1].cy), (m.cx, m.cy), "the same site as on open ground");
        for y in 0..GH {
            assert_eq!(f[y * GW + rx], 0.5, "river cell {rx},{y} raised");
        }
        // The ring does rise beside the river (the control).
        assert!(f.iter().any(|&v| v > 0.5), "the ring is stamped elsewhere");
        // A river through the crater's centre refuses every bearing whose
        // crater it crosses; with a river under every cell, none admits.
        let all = vec![1u8; GW * GH];
        let (mut fa, _) = flat(0.5);
        let mut ra = vec![cone];
        let repa = late_kinds(LateKinds { dome: false, maar: true, maar_water: false, aged: false, wrap: false }, &mut ra, &mut fa, GW, GH, SEA, &rain, Some(&all), K, MPU, 2.0);
        assert_eq!((repa.maars, repa.refused_site), (0, 1));
    }

    /// Protects: the "Volcano leftovers" maar rule (`maar_water`): on dry
    /// ground far from the sea a scoria cone gets no maar from the
    /// eight-bearing rule (`refused_dry`), and none from the water rule while
    /// no water is in reach (dry stays dry: density comes from the setting,
    /// not from a dropped refusal); with a one-cell river 4.7 km east of the
    /// cone (12 cells, inside no crater) the water rule places one maar, on
    /// the river's side, its crater clear of the river and its centre within
    /// `MAAR_WATER_KM` (3 km, 7.68 cells) of it. On wet ground, where both
    /// rules place one, the water rule's site is no farther from the river.
    #[test]
    fn a_maar_is_sited_by_water_and_dry_ground_stays_dry() {
        let cone = ed(EdificeKind::Cinder, VolcanicSetting::Rift, 3_000.0, 48.0, 48.0, 4.0);
        let dry = vec![0.1f32; GW * GH];
        let rx = 60usize;
        let mut chan = vec![0u8; GW * GH];
        for y in 0..GH {
            chan[y * GW + rx] = 1;
        }
        let run = |water: bool, rain: &[f32], ch: Option<&[u8]>| {
            let (mut f, _) = flat(0.5);
            let mut rows = vec![cone];
            let rep = late_kinds(LateKinds { dome: false, maar: true, maar_water: water, aged: false, wrap: false }, &mut rows, &mut f, GW, GH, SEA, rain, ch, KPC, MPU, 2.0);
            (rep, rows.get(1).copied(), f)
        };
        let (old, _, _) = run(false, &dry, Some(&chan));
        assert_eq!((old.maars, old.refused_dry), (0, 1), "the eight-bearing rule: dry ground, the river ignored");
        let (none, _, f_none) = run(true, &dry, None);
        assert_eq!((none.maars, none.refused_dry), (0, 1), "no water in reach: still no maar");
        assert!(f_none.iter().all(|&v| v == 0.5));
        let (rep, m, f) = run(true, &dry, Some(&chan));
        assert_eq!(rep.maars, 1);
        let m = m.expect("a maar row");
        assert!(m.cx > 48.0, "on the river's side: {}", m.cx);
        let crater_r = m.r / MAAR_OUTER;
        assert!((rx as f64 - m.cx).abs() > crater_r, "the crater stays off the river: {} vs {crater_r}", m.cx);
        assert!((rx as f64 - m.cx).abs() <= 7.68 + 1.0, "within 3 km of the river: {}", m.cx);
        for y in 0..GH {
            assert_eq!(f[y * GW + rx], 0.5, "river cell {rx},{y} moved");
        }
        let (_, flat_rain) = flat(0.5);
        let (_, mo, _) = run(false, &flat_rain, Some(&chan));
        let (_, mn, _) = run(true, &flat_rain, Some(&chan));
        let (mo, mn) = (mo.expect("old rule places one on wet ground"), mn.expect("new rule too"));
        assert!((rx as f64 - mn.cx).abs() <= (rx as f64 - mo.cx).abs(), "water rule {} vs eight-bearing {}", mn.cx, mo.cx);
        assert!((rx as f64 - mn.cx).abs() <= 7.68 + 1.0, "on wet ground too the site nearest the river is kept: {}", mn.cx);
    }

    /// Protects: the "Volcano leftovers" caldera rim (`scalloped`): on flat
    /// ground (0.6) with a 60 x 31.8-cell caldera, the basin (cells below
    /// the old ground) ends on an exact ellipse without it -- every basin
    /// edge cell at normalised radius 0.90-0.95 (the wall's smoothstep
    /// crosses the old ground at 0.942; a cell inside it is up to one cell,
    /// 0.031 of the semi-minor axis, short) -- and on a scalloped rim with
    /// it: edge cells reach past 1.0 (the bites, up to 0.15) and spread over
    /// more than 0.12 of the radius (bites out, roughness in). Nothing past 2.2 radii moves in either, and
    /// at 2.15-2.2 the two stamps differ by under 2 m (the push fades out at
    /// the apron's edge, so the stamp ends without a step).
    #[test]
    fn a_scalloped_caldera_departs_from_the_ellipse_and_ends_at_the_apron() {
        const N: usize = 400;
        let s = SuperSite { cx: 200.0, cy: 200.0, a: 60.0, b: 31.8, angle: 0.3, by_rule: true, parent: None };
        let stamp = |sc: bool| {
            let mut f = vec![0.6f32; N * N];
            let mut vf = vec![0.0f32; N * N];
            stamp_supervolcano(&mut f, &mut vf, N, N, &s, MPU, 2.0, sc, None, false);
            f
        };
        let (plain, sc) = (stamp(false), stamp(true));
        let q = |x: usize, y: usize| {
            let (dx, dy) = (x as f64 - s.cx, y as f64 - s.cy);
            let (u, v) = (dx * s.angle.cos() + dy * s.angle.sin(), -dx * s.angle.sin() + dy * s.angle.cos());
            ((u / s.a).powi(2) + (v / s.b).powi(2)).sqrt()
        };
        let edge_q = |f: &[f32]| {
            let mut out = Vec::new();
            for y in 1..N - 1 {
                for x in 1..N - 1 {
                    let i = y * N + x;
                    let basin = |j: usize| f[j] < 0.6;
                    if basin(i) && !(basin(i - 1) && basin(i + 1) && basin(i - N) && basin(i + N)) {
                        out.push(q(x, y));
                    }
                }
            }
            out
        };
        let (ep, es) = (edge_q(&plain), edge_q(&sc));
        assert!(!ep.is_empty() && !es.is_empty());
        assert!(ep.iter().all(|&v| (0.90..=0.95).contains(&v)), "the plain rim is the ellipse: {:?}", ep.iter().fold((f64::MAX, f64::MIN), |a, &v| (a.0.min(v), a.1.max(v))));
        assert!(es.iter().any(|&v| v > 1.0), "a scallop bites past the ellipse");
        let spread = es.iter().fold(f64::MIN, |a, &v| a.max(v)) - es.iter().fold(f64::MAX, |a, &v| a.min(v));
        assert!(spread > 0.12, "the scalloped rim's edge spreads over {spread:.3} of the radius");
        for y in 0..N {
            for x in 0..N {
                let (i, qq) = (y * N + x, q(x, y));
                if qq > SUPER_APRON_OUT {
                    assert!(plain[i] == 0.6 && sc[i] == 0.6, "moved past the apron at {x},{y}");
                } else if qq > 2.15 {
                    assert!(((sc[i] - plain[i]) as f64 * MPU).abs() < 2.0, "a step at the apron's edge at {x},{y}: {} m", (sc[i] - plain[i]) as f64 * MPU);
                }
            }
        }
    }

    /// Protects: `rim_push`'s roughness term: around the rim (720 bearings at
    /// the ellipse) the push dips below zero somewhere -- only the roughness
    /// can, the bites are never negative -- and never below `-RIM_ROUGH`
    /// (0.04, a literal), so the divided radius stays monotonic.
    #[test]
    fn the_rim_roughness_pulls_in_as_well_as_out() {
        let s = SuperSite { cx: 200.0, cy: 200.0, a: 60.0, b: 31.8, angle: 0.3, by_rule: true, parent: None };
        let pushes: Vec<f64> = (0..720)
            .map(|k| {
                let th = k as f64 * std::f64::consts::TAU / 720.0;
                let (u, v) = (th.cos() * s.a, th.sin() * s.b);
                let (x, y) = (s.cx + u * s.angle.cos() - v * s.angle.sin(), s.cy + u * s.angle.sin() + v * s.angle.cos());
                rim_push(&s, u, v, x, y)
            })
            .collect();
        let lo = pushes.iter().fold(f64::MAX, |a, &v| a.min(v));
        assert!(lo < -0.002, "the roughness never pulls the rim in: min push {lo}");
        assert!(lo >= -0.04, "below -RIM_ROUGH: {lo}");
    }

    /// A drift of 0 radians: the long axis along +x.
    fn no_drift(_: f64, _: f64) -> f64 {
        0.0
    }

    /// Protects: the supervolcano rule (Ruling DJ item 3): of two hotspot
    /// edifices on continental crust, the YOUNGER is chosen and named as the
    /// parent; one on oceanic crust or with its apron off the land is never
    /// chosen; with none on a continent there is no supervolcano. Semi-major
    /// axis inside the cited 20-42 km (literals).
    #[test]
    fn the_supervolcano_sits_on_the_youngest_continental_hotspot() {
        // Grid side for the supervolcano test: the semi-major axis must fit (the cited 20-42 km is 50 to 100 cells at 0.39 km per cell), so the grid is much larger than the other tests'.
        const N: usize = 1200;
        let land = vec![0.6f32; N * N];
        let crust = vec![1.0f32; N * N];
        let old = ed(EdificeKind::Shield, VolcanicSetting::Hotspot, 900_000.0, 600.0, 600.0, 20.0);
        let young = ed(EdificeKind::Shield, VolcanicSetting::Hotspot, 2_000.0, 610.0, 590.0, 20.0);
        let arc = ed(EdificeKind::Strato, VolcanicSetting::Arc, 10.0, 600.0, 600.0, 20.0);
        let rows = vec![arc, old, young];
        let s = supervolcano_site(&rows, &land, &crust, N, N, SEA, KPC, &no_drift, false).expect("a continental hotspot");
        assert_eq!(s.parent, Some(2), "the youngest hotspot edifice");
        assert!(s.by_rule);
        let a_km = s.a * KPC;
        assert!((20.0..=42.0).contains(&a_km), "semi-major {a_km} km");
        assert!((s.b / s.a - 0.53).abs() < 1e-12, "Yellowstone's aspect");
        // Oceanic crust under every hotspot: none.
        let ocean_crust = vec![-1.0f32; N * N];
        assert_eq!(supervolcano_site(&rows, &land, &ocean_crust, N, N, SEA, KPC, &no_drift, false), None);
        // The sea 30 cells (12 km) east of the young one: its apron is not on
        // land, so it is refused.
        let mut coast = land.clone();
        for y in 0..N {
            for x in 640..N {
                coast[y * N + x] = 0.3;
            }
        }
        let s2 = supervolcano_site(&rows, &coast, &crust, N, N, SEA, KPC, &no_drift, false);
        assert!(s2.is_none_or(|s| s.parent != Some(2)), "an apron reaching the sea is refused");
    }

    /// Protects: the supervolcano's row (Ruling DJ item 3): the parent row is
    /// replaced in place (no other row and no index moves), as kind
    /// `Supervolcano`, the apron's reach as its radius (2.2 semi-major axes),
    /// the caldera rim and wall in `crater`, and at least 631 000 years --
    /// extinct, so never an active vent -- while an older parent keeps its
    /// years. The field is not touched (the function takes none).
    #[test]
    fn the_supervolcano_row_replaces_its_parent_as_an_old_quiet_caldera() {
        let a = ed(EdificeKind::Strato, VolcanicSetting::Arc, 300.0, 10.0, 10.0, 8.0);
        let parent = ed(EdificeKind::Shield, VolcanicSetting::Hotspot, 20.0, 200.0, 200.0, 30.0);
        let mut rows = vec![a, parent];
        let s = SuperSite { cx: 200.0, cy: 200.0, a: 80.0, b: 42.4, angle: 0.0, by_rule: true, parent: Some(1) };
        record_supervolcano(&mut rows, &s, MPU);
        assert_eq!(rows.len(), 2);
        assert_eq!(rows[0], a, "another row is untouched");
        let r = rows[1];
        assert_eq!(r.kind, Some(EdificeKind::Supervolcano));
        assert!((r.r - 176.0).abs() < 1e-9, "2.2 x 80 cells");
        assert_eq!(r.years, Some(631_000.0));
        assert_eq!(crate::volcano_attr::activity(&r), Activity::Extinct);
        let (fl, rim) = r.crater.unwrap();
        assert!((rim - 1.0 / 2.2).abs() < 1e-12 && (fl - 0.85 / 2.2).abs() < 1e-12);
        assert_eq!(r.age, parent.age, "the parent's draw is kept");
        // An older parent keeps its own years.
        let mut rows2 = vec![a, ed(EdificeKind::Shield, VolcanicSetting::Hotspot, 2.0e6, 200.0, 200.0, 30.0)];
        record_supervolcano(&mut rows2, &s, MPU);
        assert_eq!(rows2[1].years, Some(2.0e6));
        // It owns its whole disc over its old parent's neighbours.
        assert!(crate::volcano_attr::owner_value(&r, 0.99) > 1.0);
    }

    /// Protects: the flood basalt (Ruling DJ item 4): the row goes to the
    /// OLDEST continental hotspot edifice with a stamped morphology, sized
    /// for 100 000 km^2 (radius sqrt(1e5 / pi) km, a literal 178.4 km) or
    /// 0.45 of the map's short side, at least 10^6.5 years old (extinct),
    /// with no relief recorded; none without a continental hotspot; and a
    /// stamped cone on the province still owns its own disc.
    #[test]
    fn the_flood_basalt_is_a_row_at_the_oldest_continental_hotspot() {
        // Grid side for this test; see the supervolcano test above.
        const N: usize = 1200;
        let land = vec![0.6f32; N * N];
        let crust = vec![1.0f32; N * N];
        let young = ed(EdificeKind::Shield, VolcanicSetting::Hotspot, 2_000.0, 600.0, 600.0, 20.0);
        let old = ed(EdificeKind::Shield, VolcanicSetting::Hotspot, 900_000.0, 500.0, 600.0, 20.0);
        let sv = PlacedEdifice { kind: Some(EdificeKind::Supervolcano), years: Some(5.0e6), ..old };
        let rows = vec![young, old, sv];
        let r = flood_basalt_row(&rows, &land, &crust, N, N, SEA, KPC).expect("a continental hotspot");
        assert_eq!(r.kind, Some(EdificeKind::FloodBasalt));
        assert_eq!((r.cx, r.cy), (500.0, 600.0), "the oldest stamped one, not the supervolcano row");
        assert!((r.r * KPC - 178.412_411_615_277_1).abs() < 1e-6, "radius {} km", r.r * KPC);
        assert!((r.years.unwrap() - 3_162_277.660_168_379).abs() < 1e-3);
        assert_eq!(crate::volcano_attr::activity(&r), Activity::Extinct);
        assert_eq!((r.h, r.crater), (0.0, None));
        assert_eq!(crate::volcano_attr::summit_zone_t(&r), None, "a plateau has no summit zone");
        // A small map caps the radius at 0.45 of its short side (literal).
        let (sw, sh) = (300usize, 200usize);
        let small = flood_basalt_row(&[PlacedEdifice { cx: 100.0, cy: 100.0, ..old }], &vec![0.6; sw * sh], &vec![1.0; sw * sh], sw, sh, SEA, KPC).unwrap();
        assert!((small.r - 90.0).abs() < 1e-9);
        assert_eq!(flood_basalt_row(&rows, &land, &vec![-1.0f32; N * N], N, N, SEA, KPC), None);
        // Ownership: the cone on the province owns its centre and nearly all
        // its disc; the province owns the ground off the cone.
        let idx = crate::volcano_attr::VolcanoIndex::new(&[young, r], N, N);
        assert_eq!(idx.winner_at(600.0, 600.0).map(|h| h.index), Some(0));
        assert_eq!(idx.winner_at(615.0, 600.0).map(|h| h.index), Some(0), "three quarters out on the cone");
        assert_eq!(idx.winner_at(650.0, 600.0).map(|h| h.index), Some(1), "off the cone, the province");
    }
}
