//! A town wall that hugs the built-up area -- **not a reference port.** Owner
//! Ruling EW item 1 (2026-11-13, `LARGE_ITEM_RULINGS.md`): *"walls were
//! expensive so a lot of free space between the wall and the first city on the
//! inside is unrealistic"*; recorded under `DECISIONS.md` section 7p.
//!
//! # Why the reference's wall stands off, measured
//!
//! Two causes, found by drawing the finished towns (`CITY_MAP_LOOK_SCOPE.md`'s
//! 2026-11-13 wall-hug note has the frames) and by measuring them
//! ([`crate::wallgap`]):
//!
//! 1. [`crate::fortify::built_mass_hull`] puts the curtain at the hull of the
//!    built *street nodes*, inflated 10 % about its centroid and then 16 m (a
//!    deliberate growth reserve, the reference's M-NET-9), at epoch
//!    `max(3, floor(0.6 * epochs))`, before the last epochs of street growth.
//! 2. More important: the street network is a *growth tree*, not a closed
//!    mesh. Its outermost streets are dead-end lanes and open branches that
//!    close no face, so [`crate::blocks::build_blocks`] cuts no block and
//!    `build_parcels` plats no lot there: the ground between the last platted
//!    lots and a wall that is drawn round the street tips is **open, with
//!    streets running through it and nothing built beside them**. A wall
//!    refitted to the street nodes alone would still stand 50-100 m from the
//!    first house on those sides, so the hull must be fitted to the *lots*.
//!
//! # What this does instead
//!
//! After the lots are platted and **before** the wall lots, courtyards,
//! districts, buildings, farmland and the citadel (`generate()`, straight after
//! `build_parcels`), the wall is **refitted to the platted town**, by the
//! reference's own circuit code ([`build_wall_from_mass`]) fed a different hull:
//!
//! 1. The built mass is every lot the building stage will build on (frontage
//!    and depth at `build_buildings`' own floors) whose centroid is inside the
//!    current circuit, plus the street edges those lots front.
//! 2. Its outline is the star-shaped envelope of those points ([`envelope`]):
//!    one radius per direction about the mass's centre, so the wall follows a
//!    bay or notch in the town and cannot fold over itself, grown by
//!    [`CLEARANCE_M`]. **On a riverbank site** (`urban_riverbank`, 2026-11-15)
//!    it is [`outline`] instead, the built area with gaps under twice
//!    [`CLOSE_R_M`] closed over, because a star walls the open ground inside
//!    a U- or L-shaped town; a circuit across the river keeps that shape
//!    rather than the reference's convex hull, the market square counts as
//!    mass, and a circuit that cannot be drawn one way (across the river, or
//!    round the market's bank alone) is tried the other way before the
//!    original is kept.
//! 3. **Taut** (Ruling FE item 1, owner 2026-11-15, refining Ruling EW item 1:
//!    *"Wall: taut. Straight curtain runs between towers"*): that outline is
//!    pulled into straight runs ([`tauten`]), filling a bay only where it
//!    encloses under [`TAUT_POCKET_MAX_M2`] of ground the outline left out and
//!    never walling an open piece over [`OPEN_PATCH_MAX_M2`] ([`taut_hull`]);
//!    the circuit is then built on it without the reference's Chaikin
//!    rounding, with a tower at every corner and at least every
//!    [`TAUT_MAX_RUN_M`] (`BuiltMass::taut`). The traced outline was a
//!    scalloped line of about 390 vertices, 17 % longer than its own convex
//!    hull (`TOWN_GENERATOR_JUDGEMENT.md` change 1); measured on the census at
//!    384 after this, 4 % (median).
//! 4. The circuit builder's corner cut and simplify can still round a corner
//!    **inward**, so the result is checked: every mass
//!    point must stand at least [`MIN_MARGIN_M`] inside the ring. A shortfall
//!    widens the clearance by that shortfall and the circuit is built again (at
//!    most [`MAX_REFITS`] times); if that still fails, or the result is not
//!    smaller than the circuit it replaces, **the original circuit is kept**
//!    ([`HugOutcome::Kept`]) -- never a wall that cuts through a lot.
//! 5. Street edges that ran only into the freed band -- a dead-end lane or open
//!    branch that fronts no lot and now leaves the new ring -- are removed, so
//!    no street crosses the wall except at a gate. Primaries are never removed:
//!    they cross the ring and **gates are re-derived by the same code from the
//!    primaries that cross the new ring**, so every gate still stands on a
//!    street. Edges wholly outside the old circuit (ribbon suburbs) are not
//!    touched.
//! 6. Wall lots, the faubourg, farmland, details and the citadel are built
//!    afterwards from the refitted ring, so they follow it: the citadel stays
//!    astride the curtain, and fields start at the new wall.
//!
//! No lot is added or removed by this stage and the street-platted buildings
//! are the same ones, so the population is the same; what moves is the
//! circuit, the wall lots platted from it, and the stray streets. Terrain
//! deflection of the hull (up to 60 m onto higher ground) is switched off for
//! the refit, because a 60 m outward shift is the band being removed. A
//! bastioned trace is left alone: its bastions are sized to their own hull and
//! the ring is the gorge polygon through their throats.

/// Unit and property tests; see its own module doc.
#[cfg(test)]
mod tests;

use cartalith_jsmath::{js_acos, js_atan2, js_cos, js_hypot, js_sin};
use crate::blocks::Parcel;
use crate::cleanup::kill_edge;
use crate::districts::TERRAIN_BUILD_MIN;
use crate::fortify::{BuiltMass, FortOpts, build_wall_from_mass};
use crate::geom::{Vec2, convex_hull, dist_pt_seg, point_in_poly, poly_area, seg_int, simplify, poly_centroid};
use crate::graph::Graph;
use crate::growth::{HarbourFront, WallState, ring_crossings};
use crate::routes::Anchors;
use crate::districts::lot_suitability;
use crate::site::Site;
use std::f64::consts::PI;

/// Distance from the lots' outer edge to the wall, metres: the room for a wall
/// street (the Roman *pomerium*, the medieval *intervallum*: the lane kept
/// clear along the inner face for the garrison and the wall-walk's stairs) and
/// the rampart's footing. **A labelled judgement**, not a citation of a width:
/// it is about one street width plus the footing (the engine's streets are
/// 3.4-5.4 m wide, `grow`), the "few metres" the owner asked for, and under
/// the 15 m rampart strip the reference keeps clear on the *outside*
/// (`clear_fort_zone`).
pub const CLEARANCE_M: f64 = 8.0;
/// The least distance a mass point may stand inside the finished ring, metres.
/// A labelled judgement: over one street half-width (about 2.7 m) so a lot's
/// frontage street is never under the curtain, and below [`CLEARANCE_M`] so the
/// smoothing's inward corner rounding costs one retry at most.
pub const MIN_MARGIN_M: f64 = 5.0;
/// How many times the circuit is rebuilt wider after a margin shortfall. A
/// labelled judgement: each retry adds the measured shortfall, so one or two
/// settle it; four is a ceiling, not an expectation.
pub const MAX_REFITS: usize = 4;
/// The fewest buildable lots a town needs for a refit. A labelled judgement:
/// eight lots is two short rows, the same "a hamlet declines a wall" scale as
/// `built_mass_hull`'s eight nodes.
pub const MIN_LOTS: usize = 8;
/// Directions of the star-shaped envelope ([`envelope`]). 72 is one every 5
/// degrees: a 300 m town gets a vertex every 26 m, finer than a block, coarser
/// than a building. A labelled judgement.
const SECTORS: usize = 180;
/// A sector also takes the farthest point of its `WINDOW` neighbours on each
/// side, so the outline cannot slip between two directions to a lot lying
/// across them. 2 sectors is 10 degrees, past the half-sector a chord between
/// two vertices can lose. A labelled judgement.
const WINDOW: usize = 3;
/// Spacing of the samples along a street, metres: under the narrowest lot
/// frontage the platting allows (`build_parcels`' 4.5 m floor, doubled), so a
/// fronted street cannot slip between two samples. A labelled judgement.
const EDGE_SAMPLE_M: f64 = 10.0;
/// A street counts as fronting a lot when a sample on it is within this many
/// metres of one of the lot's corners, metres. A lot's frontage corners lie on
/// the street line and lots are 4.5-15 m wide, so a fronted street always has a
/// corner within half a lot width; 12 m is that plus slack. A labelled judgement.
const FRONT_REACH_M: f64 = 12.0;
/// The least share of the near bank's lots the far bank must hold for a
/// both-banks town's refitted circuit to span the river (Ruling FB). **The
/// reference's** own far-bank share, `builtMassHull`'s `max(20, 32 %)` of the
/// near bank's street nodes, applied to lots instead of nodes.
pub const FAR_BANK_LOT_SHARE: f64 = 0.32;
/// How close to the water side of the ring a point must be to be left out of the
/// margin test, metres ([`least_margin`]). A labelled judgement: the bank wall
/// is `town_bank`'s 5 m off the shore line, and a shore street's samples fall
/// within about half that of it.
const SHORE_TOL_M: f64 = 3.0;
/// How much nearer the ring than the land arc a point must be to count as
/// "nearest the water side", metres. A labelled judgement: a half metre is
/// beyond the 0.05 m float noise of two distances to one ring.
const SHORE_SIDE_M: f64 = 0.5;
/// A circuit must be at most this fraction of the area of the one it replaces to
/// be taken. A labelled judgement: it only rejects a refit that changed nothing
/// worth the churn in gates and downstream stages.
const MAX_AREA_RATIO: f64 = 0.995;

/// What [`hug_wall`] did.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum HugOutcome {
    /// The circuit was rebuilt. `clearance_m` is the offset the accepted build
    /// used (at least [`CLEARANCE_M`]); `area_ratio` is new area over old;
    /// `streets_removed` counts the stray street edges taken out.
    Refit { clearance_m: f64, area_ratio: f64, streets_removed: usize },
    /// The original circuit stands, and why.
    Kept(KeptReason),
}

/// Why [`hug_wall`] left the circuit alone.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeptReason {
    /// The town has no circuit.
    NoWall,
    /// A bastioned trace is its own geometry.
    Bastioned,
    /// Fewer than [`MIN_LOTS`] buildable lots inside the circuit.
    TooFewLots,
    /// The circuit builder refused the hull (under six points, or no land).
    Refused,
    /// A mass point still stood within [`MIN_MARGIN_M`] of the wall (or
    /// outside it) after [`MAX_REFITS`] widenings.
    MarginNotMet,
    /// The refitted ring was not smaller than the one it replaces.
    NotSmaller,
    /// **Not the reference** (PS-2 step 0b): a town with a grain whose refitted ring was jagged
    /// ([`ring_is_jagged`]): the circuit it grew is kept, as for any ring refused.
    Jagged,
}

/// The most vertices a refitted ring of a town with a grain may turn more than
/// [`JAG_TURN_RAD`] (either way). **Derived from today's walls**: on the 35 census towns of 1 500
/// and up (384, three seeds, switch off) a wall has a median of 4 and a p90 of 6 such vertices
/// (max 8, `parallel-streets-ps2b-2026-11-21/step0/wall_stats.txt`), so the cap is today's p90.
pub const JAG_MAX_SHARP: usize = 6;
/// A turn of more than this at a ring vertex is sharp, radians (60 degrees): the owner's spike
/// check (the `TAUT_MAX_TURN` of 75 degrees is the sharpest corner [`tauten`] makes on purpose).
pub const JAG_TURN_RAD: f64 = 60.0 * PI / 180.0;
/// The longest a refitted ring of a town with a grain may be over its convex hull. **Derived**:
/// the judgement's own p90 bar for a taut wall (`TOWN_GENERATOR_JUDGEMENT.md` change 1, 1.15); today's
/// walls reach 1.144 at most on the census (the same file).
pub const JAG_MAX_HULL_RATIO: f64 = 1.15;

/// **Not the reference** (PS-2 step 0b, the owner's question on 246371 #14's wall): whether `ring`
/// is a jagged wall: more than [`JAG_MAX_SHARP`] vertices turning over [`JAG_TURN_RAD`], or longer
/// than [`JAG_MAX_HULL_RATIO`] times its convex hull. The back streets' blocks leave the built
/// mass in clumps with open ground between them, and a ring hugging clumps is notched and spiked
/// where a medieval wall is a taut curtain (Ruling FE). Never true for a ring under four points.
pub fn ring_is_jagged(ring: &[Vec2]) -> bool {
    let n = ring.len();
    if n < 4 {
        return false;
    }
    let sharp = (0..n)
        .filter(|&i| {
            let (a, b, c) = (ring[(i + n - 1) % n], ring[i], ring[(i + 1) % n]);
            let (d1, d2) = (b - a, c - b);
            d1.len() > 1e-6 && d2.len() > 1e-6 && js_atan2(d1.cross(d2), d1.dot(d2)).abs() > JAG_TURN_RAD
        })
        .count();
    let len = |p: &[Vec2]| (0..p.len()).map(|i| p[i].dist(p[(i + 1) % p.len()])).sum::<f64>();
    sharp > JAG_MAX_SHARP || len(ring) > JAG_MAX_HULL_RATIO * len(&convex_hull(ring))
}

/// Ruling FB's span test on a both-banks town's lots (see [`hug_wall`]):
/// `sides` is each buildable lot's bank (`Site::bank_side`, +1 or -1) and
/// `mkt_side` the market's. `Some(mkt_side)` when the other bank holds too few
/// lots to be walled (under [`MIN_LOTS`], or under [`FAR_BANK_LOT_SHARE`] of
/// the market bank's), so the circuit is refitted round the market's bank
/// alone; `None` when it should span the river.
///
/// Reworked 2026-11-15 (the coordinator's defect (a)): the first version
/// answered the *larger* bank, and refitted the circuit round the far bank
/// when it held more lots, leaving the market and its square outside the
/// wall. A far bank larger than the market's is now walled with it.
/// Must never answer the bank the market is not on.
pub fn one_bank_by_lots(sides: &[f64], mkt_side: f64) -> Option<f64> {
    let near = sides.iter().filter(|&&s| s == mkt_side).count();
    let far = sides.len() - near;
    if (far as f64) < (MIN_LOTS as f64).max(near as f64 * FAR_BANK_LOT_SHARE) {
        return Some(mkt_side);
    }
    None
}

/// Samples of one street edge: both ends and a point every [`EDGE_SAMPLE_M`].
fn edge_samples(a: Vec2, b: Vec2) -> Vec<Vec2> {
    let n = ((a.dist(b) / EDGE_SAMPLE_M).ceil() as usize).max(1);
    (0..=n).map(|k| a + (b - a) * (k as f64 / n as f64)).collect()
}

/// The star-shaped outline of `pts` about `c0`, grown by `pad`: for each of
/// [`SECTORS`] directions the radius of the farthest point within [`WINDOW`]
/// sectors of it, plus `pad`. Unlike a convex hull it follows a bay or a notch
/// in the town; unlike a free-form concave hull it cannot fold over itself or
/// spike, because it is one radius per direction. A direction with no point in
/// its window takes the linear interpolation of the nearest directions that
/// have one (a bank, a gap in the town), so no sector is left at radius 0.
/// Empty for no points.
pub fn envelope(c0: Vec2, pts: &[Vec2], pad: f64) -> Vec<Vec2> {
    let mut far = vec![f64::NAN; SECTORS];
    for p in pts {
        let (dx, dy) = (p.x - c0.x, p.y - c0.y);
        let r = js_hypot(dx, dy);
        let s = ((js_atan2(dy, dx) / (2.0 * PI)).rem_euclid(1.0) * SECTORS as f64).floor() as usize % SECTORS;
        for w in 0..=2 * WINDOW {
            let k = (s + SECTORS + w - WINDOW) % SECTORS;
            if far[k].is_nan() || r > far[k] {
                far[k] = r;
            }
        }
    }
    if far.iter().all(|r| r.is_nan()) {
        return Vec::new();
    }
    // Fill any empty sector from its nearest filled neighbours either side.
    let filled = far.clone();
    for k in 0..SECTORS {
        if filled[k].is_nan() {
            let (mut dp, mut dn) = (1, 1);
            while filled[(k + SECTORS - dp) % SECTORS].is_nan() {
                dp += 1;
            }
            while filled[(k + dn) % SECTORS].is_nan() {
                dn += 1;
            }
            let (rp, rn) = (filled[(k + SECTORS - dp) % SECTORS], filled[(k + dn) % SECTORS]);
            far[k] = (rp * dn as f64 + rn * dp as f64) / (dp + dn) as f64;
        }
    }
    (0..SECTORS)
        .map(|k| {
            let a = (k as f64 + 0.5) * 2.0 * PI / SECTORS as f64;
            let r = far[k] + pad;
            Vec2::new(c0.x + r * js_cos(a), c0.y + r * js_sin(a))
        })
        .collect()
}

/// Grid step of [`outline`], metres. A labelled judgement: under the
/// narrowest lot frontage the platting allows (`build_parcels`' 4.5 m floor),
/// so no lot slips between cells, and coarse enough that a 1.5 km town is a
/// few hundred thousand cells.
pub const OUTLINE_CELL_M: f64 = 4.0;
/// The gap [`outline`] bridges, as a radius, metres: any opening in the built
/// area narrower than twice this is closed over (a street, a churchyard, a
/// back-garden row), any wider one is left out of the wall. **A labelled
/// judgement**, matched to the audit's unbuilt bar
/// (`town_river_census.rs::UNBUILT_REACH_M`, 40 m: a deep burgage plot's
/// yard), so the wall encloses no ground farther than a plot from a lot.
pub const CLOSE_R_M: f64 = 40.0;

/// How near the river's bank a mass point may stand and owe the wall no
/// clearance, metres ([`hug_wall`], riverbank sites). **A labelled
/// judgement**: two of the riverbank street widths the census uses (5.4 m,
/// `town_river_census.rs::BANK_STREET_W`) rounded down, the depth of the
/// riverside frontage row that fronts the water itself.
pub const BANK_EXEMPT_M: f64 = 10.0;

/// The most of a town's occupied cells [`outline`] may leave outside its loop
/// in detached pieces, as a share. **A labelled judgement**: a stray lot or
/// two (seed 483920 #0 at 2 048 x 1 311: 8 cells against 8 836, under 0.1 %)
/// is a suburb; a twentieth of the town is a quarter, and the loop is not
/// drawn.
pub const OUTLINE_MINOR_SHARE: f64 = 0.05;

/// The opening [`outline`] applies to its shape, in cells: two cells (8 m) at
/// [`OUTLINE_CELL_M`]. **A labelled judgement**: the least that removes a
/// one-cell neck or spur from the traced loop with a cell to spare, and well
/// under a lot depth, so no lot's outline is cut.
pub const OUTLINE_OPEN_CELLS: u32 = 2;

/// A two-pass 3-4 chamfer distance over an `nx` by `ny` grid from the cells
/// `seed` answers true for, in thirds of a cell (within about 8 % of
/// Euclidean, ample at a 40 m radius). Shared by [`outline`] and
/// [`largest_open_m2`].
fn chamfer_grid(nx: usize, ny: usize, seed: &dyn Fn(usize) -> bool) -> Vec<u32> {
    /// "Not reached yet" for the chamfer grid. Half of `u32::MAX` so adding a step to an unreached cell cannot overflow.
    const INF: u32 = u32::MAX / 2;
    let mut d: Vec<u32> = (0..nx * ny).map(|k| if seed(k) { 0 } else { INF }).collect();
    for j in 0..ny {
        for i in 0..nx {
            let k = j * nx + i;
            let mut v = d[k];
            if i > 0 { v = v.min(d[k - 1] + 3) }
            if j > 0 {
                v = v.min(d[k - nx] + 3);
                if i > 0 { v = v.min(d[k - nx - 1] + 4) }
                if i + 1 < nx { v = v.min(d[k - nx + 1] + 4) }
            }
            d[k] = v;
        }
    }
    for j in (0..ny).rev() {
        for i in (0..nx).rev() {
            let k = j * nx + i;
            let mut v = d[k];
            if i + 1 < nx { v = v.min(d[k + 1] + 3) }
            if j + 1 < ny {
                v = v.min(d[k + nx] + 3);
                if i + 1 < nx { v = v.min(d[k + nx + 1] + 4) }
                if i > 0 { v = v.min(d[k + nx - 1] + 4) }
            }
            d[k] = v;
        }
    }
    d
}

/// The most open ground a taut circuit may enclose in one piece, square metres
/// ([`largest_open_m2`]): the judgement's bar, *"no wall with an unbuilt
/// patch over 1 ha"* (`TOWN_GENERATOR_JUDGEMENT.md` change 1). **The
/// judgement's figure**, not tuned.
pub const OPEN_PATCH_MAX_M2: f64 = 10_000.0;
/// How far from every lot ground counts as open in [`largest_open_m2`],
/// metres: the census's own reach (`town_river_census.rs::UNBUILT_REACH_M`,
/// a deep burgage plot's yard), so the hug and the audit measure the same
/// thing, here against lots instead of the buildings not yet built.
pub const OPEN_REACH_M: f64 = 40.0;

/// **Not the reference** (Ruling FE item 1): the largest 4-connected piece of
/// ground inside the closed loop `ring` that is over [`OPEN_REACH_M`] from
/// every one of `lots` and is not water (`Site::is_water`, or within half the
/// river's width and a cell of a river site's centreline), square metres, on
/// an [`OUTLINE_CELL_M`] grid. The census measures the finished town the
/// same way (`town_river_census.rs::unbuilt_inside_wall`); [`hug_wall`] reads
/// this before it builds a taut circuit, so a straight run never walls an
/// empty field. 0 for a ring under three points.
pub fn largest_open_m2(ring: &[Vec2], lots: &[&[Vec2]], site: &Site) -> f64 {
    if ring.len() < 3 {
        return 0.0;
    }
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in ring {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    let c = OUTLINE_CELL_M;
    let nx = ((x1 - x0) / c).ceil() as usize + 1;
    let ny = ((y1 - y0) / c).ceil() as usize + 1;
    let ctr = |i: usize, j: usize| Vec2::new(x0 + (i as f64 + 0.5) * c, y0 + (j as f64 + 0.5) * c);
    let cell = |p: Vec2| -> Option<usize> {
        let (i, j) = (((p.x - x0) / c).floor(), ((p.y - y0) / c).floor());
        (i >= 0.0 && j >= 0.0 && (i as usize) < nx && (j as usize) < ny).then(|| j as usize * nx + i as usize)
    };
    let mut occ = vec![false; nx * ny];
    for poly in lots.iter().filter(|p| p.len() >= 3) {
        for q in poly.iter() {
            if let Some(k) = cell(*q) {
                occ[k] = true;
            }
        }
        let (mut a0, mut b0, mut a1, mut b1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
        for q in poly.iter() {
            a0 = a0.min(q.x);
            b0 = b0.min(q.y);
            a1 = a1.max(q.x);
            b1 = b1.max(q.y);
        }
        let (i0, i1) = (((a0 - x0) / c).floor().max(0.0) as usize, (((a1 - x0) / c).floor().max(0.0) as usize).min(nx - 1));
        let (j0, j1) = (((b0 - y0) / c).floor().max(0.0) as usize, (((b1 - y0) / c).floor().max(0.0) as usize).min(ny - 1));
        for j in j0..=j1 {
            for i in i0..=i1 {
                if point_in_poly(ctr(i, j), poly) {
                    occ[j * nx + i] = true;
                }
            }
        }
    }
    let d = chamfer_grid(nx, ny, &|k| occ[k]);
    let reach = (OPEN_REACH_M / c * 3.0).round() as u32;
    let rk = (site.kind == "river" || site.kind == "riverthrough") && site.river.len() >= 2;
    let open: Vec<bool> = (0..nx * ny)
        .map(|k| {
            if d[k] <= reach {
                return false;
            }
            let q = ctr(k % nx, k / nx);
            point_in_poly(q, ring) && !site.is_water(q) && !(rk && site.river_dist(q) < site.river_w / 2.0 + c)
        })
        .collect();
    let mut seen = vec![false; nx * ny];
    let mut best = 0usize;
    for k0 in 0..nx * ny {
        if !open[k0] || seen[k0] {
            continue;
        }
        let (mut n, mut st) = (0usize, vec![k0]);
        seen[k0] = true;
        while let Some(k) = st.pop() {
            n += 1;
            let (i, j) = (k % nx, k / nx);
            let mut push = |kk: usize| {
                if open[kk] && !seen[kk] {
                    seen[kk] = true;
                    st.push(kk);
                }
            };
            if i > 0 { push(k - 1) }
            if i + 1 < nx { push(k + 1) }
            if j > 0 { push(k - nx) }
            if j + 1 < ny { push(k + nx) }
        }
        best = best.max(n);
    }
    best as f64 * c * c
}

/// The pocket caps [`hug_wall`] tries in turn, as fractions of
/// [`TAUT_POCKET_MAX_M2`]: the full cap, a quarter, and none (the traced
/// outline in straight runs). A circuit whose open ground passes
/// [`OPEN_PATCH_MAX_M2`] is pulled less taut. **A labelled judgement**: three
/// tries are enough to tell a pocket the taut run made from open ground the
/// outline itself holds (which the last try keeps, as before Ruling FE).
pub const TAUT_POCKET_STEPS: [f64; 3] = [1.0, 0.25, 0.0];

/// **Not the reference** (2026-11-15, the coordinator's defect (b) on seed
/// 12345: a refitted wall round a large unbuilt patch between two lobes of a
/// river town). The outline of the built mass grown by `pad`, with every gap
/// narrower than `2 * CLOSE_R_M` closed over and every wider one left out: a
/// morphological closing on an [`OUTLINE_CELL_M`] grid (lots filled, street
/// samples as points; dilate by [`CLOSE_R_M`], fill the holes, erode back to
/// `pad`), traced as one loop (Moore neighbours) and simplified to 2 m. With
/// the shoelace orientation of [`envelope`]'s output.
///
/// **Why not [`envelope`]**: a star about the mass's centre keeps the
/// farthest point in each direction, so a town shaped like a U or an L walls
/// the open ground inside its bend; a closing follows the bend. **Why not a
/// convex hull** (the reference's spanning circuit): it walls every bay.
///
/// Returns the loop and the centres of the occupied cells it leaves out: the
/// minor pieces when the closed mass falls apart (a stray lot or two more
/// than `2 * CLOSE_R_M` from the town, together at most
/// [`OUTLINE_MINOR_SHARE`] of its occupied cells), which stay outside the
/// wall as a suburb does. `None` when the mass is empty, when `pad` is not
/// under [`CLOSE_R_M`], when the town falls apart into quarters larger than
/// that (one loop cannot enclose both without walling the gap), or when
/// `keep` (the market square's centre) is not in the loop's piece. Must never
/// return a loop that leaves out `keep` or a lot of the largest piece.
pub fn outline(polys: &[&[Vec2]], pts: &[Vec2], pad: f64, keep: Option<Vec2>) -> Option<(Vec<Vec2>, Vec<Vec2>)> {
    if pad >= CLOSE_R_M || (polys.is_empty() && pts.is_empty()) {
        return None;
    }
    let all = polys.iter().flat_map(|p| p.iter()).chain(pts.iter());
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for p in all {
        x0 = x0.min(p.x);
        y0 = y0.min(p.y);
        x1 = x1.max(p.x);
        y1 = y1.max(p.y);
    }
    let m = CLOSE_R_M + 3.0 * OUTLINE_CELL_M;
    let (x0, y0) = (x0 - m, y0 - m);
    let nx = ((x1 + m - x0) / OUTLINE_CELL_M).ceil() as usize + 1;
    let ny = ((y1 + m - y0) / OUTLINE_CELL_M).ceil() as usize + 1;
    let ctr = |i: usize, j: usize| Vec2::new(x0 + (i as f64 + 0.5) * OUTLINE_CELL_M, y0 + (j as f64 + 0.5) * OUTLINE_CELL_M);
    let cell = |p: Vec2| -> (usize, usize) {
        let i = ((p.x - x0) / OUTLINE_CELL_M).floor().max(0.0) as usize;
        let j = ((p.y - y0) / OUTLINE_CELL_M).floor().max(0.0) as usize;
        (i.min(nx - 1), j.min(ny - 1))
    };
    // The occupied cells: every lot (its cells and its corners) and every point.
    let mut occ = vec![false; nx * ny];
    for poly in polys.iter().filter(|p| p.len() >= 3) {
        let (mut a, mut b) = (cell(poly[0]), cell(poly[0]));
        for q in poly.iter() {
            let (i, j) = cell(*q);
            occ[j * nx + i] = true;
            a = (a.0.min(i), a.1.min(j));
            b = (b.0.max(i), b.1.max(j));
        }
        for j in a.1..=b.1 {
            for i in a.0..=b.0 {
                if point_in_poly(ctr(i, j), poly) {
                    occ[j * nx + i] = true;
                }
            }
        }
    }
    for q in pts {
        let (i, j) = cell(*q);
        occ[j * nx + i] = true;
    }
    let chamfer = |seed: &dyn Fn(usize) -> bool| chamfer_grid(nx, ny, seed);
    let units = |metres: f64| (metres / OUTLINE_CELL_M * 3.0).round() as u32;
    let d_occ = chamfer(&|k| occ[k]);
    let dilated: Vec<bool> = d_occ.iter().map(|&v| v <= units(CLOSE_R_M)).collect();
    // Fill the holes: outside is what the box border reaches through open cells.
    let mut outside = vec![false; nx * ny];
    let mut stack: Vec<usize> = Vec::new();
    for i in 0..nx {
        stack.push(i);
        stack.push((ny - 1) * nx + i);
    }
    for j in 0..ny {
        stack.push(j * nx);
        stack.push(j * nx + nx - 1);
    }
    while let Some(k) = stack.pop() {
        if outside[k] || dilated[k] {
            continue;
        }
        outside[k] = true;
        let (i, j) = (k % nx, k / nx);
        if i > 0 { stack.push(k - 1) }
        if i + 1 < nx { stack.push(k + 1) }
        if j > 0 { stack.push(k - nx) }
        if j + 1 < ny { stack.push(k + nx) }
    }
    // Erode back to `pad` beyond the mass.
    let d_out = chamfer(&|k| outside[k]);
    let keep_u = units(CLOSE_R_M - pad);
    let eroded: Vec<bool> = (0..nx * ny).map(|k| !outside[k] && d_out[k] > keep_u).collect();
    // An opening by [`OUTLINE_OPEN_CELLS`]: no neck or spur thinner than
    // that survives, so the traced loop never runs down one side of a
    // one-cell corridor and back up the other (a loop touching itself, which
    // the circuit's smoothing turns into a ring that crosses itself).
    let open_u = 3 * OUTLINE_OPEN_CELLS;
    let d_in = chamfer(&|k| !eroded[k]);
    let core: Vec<bool> = (0..nx * ny).map(|k| d_in[k] > open_u).collect();
    let d_core = chamfer(&|k| core[k]);
    let shape: Vec<bool> = (0..nx * ny).map(|k| d_core[k] <= open_u).collect();
    // Its 4-connected pieces; the one with the most occupied cells is the town.
    let mut comp = vec![usize::MAX; nx * ny];
    let mut occ_in: Vec<usize> = Vec::new();
    for k0 in 0..nx * ny {
        if !shape[k0] || comp[k0] != usize::MAX {
            continue;
        }
        let id = occ_in.len();
        occ_in.push(0);
        let mut st = vec![k0];
        comp[k0] = id;
        while let Some(k) = st.pop() {
            occ_in[id] += usize::from(occ[k]);
            let (i, j) = (k % nx, k / nx);
            let mut push = |kk: usize| {
                if shape[kk] && comp[kk] == usize::MAX {
                    comp[kk] = id;
                    st.push(kk);
                }
            };
            if i > 0 { push(k - 1) }
            if i + 1 < nx { push(k + 1) }
            if j > 0 { push(k - nx) }
            if j + 1 < ny { push(k + nx) }
        }
    }
    let best = (0..occ_in.len()).max_by_key(|&c| (occ_in[c], usize::MAX - c))?;
    // `keep` (the market square) must be in the loop, never a dropped piece.
    if let Some(k) = keep {
        let (i, j) = cell(k);
        if comp[j * nx + i] != best {
            return None;
        }
    }
    let total: usize = occ_in.iter().sum();
    if (total - occ_in[best]) as f64 > OUTLINE_MINOR_SHARE * total as f64 {
        return None;
    }
    // The occupied cells of the minor pieces, left outside the loop.
    let dropped: Vec<Vec2> = (0..nx * ny)
        .filter(|&k| occ[k] && shape[k] && comp[k] != best)
        .map(|k| ctr(k % nx, k / nx))
        .collect();
    let inside = |i: i64, j: i64| i >= 0 && j >= 0 && (i as usize) < nx && (j as usize) < ny && comp[j as usize * nx + i as usize] == best;
    // Moore-neighbour trace of the piece's outer boundary, from its first
    // cell in raster order (its west neighbour is outside), clockwise on the
    // screen (y down), stopping on Jacob's criterion.
    let start = (0..nx * ny).find(|&k| comp[k] == best)?;
    let (si, sj) = ((start % nx) as i64, (start / nx) as i64);
    /// The eight Moore neighbours as `(di, dj)`, east first and then clockwise on the screen (y down); the trace's direction index counts round this table.
    const DIRS: [(i64, i64); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
    let mut loop_cells: Vec<(i64, i64)> = vec![(si, sj)];
    let (mut ci, mut cj, mut back) = (si, sj, 4usize);
    let start_back = back;
    for _ in 0..4 * nx * ny {
        let mut next = None;
        for t in 1..=8 {
            let k = (back + t) % 8;
            let (ni, nj) = (ci + DIRS[k].0, cj + DIRS[k].1);
            if inside(ni, nj) {
                // The cell checked just before, seen from the new cell.
                let (pi, pj) = (ci + DIRS[(k + 7) % 8].0, cj + DIRS[(k + 7) % 8].1);
                let nb = DIRS.iter().position(|&dd| dd == (pi - ni, pj - nj)).unwrap_or(4);
                next = Some((ni, nj, nb));
                break;
            }
        }
        let Some((ni, nj, nb)) = next else { break };
        if (ni, nj) == (si, sj) && nb == start_back {
            break;
        }
        ci = ni;
        cj = nj;
        back = nb;
        if (ci, cj) == (si, sj) {
            continue;
        }
        loop_cells.push((ci, cj));
    }
    if loop_cells.len() < 6 {
        return None;
    }
    let mut ring: Vec<Vec2> = loop_cells.iter().map(|&(i, j)| ctr(i as usize, j as usize)).collect();
    ring = simplify(&ring, 2.0);
    if ring.len() < 6 {
        return None;
    }
    if poly_area(&ring) < 0.0 {
        ring.reverse();
    }
    Some((ring, dropped))
}

/// The most unbuilt ground [`tauten`] may enclose under one straight run, square
/// metres: the area between a run and the stretch of [`outline`] (or
/// [`envelope`]) it replaces. **A labelled judgement** (Ruling FE item 1, owner
/// 2026-11-15: a taut wall, accepting *"about a fifth more open ground inside
/// the wall"*): under the judgement's bar of no unbuilt patch over 1 ha inside
/// the wall (`TOWN_GENERATOR_JUDGEMENT.md` change 1, measured by
/// `town_river_census.rs::unbuilt_inside_wall`, which counts only ground over
/// 40 m from every building), so a pocket larger than this keeps its
/// re-entrant corner. Chosen on the census at 384 (three seeds, 31 walled
/// towns of 1 500 and up, 2026-11-15): 3 000 m2 gave a wall-to-hull median of
/// 1.09 and 5 000 m2 1.07, both over the judgement's 1.06; 8 000 m2 gave 1.04
/// and 12 000 m2 1.03, with two and four walls over a 1 ha patch before the
/// open-ground guard ([`taut_hull`]) was added.
pub const TAUT_POCKET_MAX_M2: f64 = 8_000.0;
/// The shortest curtain run [`tauten`] leaves between two convex towers,
/// metres. **A labelled judgement** from the judgement's *"straight curtain runs
/// of roughly 40 to 100 m between towers"* (change 1), its lower end; it also
/// meets the vertex bar (at most one vertex per 35 m of wall).
pub const TAUT_MIN_RUN_M: f64 = 40.0;
/// The longest curtain run between two towers, metres
/// ([`subdivide_runs`]): a longer straight run gets towers at equal steps.
/// **A labelled judgement**, the upper end of the judgement's 40-100 m, less a
/// tenth so a run just over it is not split into two 50 m halves needlessly.
pub const TAUT_MAX_RUN_M: f64 = 90.0;
/// The sharpest turn [`tauten`] may make at a tower it creates by extending two
/// runs to meet, radians (75 degrees). **A labelled judgement**: a corner
/// turned further than this is a spike, which a builder would bevel; the
/// circuit builder's own `corner_cut` bevels interior angles under 1.75 rad
/// (100 degrees), which a 75-degree turn (105-degree interior) stays clear of.
pub const TAUT_MAX_TURN: f64 = 75.0 * PI / 180.0;
/// The tolerance a taut circuit's runs and bank walk are simplified to,
/// metres (`fortify::build_wall_from_mass` with `BuiltMass::taut`): it drops the
/// circuit builder's 8 m resampling of a straight run and the cell steps of a
/// bank, and moves no point of the wall more than this. **A labelled
/// judgement**: under [`MIN_MARGIN_M`], so the margin test absorbs it.
pub const TAUT_SIMPLIFY_M: f64 = 1.0;

/// **Not the reference** (Ruling FE item 1, owner 2026-11-15, refining Ruling
/// EW item 1: *"Wall: taut. Straight curtain runs between towers"*). The
/// shortest-looking circuit round `ring` (a closed outline of the built mass,
/// [`outline`] or [`envelope`]) that never moves a point of it inward: straight
/// runs of at least [`TAUT_MIN_RUN_M`] between towers, and a re-entrant corner
/// only where straightening it would enclose more than `pocket_max` square
/// metres of ground the outline left out.
///
/// **Why.** The traced outline follows every bay of the built area in a
/// scalloped line of about 390 vertices, 17 % longer (median) than its own
/// convex hull (the judgement's measure, `TOWN_GENERATOR_JUDGEMENT.md` change
/// 1). A wall was paid for by the metre, which is Ruling EW item 1's own
/// reason for hugging, so a hug that spends more wall to enclose less ground
/// contradicts it.
///
/// **How.** Greedy, cheapest first, by the ground each step adds; two steps,
/// both of which only ever move the line outward:
/// - **fill a re-entrant**: a reflex vertex is dropped, its two runs replaced
///   by the chord between their far ends (adds the triangle outside);
/// - **merge a short run**: a run under [`TAUT_MIN_RUN_M`] between two convex
///   vertices is removed by extending its neighbours until they meet (adds the
///   triangle beyond it), unless that turns sharper than [`TAUT_MAX_TURN`].
///
/// Each run carries the ground it has added (its pocket); a step whose
/// merged pocket would pass `pocket_max` is not taken. A step whose new runs
/// would cross the loop or swallow one of its vertices is not taken either.
/// Stops when no step is allowed. Returns `ring` itself under four points.
///
/// **Must never** move a point of `ring` inward (every result point is on or
/// outside it), return a loop that crosses itself, or fill a pocket larger
/// than `pocket_max`.
pub fn tauten(ring: &[Vec2], pocket_max: f64) -> Vec<Vec2> {
    let mut v: Vec<Vec2> = Vec::with_capacity(ring.len());
    for p in ring {
        if v.last().is_none_or(|q: &Vec2| q.dist(*p) > 1e-6) {
            v.push(*p);
        }
    }
    while v.len() > 1 && v[0].dist(v[v.len() - 1]) <= 1e-6 {
        v.pop();
    }
    if v.len() < 4 {
        return ring.to_vec();
    }
    let orient = poly_area(&v).signum();
    if orient == 0.0 {
        return ring.to_vec();
    }
    // `pocket[i]` is the ground run `i` (from `v[i]` to `v[i + 1]`) has added.
    let mut pocket = vec![0.0f64; v.len()];
    let tri = |a: Vec2, b: Vec2, c: Vec2| ((b - a).cross(c - a) / 2.0).abs();
    // The turn at `b` on the path a-b-c, signed so a convex vertex is positive.
    let turn = |a: Vec2, b: Vec2, c: Vec2| (b - a).cross(c - b) * orient;
    // Whether segment p-q properly crosses a run of `v` other than the runs
    // `skip` names (by their start index), or has a vertex other than
    // `own` strictly inside triangle `t`.
    let blocked = |v: &[Vec2], segs: &[(Vec2, Vec2)], skip: &[usize], t: [Vec2; 3], own: &[usize]| -> bool {
        let n = v.len();
        for i in 0..n {
            if !skip.contains(&i) {
                for &(p, q) in segs {
                    if let Some(h) = seg_int(p, q, v[i], v[(i + 1) % n])
                        && h.t > 1e-9
                        && h.t < 1.0 - 1e-9
                        && h.u > 1e-9
                        && h.u < 1.0 - 1e-9
                    {
                        return true;
                    }
                }
            }
            if !own.contains(&i) {
                let (a, b, c) = (t[0], t[1], t[2]);
                let s1 = (b - a).cross(v[i] - a);
                let s2 = (c - b).cross(v[i] - b);
                let s3 = (a - c).cross(v[i] - c);
                if (s1 > 1e-9 && s2 > 1e-9 && s3 > 1e-9) || (s1 < -1e-9 && s2 < -1e-9 && s3 < -1e-9) {
                    return true;
                }
            }
        }
        false
    };
    // One step: `Fill(i)` drops reflex vertex `i`; `Merge(i, x)` replaces
    // run `i` (vertices `i`, `i + 1`) by the meeting point `x`.
    /// One move of the taut-wall loop: `Fill(i)` drops reflex vertex `i`; `Merge(i, x)` replaces the run of vertices `i` and `i + 1` by the meeting point `x`.
    #[derive(Clone, Copy)]
    enum Step {
        Fill(usize),
        Merge(usize, Vec2),
    }
    loop {
        let n = v.len();
        if n <= 4 {
            break;
        }
        let at = |k: usize| v[k % n];
        let mut cands: Vec<(f64, Step)> = Vec::new();
        for i in 0..n {
            let (u, c, w) = (at(i + n - 1), at(i), at(i + 1));
            if turn(u, c, w) <= 0.0 {
                let add = tri(u, c, w);
                if pocket[(i + n - 1) % n] + pocket[i] + add <= pocket_max {
                    cands.push((add, Step::Fill(i)));
                }
            }
            let (v0, v1, v2, v3) = (at(i + n - 1), at(i), at(i + 1), at(i + 2));
            if v1.dist(v2) < TAUT_MIN_RUN_M && turn(v0, v1, v2) > 0.0 && turn(v1, v2, v3) > 0.0 {
                let (d1, d2) = (v1 - v0, v2 - v3);
                let den = d1.cross(d2);
                if den.abs() > 1e-12 {
                    // v1 + d1 * t = v2 + d2 * s, both forward (t, s >= 0).
                    let t = (v2 - v1).cross(d2) / den;
                    let s = (v2 - v1).cross(d1) / den;
                    let x = v1 + d1 * t;
                    let ang = js_acos_clamped(d1.norm().dot((v3 - x).norm()));
                    if t >= 0.0 && s >= 0.0 && ang <= TAUT_MAX_TURN {
                        let add = tri(v1, x, v2);
                        let half = pocket[i] / 2.0 + add / 2.0;
                        if pocket[(i + n - 1) % n] + half <= pocket_max && pocket[(i + 1) % n] + half <= pocket_max {
                            cands.push((add, Step::Merge(i, x)));
                        }
                    }
                }
            }
        }
        cands.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut done = false;
        for (add, step) in cands {
            match step {
                Step::Fill(i) => {
                    let (ip, inx) = ((i + n - 1) % n, (i + 1) % n);
                    let (u, w) = (v[ip], v[inx]);
                    if blocked(&v, &[(u, w)], &[(ip + n - 1) % n, ip, i, inx], [u, v[i], w], &[ip, i, inx]) {
                        continue;
                    }
                    let merged = pocket[ip] + pocket[i] + add;
                    pocket[ip] = merged;
                    v.remove(i);
                    pocket.remove(i);
                }
                Step::Merge(i, x) => {
                    let (ip, i2) = ((i + n - 1) % n, (i + 1) % n);
                    let (v0, v3) = (v[ip], v[(i + 2) % n]);
                    if blocked(&v, &[(v0, x), (x, v3)], &[(ip + n - 1) % n, ip, i, i2, (i + 2) % n], [v[i], x, v[i2]], &[ip, i, i2, (i + 2) % n]) {
                        continue;
                    }
                    let half = pocket[i] / 2.0 + add / 2.0;
                    pocket[ip] += half;
                    pocket[i2] += half;
                    v[i] = x;
                    // Run `i` (now x -> v3) takes run `i2`'s pocket.
                    pocket[i] = pocket[i2];
                    v.remove(i2);
                    pocket.remove(i2);
                }
            }
            done = true;
            break;
        }
        if !done {
            break;
        }
    }
    v
}

/// **Not the reference** (Ruling FE item 1): `pts` (a stretch of a closed
/// loop whose shoelace sign is `orient`) simplified like `geom::simplify`
/// (Douglas-Peucker to `tol` metres), but a point may be dropped only when
/// the chord that replaces it passes **outside** it (on the side away from
/// the loop's interior) or through it: the line moves outward by at most
/// `tol` and never inward. Why: a taut circuit's runs and its bank walk are
/// simplified after the margin a lot or street is owed was met, and a plain
/// simplify pulled the bank walk a metre landward, across the end of a
/// street at the shore (seed 42, 5 000, inland, `wallhug/tests.rs`'s gate
/// test, 2026-11-15). The first and last points stay. With `closed` the
/// stretch is the whole loop: its first point is repeated at the end for the
/// test and not returned twice.
pub fn simplify_out(pts: &[Vec2], tol: f64, orient: f64, closed: bool) -> Vec<Vec2> {
    let mut p: Vec<Vec2> = pts.to_vec();
    if closed && !p.is_empty() {
        p.push(p[0]);
    }
    if p.len() < 3 {
        return pts.to_vec();
    }
    let last = p.len() - 1;
    let mut keep = vec![false; p.len()];
    keep[0] = true;
    keep[last] = true;
    let mut stack = vec![(0usize, last)];
    while let Some((a, b)) = stack.pop() {
        if b <= a + 1 {
            continue;
        }
        let (pa, pb) = (p[a], p[b]);
        let len = pa.dist(pb).max(1e-9);
        // Worst point: the one the chord would leave outside (inward
        // deviation), else the one farthest from it.
        let (mut worst, mut wi, mut out) = (-1.0f64, a + 1, false);
        for i in (a + 1)..b {
            let side = (pb - pa).cross(p[i] - pa) * orient / len;
            let d = dist_pt_seg(p[i], pa, pb);
            let is_out = side < -1e-6;
            if (is_out && !out) || (is_out == out && d > worst) {
                worst = d;
                wi = i;
                out = is_out;
            }
        }
        if out || worst > tol {
            keep[wi] = true;
            stack.push((a, wi));
            stack.push((wi, b));
        }
    }
    let mut r: Vec<Vec2> = p.iter().zip(&keep).filter(|(_, k)| **k).map(|(q, _)| *q).collect();
    if closed {
        r.pop();
    }
    r
}

/// `acos` of `c` clamped to [-1, 1], for [`tauten`]'s turn test. Not a ported
/// expression; the helper is used so that every device draws the same wall (Ruling LE).
fn js_acos_clamped(c: f64) -> f64 {
    js_acos(c.clamp(-1.0, 1.0))
}

/// `ring` (a closed loop) with every run longer than [`TAUT_MAX_RUN_M`] split
/// into equal runs no longer than it, so a tower stands at least every
/// [`TAUT_MAX_RUN_M`] metres: the viewer draws a round tower at every vertex of
/// a curtain (`urban_layout_draw.gd`'s `_draw_wall`). `closed` false treats
/// `ring` as an open line (a land arc or a bank walk). The added points are on
/// the runs, so the wall's line does not move.
pub fn subdivide_runs(ring: &[Vec2], closed: bool) -> Vec<Vec2> {
    let n = ring.len();
    if n < 2 {
        return ring.to_vec();
    }
    let last = if closed { n } else { n - 1 };
    let mut out = Vec::with_capacity(n * 2);
    for i in 0..last {
        let (a, b) = (ring[i], ring[(i + 1) % n]);
        let k = (a.dist(b) / TAUT_MAX_RUN_M).ceil().max(1.0) as usize;
        for j in 0..k {
            out.push(a.lerp(b, j as f64 / k as f64));
        }
    }
    if !closed {
        out.push(ring[n - 1]);
    }
    out
}

/// **Not the reference** (Ruling FE item 1): the traced `hull` pulled taut
/// ([`tauten`]) with the first pocket cap of [`TAUT_POCKET_STEPS`] (times
/// `pocket_max`) whose circuit encloses no open piece over
/// [`OPEN_PATCH_MAX_M2`] ([`largest_open_m2`] against `lots`), and `true`.
/// When no cap does, the open ground is the traced outline's own (the
/// outline closes gaps under `2 * CLOSE_R_M` wide, and a long one can hold
/// more than a hectare), so the full cap's circuit is returned, the tautest,
/// with `false`; [`hug_wall`] then tries its other circuits first. Must never
/// return `true` for a circuit over the bar, or pull less taut than the first
/// cap that meets it.
pub fn taut_hull(hull: &[Vec2], lots: &[&[Vec2]], site: &Site, pocket_max: f64) -> (Vec<Vec2>, bool) {
    for step in TAUT_POCKET_STEPS {
        let taut = tauten(hull, pocket_max * step);
        if largest_open_m2(&taut, lots, site) <= OPEN_PATCH_MAX_M2 {
            return (taut, true);
        }
    }
    (tauten(hull, pocket_max * TAUT_POCKET_STEPS[0]), false)
}

/// The first proper crossing of the closed loop `ring` with itself: edges
/// `a < b`, not adjacent, whose interiors cross (a touch at an end, as at a
/// repeated vertex, is not a crossing), and the crossing point.
fn first_crossing(ring: &[Vec2]) -> Option<(usize, usize, Vec2)> {
    let n = ring.len();
    for a in 0..n {
        for b in (a + 2)..n {
            if a == 0 && b == n - 1 {
                continue;
            }
            if let Some(h) = seg_int(ring[a], ring[(a + 1) % n], ring[b], ring[(b + 1) % n])
                && h.t > 1e-6
                && h.t < 1.0 - 1e-6
                && h.u > 1e-6
                && h.u < 1.0 - 1e-6
            {
                return Some((a, b, h.pt));
            }
        }
    }
    None
}

/// The step, metres, [`shore_snap`] samples a ring at: the census's own wall
/// sample (`town_river_census::harbour_front_audit`, every 4 m), so a ring
/// this leaves dry reads dry there too.
pub const SHORE_STEP_M: f64 = 4.0;

/// How far inside the dry cell, metres, [`shore_snap`] sets a point it takes
/// off the water. **A labelled judgement**: half a metre, a wall's face on
/// the shoreline (the drawn wall's own width then stands over the water's
/// edge, as a sea wall does) and clear of the cell edge's rounding.
pub const SHORE_INSET_M: f64 = 0.5;

/// The farthest, metres, [`shore_snap`] moves a point to dry ground. **A
/// labelled judgement**: about two of the 22 m water cells the host supplies
/// (`cartalith_civ`'s water context); a ring further out than that is a wall
/// across a bay, not a wall grazing the shore, and is left as it is.
pub const SHORE_MAX_M: f64 = 45.0;

/// The most times [`shore_snap`] re-samples its own result, the step halving
/// each time down to [`SHORE_FINE_M`] (4, 2, 1 ... 0.125 m, then 0.125 m
/// again): a chord between two snapped points can still clip the corner of a
/// wet cell on a staircased shore, and each pass snaps what is left, nearer
/// the corner. It stops at the first pass that finds nothing wet.
const SHORE_PASSES: usize = 12;

/// The finest step, metres, [`shore_snap`] samples at, and the step its
/// final dryness test reads every chord at: a quarter of
/// [`SHORE_INSET_M`], so the corner a chord between two inset points clips
/// (a triangle half a metre a side) is sampled at least once.
const SHORE_FINE_M: f64 = 0.125;

/// The most, metres, [`shore_snap`]'s tidy pass lets a dropped vertex stand
/// off the chord that replaces it. **A labelled judgement**: about a wall's
/// own width, so the snapped run loses the 22 m staircase's zigzag (each
/// sample snapped to whichever cell face is nearest) without moving the wall
/// visibly; a chord is kept only where it stays dry.
pub const SHORE_TIDY_M: f64 = 3.0;

/// **Not the reference** (2026-11-17, Ruling FK's left item (iii), the wall
/// rings over open water; rides `urban_wall_hug`): `ring` with every stretch
/// that stands in an open-water cell of the site's water context
/// (`WaterCtx::open_water`, the sea and lakes the City Viewer draws) moved
/// onto the shore: each sample, every [`SHORE_STEP_M`] along the ring, that
/// lies in a wet cell goes to the nearest point of the nearest dry cell,
/// [`SHORE_INSET_M`] inside it. The ring's own vertices are kept where they
/// are dry, so a stretch on land is unchanged.
///
/// **Why.** The fitted wall stands its clearance outside the built mass, and
/// a harbour town builds to within a metre or two of its water, so where the
/// mass meets the sea the wall's clearance lies over the water (census
/// 2026-11-17, `docs/evidence/town-leftovers-2026-11-17/`: four rings, 8 to
/// 464 m of wall in the water, up to about 19 m deep). The circuit builder
/// (`fortify::build_wall_from_mass`) clips a hull to the land only on a
/// coast site; on a river site its land test is the river's bank, so a
/// river-mouth town's sea side was never clipped. The earlier attempt (a pull
/// of whole vertices inland, `0e4af349`) moved no ring out of the water and
/// walled an empty field; this moves only the wet samples, by at most
/// [`SHORE_MAX_M`].
///
/// Returns `None` (keep `ring`) when the site has no open-water raster, no
/// sample is wet, a wet sample has no dry cell within [`SHORE_MAX_M`], the
/// result still has a chord in the water at [`SHORE_FINE_M`] after
/// [`SHORE_PASSES`] and the corner detour, or it would cross itself. **Must never** move a dry
/// vertex, move a point farther than [`SHORE_MAX_M`], or return a ring with
/// a chord in open water or one that crosses itself.
pub fn shore_snap(ring: &[Vec2], site: &Site) -> Option<Vec<Vec2>> {
    let w = site.water_ctx()?;
    let open = w.open_water.as_deref().filter(|o| o.len() == w.mw * w.mh)?;
    shore_snap_on(ring, w, open)
}

/// [`shore_snap`] against any raster of the site's water context `w`:
/// `open` is one byte a cell, `1` water. [`shore_snap`] passes the open-water
/// raster; [`wall_off_water`] (Ruling HN) passes the whole mask, the town's
/// own river band included.
fn shore_snap_on(ring: &[Vec2], w: &crate::site::WaterCtx, open: &[u8]) -> Option<Vec<Vec2>> {
    let c = w.cell_m;
    if ring.len() < 3 || !(c > 0.0) {
        return None;
    }
    let wet = |p: Vec2| {
        let (i, j) = ((p.x / c).floor(), (p.y / c).floor());
        i >= 0.0 && j >= 0.0 && (i as usize) < w.mw && (j as usize) < w.mh && open[j as usize * w.mw + i as usize] == 1
    };
    let reach = (SHORE_MAX_M / c).ceil() as i64 + 1;
    let to_dry = |p: Vec2| -> Option<Vec2> {
        let (ci, cj) = ((p.x / c).floor() as i64, (p.y / c).floor() as i64);
        let mut best: Option<(f64, Vec2)> = None;
        for j in (cj - reach).max(0)..=(cj + reach).min(w.mh as i64 - 1) {
            for i in (ci - reach).max(0)..=(ci + reach).min(w.mw as i64 - 1) {
                if open[j as usize * w.mw + i as usize] == 1 {
                    continue;
                }
                let (x0, y0) = (i as f64 * c, j as f64 * c);
                let q = Vec2::new(p.x.clamp(x0 + SHORE_INSET_M, x0 + c - SHORE_INSET_M), p.y.clamp(y0 + SHORE_INSET_M, y0 + c - SHORE_INSET_M));
                let d = q.dist(p);
                if best.is_none_or(|(bd, _)| d < bd) {
                    best = Some((d, q));
                }
            }
        }
        best.filter(|&(d, _)| d <= SHORE_MAX_M).map(|(_, q)| q)
    };
    let mut r = ring.to_vec();
    let mut moved = false;
    let mut step = SHORE_STEP_M;
    // A chord that stays dry at [`SHORE_FINE_M`], for the tidy pass and the
    // final test.
    let dry_chord = |a: Vec2, b: Vec2| {
        let n = (a.dist(b) / SHORE_FINE_M).ceil().max(1.0) as usize;
        (0..=n).all(|t| !wet(a.lerp(b, t as f64 / n as f64)))
    };
    for _ in 0..SHORE_PASSES {
        let mut out: Vec<Vec2> = Vec::with_capacity(r.len());
        let mut any = false;
        for k in 0..r.len() {
            let (a, b) = (r[k], r[(k + 1) % r.len()]);
            out.push(if wet(a) {
                any = true;
                to_dry(a)?
            } else {
                a
            });
            let n = (a.dist(b) / step).ceil().max(1.0) as usize;
            for t in 1..n {
                let p = a.lerp(b, t as f64 / n as f64);
                if wet(p) {
                    any = true;
                    out.push(to_dry(p)?);
                }
            }
        }
        if !any {
            break;
        }
        moved = true;
        // Consecutive duplicates (two samples snapped to one corner) dropped.
        out.dedup_by(|x, y| x.dist(*y) < 1e-6);
        r = out;
        step = (step / 2.0).max(SHORE_FINE_M);
    }
    if !moved {
        return None;
    }
    // A chord the passes left clipping a wet cell's corner (two snapped
    // points in dry cells that touch only at that corner, so no point between
    // them is dry and the passes cannot converge; 246371 #0 at 2 048 x 1311,
    // 2026-11-17) is replaced by the L through one of its two axis corners,
    // whichever keeps both legs dry; with neither, the ring is kept as it was.
    let mut k = 0;
    while k < r.len() {
        let (a, b) = (r[k], r[(k + 1) % r.len()]);
        if !dry_chord(a, b) {
            let via = [Vec2::new(a.x, b.y), Vec2::new(b.x, a.y)].into_iter().find(|&q| dry_chord(a, q) && dry_chord(q, b))?;
            r.insert(k + 1, via);
        }
        k += 1;
    }
    // The tidy pass: a vertex this function added (never one of `ring`'s own)
    // goes when the chord past it stays dry and it stands within
    // [`SHORE_TIDY_M`] of that chord.
    let own = |p: Vec2| ring.iter().any(|q| q.dist(p) < 1e-9);
    let mut k = 0;
    while k < r.len() && r.len() > 3 {
        let (a, v, b) = (r[(k + r.len() - 1) % r.len()], r[k], r[(k + 1) % r.len()]);
        if !own(v) && dist_pt_seg(v, a, b) <= SHORE_TIDY_M && dry_chord(a, b) {
            r.remove(k);
        } else {
            k += 1;
        }
    }
    if (0..r.len()).any(|k| !dry_chord(r[k], r[(k + 1) % r.len()])) || ring_self_crosses(&r) {
        return None;
    }
    Some(r)
}

/// [`shore_snap`] applied to a built wall (2026-11-17, Ruling FK's left
/// item (iii); `generate` calls it after [`hug_wall`], so it rides
/// `urban_wall_hug`): the ring set on the shore, and every gate kept on the
/// moved ring (a gate on a stretch that moved goes to the nearest point of
/// the new ring; one already on it stays). Nothing for a bastioned trace (its
/// ring is the gorge through the bastion throats, not the drawn wall), a wall
/// with no ring, or a ring [`shore_snap`] leaves as it is. Returns whether it
/// moved the ring.
pub fn snap_wall_to_shore(wall_state: &mut WallState, site: &Site) -> bool {
    if wall_state.style == "bastioned" {
        return false;
    }
    let Some(r) = wall_state.ring.as_deref().and_then(|r| shore_snap(r, site)) else {
        return false;
    };
    for gt in wall_state.gates.iter_mut() {
        gt.pt = nearest_on_ring(gt.pt, &r);
    }
    wall_state.ring = Some(r);
    true
}

/// How near a wet run of the wall a water gate must stand for the run to be
/// a gated river wall and stay ([`ring_off_water`]), metres. **A labelled
/// judgement**: `fortify::build_wall` refuses a second water gate within
/// 40 m of the first, so 15 m names one crossing and never its neighbour.
pub const WATER_GATE_KEEP_M: f64 = 15.0;

/// **Not the reference** (Ruling HN, owner 2026-11-23: no wall over the
/// map's water but a gated river wall; `GenOpts::bank_sites`): `ring` with
/// every run of vertices standing in the water (`wet`) taken out, so the wall
/// runs straight between the dry vertices either side, unless one of
/// `water_gates` stands within [`WATER_GATE_KEEP_M`] of the run (a circuit
/// that encloses its river crosses it at its water gates, and that run
/// stays). Each run is judged on its own, longest first: a run whose removal
/// would make the ring cross itself, or leave fewer than three vertices, is
/// tried vertex by vertex. Then (Ruling HQ) a wet vertex still standing goes
/// together with the run's dry neighbour before it, else after it, where
/// that leaves the ring uncrossed (the base of a spike); what cannot go even
/// then stays. `None` when no run is taken out (no vertex wet, every vertex wet,
/// or none can go): the ring is then kept as it is.
///
/// Why: the circuit builder closes a one-bank wall along "the bank" of the
/// town's own river (`fortify::town_bank`). Where that river ends in the box
/// (a tributary joining a wider river whose bank the town stands on), the
/// bank walk runs out to the river's end in mid-water and the ring went
/// with it: a spike of two walls several hundred metres into the river
/// (seed 912345 #2 and 246371 #8 at 384 cells: 1 188 and 1 320 m of wall in
/// the water, up to 396 m from the bank). [`shore_snap`] moves a point at
/// most [`SHORE_MAX_M`] and so left them. Must never move a dry vertex, and
/// takes one out only as a spike's base, with its wet tip (Ruling HQ).
pub fn ring_off_water(ring: &[Vec2], water_gates: &[Vec2], wet: &dyn Fn(Vec2) -> bool) -> Option<Vec<Vec2>> {
    let n = ring.len();
    let w: Vec<bool> = ring.iter().map(|&p| wet(p)).collect();
    let start = (0..n).find(|&i| !w[i])?;
    // The wet runs with no water gate on them, as (first vertex, length), walking from a dry vertex.
    let mut runs: Vec<(usize, usize)> = Vec::new();
    let mut k = 0;
    while k < n {
        let i = (start + k) % n;
        if !w[i] {
            k += 1;
            continue;
        }
        let len = (0..n).take_while(|&d| w[(i + d) % n]).count();
        // The run with the dry vertex before it and after it.
        let run: Vec<Vec2> = (0..len + 2).map(|d| ring[(i + n - 1 + d) % n]).collect();
        if !water_gates.iter().any(|&g| run.windows(2).any(|s| dist_pt_seg(g, s[0], s[1]) <= WATER_GATE_KEEP_M)) {
            runs.push((i, len));
        }
        k += len;
    }
    // Each run is taken out on its own account, longest first: one whose removal would make the ring cross
    // itself, or leave under three vertices, stays, and the others still go.
    runs.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    let mut gone = vec![false; n];
    let build = |gone: &[bool]| -> Vec<Vec2> { (0..n).filter(|&i| !gone[i]).map(|i| ring[i]).collect() };
    let mut any = false;
    for &(i, len) in &runs {
        (0..len).for_each(|d| gone[(i + d) % n] = true);
        let out = build(&gone);
        if out.len() >= 3 && !ring_self_crosses(&out) {
            any = true;
        } else {
            // The run cannot go whole: its vertices are tried one at a time, each kept out only where the ring
            // still does not cross itself (a spike's tip goes though the shore vertices beside it must stay).
            (0..len).for_each(|d| gone[(i + d) % n] = false);
            for d in 0..len {
                gone[(i + d) % n] = true;
                let out = build(&gone);
                if out.len() >= 3 && !ring_self_crosses(&out) {
                    any = true;
                } else {
                    gone[(i + d) % n] = false;
                }
            }
        }
    }
    // **Ruling HQ** (owner 2026-11-23, *"route walls along a shore"*), after every run has been tried as above: a
    // wet vertex that still cannot go alone is the tip of a spike whose base is a dry vertex beside its run (seed
    // 246371 #8 at 384 cells: the tip's removal made the ring cross itself until the base went with it). It goes
    // together with the run's dry neighbour before it, else after it, the first that leaves the ring uncrossed (never
    // both: that took a whole side of a fixture's wall); the chord left is taken round the water by [`ring_round_water`]. Last, so it never takes a vertex another
    // run needed to go on its own.
    for &(i, len) in &runs {
        let (before, after) = ((i + n - 1) % n, (i + len) % n);
        for d in 0..len {
            let v = (i + d) % n;
            if gone[v] {
                continue;
            }
            for base in [before, after] {
                if gone[base] || w[base] {
                    continue;
                }
                gone[v] = true;
                gone[base] = true;
                let out = build(&gone);
                if out.len() >= 3 && !ring_self_crosses(&out) {
                    any = true;
                    break;
                }
                gone[v] = false;
                gone[base] = false;
            }
        }
    }
    any.then(|| build(&gone))
}

/// [`ring_off_water`] applied to a built wall: the ring taken off the site's
/// water ([`Site::is_water`]: its river at the width the host handed over,
/// and its open water), its water gates kept, and every gate kept on the
/// moved ring ([`nearest_on_ring`]). Then, for a wall with no water gate (it
/// encloses no river), the stretches still over any water of the site's mask
/// (a chord between two dry vertices that cuts a bend of the river) are set
/// on the shore as [`shore_snap`] sets them for open water (at most
/// [`SHORE_MAX_M`]; a stretch further out is left). Last (Ruling HQ), what
/// is still over the water is routed round it along the shore
/// ([`ring_round_water`]). Nothing for a bastioned
/// trace (its ring is the gorge, not the drawn wall) or a wall with no ring.
/// Returns whether it moved the ring.
///
/// `sea_split` (**Ruling JB Q4**, `GenOpts::water_edges`): last, a wall with a water gate (a river wall, whose wet
/// vertices stay and whose gated segments [`ring_round_water`] leaves) has each stretch still over open water (the
/// sea or a lake, [`Site::open_water_at`], the river's mouth into it included) routed along its shore, the river
/// crossed on land ([`route_sea_runs`], with only the gates off the river's channel, [`Site::in_channel`], as sea
/// gates); `false` is the rule before it.
pub fn wall_off_water(wall_state: &mut WallState, site: &Site, sea_split: bool) -> bool {
    if wall_state.style == "bastioned" {
        return false;
    }
    let gates: Vec<Vec2> = wall_state.gates.iter().filter(|g| g.water).map(|g| g.pt).collect();
    let Some(ring) = wall_state.ring.as_deref() else { return false };
    let cut = ring_off_water(ring, &gates, &|p| site.is_water(p));
    let base: &[Vec2] = cut.as_deref().unwrap_or(ring);
    let snapped = if gates.is_empty() { site.water_ctx().filter(|w| w.mask.len() == w.mw * w.mh).and_then(|w| shore_snap_on(base, w, &w.mask)) } else { None };
    let r0 = snapped.or(cut);
    // Ruling HQ: what is still over the water is taken round it along the shore.
    let routed = ring_round_water(r0.as_deref().unwrap_or(ring), &gates, &|p| site.is_water(p));
    let r1 = routed.or(r0);
    // Ruling JB Q4: a river wall's stretches over the sea, split from the river at the shore and routed along it. The
    // sea is every open-water cell, the river's mouth where it runs out into the sea included (912345 #10 at 2 048 x
    // 1 311: with the mouth left out, the wall still crossed the drawn sea between its river gate and the split); a
    // gate in the river's channel is the river's, so only a gate off the channel holds a sea run as it is.
    let sea = |p: Vec2| site.open_water_at(p);
    let sea_gates: Vec<Vec2> = gates.iter().copied().filter(|&g| !site.in_channel(g)).collect();
    let split = if sea_split && !gates.is_empty() { route_sea_runs(r1.as_deref().unwrap_or(ring), &sea_gates, &sea) } else { None };
    let Some(r) = split.or(r1) else {
        return false;
    };
    for gt in wall_state.gates.iter_mut() {
        gt.pt = nearest_on_ring(gt.pt, &r);
    }
    wall_state.ring = Some(r);
    true
}

/// The lattice [`ring_round_water`] routes a wall round the water on, metres.
/// **A labelled judgement**: a third of the 22 m water raster's cell (the
/// town's own `WaterCtx`), so a route between two cells' shores is seen, and
/// coarse enough that a detour round a 2 km river reach is a few tens of
/// thousands of lattice points.
pub const SHORE_ROUTE_CELL_M: f64 = 8.0;

/// How far past the chord's own box [`ring_round_water`] may route, metres,
/// and as a share of the chord's length (whichever is more). **A labelled
/// judgement**: enough to go round a bay or a bend as deep as the chord is
/// long, no further, so a wall is never sent round a whole lake.
pub const SHORE_ROUTE_MARGIN_M: f64 = 200.0;
/// See [`SHORE_ROUTE_MARGIN_M`].
pub const SHORE_ROUTE_MARGIN_SHARE: f64 = 0.5;

/// How near the water a lattice point of [`ring_round_water`] may stand,
/// metres: a point is water when any of nine samples within this distance is.
/// **A labelled judgement**, about a wall's own width, so the routed wall
/// stands on the shore and not on its pixel edge.
pub const SHORE_ROUTE_CLEAR_M: f64 = 6.0;

/// **Not the reference** (**Ruling HQ**, owner 2026-11-23: walls *"routed
/// along a shore"* instead of across the water; reached only with
/// `GenOpts::bank_sites`, through [`wall_off_water`]; the adapter's own pass
/// against the map's strokes does not call it, measured unneeded: Ruling HQ's
/// census mutant W3): `ring` with every segment that runs over
/// the water (`wet`, sampled every [`crate::cleanup::WET_STREET_STEP_M`]) and
/// has no water gate within [`WATER_GATE_KEEP_M`] of its wet stretch replaced
/// by the least-length dry route between its two ends ([`crate::astar::astar`]
/// over a [`SHORE_ROUTE_CELL_M`] lattice of the chord's box grown by
/// [`SHORE_ROUTE_MARGIN_M`] or [`SHORE_ROUTE_MARGIN_SHARE`] of its length,
/// water impassable, clear of it by [`SHORE_ROUTE_CLEAR_M`]), pulled straight
/// wherever the straight line stays dry. A segment with a wet end, no route
/// in the box, or a route that would make the ring cross itself is left as it
/// was. `None` when nothing moved.
///
/// Why: [`ring_off_water`] takes out wet vertices and [`shore_snap`] moves a
/// wet stretch at most [`SHORE_MAX_M`], so a chord between two dry vertices
/// across a bay (seed 483920 #4 at 2 048 cells, over the sea) or across a
/// river the spike's removal leaves (seed 246371 #8 at 384) stayed in the
/// water (Ruling HN's census, its two misses). **Must never** move a dry
/// segment or a gated river wall, or return a ring that crosses itself.
pub fn ring_round_water(ring: &[Vec2], water_gates: &[Vec2], wet: &dyn Fn(Vec2) -> bool) -> Option<Vec<Vec2>> {
    let n = ring.len();
    if n < 3 {
        return None;
    }
    let step = crate::cleanup::WET_STREET_STEP_M;
    let wet_on = |a: Vec2, b: Vec2| -> Vec<Vec2> {
        let k = (a.dist(b) / step).ceil().max(1.0) as usize;
        (0..=k).map(|t| a.lerp(b, t as f64 / k as f64)).filter(|&p| wet(p)).collect()
    };
    let clear = |p: Vec2| {
        let c = SHORE_ROUTE_CLEAR_M;
        [(0.0, 0.0), (c, 0.0), (-c, 0.0), (0.0, c), (0.0, -c), (c, c), (-c, c), (c, -c), (-c, -c)].iter().all(|&(dx, dy)| !wet(Vec2::new(p.x + dx, p.y + dy)))
    };
    let mut out: Vec<Vec2> = Vec::with_capacity(n);
    let mut moved = false;
    for k in 0..n {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        out.push(a);
        let w = wet_on(a, b);
        if w.is_empty() || wet(a) || wet(b) || w.iter().any(|&p| water_gates.iter().any(|&g| g.dist(p) <= WATER_GATE_KEEP_M)) {
            continue;
        }
        let Some(route) = dry_route(a, b, &clear) else { continue };
        // Pulled straight: from each point, on to the farthest route point the straight line reaches dry.
        let mut i = 0;
        while i + 1 < route.len() {
            let j = (i + 1..route.len()).rev().find(|&j| wet_on(route[i], route[j]).is_empty()).unwrap_or(i + 1);
            if j < route.len() - 1 {
                out.push(route[j]);
            }
            i = j;
        }
        moved = true;
    }
    (moved && !ring_self_crosses(&out)).then_some(out)
}

/// **Not the reference** (the town census reds of 2026-12-06; the host calls it with
/// `GenOpts::water_cuts`, `cartalith_civ::urban_adapter`): where `ring` still runs over the water (`wet`, sampled
/// every [`crate::cleanup::WET_STREET_STEP_M`] round the closed ring) after [`ring_off_water`], each such run with no water gate (`water_gates`) within [`WATER_GATE_KEEP_M`] of a sample
/// of it gets one, at its middle sample: the water passes under the wall there, as at the two water gates
/// `fortify::build_wall` gives a wall round both banks. Returns the new gates' points, in ring order.
///
/// Why: the town knows one river line, so a wall laid against the town's own water can still run over a river the
/// map draws: at a confluence the second river runs through the wedge the wall encloses (seed 483920 #0 at 2 048 x
/// 1 536), the wall reaches round a piece of the far bank (#7, #17), or it meets the river beside its bridge more
/// than [`WATER_GATE_KEEP_M`] from the gate there (the owner's 532187 #35, 8 m deep over 68 m). The census counted
/// those runs as walls standing in the river, six on that world and one on the owner's. **Must never** add a gate to a dry ring, or a
/// second gate to a run that has one.
pub fn gate_wet_runs(ring: &[Vec2], water_gates: &[Vec2], wet: &dyn Fn(Vec2) -> bool) -> Vec<Vec2> {
    let n = ring.len();
    if n < 2 {
        return Vec::new();
    }
    let step = crate::cleanup::WET_STREET_STEP_M;
    // The ring's samples in order, each segment's far end left to the next segment.
    let pts: Vec<Vec2> = (0..n)
        .flat_map(|k| {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            let m = (a.dist(b) / step).ceil().max(1.0) as usize;
            (0..m).map(move |t| a.lerp(b, t as f64 / m as f64))
        })
        .collect();
    let w: Vec<bool> = pts.iter().map(|&p| wet(p)).collect();
    let m = pts.len();
    // Start after a dry sample so no run is split by the list's seam; a ring wholly wet is one run.
    let start = (0..m).find(|&i| !w[i]).map_or(0, |i| i + 1);
    let mut out = Vec::new();
    let mut run: Vec<Vec2> = Vec::new();
    for k in 0..=m {
        let i = (start + k) % m;
        if k < m && w[i] {
            run.push(pts[i]);
        } else if !run.is_empty() {
            if !run.iter().any(|&p| water_gates.iter().any(|&g| g.dist(p) <= WATER_GATE_KEEP_M)) {
                out.push(run[run.len() / 2]);
            }
            run.clear();
        }
    }
    out
}

/// **Not the reference** (**Ruling JB Q4**, owner 2026-12-06: *"a river-mouth capital's wall is split at the shore
/// and only the sea stretch routed"*; the generator calls it through [`wall_off_water`] with `GenOpts::water_edges`):
/// `ring` with each run of it over `sea` (sampled every [`crate::cleanup::WET_STREET_STEP_M`] round the closed ring;
/// the sea or a lake, the river's mouth into it included, never the river's channel on land) replaced by the least-length route clear of `sea` from the ring
/// sample just before the run to the one just after ([`SHORE_ROUTE_CLEAR_M`], the [`SHORE_ROUTE_CELL_M`] lattice),
/// pulled straight wherever the straight line stays off `sea`. The two ends are where the ring leaves the land or
/// the river for the sea: the wall is split there, and its river stretch on land stays as it was. A run with a water
/// gate of `water_gates` (the caller passes only the gates off the river's channel) standing in `sea` within
/// [`WATER_GATE_KEEP_M`] of it (a sea gate) is left; so is one with no route,
/// and the whole result where it would make the ring cross itself. `None` when nothing moved, and for a ring wholly
/// over `sea` or of fewer than three vertices.
///
/// Why: a wall with a river water gate keeps its wet vertices ([`ring_off_water`]) and [`ring_round_water`] leaves
/// a segment with a gate on its wet stretch, so at a river mouth the wall ran from its river gate straight across
/// the bay (seed 912345 #10 at 2 048 x 1 311 cells: a capital, its wall over the drawn sea). **Must never** move a
/// ring sample that is not over `sea` except the run's own replaced stretch, or route through `sea`.
pub fn route_sea_runs(ring: &[Vec2], water_gates: &[Vec2], sea: &dyn Fn(Vec2) -> bool) -> Option<Vec<Vec2>> {
    let n = ring.len();
    if n < 3 {
        return None;
    }
    let step = crate::cleanup::WET_STREET_STEP_M;
    // The ring's samples in order, each with whether it is one of the ring's own vertices.
    let pts: Vec<(Vec2, bool)> = (0..n)
        .flat_map(|k| {
            let (a, b) = (ring[k], ring[(k + 1) % n]);
            let m = (a.dist(b) / step).ceil().max(1.0) as usize;
            (0..m).map(move |t| (a.lerp(b, t as f64 / m as f64), t == 0))
        })
        .collect();
    let w: Vec<bool> = pts.iter().map(|&(p, _)| sea(p)).collect();
    let m = pts.len();
    // Start on a sample off the sea, so no run is split by the list's seam.
    let start = (0..m).find(|&i| !w[i])?;
    if !w.iter().any(|&x| x) {
        return None;
    }
    let block_on = |a: Vec2, b: Vec2| {
        let k = (a.dist(b) / step).ceil().max(1.0) as usize;
        (0..=k).any(|t| sea(a.lerp(b, t as f64 / k as f64)))
    };
    let clear = |p: Vec2| {
        let c = SHORE_ROUTE_CLEAR_M;
        [(0.0, 0.0), (c, 0.0), (-c, 0.0), (0.0, c), (0.0, -c), (c, c), (-c, c), (c, -c), (-c, -c)].iter().all(|&(dx, dy)| !sea(Vec2::new(p.x + dx, p.y + dy)))
    };
    let sea_gates: Vec<Vec2> = water_gates.iter().copied().filter(|&g| sea(g)).collect();
    let mut out: Vec<Vec2> = Vec::new();
    let mut moved = false;
    let mut k = 0;
    while k < m {
        let i = (start + k) % m;
        if !w[i] {
            // A sample off the sea: kept where it is a vertex, or where the next sample starts a run (its split point).
            let next_wet = k + 1 < m && w[(i + 1) % m];
            if pts[i].1 || next_wet {
                out.push(pts[i].0);
            }
            k += 1;
            continue;
        }
        // A run over the sea: from the sample before it (already pushed) to the first sample after it.
        let run_start = k;
        while k < m && w[(start + k) % m] {
            k += 1;
        }
        let from = pts[(start + run_start + m - 1) % m].0;
        let to = pts[(start + k) % m].0;
        let run: Vec<Vec2> = (run_start..k).map(|r| pts[(start + r) % m].0).collect();
        let gated = run.iter().any(|&p| sea_gates.iter().any(|&g| g.dist(p) <= WATER_GATE_KEEP_M));
        let route = if gated { None } else { dry_route(from, to, &clear) };
        let routed = route.is_some();
        match route {
            Some(route) => {
                // Pulled straight: from each point, on to the farthest route point the straight line reaches off the sea.
                let mut a = 0;
                while a + 1 < route.len() {
                    let b = (a + 1..route.len()).rev().find(|&b| !block_on(route[a], route[b])).unwrap_or(a + 1);
                    if b < route.len() - 1 {
                        out.push(route[b]);
                    }
                    a = b;
                }
                moved = true;
            }
            // Left as it was: the run's vertices stay.
            None => out.extend((run_start..k).filter(|&r| pts[(start + r) % m].1).map(|r| pts[(start + r) % m].0)),
        }
        // The sample after the run is its other split point: kept even where it is not a vertex (the loop keeps a
        // vertex itself; at the seam it is the ring's first sample).
        if routed && !pts[(start + k) % m].1 {
            if k < m {
                out.push(to);
                k += 1;
            } else if out.first() != Some(&to) {
                out.push(to);
            }
        }
    }
    (moved && out.len() >= 3 && !ring_self_crosses(&out)).then_some(out)
}

/// [`ring_round_water`]'s route from `a` to `b` over the [`SHORE_ROUTE_CELL_M`]
/// lattice of their box grown by the margin, through points `dry` accepts:
/// `a`, the lattice points' centres, `b`. `None` when there is none.
fn dry_route(a: Vec2, b: Vec2, dry: &dyn Fn(Vec2) -> bool) -> Option<Vec<Vec2>> {
    let c = SHORE_ROUTE_CELL_M;
    let m = SHORE_ROUTE_MARGIN_M.max(SHORE_ROUTE_MARGIN_SHARE * a.dist(b));
    let (x0, y0) = (a.x.min(b.x) - m, a.y.min(b.y) - m);
    let (w, h) = ((((a.x.max(b.x) + m) - x0) / c).ceil() as usize + 1, (((a.y.max(b.y) + m) - y0) / c).ceil() as usize + 1);
    let at = |i: usize, j: usize| Vec2::new(x0 + i as f64 * c, y0 + j as f64 * c);
    let cell = |p: Vec2| (((p.x - x0) / c).round() as usize, ((p.y - y0) / c).round() as usize);
    let (s, g) = (cell(a), cell(b));
    let mut cost = vec![f64::INFINITY; w * h];
    for j in 0..h {
        for i in 0..w {
            if (i, j) == s || (i, j) == g || dry(at(i, j)) {
                cost[j * w + i] = 1.0;
            }
        }
    }
    let path = crate::astar::astar(&cost, w, h, s, g)?;
    let mut pts = vec![a];
    pts.extend(path.iter().skip(1).take(path.len().saturating_sub(2)).map(|&(i, j)| at(i, j)));
    pts.push(b);
    Some(pts)
}

/// How far from the drawn shore, metres, [`settle_on_shore`] takes a ring
/// point onto it. **A labelled judgement**: a raster-bound wall stands at
/// most one 22 m water cell plus [`SHORE_ROUTE_CLEAR_M`] off the drawn shore,
/// 28 m; 30 m takes every such point and no stretch of wall that stands back
/// from the water on purpose further than that.
pub const SETTLE_REACH_M: f64 = 30.0;

/// How far inland of the drawn shore (and of the map's, where that is
/// further inland), metres, [`settle_on_shore`] sets a point. **A labelled judgement**: twice [`SETTLE_SIMPLIFY_M`], so a chord
/// between two settled points that bows toward the water by the simplify's
/// tolerance still stands half a metre clear of it; the wall's face on the
/// shoreline, as a sea wall stands.
pub const SETTLE_INSET_M: f64 = 1.0;

/// The tolerance, metres, [`settle_on_shore`] simplifies a settled stretch to
/// (Douglas-Peucker, [`simplify`]). **A labelled judgement**: half a metre,
/// under a wall's own drawn width, so a straight shore keeps two vertices and
/// a curved one a vertex every few tens of metres.
pub const SETTLE_SIMPLIFY_M: f64 = 0.5;

/// The tolerance, metres, [`settle_on_shore`] simplifies a line laid behind
/// each street where it is ([`local_offset`]) to. **A labelled judgement**:
/// the street-following clearance's smallest step ([`SETTLE_STREET_CLEAR_M`]
/// / 4, 2 m): past the scallops the offset makes between street samples
/// [`SHORE_STEP_M`] apart (measured as 1 to 2 m tower clusters on 483920 #3 at
/// 384 x 288 with [`SETTLE_SIMPLIFY_M`]) and the half-metre steps inland off
/// the channel, so each run keeps a vertex (a tower) where it bends and not
/// one per wobble. A plain simplification can move the line up to this far
/// toward a street (the first cut of this row said it never could, and on
/// 483920 #3 it put the wall on the waterfront street: verifier, 2026-12-20),
/// so this one is [`simplify_out`] turned to the land: it only ever moves the
/// line inland, and the laid line's band is checked again after it
/// ([`settle_on_shore`]'s `clears`).
pub const SETTLE_LOCAL_SIMPLIFY_M: f64 = SETTLE_STREET_CLEAR_M / 4.0;

/// The shortest side, metres, of a line [`settle_on_shore`] lays behind each
/// street ([`local_offset`]); [`merge_short_sides`] and [`drop_loose_ends`]
/// close up a shorter one by dropping a vertex. Twice the larger drawn tower
/// radius of the City Viewer's two looks, since a tower is drawn at every
/// curtain vertex in both: the ink plan's (`urban_layout_draw.gd`'s
/// `WALL_TOWER_R_M`, 3.6 m) and the default map look's
/// (`urban_layout_look.gd`'s `_draw_curtain`, `WALL_TOWER_R_M * 1.25`,
/// 4.5 m), so no two towers on such a line overlap in either look at a zoom
/// where the towers are drawn to scale (below about one pixel a metre each
/// look's pixel floors widen them further). The first cut of this row left
/// sides of 3.8 m (483920 #10) and 4.0 m (#7) at 384 x 288 (verifier,
/// 2026-12-20). **Must never** be read as a bound on the whole ring: runs the
/// earlier candidates lay keep their own sides.
pub const SETTLE_LOCAL_MIN_SIDE_M: f64 = 2.0 * 3.6 * 1.25;

/// Half the drawn width, metres, a street's edge ("casing") adds each side of
/// its fill: the larger of the City Viewer's two looks at a zoom where both
/// draw to scale. The ink plan (`urban_layout_draw.gd`) adds `2.4 * m_scale`
/// (1.2 m a side); the default map look (`urban_layout_look.gd`'s
/// `_draw_streets`, Ruling FF) adds `2.0 * m_scale` (1.0 m a side) to a fill
/// already 1.25 times wider, which [`drawn_street_half_m`] counts. Both
/// casings are clamped in pixels (the map look's to between 1 and 4 pixel
/// floors), so below about half a pixel a metre a stroke is wider than this
/// in model metres; a band in metres cannot follow a pixel floor.
pub const DRAWN_CASING_HALF_M: f64 = 1.2;

/// The map look's street casing, metres a side (`urban_layout_look.gd`'s
/// `_draw_streets`: `2.0 * m_scale` in all); see [`DRAWN_CASING_HALF_M`].
const MAP_LOOK_CASING_HALF_M: f64 = 1.0;

/// The map look's street fill over the ink plan's `W_FILL`
/// (`urban_layout_look.gd`'s `_draw_streets`, `W_FILL * 1.25`).
const MAP_LOOK_FILL_SCALE: f64 = 1.25;

/// Half the drawn width, metres, of a street of class `cls` in the City
/// Viewer, the wider of its two looks: the ink plan's half `W_FILL` (primary
/// 6, ringroad and quay 4.6, street 3.2, lane 1.8; 3.0 for a class it does not
/// list) plus [`DRAWN_CASING_HALF_M`], or the map look's `W_FILL * 1.25` / 2
/// plus [`MAP_LOOK_CASING_HALF_M`] (the map look's is the wider for every
/// class: primary 4.75, ringroad and quay 3.875, street 3.0, lane 2.125 m).
/// `None` for a [`crate::riverbank::BANK_CLASS`] edge, which neither look
/// draws (the riverside houses' revetment line). For
/// [`settle_wall_on_shore`], which keeps a wall laid behind each street off
/// the street's drawn stroke. **Must never** return a width for a bank edge:
/// it is not a street a wall should stand back from.
pub fn drawn_street_half_m(cls: &str) -> Option<f64> {
    let fill = match cls {
        crate::riverbank::BANK_CLASS => return None,
        "primary" => 6.0,
        "ringroad" | "quay" => 4.6,
        "street" => 3.2,
        "lane" => 1.8,
        _ => 3.0,
    };
    Some(f64::max(fill / 2.0 + DRAWN_CASING_HALF_M, fill * MAP_LOOK_FILL_SCALE / 2.0 + MAP_LOOK_CASING_HALF_M))
}

/// Half the drawn width, metres, of a wall of style `style` in the City
/// Viewer, the wider of its two looks. A curtain (and any style the draws do
/// not name): the map look's (`urban_layout_look.gd`'s `_draw_curtain`, a
/// band of `WALL_W["curtain"] * 1.2` = 5.4 m with a 1.3 m outline each side:
/// 4.0 m a side), wider than the ink plan's half `WALL_W` (2.25 m). A
/// palisade or a ditch: the ink plan's half `WALL_W` (palisade 2.2, ditch
/// 1.6), which the map look draws with the ink plan's own strokes. Any other
/// style takes the curtain's 4.0 m; a bastioned wall never reaches here,
/// since [`settle_wall_on_shore`] returns before it (its ring is the gorge,
/// and both looks draw its trace with `urban_layout_draw.gd`'s
/// `_draw_bastioned_wall`, 5.5 m wide, not this band). All are
/// pixel-floored at low zoom, as [`DRAWN_CASING_HALF_M`] says.
pub fn drawn_wall_half_m(style: &str) -> f64 {
    match style {
        "palisade" => 1.1,
        "ditch" => 0.8,
        _ => (4.5 * 1.2 + 2.0 * 1.3) / 2.0,
    }
}

/// One sample of a street outside the wall, for [`settle_on_shore`]: where it
/// is, and `band`, the least distance, metres, the wall's centreline may come
/// to it without the two drawn strokes touching (half the wall's drawn width
/// plus half the street's, [`drawn_wall_half_m`] + [`drawn_street_half_m`]).
/// `band` is `None` for a riverbank's house line ([`drawn_street_half_m`]),
/// which the line laid behind each street does not stand back from.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShoreStreet {
    pub pt: Vec2,
    pub band: Option<f64>,
}

/// The longest stretch of a ring, metres, beyond [`SETTLE_REACH_M`] (and
/// within twice it) that [`settle_on_shore`] joins to the runs on the shore
/// either side. **A labelled judgement**: three 22 m water cells, so a
/// raster staircase that steps in and out across the reach is set on the
/// shore whole and does not leave teeth; a wall that turns inland for longer
/// than that keeps its turn.
pub const SETTLE_GAP_M: f64 = 66.0;

/// How far along the ring, metres, from each end of a run [`settle_on_shore`]
/// takes no sample onto the shore, so the wall runs straight from the last
/// point off the shore to the first on it. **A labelled judgement**: over
/// 40 m a wall coming off the reach (30 m out) meets the shore at about 37
/// degrees, a slant and not a step; shorter, and the run's ends are the
/// right-angle steps this row removes.
pub const SETTLE_TAPER_M: f64 = 40.0;

/// How far inland of a quay or waterfront street, metres, [`settle_on_shore`]
/// lays a wall that would otherwise take the street in. **A labelled
/// judgement**: the wall's own clearance from a street it fronts
/// ([`CLEARANCE_M`]), so the street keeps its width outside the wall.
pub const SETTLE_STREET_CLEAR_M: f64 = CLEARANCE_M;

/// The pull limit of [`drawn_town_shore`]'s smoothing, in water cells: the
/// City Viewer's own `urban_shore.gd` `PULL_LIMIT_CELLS` (its labelled
/// judgement, 2026-11-15), so the shore the wall is set on is the shore the
/// viewer draws.
pub const VIEW_PULL_LIMIT_CELLS: f64 = 0.3;
/// The averaging passes of [`drawn_town_shore`]: `urban_shore.gd`'s
/// `SMOOTH_PASSES`, for the same reason.
pub const VIEW_SMOOTH_PASSES: usize = 8;
/// How near the box's edge, in water cells, [`drawn_town_shore`] drops a
/// segment. **A labelled judgement**: the averaging spreads a corner about
/// four cells each way (`urban_shore.gd`'s own note), so where the water
/// meets the box's edge the traced edge bends round for four cells; a town's
/// wall stands well inside its box.
pub const VIEW_EDGE_CELLS: f64 = 4.0;
/// The Chaikin passes of [`drawn_town_shore`]: `urban_shore.gd`'s
/// `CHAIKIN_PASSES`, for the same reason.
pub const VIEW_CHAIKIN_PASSES: usize = 2;

/// **Not the reference** (Ruling IB, owner 2026-11-28, `OUTSTANDING_WORK.md`
/// 1a): the lake and sea shore the City Viewer draws for a town whose water
/// raster is `raster` (`mw` x `mh` cells of `cell` metres, `1` water), as
/// segments in local metres, each with the water on its left (along
/// `(-(b - a).y, (b - a).x)`, the right hand walking in `y`-down screen
/// space). A port of `godot-project/shell/urban_shore.gd`'s `trace_rings`,
/// `relax` and `chaikin` (the cell boundary traced as rings of unit steps,
/// [`VIEW_SMOOTH_PASSES`] of `[1, 2, 1] / 4` averaging held within
/// [`VIEW_PULL_LIMIT_CELLS`] of each traced vertex, [`VIEW_CHAIKIN_PASSES`] of
/// corner cutting), less every segment within [`VIEW_EDGE_CELLS`] of the
/// box's edge (the box's edge and the corners the smoothing rounds into it,
/// not a shore). Why: the viewer draws the town's water from
/// this raster, smoothed, so a wall set on any other line stands in its water
/// or back from it. **Must never** be read as what counts as water: the
/// raster is.
pub fn drawn_town_shore(raster: &[u8], mw: usize, mh: usize, cell: f64) -> Vec<(Vec2, Vec2)> {
    if raster.len() != mw * mh || !(cell > 0.0) {
        return Vec::new();
    }
    let wet = |i: usize, j: usize| raster[j * mw + i] == 1;
    let stride = mw + 1;
    // Directed unit edges, water on the right walking in `y`-down space, keyed by start corner in first-touch
    // order (the viewer's dictionary order), a corner's outgoing edges taken last first, as the viewer does.
    let mut order: Vec<usize> = Vec::new();
    let mut out: std::collections::HashMap<usize, Vec<usize>> = std::collections::HashMap::new();
    let mut add = |a: usize, b: usize| {
        for k in [a, b] {
            out.entry(k).or_insert_with(|| {
                order.push(k);
                Vec::new()
            });
        }
        out.get_mut(&a).expect("added").push(b);
    };
    for j in 0..mh {
        for i in 0..mw {
            if !wet(i, j) {
                continue;
            }
            if j == 0 || !wet(i, j - 1) {
                add(j * stride + i, j * stride + i + 1);
            }
            if i == mw - 1 || !wet(i + 1, j) {
                add(j * stride + i + 1, (j + 1) * stride + i + 1);
            }
            if j == mh - 1 || !wet(i, j + 1) {
                add((j + 1) * stride + i + 1, (j + 1) * stride + i);
            }
            if i == 0 || !wet(i - 1, j) {
                add((j + 1) * stride + i, j * stride + i);
            }
        }
    }
    let at = |c: usize| Vec2::new((c % stride) as f64 * cell, (c / stride) as f64 * cell);
    let mut segs = Vec::new();
    for &start in &order {
        while out.get(&start).is_some_and(|v| !v.is_empty()) {
            let mut ring = Vec::new();
            let mut cur = start;
            loop {
                ring.push(at(cur));
                let Some(nxt) = out.get_mut(&cur).and_then(Vec::pop) else { break };
                cur = nxt;
                if cur == start {
                    break;
                }
            }
            if ring.len() < 4 {
                continue;
            }
            // `relax`: averaging held within the pull limit of the traced vertex.
            let (n, limit) = (ring.len(), cell * VIEW_PULL_LIMIT_CELLS);
            let mut cur_r = ring.clone();
            for _ in 0..VIEW_SMOOTH_PASSES {
                cur_r = (0..n)
                    .map(|k| {
                        let v = (cur_r[(k + n - 1) % n] + cur_r[k] * 2.0 + cur_r[(k + 1) % n]) * 0.25;
                        let off = v - ring[k];
                        let l = off.dot(off).sqrt();
                        if l > limit { ring[k] + off * (limit / l) } else { v }
                    })
                    .collect();
            }
            // `chaikin`: each edge gives its points a quarter and three quarters along.
            for _ in 0..VIEW_CHAIKIN_PASSES {
                let m = cur_r.len();
                cur_r = (0..m).flat_map(|k| [cur_r[k].lerp(cur_r[(k + 1) % m], 0.25), cur_r[k].lerp(cur_r[(k + 1) % m], 0.75)]).collect();
            }
            let (wm, hm) = (mw as f64 * cell, mh as f64 * cell);
            let m = cur_r.len();
            for k in 0..m {
                let (a, b) = (cur_r[k], cur_r[(k + 1) % m]);
                let c = a.lerp(b, 0.5);
                if c.x.min(c.y).min(wm - c.x).min(hm - c.y) > cell * VIEW_EDGE_CELLS {
                    segs.push((a, b));
                }
            }
        }
    }
    segs
}

/// How far inland of the shore point `q`, metres, [`settle_on_shore`]'s
/// street-following line stands (the straight-shore wall, owner report
/// 2026-12-19: *"That wall should be straight"*, seed 483920 #3 at 384 x 288).
/// Each street point in `taken` is its foot on the shore, its distance from
/// the shore and its clearance `c`; the line stands `c` past the point within
/// [`flat_half`] of its foot along the shore (a flat top, so a lane's head is
/// cleared all round and not only at its foot), and from there falls by
/// [`SETTLE_REACH_M`] / [`SETTLE_TAPER_M`] of the further distance; never
/// under [`SETTLE_INSET_M`]. So the wall runs parallel to the shore just
/// behind a waterfront street, and rises behind a lane that reaches further in
/// on the slant a settled run already meets the shore on (about 37 degrees),
/// turning that much at each corner of the flat top. Why: [`settle_on_shore`]
/// laid a run behind its furthest street at one offset, and where a
/// waterfront street keeps within a few metres of the shore but one lane
/// reaches 20 m in, that one offset left the lots behind the street outside
/// and the run kept the 22 m raster's staircase. The flat top (verifier,
/// 2026-12-20): a point top turned 2 atan 0.75 = 73.7 degrees, a tooth on
/// 483920 #7. **Must never** return less than [`SETTLE_INSET_M`] or put a
/// street point inland of the line by less than its `c` at the point's own
/// foot.
fn local_offset(q: Vec2, taken: &[(Vec2, f64, f64)]) -> f64 {
    taken.iter().map(|&(f, d, c)| d + c - (q.dist(f) - flat_half(c)).max(0.0) * (SETTLE_REACH_M / SETTLE_TAPER_M)).fold(SETTLE_INSET_M, f64::max)
}

/// The half-width, metres, of [`local_offset`]'s flat top over a street
/// point of clearance `c`: at least `c`, so the street's end is cleared all
/// round, and at least half of [`SETTLE_LOCAL_MIN_SIDE_M`]; plus one sample
/// step ([`SHORE_STEP_M`]), since the line is laid at samples that far apart
/// and its top would otherwise come out narrower than two towers and be
/// closed up into a point ([`merge_short_sides`]). **Must never** be under `c`.
fn flat_half(c: f64) -> f64 {
    c.max(SETTLE_LOCAL_MIN_SIDE_M / 2.0) + SHORE_STEP_M
}

/// `line` (a stretch of a closed loop whose shoelace sign is `orient`, as
/// [`simplify_out`] takes it) with its interior sides shorter than
/// [`SETTLE_LOCAL_MIN_SIDE_M`] closed up by dropping a vertex: an interior
/// vertex that close to an end, else whichever of the two stands outside the
/// chord of its neighbours (toward the water, so dropping it moves the line
/// inland, away from the streets outside the wall), else the other; each drop
/// only where the line without it still passes `ok` (for [`settle_on_shore`],
/// [`line_clears`]: a drop can move the line toward a street, as at the kink
/// sampling leaves where a flat top meets its slant). A short side no drop
/// can close is left. The ends never move (they join the ring's kept
/// vertices). **Must never** move or drop either end, move a vertex, or keep a
/// drop `ok` refuses.
fn merge_short_sides(line: &[Vec2], orient: f64, ok: &dyn Fn(&[Vec2]) -> bool) -> Vec<Vec2> {
    let mut l = line.to_vec();
    // Whether the interior vertex `j` stands outside (or on) the chord of its neighbours.
    let outer = |l: &[Vec2], j: usize| (l[j + 1] - l[j - 1]).cross(l[j] - l[j - 1]) * orient <= 0.0;
    let mut k = 0;
    while l.len() > 2 && k + 1 < l.len() {
        if l[k].dist(l[k + 1]) >= SETTLE_LOCAL_MIN_SIDE_M {
            k += 1;
            continue;
        }
        let last = l.len() - 1;
        let order: Vec<usize> = if k == 0 {
            vec![1]
        } else if k + 1 == last {
            vec![k]
        } else if !outer(&l, k) && outer(&l, k + 1) {
            vec![k + 1, k]
        } else {
            vec![k, k + 1]
        };
        let dropped = order.into_iter().find_map(|j| {
            let mut c = l.clone();
            c.remove(j);
            ok(&c).then_some(c)
        });
        match dropped {
            Some(c) => {
                l = c;
                k = k.saturating_sub(1);
            }
            None => k += 1,
        }
    }
    l
}

/// The closed ring `ring` without each vertex in `loose` (a run's end, which
/// [`settle_on_shore`] keeps to bound each run, moved or not, often a sample
/// on an old edge rather than a vertex of it; applied only where its
/// street-following line laid a run) that makes a side
/// shorter than [`SETTLE_LOCAL_MIN_SIDE_M`] and stands within
/// [`SETTLE_LOCAL_SIMPLIFY_M`] of the chord of its neighbours, so dropping it
/// moves the wall no more than the line's own simplification does. Why: such
/// an end left two towers 3.8 m apart on 483920 #10 and 4.0 m on #7 at
/// 384 x 288, a sample on the old edge beside the old vertex (verifier,
/// 2026-12-20). **Must never** drop a vertex not in `loose`, or one that
/// bends the ring by more than that tolerance.
fn drop_loose_ends(mut ring: Vec<Vec2>, loose: &[Vec2]) -> Vec<Vec2> {
    let mut k = 0;
    while ring.len() > 3 && k < ring.len() {
        let m = ring.len();
        let (a, v, b) = (ring[(k + m - 1) % m], ring[k], ring[(k + 1) % m]);
        let short = v.dist(a).min(v.dist(b)) < SETTLE_LOCAL_MIN_SIDE_M;
        if short && loose.contains(&v) && dist_pt_seg(v, a, b) < SETTLE_LOCAL_SIMPLIFY_M {
            ring.remove(k);
        } else {
            k += 1;
        }
    }
    ring
}

/// Whether the open line `line` keeps every street sample in `streets` that
/// has a drawn band ([`ShoreStreet::band`]) at least that band from its
/// centreline, so the wall's stroke and the street's do not touch. A sample
/// within its band of either of `ends` (the ring's own vertices a run joins,
/// which the run does not move) is not judged. For [`settle_on_shore`]'s line
/// laid behind each street, judged as laid (after the simplification and the
/// merges, either of which can move it toward a street). **Must never** judge
/// a sample with no band (a riverbank's house line) or measure to a point of
/// the line rather than to its segments.
fn line_clears(line: &[Vec2], streets: &[ShoreStreet], ends: [Vec2; 2]) -> bool {
    streets
        .iter()
        .filter_map(|s| s.band.map(|b| (s.pt, b)))
        .filter(|&(p, b)| ends.iter().all(|&q| p.dist(q) >= b))
        // A micrometre's give: a line laid exactly at the band (`d + c` from the shore) measures a rounding under it.
        .all(|(p, b)| line.windows(2).all(|w| dist_pt_seg(p, w[0], w[1]) >= b - 1e-6))
}

/// The sum of the absolute turns, radians, at the interior vertices of the
/// open line `line` (a vertex with a zero-length side turns 0). For
/// [`settle_on_shore`], which keeps a line laid behind each street
/// ([`local_offset`]) only where it turns less in all than the run it
/// replaces: a raster staircase turns a right angle at every corner, a
/// line along the shore barely at all. 0 for fewer than three points.
/// **Must never** count a turn's sign (a left and a right turn must add,
/// not cancel, or a tooth would read as straight) or return NaN for a
/// repeated point.
fn total_turn(line: &[Vec2]) -> f64 {
    line.windows(3)
        .map(|w| {
            let (u, v) = (w[1] - w[0], w[2] - w[1]);
            let l = u.dot(u).sqrt() * v.dot(v).sqrt();
            if l > 0.0 { js_acos((u.dot(v) / l).clamp(-1.0, 1.0)) } else { 0.0 }
        })
        .sum()
}

/// **Not the reference** (**Ruling IB**, owner 2026-11-28, `OUTSTANDING_WORK.md`
/// 1a, the shore-wall staircase; reached only with `GenOpts::bank_sites`,
/// through [`settle_wall_on_shore`]): `ring` with every run of vertices within
/// [`SETTLE_REACH_M`] of the drawn lake or sea shore `shore` (segments, each
/// with the water on its left: [`drawn_town_shore`], the shore the City
/// Viewer draws) set on that shore, and never on the map's own water `guard`
/// (the host's `cartalith_civ::urban_adapter::drawn_shore`, same convention;
/// a point within [`SETTLE_INSET_M`] of it or past it goes to it, that far
/// inland) or on the water `wet` says is the map's (a river's channel). The
/// ring is sampled every
/// [`SHORE_STEP_M`]; a run of samples within the reach (a gap beyond it of at
/// most [`SETTLE_GAP_M`], within twice the reach, joined in) goes, sample by
/// sample, to the nearest shore point, set [`SETTLE_INSET_M`] onto the land
/// (none within [`SETTLE_TAPER_M`] of either end; a run shorter than both
/// tapers grazes the shore and is left), between the samples beyond the reach
/// either side, and is simplified to
/// [`SETTLE_SIMPLIFY_M`]. A run with a sample on the map's water (the water
/// side of `guard`, or `wet`: a gated river wall's crossing), a settled point
/// still on `wet` after stepping inland half a metre at a time (at most
/// [`SETTLE_REACH_M`]), or a new line that would cross either shore keeps its old
/// vertices; a run whose line on the shore would take in any of `streets` (a
/// quay or waterfront street outside the wall, swept between the old line and
/// the new) is laid parallel to the shore instead,
/// [`SETTLE_STREET_CLEAR_M`] (else half or a quarter of it) inland of the
/// furthest such street, else (the straight-shore wall, owner 2026-12-19)
/// that far behind each such street where it is ([`local_offset`]: never
/// nearer a street's centreline than its drawn band, [`ShoreStreet::band`];
/// simplified only inland; a riverbank's house line, which has no band, may
/// be taken in, and a lot whose centre lies within `wall_half` (the wall's
/// drawn half-width) of it is not counted outside; sides under
/// [`SETTLE_LOCAL_MIN_SIDE_M`] closed up; kept
/// only where, as laid, it clears every street's band and turns less in all
/// than the run it replaces, [`total_turn`]; a lot under that stroke is
/// spared only where all of it the line leaves outside, its polygon in
/// `plots` (in the order of `lots`), is under the stroke too), and keeps
/// its old vertices where each of those would take a street in too or leave
/// any of `lots` (the lots' centres) outside;
/// where a new line makes the ring cross itself, the small
/// loops are cut off ([`untangle`]), else the runs that cross go back to their
/// old vertices. `None` when nothing moved or every sample is within the
/// reach (a town ringed by water).
///
/// Why: the town's water is a 22 m raster, so a wall along it (the circuit's
/// bank walk, [`shore_snap`], Ruling HQ's [`ring_round_water`]) stood up to a
/// cell back from the drawn shore and drew the raster's cell edges as a
/// staircase (PS-6 item 4, 483920 #5 and #16 at 384), with or without
/// parallel streets. **Must never** move a point farther than twice
/// [`SETTLE_REACH_M`] from the shore, set a point on the map's water, or
/// draw a new edge that crosses the ring or either shore.
#[allow(clippy::too_many_arguments)]
pub fn settle_on_shore(ring: &[Vec2], shore: &[(Vec2, Vec2)], guard: &[(Vec2, Vec2)], wet: &dyn Fn(Vec2) -> bool, streets: &[ShoreStreet], lots: &[Vec2], plots: &[&[Vec2]], wall_half: f64) -> Option<Vec<Vec2>> {
    let n = ring.len();
    if n < 3 || shore.is_empty() {
        return None;
    }
    // The nearest shore point to `p` within `reach`, the unit normal from it onto the land, and whether `p` is on
    // the water's side.
    let nearest_on = |segs: &[(Vec2, Vec2)], p: Vec2, reach: f64| -> Option<(Vec2, Vec2, bool)> {
        let (mut best, mut bd) = (None, reach);
        for &(a, b) in segs {
            let ab = b - a;
            let l2 = ab.dot(ab);
            if l2 <= 0.0 {
                continue;
            }
            let q = a + ab * ((p - a).dot(ab) / l2).clamp(0.0, 1.0);
            let d = q.dist(p);
            if d <= bd {
                let l = l2.sqrt();
                // The host turns each segment with the water on its left (`-ab.y, ab.x`): the land is on its right.
                best = Some((q, Vec2::new(ab.y / l, -ab.x / l), ab.cross(p - a) > 0.0));
                bd = d;
            }
        }
        best
    };
    let nearest = |p: Vec2, reach: f64| nearest_on(shore, p, reach);
    // The ring's shoelace sign, for the street-following line's inward simplification and merges.
    let orient = poly_area(ring).signum();
    // A settled point kept off the map's water: within the inset of the map's shore, or past it, it goes to it.
    let guarded = |t: Vec2| match nearest_on(guard, t, SETTLE_INSET_M) {
        Some((q, land, _)) => q + land * SETTLE_INSET_M,
        None => match nearest_on(guard, t, 2.0 * SETTLE_REACH_M) {
            Some((q, land, true)) => q + land * SETTLE_INSET_M,
            _ => t,
        },
    };
    // The ring sampled every [`SHORE_STEP_M`], each sample with whether it is one of the ring's own vertices.
    let mut samp: Vec<(Vec2, bool)> = Vec::new();
    for k in 0..n {
        let (a, b) = (ring[k], ring[(k + 1) % n]);
        let m = (a.dist(b) / SHORE_STEP_M).ceil().max(1.0) as usize;
        samp.extend((0..m).map(|t| (a.lerp(b, t as f64 / m as f64), t == 0)));
    }
    let ns = samp.len();
    let mut on: Vec<bool> = samp.iter().map(|&(p, _)| nearest(p, SETTLE_REACH_M).is_some()).collect();
    let start = (0..ns).find(|&i| !on[i])?;
    // A stretch off the reach no longer than [`SETTLE_GAP_M`] between two on it, and within twice the reach, joins
    // them: a staircase that steps in and out across the reach is one run, not teeth.
    let mut k = 0;
    while k < ns {
        let i = (start + k) % ns;
        if on[i] {
            k += 1;
            continue;
        }
        let len = (0..ns - k).take_while(|&d| !on[(i + d) % ns]).count();
        let bounded = k > 0 && k + len < ns;
        if bounded && len as f64 * SHORE_STEP_M <= SETTLE_GAP_M && (0..len).all(|d| nearest(samp[(i + d) % ns].0, 2.0 * SETTLE_REACH_M).is_some()) {
            (0..len).for_each(|d| on[(i + d) % ns] = true);
        }
        k += len;
    }
    let (r, ro): (Vec<(Vec2, bool)>, Vec<bool>) = (0..ns).map(|k| (samp[(start + k) % ns], on[(start + k) % ns])).unzip();
    // The ring as pieces in order: each `(settled, old)`, the old points always, the settled ones for a run that
    // moved; a run whose settled line makes the ring cross itself goes back to its old points (below).
    let mut pieces: Vec<(Option<Vec<Vec2>>, Vec<Vec2>)> = Vec::new();
    // The ends of every run (each kept as a vertex bounding its run, moved or not, a sample on an old edge or a
    // vertex an earlier settle of the same wall made), and whether the street-following line laid any run: where it
    // did, [`drop_loose_ends`] closes up the ends that make a short side (483920 #10 at 384 x 288: an unmoved run's
    // end 3.8 m from the old vertex beside it). Where it did not, the ring is as the earlier candidates made it.
    let (mut loose, mut by_local_any): (Vec<Vec2>, bool) = (Vec::new(), false);
    let mut k = 0;
    while k < ns {
        // `r[k]` is off the shore: kept where it is a vertex, or where it bounds a run.
        let e = (k + 1..ns).find(|&i| !ro[i]).unwrap_or(ns);
        if r[k].1 || e > k + 1 || (k > 0 && ro[k - 1]) {
            pieces.push((None, vec![r[k].0]));
        }
        if e > k + 1 {
            // The run, with the sample off the shore either side, laid `offset` metres inland of the shore:
            // `(settled, new line)`, `settled` `Some(true)` when a sample moved and `None` when one stood on the
            // map's water (a wall the routing left across it), so the run stays as it was.
            let lay = |offset: &dyn Fn(Vec2) -> f64, tol: f64| -> (Option<bool>, Vec<Vec2>) {
                let mut line: Vec<Vec2> = Vec::with_capacity(e - k + 1);
                line.push(r[k].0);
                let mut settled = Some(false);
                for (t, &(p, _)) in r[k + 1..e].iter().enumerate() {
                    let on_map = wet(p) || matches!(nearest_on(guard, p, 2.0 * SETTLE_REACH_M), Some((_, _, true)));
                    match nearest(p, 2.0 * SETTLE_REACH_M).filter(|_| !on_map) {
                        None => {
                            settled = None;
                            line.push(p);
                        }
                        Some((q, land, _)) => {
                            // A sample within [`SETTLE_TAPER_M`] of the run's ends is left out, so the wall meets
                            // the shore on a slant from the last point off it, not in a step.
                            if (t + 1).min(e - k - 1 - t) as f64 * SHORE_STEP_M >= SETTLE_TAPER_M {
                                // Stepped on inland, half a metre at a time, while it stands on the map's river (a
                                // stroke drawn wider than the town's channel), at most [`SETTLE_REACH_M`].
                                let mut to = guarded(q + land * offset(q));
                                let mut back = 0.0;
                                while wet(to) && back < SETTLE_REACH_M {
                                    to = to + land * 0.5;
                                    back += 0.5;
                                }
                                if wet(to) {
                                    settled = None;
                                }
                                line.push(to);
                            }
                            settled = settled.map(|_| true);
                        }
                    }
                }
                line.push(r[e % ns].0);
                // A run too short to keep a sample past both tapers grazes the shore rather than running along it.
                if (e - k - 1) as f64 * SHORE_STEP_M < 2.0 * SETTLE_TAPER_M {
                    settled = Some(false);
                }
                (settled, simplify(&line, tol))
            };
            // Whether a laid line can stand: it moved, it crosses neither shore, and the ground between the old line
            // and it holds no street (a quay or waterfront street outside the wall would end up inside it, its gate
            // gone).
            let swept = |new: &[Vec2]| -> Vec<Vec2> { r[k..=e.min(ns - 1)].iter().map(|s| s.0).chain(std::iter::once(r[e % ns].0).filter(|_| e == ns)).chain(new.iter().rev().copied()).collect() };
            // `local`, for the line laid behind each street only (the earlier candidates keep every street and lot as
            // they always did): a riverbank's house line ([`ShoreStreet::band`] `None`) may be taken in, and a lot
            // whose centre the new line's drawn stroke covers (within `wall_half` of it) is not left outside, since
            // the wall stands on it on either side (483920 #3 and #10 at 384 x 288, verifier 2026-12-20: lots
            // 7 m deep fronting the waterfront street, their centres 6.4 m from its centreline, inside the wall's
            // band of it), but only where no corner of it the line leaves outside lies past that stroke
            // ([`lot_under_stroke`]): a lot reaching further out is built on outside the wall, its houses under it
            // or past it (483920 #7 at 384 x 288, third verifier 2026-12-20: lots reaching 5.4 m past the round-3
            // line, about ten houses for 140 m under the wall in the map look).
            let stands_with = |(settled, new): &(Option<bool>, Vec<Vec2>), local: bool| {
                let sw = swept(new);
                let under = |i: usize, p: Vec2| local && new.windows(2).any(|w| dist_pt_seg(p, w[0], w[1]) < wall_half) && plots.get(i).is_none_or(|poly| lot_under_stroke(poly, new, &sw, wall_half));
                *settled == Some(true)
                    && !streets.iter().filter(|s| !(local && s.band.is_none())).any(|s| point_in_poly(s.pt, &sw))
                    && !lots.iter().enumerate().any(|(i, &p)| point_in_poly(p, &sw) && !under(i, p))
                    && new.windows(2).all(|w| !shore.iter().chain(guard).any(|&(c, d)| seg_int(w[0], w[1], c, d).is_some()))
            };
            let stands = |l: &(Option<bool>, Vec<Vec2>)| stands_with(l, false);
            // Whether a laid line keeps off every drawn street outside the wall (verifier, 2026-12-20: on 483920 #3 the
            // first cut drew the wall over 163 m of quay and 115 m of street): each street sample at least its band
            // from the line, measured on the line as laid, after the simplification and the merges. A sample within
            // its band of either of the run's ends is left out: the ends are the ring's old vertices, which this run
            // does not move.
            let clears = |line: &[Vec2]| line_clears(line, streets, [r[k].0, r[e % ns].0]);
            // On the shore first; where that would take in a street, parallel to the shore just inland of the
            // furthest street it would take in ([`SETTLE_STREET_CLEAR_M`] past it, else half or a quarter of that
            // where a lot stands nearer): the wall keeps the streets between it and the water and loses the steps all
            // the same, unless every such line would leave a lot outside.
            let on_shore = lay(&|_| SETTLE_INSET_M, SETTLE_SIMPLIFY_M);
            // Each street point the line on the shore would take in, as its foot on the shore and its distance from it.
            let taken: Vec<(Vec2, f64)> = {
                let sw = swept(&on_shore.1);
                streets.iter().map(|s| s.pt).filter(|&p| point_in_poly(p, &sw)).filter_map(|p| nearest(p, 2.0 * SETTLE_REACH_M).map(|(q, _, _)| (q, q.dist(p)))).collect()
            };
            // The same for the line laid behind each street, with each point's drawn band: a riverbank's house line
            // (no band) is left out, so the wall may run in front of the riverside houses rather than through them.
            let taken_drawn: Vec<(Vec2, f64, f64)> = {
                let sw = swept(&on_shore.1);
                streets.iter().filter(|s| point_in_poly(s.pt, &sw)).filter_map(|s| s.band.zip(nearest(s.pt, 2.0 * SETTLE_REACH_M)).map(|(b, (q, _, _))| (q, q.dist(s.pt), b))).collect()
            };
            let behind = taken.iter().map(|t| t.1).fold(f64::NEG_INFINITY, f64::max);
            let old: Vec<Vec2> = r[k + 1..e].iter().filter(|s| s.1).map(|s| s.0).collect();
            let inland = [SETTLE_STREET_CLEAR_M, SETTLE_STREET_CLEAR_M / 2.0, SETTLE_STREET_CLEAR_M / 4.0];
            // Straight-shore wall (owner report 2026-12-19, "That wall should be straight", 483920 #3 at 384 x 288):
            // where the one offset behind the furthest street leaves lots outside (a waterfront street that keeps
            // close to the shore along the run, with a lane or two reaching further in), the line is laid behind each
            // street where that street is ([`local_offset`]), so the run follows the shore and only rises behind the
            // streets that reach further in, on [`SETTLE_TAPER_M`]'s slant. Tried last, so every run the uniform
            // offsets already laid is unchanged.
            // Each clearance of the ladder, but never under the point's drawn band.
            let local: Vec<Vec<(Vec2, f64, f64)>> = inland.iter().map(|&c| taken_drawn.iter().map(|&(q, d, b)| (q, d, c.max(b))).collect()).collect();
            // Kept only where it turns less in all than the run it replaces ([`total_turn`]): it exists to take the
            // staircase out, and between two lanes close together it can dive to the shore and back instead (483920
            // #19 at 384 x 288, two teeth where the old run had one jog).
            let old_line: Vec<Vec2> = std::iter::once(r[k].0).chain(old.iter().copied()).chain(std::iter::once(r[e % ns].0)).collect();
            let uniform = std::iter::once(on_shore)
                .chain(inland.into_iter().filter(|_| behind > f64::NEG_INFINITY).map(|c| lay(&|_| behind + c, SETTLE_SIMPLIFY_M)))
                .find(|l| stands(l));
            let by_local = uniform.is_none();
            let picked = uniform
                .or_else(|| {
                    local
                        .iter()
                        .filter(|_| behind > f64::NEG_INFINITY)
                        .map(|t| {
                            // Laid unsimplified, then simplified only inward ([`simplify_out`] turned to the land), so
                            // the simplification never moves it toward a street.
                            let (settled, line) = lay(&|q| local_offset(q, t), 0.0);
                            (settled, merge_short_sides(&simplify_out(&line, SETTLE_LOCAL_SIMPLIFY_M, -orient, false), orient, &clears))
                        })
                        .find(|l| stands_with(l, true) && clears(&l.1) && total_turn(&l.1) < total_turn(&old_line))
                });
            loose.extend([r[k].0, r[e % ns].0]);
            by_local_any |= by_local && picked.is_some();
            pieces.push((picked.map(|(_, new)| new[1..new.len() - 1].to_vec()), old));
        }
        k = e;
    }
    let build = |pieces: &[(Option<Vec<Vec2>>, Vec<Vec2>)]| -> (Vec<Vec2>, Vec<usize>) {
        let (mut out, mut owner) = (Vec::with_capacity(n), Vec::with_capacity(n));
        for (pi, (new, old)) in pieces.iter().enumerate() {
            let pts = new.as_ref().unwrap_or(old);
            out.extend_from_slice(pts);
            owner.extend(std::iter::repeat_n(pi, pts.len()));
        }
        (out, owner)
    };
    // While the ring crosses itself at an edge a settled run drew, the settled runs that own the crossing edges go
    // back to their old points. A crossing between old edges alone was in the ring already and is left (`hug_wall`'s
    // own business).
    loop {
        let (out, owner) = build(&pieces);
        let m = out.len();
        let mut culprits: Vec<usize> = Vec::new();
        for a in 0..m {
            for b in (a + 2)..m {
                if a == 0 && b == m - 1 {
                    continue;
                }
                let crossed = seg_int(out[a], out[(a + 1) % m], out[b], out[(b + 1) % m]).is_some_and(|h| h.t > 1e-6 && h.t < 1.0 - 1e-6 && h.u > 1e-6 && h.u < 1.0 - 1e-6);
                if crossed {
                    culprits.extend([a, (a + 1) % m, b, (b + 1) % m].iter().map(|&i| owner[i]).filter(|&pi| pieces[pi].0.is_some()));
                }
            }
        }
        if culprits.is_empty() {
            return pieces.iter().any(|p| p.0.is_some()).then_some(if by_local_any { drop_loose_ends(out, &loose) } else { out });
        }
        // A settled line folding on itself where its nearest shore point flips between two segments of a bend
        // leaves a loop of a few square metres: cut off as the hug cuts its own ([`untangle`]), not undone.
        if let Some(mut u) = untangle(&out) {
            // The cut can leave a needle of a metre or two where the fold was (246371 #2 at 384 x 288, a 1.6 m hook
            // turning 170 degrees): a vertex turning back by over 150 degrees with a side under a sample step goes.
            let mut k = 0;
            while u.len() > 3 && k < u.len() {
                let m = u.len();
                let (a, v, b) = (u[(k + m - 1) % m], u[k], u[(k + 1) % m]);
                let (p, q) = (v - a, b - v);
                let back = p.dot(q) < -(js_cos(150.0f64.to_radians()).abs()) * p.dot(p).sqrt() * q.dot(q).sqrt();
                if back && p.dot(p).min(q.dot(q)) < SHORE_STEP_M * SHORE_STEP_M {
                    u.remove(k);
                    k = k.saturating_sub(1);
                } else {
                    k += 1;
                }
            }
            if !ring_self_crosses(&u) {
                return Some(if by_local_any { drop_loose_ends(u, &loose) } else { u });
            }
        }
        culprits.into_iter().for_each(|pi| pieces[pi].0 = None);
    }
}

/// Whether every corner of the lot `poly` that lies in `swept` (the ground a
/// new line leaves outside) is within `half` of the new line `line`, so the
/// lot lies inside the line or under its drawn stroke and none of it reaches
/// past the wall. For [`settle_on_shore`]'s lot rule on the line laid behind
/// each street: the houses are built to a lot's edges after the wall, so a
/// lot whose centre is under the wall but which reaches past it puts houses
/// outside it (third verifier, 2026-12-20: 483920 #7). **Must never** pass a
/// lot with a corner in `swept` farther than `half` from the line.
fn lot_under_stroke(poly: &[Vec2], line: &[Vec2], swept: &[Vec2], half: f64) -> bool {
    poly.iter().filter(|&&v| point_in_poly(v, swept)).all(|&v| line.windows(2).any(|w| dist_pt_seg(v, w[0], w[1]) < half))
}

/// [`settle_on_shore`] applied to a built wall (Ruling IB): the ring set on
/// the shore the City Viewer draws ([`drawn_town_shore`] of the site's water
/// raster: its open water on a riverbank site ([`Site::riverbank`]), as the
/// host's `UrbanLayout::water_mask_runs` is, else its whole mask; and there
/// the river channel's edges too), kept off the map's water `guard`, the
/// channel and the map's drawn river strokes `rivers` (`(a, b, width)`), never taking in a street of `g` that stood wholly outside it nor
/// leaving one of `parcels` that stood inside it outside, and every
/// gate kept on the moved ring
/// ([`nearest_on_ring`]). Nothing for a bastioned trace (its ring is the
/// gorge, not the drawn wall), a wall with no ring, or a site with no water
/// raster. Returns whether it moved the ring.
pub fn settle_wall_on_shore(wall_state: &mut WallState, site: &Site, g: &Graph, parcels: &[Parcel], guard: &[(Vec2, Vec2)], rivers: &[(Vec2, Vec2, f64)]) -> bool {
    if wall_state.style == "bastioned" {
        return false;
    }
    let Some(w) = site.water_ctx() else { return false };
    let raster = if site.riverbank() { w.open_water.as_deref().unwrap_or(&[]) } else { w.mask.as_slice() };
    let mut shore = drawn_town_shore(raster, w.mw, w.mh, w.cell_m);
    // On a riverbank site the viewer draws the river from its channel (`Site::water_poly`), which the raster does not
    // hold: its edges are shore too, each turned with the channel on its left by asking `Site::in_channel` half a
    // metre either side. An edge with the channel on both sides or neither (the band's end caps, a bend's fold) is
    // not a shore.
    if site.riverbank() {
        let wp = &site.water_poly;
        for k in 0..wp.len() {
            let (a, b) = (wp[k], wp[(k + 1) % wp.len()]);
            let d = b - a;
            let l = d.dot(d).sqrt();
            if l <= 0.0 {
                continue;
            }
            let (m, nl) = (a.lerp(b, 0.5), Vec2::new(-d.y / l, d.x / l) * 0.5);
            match (site.in_channel(m + nl), site.in_channel(m - nl)) {
                (true, false) => shore.push((a, b)),
                (false, true) => shore.push((b, a)),
                _ => {}
            }
        }
    }
    let wet = |p: Vec2| site.in_channel(p) || rivers.iter().any(|&(a, b, w)| dist_pt_seg(p, a, b) < w / 2.0);
    let Some(ring) = wall_state.ring.as_deref() else { return false };
    // The live streets wholly outside the wall (a quay, a waterfront street), sampled every [`SHORE_STEP_M`]: what a
    // settled run must not take in. A street through a gate stays through the moved wall, its gate kept on it.
    let n = ring.len();
    let outside = |a: Vec2, b: Vec2| !point_in_poly(a, ring) && !point_in_poly(b, ring) && !(0..n).any(|k| seg_int(a, b, ring[k], ring[(k + 1) % n]).is_some());
    // Each sample carries its drawn band (the wall's drawn half-width and the street's), which the line laid behind
    // each street keeps clear of.
    let wall_half = drawn_wall_half_m(&wall_state.style);
    let streets: Vec<ShoreStreet> = g
        .edges
        .iter()
        .filter(|e| e.alive && outside(g.nodes[e.a].pt(), g.nodes[e.b].pt()))
        .flat_map(|e| {
            let (a, b) = (g.nodes[e.a].pt(), g.nodes[e.b].pt());
            let m = (a.dist(b) / SHORE_STEP_M).ceil().max(1.0) as usize;
            let band = drawn_street_half_m(e.cls).map(|h| wall_half + h);
            (0..=m).map(move |t| ShoreStreet { pt: a.lerp(b, t as f64 / m as f64), band })
        })
        .collect();
    // The lots inside the wall: what a run laid inland must not leave outside.
    let lots: Vec<Vec2> = parcels.iter().map(|p| poly_centroid(&p.poly)).filter(|&c| point_in_poly(c, ring)).collect();
    // Their polygons too, in the same order: a lot under the line laid behind each street must not reach past it.
    let plots: Vec<&[Vec2]> = parcels.iter().filter(|p| point_in_poly(poly_centroid(&p.poly), ring)).map(|p| p.poly.as_slice()).collect();
    let Some(r) = settle_on_shore(ring, &shore, guard, &wet, &streets, &lots, &plots, wall_half) else { return false };
    for gt in wall_state.gates.iter_mut() {
        gt.pt = nearest_on_ring(gt.pt, &r);
    }
    wall_state.ring = Some(r);
    true
}

/// The point of the closed loop `ring` nearest `p` (`p` itself when it lies
/// on the ring). For [`shore_snap`]'s caller, which keeps the wall's gates on
/// the moved ring. `p` for a ring of fewer than two points.
pub fn nearest_on_ring(p: Vec2, ring: &[Vec2]) -> Vec2 {
    let mut best: Option<(f64, Vec2)> = None;
    for k in 0..ring.len() {
        let (a, b) = (ring[k], ring[(k + 1) % ring.len()]);
        let ab = b - a;
        let l2 = ab.dot(ab);
        let t = if l2 > 0.0 { ((p - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let q = a + ab * t;
        let d = q.dist(p);
        if best.is_none_or(|(bd, _)| d < bd) {
            best = Some((d, q));
        }
    }
    if ring.len() < 2 { p } else { best.map_or(p, |(_, q)| q) }
}

/// Whether the closed loop `ring` crosses itself ([`first_crossing`]).
pub fn ring_self_crosses(ring: &[Vec2]) -> bool {
    first_crossing(ring).is_some()
}

/// The most of a ring's area one loop [`untangle`] may cut off, as a share.
/// **A labelled judgement**: the crossings the circuit builder makes where a
/// land arc meets its bank walk are slivers of a few square metres (seen on
/// seed 12345 at 384 x 246, 2026-11-15); a loop of 2 % of a town's area is a
/// fold, not a sliver, and the refit is refused instead.
pub const UNTANGLE_MAX_SHARE: f64 = 0.02;

/// `ring` with each small self-crossing loop cut off at the crossing: the
/// shorter side of the loop (by vertex count) is replaced by the crossing
/// point, until none is left. `None` when a loop to cut is over
/// [`UNTANGLE_MAX_SHARE`] of the ring's area, or after `ring.len()` cuts.
/// Used by [`hug_wall`] on a riverbank site (2026-11-15). Must never cut a
/// loop larger than that share, or return a ring that still crosses itself.
pub fn untangle(ring: &[Vec2]) -> Option<Vec<Vec2>> {
    let mut r = ring.to_vec();
    let area = poly_area(ring).abs();
    for _ in 0..ring.len() {
        let Some((a, b, x)) = first_crossing(&r) else { return Some(r) };
        // Inner loop: vertices a+1..=b; outer: the rest.
        let inner: Vec<Vec2> = std::iter::once(x).chain(r[a + 1..=b].iter().copied()).collect();
        let outer: Vec<Vec2> = std::iter::once(x).chain(r[b + 1..].iter().copied()).chain(r[..=a].iter().copied()).collect();
        let (cut, keep) = if inner.len() <= outer.len() { (inner, outer) } else { (outer, inner) };
        if poly_area(&cut).abs() > UNTANGLE_MAX_SHARE * area {
            return None;
        }
        r = keep;
        if r.len() < 6 {
            return None;
        }
    }
    None
}

/// How far inside `ring` the least-enclosed point of `pts` stands, metres:
/// negative when one is outside it. `f64::INFINITY` for no points.
///
/// `arc` is the circuit's drawn land-facing arc ([`WallState::land_arc`], an
/// open polyline). When given, a point **inside** the ring is measured against
/// the arc only: the ring also runs along a shore, where a street may stand at
/// the water's edge, and no clearance is owed to the water. A point **outside**
/// the ring is always measured against the whole ring (a shore street outside
/// it is a real failure).
pub fn least_margin(pts: &[Vec2], ring: &[Vec2], arc: Option<&[Vec2]>) -> f64 {
    let dist_to = |p: Vec2, line: &[Vec2], closed: bool| -> f64 {
        let n = if closed { line.len() } else { line.len().saturating_sub(1) };
        (0..n).map(|i| dist_pt_seg(p, line[i], line[(i + 1) % line.len()])).fold(f64::INFINITY, f64::min)
    };
    let mut worst = f64::INFINITY;
    for p in pts {
        // A street laid along a shore stands within a metre or two of the water
        // wall, which follows the bank 5 m off the shore line (`town_bank`), and
        // may fall either side of it. No clearance is owed there, so a point
        // whose nearest boundary is the water side, and within `SHORE_TOL_M` of
        // it, is not measured.
        if let Some(a) = arc.filter(|a| a.len() >= 2) {
            let (d_ring, d_arc) = (dist_to(*p, ring, true), dist_to(*p, a, false));
            if d_ring <= SHORE_TOL_M && d_arc - d_ring > SHORE_SIDE_M {
                continue;
            }
        }
        let m = if point_in_poly(*p, ring) {
            match arc {
                Some(a) if a.len() >= 2 => dist_to(*p, a, false),
                _ => dist_to(*p, ring, true),
            }
        } else {
            -dist_to(*p, ring, true)
        };
        worst = worst.min(m);
    }
    worst
}

/// Refit `wall_state`'s circuit to the platted town -- the module doc says how
/// and why. Mutates `wall_state` and `g` (stray street edges) only on
/// [`HugOutcome::Refit`]; every other outcome leaves both exactly as they were.
///
/// The circuit's recorded epoch is the original's, so provenance and wall
/// generations read as they did.
///
/// `both_banks` is `generate`'s Ruling FB eligibility (the span tests run
/// only for such a town); `plaza` is the town's market square (`generate`
/// passes a chartered town's market only, never a village green, which may
/// stand outside its wall as the reference's does), read only on a riverbank
/// site (it holds the wall out and must end inside it). Both are
/// not the reference; with `urban_riverbank` off neither changes anything.
#[allow(clippy::too_many_arguments)]
pub fn hug_wall(
    seed: u32,
    site: &Site,
    anchors: &Anchors,
    g: &mut Graph,
    parcels: &[Parcel],
    terrain_aware: bool,
    wall_state: &mut WallState,
    harbour: Option<&HarbourFront>,
    opts: &FortOpts,
    both_banks: bool,
    plaza: Option<&[Vec2]>,
    parallel: bool,
) -> HugOutcome {
    let Some(old_ring) = wall_state.ring.clone() else {
        return HugOutcome::Kept(KeptReason::NoWall);
    };
    if wall_state.style == "bastioned" {
        return HugOutcome::Kept(KeptReason::Bastioned);
    }

    // The mass: lots `build_buildings` will build on (its own floors, so a lot
    // it would leave empty does not hold the wall out), inside the old circuit.
    let mut mass: Vec<Vec2> = Vec::new();
    // Each counted lot's centroid and footprint, for the far-bank test below.
    let mut lot_polys: Vec<(Vec2, &Vec<Vec2>)> = Vec::new();
    let mut lots = 0usize;
    // **Not the reference** (Ruling FB, riverbank sites only): a both-banks
    // town whose circuit rose round the market's bank alone grows its far
    // bank after the wall (`crate::growth::grow_far_bank`), so those lots are
    // outside the circuit; they are gathered here, within the old circuit's
    // own radius of the bridge's far end, for the span test below.
    let rb = site.riverbank();
    let rk_site = (site.kind == "river" || site.kind == "riverthrough") && site.river.len() >= 2;
    let upgrade = rb && both_banks && rk_site && !wall_state.spans_water;
    let mkt_side = site.bank_side(anchors.market);
    let far_end = if upgrade { crate::riverbank::far_bridge_end(site, anchors.market) } else { None };
    let ring_c = poly_centroid(&old_ring);
    let ring_r = old_ring.iter().map(|q| q.dist(ring_c)).fold(0.0, f64::max);
    let mut far_out: Vec<(Vec2, &Vec<Vec2>)> = Vec::new();
    for p in parcels {
        if p.frontage < 3.2 || p.depth < 6.0 || p.poly.len() < 3 {
            continue;
        }
        let c = poly_centroid(&p.poly);
        if !point_in_poly(c, &old_ring) {
            if let Some(fe) = far_end
                && c.dist(fe) <= ring_r
                && site.bank_side(c) != mkt_side
                && !(terrain_aware && lot_suitability(site, p) < TERRAIN_BUILD_MIN)
            {
                far_out.push((c, &p.poly));
            }
            continue;
        }
        // `terrain_aware` leaves a lot below the suitability bar vacant, so it
        // does not hold the wall out either (steep or flood-prone ground).
        if terrain_aware && lot_suitability(site, p) < TERRAIN_BUILD_MIN {
            continue;
        }
        lots += 1;
        lot_polys.push((c, &p.poly));
        mass.extend(p.poly.iter().copied());
    }
    if lots < MIN_LOTS {
        return HugOutcome::Kept(KeptReason::TooFewLots);
    }
    // **Not the reference** (Ruling FB, owner 2026-11-15: the wall must follow
    // the built-up area and not enclose an empty river). The reference decides
    // that a circuit spans the river from the far bank's *street nodes* when
    // the wall rises (`built_mass_hull`), before the far bank has been platted,
    // and always on a `riverthrough` site; on a both-banks town (`both_banks`,
    // `crate::riverbank::BOTH_BANKS_MIN_POP` and up) the refit asks the lots
    // instead ([`one_bank_by_lots`]): the circuit is refitted round the
    // market's bank alone when the other bank holds too few lots to be worth
    // walling, and those few lots stay a suburb outside it. It is never
    // refitted round the other bank alone: the market and its square are the
    // town's heart and stay inside (coordinator, 2026-11-15, defect (a): the
    // first version walled the bigger bank and left the square outside).
    let mut spans_water = wall_state.spans_water;
    // Every counted lot, before the span test below may drop one bank's:
    // the fallback circuit across the river (riverbank sites) is fitted to them.
    let all_lots: Vec<(Vec2, &Vec<Vec2>)> = lot_polys.clone();
    if both_banks && spans_water && rk_site {
        let sides: Vec<f64> = lot_polys.iter().map(|(c, _)| site.bank_side(*c)).collect();
        if let Some(side) = one_bank_by_lots(&sides, mkt_side) {
            spans_water = false;
            lot_polys.retain(|(c, _)| site.bank_side(*c) == side);
            mass = lot_polys.iter().flat_map(|(_, p)| p.iter().copied()).collect();
        }
    }
    // The other way (riverbank sites, both-banks towns): a far bank grown
    // after a one-bank circuit, holding enough lots by the same test, is
    // walled with the market's bank, so the town's two halves share one
    // circuit as a walled city on both banks does.
    if upgrade && !far_out.is_empty() {
        let sides: Vec<f64> = lot_polys.iter().map(|(c, _)| site.bank_side(*c)).chain(far_out.iter().map(|_| -mkt_side)).collect();
        if one_bank_by_lots(&sides, mkt_side).is_none() {
            spans_water = true;
            for (c, p) in &far_out {
                lot_polys.push((*c, p));
                mass.extend(p.iter().copied());
            }
        }
    }
    // **Not the reference** (2026-11-15, defect (a), riverbank sites only):
    // the market square holds the wall out like a lot, so the refit never
    // leaves the town's square outside its own circuit.
    // Whether or not the circuit the town grew held it: a square left
    // outside that circuit (the reference's wall rises from the street nodes
    // at one epoch and can miss a square on the bank) is taken in by the
    // refit, or the refit is given up (`outline`'s `keep`).
    let plaza = plaza.filter(|p| rb && p.len() >= 3);
    let rk = site.kind == "river" || site.kind == "riverthrough";
    let old_area = poly_area(&old_ring).abs();
    // The circuits to try, in order: the one the span tests chose, and, on a
    // riverbank river site whose choice was one bank, a circuit across the
    // river round every lot (2026-11-15: where the river is a stub at the box
    // edge, the bank split cuts the town in two and no one-bank circuit fits
    // it; seed 483920 #0 at 2 048 x 1 311 kept the reference's circuit round
    // empty ground that way).
    // The other way round too: a circuit the span tests sent across the
    // river that cannot be drawn there (the two quarters face each other
    // nowhere, so `outline` sees two towns) falls back to the market's bank
    // alone (seed 483920 #11 at 384 x 288: `MarginNotMet` and the grown
    // circuit kept round an unbuilt bay before this).
    let mut cands: Vec<(bool, Vec<(Vec2, &Vec<Vec2>)>)> = vec![(spans_water, lot_polys.clone())];
    if rb && rk_site && !spans_water {
        let mut every = all_lots.clone();
        every.extend(far_out.iter().map(|(c, p)| (*c, *p)));
        cands.push((true, every));
    } else if rb && rk_site && spans_water {
        cands.push((false, all_lots.iter().copied().filter(|(c, _)| site.bank_side(*c) == mkt_side).collect()));
    }
    let mut last = KeptReason::MarginNotMet;
    // Ruling FE item 1: two passes over the candidates. The first takes only
    // a circuit [`taut_hull`] could pull taut without walling open ground
    // over [`OPEN_PATCH_MAX_M2`], so a circuit across the river round an
    // empty far-bank field gives way to the market bank's own (seed 246371 #2
    // at 384, 2026-11-15: 1.64 ha); the second, only when no candidate passed
    // the first, takes the tautest circuit as before.
    for strict in [true, false] {
    'cand: for (spans, lots_c) in cands.iter().cloned() {
        let mut mass: Vec<Vec2> = if spans == spans_water { mass.clone() } else { lots_c.iter().flat_map(|(_, p)| p.iter().copied()).collect() };
        // A circuit across the river (riverbank sites): the water between the
        // two banks' quarters joins their outlines, so the wall crosses the
        // river at two water gates and encloses the reach the town faces
        // across, as a walled river town's does; elsewhere the river stays
        // outside. A centreline vertex counts where both banks hold a lot
        // within `river_w / 2 + CLOSE_R_M` of it; it and the channel's two
        // edges there join the outline (water, so not mass). Without it the
        // two quarters were joined only along the bridge, a 16 m neck the
        // wall drew as a loop into the river (seed 483920 #11 at 384 x 288),
        // and a bridge where the quarters do not face each other still drew
        // one; so the bridge itself joins nothing, and quarters that face
        // each other nowhere are not one walled town.
        let mut connect: Vec<Vec2> = Vec::new();
        if rb && spans && rk_site {
            let reach = site.river_w / 2.0 + CLOSE_R_M;
            let sides: Vec<(Vec2, f64)> = lots_c.iter().map(|(c, _)| (*c, site.bank_side(*c))).collect();
            for w in site.river.windows(2) {
                let (a, b) = (w[0], w[1]);
                let n = (b - a).rot90().norm();
                for c in edge_samples(a, b) {
                    let faces = |side: f64| sides.iter().any(|(p, sd)| *sd == side && p.dist(c) <= reach);
                    if faces(1.0) && faces(-1.0) {
                        connect.extend([c, c + n * (site.river_w / 2.0), c + n * (-site.river_w / 2.0)]);
                    }
                }
            }
        }
        if let Some(pz) = plaza {
            mass.extend(pz.iter().copied());
        }

        // Street edges those lots front join the mass; every other non-primary edge
        // inside the old circuit is a candidate for removal.
        let lot_corners = mass.clone();
        let near_corner = |p: Vec2| lot_corners.iter().any(|m| m.dist(p) <= FRONT_REACH_M);
        let mut stray: Vec<usize> = Vec::new();
        // Ruling IB (PS-7, a town with a street grain only): the street joining a crossing to the market is the
        // town's road to its bridge, never a stray street (483920 #19 at 2 048 x 1 536: its approach fronted no lot,
        // was taken, and the bridge was pruned with its island).
        let approaches = if parallel { crate::setback::bridge_roads(site, g, anchors.market) } else { std::collections::HashSet::new() };
        for e in &g.edges {
            if !e.alive || e.cls == "primary" || approaches.contains(&e.id) {
                continue;
            }
            let (a, b) = (g.nodes[e.a].pt(), g.nodes[e.b].pt());
            // Edges with an end outside the old circuit are the extramural network.
            if !(point_in_poly(a, &old_ring) && point_in_poly(b, &old_ring)) {
                continue;
            }
            let samples = edge_samples(a, b);
            if samples.iter().any(|s| near_corner(*s)) {
                mass.extend(samples);
            } else {
                stray.push(e.id);
            }
        }

        // A street sample on a bridge, quay or ford stands in the water, which no wall
        // encloses (the circuit follows the bank): drop those points, with the same
        // water tests `build_wall`'s land classification uses.
        mass.retain(|p| if rk { site.river_dist(*p) > site.river_w / 2.0 + 1.0 } else { !site.is_water(*p) });
        // **Not the reference** (2026-11-15, riverbank sites only): the points
        // within [`BANK_EXEMPT_M`] of the bank owe the wall no clearance. Ruling
        // EZ item 1's houses stand on the water there, and the circuit's water
        // side is the bank itself; where the land arc meets the bank walk such a
        // point fell a metre either side of the ring and refused the refit of a
        // town that otherwise fitted (seed 12345 at 384 x 246, the town at
        // (108,71): `MarginNotMet` on points 3-5 m from the bank).
        let inland: Vec<Vec2> = if rb && rk { mass.iter().copied().filter(|p| site.river_dist(*p) > site.river_w / 2.0 + BANK_EXEMPT_M).collect() } else { Vec::new() };
        let c0 = poly_centroid(&convex_hull(&mass));
        let mut pad = CLEARANCE_M;
        // **Not the reference** (2026-11-15, defect (b), riverbank sites only):
        // the circuit follows [`outline`], the built area with its gaps under
        // `2 * CLOSE_R_M` closed over, not the star [`envelope`], and a circuit
        // across the river keeps that shape instead of the reference's convex
        // hull (`BuiltMass::exact`). No star there: where the outline cannot
        // be drawn (the town in separate quarters, or a clearance grown to
        // `CLOSE_R_M`) this circuit is given up.
        let mut out_polys: Vec<&[Vec2]> = lots_c.iter().map(|(_, p)| p.as_slice()).collect();
        if let Some(pz) = plaza {
            out_polys.push(pz);
        }
        // The points the margin is measured on: the mass (on a riverbank river
        // site its inland part), less any detached lot [`outline`] leaves out.
        let mut margin_pts: Vec<Vec2> = if rb && rk { inland.clone() } else { mass.clone() };
        for _ in 0..=MAX_REFITS {
            let mut trial = wall_state.clone();
            let hull = if rb {
                match outline(&out_polys, &[mass.as_slice(), connect.as_slice()].concat(), pad, plaza.map(poly_centroid)) {
                    Some((h, dropped)) => {
                        // A detached lot the loop leaves out owes it no margin.
                        let near = |p: &Vec2| dropped.iter().any(|d| d.dist(*p) <= 1.5 * OUTLINE_CELL_M);
                        margin_pts = if rb && rk { inland.clone() } else { mass.clone() };
                        margin_pts.retain(|p| !near(p));
                        h
                    }
                    None => continue 'cand,
                }
            } else {
                envelope(c0, &mass, pad)
            };
            // Ruling FE item 1 (2026-11-15): the traced hull pulled taut into
            // straight runs between towers ([`tauten`]); it only moves outward,
            // so the margin below still holds or the refit widens as before.
            let (hull, open_ok) = taut_hull(&hull, &out_polys, site, TAUT_POCKET_MAX_M2);
            if strict && !open_ok {
                last = KeptReason::Refused;
                continue 'cand;
            }
            let built = BuiltMass { hull, spans_water: spans, exact: rb, taut: true };
            build_wall_from_mass(seed, site, anchors, g, &mut trial, wall_state.epoch, harbour, opts, built, false);
            let Some(ring) = trial.ring.clone() else {
                last = KeptReason::Refused;
                continue 'cand;
            };
            let ring = ring.as_slice();
            if trial.ring == wall_state.ring {
                last = KeptReason::Refused;
                continue 'cand;
            }
            // **Not the reference** (2026-11-15, riverbank sites only): where
            // the circuit builder's land arc meets its bank walk the ring can
            // cross itself in a sliver; [`untangle`] cuts those off, and a ring
            // folded over the town (a loop over `UNTANGLE_MAX_SHARE` of its area)
            // is no wall (seed 12345 at 384 x 246, the town at (375,134),
            // before this: a refit across the town).
            let untangled;
            let ring = if rb && ring_self_crosses(ring) {
                let Some(u) = untangle(ring) else {
                    last = KeptReason::Refused;
                    continue 'cand;
                };
                trial.ring = Some(u.clone());
                untangled = u;
                untangled.as_slice()
            } else {
                ring
            };
            let margin = least_margin(&margin_pts, ring, trial.land_arc.as_deref());
            // The market square must be inside the circuit taken (defect (a)):
            // where the bank walk or `untangle` cut the square's corner of
            // the town off, this circuit is given up and the next one tried
            // (the census at 384: 12 squares outside on 3 seeds before this).
            if plaza.is_some_and(|pz| !point_in_poly(poly_centroid(pz), ring)) {
                last = KeptReason::Refused;
                continue 'cand;
            }
            if parallel && ring_is_jagged(ring) {
                last = KeptReason::Jagged;
                continue 'cand;
            }
            if margin >= MIN_MARGIN_M {
                let area_ratio = poly_area(ring).abs() / old_area;
                // A circuit widened across the river to take in the far bank
                // (Ruling FB, above) is larger than the one it replaces by design.
                if area_ratio > MAX_AREA_RATIO && !(spans && !wall_state.spans_water) {
                    last = KeptReason::NotSmaller;
                    continue 'cand;
                }
                // Take the stray streets that now leave the ring (an end outside it,
                // or a crossing of it); the ones still wholly inside stay.
                let mut removed = 0usize;
                for &id in &stray {
                    let (a, b) = (g.nodes[g.edges[id].a].pt(), g.nodes[g.edges[id].b].pt());
                    if !point_in_poly(a, ring) || !point_in_poly(b, ring) || !ring_crossings(ring, a, b).is_empty() {
                        kill_edge(g, id);
                        removed += 1;
                    }
                }
                *wall_state = trial;
                return HugOutcome::Refit { clearance_m: pad, area_ratio, streets_removed: removed };
            }
            // Widen by what was missing (a point outside the ring has a negative
            // margin, which this also covers), plus a metre so the next build
            // clears the bar instead of meeting it.
            pad += MIN_MARGIN_M - margin + 1.0;
            last = KeptReason::MarginNotMet;
        }
    }
    }
    HugOutcome::Kept(last)
}
