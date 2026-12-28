//! **Volcano flank-pit fill** (owner Ruling CO, 2026-10-18; measured as
//! variant (c-late) in `EDIFICE_AND_STREAKS_2026-10-18.md` at the repository
//! root): after every generation stage, fill the small closed hollows left on
//! the flanks of the morphological volcano edifices, so a gully end drains to
//! the flank base instead of holding a 1-3-cell pond.
//!
//! # Why
//!
//! The morphological edifice (`DECISIONS.md` §7l-ii, `crate::EdificeModel`)
//! cuts radial gullies whose depth envelope `4u(1-u)` shallows faster than a
//! concave cone falls on the lower flank, so a gully floor rises again toward
//! the toe and leaves a closed hollow. Measured on five 800 km app worlds:
//! about 600 such hollows per world, median depth about 3 m, of which RV-1's
//! water-body classifier pooled a median 41 (5-170) into 1-3-cell lakes. With
//! this fill on: 10 (0-11), and outlets agree within five cells on 99.93 % of
//! land. Erosion and the carve re-cut hollows a stamp-time fill removes, which
//! is why this runs on the **final** field.
//!
//! The root cause (a gully depth that is not capped by the cone's own fall) is
//! a design row in `OUTSTANDING_WORK.md` ("type-dependent gully spacing and
//! gully depth capped by the cone"); this fill is the measured fix until then.
//!
//! # What it reads, and why only that
//!
//! Only `volcanic_field`, which the stamps write as
//! `max over edifices of (1 - t)(1 - age)`, a cone per edifice. The stamps'
//! own per-edifice records are gone by the end of generation, so
//! [`EdificeFrame::from_volcanic_field`] recovers each edifice's centre and
//! radius from that cone, and [`flank_mask_from_volcanic_field`] marks its
//! flank and its summit. The deep-zoom tile furrows
//! (`crate::edifice_furrows`) read the same frame.
//!
//! # What it must never do
//!
//! - Lower a cell, or touch a cell that is not on an edifice flank.
//! - Fill a caldera or summit depression: those are real closed basins.
//! - Run on the parity path: `cartalith_engine` calls it only under
//!   `VolcanismParams::fill_edifice_pits`, which is `false` in
//!   `WorldParams::defaults` (and the morphological edifice it fills is off
//!   there too).

use cartalith_jsmath::js_hypot;
use std::cmp::Reverse;
use std::collections::{BTreeMap, BinaryHeap};

/// One edifice as recovered from `volcanic_field`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RecoveredEdifice {
    /// Centre, in coarse cells (the cone's peak cell).
    pub cx: f64,
    pub cy: f64,
    /// Radius in cells: the median of `d / (1 - v / v_peak)` over the
    /// edifice's own cells at `0.2 <= t <= 0.9`.
    pub r: f64,
    /// Noise salt, from the centre cell (deterministic, not an RNG draw);
    /// read only by `crate::edifice_furrows`.
    pub salt: i32,
    /// The deep-zoom furrows' depth over the age-blind law's; read only by
    /// `crate::edifice_furrows`. 1 as recovered (the mark holds no years);
    /// [`EdificeFrame::with_ages`] sets it from the volcano table.
    pub furrows: f64,
}

/// Per coarse cell, which recovered edifice owns it.
#[derive(Clone, Debug)]
pub struct EdificeFrame {
    pub gw: usize,
    pub gh: usize,
    /// The frame goes round a planet: an edifice over the date line is one ([`Self::from_volcanic_field`]).
    pub wrap: bool,
    pub edifices: Vec<RecoveredEdifice>,
    /// Index into `edifices`, or [`EdificeFrame::NONE`].
    pub owner: Vec<u32>,
}

/// How far, in cells, a recovered centre may lie from its row's: the frame's
/// centre is the mark's peak cell, at most `sqrt(2) / 2` from the row's
/// fractional centre, so 1.5 leaves a cell to spare for a peak an overlapping
/// edifice shifted. A labelled judgement.
const AGE_MATCH_CELLS: f64 = 1.5;

/// `x` as a place at `from` sees it: with `wrap`, a planet `gw` cells round, by the nearer way.
fn seen_from(from: f64, x: f64, gw: usize, wrap: bool) -> f64 {
    if wrap { crate::volcano_attr::beside(x, from, gw) } else { x }
}

impl EdificeFrame {
    /// No edifice owns this cell. Not an index.
    pub const NONE: u32 = u32::MAX;

    /// Recover the edifices from the stamp's `volcanic_field` (see the module
    /// doc). Each cell with `v > 0` climbs its steepest 8-neighbour ascent to
    /// a local maximum, which is its edifice's centre: inside one edifice's
    /// winning region the field is that edifice's cone, strictly increasing
    /// toward its centre. An edifice whose radius cannot be recovered (fewer
    /// than three cells in the radius band) is dropped and its cells are
    /// owned by nothing -- no stand-in radius.
    ///
    /// `wrap` (OG-11b, `WorldParams::seam_fit`; a planet whose stamps went on over the date line): the ascent goes on over it
    /// too. Without it the far half of such an edifice climbs to the map's edge and is recovered as a second volcano that
    /// stands there. Must be `false` for a planet stamped without the switch, where nothing stands over the line.
    pub fn from_volcanic_field(v: &[f32], gw: usize, gh: usize, wrap: bool) -> Self {
        let n = gw * gh;
        assert!(v.len() >= n, "EdificeFrame: short volcanic_field");
        // "Not yet assigned" in the peak-of table, kept distinct from `NONE` (`u32::MAX`, a cell with no edifice), so a cell already resolved to "no edifice" is not walked up the gradient again.
        const UNSET: u32 = u32::MAX - 1;
        let mut peak_of = vec![UNSET; n];
        let mut path = Vec::new();
        for s in 0..n {
            if v[s] <= 0.0 {
                peak_of[s] = EdificeFrame::NONE;
                continue;
            }
            if peak_of[s] != UNSET {
                continue;
            }
            path.clear();
            let mut c = s;
            let top = loop {
                if peak_of[c] != UNSET {
                    break peak_of[c];
                }
                path.push(c);
                let (x, y) = ((c % gw) as i64, (c / gw) as i64);
                let mut best = (v[c], c);
                for dy in -1i64..=1 {
                    for dx in -1i64..=1 {
                        let yy = y + dy;
                        let Some(xx) = crate::volcano_kinds::column(x + dx, gw, wrap) else { continue };
                        if (dx, dy) == (0, 0) || yy < 0 || yy as usize >= gh {
                            continue;
                        }
                        let j = yy as usize * gw + xx;
                        if v[j] > best.0 {
                            best = (v[j], j);
                        }
                    }
                }
                if best.1 == c {
                    break c as u32;
                }
                c = best.1;
            };
            for &q in &path {
                peak_of[q] = top;
            }
        }
        // Radius per peak: median of the per-cell estimates in the band.
        let mut est: BTreeMap<u32, Vec<f64>> = BTreeMap::new();
        for i in 0..n {
            let p = peak_of[i];
            if p == EdificeFrame::NONE {
                continue;
            }
            let vp = v[p as usize] as f64;
            let t = 1.0 - v[i] as f64 / vp;
            if (0.2..=0.9).contains(&t) {
                let (px, py) = ((p as usize % gw) as f64, (p as usize / gw) as f64);
                let d = js_hypot(seen_from(px, (i % gw) as f64, gw, wrap) - px, (i / gw) as f64 - py);
                est.entry(p).or_default().push(d / t);
            }
        }
        let mut index: BTreeMap<u32, u32> = BTreeMap::new();
        let mut edifices = Vec::new();
        for (p, mut e) in est {
            if e.len() < 3 {
                continue;
            }
            e.sort_by(|a, b| a.total_cmp(b));
            let r = e[e.len() / 2];
            let (cx, cy) = ((p as usize % gw) as f64, (p as usize / gw) as f64);
            index.insert(p, edifices.len() as u32);
            edifices.push(RecoveredEdifice { cx, cy, r, salt: (p as i32).wrapping_mul(2_654_435_761u32 as i32) ^ 0x5eed, furrows: 1.0 });
        }
        let owner = peak_of.iter().map(|p| index.get(p).copied().unwrap_or(EdificeFrame::NONE)).collect();
        EdificeFrame { gw, gh, wrap, edifices, owner }
    }

    /// This frame with each edifice's furrows as deep as its own years cut
    /// them (`crate::volcano_age`, C-5, CO-1), the gully share the stamp on the
    /// ground carries, so x16 and x64 show the volcano x1 shows. `rows` is the
    /// world's volcano table. For a world generated with
    /// `VolcanismParams::age_weathering` only: on any other the ground is
    /// age-blind and so must the furrows be.
    ///
    /// An edifice takes the row whose centre is nearest its own, within
    /// [`AGE_MATCH_CELLS`]; one with no such row, or whose row records no years,
    /// keeps the age-blind depth (an unknown age is never guessed). Domes and
    /// maars carry no mark of their own, so their rows are not candidates.
    pub fn with_ages(mut self, rows: &[crate::PlacedEdifice]) -> Self {
        use crate::EdificeKind::{Dome, FloodBasalt, Maar};
        for e in &mut self.edifices {
            let near = rows
                .iter()
                .filter(|p| !matches!(p.kind, Some(Dome | Maar | FloodBasalt)))
                .map(|p| (js_hypot(seen_from(e.cx, p.cx, self.gw, self.wrap) - e.cx, p.cy - e.cy), p))
                .filter(|(d, _)| *d <= AGE_MATCH_CELLS)
                .min_by(|a, b| a.0.total_cmp(&b.0));
            if let Some(w) = near.and_then(|(_, p)| crate::volcano_age::weathering_of(p)) {
                e.furrows = w.gully;
            }
        }
        self
    }

    /// `x` as `e` sees it: with [`Self::wrap`] by the nearer way round.
    pub fn seen_from(&self, e: &RecoveredEdifice, x: f64) -> f64 {
        seen_from(e.cx, x, self.gw, self.wrap)
    }

    /// The edifice owning the coarse cell nearest `(cx, cy)`, if any.
    pub fn owner_near(&self, cx: f64, cy: f64) -> Option<&RecoveredEdifice> {
        if self.gw == 0 || self.gh == 0 || !(cx.is_finite() && cy.is_finite()) {
            return None;
        }
        let x = if self.wrap { cx.round().rem_euclid(self.gw as f64) as usize % self.gw } else { (cx.round().max(0.0) as usize).min(self.gw - 1) };
        let y = (cy.round().max(0.0) as usize).min(self.gh - 1);
        match self.owner[y * self.gw + x] {
            EdificeFrame::NONE => None,
            k => self.edifices.get(k as usize),
        }
    }
}

/// What [`fill_edifice_flank_pits`] reads per cell: no edifice, an edifice's
/// flank, or a summit/caldera (which is never filled).
pub const FLANK_NONE: u8 = 0;
// Cell is on an edifice's flank.
pub const FLANK_FLANK: u8 = 1;
// Cell is a summit or caldera (never filled).
pub const FLANK_CALDERA: u8 = 2;

/// The summit radius, as a fraction of the recovered radius, that
/// [`flank_mask_from_volcanic_field`] protects: past the widest summit
/// depression of the three shipped shapes (a scoria cone's rim at 0.38,
/// `crate::edifice_shape`), so no caldera is filled. **A labelled judgement**.
/// Also where Ruling CO item 2's by-kind flank gullies begin
/// (`crate::Edifice::add_at`), so this fill can drain the hollows cut in them.
pub const SUMMIT_T: f64 = 0.4;

/// The flank mask [`fill_edifice_flank_pits`] reads, rebuilt from
/// `volcanic_field` alone: [`FLANK_CALDERA`] within [`SUMMIT_T`] of a
/// recovered edifice's radius from its centre (the summit depression, never
/// filled), [`FLANK_FLANK`] on the rest of a recovered edifice, [`FLANK_NONE`]
/// elsewhere. `wrap` is [`EdificeFrame::from_volcanic_field`]'s.
pub fn flank_mask_from_volcanic_field(v: &[f32], gw: usize, gh: usize, wrap: bool) -> Vec<u8> {
    let f = EdificeFrame::from_volcanic_field(v, gw, gh, wrap);
    (0..gw * gh)
        .map(|i| match f.owner[i] {
            EdificeFrame::NONE => FLANK_NONE,
            k => {
                let e = &f.edifices[k as usize];
                if js_hypot(f.seen_from(e, (i % gw) as f64) - e.cx, (i / gw) as f64 - e.cy) < SUMMIT_T * e.r {
                    FLANK_CALDERA
                } else {
                    FLANK_FLANK
                }
            }
        })
        .collect()
}

/// Fill every closed depression on edifice **flanks** to its spill level, so
/// a gully end drains to the flank base. Priority-Flood+ε (Barnes, Lehman &
/// Mulla, *Priority-flood: An optimal depression-filling and watershed-labeling
/// algorithm for digital elevation models*, Computers & Geosciences 62, 2014
/// -- cited from memory, not opened in this pass): seeded from the fixed
/// ground around the flank region, it raises a flank cell no higher than one
/// `f32` step above the cell it was reached from, so every filled cell has a
/// strictly lower **orthogonal** neighbour and water routes out.
///
/// `flank[i]` is [`FLANK_FLANK`] on a flank, [`FLANK_CALDERA`] inside a summit
/// depression (never filled) and [`FLANK_NONE`] elsewhere. Returns
/// `(cells raised, largest raise)`.
///
/// `wrap` (OG-11b, F-04): on a planet a flank cell in the first or last column drains over the date line, not off the map.
///
/// What it must never do: lower a cell, or touch a cell that is not a flank.
pub fn fill_edifice_flank_pits(gw: usize, gh: usize, wrap: bool, field: &mut [f32], flank: &[u8]) -> (usize, f32) {
    let n = gw * gh;
    assert!(field.len() >= n && flank.len() >= n, "fill_edifice_flank_pits: short field");
    let mut closed = vec![false; n];
    // Heights are non-negative after generation's clamp, so the bit pattern of
    // `max(0)` orders them as `f32` does; the index breaks ties
    // deterministically.
    let mut heap: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::new();
    // **4-connected**, the water-body classifier's own connectivity
    // (`cartalith_civ::build_water_bodies`' priority flood visits the four
    // orthogonal neighbours). Measured (`EDIFICE_AND_STREAKS_2026-10-18.md`):
    // an 8-connected fill left a cell whose only lower neighbour was diagonal,
    // which the classifier still pooled -- flank pits on 24601 fell 372 -> 39
    // but its 1-3-cell edifice lakes only 170 -> 103. A 4-connected drain also
    // drains 8-connected.
    let nb = |i: usize| crate::orogen::beside4(i, gw, gh, wrap);
    // Seeds: the fixed ground around the region -- every non-flank cell that
    // touches a flank (the plain at the toe, a caldera inside the rim) -- and
    // flank cells on the map edge, which drain off the map. Seeding the
    // region's own border cells instead would leave a toe cell that sits
    // below the plain as a pit (measured on a flat-plane stratocone: 18).
    for i in 0..n {
        let ns = nb(i);
        let seed = if flank[i] == FLANK_FLANK {
            ns.iter().any(|j| j.is_none())
        } else {
            ns.iter().flatten().any(|&j| flank[j] == FLANK_FLANK)
        };
        if seed {
            closed[i] = true;
            heap.push(Reverse((field[i].max(0.0).to_bits(), i)));
        }
    }
    let (mut raised, mut most) = (0usize, 0f32);
    while let Some(Reverse((hb, c))) = heap.pop() {
        let hc = f32::from_bits(hb);
        for j in nb(c).into_iter().flatten() {
            if closed[j] || flank[j] != FLANK_FLANK {
                continue;
            }
            closed[j] = true;
            // `<=`, not `<`: a cell level with its spill is part of a flat
            // and gets the ε gradient too (`fill_drains_a_flat_toward_its_outlet`).
            if field[j] <= hc {
                // The next representable `f32` above `hc` (positive, finite).
                let up = f32::from_bits(hc.to_bits() + 1);
                most = most.max(up - field[j]);
                field[j] = up;
                raised += 1;
            }
            heap.push(Reverse((field[j].max(0.0).to_bits(), j)));
        }
    }
    (raised, most)
}

/// The whole production step, as `cartalith_engine::generate_terrain` runs it
/// under `VolcanismParams::fill_edifice_pits`: rebuild the flank mask from
/// `volcanic_field`, then fill. Returns [`fill_edifice_flank_pits`]'s counts.
/// A world with no edifice (an all-zero `volcanic_field`) is left untouched.
pub fn fill_edifice_pits(gw: usize, gh: usize, wrap: bool, field: &mut [f32], volcanic_field: &[f32]) -> (usize, f32) {
    let m = flank_mask_from_volcanic_field(volcanic_field, gw, gh, wrap);
    fill_edifice_flank_pits(gw, gh, wrap, field, &m)
}

/// The pooled depth the water-body classifier needs before it calls an
/// above-sea cell a lake: `cartalith_civ::LAKE_DEPTH` (the reference's own
/// `lakeDepth`), restated here because this crate cannot depend on the civ
/// crate; `cartalith_civ`'s
/// `the_dry_crater_threshold_is_the_classifiers_lake_depth` holds the two
/// equal. Read only by [`dry_active_craters`].
pub const CLASSIFIER_LAKE_DEPTH: f64 = 0.004;

/// The depth, as a share of [`CLASSIFIER_LAKE_DEPTH`], an active crater's
/// floor is left below its spill level by [`dry_active_craters`]. A
/// judgement: half the classifier's depth, so the floor is clearly shallower
/// than a lake (f32 rounding and the classifier's own `1e-6` flat-fill
/// steps cannot carry it over) and still a flat depression below the rim,
/// the level of a lava lake standing in the crater. At 800 km and 4 000 m it
/// is 0.002 units, about 14-25 m on the census worlds.
pub const DRY_FLOOR_SHARE: f64 = 0.5;

/// What [`dry_active_craters`] did: craters it dried, cells it raised, the
/// largest raise (normalised units).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DryCraters {
    pub craters: usize,
    pub cells: usize,
    pub max_raise: f32,
}

/// **Owner Ruling CX item 6 (2026-10-24): an active volcano keeps a dry
/// crater.** A young volcano with magma or lava in its crater must not hold a
/// lake ("must not be filled with a lake"), so on every **active** edifice
/// (`volcano_attr::activity`) the summit zone's pooled cells
/// (`volcano_attr::summit_zone_t`) are raised to a flat floor
/// [`DRY_FLOOR_SHARE`] x [`CLASSIFIER_LAKE_DEPTH`] below the level the
/// water-body classifier would pool them to: a lava-lake floor standing
/// just under the crater's spill point. The classifier then pools them less
/// than its own lake depth and leaves them dry, by its own rule, on every
/// path that classifies water (the map, the tiles, the exports, the civ
/// layer), with no mask to plumb. Dormant and extinct edifices are not
/// touched: a dormant crater may hold an acid lake, an extinct one a normal
/// lake.
///
/// The pool level is a 4-connected priority flood seeded from the map's
/// edge rows (and edge columns when the map does not wrap) and from the
/// below-sea cells connected to them, raising each reached cell to at least
/// the level it was reached from -- `cartalith_civ::build_water_bodies`'
/// rule, without its `1e-6` flat-fill step (smaller than the margin).
///
/// Cost: one priority flood over the map, run only when an active edifice
/// exists. What it must never do: lower a cell, touch a cell outside an
/// active edifice's summit zone, or raise a cell to or above its pool level
/// (it stays a closed depression, so no new drainage is opened or closed).
///
/// `crater_only` (`VolcanismParams::height_limit`): the zone is the crater itself (`volcano_attr::crater_t`) and not the whole summit
/// zone. On a stratocone or a shield that zone reaches 0.4 of the radius, mostly slope, and there a pool is no crater's: a lake that
/// lapped on the foot of a cone made it a flat terrace 600 m above the lake's bed (seed 24601's archipelago, 2026-12-27). The lower
/// cones of the height limit stand in such lakes. `false` keeps a world made without the limit to the bit; it moved 45 cells on 3 of
/// 51 worlds.
///
/// With it a closed crater **under the sea** is dried too, to a floor over the sea (Ruling CX item 6; 2026-12-28). A lower cone may
/// hardly reach over the water, and its bowl, a twelfth of the height it has from the sea floor up, then ends under it: 7 lake cells within a
/// whole rim on seed 71183, and lakes like it on ten of 50 small volcanic maps. A crater the sea stands in stays the sea's.
/// Without `crater_only` a floor under the sea is left as it was made, a lake.
///
/// `wrap` (LC-32, `WorldParams::seam_fit`; a planet only): the edifices were stamped across the date line, so a crater there is
/// dried on both sides.
///
/// `open_sea` (OG-11b, F-14; [`crate::open_sea`]) is where water ends besides the map's edge. Without it, on a world whose ocean touches
/// no edge row, the flood comes over land and reads every pool as high as the lowest way in from the pole: a crater
/// floor was then raised over its own rim. `None` is the edge rows alone.
#[allow(clippy::too_many_arguments)] // the map, the two ways it goes round, the sea and the table
pub fn dry_active_craters(
    gw: usize,
    gh: usize,
    world: bool,
    wrap: bool,
    field: &mut [f32],
    sea_level: f64,
    open_sea: Option<&[bool]>,
    crater_only: bool,
    edifices: &[crate::PlacedEdifice],
) -> DryCraters {
    use crate::volcano_attr::{activity, crater_t, summit_zone_t, Activity, VolcanoIndex};
    let n = gw * gh;
    assert!(field.len() >= n, "dry_active_craters: short field");
    // VA-6's domes have no crater and a maar's crater is a phreatomagmatic
    // pit, not a vent holding magma: neither is dried. Ruling DJ's
    // supervolcano is a quiet caldera (its lake stands) and a flood basalt
    // has no crater; both are recorded extinct anyway.
    let active: Vec<usize> = (0..edifices.len())
        .filter(|&k| {
            edifices[k].kind.is_some_and(|kd| !matches!(kd, crate::EdificeKind::Dome | crate::EdificeKind::Maar | crate::EdificeKind::Supervolcano | crate::EdificeKind::FloodBasalt))
                && activity(&edifices[k]) == Activity::Active
        })
        .collect();
    if active.is_empty() || n == 0 {
        return DryCraters::default();
    }
    // The pool level: a 4-connected priority flood (`f32` bits order the
    // non-negative heights as `f32` does; the index breaks ties).
    let mut filled: Vec<f32> = field[..n].to_vec();
    let mut closed = vec![false; n];
    let mut heap: BinaryHeap<Reverse<(u32, usize)>> = BinaryHeap::new();
    let nb = |i: usize| -> [Option<usize>; 4] {
        let (x, y) = (i % gw, i / gw);
        let left = if x > 0 { Some(i - 1) } else if world { Some(i + gw - 1) } else { None };
        let right = if x + 1 < gw { Some(i + 1) } else if world { Some(i + 1 - gw) } else { None };
        [left, right, (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)]
    };
    let mut seed = |i: usize, closed: &mut [bool], heap: &mut BinaryHeap<Reverse<(u32, usize)>>| {
        if !closed[i] {
            closed[i] = true;
            heap.push(Reverse((filled[i].max(0.0).to_bits(), i)));
        }
    };
    for x in 0..gw {
        seed(x, &mut closed, &mut heap);
        seed((gh - 1) * gw + x, &mut closed, &mut heap);
    }
    if !world {
        for y in 0..gh {
            seed(y * gw, &mut closed, &mut heap);
            seed(y * gw + gw - 1, &mut closed, &mut heap);
        }
    }
    for i in (0..n).filter(|&i| open_sea.is_some_and(|o| o[i]) && f64::from(field[i]) < sea_level) {
        seed(i, &mut closed, &mut heap);
    }
    // The open sea: below-sea cells 4-connected to a seeded edge cell.
    let mut stack: Vec<usize> = (0..n).filter(|&i| closed[i] && (field[i] as f64) < sea_level).collect();
    while let Some(i) = stack.pop() {
        for j in nb(i).into_iter().flatten() {
            if !closed[j] && (field[j] as f64) < sea_level {
                seed(j, &mut closed, &mut heap);
                stack.push(j);
            }
        }
    }
    while let Some(Reverse((hb, c))) = heap.pop() {
        let hc = f32::from_bits(hb);
        for j in nb(c).into_iter().flatten() {
            if closed[j] {
                continue;
            }
            closed[j] = true;
            if filled[j] < hc {
                filled[j] = hc;
            }
            heap.push(Reverse((filled[j].max(0.0).to_bits(), j)));
        }
    }
    // Raise each active summit zone's pooled cells to the dry floor.
    let index = VolcanoIndex::round(edifices, gw, gh, |_| wrap);
    let margin = (DRY_FLOOR_SHARE * CLASSIFIER_LAKE_DEPTH) as f32;
    // The first height that is over the sea however `sea_level` rounds.
    let over_sea = (sea_level as f32).next_up();
    let mut out = DryCraters::default();
    let mut dried = vec![false; edifices.len()];
    for &k in &active {
        let e = &edifices[k];
        let Some(zt) = (if crater_only { crater_t(e) } else { summit_zone_t(e) }) else { continue };
        let rr = e.r * zt;
        let (y0, y1) = ((e.cy - rr).floor().max(0.0) as usize, ((e.cy + rr).ceil().max(0.0) as usize).min(gh - 1));
        for y in y0..=y1 {
            for at in (e.cx - rr).floor() as i64..=(e.cx + rr).ceil() as i64 {
                let Some(x) = crate::volcano_kinds::column(at, gw, wrap) else { continue };
                let i = y * gw + x;
                // The cell belongs to this edifice by the stamp's own owner
                // rule, inside its summit zone.
                let Some(h) = index.winner_at(x as f64, y as f64) else { continue };
                if h.index != k || h.t >= zt {
                    continue;
                }
                let mut floor = filled[i] - margin;
                if crater_only {
                    // Over the sea as well: a floor under it that no sea reaches is a lake however shallow. In the open sea `filled` is the ground itself.
                    floor = floor.max(over_sea.min(filled[i]));
                }
                if field[i] < floor && (crater_only || (field[i] as f64) >= sea_level) {
                    out.max_raise = out.max_raise.max(floor - field[i]);
                    field[i] = floor;
                    out.cells += 1;
                    dried[k] = true;
                }
            }
        }
    }
    out.craters = dried.iter().filter(|&&d| d).count();
    out
}

/// Tests of the edifice frame, the flank mask and the pit fill on synthetic cones.
#[cfg(test)]
mod tests {
    use super::*;

    /// A synthetic `volcanic_field`: two cones, `(1 - t)(1 - age)`, the
    /// stamp's own mark.
    fn two_cones(gw: usize, gh: usize) -> Vec<f32> {
        let mut v = vec![0f32; gw * gh];
        for (cx, cy, r, age) in [(40.0, 40.0, 30.0, 0.2), (110.0, 60.0, 20.0, 0.0)] {
            for y in 0..gh {
                for x in 0..gw {
                    let d = (x as f64 - cx).hypot(y as f64 - cy);
                    if d <= r {
                        let c = ((1.0 - d / r) * (1.0 - age)) as f32;
                        let i = y * gw + x;
                        v[i] = v[i].max(c);
                    }
                }
            }
        }
        v
    }

    /// Protects C-5's deep zoom: each recovered edifice takes the gully share of its own row's years and kind (a young one
    /// none, an old one more than the age-blind law), and one without a row in reach, or whose row has no years, keeps the
    /// age-blind 1. MUTATION: `e.furrows = w.gully` as `= 1.0`.
    #[test]
    fn the_frame_takes_each_rows_age() {
        use crate::{EdificeKind, PlacedEdifice, VolcanicSetting};
        let (gw, gh) = (160usize, 110usize);
        let f = EdificeFrame::from_volcanic_field(&two_cones(gw, gh), gw, gh, false);
        assert!(f.edifices.iter().all(|e| e.furrows == 1.0));
        let row = |cx: f64, cy: f64, kind: EdificeKind, years: Option<f64>| PlacedEdifice {
            setting: VolcanicSetting::Arc, cx, cy, r: 20.0, h: 0.2, kind: Some(kind), age: 0.2, years, crater: None, rift_bearing: None,
        };
        let share = |rows: &[PlacedEdifice]| {
            let g = f.clone().with_ages(rows);
            let at = |x: f64| g.edifices.iter().find(|e| (e.cx - x).abs() < 1.0).unwrap().furrows;
            (at(40.0), at(110.0))
        };
        let strato = EdificeKind::Strato;
        // A dome's row beside the old cone's is no candidate, though it lies nearer the recovered centre.
        let dome = row(40.0, 40.0, EdificeKind::Dome, Some(1.0e6));
        let (old, young) = share(&[dome, row(40.4, 39.6, strato, Some(1.0e6)), row(110.0, 60.0, strato, Some(5_000.0))]);
        assert!(old > 1.5 && young == 0.0, "{old} and {young}");
        assert_eq!(share(&[row(40.0, 40.0, strato, None), row(114.0, 60.0, strato, Some(1.0e6))]), (1.0, 1.0));
    }

    /// Protects: the frame recovers both cones' centres to the cell and their
    /// radii within a cell, and owns nothing off them.
    #[test]
    fn frame_recovers_centres_and_radii() {
        let (gw, gh) = (160usize, 110usize);
        let f = EdificeFrame::from_volcanic_field(&two_cones(gw, gh), gw, gh, false);
        assert_eq!(f.edifices.len(), 2, "{:?}", f.edifices);
        let a = f.edifices.iter().find(|e| (e.cx - 40.0).abs() < 1.0).expect("cone at 40,40");
        let b = f.edifices.iter().find(|e| (e.cx - 110.0).abs() < 1.0).expect("cone at 110,60");
        assert!((a.r - 30.0).abs() < 1.0 && (b.r - 20.0).abs() < 1.0, "radii {} {}", a.r, b.r);
        assert_eq!(f.owner[5 * gw + 150], EdificeFrame::NONE);
    }

    /// Protects: the rebuilt mask protects the summit (inside 0.4 of the
    /// radius), marks the rest of the cone flank, and nothing off it.
    #[test]
    fn rebuilt_flank_mask_protects_the_summit() {
        let (gw, gh) = (160usize, 110usize);
        let m = flank_mask_from_volcanic_field(&two_cones(gw, gh), gw, gh, false);
        assert_eq!(m[40 * gw + 40], FLANK_CALDERA, "centre");
        assert_eq!(m[40 * gw + 51], FLANK_CALDERA, "t = 0.37");
        assert_eq!(m[40 * gw + 58], FLANK_FLANK, "t = 0.6");
        assert_eq!(m[5 * gw + 150], FLANK_NONE, "off");
    }

    /// Protects: the fill on a hand-made field: a one-cell pit on a ramp is
    /// raised to just above its lowest rim neighbour, and the same pit marked
    /// as caldera is left alone.
    #[test]
    fn fill_raises_a_pit_to_its_spill_level_only_on_flanks() {
        let (gw, gh) = (7usize, 7usize);
        let f: Vec<f32> = (0..gw * gh).map(|i| 0.5 + 0.01 * (i % gw) as f32).collect();
        let mut f = f;
        let pit = 3 * gw + 3;
        f[pit] = 0.4;
        let mut mask = vec![FLANK_FLANK; gw * gh];
        let mut g = f.clone();
        let (raised, most) = fill_edifice_flank_pits(gw, gh, false, &mut g, &mask);
        assert_eq!(raised, 1, "only the pit is below its spill");
        // Its lowest neighbour is at x = 2 (0.52, as the f32 sum above makes it).
        assert_eq!(g[pit], f32::from_bits(f[3 * gw + 2].to_bits() + 1));
        assert!((most - (g[pit] - 0.4)).abs() < 1e-7);
        mask[pit] = FLANK_CALDERA;
        let mut h = f.clone();
        fill_edifice_flank_pits(gw, gh, false, &mut h, &mask);
        assert_eq!(h[pit], 0.4, "a caldera is never filled");
    }

    /// Protects: a flat is drained, not left level. A 3 x 3 plateau at the
    /// height of its only outlet (a gap in a higher ring) is given a gradient,
    /// so every plateau cell ends with a strictly lower orthogonal neighbour
    /// -- the "+ε" in Priority-Flood+ε. Filling only cells strictly below the
    /// spill would leave the flat as a closed pond to the lake classifier.
    #[test]
    fn fill_drains_a_flat_toward_its_outlet() {
        let (gw, gh) = (7usize, 7usize);
        let mut f = vec![0.6f32; gw * gh];
        for y in 2..5 {
            for x in 2..5 {
                f[y * gw + x] = 0.5;
            }
        }
        // The outlet: a 0.5 channel from the plateau to the map edge.
        f[3 * gw + 1] = 0.5;
        f[3 * gw] = 0.5;
        let mask = vec![FLANK_FLANK; gw * gh];
        fill_edifice_flank_pits(gw, gh, false, &mut f, &mask);
        for y in 2..5 {
            for x in 2..5 {
                let i = y * gw + x;
                let lower = [i - 1, i + 1, i - gw, i + gw].iter().any(|&j| f[j] < f[i]);
                assert!(lower, "plateau cell ({x},{y}) at {} has no lower neighbour", f[i]);
            }
        }
    }

    /// Protects: the production step end to end on a cone with a flank pit
    /// and a summit pit: the flank pit is filled, the summit pit (inside
    /// [`SUMMIT_T`]) is kept, nothing is lowered, nothing off the cone moves,
    /// and an all-zero `volcanic_field` moves nothing at all.
    #[test]
    fn production_step_fills_flank_pits_and_keeps_the_summit() {
        let (gw, gh) = (160usize, 110usize);
        let v = two_cones(gw, gh);
        // A cone-shaped height on the first cone and a plain at 0.45 elsewhere.
        let mut field: Vec<f32> = (0..gw * gh).map(|i| 0.45 + 0.3 * v[i]).collect();
        let flank_pit = 40 * gw + 60; // t = 0.67 on the first cone
        let summit_pit = 40 * gw + 41; // t = 0.03
        field[flank_pit] -= 0.05;
        field[summit_pit] -= 0.05;
        let before = field.clone();
        let (raised, _) = fill_edifice_pits(gw, gh, false, &mut field, &v);
        assert!(raised >= 1, "nothing was filled");
        let nb = [flank_pit - 1, flank_pit + 1, flank_pit - gw, flank_pit + gw];
        assert!(nb.iter().any(|&j| field[j] < field[flank_pit]), "the flank pit still has no lower neighbour");
        assert_eq!(field[summit_pit], before[summit_pit], "the summit pit must be kept");
        for i in 0..gw * gh {
            assert!(field[i] >= before[i], "cell {i} was lowered");
            if v[i] <= 0.0 {
                assert_eq!(field[i].to_bits(), before[i].to_bits(), "off-cone cell {i} moved");
            }
        }
        let mut g = before.clone();
        assert_eq!(fill_edifice_pits(gw, gh, false, &mut g, &vec![0f32; gw * gh]), (0, 0.0));
        assert_eq!(g, before);
    }
}
