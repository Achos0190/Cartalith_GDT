//! **The young cones, laid down after the ice** (`REFACTOR_PLAN.md` C-7; owner Ruling LC items 11 and 35: CO-2), behind
//! `VolcanismParams::young_after_ice`: takes the volcanoes under [`FRESH_YEARS`] off the ground they were planned on, and lays them on
//! the ground the rivers and the ice have left.
//!
//! # Why
//!
//! The last ice went some 11 700 years ago. A cone younger than that lies on the valleys the ice cut; stamped before it, it was cut by
//! them like a mountain of a million years (`CAUSAL_ORDER_DESIGN.md` §3.3).
//!
//! # The two halves
//!
//! Every volcano is still planned and stamped at once (S8), so the sea level, the world's top, the land mask, the supervolcano's site
//! and the rock column are those of the land with all of them on it: the **planned surface**. The past meets the **ground**: the same land
//! without the cones of [`held_back`]. [`lay_down`] puts them on what the past has left of it, and [`caps`] is the rock they are made of.
//!
//! # Where the ground comes from
//!
//! Not from the planned surface: the soft ceiling squeezes everything high to nearly one height, and the levelling moves a cone and its ground by
//! different shares, so neither can be undone (a first build tried: lumps of 11 km and holes of 2.7 km under the highest cones, `docs/evidence/refactor-r1.5-c7-verify-2026-12-27/`). The
//! stamps are sums until the ceiling comes (with the height limit, of all the volcanoes on a cell joined: [`crate::volcano_piles`]), so there [`take_off`] takes the cones back out exactly, and the engine leads what is left through the
//! same ceiling, levelling and old kinds as the planned surface (`stages::relief::ground_under_young`), with [`marks_without`] for the levelling.
//!
//! # How a cone meets rough ground
//!
//! **Every place under a cone rises by the cone's thickness there, and by nothing more**, as under S8's own stamp; its thickness is what it adds to the older volcanoes there. Fallen ash and cinders lie over high and low ground alike, about equally thick
//! (mantle bedding; Wright, Smith and Self 1980, *J. Volcanol. Geotherm. Res.* 8, 315-336). Three things follow. A cone on a peak or an island stands as high over it as it was planned, never
//! lower. At its foot, where it thins to nothing, it is the ground itself. And it makes no cliff: it moves two neighbouring cells apart by no more than its thickness differs between them.
//!
//! Lava also runs down the valleys and fills them (US National Park Service, "Volcanic Inverted Topography"). That is left out: an old valley shows through a young cone. Two fills were
//! tried and both were worse (`docs/evidence/refactor-r1.5-c7-fix2-2026-12-27/`). To a mean of the ground the foot of every steep slope is a valley, so a scoria cone beside a peak ended at 3 776 m, planned
//! at 231 (seed 9104). A morphological closing filled a valley as far as it was narrow and stopped dead where it opened: a wall 34 km long (seed 7106), and sounds and sea floor raised to land.
//!
//! # What it must never do
//!
//! - Draw a random number, or move a row of the table or a mark (`volcanic_field`); or lay a cone on a cell outside its disc.
//! - Lower the ground when it lays a cone down, or lift it over the world's top. One exception, with the height limit: a crater may cut into the older volcano under its cone.
//! - Lift off a cone the supervolcano's collapse has reached: what the collapse took is gone, and a fresh cone inside it would read as an
//!   active vent (Ruling DJ item 3).

use crate::geology::{Rock, NO_LAYER, V_TH};
use crate::orogen::{soft_ceiling_to, soft_ceiling_undone};
use crate::volcano_age::FRESH_YEARS;
use crate::volcano_kinds::{column, SuperSite, CALDERA_MIN_YEARS};
use crate::volcano_piles::{change, Cone, Room};
use crate::{cinder_floor_culled, EdificeKind, EdificeModel, PlacedEdifice};
use cartalith_jsmath::{js_atan2, js_hypot};

// A caldera's resurgent dome is in no row, so a cone that has one could not be lifted off whole. None that waits may have a caldera.
const _: () = assert!(FRESH_YEARS <= CALDERA_MIN_YEARS);

/// How S8 stamped the volcanoes, as far as lifting one off and laying it down again needs it. It must be what the stamps were given, or
/// what is lifted off is not what they laid: with the stamps' soft top (`tect.orogen_relief`), or they cut summits off at 1 and that is gone.
#[derive(Clone, Copy, Debug)]
pub struct Stamped {
    pub gw: usize,
    pub gh: usize,
    /// The stamps went on over a planet's date line (LC-32).
    pub wrap: bool,
    pub cell_km: f64,
    /// The world's top, S10's.
    pub top: f64,
    pub model: EdificeModel,
}

impl Stamped {
    /// The morphometric model's `(cinder_grid_law, gully_by_kind, cinder_floor_cull, age_weathering)`; no other model has any of them.
    fn laws(&self) -> (bool, bool, bool, bool) {
        match self.model {
            EdificeModel::Morphometric { cinder_grid_law, gully_by_kind, cinder_floor_cull, age_weathering, .. } => (cinder_grid_law, gully_by_kind, cinder_floor_cull, age_weathering),
            _ => (false, false, false, false),
        }
    }

    /// Whether S8 stamped the row `e`: every one but a scoria cone on a grid too coarse for it, which is recorded and stands nowhere (Ruling IU item 4).
    fn stamps(&self, e: &PlacedEdifice) -> bool {
        let (law, _, cull, _) = self.laws();
        e.kind != Some(EdificeKind::Cinder) || !(law && cull && cinder_floor_culled(self.cell_km))
    }

    /// The volcano of the row `e` as S8 stamped it; `None` for a row without a kind (the reference's cone).
    fn cone(&self, e: &PlacedEdifice) -> Option<Cone> {
        let (_, by_kind, _, aged) = self.laws();
        Cone::of(e, aged, by_kind.then_some(self.cell_km))
    }

    /// Calls `f` with every cell of `e`'s disc on the map, its distance from the centre as a share of the radius, and what S8 added there: a little
    /// under nothing where the stamp's roughness dips at the foot. The stamp's own profile and arithmetic (`stamp_one_volcano`), rebuilt from
    /// the row. Nothing for a row without a kind.
    fn disc(&self, e: &PlacedEdifice, mut f: impl FnMut(usize, f64, f64)) {
        let Some(c) = self.cone(e) else { return };
        self.cells(e, |i, t, (x, y)| f(i, t, c.profile.add_at(t, js_atan2(y - e.cy, x - e.cx), x, y)));
    }

    /// What the cones `which` add to the land among all of `rows`, where S8 joined them in a `room`: calls `f` as [`change`] does, once a cell.
    fn joined(&self, room: Room, rows: &[PlacedEdifice], which: &[usize], f: impl FnMut(usize, f64, bool)) {
        let cones = |young: bool| (0..rows.len()).filter(|k| which.contains(k) == young && self.stamps(&rows[*k])).filter_map(|k| self.cone(&rows[k])).collect::<Vec<_>>();
        change(self.gw, self.gh, self.wrap, room, &cones(false), &[], &cones(true), f);
    }

    /// Calls `f` with every cell of the disc of any row `e` on the map: the cell, its distance from the centre as a share of the radius, and its place as the disc sees
    /// it, past the edge of the map where a planet goes on. The stamp's own cells.
    fn cells(&self, e: &PlacedEdifice, mut f: impl FnMut(usize, f64, (f64, f64))) {
        for y in ((e.cy - e.r) as i64).max(0)..=((e.cy + e.r) as i64).min(self.gh as i64 - 1) {
            for at in (e.cx - e.r) as i64..=(e.cx + e.r) as i64 {
                let Some(x) = column(at, self.gw, self.wrap) else { continue };
                let (dx, dy) = (at as f64 - e.cx, y as f64 - e.cy);
                let d = js_hypot(dx, dy);
                if d <= e.r {
                    f(y as usize * self.gw + x, d / e.r, (at as f64, y as f64));
                }
            }
        }
    }
}

/// **The rows that wait for the ice**, oldest first, so that a younger cone lies on an older one: every volcano under [`FRESH_YEARS`] old
/// that S8 stamped, less those the collapse of the supervolcano at `site` (S13's; `None` where there is none) has reached, its own host first of all. Those stay as they were planned.
///
/// Not among them: a scoria cone recorded and never stamped, because the grid is too coarse for it (Ruling IU item 4), and a row without
/// a kind or years, whose shape or age is not known. Must be asked before any dome or maar is in the table: those follow their parent's
/// lava and keep their own place, after the ice already.
pub fn held_back(rows: &[PlacedEdifice], site: Option<&SuperSite>, s: &Stamped) -> Vec<usize> {
    let collapsed = |e: &PlacedEdifice| {
        let mut hit = false;
        if let Some(c) = site {
            s.cells(e, |i, _, _| hit |= c.may_take((i % s.gw) as f64, (i / s.gw) as f64, s.wrap.then_some(s.gw)));
        }
        hit
    };
    let waits = |e: &PlacedEdifice| e.kind.is_some() && s.stamps(e) && e.years.is_some_and(|y| y < FRESH_YEARS) && !collapsed(e);
    let mut v: Vec<usize> = (0..rows.len()).filter(|&k| waits(&rows[k])).collect();
    let years = |k: usize| rows[k].years.unwrap_or(0.0);
    v.sort_by(|&a, &b| years(b).total_cmp(&years(a)));
    v
}

/// **Lifts the cones `which` off `raw`**, the land as S8's stamps and S9's craters left it, before the world's top squeezed it (S10): what each added
/// comes off, and what is left is that land as if they had never been stamped, to the rounding of an `f32`. `rows` as S8 wrote them, not with the craters S13 gives them.
/// Must never be given the land from S10 on: the module says why nothing after it can be undone.
pub fn take_off(raw: &mut [f32], rows: &[PlacedEdifice], which: &[usize], s: &Stamped) {
    if let Some(room) = Room::of(s.model) {
        return s.joined(room, rows, which, |i, add, _| raw[i] = (f64::from(raw[i]) - add) as f32);
    }
    for &k in which {
        s.disc(&rows[k], |i, _, add| raw[i] = (f64::from(raw[i]) - add) as f32);
    }
}

/// The mark S8 leaves for the edifice `e` at `t` radii from its centre (`stamp_one_volcano`'s expression, so it equals the mark to the bit where `e` won the cell).
fn claim(e: &PlacedEdifice, t: f64) -> f32 {
    ((1.0 - t) * (1.0 - e.age)) as f32
}

/// **The world's volcanic marks as if the cones `which` had never been stamped**: at each cell the largest claim of the others, S8's own arithmetic, so a cell none of
/// `which` had won keeps its mark to the bit. For the levelling (S12), which spares what the marks cover: ground under a cone that is not there has nothing to spare.
pub fn marks_without(rows: &[PlacedEdifice], which: &[usize], s: &Stamped) -> Vec<f32> {
    let mut marks = vec![0f32; s.gw * s.gh];
    for (_, e) in rows.iter().enumerate().filter(|(k, e)| !which.contains(k) && s.stamps(e)) {
        s.cells(e, |i, t, _| marks[i] = marks[i].max(claim(e, t)));
    }
    marks
}

/// **Lays the cones `which` on `field`**, in their order: every cell of a cone's disc rises by the cone's thickness there, and by nothing more (the module says why).
/// The world's top squeezes the new height as it squeezed the planned one. Must never lower a cell, but where a crater cuts deeper into an older volcano than its own cone is thick there
/// ([`crate::volcano_piles`]): filled up to the old flank it would be a crater no longer.
///
/// A cone gets the height it was planned with, a scoria cone too: its radius was sized to 45 % of that ([`crate::CINDER_KEPT_SHARE`], measured in October
/// 2026), but today's erosion takes next to nothing off an older one (C-7's README), and a young cone lower than an old one would be wrong.
pub fn lay_down(field: &mut [f32], rows: &[PlacedEdifice], which: &[usize], s: &Stamped) {
    // Ground the top has squeezed is read at the height it was squeezed from.
    let raised = |ground: f32, add: f64| soft_ceiling_to(soft_ceiling_undone(f64::from(ground), s.top) + add, s.top) as f32;
    if let Some(room) = Room::of(s.model) {
        return s.joined(room, rows, which, |i, add, crater| {
            let to = raised(field[i], add);
            field[i] = if crater && add < 0.0 { to.max(0.0) } else { field[i].max(to) };
        });
    }
    for &k in which {
        // Where the foot's roughness dips under nothing the ground stays.
        s.disc(&rows[k], |i, _, add| field[i] = field[i].max(raised(field[i], add)));
    }
}

/// **The cells whose top rock is one of the cones `which`**, each with that rock: where the world's volcanic mark (`marks`) is that
/// cone's own claim and over the geology's threshold ([`V_TH`]), and S14 laid a volcanic unit there on the older rock (`top` over `sub`). On oceanic crust
/// S14 lays none, basalt on basalt, and there is none here. In cell order, a cell once: two cones can claim one to the same bit, and K7 takes one
/// layer off it, not two.
pub fn caps(rows: &[PlacedEdifice], which: &[usize], marks: &[f32], top: &[u8], sub: &[u8], s: &Stamped) -> Vec<(usize, u8)> {
    let mut v = Vec::new();
    for &k in which {
        s.cells(&rows[k], |i, t, _| {
            let claim = claim(&rows[k], t);
            let volcanic = matches!(Rock::from_u8(top[i]), Some(Rock::PlateauBasalt | Rock::Andesite | Rock::Tuff));
            if claim == marks[i] && f64::from(claim) > V_TH && volcanic && sub[i] != NO_LAYER {
                v.push((i, top[i]));
            }
        });
    }
    v.sort_unstable();
    v.dedup();
    v
}

/// The two halves on small synthetic ground: what is lifted off is what was stamped, and what is laid down is a whole cone.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{stamp_one_volcano, stamp_planned, PlannedVolcano, VolcanicSetting, VolcanoTrace};

    const GW: usize = 160;
    const GH: usize = 120;
    /// A world's top well over 1, as the high ceiling of a map with giants has it; the same number as an `f32`, as the engine's is, so a summit can stand exactly at it.
    const TOP: f64 = 1.25;

    /// The app's model; `gully_by_kind` and `age_weathering` as given.
    fn model(gully_by_kind: bool, age_weathering: bool) -> EdificeModel {
        EdificeModel::Morphometric { m_per_unit: 10_000.0, cinder_grid_law: true, gully_by_kind, cinder_floor_cull: true, age_weathering, height_limit: false }
    }

    fn map(wrap: bool, model: EdificeModel) -> Stamped {
        Stamped { gw: GW, gh: GH, wrap, cell_km: 1.0, top: TOP, model }
    }

    /// Hilly ground between 0.4 and 0.6, no two cells alike.
    fn hills() -> Vec<f32> {
        (0..GW * GH).map(|i| 0.5 + 0.1 * ((i % GW) as f32 * 0.37).sin() * ((i / GW) as f32 * 0.23).cos()).collect()
    }

    /// A row as the stamp records it, without stamping.
    fn row(kind: EdificeKind, cx: f64, cy: f64, r: f64, h: f64, years: f64) -> PlacedEdifice {
        PlacedEdifice { setting: VolcanicSetting::Rift, cx, cy, r, h, kind: Some(kind), age: 0.01, years: Some(years), crater: None, rift_bearing: None }
    }

    /// What `lay_down` leaves of `ground` with the one cone `e` on it.
    fn laid(ground: &[f32], e: PlacedEdifice, s: &Stamped) -> Vec<f32> {
        let mut f = ground.to_vec();
        lay_down(&mut f, &[e], &[0], s);
        f
    }

    /// The cone's own height at each cell of its disc, by cell.
    fn thickness(e: &PlacedEdifice, s: &Stamped) -> Vec<(usize, f64, f64)> {
        let mut v = Vec::new();
        s.disc(e, |i, t, add| v.push((i, t, add)));
        v
    }

    /// Protects: lifting off undoes the real stamp, for every kind, with and without the ageing and the gullies by kind, two cones deep, over a planet's date line and over the map's
    /// north and south edges, on a massif as high as the ceiling squeezes: the ground and the old cones beside them come back to a millionth, and the marks are those of the old cones alone, to the bit, where those overlap too.
    /// MUTATIONS: `age_weathering`, `gully_by_kind`, `crater` or `wrap` read as their opposite in `disc`; a row of the disc left out in the south or the north; the claim's age left out; the last claim kept, not the greatest; `which` not left out of the marks; the marks
    /// stopped at the date line (`marks_without` with `wrap: false`); red.
    #[test]
    fn what_is_lifted_off_is_what_was_stamped() {
        // Up to 2.6, twice the world's top: S10 has not squeezed it yet.
        let ground: Vec<f32> = hills().iter().enumerate().map(|(i, h)| h + 2.0 * (1.0 - ((i % GW) as f32 - 10.0).hypot((i / GW) as f32 - 45.0) / 40.0).max(0.0)).collect();
        for (aged, by_kind, wrap) in [(true, false, true), (true, false, false), (false, true, true), (false, false, false)] {
            let s = map(wrap, model(by_kind, aged));
            // The second lies on the first's flank and is older, so it claims less there. The third stands over the right edge, so on a planet its marks go on at the left one.
            let old = [(85.0, 60.0, 28.0, 3000.0, 0.7, EdificeKind::Strato, None), (100.0, 55.0, 20.0, 1500.0, 0.9, EdificeKind::Shield, None), (155.0, 85.0, 14.0, 1500.0, 0.6, EdificeKind::Shield, None)];
            // All under 10 000 years at these draws; the first two lie on one another, over the left edge.
            let young = [
                (6.3, 40.0, 24.5, 9000.0, 0.01, EdificeKind::Strato, Some((0.03, 0.07, crate::STRATO_CRATER_DEPTH))),
                (12.0, 47.5, 15.0, 2500.0, 0.05, EdificeKind::Strato, None),
                (100.0, 70.0, 30.2, 2000.0, 0.03, EdificeKind::Shield, None),
                (70.0, 20.0, 4.4, 900.0, 0.08, EdificeKind::Cinder, None),
                (130.0, 116.0, 12.0, 2500.0, 0.02, EdificeKind::Strato, None),
                (120.0, 3.0, 12.0, 2500.0, 0.02, EdificeKind::Shield, None),
            ];
            #[allow(clippy::type_complexity)] // the arguments of `stamp_one_volcano`, a row a cone
            let stamped = |cones: &[(f64, f64, f64, f64, f64, EdificeKind, Option<(f64, f64, f64)>)]| {
                let (mut f, mut marks, mut t) = (ground.clone(), vec![0f32; GW * GH], VolcanoTrace::new(GW * GH));
                for &(cx, cy, r, h, age, kind, crater) in cones {
                    stamp_one_volcano(GW, GH, Some(&mut f), &mut marks, 10_000.0, cx, cy, r, h, age, Some(kind), crater, VolcanicSetting::Arc, Some(&mut t), true, by_kind.then_some(1.0), false, aged, wrap);
                }
                (f, marks, t.edifices)
            };
            let (mut f, _, rows) = stamped(&[&old[..], &young[..]].concat());
            let (without, old_marks, _) = stamped(&old);
            let all = held_back(&rows, None, &s);
            assert_eq!(all.len(), 6, "premise: young");
            assert_eq!(old_marks[85 * GW + 4] > 0.0, wrap, "premise: an old cone over the date line");
            take_off(&mut f, &rows, &all, &s);
            let worst = (0..f.len()).map(|i| (f[i] - without[i]).abs()).fold(0.0, f32::max);
            assert!(worst < 1e-6, "aged {aged}, by kind {by_kind}, wrap {wrap}: {worst} left");
            assert!(marks_without(&rows, &all, &s) == old_marks, "aged {aged}, by kind {by_kind}, wrap {wrap}: the marks");
        }
        // On a grid too coarse for a scoria cone its row marks nothing.
        let coarse = Stamped { cell_km: 3.0, ..map(false, model(false, true)) };
        assert!(marks_without(&[row(EdificeKind::Cinder, 60.0, 60.0, 4.0, 0.1, 5e5)], &[], &coarse).iter().all(|m| *m == 0.0));
    }

    /// Protects the two halves where the volcanoes are joined and not added up (`crate::volcano_piles`): lifted off, the land is that of the old ones alone, to a millionth; laid down again on it, the land is what was
    /// stamped, craters that cut into an old cone and all. Over a planet's date line, on ground under what the world's top squeezes. And the marks and the rows are those of the sums.
    /// MUTATIONS: `take_off` or `lay_down` cone by cone as without the rule; the older volcanoes left out of `joined`; the crater held up at the old flank in `lay_down`; `is_old(years)` as
    /// `is_old(0.0)` in `stamp_one_volcano`; red.
    #[test]
    #[allow(clippy::type_complexity)] // a row a cone, as in the test above
    fn joined_cones_come_off_and_go_on_whole() {
        let joined = EdificeModel::Morphometric { m_per_unit: 10_000.0, cinder_grid_law: true, gully_by_kind: false, cinder_floor_cull: true, age_weathering: true, height_limit: true };
        let (s, room) = (map(true, joined), Room::of(joined));
        let plan = |(cx, cy, rad_cells, height_m, age, kind, crater): (f64, f64, f64, f64, f64, EdificeKind, Option<(f64, f64, f64)>)| PlannedVolcano { cx, cy, rad_cells, height_m, age, kind: Some(kind), crater, setting: VolcanicSetting::Arc, gully_cell_km: None, bare: false, aged: true };
        // The last young one is a scoria cone in the crater of an older one: its own crater cuts into that.
        let old = [(85.0, 60.0, 28.0, 5000.0, 0.7, EdificeKind::Strato, None), (88.0, 58.0, 22.0, 4000.0, 0.65, EdificeKind::Strato, None), (100.0, 55.0, 20.0, 4000.0, 0.9, EdificeKind::Shield, None), (3.0, 40.0, 24.0, 5000.0, 0.6, EdificeKind::Strato, None), (130.0, 30.0, 9.0, 800.0, 0.2, EdificeKind::Cinder, None)];
        let young = [(80.0, 55.0, 24.5, 5400.0, 0.01, EdificeKind::Strato, Some((0.03, 0.07, crate::STRATO_CRATER_DEPTH))), (155.0, 47.5, 15.0, 2500.0, 0.05, EdificeKind::Strato, None), (131.0, 31.0, 8.0, 800.0, 0.03, EdificeKind::Cinder, None)];
        let ground = vec![0.2f32; GW * GH];
        let stamped = |cones: &[(f64, f64, f64, f64, f64, EdificeKind, Option<(f64, f64, f64)>)], room| {
            let (mut f, mut marks, mut t) = (ground.clone(), vec![0f32; GW * GH], VolcanoTrace::new(GW * GH));
            stamp_planned(GW, GH, &mut f, &mut marks, 10_000.0, &cones.iter().copied().map(plan).collect::<Vec<_>>(), Some(&mut t), true, true, room);
            (f, marks, t)
        };
        let all = [&old[..], &young[..]].concat();
        let ((whole, marks, t), (without, ..), (sums, sum_marks, sum_t)) = (stamped(&all, room), stamped(&old, room), stamped(&all, None));
        assert!(marks == sum_marks && t.winner == sum_t.winner && t.edifices == sum_t.edifices);
        let lower = (0..GW * GH).filter(|&i| whole[i] < sums[i] - 0.02).count();
        assert!(lower > 300, "premise: {lower} cells where the pile is 200 m lower than the sum");
        let waiting = held_back(&t.edifices, None, &s);
        assert_eq!(waiting.len(), 3, "premise: young");
        let mut f = whole.clone();
        take_off(&mut f, &t.edifices, &waiting, &s);
        let off = |a: &[f32], b: &[f32]| a.iter().zip(b).map(|(a, b)| (a - b).abs()).fold(0.0, f32::max);
        assert!(off(&f, &without) < 1e-6, "{} left", off(&f, &without));
        assert!(whole.iter().zip(&without).filter(|(w, o)| **w < **o - 1e-3).count() > 3, "premise: a crater cuts into an older cone");
        // All of them off, two old calderas in one another too: the bare ground, so the rows say what the stamp knew.
        let mut bare = whole.clone();
        take_off(&mut bare, &t.edifices, &(0..all.len()).collect::<Vec<_>>(), &s);
        assert!(off(&bare, &ground) < 1e-6, "{} left of all of them", off(&bare, &ground));
        // A rough foot that dips under the ground stays off it: at most a cone's lumps.
        lay_down(&mut f, &t.edifices, &waiting, &s);
        assert!(off(&f, &whole) < 0.003, "{} off what was stamped", off(&f, &whole));
    }

    /// Protects: on ground the world's top has squeezed flat a cone ends at the top, not at an infinity, and where its foot's roughness dips under nothing the ground stays, at the bottom of the scale too.
    /// The height a summit at the very top was squeezed from is a number too. MUTATIONS: the `min` left out of `soft_ceiling_undone`; `field[i].max(..)` as the bare value; red.
    #[test]
    fn the_ends_of_the_scale_stay_on_it() {
        let s = map(false, model(false, true));
        let e = row(EdificeKind::Shield, 80.0, 60.0, 20.0, 0.4, 100.0);
        assert!(laid(&vec![TOP as f32; GW * GH], e, &s).iter().all(|v| *v == TOP as f32));
        assert!(soft_ceiling_undone(TOP, TOP).is_finite());
        // A strong cone, whose foot dips.
        let e = row(EdificeKind::Strato, 80.0, 60.0, 40.0, 2.0, 100.0);
        assert!(thickness(&e, &s).iter().any(|c| c.2 < 0.0), "premise: it dips");
        assert!(laid(&vec![0.0; GW * GH], e, &s).iter().all(|v| (0.0..=TOP as f32).contains(v)));
    }

    /// Protects the rule: at every cell a cone stands exactly as high over the ground as it is thick there, so as high as it was planned: over an older peak, an island in a deep sea, a massif near the world's
    /// top, and in a gorge deeper than the cone is thick, which it neither fills nor dams. The first build planed peaks off, the second filled gorges.
    /// MUTATIONS: the ground smoothed by a mean first; `+ add` left out, or a tenth more; red.
    #[test]
    fn a_cone_lies_as_thick_as_it_was_planned_on_any_ground() {
        let s = map(false, model(false, true));
        let e = row(EdificeKind::Strato, 80.0, 60.0, 40.0, 0.3, 800.0);
        for (what, around, middle) in [("an older peak", 0.5f32, 0.8f32), ("an island", 0.1, 0.45), ("a massif at the top", 0.9, 1.24), ("a gorge", 0.7, 0.2)] {
            let ground: Vec<f32> = (0..GW * GH).map(|i| around + (middle - around) * (1.0 - ((i % GW) as f32 - 85.0).hypot((i / GW) as f32 - 60.0) / 14.0).max(0.0)).collect();
            let f = laid(&ground, e, &s);
            let worst = thickness(&e, &s).iter().map(|&(i, _, add)| {
                let planned = soft_ceiling_to(soft_ceiling_undone(f64::from(ground[i]), TOP) + add, TOP).max(f64::from(ground[i]));
                (planned - f64::from(f[i])).abs()
            }).fold(0.0, f64::max);
            assert!(worst < 1e-6, "{what}: {worst} off what was planned");
        }
    }

    /// Protects: laying cones makes no new cliff: between two neighbouring cells the step grows by no more than the thickness of the cones differs between them.
    /// On the ground that defeats a rule that fills valleys: one that opens out like a funnel, a bay beside a steep coast, a massif at the world's top, and plain hills. The build the second check refused filled the
    /// narrow end and not the wide one, and the lava ended in a wall across the valley (7 006 m beside 4 855, seed 7106). MUTATIONS: that fill put back; the thickness laid twice; red.
    #[test]
    fn a_cone_makes_no_cliff() {
        let s = map(false, model(false, true));
        let rows = [row(EdificeKind::Shield, 70.0, 60.0, 45.0, 0.3, 900.0), row(EdificeKind::Strato, 95.0, 55.0, 30.0, 0.5, 100.0)];
        let mut thick = vec![0f64; GW * GH];
        rows.iter().for_each(|e| thickness(e, &s).iter().for_each(|&(i, _, add)| thick[i] += add.max(0.0)));
        type Ground = fn(f32, f32) -> f32;
        let grounds: [(&str, Ground); 4] = [
            ("a funnel", |x, y| if (y - 60.0).abs() < 1.0 + 0.3 * x { 0.3 } else { 0.7 }),
            ("a bay", |x, y| if (x - 75.0).hypot(y - 40.0) < 14.0 { 0.1 } else { 0.55 + 0.001 * x }),
            ("a massif", |x, y| 0.6 + 0.64 * (1.0 - (x - 80.0).hypot(y - 60.0) / 30.0).max(0.0)),
            ("hills", |x, y| 0.5 + 0.1 * (x * 0.37).sin() * (y * 0.23).cos()),
        ];
        for (what, ground) in grounds {
            let ground: Vec<f32> = (0..GW * GH).map(|i| ground((i % GW) as f32, (i / GW) as f32)).collect();
            let mut f = ground.clone();
            lay_down(&mut f, &rows, &[0, 1], &s);
            let step = |v: &[f32], i: usize, j: usize| f64::from((v[i] - v[j]).abs());
            let pairs = (0..GW * GH).flat_map(|i| [(i, i + 1), (i, i + GW)]).filter(|&(i, j)| j < GW * GH && (j > i + 1 || j % GW > 0));
            let worst = pairs.map(|(i, j)| (step(&f, i, j) - step(&ground, i, j) - (thick[i] - thick[j]).abs(), i)).fold((f64::MIN, 0), |w, v| if v.0 > w.0 { v } else { w });
            assert!(worst.0 < 1e-6, "{what}: a step grew by {} more than the cones differ, at ({}, {})", worst.0, worst.1 % GW, worst.1 / GW);
        }
    }

    /// Protects: a cone lies on what the cone before it left. MUTATION: every cone laid on the ground before the first; red.
    #[test]
    fn a_cone_lies_on_the_cone_before_it() {
        let s = map(false, model(false, true));
        let rows = [row(EdificeKind::Strato, 70.0, 60.0, 30.0, 0.5, 900.0), row(EdificeKind::Shield, 95.0, 60.0, 35.0, 0.4, 100.0)];
        let mut both = hills();
        lay_down(&mut both, &rows, &[0, 1], &s);
        assert!(both == laid(&laid(&hills(), rows[0], &s), rows[1], &s));
    }

    /// Protects: on level ground the cone laid down is the cone planned; under the world's top it is squeezed as the planned one was; and no cell of any ground is lowered or
    /// lies over the top. MUTATIONS: `soft_ceiling_to` left out of `lay_down`, or its undoing; red.
    #[test]
    fn a_cone_on_level_ground_is_the_cone_that_was_planned() {
        let s = map(false, model(false, true));
        for (level, h) in [(0.5f32, 0.3), (0.85, 0.6), (1.1, 0.3)] {
            let e = row(EdificeKind::Strato, 80.0, 60.0, 30.0, h, 500.0);
            let mut planned = vec![soft_ceiling_undone(f64::from(level), TOP); GW * GH];
            thickness(&e, &s).iter().for_each(|&(i, _, add)| planned[i] += add.max(0.0));
            let f = laid(&vec![level; GW * GH], e, &s);
            let worst = (0..f.len()).map(|i| (f64::from(f[i]) - soft_ceiling_to(planned[i], TOP)).abs()).fold(0.0, f64::max);
            assert!(worst < 1e-5, "level {level}: off by {worst}");
        }
        let (ground, e) = (hills(), row(EdificeKind::Shield, 80.0, 60.0, 45.0, 2.0, 500.0));
        let f = laid(&ground, e, &s);
        assert!((0..f.len()).all(|i| f[i] >= ground[i] && f64::from(f[i]) <= TOP));
    }

    /// Protects I-6's first half: only what is younger than 10 000 years waits, the oldest first; a scoria cone the grid is too coarse for has no ground
    /// to lift; the supervolcano's host and a cone that touches its collapse stay, over the date line too, and one 20 cells off does not.
    /// MUTATIONS: `<` as `<=`; `total_cmp` turned round; the cull or the collapse left out; `s.wrap.then_some` as `None`; red.
    #[test]
    fn the_young_wait_oldest_first_and_what_collapsed_does_not() {
        let s = map(true, model(false, true));
        let c = EdificeKind::Cinder;
        let mut rows = vec![
            row(EdificeKind::Strato, 60.0, 20.0, 8.0, 0.3, 400.0),
            row(EdificeKind::Shield, 110.0, 60.0, 8.0, 0.3, 9_999.0),
            row(EdificeKind::Strato, 60.0, 100.0, 8.0, 0.3, 10_000.0),
            row(c, 100.0, 20.0, 3.0, 0.1, 5_000.0),
            row(c, 100.0, 100.0, 3.0, 0.1, 80_000.0),
            PlacedEdifice { years: None, ..row(EdificeKind::Strato, 130.0, 20.0, 8.0, 0.3, 0.0) },
            PlacedEdifice { kind: None, ..row(c, 130.0, 100.0, 8.0, 0.3, 50.0) },
        ];
        assert_eq!(held_back(&rows, None, &s), [1, 3, 0]);
        assert_eq!(held_back(&rows, None, &Stamped { cell_km: 40.0, ..s }), [1, 0], "a grid of 40 km cells");
        // A caldera of 24 by 16 cells across the date line. The host, a cone whose foot reaches it from the other side, and one 20 cells away.
        let site = SuperSite { cx: 2.0, cy: 60.0, a: 12.0, b: 8.0, angle: 0.0, by_rule: true, parent: Some(7) };
        rows.push(row(EdificeKind::Shield, 2.0, 60.0, 10.0, 0.2, 700.0));
        rows.push(row(EdificeKind::Strato, 141.0, 60.0, 8.0, 0.2, 800.0));
        rows.push(row(EdificeKind::Strato, 120.0, 60.0, 8.0, 0.2, 900.0));
        assert_eq!(held_back(&rows, None, &s), [1, 3, 9, 8, 7, 0]);
        assert_eq!(held_back(&rows, Some(&site), &s), [1, 3, 9, 0]);
    }

    /// Protects `SuperSite::may_take` against the collapse itself: every cell the real supervolcano lowers answers yes, with the scalloped rim and the date line, and the
    /// cells that answer yes without having sunk are fewer than those that sank. MUTATIONS: the reach as 1 exactly; the angle's sine turned round; `planet` as `None` in the question; red.
    #[test]
    fn what_the_collapse_lowered_it_may_have_taken() {
        for (k, angle) in [0.3, 1.1, 2.0, 2.8].into_iter().enumerate() {
            let site = SuperSite { cx: 1.0 + 40.0 * (k % 2) as f64, cy: 60.0, a: 36.0, b: 20.0, angle, by_rule: true, parent: None };
            let (mut f, mut marks) = (vec![0.6f32; GW * GH], vec![0f32; GW * GH]);
            crate::volcano_kinds::stamp_supervolcano(&mut f, &mut marks, GW, GH, &site, 10_000.0, TOP as f32, true, None, true);
            let says = |i: usize| site.may_take((i % GW) as f64, (i / GW) as f64, Some(GW));
            let sank: Vec<usize> = (0..f.len()).filter(|&i| f[i] < 0.6).collect();
            assert!(sank.len() > 1000 && sank.iter().all(|&i| says(i)), "angle {angle}: the collapse took a cell it says it did not");
            assert!((0..f.len()).filter(|&i| says(i) && f[i] >= 0.6).count() < sank.len(), "angle {angle}: it claims too much");
        }
    }

    /// Protects the rock K7 takes off: exactly the cells the stamp marked for this cone, over the geology's threshold, where volcanic rock lies on an older layer, each once even where two
    /// cones claim it alike. MUTATIONS: the equality as `<=`; the threshold left out; `volcanic` or `NO_LAYER` left out; `dedup` left out; red.
    #[test]
    fn the_caps_are_the_cones_own_cells() {
        let s = map(false, model(false, true));
        let (mut f, mut marks, mut t) = (vec![0.5f32; GW * GH], vec![0f32; GW * GH], VolcanoTrace::new(GW * GH));
        // The first two are twins, so every cell is claimed by both; the third is another cone's, laid over their flank, and is not asked about.
        for (cx, age) in [(60.0, 0.05), (60.0, 0.05), (80.0, 0.02)] {
            stamp_one_volcano(GW, GH, Some(&mut f), &mut marks, 10_000.0, cx, 60.0, 20.0, 2000.0, age, Some(EdificeKind::Shield), None, VolcanicSetting::Hotspot, Some(&mut t), true, None, false, true, false);
        }
        let (mut top, mut sub) = (vec![Rock::PlateauBasalt as u8; GW * GH], vec![Rock::Granite as u8; GW * GH]);
        let (crust, foreign) = (60 * GW + 60, 60 * GW + 58);
        (sub[crust], top[foreign]) = (NO_LAYER, Rock::Limestone as u8);
        let got = caps(&t.edifices, &[0, 1], &marks, &top, &sub, &s);
        let want: Vec<(usize, u8)> = (0..GW * GH).filter(|&i| t.winner[i] < 2 && marks[i] > 0.2 && i != crust && i != foreign).map(|i| (i, Rock::PlateauBasalt as u8)).collect();
        assert!(want.len() > 500, "premise: {} cells", want.len());
        assert!(got == want, "{} cells for {}", got.len(), want.len());
    }
}
