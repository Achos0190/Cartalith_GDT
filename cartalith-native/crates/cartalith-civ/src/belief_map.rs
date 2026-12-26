//! The religion layer's maths: who follows what, around each point of the map
//! (Ruling LC item 56, owner 2026-12-24: "a way to visualize the religious
//! spread/dominance").
//!
//! # What it answers
//!
//! [`SettlementReligionState`](crate::belief::SettlementReligionState) says what
//! each *settlement* follows. A map needs an answer for every *place*. This
//! module averages the settlements around a point, **weighted by their people
//! and by how near they are**, and reports the leading religion, its share, the
//! second one and its share. One function ([`Model::mix_at`]) answers one point;
//! the picture ([`Lattice`], [`ReligionField`]) is that function applied over a
//! grid and the hover is that function at one cell, so the two cannot disagree.
//!
//! # Rules this module must never break
//!
//! - **Distances are in km**, never cells, so the same world gives the same
//!   picture on every grid size ([`lattice_size`] is a function of the map's km
//!   size alone).
//! - **"No religion" is an answer** (index [`RELIGION_NONE`](crate::belief::RELIGION_NONE),
//!   its own neutral tone), never a missing value. A point with *no settlement
//!   in reach* is the missing value, and it is `None`, never a share of zero.
//! - **Settlements with no people carry no weight** and cannot make a point
//!   covered: a village of 0 is a place, not a congregation.
//! - **The sea (and lakes) are never coloured**: [`ReligionField::at_cell`]
//!   answers `None` where the land mask says water.
//! - Ties go to the lower index, as [`SettlementReligionState::plurality`] does,
//!   and `none` is not skipped.
//! - **x wraps on a whole planet**, y never.
//!
//! # Constants (labelled judgements, not measurements)
//!
//! A settlement's reach is [`REACH_NN_FACTOR`] times the distance to its nearest
//! neighbour, kept between [`REACH_MIN_KM`] and [`REACH_MAX_KM`]. The idea is a
//! market-town hinterland: it reaches about as far as the next town, so the
//! settled land is covered without gaps and a lone outpost does not wash a
//! province. The floor is a day on foot (about 20 km, the usual rule of thumb
//! for a pre-modern market catchment, Christaller's central-place spacing for
//! the smallest tier); the ceiling is a few days' travel. Both are the
//! designer's judgement, as is the 1.5.

use crate::belief::CIV_RELIGION_COUNT;
use cartalith_jsmath::smoothstep;
use rayon::prelude::*;

/// Most custom religions the layer tells apart from their base faith. A world that holds more shows the rest as
/// their base (a labelled judgement: the palette must stay readable, and a roster rarely holds this many).
pub const MAX_CUSTOM: usize = 8;
/// Slots of a share vector: the built-in religions (index 0 is "none") and then one per custom religion held by a
/// nation. The layer's colour of slot `CIV_RELIGION_COUNT + k` is the `k`-th custom religion's own.
pub const N: usize = CIV_RELIGION_COUNT + MAX_CUSTOM;

/// A settlement's reach is this many times its nearest neighbour's distance.
pub const REACH_NN_FACTOR: f64 = 1.5;
/// Smallest reach, km: a day on foot.
pub const REACH_MIN_KM: f64 = 20.0;
/// Largest reach, km: a few days' travel. Also what a settlement with no
/// neighbour at all gets. (Tried 400 km: it changed nothing on a 12 000 km
/// continent, whose towns sit in clusters, and would let one outpost wash half
/// of a small world.)
pub const REACH_MAX_KM: f64 = 150.0;
/// Inside a people's claimed land the wash does not stop at the reach: it goes on, from the towns around, with the
/// nearest and the largest counting most. Weight of a town there is `people / (distance + FILL_D0_KM)^2`.
pub const FILL_D0_KM: f64 = 40.0;
/// How many of the nearest towns the claimed-land fill reads.
pub const FILL_TOWNS: usize = 6;
/// Strength of the wash far inside claimed land, about a third (owner's coordinator, 2026-12-24).
pub const FILL_FLOOR: f64 = 0.34;
/// Distance from the nearest town at which the claimed-land strength has fallen to [`FILL_FLOOR`], km (a labelled
/// judgement: about a week's travel on the roads).
pub const FILL_FALL_KM: f64 = 300.0;
/// Finest lattice step, km. A coarser one is used when the map is so large the
/// lattice would pass [`LATTICE_MAX_NODES`].
pub const LATTICE_MIN_KM: f64 = 4.0;
/// Most lattice nodes. 400 000 keeps the full evaluation well inside the
/// 0.3 s bar at 2 048 cells (rows run in parallel) and the texture at about 1.6 MB.
pub const LATTICE_MAX_NODES: f64 = 400_000.0;
/// The leader's share below which the wash is hatched in the second religion
/// ("about 60 %", owner's brief): fully hatched below `HATCH_FULL`, none above
/// `HATCH_NONE`, centred on 0.6.
pub const HATCH_FULL: f64 = 0.55;
/// See [`HATCH_FULL`].
pub const HATCH_NONE: f64 = 0.65;
/// Opacity of the wash where the leader's share is at or below
/// [`SHARE_PALE`]: pale, but readable.
pub const ALPHA_MIN: f64 = 0.16;
/// Opacity where the leader's share is at or above [`SHARE_FULL`]: nearly
/// everyone follows it. Under 1 so the relief still reads through.
pub const ALPHA_MAX: f64 = 0.72;
/// Leader share that gets the palest wash.
pub const SHARE_PALE: f64 = 0.30;
/// Leader share that gets the strongest wash.
pub const SHARE_FULL: f64 = 0.95;

/// One settlement as this module reads it. Positions are km from the map's
/// north-west corner, at the cell's centre.
#[derive(Debug, Clone)]
pub struct Town {
    /// km east of the west edge.
    pub x_km: f64,
    /// km south of the north edge.
    pub y_km: f64,
    /// People; weight. Zero means the town is dropped by [`Model::build`].
    pub people: f64,
    /// Shares per religion, summing to about 1 (`SettlementReligionState::share`).
    pub share: [f64; N],
}

impl Town {
    /// A settlement standing in grid cell `(x, y)`, at the cell's centre in km. The one place cells become km, so the
    /// layer's picture and its hover read the same position.
    pub fn at_cell(x: usize, y: usize, people: u32, share: [f64; N], cell_km: f64) -> Town {
        Town { x_km: (x as f64 + 0.5) * cell_km, y_km: (y as f64 + 0.5) * cell_km, people: people as f64, share }
    }
}

/// A key (FNV-1a) over what the picture depends on: grid, size, wrap, how many cells are land and how many claimed,
/// `extra` (the custom religions' names and colours), and every town's
/// position, people and shares. Equal keys mean an equal picture; the shell compares keys to know when to redraw
/// or drop the wash, so an input that moves the picture and is left out here would leave it stale.
#[allow(clippy::too_many_arguments)] // one flat key over eight inputs: a struct would only rename them
pub fn picture_key(gw: usize, gh: usize, width_km: f64, wrap_x: bool, land_cells: usize, claimed_cells: usize, extra: u64, towns: &[Town]) -> u64 {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    let mut put = |v: u64| {
        for b in v.to_le_bytes() {
            h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3);
        }
    };
    put(gw as u64);
    put(gh as u64);
    put(width_km.to_bits());
    put(wrap_x as u64);
    put(land_cells as u64);
    put(claimed_cells as u64);
    put(extra);
    for t in towns {
        put(t.x_km.to_bits());
        put(t.y_km.to_bits());
        put(t.people.to_bits());
        for v in t.share {
            put((v as f32).to_bits() as u64);
        }
    }
    h
}

/// A bucket grid over the map for neighbour queries; x wraps when `wrap`.
struct Grid {
    nx: usize,
    ny: usize,
    bw: f64,
    bh: f64,
    wrap: bool,
    start: Vec<u32>,
    items: Vec<u32>,
}

impl Grid {
    fn new(pts: &[(f64, f64)], size_km: f64, width: f64, height: f64, wrap: bool) -> Grid {
        let nx = ((width / size_km).floor() as usize).clamp(1, 4096);
        let ny = ((height / size_km).floor() as usize).clamp(1, 4096);
        let (bw, bh) = (width / nx as f64, height / ny as f64);
        let cell = |p: &(f64, f64)| {
            let ix = ((p.0 / bw).floor().max(0.0) as usize).min(nx - 1);
            let iy = ((p.1 / bh).floor().max(0.0) as usize).min(ny - 1);
            iy * nx + ix
        };
        let mut start = vec![0u32; nx * ny + 1];
        for p in pts {
            start[cell(p) + 1] += 1;
        }
        for i in 0..nx * ny {
            start[i + 1] += start[i];
        }
        let mut fill = start.clone();
        let mut items = vec![0u32; pts.len()];
        for (i, p) in pts.iter().enumerate() {
            let c = cell(p);
            items[fill[c] as usize] = i as u32;
            fill[c] += 1;
        }
        Grid { nx, ny, bw, bh, wrap, start, items }
    }

    fn bucket_of(&self, x: f64, y: f64) -> (i64, i64) {
        ((x / self.bw).floor() as i64, (y / self.bh).floor() as i64)
    }

    /// Calls `f(item)` once for every item in the `(2r+1)^2` buckets around
    /// `(bx, by)`, each bucket once even where a wrapped ring meets itself.
    fn visit(&self, bx: i64, by: i64, r: i64, mut f: impl FnMut(u32)) {
        let nx = self.nx as i64;
        for dy in -r..=r {
            let iy = by + dy;
            if iy < 0 || iy >= self.ny as i64 {
                continue;
            }
            let (lo, hi) = if self.wrap && 2 * r + 1 >= nx { (0, nx - 1) } else { (bx - r, bx + r) };
            for ix in lo..=hi {
                let ix = if self.wrap { ix.rem_euclid(nx) } else if ix < 0 || ix >= nx { continue } else { ix };
                let c = iy as usize * self.nx + ix as usize;
                for k in self.start[c]..self.start[c + 1] {
                    f(self.items[k as usize]);
                }
            }
        }
    }
}

/// Which land cells are a people's claimed land (`CivData::territory > 0`): inside them the wash goes on past the
/// towns' reach. Cells are square, `cell_km` a side.
pub struct Claim {
    /// Grid width in cells.
    pub gw: usize,
    /// Grid height in cells.
    pub gh: usize,
    /// Cell side, km.
    pub cell_km: f64,
    /// Row-major; `true` where the cell is claimed land.
    pub mask: Vec<bool>,
}

impl Claim {
    /// Whether the point is in claimed land.
    fn has(&self, x_km: f64, y_km: f64) -> bool {
        let cx = ((x_km / self.cell_km).floor().max(0.0) as usize).min(self.gw - 1);
        let cy = ((y_km / self.cell_km).floor().max(0.0) as usize).min(self.gh - 1);
        self.mask[cy * self.gw + cx]
    }
}

/// The settlements, their reaches and the neighbour grid.
pub struct Model {
    claim: Option<Claim>,
    towns: Vec<Town>,
    reach: Vec<f64>,
    width_km: f64,
    height_km: f64,
    wrap: bool,
    grid: Grid,
}

/// The mixture of religions at one point.
#[derive(Debug, Clone, PartialEq)]
pub struct Mix {
    /// Shares per religion, summing to 1.
    pub shares: [f64; N],
    /// How well settled the point is: the sum of the kernels of the towns in
    /// reach, at most 1. It fades the wash out towards the edge of a town's
    /// reach; it is never a share.
    pub coverage: f64,
}

impl Mix {
    /// The leading religion and its share. Ties go to the lower index and
    /// `none` is not skipped (the same rule as `SettlementReligionState::plurality`).
    pub fn lead(&self) -> (usize, f64) {
        let mut best = 0;
        for i in 1..N {
            if self.shares[i] > self.shares[best] {
                best = i;
            }
        }
        (best, self.shares[best])
    }

    /// The second religion and its share, or `None` when nothing else is held.
    pub fn second(&self) -> Option<(usize, f64)> {
        let lead = self.lead().0;
        let mut best: Option<usize> = None;
        for i in 0..N {
            if i != lead && self.shares[i] > 0.0 && best.is_none_or(|b| self.shares[i] > self.shares[b]) {
                best = Some(i);
            }
        }
        best.map(|b| (b, self.shares[b]))
    }
}

/// Squared distance on the map, x wrapped when the map is a whole planet.
fn dist2(ax: f64, ay: f64, bx: f64, by: f64, width: f64, wrap: bool) -> f64 {
    let mut dx = (ax - bx).abs();
    if wrap && dx > width - dx {
        dx = width - dx;
    }
    let dy = ay - by;
    dx * dx + dy * dy
}

impl Model {
    /// Builds the model. Towns with no people (or no finite position or share)
    /// are dropped: they carry no weight and must not make a point covered.
    /// `width_km`/`height_km` are the map's size; `wrap_x` is `WorldGen::world`.
    pub fn build(towns: Vec<Town>, width_km: f64, height_km: f64, wrap_x: bool) -> Model {
        let towns: Vec<Town> = towns
            .into_iter()
            .filter(|t| {
                t.people > 0.0
                    && t.people.is_finite()
                    && t.x_km.is_finite()
                    && t.y_km.is_finite()
                    && t.share.iter().all(|s| s.is_finite() && *s >= 0.0)
                    && t.share.iter().sum::<f64>() > 0.0
            })
            .collect();
        let pts: Vec<(f64, f64)> = towns.iter().map(|t| (t.x_km, t.y_km)).collect();
        let n = towns.len().max(1) as f64;
        // About four towns a bucket for the neighbour search.
        let nn_size = (2.0 * (width_km * height_km / n).sqrt()).clamp(5.0, REACH_MAX_KM * 4.0);
        let nn_grid = Grid::new(&pts, nn_size, width_km, height_km, wrap_x);
        let reach: Vec<f64> = (0..towns.len())
            .into_par_iter()
            .map(|i| {
                let (x, y) = pts[i];
                let (bx, by) = nn_grid.bucket_of(x, y);
                let min_dim = nn_grid.bw.min(nn_grid.bh);
                let mut best2 = f64::INFINITY;
                let mut r = 0i64;
                let r_max = nn_grid.nx.max(nn_grid.ny) as i64;
                // Widening squares; stop once nothing outside can be nearer.
                while r <= r_max {
                    nn_grid.visit(bx, by, r, |j| {
                        if j as usize != i {
                            best2 = best2.min(dist2(x, y, pts[j as usize].0, pts[j as usize].1, width_km, wrap_x));
                        }
                    });
                    if best2.is_finite() && best2.sqrt() <= r as f64 * min_dim {
                        break;
                    }
                    r += 1;
                }
                let best = best2.sqrt();
                if best.is_finite() { (REACH_NN_FACTOR * best).clamp(REACH_MIN_KM, REACH_MAX_KM) } else { REACH_MAX_KM }
            })
            .collect();
        let eval_size = reach.iter().cloned().fold(REACH_MIN_KM, f64::max);
        let grid = Grid::new(&pts, eval_size, width_km, height_km, wrap_x);
        Model { claim: None, towns, reach, width_km, height_km, wrap: wrap_x, grid }
    }

    /// The same model with claimed land, where the wash goes on (see [`FILL_FLOOR`]). A mask of the wrong size is ignored.
    pub fn with_claim(mut self, claim: Claim) -> Model {
        if claim.gw > 0 && claim.gh > 0 && claim.mask.len() == claim.gw * claim.gh {
            self.claim = Some(claim);
        }
        self
    }

    /// The settlements kept, in input order minus the dropped ones.
    pub fn towns(&self) -> &[Town] {
        &self.towns
    }

    /// Each kept settlement's reach, km.
    pub fn reaches(&self) -> &[f64] {
        &self.reach
    }

    /// The share of all people who follow each religion, over every kept
    /// settlement (the legend's column). `None` when nobody lives anywhere.
    pub fn people_shares(&self) -> Option<[f64; N]> {
        let total: f64 = self.towns.iter().map(|t| t.people).sum();
        if total <= 0.0 {
            return None;
        }
        let mut out = [0.0; N];
        for t in &self.towns {
            let s: f64 = t.share.iter().sum();
            for (o, v) in out.iter_mut().zip(t.share) {
                *o += t.people * v / s;
            }
        }
        for v in &mut out {
            *v /= total;
        }
        Some(out)
    }

    /// The mixture at `(x_km, y_km)`: towns in reach, weighted by people times
    /// a smooth kernel that is 1 at the town and 0 at its reach. In claimed land
    /// ([`Self::with_claim`]) the towns around it fill in what their reach leaves
    /// (see [`Self::fill_at`]), so every claimed land cell has an answer. `None`
    /// when nothing answers.
    pub fn mix_at(&self, x_km: f64, y_km: f64) -> Option<Mix> {
        let near = self.kernel_mix(x_km, y_km);
        if !self.claim.as_ref().is_some_and(|c| c.has(x_km, y_km)) {
            return near;
        }
        let Some((fill, d_near)) = self.fill_at(x_km, y_km) else { return near };
        let fc = FILL_FLOOR + (1.0 - FILL_FLOOR) * (1.0 - smoothstep(0.0, 1.0, d_near / FILL_FALL_KM));
        Some(match near {
            None => Mix { shares: fill, coverage: fc },
            Some(m) => {
                let mut shares = [0.0; N];
                for ((o, a), b) in shares.iter_mut().zip(m.shares).zip(fill) {
                    *o = m.coverage * a + (1.0 - m.coverage) * b;
                }
                Mix { shares, coverage: m.coverage.max(fc) }
            }
        })
    }

    /// The towns in reach only (the part of [`Self::mix_at`] that is not claimed-land fill).
    fn kernel_mix(&self, x_km: f64, y_km: f64) -> Option<Mix> {
        let (bx, by) = self.grid.bucket_of(x_km, y_km);
        let mut acc = [0.0f64; N];
        let (mut sw, mut sk) = (0.0f64, 0.0f64);
        self.grid.visit(bx, by, 1, |j| {
            let t = &self.towns[j as usize];
            let r = self.reach[j as usize];
            let d2 = dist2(x_km, y_km, t.x_km, t.y_km, self.width_km, self.wrap);
            let u = d2 / (r * r);
            if u < 1.0 {
                let k = (1.0 - u) * (1.0 - u);
                let w = t.people * k;
                let total: f64 = t.share.iter().sum();
                for (a, v) in acc.iter_mut().zip(t.share) {
                    *a += w * v / total;
                }
                sw += w;
                sk += k;
            }
        });
        if sw <= 0.0 {
            return None;
        }
        for v in &mut acc {
            *v /= sw;
        }
        Some(Mix { shares: acc, coverage: sk.min(1.0) })
    }

    /// The faiths of the [`FILL_TOWNS`] towns nearest a point, weighted by `people / (distance + FILL_D0_KM)^2`,
    /// with the distance to the nearest. `None` with no town at all.
    fn fill_at(&self, x_km: f64, y_km: f64) -> Option<([f64; N], f64)> {
        let (bx, by) = self.grid.bucket_of(x_km, y_km);
        let min_dim = self.grid.bw.min(self.grid.bh);
        let r_max = self.grid.nx.max(self.grid.ny) as i64;
        let mut found: Vec<(f64, u32)> = Vec::with_capacity(32);
        let mut r = 1i64;
        loop {
            found.clear();
            self.grid.visit(bx, by, r, |j| {
                let t = &self.towns[j as usize];
                found.push((dist2(x_km, y_km, t.x_km, t.y_km, self.width_km, self.wrap), j));
            });
            found.sort_by(|a, b| a.0.partial_cmp(&b.0).unwrap_or(std::cmp::Ordering::Equal));
            // Everything outside the square is at least `r * min_dim` away (the point sits inside its bucket).
            let enough = found.len() >= FILL_TOWNS && found[FILL_TOWNS - 1].0.sqrt() <= r as f64 * min_dim;
            if enough || r >= r_max {
                break;
            }
            r += 1;
        }
        found.truncate(FILL_TOWNS);
        let d_near = found.first()?.0.sqrt();
        let mut acc = [0.0f64; N];
        let mut sw = 0.0;
        for &(d2, j) in &found {
            let t = &self.towns[j as usize];
            let d = d2.sqrt() + FILL_D0_KM;
            let w = t.people / (d * d);
            let total: f64 = t.share.iter().sum();
            for (a, v) in acc.iter_mut().zip(t.share) {
                *a += w * v / total;
            }
            sw += w;
        }
        for v in &mut acc {
            *v /= sw;
        }
        Some((acc, d_near))
    }
}

/// A town of a nation that holds a custom religion: when the town's leading faith is the custom religion's base, all
/// of that share moves to the custom religion's own slot (`CIV_RELIGION_COUNT + slot`), so the layer names the
/// custom religion. What this cannot tell apart: a follower of the base faith from another nation in the same town,
/// and two nations that hold different custom religions on one base (each town goes by its own nation). Returns
/// whether it moved.
pub fn custom_remap(share: &mut [f64; N], base: usize, slot: usize) -> bool {
    if base >= CIV_RELIGION_COUNT || slot >= MAX_CUSTOM {
        return false;
    }
    let mut lead = 0;
    for i in 1..CIV_RELIGION_COUNT {
        if share[i] > share[lead] {
            lead = i;
        }
    }
    if lead != base || share[base] <= 0.0 {
        return false;
    }
    share[CIV_RELIGION_COUNT + slot] = share[base];
    share[base] = 0.0;
    true
}

/// How many lattice nodes the map gets, `(w, h)`: a function of the map's size
/// in km alone, so the picture is the same on every grid size.
pub fn lattice_size(width_km: f64, height_km: f64) -> (usize, usize) {
    let step = LATTICE_MIN_KM.max((width_km * height_km / LATTICE_MAX_NODES).sqrt());
    (((width_km / step).round() as usize).max(1), ((height_km / step).round() as usize).max(1))
}

/// The answer at one lattice node.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Node {
    /// Leading religion.
    pub lead: u8,
    /// Its share.
    pub lead_share: f32,
    /// Second religion, `None` when nothing else is held.
    pub second: Option<u8>,
    /// Its share (0 with no second).
    pub second_share: f32,
    /// See [`Mix::coverage`].
    pub coverage: f32,
}

/// The mixture sampled on a regular lattice over the whole map. A node with no
/// town in reach is `None`.
pub struct Lattice {
    /// Nodes across.
    pub w: usize,
    /// Nodes down.
    pub h: usize,
    /// Row-major.
    pub nodes: Vec<Option<Node>>,
}

impl Lattice {
    /// Evaluates every node, rows in parallel. Node `(i, j)` sits at
    /// `((i + 0.5) * width / w, (j + 0.5) * height / h)` km: the centre of its
    /// texel, so a linearly filtered texture of it lines up with the map.
    pub fn build(model: &Model) -> Lattice {
        let (w, h) = lattice_size(model.width_km, model.height_km);
        let mut nodes: Vec<Option<Node>> = vec![None; w * h];
        nodes.par_chunks_mut(w).enumerate().for_each(|(j, row)| {
            let y = (j as f64 + 0.5) * model.height_km / h as f64;
            for (i, out) in row.iter_mut().enumerate() {
                let x = (i as f64 + 0.5) * model.width_km / w as f64;
                *out = model.mix_at(x, y).map(|m| {
                    let (lead, ls) = m.lead();
                    let second = m.second();
                    Node {
                        lead: lead as u8,
                        lead_share: ls as f32,
                        second: second.map(|s| s.0 as u8),
                        second_share: second.map_or(0.0, |s| s.1 as f32),
                        coverage: m.coverage as f32,
                    }
                });
            }
        });
        Lattice { w, h, nodes }
    }
}

/// The lattice plus the land mask: what is drawn where.
pub struct ReligionField {
    /// The sampled mixture.
    pub lattice: Lattice,
    /// Grid width, cells.
    pub gw: usize,
    /// Grid height, cells.
    pub gh: usize,
    /// `true` where the cell is land (not sea, not lake).
    pub land: Vec<bool>,
}

impl ReligionField {
    /// The picture's answer for a grid cell: `None` on water and where no town
    /// reaches; otherwise the nearest node's leader with the bilinear coverage.
    pub fn at_cell(&self, cx: usize, cy: usize) -> Option<Node> {
        if cx >= self.gw || cy >= self.gh || !self.land[cy * self.gw + cx] {
            return None;
        }
        let (w, h) = (self.lattice.w, self.lattice.h);
        let fx = (cx as f64 + 0.5) / self.gw as f64 * w as f64 - 0.5;
        let fy = (cy as f64 + 0.5) / self.gh as f64 * h as f64 - 0.5;
        let near = |a: f64, n: usize| (a.round().max(0.0) as usize).min(n - 1);
        let mut node = (*self.lattice.nodes.get(near(fy, h) * w + near(fx, w))?)?;
        let (x0, y0) = (fx.floor(), fy.floor());
        let (tx, ty) = (fx - x0, fy - y0);
        let at = |x: f64, y: f64| {
            let (x, y) = ((x.max(0.0) as usize).min(w - 1), (y.max(0.0) as usize).min(h - 1));
            self.lattice.nodes[y * w + x].map_or(0.0, |n| n.coverage as f64)
        };
        let c = at(x0, y0) * (1.0 - tx) * (1.0 - ty) + at(x0 + 1.0, y0) * tx * (1.0 - ty) + at(x0, y0 + 1.0) * (1.0 - tx) * ty + at(x0 + 1.0, y0 + 1.0) * tx * ty;
        node.coverage = c as f32;
        Some(node)
    }
}

/// Opacity of the wash for a leader's share: pale where the leader is weak,
/// strong where nearly everyone follows it. Linear between [`SHARE_PALE`] and
/// [`SHARE_FULL`].
pub fn wash_alpha(lead_share: f64) -> f64 {
    let t = ((lead_share - SHARE_PALE) / (SHARE_FULL - SHARE_PALE)).clamp(0.0, 1.0);
    ALPHA_MIN + (ALPHA_MAX - ALPHA_MIN) * t
}

/// How much of the hatch in the second religion's colour to draw, 0 to 1: full
/// where the leader holds under [`HATCH_FULL`], none above [`HATCH_NONE`], and
/// none without a second religion.
pub fn hatch_strength(lead_share: f64, has_second: bool) -> f64 {
    if has_second { 1.0 - smoothstep(HATCH_FULL, HATCH_NONE, lead_share) } else { 0.0 }
}

/// A node as the two lattice pixels the shader reads, premultiplied so that
/// linear filtering across the edge of the covered land blends colour and
/// opacity together and leaves no dark fringe: pixel 1 is the leader's colour
/// times `a`, with `a = coverage * wash_alpha` in the alpha byte; pixel 2 is
/// the second religion's colour times `h`, `h = coverage * hatch_strength`
/// in the alpha byte. `palette` is the shell's colours in `CIV_RELIGIONS`
/// order (the single palette, `CivilizationWorkspace._religion_color`).
/// A node with nothing is all zero.
pub fn encode_node(node: Option<&Node>, palette: &[[f32; 3]]) -> ([u8; 4], [u8; 4]) {
    let Some(n) = node else { return ([0; 4], [0; 4]) };
    let col = |r: u8| palette.get(r as usize).copied().unwrap_or([0.5; 3]);
    let a = n.coverage as f64 * wash_alpha(n.lead_share as f64);
    let h = n.coverage as f64 * hatch_strength(n.lead_share as f64, n.second.is_some());
    let px = |c: [f32; 3], k: f64| {
        [
            cartalith_jsmath::u8_clamped((c[0] as f64 * k * 255.0).round()),
            cartalith_jsmath::u8_clamped((c[1] as f64 * k * 255.0).round()),
            cartalith_jsmath::u8_clamped((c[2] as f64 * k * 255.0).round()),
            cartalith_jsmath::u8_clamped((k * 255.0).round()),
        ]
    };
    (px(col(n.lead), a), px(n.second.map_or([0.0; 3], col), h))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn town(x: f64, y: f64, people: f64, faith: usize) -> Town {
        let mut share = [0.0; N];
        share[faith] = 1.0;
        Town { x_km: x, y_km: y, people, share }
    }

    fn mixed(x: f64, y: f64, people: f64, a: usize, pa: f64, b: usize) -> Town {
        let mut share = [0.0; N];
        share[a] = pa;
        share[b] = 1.0 - pa;
        Town { x_km: x, y_km: y, people, share }
    }

    /// Protects: a point at a lone town is that town's religion, with the town's own share.
    #[test]
    fn a_town_colours_its_own_surroundings() {
        let m = Model::build(vec![town(100.0, 100.0, 500.0, 3)], 400.0, 400.0, false);
        let mix = m.mix_at(100.0, 100.0).unwrap();
        assert_eq!(mix.lead(), (3, 1.0));
        assert_eq!(mix.second(), None);
        assert!((mix.coverage - 1.0).abs() < 1e-12);
    }

    /// Protects: empty land far from everyone stays uncoloured, at the reach and beyond.
    #[test]
    fn land_beyond_every_reach_is_uncovered() {
        let m = Model::build(vec![town(100.0, 100.0, 500.0, 3)], 800.0, 800.0, false);
        // A lone town has the largest reach.
        assert!(m.mix_at(100.0 + REACH_MAX_KM - 1.0, 100.0).is_some());
        assert!(m.mix_at(100.0 + REACH_MAX_KM + 1.0, 100.0).is_none());
    }

    /// Protects: weight by people, so a city outvotes a village between them.
    #[test]
    fn people_weigh_more_than_towns() {
        let m = Model::build(vec![town(100.0, 100.0, 90_000.0, 2), town(160.0, 100.0, 1_000.0, 5)], 400.0, 400.0, false);
        let mid = m.mix_at(130.0, 100.0).unwrap();
        assert_eq!(mid.lead().0, 2);
        assert!(mid.lead().1 > 0.9, "{:?}", mid.lead());
        assert_eq!(mid.second().unwrap().0, 5);
    }

    /// Protects: the same weight at equal people falls with distance (the nearer town leads).
    #[test]
    fn the_nearer_town_leads_at_equal_people() {
        let m = Model::build(vec![town(100.0, 100.0, 1_000.0, 2), town(170.0, 100.0, 1_000.0, 5)], 400.0, 400.0, false);
        assert_eq!(m.mix_at(120.0, 100.0).unwrap().lead().0, 2);
        assert_eq!(m.mix_at(150.0, 100.0).unwrap().lead().0, 5);
    }

    /// Protects: "no religion" is an answer with its own index, and it can lead.
    #[test]
    fn no_religion_is_an_answer_not_a_gap() {
        let m = Model::build(vec![town(100.0, 100.0, 500.0, crate::belief::RELIGION_NONE)], 400.0, 400.0, false);
        let mix = m.mix_at(110.0, 100.0).unwrap();
        assert_eq!(mix.lead(), (0, 1.0));
    }

    /// Protects: a tie goes to the lower index, as `plurality` does, and `none` is not skipped.
    #[test]
    fn a_tie_goes_to_the_lower_index() {
        let m = Model::build(vec![mixed(100.0, 100.0, 500.0, 4, 0.5, 0)], 400.0, 400.0, false);
        assert_eq!(m.mix_at(100.0, 100.0).unwrap().lead().0, 0);
        assert_eq!(m.mix_at(100.0, 100.0).unwrap().second().unwrap().0, 4);
    }

    /// Protects: zero-people towns (the add-on villages) carry no weight and cannot cover a point.
    #[test]
    fn a_town_of_no_people_covers_nothing() {
        let m = Model::build(vec![town(100.0, 100.0, 0.0, 3)], 400.0, 400.0, false);
        assert!(m.mix_at(100.0, 100.0).is_none());
        assert!(m.people_shares().is_none());
        let both = Model::build(vec![town(100.0, 100.0, 0.0, 3), town(105.0, 100.0, 10.0, 6)], 400.0, 400.0, false);
        assert_eq!(both.mix_at(100.0, 100.0).unwrap().lead(), (6, 1.0));
    }

    /// Protects: a town with no people is not a neighbour either: it must not shorten the reach of the town next to it.
    #[test]
    fn a_town_of_no_people_is_not_a_neighbour() {
        let m = Model::build(vec![town(100.0, 100.0, 0.0, 3), town(160.0, 100.0, 50.0, 6)], 800.0, 800.0, false);
        assert_eq!(m.reaches(), &[REACH_MAX_KM]);
        assert!(m.mix_at(160.0 + 120.0, 100.0).is_some());
    }

    /// Protects: coverage fades from 1 at the town to 0 at its reach (a biweight kernel), so the wash thins out, never stops at a ring.
    #[test]
    fn coverage_fades_towards_the_reach() {
        let m = Model::build(vec![town(200.0, 200.0, 50.0, 3)], 800.0, 800.0, false);
        let half = REACH_MAX_KM / 2.0;
        let c = m.mix_at(200.0 + half, 200.0).unwrap().coverage;
        assert!((c - 0.5625).abs() < 1e-9, "{c}");
        assert!(m.mix_at(200.0 + REACH_MAX_KM - 0.1, 200.0).unwrap().coverage < 0.001);
    }

    /// Protects: on a whole planet two towns either side of the date line are neighbours, and reach crosses it.
    #[test]
    fn a_planet_wraps_in_x_and_a_flat_map_does_not() {
        let towns = vec![town(10.0, 100.0, 500.0, 2), town(790.0, 100.0, 500.0, 5)];
        let globe = Model::build(towns.clone(), 800.0, 400.0, true);
        let flat = Model::build(towns, 800.0, 400.0, false);
        // 20 km apart across the seam: reach 30 km each (1.5 x 20).
        assert!((globe.reaches()[0] - 30.0).abs() < 1e-9);
        assert!((flat.reaches()[0] - REACH_MAX_KM).abs() < 1e-9);
        let m = globe.mix_at(0.0, 100.0).unwrap();
        assert!(m.second().is_some(), "both towns reach the seam");
        assert!(flat.mix_at(795.0, 100.0).unwrap().second().is_none());
    }

    /// Protects: reach is nearest-neighbour times the factor, kept between the floor and the ceiling.
    #[test]
    fn reach_follows_the_nearest_neighbour_within_its_bounds() {
        let m = Model::build(
            vec![town(100.0, 100.0, 5.0, 1), town(160.0, 100.0, 5.0, 1), town(100.0, 107.0, 5.0, 1), town(700.0, 700.0, 5.0, 1)],
            800.0,
            800.0,
            false,
        );
        let r = m.reaches();
        assert!((r[0] - REACH_MIN_KM).abs() < 1e-9, "7 km neighbour: floor, {}", r[0]);
        assert!((r[1] - 90.0).abs() < 1e-9, "60 km neighbour: 1.5 x 60, {}", r[1]);
        assert!((r[3] - REACH_MAX_KM).abs() < 1e-9, "a lone outpost gets the ceiling");
    }

    /// Protects: the people's shares add to 1 and are weighted by population.
    #[test]
    fn the_legend_shares_are_people_not_towns() {
        let m = Model::build(vec![town(100.0, 100.0, 300.0, 2), town(300.0, 300.0, 100.0, 5)], 400.0, 400.0, false);
        let s = m.people_shares().unwrap();
        assert!((s[2] - 0.75).abs() < 1e-12 && (s[5] - 0.25).abs() < 1e-12);
        assert!((s.iter().sum::<f64>() - 1.0).abs() < 1e-12);
    }

    /// Protects: the lattice depends on the map's km size alone (same picture on every grid size) and stays under its node cap.
    #[test]
    fn the_lattice_size_is_a_function_of_kilometres() {
        assert_eq!(lattice_size(800.0, 520.0), (200, 130));
        let (w, h) = lattice_size(12_000.0, 7_800.0);
        assert!((w * h) as f64 <= LATTICE_MAX_NODES * 1.02, "{}", w * h);
        assert_eq!(lattice_size(12_000.0, 7_800.0), (w, h));
    }

    /// Protects: the field never colours water or uncovered land, and answers on covered land.
    #[test]
    fn the_sea_is_never_coloured() {
        let m = Model::build(vec![town(40.0, 40.0, 500.0, 3)], 80.0, 80.0, false);
        let lattice = Lattice::build(&m);
        let (gw, gh) = (20, 20);
        let mut land = vec![true; gw * gh];
        land[5 * gw + 5] = false;
        let f = ReligionField { lattice, gw, gh, land };
        assert!(f.at_cell(5, 5).is_none(), "water cell inside the reach");
        let n = f.at_cell(10, 10).unwrap();
        assert_eq!(n.lead, 3);
        assert!(n.coverage > 0.9);
        assert!(f.at_cell(99, 99).is_none());
    }

    /// Protects: the picture is the same at two grid sizes for the same kilometres (the cell reads the same religion).
    #[test]
    fn the_same_world_reads_the_same_on_two_grids() {
        let towns = vec![town(150.0, 150.0, 800.0, 2), town(250.0, 150.0, 800.0, 6)];
        let m = Model::build(towns, 400.0, 300.0, false);
        let lat = |gw: usize, gh: usize| ReligionField { lattice: Lattice::build(&m), gw, gh, land: vec![true; gw * gh] };
        let (a, b) = (lat(100, 75), lat(400, 300));
        // km (160, 150): cell (40, 37) of 100 wide, cell (160, 150) of 400.
        assert_eq!(a.at_cell(40, 37).unwrap().lead, b.at_cell(160, 150).unwrap().lead);
    }

    /// Protects: opacity rises with the leader's share between the two named ends and no further.
    #[test]
    fn opacity_follows_dominance() {
        assert!((wash_alpha(0.1) - ALPHA_MIN).abs() < 1e-12);
        assert!((wash_alpha(1.0) - ALPHA_MAX).abs() < 1e-12);
        let mid = wash_alpha(0.625);
        assert!((mid - 0.44).abs() < 1e-9, "{mid}");
        assert!(wash_alpha(0.5) < wash_alpha(0.8));
    }

    /// Protects: the hatch is full under 55 %, absent over 65 %, and absent with no second religion.
    #[test]
    fn the_hatch_marks_mixed_land_only() {
        assert_eq!(hatch_strength(0.50, true), 1.0);
        assert_eq!(hatch_strength(0.70, true), 0.0);
        assert!((hatch_strength(0.60, true) - 0.5).abs() < 1e-9);
        assert_eq!(hatch_strength(0.40, false), 0.0);
    }

    /// Protects: the two lattice pixels carry the palette colours premultiplied, and an empty node is all zero.
    #[test]
    fn a_node_encodes_premultiplied() {
        let pal = [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]];
        let n = Node { lead: 1, lead_share: 1.0, second: Some(2), second_share: 0.0, coverage: 1.0 };
        let (a, b) = encode_node(Some(&n), &pal);
        assert_eq!(a, [184, 0, 0, 184]); // 0.72 * 255 = 183.6
        assert_eq!(b, [0, 0, 0, 0]); // share 1.0: no hatch
        let weak = Node { lead_share: 0.4, ..n };
        let (_, b) = encode_node(Some(&weak), &pal);
        assert_eq!(b, [0, 255, 0, 255]);
        assert_eq!(encode_node(None, &pal), ([0; 4], [0; 4]));
    }

    /// Protects: the key moves with each input the picture depends on, and a town's cell becomes km at the cell's centre.
    #[test]
    fn the_key_follows_the_picture() {
        let t = |p: u32| Town::at_cell(5, 0, p, [1.0; N], 2.0);
        assert_eq!((t(1).x_km, t(1).y_km), (11.0, 1.0));
        let k = picture_key(10, 10, 100.0, false, 70, 0, 0, &[t(7)]);
        assert_eq!(k, picture_key(10, 10, 100.0, false, 70, 0, 0, &[t(7)]));
        assert_ne!(k, picture_key(11, 10, 100.0, false, 70, 0, 0, &[t(7)]), "grid");
        assert_ne!(k, picture_key(10, 11, 100.0, false, 70, 0, 0, &[t(7)]), "grid height");
        assert_ne!(k, picture_key(10, 10, 101.0, false, 70, 0, 0, &[t(7)]), "size");
        assert_ne!(k, picture_key(10, 10, 100.0, true, 70, 0, 0, &[t(7)]), "planet");
        assert_ne!(k, picture_key(10, 10, 100.0, false, 71, 0, 0, &[t(7)]), "land");
        assert_ne!(k, picture_key(10, 10, 100.0, false, 70, 0, 0, &[t(8)]), "people");
        let mut moved = t(7);
        moved.share[3] = 0.5;
        assert_ne!(k, picture_key(10, 10, 100.0, false, 70, 0, 0, &[moved]), "a share");
        assert_ne!(k, picture_key(10, 10, 100.0, false, 70, 1, 0, &[t(7)]), "claimed land");
        assert_ne!(k, picture_key(10, 10, 100.0, false, 70, 0, 1, &[t(7)]), "a custom religion's name or colour");
    }

    fn claim_all(gw: usize, gh: usize, cell_km: f64) -> Claim {
        Claim { gw, gh, cell_km, mask: vec![true; gw * gh] }
    }

    /// Protects: inside claimed land every cell has an answer far past the towns' reach, with a strength that falls
    /// to about a third; outside claimed land the old rule (no answer past the reach) is kept.
    #[test]
    fn claimed_land_is_filled_past_the_reach_and_unclaimed_land_is_not() {
        let towns = vec![town(100.0, 100.0, 500.0, 3)];
        let open = Model::build(towns.clone(), 2000.0, 400.0, false);
        let claimed = Model::build(towns.clone(), 2000.0, 400.0, false).with_claim(claim_all(100, 20, 20.0));
        let far = 100.0 + 1500.0;
        assert!(open.mix_at(far, 100.0).is_none(), "no claim, no answer");
        let m = claimed.mix_at(far, 100.0).unwrap();
        assert_eq!(m.lead(), (3, 1.0));
        assert!((m.coverage - 0.34).abs() < 1e-9, "far fill is about a third: {}", m.coverage);
        // Close to the town the claim changes nothing: the kernel part is whole.
        let near = claimed.mix_at(100.0, 100.0).unwrap();
        assert!((near.coverage - 1.0).abs() < 1e-9);
        // A half-claimed map: the unclaimed half stays empty.
        let mut mask = vec![false; 100 * 20];
        for y in 0..20 {
            for x in 0..50 {
                mask[y * 100 + x] = true;
            }
        }
        let half = Model::build(towns, 2000.0, 400.0, false).with_claim(Claim { gw: 100, gh: 20, cell_km: 20.0, mask });
        assert!(half.mix_at(900.0, 100.0).is_some());
        assert!(half.mix_at(1500.0, 100.0).is_none());
    }

    /// Protects: in claimed land the nearest and the largest town count most, and the two blend with no jump at the reach.
    #[test]
    fn the_fill_follows_the_nearest_and_largest_and_is_continuous() {
        let towns = vec![town(100.0, 100.0, 100.0, 2), town(1900.0, 100.0, 100.0, 5)];
        let m = Model::build(towns, 2000.0, 400.0, false).with_claim(claim_all(100, 20, 20.0));
        assert_eq!(m.mix_at(600.0, 100.0).unwrap().lead().0, 2, "nearer the first");
        assert_eq!(m.mix_at(1400.0, 100.0).unwrap().lead().0, 5, "nearer the second");
        let big = vec![town(100.0, 100.0, 100_000.0, 2), town(1900.0, 100.0, 100.0, 5)];
        let mb = Model::build(big, 2000.0, 400.0, false).with_claim(claim_all(100, 20, 20.0));
        assert_eq!(mb.mix_at(1000.0, 100.0).unwrap().lead().0, 2, "the largest counts most at the middle");
        // Walk across the first town's reach: neither the strength nor the lead share jumps.
        let r = m.reaches()[0];
        let (a, b) = (m.mix_at(100.0 + r - 0.5, 100.0).unwrap(), m.mix_at(100.0 + r + 0.5, 100.0).unwrap());
        assert!((a.coverage - b.coverage).abs() < 0.05, "{} {}", a.coverage, b.coverage);
        assert!((a.lead().1 - b.lead().1).abs() < 0.05);
    }

    /// Protects: a custom religion is its own slot where its nation's town leads with the base, and not otherwise.
    #[test]
    fn a_custom_religion_takes_the_towns_base_share_only_where_the_base_leads() {
        let mut sh = [0.0; N];
        sh[4] = 0.7;
        sh[2] = 0.3;
        assert!(custom_remap(&mut sh, 4, 1));
        assert_eq!((sh[4], sh[CIV_RELIGION_COUNT + 1], sh[2]), (0.0, 0.7, 0.3));
        let mut other = [0.0; N];
        other[2] = 0.7;
        other[4] = 0.3;
        assert!(!custom_remap(&mut other, 4, 1), "the base is not the leader");
        assert_eq!(other[4], 0.3);
        assert!(!custom_remap(&mut [0.0; N], 4, MAX_CUSTOM), "no slot");
    }

    /// Protects: the claimed-land strength falls with the distance to the nearest town (literal values: 200 km
    /// gives 0.34 + 0.66 * (1 - smoothstep(2/3)) = 0.511), the nearest of many towns sets it, the people weight
    /// favours the larger of two equally near towns, and the fill blends in with the kernel's own mix.
    #[test]
    fn the_fill_strength_weight_and_blend_are_as_written() {
        // Eight towns 100 km apart along a line, alternating faiths 2 and 5; the last (x = 800) is faith 5.
        let line: Vec<Town> = (0..8).map(|i| town(100.0 + 100.0 * i as f64, 100.0, 100.0, if i % 2 == 0 { 2 } else { 5 })).collect();
        let m = Model::build(line, 2000.0, 400.0, false).with_claim(claim_all(100, 20, 20.0));
        let far = m.mix_at(800.0 + 200.0, 100.0).unwrap(); // 200 km past the last town, outside its 150 km reach
        assert!((far.coverage - 0.511).abs() < 0.01, "{}", far.coverage);
        assert_eq!(far.lead().0, 5);
        // Two equally near towns, the bigger one wins the fill.
        let two = vec![town(500.0, 100.0, 100.0, 2), town(1500.0, 100.0, 900.0, 5)];
        let m2 = Model::build(two, 2000.0, 400.0, false).with_claim(claim_all(100, 20, 20.0));
        assert_eq!(m2.mix_at(1000.0, 100.0).unwrap().lead().0, 5, "people weigh in");
        // Where the kernel covers about half, the fill brings in the faith of a far town too.
        let m3 = Model::build(vec![town(100.0, 100.0, 100.0, 2), town(1900.0, 100.0, 100.0, 5)], 2000.0, 400.0, false).with_claim(claim_all(100, 20, 20.0));
        let mid = m3.mix_at(100.0 + 0.541 * m3.reaches()[0], 100.0).unwrap();
        assert_eq!(mid.lead().0, 2);
        assert!(mid.shares[5] > 0.0, "a share from the fill");
    }
}
