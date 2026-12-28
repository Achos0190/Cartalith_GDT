//! Owner Ruling GO (2026-11-22, `LARGE_ITEM_RULINGS.md`; Ruling GN gives the
//! why): faction borders that come to rest on terrain. Three pieces, from
//! `BORDER_FORMATION_RESEARCH.md` §3:
//!
//! - **O1, a territory friction field** ([`territory_friction`]). The territory
//!   sweep used to run over `build_travel_cost`, whose land cost is `1 + 50·slope²`
//!   and is 1.000 on the median land cell (research §1.4, measured), so the
//!   cost-distance Voronoi was a weighted straight-line one. The friction field
//!   multiplies that cost by relief (height above the range-scale mean: ridges
//!   and uplands), by the biome friction the router already uses (forest,
//!   scrub, ice/tundra/desert) and by the lowland marsh penalty, discounts the
//!   relief on the route-corridor (pass) detector's cells, and charges rivers
//!   both ways through an edge cost: cheap to travel along, dear to cross.
//!   Canyons are dear through their rivers and are snapping walls (O2).
//! - **O2, seam snapping** ([`snap_seams`]). A finishing step: within a bounded
//!   band either side of each faction seam, the two sides are re-flooded from
//!   the band's edges with ridge crests, canyon floors and major rivers as
//!   walls, so a seam with such a feature inside the band comes to rest on it.
//! - **O4, the drawn border line** ([`border_polylines`]): the seams between
//!   owners as smoothed polylines in continuous grid coordinates, for the
//!   shell's overlay (which the export draws too).
//!
//! Owner Ruling HR (2026-11-23): provinces follow the same logic, behind the
//! same strength. [`provinces_terrain`] grows each faction's provinces from
//! their seats over the same friction and snaps the seams between them to the
//! same walls, never across a faction border; [`carry_provinces`] keeps that
//! shape when the claim grid is edited; [`province_polylines`] draws the seams.
//!
//! **The road cost is never touched.** The friction is a second field built
//! from it; `build_travel_cost` and everything that reads it (roads, the
//! journey planner, the settlement explanation) are bit-identical whatever
//! the strength.
//!
//! **Strength 0 is today's territory by control flow**, not by arithmetic:
//! [`assign_territory_terrain`] calls [`crate::assign_territory`] and returns.
//! No JS golden reads territory (`assign_territory`'s own doc: the reference
//! has no algorithmic territory), so this module has no reference to match;
//! it is new design under `DECISIONS.md` §7p, verified by the tests below and
//! by `cartalith-godot`'s `border_harness` measurement.
//!
//! What it must never do: change `build_travel_cost`'s output, leave a
//! settlement's own cell to another faction than the sweep gave it, or claim
//! a water cell.

// Our own maths, not the platform's: one seed gives one world on every device (Ruling LE, FX-10b/c).
use cartalith_jsmath::js_pow;
use rayon::prelude::*;

use crate::{NamedSettlement, Province};

/// The rasters the friction and the snapping read, all `gw * gh`, all as
/// `compute_civilisation` already holds them.
pub struct BorderTerrain<'a> {
    /// The height field (`WorldState::field`, normalised units).
    pub field: &'a [f32],
    /// The civ layer's river order (the network roads are priced on).
    pub river_order: &'a [i16],
    /// `build_biome_raster`'s 1-based biome index.
    pub biome: &'a [u8],
    /// `build_route_corridors`' pass/corridor strength in `0..=1`.
    pub corridors: &'a [f32],
    /// Full-resolution flow accumulation, for the marsh penalty.
    pub flow: &'a [f32],
    /// `river_flow_thresh` for this grid, for the marsh penalty.
    pub flow_thresh: f64,
    pub gw: usize,
    pub gh: usize,
    pub sea: f64,
    /// X-wrapped world.
    pub world: bool,
}

/// Relief cost at strength 1: a cell [`TPI_REF`] or more above its window
/// mean costs `1 + RELIEF_K` times its road cost. Labelled judgement, swept
/// with the window on the three research seeds at 384 wide (`border_harness`,
/// 2026-11-22; 6, 12 and 24 tried): 12 put the most border on high ground
/// without a faction losing more than 1.7x its area.
const RELIEF_K: f64 = 12.0;

/// Local-relief window radius as a fraction of the grid width: `gw / 48`,
/// about 83 km on the 4 000 km research worlds, i.e. range scale. Swept
/// (`gw / 32`, `/48`, `/96`): the research's own `gw / 85`-ish ridge window
/// read the terrain's grid-scale texture and left borders ragged and no more
/// often on high ground; `/48` and `/32` both put borders on high ground,
/// `/32` at the cost of river borders on one seed. Labelled judgement.
const TPI_RADIUS_DIV: usize = 48;

/// Height above the window mean (normalised field units) at which the relief
/// term saturates. Between the 90th and 97th percentile of `|tpi|` on land at
/// this window on the research seeds, at 384 and 2048 wide (0.037-0.080 and
/// 0.071-0.139 measured 2026-11-22; `border_harness` prints the distribution),
/// so only the upper tenth or so of the land pays the full relief cost.
/// Only height ABOVE the mean costs: a valley floor is where a river and a
/// road run and is not a barrier (taking `|tpi|` made valleys walls).
/// Canyons enter as their rivers' crossings and as [`snap_seams`] walls.
/// A steepness term was tried too (slope at the route corridors' `/6`
/// normalisation, then at `/20`, `/30`, `/40`) and on every setting put less
/// border on high ground and shrank one faction up to 3x, so there is none.
const TPI_REF: f64 = 0.06;

/// How much of the relief term a full-strength corridor (pass) cell keeps
/// off: `1 - PASS_K * corridor`. Q6's default: passes keep low friction, so
/// they pull a border over the ridge to whoever holds the approach.
const PASS_K: f64 = 0.8;

/// Travel along a river (both cells on a major river) costs `1 - RIVER_ALONG`
/// of the bank cost at strength 1: the connector role (Q4's default). Swept
/// (0, 0.3, 0.5): 0.5 let a river-mouth capital ride its river far enough
/// that borders sat on rivers less often than land does on two seeds.
const RIVER_ALONG: f64 = 0.3;

/// Crossing a major river at strength 1 costs as much as this many flat cells
/// of a 1024-wide grid (scaled by `gw / 1024`, so a crossing is the same
/// fraction of a capital's reach at every resolution). The barrier role.
/// Labelled judgement, swept with `RELIEF_K`.
const RIVER_CROSS_1024: f64 = 30.0;

/// Seam-snapping reach as a fraction of the grid width (O2's bounded band):
/// a seam moves at most `gw / SNAP_REACH_DIV` cells (6 at 384, 32 at 2048;
/// about 60 km on the 4 000 km research worlds). Labelled judgement.
const SNAP_REACH_DIV: usize = 64;

/// Normalised relief (`|tpi| / TPI_REF`) a crest or canyon floor needs to be a
/// snapping wall. Labelled judgement: low enough that a real range's crest is
/// continuous, high enough that a plain's ripples are not walls.
const FEATURE_TPI: f64 = 0.35;

/// Signed local relief: each land cell's height minus the mean height of the
/// `(2r+1)^2` window around it (clamped at the grid edge), by a summed-area
/// table. Water cells read 0.
fn local_relief(t: &BorderTerrain) -> Vec<f32> {
    local_relief_of(t.field, t)
}

/// [`local_relief`] of `field` (the raw height field or a smoothed copy),
/// with `t`'s grid, sea level and window.
fn local_relief_of(field: &[f32], t: &BorderTerrain) -> Vec<f32> {
    let (gw, gh) = (t.gw, t.gh);
    let r = (gw / TPI_RADIUS_DIV).max(2);
    let w1 = gw + 1;
    let mut sat = vec![0f64; w1 * (gh + 1)];
    for y in 0..gh {
        let mut row = 0f64;
        for x in 0..gw {
            row += field[y * gw + x] as f64;
            sat[(y + 1) * w1 + x + 1] = sat[y * w1 + x + 1] + row;
        }
    }
    let mut out = vec![0f32; gw * gh];
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        let h = field[i] as f64;
        if h < t.sea {
            return;
        }
        let (x, y) = (i % gw, i / gw);
        let (x0, x1) = (x.saturating_sub(r), (x + r + 1).min(gw));
        let (y0, y1) = (y.saturating_sub(r), (y + r + 1).min(gh));
        let s = sat[y1 * w1 + x1] - sat[y0 * w1 + x1] - sat[y1 * w1 + x0] + sat[y0 * w1 + x0];
        let mean = s / ((x1 - x0) * (y1 - y0)) as f64;
        *o = (h - mean) as f32;
    });
    out
}

/// O1's per-cell friction and river mask, plus the strength they were built
/// at. `node` is the cost [`crate::road_dijkstra_multi`]'s default edge reads;
/// [`Friction::edge`] adds the river's two signs.
pub struct Friction {
    /// Land: road cost x relief x biome x marsh multipliers. Water: infinite.
    pub node: Vec<f32>,
    /// A major river cell (order >= `river_class::NAVIGABLE_ORDER`).
    pub river: Vec<bool>,
    strength: f64,
    cross: f64,
    gw: usize,
}

/// Builds O1's friction from the road cost `cost` (`build_travel_cost`'s
/// output, read, never written). Per land cell: `cost x (1 + s·RELIEF_K·ridge·pass)
/// x biome^s x marsh^s`, with `ridge` the height above the window mean over
/// [`TPI_REF`] (clamped to `0..=1`) and `pass = 1 - PASS_K·corridor`. Water
/// stays infinite. `strength` in `0..=1` scales every term: the
/// relief and river terms linearly, the biome and marsh multipliers as powers,
/// so `strength == 0` gives back `cost` exactly and the river edge terms
/// vanish (though [`assign_territory_terrain`] never builds one at 0).
pub fn territory_friction(cost: &[f32], t: &BorderTerrain, strength: f64) -> Friction {
    let s = strength.clamp(0.0, 1.0);
    let tpi = local_relief(t);
    let node: Vec<f32> = (0..t.gw * t.gh)
        .into_par_iter()
        .map(|i| {
            let c = cost[i] as f64;
            if !c.is_finite() {
                return f32::INFINITY;
            }
            let ridge = (tpi[i] as f64 / TPI_REF).clamp(0.0, 1.0);
            let pass = 1.0 - PASS_K * (t.corridors[i] as f64).clamp(0.0, 1.0);
            let relief = 1.0 + s * RELIEF_K * ridge * pass;
            let biome = js_pow(crate::civ_biome_friction(t.biome[i]), s);
            let marsh = js_pow(crate::civ_swamp_penalty(Some(t.flow), t.flow_thresh, t.field[i] as f64, t.sea, i), s);
            (c * relief * biome * marsh) as f32
        })
        .collect();
    let river = t.river_order.iter().map(|&o| o >= crate::river_class::NAVIGABLE_ORDER).collect();
    Friction { node, river, strength: s, cross: RIVER_CROSS_1024 * t.gw as f64 / 1024.0, gw: t.gw }
}

/// Box mean of `a` over a `(2r+1)^2` window clamped at the grid edge.
///
/// Not `cartalith_terrain::{box_h, box_v}` in a row (REFACTOR_PLAN.md D-9): the window is cut at the edge and divided by
/// its own size, from one table of `f64` sums, where those repeat the edge cell and round to `f32` in between.
fn box_blur(a: &[f32], gw: usize, gh: usize, r: usize) -> Vec<f32> {
    let w1 = gw + 1;
    let mut sat = vec![0f64; w1 * (gh + 1)];
    for y in 0..gh {
        let mut row = 0f64;
        for x in 0..gw {
            row += a[y * gw + x] as f64;
            sat[(y + 1) * w1 + x + 1] = sat[y * w1 + x + 1] + row;
        }
    }
    (0..gw * gh)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            let (x0, x1) = (x.saturating_sub(r), (x + r + 1).min(gw));
            let (y0, y1) = (y.saturating_sub(r), (y + r + 1).min(gh));
            ((sat[y1 * w1 + x1] - sat[y0 * w1 + x1] - sat[y1 * w1 + x0] + sat[y0 * w1 + x0]) / ((x1 - x0) * (y1 - y0)) as f64) as f32
        })
        .collect()
}

impl Friction {
    /// The step cost from cell `i` to its neighbour `j` (`dx`, `dy` in
    /// `-1..=1`): the default `len * (node_i + node_j) / 2`, then
    ///
    /// - both on a major river: times `1 - s * RIVER_ALONG` (travel along);
    /// - one on a river and one off: plus half a crossing (a bank each way,
    ///   so entering and leaving a one-cell river costs one whole crossing);
    /// - a diagonal step between two off-river cells whose two corner cells
    ///   are both river (slipping between diagonal river cells): plus one
    ///   whole crossing, so an 8-connected river cannot be crossed for free.
    pub fn edge(&self, i: usize, j: usize, dx: isize, dy: isize) -> f64 {
        let diag = dx != 0 && dy != 0;
        let len = if diag { std::f64::consts::SQRT_2 } else { 1.0 };
        let base = len * 0.5 * (self.node[i] as f64 + self.node[j] as f64);
        let (ri, rj) = (self.river[i], self.river[j]);
        if ri && rj {
            base * (1.0 - self.strength * RIVER_ALONG)
        } else if ri != rj {
            base + 0.5 * self.strength * self.cross
        } else if diag {
            // The corners share a row with one end and a column with the
            // other; `j`'s column is `i`'s column plus `dx` (mod wrap), so
            // read them off `j` and `i` rather than re-deriving the wrap.
            let (xi, xj) = (i % self.gw, j % self.gw);
            let (ci, cj) = (i - xi + xj, j - xj + xi);
            if self.river[ci] && self.river[cj] {
                base + self.strength * self.cross
            } else {
                base
            }
        } else {
            base
        }
    }
}

/// Territory for a world under Ruling GO. `strength <= 0`: exactly
/// [`crate::assign_territory`] (by control flow). Otherwise the same
/// cost-distance sweep over [`territory_friction`]'s field with its river edge
/// cost, then [`snap_seams`].
pub fn assign_territory_terrain(
    settlements: &[NamedSettlement],
    cost: &[f32],
    t: &BorderTerrain,
    strength: f64,
) -> Vec<i32> {
    if strength <= 0.0 {
        return crate::assign_territory(settlements, cost, t.gw, t.gh, t.world);
    }
    let fr = territory_friction(cost, t, strength);
    let edge = |i: usize, j: usize, dx: isize, dy: isize| fr.edge(i, j, dx, dy);
    let mut owner = crate::assign_territory_with_edges(settlements, &fr.node, t.gw, t.gh, t.world, &edge);
    drop(fr);
    let features = feature_walls(t);
    let pins: Vec<usize> = settlements.iter().map(|s| s.placement.y * t.gw + s.placement.x).collect();
    snap_seams(&mut owner, &features, &pins, t.gw, t.gh, (t.gw / SNAP_REACH_DIV).max(2));
    owner
}

/// Owner Ruling HR: provinces for a world under Ruling GO. `strength <= 0`:
/// exactly [`crate::civ_generate_provinces`] (by control flow; the JS
/// reference `_civGenerateProvinces` is that path). Otherwise:
///
/// 1. the province list is [`crate::civ_generate_provinces`]' own, so every
///    `Province::id` (which the vault links by) is the one the Voronoi path
///    gives for the same seats;
/// 2. each seat grows its province over [`territory_friction`]'s field with
///    its river edge cost, through the same sweep nations use
///    ([`crate::assign_territory_with_edges`]: seats weighted by population),
///    with every step between cells of different factions impassable, so a
///    province never leaves its faction. A seat standing on another faction's
///    land seeds nothing (it would flood that faction);
/// 3. an owned cell no seat reached (an exclave, or a faction whose seat
///    stands outside it) takes the Voronoi path's province, so provinces still
///    partition their faction with no gaps;
/// 4. the seams between one faction's provinces snap to [`feature_walls`] by
///    [`snap_seams`], run once per faction on that faction's cells alone (the
///    rest read as unowned, which `snap_seams` never claims), with the
///    faction's seats as pins: a seat never leaves its own province, while
///    another settlement may change province (it never changes faction).
///    Pinning every settlement was measured too (`province_harness`, three
///    seeds at 384 and 2048, 2026-11-23): identical output on all six.
///
/// What it must never do: put a cell in a province of another faction than
/// `territory` gives it, leave an owned cell of a seeded faction without a
/// province, or number a province differently from the Voronoi path.
pub fn provinces_terrain(
    settlements: &[NamedSettlement],
    territory: &[i32],
    cost: &[f32],
    t: &BorderTerrain,
    strength: f64,
) -> (Vec<i32>, Vec<Province>) {
    let (gw, gh) = (t.gw, t.gh);
    let (voronoi, list) = crate::civ_generate_provinces(settlements, territory, gw, gh);
    if strength <= 0.0 {
        return (voronoi, list);
    }
    let seats: Vec<NamedSettlement> = list
        .iter()
        .filter_map(|p| {
            let mut s = settlements[p.capital_settlement_index].clone();
            let own = territory[s.placement.y * gw + s.placement.x] == p.faction;
            s.placement.capital = true;
            s.placement.faction = p.id;
            own.then_some(s)
        })
        .collect();
    let fr = territory_friction(cost, t, strength);
    let edge = |i: usize, j: usize, dx: isize, dy: isize| {
        if territory[i] != territory[j] {
            f64::INFINITY
        } else {
            fr.edge(i, j, dx, dy)
        }
    };
    let grown = crate::assign_territory_with_edges(&seats, &fr.node, gw, gh, t.world, &edge);
    drop(fr);
    let mut province: Vec<i32> = grown.iter().zip(&voronoi).zip(territory).map(|((&g, &v), &f)| if f > 0 && g == 0 { v } else { g }).collect();
    let walls = feature_walls(t);
    let reach = (gw / SNAP_REACH_DIV).max(2);
    let factions: std::collections::BTreeSet<i32> = list.iter().map(|p| p.faction).collect();
    for f in factions {
        let mut own: Vec<i32> = province.iter().zip(territory).map(|(&p, &o)| if o == f { p } else { 0 }).collect();
        let pins: Vec<usize> = list
            .iter()
            .filter(|q| q.faction == f)
            .map(|q| &settlements[q.capital_settlement_index].placement)
            .map(|s| s.y * gw + s.x)
            .collect();
        snap_seams(&mut own, &walls, &pins, gw, gh, reach);
        for ((p, &o), &f2) in province.iter_mut().zip(&own).zip(territory) {
            if f2 == f {
                *p = o;
            }
        }
    }
    (province, list)
}

/// Owner Ruling HR: provinces rebuilt over an edited claim grid (a paint
/// commit, a polity move, a city-state change) on a world whose provinces
/// follow the terrain. The list is [`crate::civ_generate_provinces`]' over the
/// new grid (ids as that path numbers them). A cell keeps the province it had
/// in `old` when that province is still seated (the old id at a new seat's own
/// cell names it; an old id two seats claim is dropped) and still belongs to
/// the cell's faction; any other owned cell takes the Voronoi path's province.
/// A seat standing on another faction's land names nothing, as it seeds
/// nothing in [`provinces_terrain`]: its cell holds that other faction's
/// province, and claiming it would drop that province (two seats) and re-cut
/// it by nearest seat on a grid nobody edited (Ruling IH's seed-483920 world,
/// 206 cells, found 2026-11-29).
/// The friction rasters are not resident after a generate, so this keeps the
/// grown and snapped shape rather than regrowing it.
///
/// ponytail: painted-in cells get the nearest seat, not a friction growth or a
/// snap; regrowing needs the river, biome and corridor rasters rebuilt (a
/// Recompute does that).
///
/// `old` of the wrong length: exactly the Voronoi path.
pub fn carry_provinces(old: &[i32], settlements: &[NamedSettlement], territory: &[i32], gw: usize, gh: usize) -> (Vec<i32>, Vec<Province>) {
    let (mut province, list) = crate::civ_generate_provinces(settlements, territory, gw, gh);
    if old.len() != gw * gh {
        return (province, list);
    }
    let mut map: std::collections::HashMap<i32, Option<i32>> = Default::default();
    for p in &list {
        let s = &settlements[p.capital_settlement_index].placement;
        let o = old[s.y * gw + s.x];
        if o > 0 && territory[s.y * gw + s.x] == p.faction {
            map.entry(o).and_modify(|v| *v = None).or_insert(Some(p.id));
        }
    }
    for (i, c) in province.iter_mut().enumerate() {
        if let Some(Some(p)) = map.get(&old[i]) {
            if list[*p as usize - 1].faction == territory[i] {
                *c = *p;
            }
        }
    }
    (province, list)
}

/// O2's walls: major-river cells, ridge crests and canyon floors. A crest is
/// a land cell at least [`FEATURE_TPI`] above its window mean that is a strict
/// local maximum along at least one of the four axes (so the wall is a line,
/// not the whole high ground); a canyon floor is the same below the mean and a
/// minimum. Water is never a wall (it is never owned, so never in a band).
pub fn feature_walls(t: &BorderTerrain) -> Vec<bool> {
    let (gw, gh) = (t.gw, t.gh);
    let reach = (gw / SNAP_REACH_DIV).max(2);
    // Read on a lightly smoothed field: the raw field's grid-scale texture
    // makes a crest test fire in combs, and a comb of walls saws the seam.
    let fs = box_blur(t.field, gw, gh, (gw / 192).max(1));
    let tpi = local_relief_of(&fs, t);
    let mut out = vec![false; gw * gh];
    out.par_iter_mut().enumerate().for_each(|(i, o)| {
        if (t.field[i] as f64) < t.sea {
            return;
        }
        if t.river_order[i] >= crate::river_class::NAVIGABLE_ORDER {
            *o = true;
            return;
        }
        let rel = tpi[i] as f64 / TPI_REF;
        if rel.abs() < FEATURE_TPI {
            return;
        }
        let (x, y) = (i % gw, i / gw);
        if x == 0 || y == 0 || x + 1 == gw || y + 1 == gh {
            return;
        }
        let h = fs[i];
        let up = rel > 0.0;
        let pairs = [(i - 1, i + 1), (i - gw, i + gw), (i - gw - 1, i + gw + 1), (i - gw + 1, i + gw - 1)];
        *o = pairs.iter().any(|&(a, b)| if up { h > fs[a] && h > fs[b] } else { h < fs[a] && h < fs[b] });
    });
    // Drop wall fragments shorter than twice the reach (8-connected): a seam
    // should come to rest on a range or a river, not on a knoll.
    let min_len = 2 * reach;
    let mut seen = vec![false; gw * gh];
    let mut comp = Vec::new();
    for s0 in 0..gw * gh {
        if !out[s0] || seen[s0] {
            continue;
        }
        comp.clear();
        comp.push(s0);
        seen[s0] = true;
        let mut k = 0;
        while k < comp.len() {
            let i = comp[k];
            k += 1;
            let (x, y) = ((i % gw) as isize, (i / gw) as isize);
            for dy in -1..=1isize {
                for dx in -1..=1isize {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= gw as isize || ny >= gh as isize {
                        continue;
                    }
                    let j = ny as usize * gw + nx as usize;
                    if out[j] && !seen[j] {
                        seen[j] = true;
                        comp.push(j);
                    }
                }
            }
        }
        if comp.len() < min_len {
            for &i in &comp {
                out[i] = false;
            }
        }
    }
    out
}

/// O2: snaps each faction-to-faction seam onto a feature wall within `reach`.
///
/// The band is every owned cell within `reach` 4-steps of a seam (a cell
/// with a 4-neighbour of another owning faction). Each band cell is re-owned
/// by a 4-connected flood that starts, labelled with their own owner, from the
/// owned cells just outside the band, and that cannot enter a wall cell. With no wall in the band the two floods meet near where
/// the seam was; with a wall across it, each side stops at the wall, so the
/// seam lands on it. A wall cell then takes the owner of its nearest flooded
/// 4-neighbour (its current owner on a tie or when none is flooded); a band
/// cell no flood reaches keeps its owner. Finally, any 4-connected run of
/// changed cells holding one of the `pins` (settlement cells) is put back, so
/// no settlement changes faction. Unowned cells are never claimed and owned
/// cells are never released.
pub fn snap_seams(owner: &mut [i32], walls: &[bool], pins: &[usize], gw: usize, gh: usize, reach: usize) {
    use std::collections::VecDeque;
    let n = gw * gh;
    let nbrs = |i: usize| {
        let (x, y) = (i % gw, i / gw);
        let mut v = [usize::MAX; 4];
        if x > 0 { v[0] = i - 1; }
        if x + 1 < gw { v[1] = i + 1; }
        if y > 0 { v[2] = i - gw; }
        if y + 1 < gh { v[3] = i + gw; }
        v
    };
    // Band: BFS distance from the seam, up to `reach`.
    const FAR: u32 = u32::MAX;
    let mut band = vec![FAR; n];
    let mut q = VecDeque::new();
    for i in 0..n {
        let o = owner[i];
        if o > 0 && nbrs(i).iter().any(|&j| j != usize::MAX && owner[j] > 0 && owner[j] != o) {
            band[i] = 0;
            q.push_back(i);
        }
    }
    if q.is_empty() {
        return;
    }
    while let Some(i) = q.pop_front() {
        if band[i] as usize >= reach {
            continue;
        }
        for j in nbrs(i) {
            if j != usize::MAX && owner[j] > 0 && band[j] == FAR {
                band[j] = band[i] + 1;
                q.push_back(j);
            }
        }
    }
    // Seeds: owned cells just outside the band, and pinned cells inside it.
    let mut label = vec![0i32; n];
    let mut dist = vec![FAR; n];
    let mut q = VecDeque::new();
    for i in 0..n {
        if band[i] == FAR && owner[i] > 0 && nbrs(i).iter().any(|&j| j != usize::MAX && band[j] != FAR) {
            label[i] = owner[i];
            dist[i] = 0;
            q.push_back(i);
        }
    }
    while let Some(i) = q.pop_front() {
        for j in nbrs(i) {
            if j != usize::MAX && band[j] != FAR && !walls[j] && dist[j] == FAR {
                dist[j] = dist[i] + 1;
                label[j] = label[i];
                q.push_back(j);
            }
        }
    }
    // Wall cells in the band, and cells no flood reached.
    let mut out = owner.to_vec();
    // (Settlement cells are not seeds: a seed would claim a disc around a
    // town. Their protection is the undo below.)
    for i in 0..n {
        if band[i] == FAR {
            continue;
        }
        if dist[i] != FAR {
            out[i] = label[i];
        } else if walls[i] {
            let mut best = (FAR, owner[i]);
            for j in nbrs(i) {
                if j != usize::MAX && dist[j] != FAR && (dist[j] < best.0 || (dist[j] == best.0 && label[j] == owner[i])) {
                    best = (dist[j], label[j]);
                }
            }
            out[i] = best.1;
        }
    }
    // A move may not hand a settlement to another faction: every 4-connected
    // run of changed cells that holds a pinned cell is put back.
    let mut q = VecDeque::new();
    for &p in pins {
        if p < n && out[p] != owner[p] {
            out[p] = owner[p];
            q.push_back(p);
        }
    }
    while let Some(i) = q.pop_front() {
        for j in nbrs(i) {
            if j != usize::MAX && out[j] != owner[j] {
                out[j] = owner[j];
                q.push_back(j);
            }
        }
    }
    owner.copy_from_slice(&out);
}

/// O4: the borders of `owner` as smoothed polylines, in continuous grid
/// coordinates (cell `(x, y)` spans `[x, x+1) x [y, y+1)`, the roads'
/// convention, so the shell draws them with `_point_to_screen`).
///
/// A border edge is the shared side of two 4-adjacent land cells with
/// different owners, at least one owned (so a faction's edge against
/// unclaimed land is drawn, its coast is not). Edges are chained between
/// junctions (corners where other than two edges meet) into runs, and closed
/// rings are traced too; each run becomes its edge midpoints (which turns a
/// 45-degree staircase into a straight diagonal) with its junction ends kept,
/// then two rounds of Chaikin corner cutting. Smoothing moves no point more
/// than half a cell, so a border snapped to a river or crest stays on it.
/// The wrap seam of an x-wrapped world is not an edge.
pub fn border_polylines(owner: &[i32], field: &[f32], sea: f64, gw: usize, gh: usize) -> Vec<Vec<(f32, f32)>> {
    let land = |i: usize| field[i] as f64 >= sea;
    seam_polylines(gw, gh, &|i, j| land(i) && land(j) && owner[i] != owner[j] && (owner[i] > 0 || owner[j] > 0))
}

/// Ruling HR: the seams between provinces of one faction, as
/// [`border_polylines`] draws faction borders (same chaining, same
/// smoothing). Only an edge between two land cells of the same owning faction
/// whose provinces differ: a faction border is [`border_polylines`]' line and
/// is never drawn twice.
pub fn province_polylines(province: &[i32], territory: &[i32], field: &[f32], sea: f64, gw: usize, gh: usize) -> Vec<Vec<(f32, f32)>> {
    let land = |i: usize| field[i] as f64 >= sea;
    seam_polylines(gw, gh, &|i, j| land(i) && land(j) && territory[i] > 0 && territory[i] == territory[j] && province[i] != province[j])
}

/// The shared tracer behind [`border_polylines`] and [`province_polylines`]:
/// every side between 4-adjacent cells `i`, `j` for which `differ(i, j)` holds,
/// chained and smoothed as [`border_polylines`]' doc describes.
fn seam_polylines(gw: usize, gh: usize, differ: &dyn Fn(usize, usize) -> bool) -> Vec<Vec<(f32, f32)>> {
    use std::collections::HashMap;
    // Edges between corner vertices, corner id = vy * (gw + 1) + vx.
    let w1 = gw + 1;
    let mut edges: Vec<(usize, usize)> = Vec::new();
    for y in 0..gh {
        for x in 0..gw {
            let i = y * gw + x;
            if x + 1 < gw && differ(i, i + 1) {
                edges.push((y * w1 + x + 1, (y + 1) * w1 + x + 1));
            }
            if y + 1 < gh && differ(i, i + gw) {
                edges.push(((y + 1) * w1 + x, (y + 1) * w1 + x + 1));
            }
        }
    }
    let mut at: HashMap<usize, Vec<usize>> = HashMap::new();
    for (e, &(a, b)) in edges.iter().enumerate() {
        at.entry(a).or_default().push(e);
        at.entry(b).or_default().push(e);
    }
    let pt = |v: usize| ((v % w1) as f32, (v / w1) as f32);
    let mut used = vec![false; edges.len()];
    let mut runs: Vec<(Vec<usize>, bool)> = Vec::new();
    // Walk from `start` along edge `e` until a junction or the start again.
    let walk = |start: usize, e0: usize, used: &mut Vec<bool>| -> (Vec<usize>, bool) {
        let mut verts = vec![start];
        let (mut v, mut e) = (start, e0);
        loop {
            used[e] = true;
            let (a, b) = edges[e];
            v = if a == v { b } else { a };
            verts.push(v);
            let es = &at[&v];
            if v == start {
                return (verts, true);
            }
            if es.len() != 2 {
                return (verts, false);
            }
            match es.iter().find(|&&f| !used[f]) {
                Some(&f) => e = f,
                None => return (verts, false),
            }
        }
    };
    let mut junctions: Vec<usize> = at.iter().filter(|(_, es)| es.len() != 2).map(|(&v, _)| v).collect();
    junctions.sort_unstable();
    for v in junctions {
        for k in 0..at[&v].len() {
            let e = at[&v][k];
            if !used[e] {
                runs.push(walk(v, e, &mut used));
            }
        }
    }
    for e in 0..edges.len() {
        if !used[e] {
            runs.push(walk(edges[e].0, e, &mut used));
        }
    }
    runs.into_iter()
        .map(|(verts, closed)| {
            let p: Vec<(f32, f32)> = verts.iter().map(|&v| pt(v)).collect();
            let mid = |k: usize| ((p[k].0 + p[k + 1].0) * 0.5, (p[k].1 + p[k + 1].1) * 0.5);
            let mut line: Vec<(f32, f32)> = (0..p.len() - 1).map(mid).collect();
            if closed {
                line.push(line[0]);
            } else {
                line.insert(0, p[0]);
                line.push(p[p.len() - 1]);
            }
            for _ in 0..2 {
                line = chaikin(&line, closed);
            }
            line
        })
        .collect()
}

/// How far (grid cells) a coast vertex must lie from a border vertex to count
/// as running along it. A border seam lies on a cell edge and the shore
/// contour between a land and a water centre, so a border one cell inside a
/// coastal strip is up to 1.5 cells from the shore; 1.25 catches that and
/// stays under the spacing of two parallel runs of different things. Labelled
/// judgement (Ruling HV), tuned on the frames in `docs/evidence/coast-line-2026-11-23/`.
const COAST_BORDER_NEAR: f32 = 1.25;
/// The fewest consecutive coast vertices within [`COAST_BORDER_NEAR`] of a
/// border for the run to be dropped. A border that merely ends at the shore
/// sits near about 6 vertices of the coast (2 * 1.25 cells at a vertex per half
/// cell); 16 is eight cells, so only a border that follows the shore is cut.
/// Labelled judgement (Ruling HV).
const COAST_RUN_MIN: usize = 16;

/// Every this-many vertices of a coast line survive into the three [`Coast::coarse`] levels. A vertex is about half a cell
/// apart, so the strides are chords of 2, 4 and 8 cells, drawn from 1.5, 1.0 and 0.5 screen pixels a cell down (`map_overlay.gd`'s
/// `COAST_*_BELOW_PX`): chords of two to four pixels, whose sag from the contour is under a pixel on a bend three cells wide.
/// Labelled judgement (Ruling HV); the frame-cost bar at fit (2 ms) is what asked for them, `docs/evidence/coast-line-2026-11-23/`.
pub const COAST_STRIDES: [usize; 3] = [4, 8, 16];

/// [`coast_polylines`]' answer: the lines to draw, and the runs left out because
/// a border follows them, each with the bit mask of the `avoid` sets it follows.
#[derive(Default, Debug, PartialEq)]
pub struct Coast {
    pub kept: Vec<Vec<(f32, f32)>>,
    /// `kept` thinned to every [`COAST_STRIDES`]`[k]`th vertex (the last always kept), for `k` = 0, 1, 2: what the shell draws
    /// when a cell is under 1.5, 1.0 and 0.5 screen pixels, where the full line's vertices are sub-pixel apart and only cost
    /// draw time.
    pub coarse: [Vec<Vec<(f32, f32)>>; 3],
    pub hidden: Vec<(u8, Vec<(f32, f32)>)>,
}

/// Ruling HV: the coastline as polylines in continuous grid coordinates (the
/// borders' convention, cell `(x, y)` spanning `[x, x+1)`).
///
/// `shore` is the shore field (`render::shore_field`: positive on water,
/// negative on land, sampled at cell centres). The line is its zero contour
/// under the bilinear interpolation the base map's shader contours
/// (`shore_field.gdshaderinc::shore_value`), so it lies on the water edge the
/// map draws; the deep-zoom tiles draw the same contour (`is_lake_pixel`, and
/// the sea's `ht < sea_level` whose side is its bilinear base's). Each cell's
/// crossing is found on its edges by linear interpolation; a saddle cell is
/// paired by the bilinear value at its centre, which fixes the true topology;
/// and each segment's midpoint is moved onto the bilinear contour (two Newton
/// steps) so the chord does not cut the hyperbola. Lines run to the grid edge
/// and stop there (the shader clamps, it does not wrap).
///
/// `avoid` is the sets of border polylines (bit `k` of a run's mask is set `k`):
/// a run of at least [`COAST_RUN_MIN`] coast vertices within
/// [`COAST_BORDER_NEAR`] of one is taken out of `kept` and returned in
/// [`Coast::hidden`] with the mask of the sets it follows, so a border that
/// follows the shore is the only stroke there while the shell draws the run
/// whenever none of those sets is drawn (a hidden border layer must not leave a
/// hole in the coast). Must never read territory or province cells itself, and
/// never moves the contour: it only sorts runs.
pub fn coast_polylines(shore: &[f32], gw: usize, gh: usize, avoid: &[&[Vec<(f32, f32)>]]) -> Coast {
    use std::collections::HashMap;
    if gw < 2 || gh < 2 || shore.len() != gw * gh {
        return Coast::default();
    }
    // Edge id: horizontal edge (i,j)-(i+1,j) is 2*(j*gw+i), vertical (i,j)-(i,j+1) is 2*(j*gw+i)+1.
    let at = |i: usize, j: usize| shore[j * gw + i] as f64;
    let point = |e: usize| -> (f32, f32) {
        let (c, vert) = (e / 2, e % 2 == 1);
        let (i, j) = (c % gw, c / gw);
        let (v0, v1) = if vert { (at(i, j), at(i, j + 1)) } else { (at(i, j), at(i + 1, j)) };
        let t = (v0 / (v0 - v1)) as f32;
        if vert { (i as f32 + 0.5, j as f32 + t + 0.5) } else { (i as f32 + t + 0.5, j as f32 + 0.5) }
    };
    // (edge a, edge b, midpoint on the bilinear contour)
    let mut segs: Vec<(usize, usize, (f32, f32))> = Vec::new();
    for j in 0..gh - 1 {
        for i in 0..gw - 1 {
            let (a, b, c, d) = (at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1));
            let (top, right, bottom, left) = ((a > 0.0) != (b > 0.0), (b > 0.0) != (c > 0.0), (d > 0.0) != (c > 0.0), (a > 0.0) != (d > 0.0));
            let (et, er, eb, el) = (2 * (j * gw + i), 2 * (j * gw + i + 1) + 1, 2 * ((j + 1) * gw + i), 2 * (j * gw + i) + 1);
            let pairs: Vec<(usize, usize)> = match (top, right, bottom, left) {
                (false, false, false, false) => continue,
                (true, true, true, true) => {
                    // Saddle: the bilinear value at the centre is the mean of the corners.
                    if (a + b + c + d > 0.0) == (a > 0.0) { vec![(et, er), (el, eb)] } else { vec![(et, el), (er, eb)] }
                }
                _ => {
                    let e: Vec<usize> = [(top, et), (right, er), (bottom, eb), (left, el)].iter().filter(|p| p.0).map(|p| p.1).collect();
                    vec![(e[0], e[1])]
                }
            };
            for (ea, eb2) in pairs {
                let (pa, pb) = (point(ea), point(eb2));
                // Newton on s(u, v) from the chord midpoint, in the cell's local coordinates.
                let (mut u, mut v) = (((pa.0 + pb.0) * 0.5 - i as f32 - 0.5) as f64, ((pa.1 + pb.1) * 0.5 - j as f32 - 0.5) as f64);
                for _ in 0..2 {
                    let s = (1.0 - u) * (1.0 - v) * a + u * (1.0 - v) * b + u * v * c + (1.0 - u) * v * d;
                    let gx = (1.0 - v) * (b - a) + v * (c - d);
                    let gy = (1.0 - u) * (d - a) + u * (c - b);
                    let g2 = gx * gx + gy * gy;
                    if g2 > 1e-24 {
                        u = (u - s * gx / g2).clamp(0.0, 1.0);
                        v = (v - s * gy / g2).clamp(0.0, 1.0);
                    }
                }
                segs.push((ea, eb2, (i as f32 + u as f32 + 0.5, j as f32 + v as f32 + 0.5)));
            }
        }
    }
    // Chain segments through shared edges. An edge belongs to at most two segments.
    let mut by_edge: HashMap<usize, Vec<usize>> = HashMap::new();
    for (k, &(ea, eb, _)) in segs.iter().enumerate() {
        by_edge.entry(ea).or_default().push(k);
        by_edge.entry(eb).or_default().push(k);
    }
    let mut used = vec![false; segs.len()];
    let mut lines: Vec<(Vec<(f32, f32)>, bool)> = Vec::new();
    let walk = |start_seg: usize, start_edge: usize, used: &mut Vec<bool>| -> (Vec<(f32, f32)>, bool) {
        let mut out = vec![point(start_edge)];
        let (mut k, mut from) = (start_seg, start_edge);
        loop {
            used[k] = true;
            let (ea, eb, mid) = segs[k];
            let to = if ea == from { eb } else { ea };
            out.push(mid);
            out.push(point(to));
            match by_edge[&to].iter().find(|&&n| !used[n]) {
                Some(&n) => {
                    k = n;
                    from = to;
                }
                None => return (out, to == start_edge),
            }
        }
    };
    // Open lines first (they begin at an edge with one segment: the grid's edge), then closed rings.
    let mut ends: Vec<usize> = by_edge.iter().filter(|(_, v)| v.len() == 1).map(|(&e, _)| e).collect();
    ends.sort_unstable();
    for e in ends {
        let k = by_edge[&e][0];
        if !used[k] {
            lines.push(walk(k, e, &mut used));
        }
    }
    for k in 0..segs.len() {
        if !used[k] {
            lines.push(walk(k, segs[k].0, &mut used));
        }
    }
    // No-doubling: bucket the avoided vertices (with their set's bit), flag the coast vertices near one, take long runs out.
    let mut buckets: HashMap<(i32, i32), Vec<(f32, f32, u8)>> = HashMap::new();
    for (k, set) in avoid.iter().enumerate() {
        for line in set.iter() {
            for &(x, y) in line {
                buckets.entry(((x / COAST_BORDER_NEAR).floor() as i32, (y / COAST_BORDER_NEAR).floor() as i32)).or_default().push((x, y, 1u8 << k));
            }
        }
    }
    // The mask of the sets with a vertex within COAST_BORDER_NEAR of `p`; 0 when none.
    let near = |p: (f32, f32)| -> u8 {
        if buckets.is_empty() {
            return 0;
        }
        let (bx, by) = ((p.0 / COAST_BORDER_NEAR).floor() as i32, (p.1 / COAST_BORDER_NEAR).floor() as i32);
        let mut m = 0u8;
        for dy in -1..=1 {
            for dx in -1..=1 {
                if let Some(v) = buckets.get(&(bx + dx, by + dy)) {
                    for q in v {
                        if (q.0 - p.0).powi(2) + (q.1 - p.1).powi(2) <= COAST_BORDER_NEAR * COAST_BORDER_NEAR {
                            m |= q.2;
                        }
                    }
                }
            }
        }
        m
    };
    let mut out = Coast::default();
    for (line, closed) in lines {
        let flags: Vec<u8> = line.iter().map(|&p| near(p)).collect();
        // `cut[k]`: vertex k lies in a near run of at least COAST_RUN_MIN.
        let mut cut = vec![false; line.len()];
        let mut k = 0;
        while k < flags.len() {
            if flags[k] != 0 {
                let s = k;
                while k < flags.len() && flags[k] != 0 {
                    k += 1;
                }
                if k - s >= COAST_RUN_MIN {
                    cut[s..k].iter_mut().for_each(|c| *c = true);
                }
            } else {
                k += 1;
            }
        }
        if !cut.iter().any(|&c| c) {
            out.kept.push(line);
            continue;
        }
        // Split into kept stretches and hidden runs (a hidden run carries the OR of its vertices' masks, and one vertex of overlap each side so
        // the pieces meet).
        let mut pieces: Vec<Vec<(f32, f32)>> = Vec::new();
        let mut cur: Vec<(f32, f32)> = Vec::new();
        let mut hid: Vec<(u8, Vec<(f32, f32)>)> = Vec::new();
        let mut run: Option<(u8, Vec<(f32, f32)>)> = None;
        for (i, p) in line.iter().enumerate() {
            if cut[i] {
                if cur.len() >= 2 {
                    pieces.push(std::mem::take(&mut cur));
                }
                cur.clear();
                let r = run.get_or_insert_with(|| (0, if i > 0 { vec![line[i - 1]] } else { Vec::new() }));
                r.0 |= flags[i];
                r.1.push(*p);
            } else {
                if let Some(mut r) = run.take() {
                    r.1.push(*p);
                    hid.push(r);
                }
                cur.push(*p);
            }
        }
        if let Some(r) = run.take() {
            hid.push(r);
        }
        if cur.len() >= 2 {
            pieces.push(cur);
        }
        // A ring cut in the middle of a kept stretch has that stretch split at its seam: rejoin it.
        if closed && !cut[0] && !cut[line.len() - 1] && pieces.len() >= 2 {
            let last = pieces.pop().unwrap();
            pieces[0].splice(0..0, last);
        }
        out.kept.extend(pieces);
        out.hidden.extend(hid);
    }
    for (k, stride) in COAST_STRIDES.iter().enumerate() {
        out.coarse[k] = out
            .kept
            .iter()
            .map(|l| {
                let mut c: Vec<(f32, f32)> = l.iter().copied().step_by(*stride).collect();
                if l.len() > 1 && c.last() != l.last() {
                    c.push(*l.last().unwrap());
                }
                c
            })
            .collect();
    }
    out
}

/// One round of Chaikin corner cutting (each segment replaced by its points at
/// 1/4 and 3/4). An open line keeps its two ends; a closed one (first point ==
/// last) stays closed.
fn chaikin(p: &[(f32, f32)], closed: bool) -> Vec<(f32, f32)> {
    if p.len() < 3 {
        return p.to_vec();
    }
    let lerp = |a: (f32, f32), b: (f32, f32), t: f32| (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
    let mut out = Vec::with_capacity(p.len() * 2);
    if !closed {
        out.push(p[0]);
    }
    for k in 0..p.len() - 1 {
        out.push(lerp(p[k], p[k + 1], 0.25));
        out.push(lerp(p[k], p[k + 1], 0.75));
    }
    if closed {
        out.push(out[0]);
    } else {
        out.push(p[p.len() - 1]);
    }
    out
}

/// Tests of the border terrain cost over small flat worlds. Test code only.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{NamedSettlement, SettlementKind, SettlementPlacement};

    /// Test helper: a capital of `faction` at `(x, y)` with `pop` people.
    fn capital(x: usize, y: usize, faction: i32, pop: u32) -> NamedSettlement {
        NamedSettlement {
            tid: 0,
            placement: SettlementPlacement { x, y, suit: 0.5, faction, capital: true, kind: SettlementKind::Capital, coastal: false },
            name: "Test".to_string(),
            pop,
        }
    }

    /// A flat `gw x gh` land world: height 0.5 over sea 0.3, no river, no
    /// corridor, grassland, no flow.
    struct Flat {
        field: Vec<f32>,
        order: Vec<i16>,
        biome: Vec<u8>,
        corr: Vec<f32>,
        flow: Vec<f32>,
        gw: usize,
        gh: usize,
    }
    impl Flat {
        /// The flat world of the struct's doc, `gw` by `gh`.
        fn new(gw: usize, gh: usize) -> Self {
            let n = gw * gh;
            Flat {
                field: vec![0.5; n],
                order: vec![0; n],
                biome: vec![crate::BIOME_GRASS; n],
                corr: vec![0.0; n],
                flow: vec![0.0; n],
                gw,
                gh,
            }
        }
        /// The borrowed terrain view over this flat world, at sea level 0.3 and a flow threshold of 1.
        fn t(&self) -> BorderTerrain<'_> {
            BorderTerrain {
                field: &self.field,
                river_order: &self.order,
                biome: &self.biome,
                corridors: &self.corr,
                flow: &self.flow,
                flow_thresh: 1.0,
                gw: self.gw,
                gh: self.gh,
                sea: 0.3,
                world: false,
            }
        }
    }

    /// Protects: strength 0 is today's territory exactly (the §7p off state),
    /// on a world where the friction at strength 1 would move the border.
    #[test]
    fn strength_zero_is_assign_territory() {
        let w = river_world(510);
        let t = w.t();
        let cost = crate::build_travel_cost(&w.field, 1024, RH, 0.3, false);
        let s = [capital(100, 20, 1, 15000), capital(900, 20, 2, 15000)];
        let base = crate::assign_territory(&s, &cost, 1024, RH, false);
        assert_eq!(assign_territory_terrain(&s, &cost, &t, 0.0), base);
        assert_ne!(assign_territory_terrain(&s, &cost, &t, 1.0), base, "the fixture must reach the friction");
    }

    /// Protects: a river is dear to cross. Two equal capitals, a north-south
    /// river four cells east of their midpoint: with the friction the west
    /// capital's reach stops at the river, so the seam moves onto it.
    #[test]
    fn a_river_holds_the_border() {
        let w = river_world(510);
        let t = w.t();
        let cost = crate::build_travel_cost(&w.field, 1024, RH, 0.3, false);
        let s = [capital(100, 20, 1, 15000), capital(900, 20, 2, 15000)];
        let base = crate::assign_territory(&s, &cost, 1024, RH, false);
        let got = assign_territory_terrain(&s, &cost, &t, 1.0);
        // Before: the seam at the midpoint (x 499/500). After: on the river.
        let row = 20 * 1024;
        assert_eq!(base[row + 505], 2);
        assert_eq!(got[row + 505], 1, "west keeps its bank up to the river");
        assert_eq!(got[row + 515], 2, "east keeps the far bank");
        assert_eq!(got[row + 100], 1);
        assert_eq!(got[row + 900], 2);
    }

    /// Rows of [`river_world`]: more than twice the snapping reach at 1024
    /// wide (16), so its river survives `feature_walls`' fragment filter.
    const RH: usize = 40;

    /// A flat 1024 x 40 world with a north-south major river at column `x`.
    fn river_world(x: usize) -> Flat {
        let mut w = Flat::new(1024, RH);
        for y in 0..RH {
            w.order[y * 1024 + x] = 4;
        }
        w
    }

    /// Protects: the edge cost's three river branches, each against the
    /// literal it must produce on a flat cost-1 grid at strength 1.
    #[test]
    fn river_edge_costs_both_signs() {
        let mut w = Flat::new(1024, 3);
        w.order[1024 + 10] = 4;
        w.order[1024 + 11] = 4;
        // Diagonal pair for the slip test: (20,0) and (21,1) on the river.
        w.order[20] = 4;
        w.order[1024 + 21] = 4;
        let t = w.t();
        let cost = vec![1.0f32; 1024 * 3];
        let f = territory_friction(&cost, &t, 1.0);
        let i = |x: usize, y: usize| y * 1024 + x;
        assert_eq!(f.edge(i(10, 1), i(11, 1), 1, 0), 0.7, "along: 1 - RIVER_ALONG");
        assert_eq!(f.edge(i(9, 1), i(10, 1), 1, 0), 1.0 + 15.0, "a bank: half of a 30-cell crossing");
        assert_eq!(f.edge(i(3, 1), i(4, 1), 1, 0), 1.0, "dry ground untouched");
        // (21,0) -> (20,1): corners (20,0) and (21,1) are both river.
        let d = f.edge(i(21, 0), i(20, 1), -1, 1);
        assert!((d - (std::f64::consts::SQRT_2 + 30.0)).abs() < 1e-12, "diagonal slip pays a crossing, got {d}");
    }

    /// Protects: the relief, pass and biome terms against literals. A one-cell
    /// bump 0.25 above a flat 16 x 16 field sits 0.24 above its 5 x 5 window
    /// mean (radius 2, the floor at this width), far over `TPI_REF`, so it
    /// saturates; a second bump on a full corridor keeps a fifth of its
    /// relief; a forest cell pays the router's 1.6.
    #[test]
    fn node_friction_terms() {
        let mut w = Flat::new(16, 16);
        let bump = 4 * 16 + 4;
        let pass = 10 * 16 + 10;
        w.field[bump] = 0.75;
        w.field[pass] = 0.75;
        w.corr[pass] = 1.0;
        let forest = 12 * 16 + 3;
        w.biome[forest] = crate::BIOME_BOREAL;
        let t = w.t();
        let cost = vec![1.0f32; 256];
        let f = territory_friction(&cost, &t, 1.0);
        assert_eq!(f.node[bump], 13.0, "a ridge cell costs 1 + RELIEF_K");
        assert!((f.node[pass] - (1.0 + 12.0 * 0.2)).abs() < 1e-5, "a pass keeps 1 - PASS_K of it");
        assert_eq!(f.node[forest], 1.6);
        assert_eq!(f.node[bump + 1], 1.0, "below its window mean: no relief cost (valleys are not walls)");
        let half = territory_friction(&cost, &t, 0.5);
        assert_eq!(half.node[bump], 7.0);
        assert!(f.node.iter().zip(&cost).all(|(a, b)| a >= b), "friction never cheapens land");
    }

    /// Protects: `feature_walls` keeps a river longer than twice the reach
    /// (6 at 200 wide) and drops a shorter fragment.
    #[test]
    fn short_wall_fragments_are_dropped() {
        let mut w = Flat::new(200, 40);
        for y in 0..40 {
            w.order[y * 200 + 50] = 4;
        }
        for y in 0..3 {
            w.order[y * 200 + 150] = 4;
        }
        let walls = feature_walls(&w.t());
        assert!((0..40).all(|y| walls[y * 200 + 50]), "a long river is a wall");
        assert!((0..3).all(|y| !walls[y * 200 + 150]), "a 3-cell fragment is not");
        assert_eq!(walls.iter().filter(|&&b| b).count(), 40, "and nothing else is");
    }

    /// Protects: snapping moves a seam onto a wall inside the band, leaves a
    /// wall-free seam where it was, keeps pinned cells, and never claims an
    /// unowned cell.
    #[test]
    fn snap_moves_a_seam_onto_a_wall() {
        let (gw, gh) = (30, 5);
        let mut owner = vec![0i32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                owner[y * gw + x] = if x < 15 { 1 } else { 2 };
            }
        }
        owner[29] = 0; // one unowned cell
        let unchanged = {
            let mut o = owner.clone();
            snap_seams(&mut o, &vec![false; gw * gh], &[], gw, gh, 6);
            o
        };
        assert_eq!(unchanged, owner, "no wall: the seam stays");
        let mut walls = vec![false; gw * gh];
        for y in 0..gh {
            walls[y * gw + 11] = true;
        }
        let mut o = owner.clone();
        snap_seams(&mut o, &walls, &[], gw, gh, 6);
        assert_eq!(o[12], 2, "the strip between wall and seam goes east");
        assert_eq!(o[4 * gw + 14], 2);
        assert_eq!(o[10], 1, "west of the wall stays west");
        assert_eq!(o[11], 1, "the wall goes to its nearer flood");
        assert_eq!(o[29], 0, "unowned stays unowned");
        // A settlement in the strip: the move that would hand it over is undone.
        let pin = 2 * gw + 13;
        let mut o = owner.clone();
        snap_seams(&mut o, &walls, &[pin], gw, gh, 6);
        assert_eq!(o[pin], 1, "a settlement keeps its owner");
        assert_eq!(o[12], 1, "and so does the strip joined to it");
        // A wall beyond the reach does nothing.
        let mut far = vec![false; gw * gh];
        for y in 0..gh {
            far[y * gw + 5] = true;
        }
        let mut o = owner.clone();
        snap_seams(&mut o, &far, &[], gw, gh, 6);
        assert_eq!(o, owner);
    }

    /// Protects: the border line is drawn where owners differ on land, not on
    /// a coast, and its smoothing keeps it within half a cell of the seam.
    #[test]
    fn border_polylines_trace_seams_only() {
        let (gw, gh) = (10, 6);
        let mut field = vec![0.5f32; gw * gh];
        let mut owner = vec![0i32; gw * gh];
        for y in 0..gh {
            for x in 0..gw {
                owner[y * gw + x] = if x < 5 { 1 } else { 2 };
            }
            field[y * gw + 9] = 0.1; // sea column: never a border
            owner[y * gw + 9] = 0;
        }
        let lines = border_polylines(&owner, &field, 0.3, gw, gh);
        assert_eq!(lines.len(), 1, "one seam");
        let l = &lines[0];
        assert!(l.len() > 2);
        assert!(l.iter().all(|&(x, _)| (x - 5.0).abs() < 1e-6), "a straight seam stays on x = 5");
        assert_eq!(l.first().unwrap().1.min(l.last().unwrap().1), 0.0);
        assert_eq!(l.first().unwrap().1.max(l.last().unwrap().1), 6.0);
        // Staircase: smoothed points stay within half a cell of the edge set.
        for y in 0..gh {
            for x in 0..gw {
                owner[y * gw + x] = if x < 2 + y { 1 } else { 2 };
            }
        }
        let lines = border_polylines(&owner, &field, 0.3, gw, gh);
        for l in &lines {
            for &(x, y) in l {
                let d = (x - (2.0 + y)).abs();
                assert!(d <= 1.0, "point ({x},{y}) strays {d} from the stair");
            }
        }
    }

    /// A city-tier settlement (a province seat, not a capital).
    fn city(x: usize, y: usize, faction: i32, pop: u32) -> NamedSettlement {
        let mut s = capital(x, y, faction, pop);
        s.placement.capital = false;
        s.placement.kind = SettlementKind::City;
        s
    }

    /// The province id at cell `(x, 20)` of a [`RH`]-row, 1024-wide grid.
    fn at(p: &[i32], x: usize) -> i32 {
        p[20 * 1024 + x]
    }

    /// Protects: Ruling HR's growth and snap, and its strength-0 off state.
    /// One faction owns a flat 1024 x 40 world; seats at x 100 and 900 split
    /// it at x 500 by nearest seat. A major river at x 530: at strength 1 the
    /// crossing (30 cells) moves the grown seam to about x 515, inside the
    /// snapping reach (16) of the river, and the snap puts it on the river,
    /// so x 525 is the west province's. Plain cost would leave the seam at
    /// 500 (out of reach: x 525 east); growth without the snap leaves it at
    /// about 515 (x 525 east). Strength 0 is the Voronoi path, ids and all.
    #[test]
    fn province_seam_grows_and_snaps_to_a_river() {
        let w = river_world(530);
        let t = w.t();
        let cost = crate::build_travel_cost(&w.field, 1024, RH, 0.3, false);
        let s = [capital(100, 20, 1, 15000), city(900, 20, 1, 15000)];
        let territory = vec![1i32; 1024 * RH];
        let (vor, vlist) = crate::civ_generate_provinces(&s, &territory, 1024, RH);
        let (p0, l0) = provinces_terrain(&s, &territory, &cost, &t, 0.0);
        assert_eq!(p0, vor, "strength 0 is the Voronoi raster");
        assert_eq!(format!("{l0:?}"), format!("{vlist:?}"));
        assert_eq!((at(&vor, 499), at(&vor, 501), at(&vor, 525)), (1, 2, 2), "the fixture's Voronoi seam is at x 500");
        let (p1, l1) = provinces_terrain(&s, &territory, &cost, &t, 1.0);
        assert_eq!(format!("{l1:?}"), format!("{vlist:?}"), "ids, names and seats as the Voronoi path gives them");
        assert_eq!(at(&p1, 525), 1, "the seam came to rest on the river");
        assert_eq!(at(&p1, 535), 2, "the far bank stays east");
        assert_eq!((at(&p1, 100), at(&p1, 900)), (1, 2), "each seat holds its own id");
        assert!(p1.iter().all(|&p| p == 1 || p == 2), "no gap");
        // Strength 0 never reaches the growth or the snap, on a world where
        // both would move the seam: a river inside the reach of it, and
        // unequal seats (the growth weights them by population).
        let w2 = river_world(510);
        let s2 = [capital(100, 20, 1, 60000), city(900, 20, 1, 1000)];
        let (vor2, _) = crate::civ_generate_provinces(&s2, &territory, 1024, RH);
        let (q0, _) = provinces_terrain(&s2, &territory, &cost, &w2.t(), 0.0);
        assert_eq!(q0, vor2, "strength 0 is the Voronoi raster here too");
        let (q1, _) = provinces_terrain(&s2, &territory, &cost, &w2.t(), 1.0);
        assert_ne!(q1, vor2, "the fixture must reach the growth");
    }

    /// Protects: a seat never changes province in the snap (seats are pins).
    /// Seats at x 490 and 512 meet near x 501; a river at x 517 is inside the
    /// reach east of the eastern seat, so the snap alone would hand the cells
    /// up to the river, the eastern seat's own among them, to the west. The
    /// pin puts that whole run back.
    #[test]
    fn province_snap_never_moves_a_seat() {
        let w = river_world(517);
        let t = w.t();
        let cost = crate::build_travel_cost(&w.field, 1024, RH, 0.3, false);
        let s = [capital(490, 20, 1, 15000), city(512, 20, 1, 15000)];
        let territory = vec![1i32; 1024 * RH];
        let (p, _) = provinces_terrain(&s, &territory, &cost, &t, 1.0);
        assert_eq!(at(&p, 512), 2, "the eastern seat keeps its own province");
        assert_eq!(at(&p, 490), 1);
    }

    /// Protects: a province never crosses a faction border and provinces
    /// still partition every seeded faction. Faction 1 owns x < 300 plus
    /// nothing else; faction 2 owns x 300..960 and an exclave at x 100..120;
    /// faction 3 owns x >= 960 and has no settlement. Faction 1 also has a
    /// city standing on faction 2's land (x 700), which must seed nothing
    /// there.
    #[test]
    fn provinces_stay_inside_their_faction_with_no_gaps() {
        let w = Flat::new(1024, RH);
        let t = w.t();
        let cost = crate::build_travel_cost(&w.field, 1024, RH, 0.3, false);
        let mut territory = vec![0i32; 1024 * RH];
        for (i, o) in territory.iter_mut().enumerate() {
            let x = i % 1024;
            *o = if (100..120).contains(&x) { 2 } else if x < 300 { 1 } else if x < 960 { 2 } else { 3 };
        }
        let s = [
            capital(50, 20, 1, 15000),
            city(250, 20, 1, 15000),
            capital(500, 20, 2, 15000),
            city(800, 20, 2, 15000),
            city(700, 20, 1, 15000),
        ];
        let (p, list) = provinces_terrain(&s, &territory, &cost, &t, 1.0);
        let crossing = (0..p.len()).filter(|&i| p[i] > 0 && list[p[i] as usize - 1].faction != territory[i]).count();
        assert_eq!(crossing, 0, "cells in another faction's province");
        let gaps = (0..p.len()).filter(|&i| (territory[i] == 1 || territory[i] == 2) && p[i] == 0).count();
        assert_eq!(gaps, 0, "owned cells without a province");
        assert!((0..p.len()).filter(|&i| territory[i] == 3).all(|i| p[i] == 0), "a faction with no settlement has no province");
        for q in &list {
            let c = &s[q.capital_settlement_index].placement;
            if territory[c.y * 1024 + c.x] == q.faction {
                assert_eq!(p[c.y * 1024 + c.x], q.id, "seat {} holds its own id", q.name);
            }
        }
    }

    /// Protects: `carry_provinces`: an unchanged grid keeps the grown raster
    /// cell for cell; cells painted to another faction take that faction's
    /// province; ids are the Voronoi path's; an old province two seats now
    /// claim is re-cut. A mutant that re-cuts by seat (ignores `old`) loses
    /// the snapped seam at x 525.
    #[test]
    fn carry_keeps_the_grown_shape_over_an_edit() {
        let w = river_world(530);
        let t = w.t();
        let cost = crate::build_travel_cost(&w.field, 1024, RH, 0.3, false);
        let mut s = vec![capital(100, 20, 1, 15000), city(900, 20, 1, 15000), capital(1000, 20, 2, 15000)];
        let mut territory = vec![1i32; 1024 * RH];
        for (i, o) in territory.iter_mut().enumerate() {
            if i % 1024 >= 980 {
                *o = 2;
            }
        }
        let (grown, list) = provinces_terrain(&s, &territory, &cost, &t, 1.0);
        let (same, l2) = carry_provinces(&grown, &s, &territory, 1024, RH);
        assert_eq!(same, grown);
        assert_eq!(format!("{l2:?}"), format!("{list:?}"));
        // Paint x 940..980 to faction 2, and put a town before the seats so
        // every settlement index shifts (the carry must not read indices).
        for (i, o) in territory.iter_mut().enumerate() {
            if (940..980).contains(&(i % 1024)) {
                *o = 2;
            }
        }
        s.insert(0, NamedSettlement { pop: 10, ..city(10, 0, 1, 10) });
        s[0].placement.kind = SettlementKind::Hamlet;
        let (p, l3) = carry_provinces(&grown, &s, &territory, 1024, RH);
        let east = l3.iter().find(|q| q.faction == 2).unwrap().id;
        assert_eq!(at(&p, 950), east, "painted cells take the new owner's province");
        let west = l3.iter().find(|q| s[q.capital_settlement_index].placement.x == 100).unwrap().id;
        assert_eq!(at(&p, 525), west, "the snapped seam survives the edit");
        // A new seat inside an old province: that old id now names two seats,
        // so its cells are re-cut by nearest seat and the new seat holds its own.
        s.push(city(300, 20, 1, 15000));
        let (p, l4) = carry_provinces(&grown, &s, &territory, 1024, RH);
        let new = l4.iter().find(|q| q.capital_settlement_index == s.len() - 1).unwrap().id;
        assert_eq!(at(&p, 300), new, "the new seat holds its own cell");
    }

    /// Protects: `carry_provinces` on a grid nobody edited when a seat stands
    /// on another faction's land: the carry is the identity. Faction 1's seats
    /// at x 100 and 900 meet on the river at x 525 (the grown seam; Voronoi
    /// would put it at 500); faction 2 owns x >= 980 and also has a city at
    /// x 300, inside faction 1's western province. Before the territory check
    /// that stray seat claimed the western province too, the province was
    /// dropped as claimed twice, and its cells were re-cut by nearest seat, so
    /// x 501..525 went east (Ruling IH's seed-483920 world: 206 cells).
    /// MUTATION: dropping `territory[..] == p.faction` from the claim fails
    /// `moved == 0`.
    #[test]
    fn carry_ignores_a_seat_on_another_factions_land() {
        let w = river_world(530);
        let t = w.t();
        let cost = crate::build_travel_cost(&w.field, 1024, RH, 0.3, false);
        let territory: Vec<i32> = (0..1024 * RH).map(|i| if i % 1024 >= 980 { 2 } else { 1 }).collect();
        let s = [capital(100, 20, 1, 15000), city(900, 20, 1, 15000), capital(1000, 20, 2, 15000), city(300, 20, 2, 15000)];
        let (grown, list) = provinces_terrain(&s, &territory, &cost, &t, 1.0);
        let stray = list.iter().find(|q| s[q.capital_settlement_index].placement.x == 300).expect("premise: the stray city is a seat");
        assert_eq!(stray.faction, 2, "premise: the stray seat is faction 2's");
        let west = list.iter().find(|q| s[q.capital_settlement_index].placement.x == 100).unwrap().id;
        assert_eq!((at(&grown, 300), at(&grown, 525)), (west, west), "premise: the stray seat stands in the western province, grown to the river");
        let (same, _) = carry_provinces(&grown, &s, &territory, 1024, RH);
        let moved = (0..same.len()).filter(|&i| same[i] != grown[i]).count();
        assert_eq!(moved, 0, "an unchanged grid keeps the grown provinces");
    }

    /// Protects: `province_polylines`: only seams between provinces of one
    /// faction, never a faction border. Faction 1 (x < 5) holds provinces 1
    /// and 2 split at y 3; faction 2 (x >= 5) is province 3.
    #[test]
    fn province_lines_trace_inner_seams_only() {
        let (gw, gh) = (10, 6);
        let field = vec![0.5f32; gw * gh];
        let territory: Vec<i32> = (0..gw * gh).map(|i| if i % gw < 5 { 1 } else { 2 }).collect();
        let province: Vec<i32> = (0..gw * gh).map(|i| if i % gw >= 5 { 3 } else if i / gw < 3 { 1 } else { 2 }).collect();
        let lines = province_polylines(&province, &territory, &field, 0.3, gw, gh);
        assert_eq!(lines.len(), 1, "one inner seam");
        assert!(lines[0].iter().all(|&(x, y)| (y - 3.0).abs() < 1e-6 && x <= 5.0), "on y = 3, west of the faction border: {:?}", lines[0]);
    }

    // ---- Ruling HV: coast_polylines ----

    /// Bilinear value of `f` at index coordinates `(u, v)` (cell centres at integers): the shader's `shore_value`.
    fn bilin(f: &[f32], gw: usize, u: f64, v: f64) -> f64 {
        let (x0, y0) = (u.floor() as usize, v.floor() as usize);
        let (tx, ty) = (u - x0 as f64, v - y0 as f64);
        let g = |x: usize, y: usize| f[y * gw + x] as f64;
        (1.0 - tx) * (1.0 - ty) * g(x0, y0) + tx * (1.0 - ty) * g(x0 + 1, y0) + (1.0 - tx) * ty * g(x0, y0 + 1) + tx * ty * g(x0 + 1, y0 + 1)
    }

    /// A disc of water (positive) of radius `r` cells centred at index `(cx, cy)`, value = `r` minus distance.
    fn disc(gw: usize, gh: usize, cx: f64, cy: f64, r: f64) -> Vec<f32> {
        (0..gw * gh).map(|i| (r - (((i % gw) as f64 - cx).powi(2) + ((i / gw) as f64 - cy).powi(2)).sqrt()) as f32).collect()
    }

    /// Protects: the trace's placement: every vertex of a closed ring around a water disc lies on the bilinear zero
    /// contour (its value within 1e-3 of zero, against a gradient of 1 per cell), the ring closes, and there is
    /// exactly one. Midpoint vertices count, so a skipped Newton step (a chord across the hyperbola) fails it.
    #[test]
    fn coast_ring_lies_on_the_bilinear_contour() {
        let (gw, gh) = (40, 40);
        let f = disc(gw, gh, 19.3, 20.2, 9.7);
        let lines = coast_polylines(&f, gw, gh, &[]).kept;
        assert_eq!(lines.len(), 1, "one ring");
        let l = &lines[0];
        assert!(l.len() > 100 && l[0] == l[l.len() - 1], "closed, dense: {}", l.len());
        let worst = l.iter().map(|&(x, y)| bilin(&f, gw, x as f64 - 0.5, y as f64 - 0.5).abs()).fold(0.0, f64::max);
        assert!(worst < 1e-3, "worst |s| on the line {worst}");
        // The coarse levels: a fourth, an eighth and a sixteenth of the vertices (plus the last), the same ends, every one a
        // vertex of the full line.
        let coarse = coast_polylines(&f, gw, gh, &[]).coarse;
        for (k, stride) in [4usize, 8, 16].into_iter().enumerate() {
            let c = &coarse[k];
            assert_eq!(c.len(), 1);
            assert_eq!((c[0][0], *c[0].last().unwrap()), (l[0], *l.last().unwrap()), "stride {stride}");
            assert_eq!(c[0].len(), (l.len() - 1) / stride + 1 + usize::from((l.len() - 1) % stride != 0), "stride {stride}");
            assert!(c[0].iter().all(|p| l.contains(p)));
        }
    }

    /// Protects: the saddle rule: a 2x2 checkerboard (water on one diagonal) with a wet centre joins the water
    /// (one S-less line through the middle region), a dry centre keeps the two wet corners apart. The centre's sign
    /// is the mean of the corners, so the two cases differ only by the corner magnitudes.
    #[test]
    fn coast_saddle_follows_the_centre_sign() {
        // tl, br wet. Wet-heavy: the centre is wet, the two dry corners are cut off: two lines.
        let wet = [3.0f32, -1.0, -1.0, 3.0];
        let dry = [1.0f32, -3.0, -3.0, 1.0];
        let a = coast_polylines(&wet, 2, 2, &[]).kept;
        let b = coast_polylines(&dry, 2, 2, &[]).kept;
        assert_eq!((a.len(), b.len()), (2, 2));
        // Wet centre: each line hugs a dry corner (tr at (1.5, 0.5), bl at (0.5, 1.5)); dry centre: a wet corner (tl, br).
        let near = |l: &Vec<(f32, f32)>, p: (f32, f32)| l.iter().all(|q| (q.0 - p.0).hypot(q.1 - p.1) < 0.9);
        assert!(a.iter().any(|l| near(l, (1.5, 0.5))) && a.iter().any(|l| near(l, (0.5, 1.5))), "wet centre: {a:?}");
        assert!(b.iter().any(|l| near(l, (0.5, 0.5))) && b.iter().any(|l| near(l, (1.5, 1.5))), "dry centre: {b:?}");
    }

    /// Protects: the no-doubling rule from both sides: a border running along a straight shore removes the coast
    /// along it (and only there), while a border that merely ends at the shore leaves the coast whole.
    #[test]
    fn coast_drops_only_runs_that_follow_a_border() {
        // Water above row 20 (y < 20.5), land below: a straight shore at y = 20.5 over 60 columns.
        let (gw, gh) = (60, 40);
        let f: Vec<f32> = (0..gw * gh).map(|i| 20.0 - (i / gw) as f32).collect();
        let whole = coast_polylines(&f, gw, gh, &[]).kept;
        assert_eq!(whole.len(), 1);
        let whole_n = whole[0].len();
        // A border parallel to the shore, one cell inland, over columns 10..40.
        let parallel: Vec<Vec<(f32, f32)>> = vec![(0..=120).map(|k| (10.0 + k as f32 * 0.25, 21.5)).collect()];
        let c = coast_polylines(&f, gw, gh, &[&parallel]);
        let kept: usize = c.kept.iter().map(|l| l.len()).sum();
        assert!(kept < whole_n - 40, "the parallel stretch is gone: {kept} of {whole_n}");
        assert!(c.kept.iter().all(|l| l.iter().all(|&(x, _)| !(14.0..36.0).contains(&x))), "nothing kept in the middle of the run");
        assert!(c.kept.iter().flatten().any(|&(x, _)| x < 8.0) && c.kept.iter().flatten().any(|&(x, _)| x > 42.0), "both ends kept");
        // The cut run is returned, tagged with the set it follows, and a hidden border layer needs it: kept + hidden is the whole coast.
        assert_eq!(c.hidden.len(), 1);
        assert_eq!(c.hidden[0].0, 1, "mask of set 0");
        assert!(c.hidden[0].1.iter().any(|&(x, _)| (20.0..30.0).contains(&x)));
        // The same border as the SECOND set tags bit 1.
        let none: Vec<Vec<(f32, f32)>> = Vec::new();
        assert_eq!(coast_polylines(&f, gw, gh, &[&none, &parallel]).hidden[0].0, 2);
        // A border that ends at the shore, running inland: the coast keeps every vertex and hides nothing.
        let ending: Vec<Vec<(f32, f32)>> = vec![(0..=40).map(|k| (30.5, 21.0 + k as f32 * 0.25)).collect()];
        let c2 = coast_polylines(&f, gw, gh, &[&ending]);
        assert_eq!(c2.kept.iter().map(|l| l.len()).sum::<usize>(), whole_n, "a perpendicular border cuts nothing");
        assert!(c2.hidden.is_empty());
    }
}
