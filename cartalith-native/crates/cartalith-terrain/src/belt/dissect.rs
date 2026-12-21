//! **CB-8: a causal belt's dissection, rock-free** (owner Rulings KS (a)-(c), KX (c) and LA (e), (f), (i), (l)-(n);
//! `MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "CB-8's build specification, rock-free", rows D1-D13; the Python
//! prototype is `cartalith-native/docs/evidence/causal-belts-cb8-erosion-2026-12-20/cb8.py`'s erosion
//! `grow+K=2+D=0.5+keep=1+net=1.5625+smooth=1`, read with `../causal-belts-cb8-cells-2026-12-20/`).
//!
//! **What.** Stream power with linear creep, `dh/dt = U - K A^m S + D lap h` (Howard 1994; Perron, Kirchner and
//! Dietrich 2009), area in km² and lengths in km with `m` = 0.5, so [`KT`] and [`DT_KM2`] mean the same on every map;
//! `n` = 1, solved implicitly downstream first (Braun and Willett 2013). It runs while the belt rises
//! ([`rise`]): each cell of the belt's ground starts at its stage-5 height less what the envelope and stage 3's fill
//! added, and is lifted back at a steady rate, so the rivers that form on the low ground keep their courses or are
//! captured (Castelltort and Simpson 2006; Willett et al. 2014); the folds and their syncline fill stand from the start.
//! The drainage area is found on a fixed 1.5625 km network grid ([`NET_KM`]) and interpolated between its blocks, so the
//! erosion cuts as deep at every map scale (the cell-size round: 0.92-1.04 at half the cell size, against 0.50-0.58 on
//! the map's own cells). It carves only inside the belt's drawn zones and fades out over [`FADE_KM`] beyond them (D12,
//! Ruling LA (ac)) and over [`FADE_KM`] past the envelope's toe (the foreland basin and the trench; owner "Fix both
//! now", 2026-12-21): `K` and `D` are scaled by each cell's weight ([`fade`]), and a cell [`FADE_KM`] or more from every
//! zone, or from the belt's ground, is not its ground. The map's edge rows and columns are the outlets during the run,
//! open to the creep, and take their inward neighbour's cut after it ([`edges`]). Past the toe the cut is carried on
//! outward where the foreland does not fall away as fast, so no moat forms at the belt's foot ([`slope_away`]). It cuts only to the sea level: a receiver or a creep neighbour in the ocean is read at the
//! sea, not at its floor (D2's base level, Ruling LA (ag) (1)); and an inland hollow under the sea is a lake the water
//! crosses at its spill, never a destination (D13, Ruling LA (ae)).
//!
//! **Why.** Ruling KS (a): the rivers form after the folds, carved by erosion; Ruling KX (c) gives the bare flanks'
//! comb to CB-8; Ruling LA (l) chose `net+smooth` as the erosion. Today's dissection stand-in (`orogen_dissect` in
//! `cartalith_engine`) counts area in cells, cuts half as deep at half the cell size and hatches steep flanks with
//! straight parallel gullies (the CB-8 README's section 4); the engine pins it off the causal belt and runs this there.
//! Ruling LA (ac): the first build's ground (`E` over 10 m alone) reached up to about 200 km past every zone, carved
//! the far lowlands and left straight seams where `E` crosses 10 m (the verifier, 800 km 4242 and 71077345); the far
//! lowlands keep the look they have without CB-8.
//!
//! **Units.** Heights are in the field's own units throughout (the implicit step, the creep and the lift are linear in
//! height, so the run does not depend on the unit); the floor comes in the same units from the caller.
//!
//! **CB-7** (`tect.belt_rock`, study section 11.11, G-R7, G-R8, G-R14, G-R15): with [`DissectInputs::rock`], each
//! step re-reads every ground cell's rock at its stage-6 depth plus the cut so far and scales `K` by the rock's factor,
//! averaged in log over the network's blocks ([`RockNet`]); without it every step is CB-8's, bit for bit.
//!
//! **Must never:** read a river, or the rock other than through [`DissectInputs::rock`]; move a cell off its ground
//! ([`dissect`]'s D1) other than an edge cell beside it ([`edges`]), and so never a cell [`FADE_KM`] or more from every
//! drawn zone, nor a cell under the sea (an inland hollow is routed across, never written); leave a cell under
//! `min(its input height, floor)`; place the network on a
//! grid finer than [`NET_KM`]; read anything but its inputs, or the host's libm (`+ - * /` and `sqrt` only, so a seed
//! erodes the same on every platform); run on the parity path (the engine reaches it only under `tect.belt_causal`).

use std::cmp::Reverse;
use std::collections::BinaryHeap;

use cartalith_jsmath::smoothstep;
use rayon::prelude::*;

use super::structure::E_TOE_M;
use super::{coast_level, on_ground, zone, COAST_FLOOR_SHARE};

/// `K t`, the whole run's stream-power coefficient (D2, D3). With `m` = 0.5 and area in km² over a step in km it is a
/// pure number, the same at every scale. 2: rounds 1 and 2 of the Python on the tuning worlds (`grow+K=2` against
/// `K=1`, the CB-8 README's section 3), a judgement frozen before the held-out seeds were read.
pub const KT: f64 = 2.0;
/// `D t`, the whole run's creep, km² (D3). 0.5: the same rounds, a judgement.
pub const DT_KM2: f64 = 0.5;
/// Equal steps the run is split into (D3). 120: the synthetic flank's cut does not move with more (480 reads like 120;
/// the CB-8 README's section 2), a judgement.
pub const STEPS: usize = 120;
/// The network grid's cell, km (D7; Ruling LA (l)): the 3 200 km map's cell at 2 048 cells, so the network grid is the
/// identity there and on every coarser map, and a finer map draws the 3 200 km map's network (Ruling LA (m)).
pub const NET_KM: f64 = 1.5625;
/// The largest share of `D dt / cell²` one explicit creep sub-step takes (D9): under the explicit 4-neighbour scheme's
/// stability limit of 0.25 (a judgement). Reached only on cells under about 0.14 km, finer than any map the app makes.
pub const CREEP_MAX: f64 = 0.2;
/// How far past the drawn zones' edge the erosion fades out, km (D12; Ruling LA (ac): "only inside the belts' drawn
/// zones, with a soft fade at their edge"). 20: twice the relief's zone ramp (`orogen::ZONE_RAMP_KM`, 10 km, three box
/// passes: about a Gaussian of 10 km standard deviation centred on the zone edge), so the gully term the relief holds
/// off the zones is back to about 98 % of full where CB-8's fade ends, and the two transitions span the same ground. A
/// labelled judgement, not a measurement.
pub const FADE_KM: f64 = 20.0;
/// The diagonal step, in cells (D4: slopes and the step to a receiver).
const DIAG: f64 = std::f64::consts::SQRT_2;
/// "No receiver": a cell the flood never reached.
const NONE: u32 = u32::MAX;

/// What [`dissect`] reads besides the field it erodes.
pub struct DissectInputs<'a> {
    pub gw: usize,
    pub gh: usize,
    /// The map wraps east-west (a world map): the router, the creep and D1's edge read across the seam. The Python
    /// never ran a world map; this is the build's choice, so a belt crossing the date line is not pinned there.
    pub world: bool,
    /// The map's cell, km (`PlanetFrame::cell_km`).
    pub cell_km: f64,
    /// The envelope `E`, metres per cell (D1's toe).
    pub env_m: &'a [f32],
    /// The belt's drawn zones per cell (`belt::Belt::zone`'s codes, [`zone::NONE`] where no zone is drawn): D12's fade
    /// reads the distance to the nearest cell that is not `NONE`.
    pub zone: &'a [u8],
    /// How far each cell rose with the belt, field units, never negative ([`rise`]).
    pub rise: &'a [f32],
    /// The sea level, field units: a cell under it is not the belt's ground (D1).
    pub sea: f64,
    /// D10's floor, field units (the sea plus `OrogenTuning::floor_m`): no cell ends a step under the lower of this
    /// and its input height.
    pub floor: f64,
    /// Metres per field unit (`peak_m / (1 - sea)`, the engine's `mpu`): read only by [`slope_away`]'s let-down rate,
    /// which is in metres per km; every other step is linear in height and does not need it.
    pub m_per_unit: f64,
    /// CB-7's rock (`geology::beds::Erosion`, in this run's field units): `K` times each cell's rock factor at its
    /// depth plus the cut, re-read every step (G-R7, G-R8). `None`: rock-blind, CB-8's run bit for bit.
    pub rock: Option<&'a crate::geology::beds::Erosion<'a>>,
}

/// **How far each cell rose with the belt** (D5, `keep`): the stage-5 surface with the folds left out (`bare`, stage 3
/// with its own basins filled, `belt::structure::build_structure` with `folds` off) less the belt-free ground, never
/// negative, in the field's units. The belt-free ground is [`super::join_envelope`] with no envelope on the cells it
/// stands on their ground (`on_ground`: land in `S0`, or the core whose ground with the stamps off stands over the coast);
/// elsewhere it is the cell's own surface, so such a cell (an emerging core, an arc's island) rises by nothing and only
/// erodes. `raw0`, `under`, `ground` and `sea_share` are the join's own (`BeltEnvelope::raw0`, `under`, `ground`, and
/// `1 - continentality`).
///
/// Why: the Python's `base_of` and `up` (`cb8.run_erosion`, `keep=1`): the folds and their fill stand from the start
/// and only what the envelope and stage 3's fill added rises, so water set in a syncline stays there.
///
/// Must never return a negative rise, or a rise on a cell the join does not stand on its ground.
///
/// # Panics
/// If the fields differ in length or are empty.
#[must_use]
pub fn rise(raw0: &[f32], under: &[f32], ground: &[f32], zone: &[u8], sea_share: f64, bare: &[f32]) -> Vec<f32> {
    let n = raw0.len();
    assert!(
        n > 0 && under.len() == n && ground.len() == n && zone.len() == n && bare.len() == n,
        "rise: fields of {n}, {}, {}, {} and {} cells",
        under.len(),
        ground.len(),
        zone.len(),
        bare.len()
    );
    let (coast, c0) = coast_level(raw0, sea_share);
    let floor = f64::from(COAST_FLOOR_SHARE);
    (0..n)
        .into_par_iter()
        .map(|i| {
            if !on_ground(raw0[i], under[i], zone[i], coast) {
                return 0.0;
            }
            // `join_envelope`'s ground branch at `E` = 0: the ground, floored at the coast share of its height.
            let g = f64::from(ground[i]);
            let base = f64::from(g.max(c0 + floor * (g - c0)) as f32);
            (f64::from(bare[i]) - base).max(0.0) as f32
        })
        .collect()
}

/// D1: the cells the run moves. Every cell with a share of the erosion (`fade` over 0: under [`FADE_KM`] from a drawn
/// zone and under [`FADE_KM`] from the belt's ground, `E` over [`E_TOE_M`]) at or over the sea, never the map's first or
/// last row, nor its first or last column unless it wraps: those are the outlets the water leaves the map by during the
/// run, and [`edges`] carves them after it.
///
/// Why the envelope is read through the share and not as a gate here: with `E` over [`E_TOE_M`] as the gate, the carving
/// stopped dead at the envelope's toe inside the drawn zones (the foreland basin and the trench have `E` 0), leaving the
/// uncut toe cell a median 66 m (p99 757 m) over its cut neighbour on 800 km 71077345 (Opus check 2026-12-21, the CB-8
/// README's section 14; owner "Fix both now", the README's section 15).
fn ground(field: &[f32], inp: &DissectInputs, fade: &[f64]) -> Vec<bool> {
    let (gw, gh) = (inp.gw, inp.gh);
    (0..gw * gh)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % gw, i / gw);
            let edge = y == 0 || y + 1 == gh || (!inp.world && (x == 0 || x + 1 == gw));
            !edge && f64::from(field[i]) >= inp.sea && fade[i] > 0.0
        })
        .collect()
}

/// **D12, the fade** (Ruling LA (ac)), and the toe's: each cell's share of the erosion, the product of two falls
/// [`fall`] gives, one from the drawn zones and one from the belt's ground (`E` over [`E_TOE_M`]). So a cell's share is
/// 1 on the belt's ground inside a zone, falls smoothly to 0 over [`FADE_KM`] past the zones' edge (Ruling LA (ac)) and
/// over [`FADE_KM`] past the envelope's toe (the foreland basin and the trench inside the zones, where `E` is 0), and is
/// 0 [`FADE_KM`] or more from either. [`dissect`] multiplies `K` and `D` by it at each cell, so the carving fades out
/// rather than stopping at a line, and every implicit step still moves a cell toward its receiver: a fading coefficient
/// dams no valley, where blending the carved and uncarved surfaces by the same weight would raise a valley floor toward
/// the uncarved one as the weight falls and could close a hollow.
///
/// Why the toe's fall (Opus check 2026-12-21, owner "Fix both now"; the CB-8 README's section 15): with `E` over
/// [`E_TOE_M`] as D1's gate the carving stopped dead at the toe, an escarpment of a median 66 m (p99 757 m) on 800 km
/// 71077345. The toe's fall reuses [`FADE_KM`] (a labelled judgement: the same span the zone's edge fades over, so the
/// two transitions read alike); a cell on the belt's ground keeps exactly the share it had (its toe fall is 1, and
/// `x * 1.0` is exact).
///
/// Must never give a cell on the belt's ground inside a zone less than 1, or a cell [`FADE_KM`] or more from every zone,
/// or from every cell of the belt's ground, more than 0.
fn fade(inp: &DissectInputs) -> Vec<f64> {
    let zoned = fall(inp, |i| inp.zone[i] != zone::NONE);
    let toe = fall(inp, |i| f64::from(inp.env_m[i]) > E_TOE_M);
    zoned.iter().zip(&toe).map(|(a, b)| a * b).collect()
}

/// One fall: `1 - smoothstep(0, FADE_KM, d)`, with `d` the distance in km from the cell's centre to the nearest centre
/// of a cell where `from` holds: 1 on such a cell, falling smoothly to 0 at [`FADE_KM`] and 0 beyond (no such cell: 0
/// everywhere).
///
/// The distance is exact: [`nearest_free`] (the Euclidean feature transform) finds each cell's nearest such cell. On a
/// world map the set is copied across the seam as far as the fall reaches ([`FADE_KM`] in cells, at most the map's
/// width), so a set by the seam falls into the other edge as anywhere else. Must never give a cell of the set less
/// than 1, or a cell [`FADE_KM`] or more from every cell of it more than 0.
fn fall(inp: &DissectInputs, from: impl Fn(usize) -> bool) -> Vec<f64> {
    km_to(inp, from).into_par_iter().map(|d| 1.0 - smoothstep(0.0, FADE_KM, d)).collect()
}

/// Each cell's distance in km from its centre to the nearest centre of a cell where `from` holds ([`fall`]'s `d`):
/// exact ([`nearest_free`]), read across the seam on a world map as far as [`FADE_KM`] (at most the map's width);
/// `f64::INFINITY` where no such cell is in reach. Must never return less than the true distance on a region map.
fn km_to(inp: &DissectInputs, from: impl Fn(usize) -> bool) -> Vec<f64> {
    let (gw, gh, c) = (inp.gw, inp.gh, inp.cell_km);
    let pad = if inp.world { ((FADE_KM / c).ceil() as usize).min(gw) } else { 0 };
    let pw = gw + 2 * pad;
    // Padded column `x` is the map's column `x - pad`, across the seam.
    let zoned: Vec<bool> = (0..pw * gh).map(|j| from((j / pw) * gw + (j % pw + gw - pad) % gw)).collect();
    let near = nearest_free(&zoned, pw, gh);
    (0..gw * gh)
        .into_par_iter()
        .map(|i| {
            let (x, y) = (i % gw + pad, i / gw);
            let j = near[y * pw + x];
            if j == NONE {
                return f64::INFINITY;
            }
            let (dy, dx) = ((j as usize / pw) as f64 - y as f64, (j as usize % pw) as f64 - x as f64);
            (dx * dx + dy * dy).sqrt() * c
        })
        .collect()
}

/// **D13, the inland hollows** (Ruling LA (ae)): the cells under `sea` (`field < sea`) that are not the ocean, with the
/// ocean as the finished world's water bodies define it (`cartalith_civ::build_water_bodies`): the 4-connected
/// components of cells under the sea; on a region every component touching the map's edge (its first or last row, or its
/// first or last column), or the largest where none does; on a world map (`world`) the largest alone; ties to the
/// component met first in index order. [`dissect`] routes the water across these cells at their spill, so none is a
/// destination.
///
/// How it may differ from the finished world's: it reads the relief stage's sea and surface (`sea0`), before volcanism,
/// the late erosion, the hypsometry remap and the final sea solve, so a hollow here may stand over the finished sea, or
/// join the ocean there, and the reverse. Must never mark a cell at or over `sea`, or an ocean cell.
fn inland(field: &[f32], gw: usize, gh: usize, sea: f64, world: bool) -> Vec<bool> {
    let below = |i: usize| f64::from(field[i]) < sea;
    let mut comp = vec![NONE; gw * gh];
    let (mut size, mut edge, mut stack) = (Vec::new(), Vec::new(), Vec::new());
    for s in 0..gw * gh {
        if comp[s] != NONE || !below(s) {
            continue;
        }
        let id = size.len() as u32;
        comp[s] = id;
        stack.push(s);
        let (mut cells, mut touches) = (0usize, false);
        while let Some(i) = stack.pop() {
            cells += 1;
            let (x, y) = (i % gw, i / gw);
            touches |= y == 0 || y + 1 == gh || (!world && (x == 0 || x + 1 == gw));
            for (j, _) in neighbours(i, gw, gh, world).filter(|&(_, diag)| !diag) {
                if comp[j] == NONE && below(j) {
                    comp[j] = id;
                    stack.push(j);
                }
            }
        }
        size.push(cells);
        edge.push(touches);
    }
    let largest = (0..size.len()).fold(None, |b: Option<usize>, c| if b.is_some_and(|b| size[b] >= size[c]) { b } else { Some(c) });
    let ocean: Vec<bool> = if !world && edge.contains(&true) { edge } else { (0..size.len()).map(|c| Some(c) == largest).collect() };
    comp.iter().map(|&c| c != NONE && !ocean[c as usize]).collect()
}

/// A total order on `f64` as `u64` keys (no NaN reaches it: every height is finite).
fn key(f: f64) -> u64 {
    let b = f.to_bits();
    if b >> 63 == 1 { !b } else { b | (1 << 63) }
}

/// The 8 neighbours of cell `i` in the fixed order the Python visits them (rows -1, 0, 1, columns -1, 0, 1), with
/// whether the step is diagonal; off the map is skipped, across the seam is wrapped when `wrap`.
fn neighbours(i: usize, gw: usize, gh: usize, wrap: bool) -> impl Iterator<Item = (usize, bool)> {
    let (x, y) = ((i % gw) as isize, (i / gw) as isize);
    [(-1, -1), (-1, 0), (-1, 1), (0, -1), (0, 1), (1, -1), (1, 0), (1, 1)].into_iter().filter_map(move |(dy, dx)| {
        let (yy, mut xx) = (y + dy, x + dx);
        if yy < 0 || yy >= gh as isize {
            return None;
        }
        if wrap {
            xx = xx.rem_euclid(gw as isize);
        } else if xx < 0 || xx >= gw as isize {
            return None;
        }
        Some((yy as usize * gw + xx as usize, dy != 0 && dx != 0))
    })
}

/// D4's router over one grid, with its buffers kept between steps. `free` is the ground and D13's inland hollows (routed,
/// never stepped); every other cell is fixed.
struct Router {
    gw: usize,
    gh: usize,
    wrap: bool,
    free: Vec<bool>,
    /// The fixed cells that touch the ground, in index order: where every flood starts.
    seeds: Vec<u32>,
    /// The free cells (the ground and the hollows), in index order.
    cells: Vec<u32>,
    /// The filled surface; a fixed cell's entry is its own height, set once.
    fill: Vec<f64>,
    done: Vec<bool>,
    /// Each ground cell's receiver ([`NONE`] for one the flood never reached).
    rec: Vec<u32>,
    /// The ground cells, downstream first (the flood's pop order).
    order: Vec<u32>,
    heap: BinaryHeap<Reverse<(u64, u64)>>,
}

impl Router {
    fn new(free: Vec<bool>, gw: usize, gh: usize, wrap: bool, h: &[f64]) -> Self {
        let n = gw * gh;
        let mut seed = vec![false; n];
        let cells: Vec<u32> = (0..n).filter(|&i| free[i]).map(|i| i as u32).collect();
        for &i in &cells {
            for (j, _) in neighbours(i as usize, gw, gh, wrap) {
                if !free[j] {
                    seed[j] = true;
                }
            }
        }
        let seeds = (0..n).filter(|&i| seed[i]).map(|i| i as u32).collect();
        Self { gw, gh, wrap, seeds, cells, fill: h.to_vec(), done: free.iter().map(|&f| !f).collect(), rec: vec![NONE; n], order: Vec::new(), heap: BinaryHeap::new(), free }
    }

    /// One routing of `h` (D4): a priority flood from the seeds, ties first in first out (Barnes, Lehman and Mulla
    /// 2014; the Python's `(fill, count)` heap), each ground cell's fill the higher of its height and the level it was
    /// flooded at; then each cell drains to its steepest strictly lower neighbour on the fill (diagonals at `DIAG`), or,
    /// on a flat or in a filled hollow, to the cell it was flooded from. Fills `order` and `rec`.
    fn route(&mut self, h: &[f64]) {
        let (gw, gh, wrap) = (self.gw, self.gh, self.wrap);
        for &i in &self.cells {
            self.done[i as usize] = false;
            self.rec[i as usize] = NONE;
        }
        self.order.clear();
        self.heap.clear();
        let mut count = 0u64;
        for &s in &self.seeds {
            self.heap.push(Reverse((key(self.fill[s as usize]), count << 32 | u64::from(s))));
            count += 1;
        }
        while let Some(Reverse((_, tie))) = self.heap.pop() {
            let i = (tie & 0xffff_ffff) as usize;
            let f = self.fill[i];
            if self.free[i] {
                self.order.push(i as u32);
            }
            for (j, _) in neighbours(i, gw, gh, wrap) {
                if self.done[j] {
                    continue;
                }
                self.done[j] = true;
                self.fill[j] = if h[j] > f { h[j] } else { f };
                self.rec[j] = i as u32;
                self.heap.push(Reverse((key(self.fill[j]), count << 32 | j as u64)));
                count += 1;
            }
        }
        let fill = &self.fill;
        let steep: Vec<u32> = self
            .order
            .par_iter()
            .map(|&i| {
                let i = i as usize;
                let (mut best, mut to) = (0.0, NONE);
                for (j, diag) in neighbours(i, gw, gh, wrap) {
                    let s = (fill[i] - fill[j]) / if diag { DIAG } else { 1.0 };
                    if s > best {
                        best = s;
                        to = j as u32;
                    }
                }
                to
            })
            .collect();
        for (&i, &to) in self.order.iter().zip(&steep) {
            if to != NONE {
                self.rec[i as usize] = to;
            }
        }
    }

    /// The drained area of each free cell (a hollow's own area passes on through its spill), km², `cell_km2` a cell,
    /// summed along `rec` upstream first; 0 on a fixed cell (it drains nothing into the run).
    fn area(&self, cell_km2: f64, a: &mut [f64]) {
        a.fill(0.0);
        for &i in &self.cells {
            a[i as usize] = cell_km2;
        }
        for &i in self.order.iter().rev() {
            let r = self.rec[i as usize];
            if r != NONE && self.free[r as usize] {
                a[r as usize] += a[i as usize];
            }
        }
    }
}

/// D7 and D8: the network grid. Blocks of `k` x `k` map cells from the map's cell 0, each free where more than half its
/// `k²` cells are the router's free cells (the ground and D13's hollows).
struct Net {
    k: usize,
    bw: usize,
    bh: usize,
    router: Router,
    /// Each block's nearest free block (itself when free): where a block off the ground takes its value from (D8).
    nearest: Vec<u32>,
    /// Block heights and areas, reused between steps.
    hb: Vec<f64>,
    ab: Vec<f64>,
}

impl Net {
    fn new(free: &[bool], gw: usize, gh: usize, k: usize) -> Self {
        let (bw, bh) = (gw.div_ceil(k), gh.div_ceil(k));
        let mut count = vec![0usize; bw * bh];
        for (i, _) in free.iter().enumerate().filter(|&(_, &f)| f) {
            count[(i / gw / k) * bw + (i % gw) / k] += 1;
        }
        let fb: Vec<bool> = count.iter().map(|&c| 2 * c > k * k).collect();
        let nearest = nearest_free(&fb, bw, bh);
        // The block grid does not wrap: a world map has cells of 19.6 km, far coarser than `NET_KM`, so it never
        // reaches here; no map the app makes is a world fine enough to.
        let router = Router::new(fb, bw, bh, false, &vec![0.0; bw * bh]);
        Self { k, bw, bh, router, nearest, hb: vec![0.0; bw * bh], ab: vec![0.0; bw * bh] }
    }

    /// `A^m` (m = 0.5) for each ground cell of the map, from the network grid (D7, D8), into `am`.
    fn sqrt_area(&mut self, h: &[f64], gw: usize, gh: usize, cell_km: f64, cells: &[u32], am: &mut [f64]) {
        let (k, bw, bh) = (self.k, self.bw, self.bh);
        // Each block's height: the mean of its cells on the map.
        self.hb.par_iter_mut().enumerate().for_each(|(b, v)| {
            let (by, bx) = (b / bw, b % bw);
            let (mut s, mut c) = (0.0, 0usize);
            for y in by * k..((by + 1) * k).min(gh) {
                for x in bx * k..((bx + 1) * k).min(gw) {
                    s += h[y * gw + x];
                    c += 1;
                }
            }
            *v = s / c as f64;
        });
        // A fixed block's fill is its own height: refreshed each step, as the blocks' heights move with the map's.
        self.router.fill.copy_from_slice(&self.hb);
        self.router.route(&self.hb);
        let side = k as f64 * cell_km;
        self.router.area(side * side, &mut self.ab);
        let ab = &self.ab;
        let block: Vec<f64> = self.nearest.par_iter().map(|&j| if j == NONE { 0.0 } else { ab[j as usize].sqrt() }).collect();
        // Bilinear between block centres, a cell at `(y + 0.5) / k - 0.5` block rows, clamped to the outer centres.
        let at = |v: usize, n: usize| -> (usize, usize, f64) {
            let u = ((v as f64 + 0.5) / k as f64 - 0.5).clamp(0.0, (n - 1) as f64);
            let lo = u.floor() as usize;
            (lo, (lo + 1).min(n - 1), u - lo as f64)
        };
        let out: Vec<f64> = cells
            .par_iter()
            .map(|&i| {
                let i = i as usize;
                let ((y0, y1, wy), (x0, x1, wx)) = (at(i / gw, bh), at(i % gw, bw));
                let row = |y: usize| block[y * bw + x0] * (1.0 - wx) + block[y * bw + x1] * wx;
                (row(y0) * (1.0 - wy) + row(y1) * wy).max(0.0)
            })
            .collect();
        for (&i, v) in cells.iter().zip(out) {
            am[i as usize] = v;
        }
    }
}

/// Each block's nearest free block (D8): itself when free, [`NONE`] when no block is free. The exact Euclidean feature
/// transform the Python reads (`scipy.ndimage.distance_transform_edt(~free, return_indices=True)`, `cb8.net_area`):
/// Maurer, Qi and Raghavan's (2003) separable Voronoi pass, first down each column, then along each row, written as
/// scipy's `_VoronoiFT` so equidistant free blocks resolve the same way (the one met first, lower row then lower column,
/// in each pass). Integer arithmetic: every quantity is a product of block offsets, exact in `i64`. Run once: the ground
/// does not change during the run. [`fall`] (D12 and the toe) reads it on the map's own cells, with the zones or the
/// belt's ground as the free set, for each cell's nearest such cell (only the distance is read there, so its ties do
/// not matter).
///
/// Why not a Dijkstra carrying each block's source (this build's first form): it is not exact (44 blocks of 614 624
/// took a farther block on 1 600 km 12345) and it resolved 366 ties beside the ground otherwise, which moved a river's
/// mouth, so cells upstream of it differed from the Python by up to 1 470 m (`causal-belts-cb8-rust-2026-12-20`'s
/// README, section 2).
pub(crate) fn nearest_free(fb: &[bool], bw: usize, bh: usize) -> Vec<u32> {
    // Pass 1, down each column: each block's nearest free row in its own column (ties to the upper), or none.
    let mut row = vec![-1i64; fb.len()];
    let mut rows: Vec<i64> = Vec::new();
    for x in 0..bw {
        rows.clear();
        rows.extend((0..bh).filter(|&y| fb[y * bw + x]).map(|y| y as i64));
        if rows.is_empty() {
            continue;
        }
        let mut l = 0;
        for y in 0..bh as i64 {
            let mut d1 = (rows[l] - y) * (rows[l] - y);
            while l + 1 < rows.len() {
                let d2 = (rows[l + 1] - y) * (rows[l + 1] - y);
                if d1 <= d2 {
                    break;
                }
                d1 = d2;
                l += 1;
            }
            row[y as usize * bw + x] = rows[l];
        }
    }
    // Pass 2, along each row: of the columns' candidates `(row, column)`, the Voronoi sites that own part of this row
    // (`g`, Maurer's removal test as scipy writes it), then each block's nearest of them (ties to the left).
    let mut near = vec![NONE; fb.len()];
    let mut g: Vec<i64> = Vec::with_capacity(bw);
    for y in 0..bh {
        let yi = y as i64;
        let cand = |x: i64| row[y * bw + x as usize];
        g.clear();
        for x in 0..bw as i64 {
            let fy = cand(x);
            if fy < 0 {
                continue;
            }
            let w_r = (fy - yi) * (fy - yi);
            while g.len() >= 2 {
                let (i1, i2) = (g[g.len() - 1], g[g.len() - 2]);
                let (a, b) = (i1 - i2, x - i1);
                let (u_r, v_r) = ((cand(i2) - yi) * (cand(i2) - yi), (cand(i1) - yi) * (cand(i1) - yi));
                let c = a + b;
                if c * v_r - b * u_r - a * w_r - a * b * c <= 0 {
                    break;
                }
                g.pop();
            }
            g.push(x);
        }
        if g.is_empty() {
            continue;
        }
        let dist = |s: i64, x: i64| (s - x) * (s - x) + (cand(s) - yi) * (cand(s) - yi);
        let mut l = 0;
        for x in 0..bw as i64 {
            let mut d1 = dist(g[l], x);
            while l + 1 < g.len() {
                let d2 = dist(g[l + 1], x);
                if d1 <= d2 {
                    break;
                }
                d1 = d2;
                l += 1;
            }
            near[y * bw + x as usize] = (cand(g[l]) as usize * bw + g[l] as usize) as u32;
        }
    }
    near
}

/// **CB-8's erosion over a causal belt's ground** (D1-D13; module note for the what, why and must-never): [`erode`] with
/// D12's fade ([`fade`]). Moves only D1's ground and the edge cells beside it ([`edges`]); every other cell keeps its
/// value bit for bit. Returns each cell's cut
/// (G-R8: its uneroded top, lifted as the run lifts it, less its final height), field units, 0 off the ground: what
/// CB-7's finished geology adds to stage 6's depth.
///
/// # Panics
/// If a per-cell input's length is not `gw * gh`, or the map holds more than `u32::MAX` cells.
pub fn dissect(field: &mut [f32], inp: &DissectInputs) -> Vec<f32> {
    erode(field, inp, &fade(inp))
}

/// **G-R15: the rock factor at the network's resolution** (Ruling LA (af) (3)): `ln f` averaged over the ground cells of
/// each `k x k` block (the blocks [`Net`] reads, anchored to the map's cell 0), a block with no ground cell taking its
/// nearest block that has one ([`nearest_free`], the exact feature transform; not [`Net`]'s own more-than-half test),
/// then bilinear between block centres as [`Net::sqrt_area`] reads its area, and `exp`. Why: a kappa step resolved
/// cell by cell etched a one-cell line along every contact (the study, G14: 82.4 m against rock-blind's 46.0 on
/// 71077345's band edge); the drainage area is already read at [`NET_KM`]. Must never use `crate::gauss_blur`, which
/// returns its input under one cell's radius, or read a cell off the ground.
struct RockNet {
    /// The block's side, in cells (the network's, [`NET_KM`] over the cell width).
    k: usize,
    /// The blocks across (`gw` over `k`, rounded up); a block's index is `by * bw + bx`.
    bw: usize,
    /// The blocks down (`gh` over `k`, rounded up).
    bh: usize,
    /// Each block's nearest block with a ground cell (itself when it has one).
    near: Vec<u32>,
    /// Each block's number of ground cells; 0 marks a block that borrows its nearest's mean ([`Self::near`]).
    count: Vec<u32>,
}

impl RockNet {
    fn new(cells: &[u32], gw: usize, gh: usize, k: usize) -> Self {
        let (bw, bh) = (gw.div_ceil(k), gh.div_ceil(k));
        let mut count = vec![0u32; bw * bh];
        for &i in cells {
            let i = i as usize;
            count[(i / gw / k) * bw + (i % gw) / k] += 1;
        }
        let near = nearest_free(&count.iter().map(|&c| c > 0).collect::<Vec<bool>>(), bw, bh);
        Self { k, bw, bh, near, count }
    }

    /// The factor per cell of `cells` from `ln f` on them, into `out`.
    fn factor(&self, lnf: &[f64], cells: &[u32], gw: usize, out: &mut [f64]) {
        let (k, bw, bh) = (self.k, self.bw, self.bh);
        // Each block's mean over its ground cells, summed in the cells' order so the sum is the same every run.
        let mut sum = vec![0f64; bw * bh];
        for &i in cells {
            let i = i as usize;
            sum[(i / gw / k) * bw + (i % gw) / k] += lnf[i];
        }
        let block: Vec<f64> = self.near.iter().map(|&j| if j == NONE { 0.0 } else { sum[j as usize] / f64::from(self.count[j as usize]) }).collect();
        let at = |v: usize, n: usize| -> (usize, usize, f64) {
            let u = ((v as f64 + 0.5) / k as f64 - 0.5).clamp(0.0, (n - 1) as f64);
            let lo = u.floor() as usize;
            (lo, (lo + 1).min(n - 1), u - lo as f64)
        };
        let got: Vec<f64> = cells
            .par_iter()
            .map(|&i| {
                let i = i as usize;
                let ((y0, y1, wy), (x0, x1, wx)) = (at(i / gw, bh), at(i % gw, bw));
                let row = |y: usize| block[y * bw + x0] * (1.0 - wx) + block[y * bw + x1] * wx;
                cartalith_jsmath::js_exp(row(y0) * (1.0 - wy) + row(y1) * wy)
            })
            .collect();
        for (&i, v) in cells.iter().zip(got) {
            out[i as usize] = v;
        }
    }
}

/// The run (D1-D11, D13) with each cell's share of the erosion `w` given (D12). `K` and `D` are scaled per cell by `w`;
/// where `w` is 1 the products are exact, so such a cell erodes as D2-D9 state. Split from [`dissect`] so a test can set
/// `w` by hand. Must never move a cell off D1's ground other than an edge cell beside it ([`edges`]), or read `w` anywhere
/// but as that scale.
///
/// # Panics
/// As [`dissect`].
fn erode(field: &mut [f32], inp: &DissectInputs, w: &[f64]) -> Vec<f32> {
    let (gw, gh, c) = (inp.gw, inp.gh, inp.cell_km);
    let n = gw * gh;
    assert!(
        field.len() == n && inp.env_m.len() == n && inp.rise.len() == n && inp.zone.len() == n && u32::try_from(n).is_ok(),
        "dissect: {gw} x {gh} map with fields of {}, {}, {} and {} cells",
        field.len(),
        inp.env_m.len(),
        inp.rise.len(),
        inp.zone.len()
    );
    // D1's ground is where D12's share is over 0.
    let free = ground(field, inp, w);
    if !free.iter().any(|&f| f) {
        return vec![0.0; n];
    }
    let s: Vec<f64> = field.iter().map(|&v| f64::from(v)).collect();
    // D5: the run starts each ground cell at its stage-5 height less its rise; D10's floor is per cell.
    let mut h: Vec<f64> = (0..n).map(|i| if free[i] { s[i] - f64::from(inp.rise[i]) } else { s[i] }).collect();
    // D13: the inland hollows are routed with the ground (each a lake the flood fills to its spill, draining on to the
    // cell it was flooded from), so none is a destination; they are never stepped, crept, floored or written.
    let lake = inland(field, gw, gh, inp.sea, inp.world);
    let lakes: Vec<u32> = (0..n).filter(|&i| lake[i]).map(|i| i as u32).collect();
    let cells: Vec<u32> = (0..n).filter(|&i| free[i]).map(|i| i as u32).collect();
    let mut router = Router::new((0..n).map(|i| free[i] || lake[i]).collect(), gw, gh, inp.world, &h);
    let k = (NET_KM / c).round() as usize;
    let mut net = (k > 1).then(|| Net::new(&router.free, gw, gh, k));
    let dt = 1.0 / STEPS as f64;
    let kdt = KT * dt;
    // D9: explicit creep in sub-steps of at most `CREEP_MAX` of `D dt / c²`.
    let creep = DT_KM2 * dt / (c * c);
    let subs = ((creep / CREEP_MAX).ceil() as usize).max(1);
    let a_creep = creep / subs as f64;
    let mut area = vec![0.0f64; n];
    let mut am = vec![0.0f64; n];
    // CB-7 (G-R8): each cell's uneroded top, lifted as `h` is, so `top - h` is the cut so far; and its rock factor
    // (G-R7, at the network's blocks where they are coarser than a cell, G-R15).
    let mut top = h.clone();
    let mut cut = vec![0.0f64; n];
    let (mut rf, mut lnf, mut raw) = (vec![1.0f64; n], vec![0.0f64; n], vec![1.0f64; n]);
    let rock_net = inp.rock.filter(|_| k > 1).map(|_| RockNet::new(&cells, gw, gh, k));
    for step in 0..STEPS {
        // D5: the steady lift, `rise / STEPS` a step, before the step's routing. The step's share is written as the
        // Python's `(t + dt) - t`, which rounds a little differently from `dt`, so the two runs agree to the bit.
        let t = step as f64 * dt;
        let share = (t + dt) - t;
        for &i in &cells {
            h[i as usize] += f64::from(inp.rise[i as usize]) * share;
            if inp.rock.is_some() {
                top[i as usize] += f64::from(inp.rise[i as usize]) * share;
            }
        }
        // D13: each lake routed from its own floor, then held at the level the flood filled it to (its spill, found
        // again each step as its outlet is cut): the ground draining into it is graded to that level, not to its floor,
        // so the finished world's lake rule finds no carved valley under the spill to pool.
        for &i in &lakes {
            h[i as usize] = s[i as usize];
        }
        router.route(&h);
        for &i in &lakes {
            h[i as usize] = router.fill[i as usize];
        }
        // D7, D8: `A^m` from the network grid where it is coarser than the map's cells, else the map's own area.
        match net.as_mut() {
            Some(net) => net.sqrt_area(&h, gw, gh, c, &cells, &mut am),
            None => {
                router.area(c * c, &mut area);
                for &i in &cells {
                    am[i as usize] = area[i as usize].sqrt();
                }
            }
        }
        // CB-7: the rock under the cut so far, read at this step's routing (G-R8), and its factor (G-R7, G-R14, G-R15).
        if let Some(rock) = inp.rock {
            for &i in &cells {
                cut[i as usize] = top[i as usize] - h[i as usize];
            }
            rock.factors(&cut, &cells, &mut raw, &mut lnf);
            match &rock_net {
                Some(rn) => rn.factor(&lnf, &cells, gw, &mut rf),
                None => rf.copy_from_slice(&raw),
            }
        }
        // D2: one implicit stream-power step, downstream first, `K` scaled by D12's share (1: the product is exact, so
        // the step is the unfaded one bit for bit). The receiver's base level is its height, but a fixed receiver under
        // the sea (the ocean, as D13 leaves it) stands at the sea (Ruling LA (ag) (1)): its floor's depth pulled a
        // coastal cell to D10's floor even at a share of 0.01 (a 172 m step on 1 600 km 4242). A lake is routed, never
        // stepped.
        for &i in &router.order {
            let (i, r) = (i as usize, router.rec[i as usize]);
            if r == NONE || lake[i] {
                continue;
            }
            let r = r as usize;
            let base = if router.free[r] { h[r] } else { h[r].max(inp.sea) };
            let step = if i / gw == r / gw || i % gw == r % gw { c } else { c * DIAG };
            // CB-7's factor beside D12's (G-R15); without the rock it is 1, and `x * 1.0` is exact, so the product is
            // CB-8's bit for bit. One expression for both, so D12's share cannot drop out of the rock branch alone (what
            // ships since CB-9): with two, `w[i]` deleted from the rock branch survived every test (verifier 2026-12-21).
            let rk = if inp.rock.is_some() { rf[i] } else { 1.0 };
            let f = kdt * w[i] * rk * am[i] / step;
            h[i] = (h[i] + f * base) / (1.0 + f);
        }
        // D9: creep, Jacobi: every cell reads the heights before the sub-step; `D` scaled by D12's fade as `K` is, in the
        // cell-weight form `h_i += D dt w_i lap h_i` (the updated cell's own share), not a flux form `div(w D grad h)`,
        // which would weight each face and conserve mass across the fade: a judgement, the Python's form with `w` 1. A
        // neighbour off the ground under the sea (the ocean) is read at the sea, as D2's receiver is (Ruling LA (ag)
        // (1)): its floor's depth crept the coast down (on 1 600 km 4242 the coastal cells beside deep sea were cut a
        // median 350 m with the step's base level alone, 320 m with the creep's too).
        for _ in 0..subs {
            let next: Vec<f64> = cells
                .par_iter()
                .map(|&i| {
                    let i = i as usize;
                    let (x, y) = (i % gw, i / gw);
                    // The map's edge is open (owner "Fix both now", 2026-12-21; the CB-8 README's section 15): a rim cell
                    // `edges` carves after the run (over the sea, with a share) is read as the cell itself, no flux
                    // across it, as off the map; read at its uncut height it held the two or three cells inside it up
                    // (row 1 over row 2 a median 58 m on 800 km 71077345, 12 m with the rim open).
                    let open = |j: usize| (j / gw == 0 || j / gw + 1 == gh || (!inp.world && (j % gw == 0 || j % gw + 1 == gw))) && w[j] > 0.0 && h[j] >= inp.sea;
                    let at = |j: Option<usize>| j.map_or(h[i], |j| if router.free[j] { h[j] } else if open(j) { h[i] } else { h[j].max(inp.sea) });
                    let west = if x > 0 { Some(i - 1) } else { inp.world.then(|| i + gw - 1) };
                    let east = if x + 1 < gw { Some(i + 1) } else { inp.world.then(|| i + 1 - gw) };
                    let north = (y > 0).then(|| i - gw);
                    let south = (y + 1 < gh).then(|| i + gw);
                    // The Python's order (north, south, west, east), so a sum rounds the same.
                    h[i] + a_creep * w[i] * (at(north) + at(south) + at(west) + at(east) - 4.0 * h[i])
                })
                .collect();
            for (&i, v) in cells.iter().zip(next) {
                h[i as usize] = v;
            }
        }
        // D10: the floor.
        for &i in &cells {
            let i = i as usize;
            let fl = s[i].min(inp.floor);
            if h[i] < fl {
                h[i] = fl;
            }
        }
    }
    slope_away(&mut h, &s, &free, inp);
    let mut out = vec![0f32; n];
    for &i in &cells {
        let i = i as usize;
        field[i] = h[i] as f32;
        // G-R8's cut, as the rock was read: from the lifted top (rock-blind, `top` is not lifted, so from `s`, which the
        // lift telescopes to within rounding).
        out[i] = (if inp.rock.is_some() { top[i] } else { s[i] } - h[i]) as f32;
    }
    edges(field, &mut out, &s, &free, w, inp);
    out
}

/// The steepest rise toward the toe fall's 20 km line that [`slope_away`] lets its carried cut take, metres per km. 30:
/// the step it can leave at the line is at most this times a cell (11.7 m at 800 km, 46.9 m at 3 200 km), about the p90
/// of the ground's own steps between neighbours 15-20 km past the toe before CB-8 (10.7 m and 46.4 m; p99 64.3 m and
/// 169.8 m; 800 km 71077345 and 3 200 km 12345, the CB-8 README's section 17); 10 and 15 cleared less of the moat. A
/// labelled judgement.
const LET_DOWN_M_PER_KM: f64 = 30.0;

/// **The foreland keeps sloping away from the belt** (Opus check 2026-12-21 of `81b2c2c3`, owner "Fix it, then build";
/// the CB-8 README's sections 16 and 17). Past the envelope's toe the toe's fall ([`fade`]) lowers `K` with distance,
/// and the belt's foot was cut deeper than the ground just past the toe, which was cut less and less outward, so the
/// ground there tilted back toward the mountains: a moat at their foot (0-2 km past the toe, 53.6 % of the cells rose
/// away from the belt on 800 km 71077345 against 11.1 % before CB-8, and 32.1 % against 2.9 % on 3 200 km 12345).
/// Real forelands slope away from the front (fans) to an axial river.
///
/// So after the run each ground cell past the toe (`d`, its distance from the belt's ground, over 0 and under
/// [`FADE_KM`]), innermost first, is cut at least `cut_k - max(0, s_k - s)` for each inward 8-neighbour `k` (nearer the
/// belt's ground, which stands at `d` 0): the inward neighbour's cut, less any drop the ground already had from it,
/// but never more than [`LET_DOWN_M_PER_KM`] times the cell's remaining distance to [`FADE_KM`]. Where the ground falls
/// away as fast as the cut does, nothing changes; where it does not, the belt's carving is carried on outward and the
/// cell ends no higher than the neighbour inside it unless it stood higher before, in which case it keeps exactly the
/// rise it had (a real ridge in the foreland stays a ridge). The carried part is let down to nothing at the 20 km line
/// at no more than that rate, so no step is left there. A cell is never cut under the lower of its input and D10's
/// floor.
///
/// Why this shape (measured 2026-12-21, section 17): raising each cell to its outward neighbours instead cleared the
/// counter-slope past the toe but not at the belt's carved foot, the moat's inner wall, and brought the toe's step back
/// (pairs over 50 m 6.3 % to 32.5 % on 800 km); carrying the cut without a cap left a step of up to 1 450 m at the 20 km
/// line on flat forelands; scaling it by the toe's fall rose a little at almost every cell; 4-neighbours alone left a
/// quarter of the cells 0-2 km out rising; carrying it only where the ground fell inward-to-outward in the input left
/// blocky terraces where that test flipped (the frames).
///
/// **Known defect** (verifier 2026-12-21, the CB-8 README's section 18): the max over the inward 8-neighbours spreads a
/// deep cut sideways in a 45-degree cone, and where a cell cannot take it (the deeply cut neighbour is no nearer the belt) the
/// carried cut stops at a straight, grid-aligned step: up to 347 m across one neighbour pair on 800 km 71077345 (181
/// pairs over 200 m), which the finished world keeps as a straight escarpment and can steer a river along. A weighted
/// mean in place of the max removes the cones but brings the moat back (0-2 km past the toe rising: 43.8 %).
///
/// Must never raise a cell, move one off D1's ground or on the belt's ground, or cut one under `min(input, floor)`.
fn slope_away(h: &mut [f64], s: &[f64], free: &[bool], inp: &DissectInputs) {
    let (gw, gh) = (inp.gw, inp.gh);
    let d = km_to(inp, |i| f64::from(inp.env_m[i]) > E_TOE_M);
    let mut past: Vec<usize> = (0..gw * gh).filter(|&i| free[i] && d[i] > 0.0 && d[i] < FADE_KM).collect();
    // Innermost first; ties in index order, so the pass is the same on every run.
    past.sort_by(|&a, &b| d[a].total_cmp(&d[b]).then(a.cmp(&b)));
    for j in past {
        let need = neighbours(j, gw, gh, inp.world)
            .map(|(k, _)| k)
            .filter(|&k| d[k] < d[j])
            .fold(0.0f64, |m, k| m.max((s[k] - h[k] - (s[k] - s[j]).max(0.0)).min(LET_DOWN_M_PER_KM / inp.m_per_unit * (FADE_KM - d[j]))));
        if s[j] - need < h[j] {
            h[j] = (s[j] - need).max(s[j].min(inp.floor));
        }
    }
}

/// **The map's edge, carved after the run** (Opus check 2026-12-21, owner "Fix both now"; the CB-8 README's section
/// 15). Each edge cell (the first or last row, and the first or last column unless the map wraps) at or over the sea,
/// with a share of the erosion, whose inward neighbour (one row or column in; diagonally in at a corner) is D1's ground,
/// takes that neighbour's cut: its height becomes its input less the neighbour's cut, no lower than the lower of its
/// input and D10's floor, and its own cut is what it lost.
///
/// Why: during the run the edge cells are the fixed outlets the water leaves the map by (D1), so a region's rim stood
/// uncut where a zone reached the edge, up to about 1.5 km over its cut neighbour at the relief stage on 800 km 71077345
/// (1.4 km in the finished world). Copying the neighbour's cut keeps the step between the two as it stood before CB-8,
/// as if the belt went on past the edge, and a rim the water left the map by still drains off it (it falls by what the
/// cell draining to it fell). The run's creep reads the same rim cells as open (no flux across them), so the cells just
/// inside are not held up by the uncut rim either. A world map's side columns are not edges (the run wraps them).
/// A rim cell with no share is held as it is, run and after: so the Python's crops, which held their ring, are
/// reproduced bit for bit by a ring with no share (`the_erosion_matches_the_python_on_a_small_flank`).
///
/// Must never run before the run ends (the outlets stay fixed through it), move an edge cell with no share (so never
/// one [`FADE_KM`] or more from every zone), one under the sea, or one to under the lower of its input and the floor.
fn edges(field: &mut [f32], out: &mut [f32], s: &[f64], free: &[bool], w: &[f64], inp: &DissectInputs) {
    let (gw, gh) = (inp.gw, inp.gh);
    if gw < 3 || gh < 3 {
        return;
    }
    let inward = |v: usize, n: usize| if v == 0 { 1 } else if v + 1 == n { n - 2 } else { v };
    for i in 0..gw * gh {
        let (x, y) = (i % gw, i / gw);
        let (ix, iy) = (if inp.world { x } else { inward(x, gw) }, inward(y, gh));
        let j = iy * gw + ix;
        if j == i || !free[j] || w[i] <= 0.0 || s[i] < inp.sea {
            continue;
        }
        let v = (s[i] - f64::from(out[j])).max(s[i].min(inp.floor));
        field[i] = v as f32;
        out[i] = (s[i] - v) as f32;
    }
}

#[cfg(test)]
mod tests;
