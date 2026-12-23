//! **Ruling HS (owner, 2026-11-23): where a coastal or floodplain town's market stands.**
//! `COASTAL_SETBACK_RESEARCH.md` sections 3.2 to 3.4, built from CS-1 on.
//!
//! - **Coast** (`urban_coastal_setback`): a town whose box holds sea has its market at the water
//!   ([`COAST_FRONT_M`] from the sea), unless that point has a hazard reason (storm surge on an exposed shore, a
//!   cliff edge, marsh or flood ground). Then the market stands on the nearest reason-free ground no more than
//!   [`COAST_CAP_M`] from the sea; with none, it stays at the water and the town records "no safe ground in
//!   reach". The quay stays at the water (`crate::water::build_harbour` lays it at the shore, wherever the market
//!   went; since Ruling IZ item 2 only within [`HARBOUR_WALK_M`] of it) and a
//!   harbour street joins the two (`crate::generate::harbour_street`).
//! - **River** (`urban_floodplain_setback`): the bank default of Rulings HG, HM and HN stands. A river town's
//!   market moves only where it stands on floodplain (its grid cell flagged, and under [`H_FLOOD_M`] above its
//!   channel by the in-box heights): straight away from the river, on its own bank, to the first ground at least
//!   [`H_FLOOD_M`] above the channel and not wetland, within [`RIVER_CAP_M`] (section 3.4's terrace walk). With
//!   none in reach the market stays and the town records "no terrace in reach".
//! - **Coarse grids** ([`SetbackCtx::fine`] false): the per-cell fields are one value over the whole box, so they
//!   cannot say where to move. The coast has **no reading** there ([`coast_no_reading`]; Inspect says so) and no
//!   coastal market moves. A floodplain river town records "no terrace in reach" without a walk, unless
//!   [`SetbackCtx::coarse_walk`] (`urban_coarse_terrace`, owner Ruling IX point 3, 2026-12-06) lets the terrace
//!   walk run on the in-box heights: then it moves where the walk finds a terrace and records "no terrace in
//!   reach" where it does not.
//!
//! - **The landing** (`urban_landing`, CS-3 under Ruling IX): [`Landing`] is where a town's path from its market
//!   reaches the water and the walk there ([`walk_minutes`]); a coastal-rule town with no harbour works also gets
//!   a hard there ([`lay_hard`]). Details and a report only: no market, street or house moves.
//! - **Harbour works within reach** (`urban_harbour_reach`, Ruling IZ item 2): a sea or lake quay is laid only
//!   where the harbour point is within [`HARBOUR_WALK_M`] of the market ([`harbour_in_reach`]); past it the town
//!   has no harbour works (`crate::water::INVALID_OUT_OF_REACH`). No market moves; a river port is not asked.
//! - **River towns by the sea, and far river ports** (Ruling JA, owner 2026-12-06): with `urban_sea_quay`
//!   ([`SetbackCtx::sea_quay`]) a river-through town whose box holds sea and whose river port was built also gets a
//!   sea quay at the raster's sea, beside its river port and within [`HARBOUR_WALK_M`] of its market or its own
//!   radius where larger ([`sea_quay`]); with `urban_port_near_market` ([`SetbackCtx::port_near_market`]) a small river town's port
//!   that stands past [`HARBOUR_WALK_M`] from its market is moved to the river point nearest the market, on the
//!   market's bank ([`port_near_market`]). No market moves.
//! - **A market moved afterwards** (CS-5): [`moved_record`] keeps the coastal record true where the layout's own
//!   market rule moved the market off the coastal rule's point.
//!
//! The host (`cartalith_civ::setback`) reads the world's fields and hands the hazard reasons over as a raster on
//! the town's own 22 m water raster ([`SetbackCtx`]). This module only chooses points. **No reason means no
//! record**: a town whose market came to the water has no [`Setback`] at all, never one of 0 m (`MISTAKES.md`).
//!
//! Must never move a market onto water, across its river, or farther than its cap; and must never act without a
//! [`SetbackCtx`] (`None` is the layout before the ruling, by control flow).

use cartalith_jsmath::js_exp;
use crate::geom::{Vec2, dist_pt_seg};

/// Hazard bit: storm surge (low ground near an exposed sea).
pub const SURGE: u8 = 1;
/// Hazard bit: within reach of a cliff top over the sea.
pub const CLIFF: u8 = 2;
/// Hazard bit: marsh or flood ground (the cell's wetland mask, or its flood field over the reference's line).
pub const MARSH: u8 = 4;
/// Cell flag: the grid cell is floodplain (landform class 6, or flood field over the line). Not a reason alone:
/// the river rule also asks the in-box heights.
pub const FLOODPLAIN: u8 = 8;
/// Cell flag: the grid cell is wetland. A terrace the river walk reaches must not be.
pub const WETLAND: u8 = 16;
/// Raster flag: the cell is sea (lakes excluded, research Q5).
pub const SEA: u8 = 32;
/// The three coast reasons together.
pub const COAST_REASONS: u8 = SURGE | CLIFF | MARSH;
/// Record flag, never a raster bit: the coastal rule's market was moved afterwards by the layout's own market rule
/// (the ring search that sets a market on dry ground a dry line joins to the host's roads), so it stands on its
/// roads' bank, not where the coastal rule put it ([`moved_record`]).
pub const ROADS_BANK: u8 = 64;

/// How far from the sea raster a coastal market with no reason stands, metres. **A labelled judgement**: the
/// engine's market-to-harbour distance (`crate::generate::HARBOUR_FRONT_M`, 100 m) less one raster cell's diagonal
/// (22 m x 1.414, 31 m, rounded down to 30). The host's raster calls a cell sea where the map draws sea at its
/// centre or any corner (Ruling HN), so the raster's sea edge stands up to a diagonal landward of the drawn shore:
/// CS-0 measured the markets `harbour_front_market` set 100 m from the raster at 103 to 128 m from the drawn sea
/// (`COASTAL_SETBACK_RESEARCH.md` section 7.2, class (d)). At 70 m the market is within 100 m of the drawn sea.
pub const COAST_FRONT_M: f64 = 70.0;
/// The coastal setback's cap, metres from the sea: `D_CAP_BOX` (research 3.2, Q2; owner Ruling HS "capped at
/// 600 m"). A judgement: about half the box's short side, so the quay and the core both stay in the box.
pub const COAST_CAP_M: f64 = 600.0;
/// The river setback's cap, metres the market may walk from where it stood: `D_CAP_RIVER` (research 3.4, Q2;
/// owner Ruling HS "up to 500 m"). Inside the box's 625 m half-height.
pub const RIVER_CAP_M: f64 = 500.0;
/// `H_FLOOD`, metres above the channel that count as above flood level (research 3.4: "at least 2 m", the floor of
/// the bankfull depth; CS-0 swept 2, 4 and 8 m and the walk found a terrace for 40, 39 and 35 of 51 towns at
/// 2 048). A labelled judgement at the research's floor.
pub const H_FLOOD_M: f64 = 2.0;
/// The river walk's step, metres: half the 22 m raster, so no raster cell is stepped over.
pub const WALK_STEP_M: f64 = 11.0;
/// **Ruling IZ item 2 (owner, 2026-12-06): "harbour works are laid only within walking reach of the town".** How
/// far from its market a town's harbour point may stand for a quay, back street and piers to be laid there, metres.
/// **A labelled judgement on the research's walking limits and a measurement**
/// (`COASTAL_SETBACK_RESEARCH.md` sections 3.2 and 9.10): the research's 30-minute walk (Marchetti, about 2.5 km on
/// the flat) is longer than a town's box and so can refuse nothing inside one; the limit that binds inside a box is
/// the owner's own 600 m ([`COAST_CAP_M`], Ruling HS: the farthest the coastal rule stands a market from its sea,
/// and Ruling IZ item 1's test of whether a sliver of sea is in reach of a town), 7 minutes on the flat at Tobler's
/// 5.04 km/h, inside the Lynton-Lynmouth and Schinoussa band (0.26 to 1.2 km) the research cites for a town and
/// its landing. Measured on seed 483920 at 2 048 x 1 311 the quarters the owner called detached stand 767 and
/// 849 m from their markets. Written as its own literal: a harbour's reach and the setback's cap are one distance
/// today by this judgement, not by construction.
pub const HARBOUR_WALK_M: f64 = 600.0;

/// **Ruling IZ item 2: whether a harbour point is within walking reach of the town**, the straight distance from
/// `market` to `harbour` (box metres) being no more than `reach` metres (the reach itself is in). Straight, not
/// walked: the works' own road to the market is laid straight (`crate::water::build_harbour`'s harbour road). Must
/// never be the test of whether a town is a port on the map (the harbour badge, ports and sea lanes read the box's
/// sea, `cartalith_civ::urban_adapter::um_box_has_sea`).
pub fn harbour_in_reach(market: Vec2, harbour: Vec2, reach: f64) -> bool {
    market.dist(harbour) <= reach
}

/// **Ruling JA item 2 (owner, 2026-12-06): the largest target population whose far river port is moved to the
/// market's own bank.** The ruling names river *hamlets*; this is the layout generator's own hamlet line, the
/// `pop_target < 600` that `crate::generate`'s amenity pass already uses (a hamlet has no church), so the two
/// agree on what a hamlet is. Measured on `main` before the change (`COASTAL_SETBACK_RESEARCH.md` section 9.11): of
/// the river ports over 600 m from their market, 21 of 22 on seed 483920 at 2 048 x 1 311 and 4 of 6 on the owner's
/// 532187 belong to towns under this line; the others, seed 483920's city #21 (port 722 m off, inside its streets)
/// and the owner's capitals #7 and #0 (861 and 732 m), are not asked, as Ruling IZ item 2's write-up said a town
/// stretched along its river has its port inside its streets.
pub const PORT_MOVE_MAX_POP: f64 = 600.0;

/// **Ruling JA item 2: a river port moved to the market's own bank.** Where a river site's port (`site.harbour`,
/// the reference's point a little downstream of the bridge) stands farther than [`HARBOUR_WALK_M`] from `market`,
/// the centreline vertex nearest the market, as a new [`crate::site::Harbour`]; `None` where the port is within
/// reach already, the site has no centreline of two points or no harbour point, or the nearest vertex is the port
/// itself. The quay is then laid on the market's side of the channel (`crate::water::HarbourOpts::market_bank`).
/// Must never be asked of a sea or lake harbour (Ruling IZ item 2 refuses those instead), and must never move a
/// market.
pub fn port_near_market(site: &crate::site::Site, market: Vec2) -> Option<crate::site::Harbour> {
    let pt = site.harbour.pt?;
    if site.river.len() < 2 || harbour_in_reach(market, pt, HARBOUR_WALK_M) {
        return None;
    }
    let (idx, near) = site.river.iter().enumerate().min_by(|a, b| a.1.dist(market).total_cmp(&b.1.dist(market)))?;
    (i64::try_from(idx).ok()? != site.harbour.idx).then_some(crate::site::Harbour { idx: idx as i64, pt: Some(*near) })
}

/// **Ruling JA item 1 (owner, 2026-12-06): a river town by the sea also gets a sea quay.** On a `riverthrough`
/// site (a river town whose box holds sea) on the map's real water whose river port was built (`port`), lays a
/// second harbour's works with `crate::water::build_harbour`'s own code (`crate::water::harbour_at`) on the sea's
/// shore: the shoreline of the raster's sea cells ([`SEA`], lakes excluded) as `crate::site::shore_from_mask`
/// traces a coastal town's, at the shore point nearest the river port among those within the town's reach of the
/// market, joined to the market by dry ground, on dry ground and no cliff, off the river's channel and the map's
/// drawn river strokes: [`HARBOUR_WALK_M`] (Ruling IZ item 2's walking reach, so a small town's sea quay is never a detached
/// quarter), or the town's own radius `max_rf` where that is larger (a city's streets run past 600 m from its
/// market; a labelled judgement, `COASTAL_SETBACK_RESEARCH.md` section 9.11). No mole and no defence (the
/// town's one defence is its river port's), its own draw stream (`"sea_harbour"`, so no other draw moves). `None`
/// where any of those is missing, or the shore is past the reach; the river port and the town's records stand
/// either way. Before Ruling JA the four badged harbours B-FK1 read over 54 m (seed 483920's #7 and #29, the
/// owner's 532187 #5 and #21) were such towns, their only works a river port 508 to 1 244 m from the drawn sea
/// (`COASTAL_SETBACK_RESEARCH.md` section 9.10). Must never move the market or the river port.
pub fn sea_quay(seed: u32, site: &crate::site::Site, sb: &SetbackCtx, anchors: &crate::routes::Anchors, g: &mut crate::graph::Graph, opts: &crate::water::HarbourOpts, port: &crate::water::HarbourWorks, max_rf: f64, strokes: &[(Vec2, Vec2, f64)]) -> Option<crate::water::HarbourWorks> {
    let reach = HARBOUR_WALK_M.max(max_rf);
    if site.kind != "riverthrough" || !site.uses_real_water || sb.bits.len() != sb.mw * sb.mh {
        return None;
    }
    // The sea, less its cells under a river: the map draws the open water of a river mouth as sea under the
    // river's stroke (seed 483920's #7: a "sea" quay laid on the river bank, 125 m from the drawn sea; the owner's
    // 532187 #5: one in its 385 m wide river, 538 m from it), so a cell whose centre is within the river's half
    // width plus a raster cell of its centreline, or under one of the map's drawn river strokes (`strokes`, the
    // host's `UmWater::strokes` with `civ.bank_sites`) plus half a cell, is the river's, not the sea's.
    let channel = site.river_w / 2.0 + sb.cell_m;
    let river_cell = |k: usize| {
        let c = Vec2::new((((k % sb.mw) as f64) + 0.5) * sb.cell_m, (((k / sb.mw) as f64) + 0.5) * sb.cell_m);
        site.river.windows(2).any(|w| dist_pt_seg(c, w[0], w[1]) <= channel)
            || strokes.iter().any(|&(a, b, w)| dist_pt_seg(c, a, b) <= w / 2.0 + sb.cell_m / 2.0)
    };
    let mask: Vec<u8> = sb.bits.iter().enumerate().map(|(k, &b)| u8::from(b & SEA != 0 && !river_cell(k))).collect();
    let shore = crate::site::shore_from_mask(&crate::site::WaterCtx { mask, mw: sb.mw, mh: sb.mh, cell_m: sb.cell_m, ..Default::default() })?;
    // A shore point the quay can stand at: dry ground (not the river the mask above left out), joined to the
    // market by dry ground (no water on the straight line between them, sampled every `WALK_STEP_M`, the last 30 m
    // at the quay excepted: a quay across the river from the town is a detached quarter, as Ruling IZ item 2's
    // were; the owner's 532187 #21 had one past its river's mouth), within the reach, and no cliff
    // (`build_harbour`'s own 0.5, so a cliff nearest the port does not refuse the sea quay a shore beside it).
    let joined = |q: Vec2| {
        let d = anchors.market.dist(q);
        let n = (d / WALK_STEP_M).ceil().max(1.0) as usize;
        (0..=n).map(|k| anchors.market.lerp(q, k as f64 / n as f64)).filter(|p| p.dist(q) > 30.0).all(|p| !site.is_water(p))
    };
    let (idx, pt) = shore
        .iter()
        .enumerate()
        .filter(|(_, q)| !site.is_water(**q) && harbour_in_reach(anchors.market, **q, reach) && site.slope(**q) <= 0.5 && joined(**q))
        .min_by(|a, b| a.1.dist(port.pt).total_cmp(&b.1.dist(port.pt)))?;
    let at = crate::water::HarbourAt { line: &shore, idx: idx as i64, pt: *pt, rk: false, coast: false };
    // The reach was asked above; `reach_m: None` so the body does not ask the market's 600 m of it again.
    let opts = crate::water::HarbourOpts { harbour_defence: Some("none".into()), market_bank: None, reach_m: None, ..opts.clone() };
    match crate::water::harbour_at(crate::rng::stream(seed, "sea_harbour"), site, &at, anchors, g, Some(&opts)) {
        crate::water::HarbourOutcome::Built(h) => Some(*h),
        _ => None,
    }
}

/// The hazard reasons over one town's box, on the town's own water raster (`crate::site::WaterCtx`'s `mw` by
/// `mh` cells of `cell_m`), from the host. Built by `cartalith_civ::setback::setback_ctx`.
#[derive(Debug, Clone, Default)]
pub struct SetbackCtx {
    /// `urban_coastal_setback`: the coastal rule may act (the host sets it only for a box that holds sea).
    pub coast: bool,
    /// `urban_floodplain_setback`: the river rule may act.
    pub river: bool,
    /// Whether the world's grid resolves a hazard inside the box (a 2 048-class grid). `false`: no coastal market
    /// moves, and a river market moves only with [`Self::coarse_walk`].
    pub fine: bool,
    /// `urban_coarse_terrace` (Ruling IX point 3): on a coarse grid the river rule's terrace walk runs on the
    /// in-box heights instead of answering "no terrace in reach" unwalked. Read only where [`Self::fine`] is false.
    pub coarse_walk: bool,
    /// `urban_landing` (CS-3, research 3.3): a town the coastal rule placed that has no quay gets a hard at its
    /// harbour street's water end ([`lay_hard`]), and every town with a landing reports it ([`Landing`]).
    pub landing: bool,
    /// `urban_harbour_reach` (Ruling IZ item 2): a sea or lake harbour's works are laid only where the harbour
    /// point is within [`HARBOUR_WALK_M`] of the market ([`harbour_in_reach`], `crate::water::build_harbour`).
    /// Off: the reference, which asks no distance.
    pub harbour_reach: bool,
    /// `urban_sea_quay` (Ruling JA item 1): a river-through town whose river port was built also gets a sea quay
    /// ([`sea_quay`]). Off: its only works are the river port.
    pub sea_quay: bool,
    /// `urban_port_near_market` (Ruling JA item 2): a river port of a town under [`PORT_MOVE_MAX_POP`] standing past
    /// [`HARBOUR_WALK_M`] from its market is moved to the market's own bank ([`port_near_market`]). Off: the
    /// reference's port, a little downstream of the bridge however far that is. With it, Ruling JD item 2: the moved
    /// port's quay stands at the map's drawn river edge where that is wider, or toward the market at a junction (Ruling
    /// JE (b)); and Ruling JE (a): any river port's quay stands at the drawn edge on the market's side where the map
    /// draws the river narrower than the town's line (`crate::water::drawn_edge`).
    pub port_near_market: bool,
    /// **Internal to `crate::generate`** (Ruling JH item 1): lay every river port's quay at the reference's inset,
    /// as with [`Self::port_near_market`] off, while the port itself still moves. Set only by the generator's
    /// quay-street guard for the layout it compares against; the host never sets it (`false`, the default).
    pub quay_at_reference: bool,
    pub mw: usize,
    pub mh: usize,
    pub cell_m: f64,
    /// Per raster cell: [`SURGE`], [`CLIFF`], [`MARSH`], [`FLOODPLAIN`], [`WETLAND`], [`SEA`].
    pub bits: Vec<u8>,
    /// Per raster cell: ground height above sea, metres (the bilinear of the world grid at the cell centre).
    pub ground_m: Vec<f32>,
    /// Per raster cell: distance from the cell centre to the nearest sea cell's edge, metres (0 on sea;
    /// `INFINITY` with no sea in the box, never a plausible distance).
    pub sea_m: Vec<f32>,
}

/// Which water a [`Setback`] is from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SetbackWater {
    Coast,
    River,
}

/// **A town the rule set back, or would have and could not.** Present only where a reason was found at the
/// market (no reason: no record).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Setback {
    pub water: SetbackWater,
    /// The reasons at the point the market would otherwise have stood ([`COAST_REASONS`] bits, or
    /// [`FLOODPLAIN`] on a river), and [`ROADS_BANK`] where a later market rule moved it ([`moved_record`]).
    pub reasons: u8,
    /// Where the market went and how far that is from its water, metres (with [`ROADS_BANK`]: where it stands and
    /// its distance from the raster's sea); `None` where no reason-free ground was
    /// in reach (coast: "no safe ground in reach"; river or a coarse grid: "no terrace in reach"), and the market
    /// stayed.
    pub to: Option<(Vec2, f64)>,
}

impl Setback {
    /// The record as a short phrase for Inspect and the census: the reasons and the outcome.
    pub fn describe(&self) -> String {
        let mut r: Vec<&str> = Vec::new();
        for (b, w) in [(SURGE, "storm surge"), (CLIFF, "cliff edge"), (MARSH, "marsh or flood"), (FLOODPLAIN, "floodplain"), (ROADS_BANK, "its roads' bank")] {
            if self.reasons & b != 0 {
                r.push(w);
            }
        }
        match (self.to, self.water) {
            (Some((_, m)), _) => format!("set back {m:.0} m ({})", r.join(", ")),
            (None, SetbackWater::Coast) => format!("no safe ground in reach ({})", r.join(", ")),
            (None, SetbackWater::River) => format!("no terrace in reach ({})", r.join(", ")),
        }
    }
}

impl SetbackCtx {
    /// The raster cell holding `p` (box metres), or `None` outside the raster or for a raster of the wrong size.
    pub fn cell(&self, p: Vec2) -> Option<usize> {
        if self.bits.len() != self.mw * self.mh || !(self.cell_m > 0.0) || p.x < 0.0 || p.y < 0.0 {
            return None;
        }
        let (i, j) = ((p.x / self.cell_m) as usize, (p.y / self.cell_m) as usize);
        (i < self.mw && j < self.mh).then_some(j * self.mw + i)
    }

    /// The centre of raster cell `k` (row-major), in box metres: the inverse of [`SetbackCtx::cell`] up to the half-cell. `k` must be below `mw * mh`.
    fn centre(&self, k: usize) -> Vec2 {
        Vec2::new(((k % self.mw) as f64 + 0.5) * self.cell_m, ((k / self.mw) as f64 + 0.5) * self.cell_m)
    }
}

/// The share of the layout-without-the-rule's housing a set-back layout must reach to be kept
/// (`crate::generate::generate`'s guard). On a fine grid the harbour front's own 0.9
/// (`crate::generate::HARBOUR_HOUSING_KEEP`, research 3.2). **On a coarse grid 1.0**: there the terrace walk reads
/// the bilinear of cells wider than the town's box, a slope and not a surveyed terrace, so a move is kept only where
/// it costs no housing. Measured 2026-12-06 on seed 483920 at 384 x 288 after `main`'s GF-9 worlds: at 0.9 the
/// walk took housed p10 from 95.0 to 92.3 % (research 3.7's bar allows 1 point); the figure at 1.0 is in
/// `COASTAL_SETBACK_RESEARCH.md` section 9.7. Owner Ruling HS: a coarse grid does not guess.
pub fn housing_keep(sc: &SetbackCtx) -> f64 {
    if sc.fine { crate::generate::HARBOUR_HOUSING_KEEP } else { COARSE_HOUSING_KEEP }
}

/// See [`housing_keep`]. **A labelled judgement**: no housing lost.
pub const COARSE_HOUSING_KEEP: f64 = 1.0;

/// **A coast this grid cannot read** (Ruling IX, 2026-12-06: *"treats a 384 coast as 'no reading', saying so"*):
/// the coastal switch is on and the town's box holds sea ([`SetbackCtx::coast`]), but the grid is coarse, so
/// [`coast_market`] does not act. The host shows it in Inspect; it is not a [`Setback`] record (nothing was found,
/// nothing moved).
pub fn coast_no_reading(sc: &SetbackCtx) -> bool {
    sc.coast && !sc.fine
}

/// **The coastal rule**: the market for a town whose box centre is `mc`, and its record. `None` where the rule
/// does not act (the switch off, a coarse grid, no sea in the raster): the caller then places the market as before.
///
/// `q0` is the point [`COAST_FRONT_M`] from the nearest sea cell (its square, ties to the first in row order) on
/// the line from `mc`, or `mc` itself where it is nearer. With no reason at `q0` the market is `q0` and there is
/// no record. Otherwise it is the reason-free land cell centre (`wet`, the site's water test, false; no [`COAST_REASONS`]
/// bit) at most [`COAST_CAP_M`] from the sea that is nearest `q0` (ties: the higher ground, the defensible-site
/// preference of research 3.2, then row order), recorded with its distance from the sea; with none, `q0` with
/// "no safe ground in reach".
///
/// Returns `(market, sea point the market faces, record)`; the sea point is for the harbour street.
pub fn coast_market(sc: &SetbackCtx, mc: Vec2, wet: &dyn Fn(Vec2) -> bool) -> Option<(Vec2, Vec2, Option<Setback>)> {
    if !sc.coast || !sc.fine || sc.bits.len() != sc.mw * sc.mh {
        return None;
    }
    let c = sc.cell_m;
    let nearest_sea = |p: Vec2| -> Option<Vec2> {
        let mut best: Option<(f64, Vec2)> = None;
        for k in 0..sc.bits.len() {
            if sc.bits[k] & SEA == 0 {
                continue;
            }
            let (x0, y0) = ((k % sc.mw) as f64 * c, (k / sc.mw) as f64 * c);
            let q = Vec2::new(p.x.clamp(x0, x0 + c), p.y.clamp(y0, y0 + c));
            let d = q.dist(p);
            if best.is_none_or(|(bd, _)| d < bd) {
                best = Some((d, q));
            }
        }
        best.map(|(_, q)| q)
    };
    let q = nearest_sea(mc)?;
    let q0 = if mc.dist(q) > COAST_FRONT_M { q + (mc - q).norm() * COAST_FRONT_M } else { mc };
    let reasons = sc.cell(q0).map_or(0, |k| sc.bits[k] & COAST_REASONS);
    if reasons == 0 {
        return Some((q0, q, None));
    }
    let mut best: Option<(f64, f32, usize)> = None;
    for k in 0..sc.bits.len() {
        let b = sc.bits[k];
        if b & (SEA | COAST_REASONS) != 0 || !(f64::from(sc.sea_m[k]) <= COAST_CAP_M) {
            continue;
        }
        let p = sc.centre(k);
        if wet(p) {
            continue;
        }
        let d = p.dist(q0);
        let h = sc.ground_m[k];
        let better = match best {
            None => true,
            Some((bd, bh, _)) => d < bd || (d == bd && h > bh),
        };
        if better {
            best = Some((d, h, k));
        }
    }
    Some(match best {
        Some((_, _, k)) => {
            let p = sc.centre(k);
            (p, nearest_sea(p).unwrap_or(q), Some(Setback { water: SetbackWater::Coast, reasons, to: Some((p, f64::from(sc.sea_m[k]))) }))
        }
        None => (q0, q, Some(Setback { water: SetbackWater::Coast, reasons, to: None })),
    })
}

/// **The coastal record after a later market rule moved the market** (CS-5, 2026-12-06). The coastal rule writes its
/// record for the point it chose; the layout's ring search may then move the market to dry ground joined to the
/// host's roads, hundreds of metres off (the owner's seed 532187 #21 at 2 048: recorded "set back 121 m", its market
/// 420 m from the drawn sea). `rec` is the coastal rule's record (`None`: no reason) and `mc` the market as it
/// finally stands, which is not the rule's point. Returns the record of where the market is: the rule's reasons
/// plus [`ROADS_BANK`], and the market with its real distance from the raster's sea (`SetbackCtx::sea_m`). A town
/// with no reason gets a record too, since it is now set back for one. `rec` unchanged where `mc` is off the raster
/// or the raster holds no sea (nothing true can be said). Must never invent a distance.
pub fn moved_record(sc: &SetbackCtx, rec: Option<Setback>, mc: Vec2) -> Option<Setback> {
    let Some(d) = sc.cell(mc).and_then(|k| sc.sea_m.get(k)).map(|&d| f64::from(d)).filter(|d| d.is_finite()) else { return rec };
    Some(Setback { water: SetbackWater::Coast, reasons: rec.map_or(0, |r| r.reasons) | ROADS_BANK, to: Some((mc, d)) })
}

/// **The river rule** (research 3.4's terrace walk): for a river town whose market stands at `mc`, the market
/// and its record, or `None` where the rule does not act (the switch off, no river centreline, a market not on
/// floodplain: its cell unflagged or its ground at least [`H_FLOOD_M`] above the channel).
///
/// `river` is the site's centreline (box metres) and `wet` its water test (`Site::is_water`).
/// The channel's height is the ground at the centreline point nearest `mc`. The walk goes from `mc` straight
/// away from that point (so on the market's own bank) in [`WALK_STEP_M`] steps up to [`RIVER_CAP_M`], and stops at
/// the first point at least [`H_FLOOD_M`] above the channel whose cell is not [`WETLAND`]; water or the box's edge
/// first ends it with "no terrace in reach", as does a coarse grid ([`SetbackCtx::fine`] false) without a walk
/// unless [`SetbackCtx::coarse_walk`] is set (Ruling IX point 3: the same walk, on the coarse grid's in-box heights).
pub fn river_market(sc: &SetbackCtx, river: &[Vec2], mc: Vec2, wet: &dyn Fn(Vec2) -> bool) -> Option<(Vec2, Setback)> {
    if !sc.river || river.len() < 2 {
        return None;
    }
    let k = sc.cell(mc)?;
    if sc.bits[k] & FLOODPLAIN == 0 {
        return None;
    }
    // The foot of the perpendicular from `mc` on the centreline.
    let mut foot: Option<(f64, Vec2)> = None;
    for w in river.windows(2) {
        let (a, b) = (w[0], w[1]);
        let ab = b - a;
        let l2 = ab.dot(ab);
        let t = if l2 > 0.0 { ((mc - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let f = a + ab * t;
        let d = dist_pt_seg(mc, a, b);
        if foot.is_none_or(|(bd, _)| d < bd) {
            foot = Some((d, f));
        }
    }
    let (_, f) = foot?;
    let ground = |p: Vec2| sc.cell(p).map(|k| f64::from(sc.ground_m[k]));
    let chan = ground(f).unwrap_or(f64::from(sc.ground_m[k]));
    if f64::from(sc.ground_m[k]) - chan >= H_FLOOD_M {
        return None;
    }
    let stay = Setback { water: SetbackWater::River, reasons: FLOODPLAIN, to: None };
    if !(sc.fine || sc.coarse_walk) || mc.dist(f) < 1e-9 {
        return Some((mc, stay));
    }
    let dir = (mc - f).norm();
    let n = (RIVER_CAP_M / WALK_STEP_M).floor() as usize;
    for t in 1..=n {
        let p = mc + dir * (t as f64 * WALK_STEP_M);
        let Some(kp) = sc.cell(p) else { break };
        if wet(p) {
            break;
        }
        if f64::from(sc.ground_m[kp]) - chan >= H_FLOOD_M && sc.bits[kp] & WETLAND == 0 {
            return Some((p, Setback { water: SetbackWater::River, reasons: FLOODPLAIN, to: Some((p, p.dist(f))) }));
        }
    }
    Some((mc, stay))
}

/// Tobler's hiking function, km/h on a slope `dh/dx` (rise over run, uphill positive):
/// `6 * exp(-3.5 * |slope + 0.05|)`, 5.04 km/h on the flat and fastest (6 km/h) on a 5 % descent. **A source**:
/// Tobler 1993, the walking speed `COASTAL_SETBACK_RESEARCH.md` section 3.2 names for the landing's walk.
/// `js_exp`, not `f64::exp`: no reference code computes this, but it places houses, so every device must agree on it (Ruling LE).
pub fn tobler_kmh(slope: f64) -> f64 {
    6.0 * js_exp(-3.5 * (slope + 0.05).abs())
}

/// The sample spacing of [`walk_minutes`], metres: half the 22 m rasters the heights come from.
pub const WALK_SAMPLE_M: f64 = 11.0;

/// **The walk from `a` to `b` in minutes**, straight, by [`tobler_kmh`] over the heights `h` (metres), sampled
/// every [`WALK_SAMPLE_M`] (at least one step). Research 3.2's `walk_min`. A height that is not a number is walked
/// as flat ground (a site with no terrain context), never as a cliff.
pub fn walk_minutes(h: &dyn Fn(Vec2) -> f64, a: Vec2, b: Vec2) -> f64 {
    let d = a.dist(b);
    let n = (d / WALK_SAMPLE_M).ceil().max(1.0) as usize;
    let step = d / n as f64;
    let mut min = 0.0;
    for i in 0..n {
        let (p, q) = (a.lerp(b, i as f64 / n as f64), a.lerp(b, (i + 1) as f64 / n as f64));
        let rise = h(q) - h(p);
        let slope = if step > 0.0 && rise.is_finite() { rise / step } else { 0.0 };
        min += step / 1000.0 / tobler_kmh(slope) * 60.0;
    }
    min
}

/// **A town's landing** (CS-3, research 3.3): where its path from the market reaches the water.
/// Present only where the town has such a path (a harbour street the coastal rule laid, or a set-back river
/// town's landing lane) and `urban_landing` is on; a town without one has **no** landing, never one of 0 m.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Landing {
    /// The path's water end, box metres: the hard's outer end where one was laid, else the street's end.
    pub at: Vec2,
    /// Market to [`Self::at`], straight, metres.
    pub walk_m: f64,
    /// The same walk in minutes ([`walk_minutes`]).
    pub walk_min: f64,
    /// Whether [`lay_hard`] laid a hard there (a coastal town with no quay).
    pub hard: bool,
}

/// How far past its street's end a hard may reach for the map's drawn shore, metres. **A labelled judgement**: the
/// harbour street stops `crate::generate::HARBOUR_STREET_INSET_M` (5 m) short of the 22 m raster's sea, and the
/// raster calls a cell sea where the map draws sea at its centre or any corner, so the drawn shore stands at most
/// one cell diagonal (31.1 m) beyond that edge: 36.1 m, rounded up. CS-0 and Ruling HS measured the quay-less
/// hamlets' nearest building 29 to 36 m from the drawn sea (`COASTAL_SETBACK_RESEARCH.md` section 8.3).
pub const HARD_REACH_M: f64 = 40.0;
/// One more shed at a hard per this many people, from one up to [`HARD_SHEDS_MAX`]. **A labelled judgement**
/// reusing `crate::plaza::PLAZA_MARKET_POP` (1 500), the research's own threshold for a trading port (3.2).
pub const HARD_SHED_POP: f64 = 1500.0;
/// The most sheds at a hard: research 3.3's "one to three sheds or boathouses".
pub const HARD_SHEDS_MAX: usize = 3;
/// A shed's footprint, metres: across the shore by along the path. **A labelled judgement**: a boathouse for a
/// 6 to 7 m boat (the Norwegian *naust* of research 1.1), gable to the water.
pub const HARD_SHED_M: (f64, f64) = (5.0, 8.0);
/// A shed's place: its centre this far back from the street's water end, and this far to either side of the
/// path for the first pair (the third stands twice as far out). **Labelled judgements**: back by a shed's own
/// half length plus 2 m of hard, and to the side by half the street (`HARBOUR_STREET_W` 4 m), half a shed and 4 m.
pub const HARD_SHED_BACK_M: f64 = 6.0;
/// See [`HARD_SHED_BACK_M`].
pub const HARD_SHED_SIDE_M: f64 = 8.5;

/// Provenance of [`lay_hard`]'s `landing` detail.
pub const HARD_PROV: &str = "Hard (not the reference; CS-3, Ruling IX, 2026-12-06): the landing where a coastal town with no quay meets its water, from its harbour street's end to the shore the map draws.";
/// Provenance of [`lay_hard`]'s `boathouse` details.
pub const SHED_PROV: &str = "Boathouse (not the reference; CS-3, Ruling IX, 2026-12-06): a shed at the town's hard.";

/// **The hard** (CS-3, research 3.3: *"a strip of landing plus one to three sheds or boathouses"*) of a coastal
/// town with no quay, whose harbour street runs from `market` to `end`. Returns its details and its water end.
///
/// - One `landing` detail, a segment from `end` on along the street's line to the water: the nearest point of the
///   map's drawn shore (`drawn_shore`, the host's segments) within [`HARD_REACH_M`] of `end`; with none (a host
///   with no drawn water, or a shore farther off) the raster's own edge, `inset` metres on.
/// - One to [`HARD_SHEDS_MAX`] `boathouse` details (one per [`HARD_SHED_POP`] people), rectangles of
///   [`HARD_SHED_M`] gable to the water beside the path's end, alternating sides. A shed is left out where a
///   corner or its centre is water or off the box, or it meets a building (`buildings`, each a polygon).
///
/// Draws nothing from the seed and lays no street, so no sweep, block or house reads it. Must never put a shed in
/// the site's water, and must never return a water end farther than [`HARD_REACH_M`] from `end`.
pub fn lay_hard(site: &crate::site::Site, market: Vec2, end: Vec2, inset: f64, drawn_shore: &[(Vec2, Vec2)], pop: f64, buildings: &[&[Vec2]]) -> (Vec<crate::hinterland::Detail>, Vec2) {
    use crate::hinterland::{Detail, DetailGeom};
    let dir = (end - market).norm();
    let perp = Vec2::new(-dir.y, dir.x);
    // The nearest point of the drawn shore, by the foot on each segment (ties: the first segment).
    let mut shore: Option<(f64, Vec2)> = None;
    for &(a, b) in drawn_shore {
        let ab = b - a;
        let l2 = ab.dot(ab);
        let t = if l2 > 0.0 { ((end - a).dot(ab) / l2).clamp(0.0, 1.0) } else { 0.0 };
        let f = a + ab * t;
        let d = f.dist(end);
        if d <= HARD_REACH_M && shore.is_none_or(|(bd, _)| d < bd) {
            shore = Some((d, f));
        }
    }
    let at = shore.map_or(end + dir * inset, |(_, f)| f);
    let mut out = vec![Detail { id: "landing0".to_string(), kind: "landing", geom: DetailGeom::Seg(end, at), rr: None, orchard: false, prov: HARD_PROV }];
    let sheds = ((1.0 + (pop / HARD_SHED_POP).floor()) as usize).clamp(1, HARD_SHEDS_MAX);
    let (hw, hl) = (HARD_SHED_M.0 / 2.0, HARD_SHED_M.1 / 2.0);
    for k in 0..sheds {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let c = end - dir * HARD_SHED_BACK_M + perp * (side * HARD_SHED_SIDE_M * (1 + k / 2) as f64);
        let poly = [c + perp * hw + dir * hl, c - perp * hw + dir * hl, c - perp * hw - dir * hl, c + perp * hw - dir * hl];
        let clear = poly.iter().chain([&c]).all(|&p| !site.is_water(p) && !site.off_box(p) && !buildings.iter().any(|b| crate::geom::point_in_poly(p, b)))
            && !buildings.iter().any(|b| b.iter().any(|&v| crate::geom::point_in_poly(v, &poly)));
        if clear {
            out.push(Detail { id: format!("boathouse{k}"), kind: "boathouse", geom: DetailGeom::Poly(poly.to_vec()), rr: None, orchard: false, prov: SHED_PROV });
        }
    }
    (out, at)
}

/// CS-1 to CS-5's tests (`setback/tests.rs`): the point choosers on hand-built rasters, with literal expected points.
#[cfg(test)]
mod tests;

/// How far from the river's centreline, metres, [`reseek_crossing`] looks for a street end on the market's bank, in
/// river widths. **A labelled judgement**: the town's own streets stand within a few widths of a river it grew
/// beside; further than this the crossing would be a new road, not the town's own.
pub const RESEEK_NEAR_RIVERS: f64 = 12.0;

/// **Not the reference -- Ruling HZ (owner, 2026-11-24)**: where a set-back layout has no crossing of its river, the
/// town seeks its own from its new market. The street end nearest the centreline on the market's bank (within
/// [`RESEEK_NEAR_RIVERS`] river widths of it) is joined square across the river to the first dry ground on the other
/// bank, within `reach_rivers` river widths past the centreline (`crate::cleanup::FERRY_REACH_RIVERS`, the ferry's
/// reach). `crate::cleanup::sweep_wet_streets` then keeps it as a bridge or, past
/// `crate::cleanup::BRIDGE_MAX_SPAN_M`, ferries it. Returns whether a street was laid. Never lays one where a live
/// street already meets the centreline (the town's own, or the host's) and never re-routes any road.
pub fn reseek_crossing(site: &crate::site::Site, g: &mut crate::graph::Graph, market: Vec2, reach_rivers: f64) -> bool {
    let line = &site.river;
    if line.len() < 2 || !site.real_river {
        return false;
    }
    // The market's own street network: a crossing road the town's streets do not reach is pruned with its
    // island (483920 #30: the host's road ends 20 m short of the river, joined to nothing).
    let Some(start) = g.nearest_node(market.x, market.y, 200.0) else { return false };
    let mut comp = std::collections::HashSet::from([start]);
    let mut stack = vec![start];
    while let Some(n) = stack.pop() {
        for &k in &g.nodes[n].adj {
            let e = &g.edges[k];
            if e.alive && e.cls != "quay" {
                for m in [e.a, e.b] {
                    if comp.insert(m) {
                        stack.push(m);
                    }
                }
            }
        }
    }
    let crossed = g.edges.iter().filter(|e| e.alive && e.cls != "quay" && comp.contains(&e.a)).any(|e| {
        let (a, b) = (g.nodes[e.a].pt(), g.nodes[e.b].pt());
        // A street off the box is no crossing: the wet-street sweep kills it.
        !site.off_box(a) && !site.off_box(b) && line.windows(2).any(|w| crate::geom::seg_int(a, b, w[0], w[1]).is_some())
    });
    if crossed {
        return false;
    }
    let rw = site.river_w.max(1.0);
    let mside = site.bank_side(market);
    // The street end on the market's bank nearest the centreline.
    let near = g
        .nodes
        .iter()
        .enumerate()
        .filter(|(i, n)| comp.contains(i) && !site.is_water(n.pt()) && site.bank_side(n.pt()) == mside)
        .map(|(_, n)| n.pt())
        .map(|p| (site.river_dist(p), p))
        .filter(|(d, _)| *d <= RESEEK_NEAR_RIVERS * rw)
        .min_by(|a, b| a.0.total_cmp(&b.0));
    let Some((_, from)) = near else { return false };
    let i = site.nearest_river_seg(from);
    let (a, b) = (line[i], line[(i + 1).min(line.len() - 1)]);
    let ab = b - a;
    let t = if ab.len() > 1e-9 { ((from - a).dot(ab) / ab.dot(ab)).clamp(0.0, 1.0) } else { 0.0 };
    let c = a + ab * t;
    let d = c - from;
    if d.len() < 1e-9 {
        return false;
    }
    let step = d * (4.0 / d.len());
    let n = ((d.len() + reach_rivers * rw) / 4.0) as usize;
    let Some(x) = (1..=n).map(|k| from + step * k as f64).skip_while(|&x| x.dist(from) < d.len()).find(|&x| !site.is_water(x) && !site.off_box(x)) else {
        return false;
    };
    g.add_street(from.x, from.y, x.x, x.y, "primary", 6.0, 0, RESEEK_PROV);
    true
}

/// The provenance of a street [`reseek_crossing`] lays.
const RESEEK_PROV: &str = "Crossing (not the reference; Ruling HZ, 2026-11-24): the set-back town's own street across its river, sought from its new market.";

/// How near a street's wall passage an existing gate must stand for [`gate_bridges`] to add none, metres.
/// **A labelled judgement**: under the sweep's own keep radius for the narrowest street
/// (`crate::cleanup::clear_fort_zone_keeping`: 0.85 of the 15 m clear distance, 12.75 m).
pub const GATE_NEAR_M: f64 = 12.0;

/// **Not the reference -- Ruling HZ (owner, 2026-11-24)**: a bridge road meets the town's wall at a gate. Where a live
/// street crosses the river and passes the wall (crosses the ring, or stands within the wall's clear distance outside
/// it) with no gate near, a gate is added there, so the field-of-fire sweep
/// (`crate::cleanup::clear_fort_zone_keeping`, which kills every street through the curtain away from a gate) keeps the
/// town's crossing. 483920 #30 at 2 048: the host's road crossed the river 33 m from its wall's nearest gate and the
/// sweep killed the only crossing. Returns the gates added. Never moves a wall or a street.
///
/// `approaches`, the market (Ruling IB, PS-7; `generate_pass` passes it for a town with a street grain only): the
/// streets joining each crossing to the market count as the bridge road too ([`bridge_roads`]), so where the wall runs
/// between the market and its bridgehead the road meets it at a gate. 483920 #19 at 2 048 x 1 536 with `urban_parallel_streets` on: the
/// refitted wall ran 5 m outside the market, between it and the bridgehead, and the sweep killed the approach's stub.
pub fn gate_bridges(site: &crate::site::Site, g: &crate::graph::Graph, wall: &mut crate::growth::WallState, approaches: Option<Vec2>) -> usize {
    let (Some(ring), Some(land)) = (wall.ring.clone(), wall.land_arc.clone()) else { return 0 };
    let mut added = 0;
    let near = approaches.map_or_else(std::collections::HashSet::new, |m| bridge_roads(site, g, m));
    let approaches = approaches.is_some();
    // HZ: the midpoint within 15 m outside the land arc, a gate within `GATE_NEAR_M`. Ruling IB (`approaches`): the
    // sweep's own test (`crate::cleanup::clear_fort_zone_keeping`: an end or the midpoint in its clear band, judged at
    // the midpoint; a gate within its keep radius), so every street of the bridge road the sweep would judge keeps a
    // gate. 483920 #30 at 2 048 x 1 311 with the switch on: its town bridge's far end grazed the wall (nearest gate
    // 56 m) and the host road's approach ran just outside it; both were swept, and the setback was refused.
    let clear_dist = if approaches { crate::cleanup::fort_clear_dist(wall) } else { 15.0 };
    let clear = |p: Vec2| !crate::geom::point_in_poly(p, &ring) && crate::growth::dist_to_line(p, &land) < clear_dist;
    for e in g.edges.iter().filter(|e| e.alive && e.cls != "quay") {
        let (a, b) = (g.nodes[e.a].pt(), g.nodes[e.b].pt());
        if !near.contains(&e.id) && !crosses_river(site, a, b) {
            continue;
        }
        let mid = a.lerp(b, 0.5);
        let mut pts = crate::growth::ring_crossings(&ring, a, b);
        let grazes = if approaches { clear(mid) || clear(a) || clear(b) } else { clear(mid) };
        if pts.is_empty() && grazes {
            pts.push(mid);
        }
        let keep = if approaches { crate::cleanup::fort_keep_r(clear_dist, e.cls) } else { GATE_NEAR_M };
        for pt in pts {
            if !wall.gates.iter().any(|gt| gt.pt.dist(pt) < keep) {
                wall.gates.push(crate::growth::Gate { pt, water: false, prov: GATE_PROV.to_string() });
                added += 1;
            }
        }
    }
    added
}

/// Whether the segment `a`-`b` crosses the town's river centreline.
fn crosses_river(site: &crate::site::Site, a: Vec2, b: Vec2) -> bool {
    site.river.windows(2).any(|w| crate::geom::seg_int(a, b, w[0], w[1]).is_some())
}

/// **Not the reference -- Ruling IB (owner, 2026-11-28)**: the town's bridge roads. For each live edge crossing the
/// town's river, the shortest way along the live streets from the market to the nearer end of the crossing (by
/// length; a quay may be walked but is never returned, since the sweep and the wall hug never take one): the road
/// that joins the crossing to the town. Read by [`gate_bridges`] and by `crate::wallhug::hug_wall`, which must never
/// take such a street for a stray one. Empty with no street within 200 m of the market (as [`reseek_crossing`]).
/// 483920 #19 at 2 048 x 1 536: the approach from the market to the bridgehead was two edges from the crossing (the
/// embankment split the bridge); #30 at 2 048 x 1 311: the host road's crossing joined the town along the bank,
/// outside the wall. Never mutates the graph.
pub fn bridge_roads(site: &crate::site::Site, g: &crate::graph::Graph, market: Vec2) -> std::collections::HashSet<usize> {
    use std::cmp::Reverse;
    let mut out = std::collections::HashSet::new();
    let crossings: Vec<usize> =
        g.edges.iter().filter(|e| e.alive && e.cls != "quay" && crosses_river(site, g.nodes[e.a].pt(), g.nodes[e.b].pt())).map(|e| e.id).collect();
    let Some(start) = g.nearest_node(market.x, market.y, 200.0).filter(|_| !crossings.is_empty()) else { return out };
    // Dijkstra from the market. Lengths are non-negative, so their bit patterns order as the numbers do; ties go to
    // the lower node id, so the path is reproducible.
    let mut dist = vec![f64::INFINITY; g.nodes.len()];
    let mut via: Vec<Option<usize>> = vec![None; g.nodes.len()];
    let mut heap = std::collections::BinaryHeap::from([Reverse((0f64.to_bits(), start))]);
    dist[start] = 0.0;
    while let Some(Reverse((d, n))) = heap.pop() {
        let d = f64::from_bits(d);
        if d > dist[n] {
            continue;
        }
        for &k in &g.nodes[n].adj {
            let e = &g.edges[k];
            if !e.alive {
                continue;
            }
            let m = if e.a == n { e.b } else { e.a };
            let nd = d + g.nodes[n].pt().dist(g.nodes[m].pt());
            if nd < dist[m] {
                dist[m] = nd;
                via[m] = Some(k);
                heap.push(Reverse((nd.to_bits(), m)));
            }
        }
    }
    for c in crossings {
        let (ea, eb) = (g.edges[c].a, g.edges[c].b);
        let mut n = if dist[ea] <= dist[eb] { ea } else { eb };
        while let Some(k) = via[n] {
            if g.edges[k].cls != "quay" {
                out.insert(k);
            }
            n = if g.edges[k].a == n { g.edges[k].b } else { g.edges[k].a };
        }
    }
    out
}

/// The provenance of a gate [`gate_bridges`] adds.
const GATE_PROV: &str = "Gate (not the reference; Ruling HZ, 2026-11-24): where the town's bridge road meets its wall.";
