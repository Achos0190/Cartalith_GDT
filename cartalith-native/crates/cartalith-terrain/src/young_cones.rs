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
//! and the rock column are those of the land with all of them on it: the **planned surface**. Then [`take_off`] lifts the cones of
//! [`held_back`] off, the long past wears the ground without them, and [`lay_down`] puts them on what is left. [`caps`] is the rock they are
//! made of.
//!
//! # How a cone meets rough ground
//!
//! Added cell by cell, a cone would carry the valley under it up its own flank and look as cut as before. Lava and ash fill the low
//! ground first, so the cone stands on the ground **smoothed** over a part of its radius ([`DRAPE_OF_RADIUS`]) and hides what is narrower.
//! Where it is thin it can hide little: a ridge higher than the lava stands out of it, and a valley is filled by at most twice the cone's
//! own thickness ([`FILL_AT_MOST`]). So at its foot the cone is always the ground itself, without a wall or a trench.
//!
//! # What it must never do
//!
//! - Draw a random number, or move a row of the table, a mark (`volcanic_field`) or a cell outside a young cone's disc.
//! - Lower the ground when it lays a cone down, or lift it over the world's top.
//! - Lift off a cone the supervolcano's collapse has reached: what the collapse took is gone, and a fresh cone inside it would read as an
//!   active vent (Ruling DJ item 3).

use crate::geology::{Rock, NO_LAYER, V_TH};
use crate::orogen::{soft_ceiling_to, soft_ceiling_undone};
use crate::volcano_age::{Weathering, FRESH_YEARS};
use crate::volcano_kinds::{column, stamped_shape, SuperSite, CALDERA_MIN_YEARS};
use crate::{cinder_floor_culled, gauss_blur, stamped_edifice, EdificeKind, EdificeModel, PlacedEdifice};
use cartalith_jsmath::{js_atan2, js_hypot};

/// How wide the ground under a cone is smoothed, as a share of the cone's radius ([`gauss_blur`]'s radius): valleys and ridges much narrower
/// than the cone are buried, and what is as wide as the cone carries it. A labelled judgement; the module says why it is smoothed at all. Under a
/// radius of three cells it smooths nothing, and there is nothing narrower than such a cone to hide.
pub const DRAPE_OF_RADIUS: f64 = 1.0 / 3.0;

/// How much of a valley a cone fills, in thicknesses of the cone there. A labelled judgement: more than one, or a cone could not fill
/// anything; and the thickness counts, so the fill ends where the cone does.
pub const FILL_AT_MOST: f64 = 2.0;

// A caldera's resurgent dome is in no row, so a cone that has one could not be lifted off whole. None that waits may have a caldera.
const _: () = assert!(FRESH_YEARS <= CALDERA_MIN_YEARS);

/// How S8 stamped the volcanoes, as far as lifting one off and laying it down again needs it. It must be what the stamps were given, or
/// what is lifted off is not what they laid.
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

    /// Calls `f` with every cell of `e`'s disc on the map, its distance from the centre as a share of the radius, and what S8 added there: a little
    /// under nothing where the stamp's roughness dips at the foot. The stamp's own cells, profile and arithmetic (`stamp_one_volcano`), rebuilt from
    /// the row, which must be one under [`FRESH_YEARS`]. Nothing for a row without a kind (the reference's cone).
    fn disc(&self, e: &PlacedEdifice, mut f: impl FnMut(usize, f64, f64)) {
        let (Some(shape), Some(kind)) = (stamped_shape(e), e.kind) else { return };
        let (_, by_kind, _, aged) = self.laws();
        // Whoever waits is under `FRESH_YEARS`, so no time has worn it.
        let profile = stamped_edifice(shape, kind, aged.then_some(Weathering::FRESH), by_kind.then_some(self.cell_km), e.h, e.r, e.cx, e.cy, e.age);
        for y in ((e.cy - e.r) as i64).max(0)..=((e.cy + e.r) as i64).min(self.gh as i64 - 1) {
            for at in (e.cx - e.r) as i64..=(e.cx + e.r) as i64 {
                let Some(x) = column(at, self.gw, self.wrap) else { continue };
                let (dx, dy) = (at as f64 - e.cx, y as f64 - e.cy);
                let d = js_hypot(dx, dy);
                if d <= e.r {
                    let t = d / e.r;
                    f(y as usize * self.gw + x, t, profile.add_at(t, js_atan2(dy, dx), at as f64, y as f64));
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
    let (law, _, cull, _) = s.laws();
    let culled = law && cull && cinder_floor_culled(s.cell_km);
    let collapsed = |e: &PlacedEdifice| {
        let mut hit = false;
        if let Some(c) = site {
            s.disc(e, |i, _, _| hit |= c.may_take((i % s.gw) as f64, (i / s.gw) as f64, s.wrap.then_some(s.gw)));
        }
        hit
    };
    let waits = |e: &PlacedEdifice| e.kind.is_some_and(|k| k != EdificeKind::Cinder || !culled) && e.years.is_some_and(|y| y < FRESH_YEARS) && !collapsed(e);
    let mut v: Vec<usize> = (0..rows.len()).filter(|&k| waits(&rows[k])).collect();
    let years = |k: usize| rows[k].years.unwrap_or(0.0);
    v.sort_by(|&a, &b| years(b).total_cmp(&years(a)));
    v
}

/// **Lifts the cones `which` off `field`**, which must still hold them as S8 to S13 left them. What is left is the ground they were planned
/// on. Where the world's top had squeezed a summit, the height comes off the unsqueezed one ([`soft_ceiling_undone`]). Must
/// never leave a cell under 0.
pub fn take_off(field: &mut [f32], rows: &[PlacedEdifice], which: &[usize], s: &Stamped) {
    for &k in which {
        s.disc(&rows[k], |i, _, add| {
            field[i] = (soft_ceiling_to(soft_ceiling_undone(f64::from(field[i]), s.top) - add, s.top) as f32).max(0.0);
        });
    }
}

/// **Lays the cones `which` on `field`**, in their order, as the module says: on the smoothed ground, and at the foot on the ground itself.
/// The world's top squeezes the new height as it squeezed the planned one. Must never lower a cell.
///
/// A cone gets the height it was planned with, a scoria cone too: its radius was sized to 45 % of that ([`crate::CINDER_KEPT_SHARE`], measured in October
/// 2026), but today's erosion takes next to nothing off an older one (C-7's README), and a young cone lower than an old one would be wrong.
pub fn lay_down(field: &mut [f32], rows: &[PlacedEdifice], which: &[usize], s: &Stamped) {
    for &k in which {
        let e = &rows[k];
        let base = Smooth::under(field, e, s);
        s.disc(e, |i, _, add| {
            let (g, level) = (f64::from(field[i]), base.at(i));
            // A hollow fills to the cone, or by as much as there is lava for. Less than nothing on a ridge over the lava, and where the foot's
            // roughness dips: the ground stays.
            let thick = (level + add - g).min(FILL_AT_MOST * add);
            field[i] = field[i].max(soft_ceiling_to(soft_ceiling_undone(g, s.top) + thick, s.top) as f32);
        });
    }
}

/// **The cells whose top rock is one of the cones `which`**, each with that rock: where the world's volcanic mark (`marks`) is that
/// cone's own claim and over the geology's threshold ([`V_TH`]), and S14 laid a volcanic unit there on the older rock (`top` over `sub`). On oceanic crust
/// S14 lays none, basalt on basalt, and there is none here. In cell order, a cell once: two cones can claim one to the same bit, and K7 takes one
/// layer off it, not two.
pub fn caps(rows: &[PlacedEdifice], which: &[usize], marks: &[f32], top: &[u8], sub: &[u8], s: &Stamped) -> Vec<(usize, u8)> {
    let mut v = Vec::new();
    for &k in which {
        s.disc(&rows[k], |i, t, _| {
            // The stamp's claim, computed as the stamp computes it, so it equals the mark to the bit where this cone won the cell.
            let claim = ((1.0 - t) * (1.0 - rows[k].age)) as f32;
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

/// The ground round one cone, smoothed ([`DRAPE_OF_RADIUS`]).
struct Smooth {
    /// The window's first column (it may lie past a planet's date line) and row, its width, and the ground in it.
    x0: i64,
    y0: i64,
    w: usize,
    ground: Vec<f32>,
    gw: i64,
    wrap: bool,
}

impl Smooth {
    /// `field` round the cone `e`, smoothed. Past the map's edge the edge goes on; past a planet's date line, the other side does.
    fn under(field: &[f32], e: &PlacedEdifice, s: &Stamped) -> Smooth {
        // Three passes of a mean reach under twice the radius they are asked for, and at least three cells: outside the disc by that much the
        // window's own edge is not felt.
        let radius = DRAPE_OF_RADIUS * e.r;
        let out = (e.r + 2.0 * radius).ceil() as i64 + 4;
        let (x0, y0, w) = (e.cx as i64 - out, e.cy as i64 - out, 2 * out as usize + 1);
        let gw = s.gw as i64;
        let ground: Vec<f32> = (0..(w * w) as i64)
            .map(|j| {
                let (x, y) = (x0 + j % w as i64, (y0 + j / w as i64).clamp(0, s.gh as i64 - 1));
                field[(y * gw + if s.wrap { x.rem_euclid(gw) } else { x.clamp(0, gw - 1) }) as usize]
            })
            .collect();
        Smooth { x0, y0, w, ground: gauss_blur(&ground, radius, w, w, false), gw, wrap: s.wrap }
    }

    /// The smoothed ground at cell `i` of the map, which must lie in the cone's disc.
    fn at(&self, i: usize) -> f64 {
        let (x, y) = (i as i64 % self.gw - self.x0, i as i64 / self.gw - self.y0);
        let x = if self.wrap { x.rem_euclid(self.gw) } else { x };
        f64::from(self.ground[y as usize * self.w + x as usize])
    }
}

/// The two halves on small synthetic ground: what is lifted off is what was stamped, and what is laid down is a whole cone.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{stamp_one_volcano, VolcanicSetting, VolcanoTrace};

    const GW: usize = 160;
    const GH: usize = 120;
    /// A world's top well over 1, as the high ceiling of a map with giants has it; the same number as an `f32`, as the engine's is, so a summit can stand exactly at it.
    const TOP: f64 = 1.25;

    /// The app's model; `gully_by_kind` and `age_weathering` as given.
    fn model(gully_by_kind: bool, age_weathering: bool) -> EdificeModel {
        EdificeModel::Morphometric { m_per_unit: 10_000.0, cinder_grid_law: true, gully_by_kind, cinder_floor_cull: true, age_weathering }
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

    /// Protects: lifting off undoes the real stamp, for every kind, with and without the ageing and the gullies by kind, two cones deep, over a planet's date line, and
    /// under the squeeze of the world's top: the hills come back to a hundred-thousandth, nothing outside the discs moves.
    /// MUTATIONS: `age_weathering`, `gully_by_kind`, `crater` or `wrap` read as their opposite in `disc`; the soft ceiling not undone; red.
    #[test]
    fn what_is_lifted_off_is_what_was_stamped() {
        let ground = hills();
        for (aged, by_kind, wrap) in [(true, false, true), (true, false, false), (false, true, true), (false, false, false)] {
            let s = map(wrap, model(by_kind, aged));
            let (mut f, mut marks, mut t) = (ground.clone(), vec![0f32; GW * GH], VolcanoTrace::new(GW * GH));
            // All under 10 000 years at these draws; the first two lie on one another, over the left edge, and are high enough to be squeezed.
            for (cx, cy, r, h, age, kind, crater) in [
                (6.3, 40.0, 24.5, 9000.0, 0.01, EdificeKind::Strato, Some((0.03, 0.07, crate::STRATO_CRATER_DEPTH))),
                (12.0, 47.5, 15.0, 2500.0, 0.05, EdificeKind::Strato, None),
                (100.0, 70.0, 30.2, 2000.0, 0.03, EdificeKind::Shield, None),
                (70.0, 20.0, 4.4, 900.0, 0.08, EdificeKind::Cinder, None),
            ] {
                stamp_one_volcano(GW, GH, &mut f, &mut marks, 10_000.0, cx, cy, r, h, age, Some(kind), crater, VolcanicSetting::Arc, Some(&mut t), true, by_kind.then_some(1.0), false, aged, wrap);
            }
            assert!(f.iter().any(|&v| f64::from(v) > 1.05) && t.edifices.iter().all(|e| e.years.is_some_and(|y| y < FRESH_YEARS)), "premise: squeezed, and young");
            f.iter_mut().for_each(|v| *v = soft_ceiling_to(f64::from(*v), TOP) as f32);
            let all = held_back(&t.edifices, None, &s);
            assert_eq!(all.len(), 4);
            take_off(&mut f, &t.edifices, &all, &s);
            let worst = (0..f.len()).map(|i| (f[i] - ground[i]).abs()).fold(0.0, f32::max);
            assert!(worst < 1e-5, "aged {aged}, by kind {by_kind}, wrap {wrap}: {worst} left");
        }
    }

    /// Protects: a summit squeezed all the way to the world's top is lifted off to a real height, not to an infinity or the ground's floor, and a cell the stamps drove under 0 is not left there.
    /// MUTATIONS: the `min` left out of `soft_ceiling_undone`; `.max(0.0)` left out of `take_off`; red.
    #[test]
    fn the_ends_of_the_scale_stay_on_it() {
        let s = map(false, model(false, true));
        let e = row(EdificeKind::Shield, 80.0, 60.0, 20.0, 0.4, 100.0);
        let mut f = vec![TOP as f32; GW * GH];
        take_off(&mut f, &[e], &[0], &s);
        assert!(f.iter().all(|v| v.is_finite() && f64::from(*v) <= TOP) && f[60 * GW + 80] < f[0], "{}", f[60 * GW + 80]);
        let mut f = vec![0.05f32; GW * GH];
        take_off(&mut f, &[e], &[0], &s);
        assert!(f.iter().all(|v| *v >= 0.0) && f.contains(&0.0));
    }

    /// Protects: on level ground the cone laid down is the cone planned; under the world's top it is squeezed as the planned one was; and no cell of any ground is lowered or
    /// lies over the top. MUTATIONS: `soft_ceiling_to` left out of `lay_down`, or its undoing; `field[i].max(..)` as the bare value; red.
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

    /// Protects the drape (`DRAPE_OF_RADIUS`): a valley a tenth as wide as the cone and half as deep as the cone is high runs under it, and the flank over the valley lies within a
    /// quarter of the valley's depth of the flank beside it; but a hillside as wide as the cone carries the cone up and down with it.
    /// MUTATIONS: a tenth of the radius (the valley shows through) and three radii (the hillside is levelled); `under` smoothing nothing; red.
    #[test]
    fn a_narrow_valley_is_buried_and_a_wide_hill_is_not() {
        let s = map(false, model(false, true));
        let e = row(EdificeKind::Shield, 80.0, 60.0, 40.0, 0.3, 500.0);
        let valley = |i: usize| (i % GW).abs_diff(80) <= 2;
        let ground: Vec<f32> = (0..GW * GH).map(|i| if valley(i) { 0.35 } else { 0.5 }).collect();
        let f = laid(&ground, e, &s);
        // Down the valley's middle, a quarter to a half of the way out, against the flank five cells beside it.
        for y in 70..=80 {
            let (over, beside) = (f[y * GW + 80], f[y * GW + 87]);
            assert!((over - beside).abs() < 0.25 * 0.15, "row {y}: {over} over the valley, {beside} beside it");
        }
        // A slope across the whole map and a broad swell, 80 cells from crest to trough.
        let ground: Vec<f32> = (0..GW * GH).map(|i| 0.5 + 0.1 * ((i % GW) as f32 / 80.0 * std::f32::consts::PI).cos()).collect();
        let f = laid(&ground, e, &s);
        let (crest, trough) = (f[60 * GW + 80 - 38], f[60 * GW + 80 + 30]);
        let (at_crest, at_trough) = (ground[60 * GW + 80 - 38], ground[60 * GW + 80 + 30]);
        let thick = |x: usize| thickness(&e, &s).iter().find(|c| c.0 == 60 * GW + x).unwrap().2 as f32;
        assert!((crest - at_crest - thick(42)).abs() < 0.02 && (trough - at_trough - thick(110)).abs() < 0.03, "{crest} {at_crest} {}, {trough} {at_trough} {}", thick(42), thick(110));
    }

    /// Protects the two bounds at a cone's thin edge (`FILL_AT_MOST`): a gorge as deep as the cone is high is filled by between one and a half and two and a half
    /// thicknesses of the cone there, never to the brim; a ridge higher than the lava keeps its own height to the bit; and nowhere does the last ring of the disc step up by more than a twentieth of
    /// the cone. MUTATIONS: one or four thicknesses; `level + add - g` as `add`; red.
    #[test]
    fn at_its_edge_a_cone_is_the_ground() {
        let s = map(false, model(false, true));
        let e = row(EdificeKind::Shield, 80.0, 60.0, 40.0, 0.3, 500.0);
        let (gorge, ridge) = ((60 * GW + 80 + 32, 0.2f32), (60 * GW + 80 - 32, 0.8f32));
        let mut ground = vec![0.5f32; GW * GH];
        for y in 0..GH {
            (ground[y * GW + 80 + 32], ground[y * GW + 80 - 32]) = (gorge.1, ridge.1);
        }
        let f = laid(&ground, e, &s);
        let cells = thickness(&e, &s);
        let add = cells.iter().find(|c| c.0 == gorge.0).unwrap().2 as f32;
        let fill = (f[gorge.0] - gorge.1) / add;
        assert!((1.5..2.5).contains(&fill), "the gorge fills by {fill} thicknesses");
        assert_eq!(f[ridge.0], ridge.1, "the ridge moved");
        let step = cells.iter().filter(|c| c.1 > 0.97).map(|c| f[c.0] - ground[c.0]).fold(0.0, f32::max);
        assert!(step < 0.05 * 0.3, "a wall of {step} at the foot");
    }

    /// Protects: the ground is smoothed in a window round the cone, and the window's own edge is never felt: in the disc it is the whole map smoothed, for every size of cone.
    /// MUTATIONS: `2.0 * radius` as `radius`; `+ 4` left out; red.
    #[test]
    fn the_window_is_wide_enough() {
        let (ground, s) = (hills(), map(false, model(false, true)));
        for r in [2.0, 4.0, 7.3, 10.0, 17.0, 20.0, 31.0] {
            let e = row(EdificeKind::Shield, 80.9, 60.9, r, 0.1, 500.0);
            let (near, whole) = (Smooth::under(&ground, &e, &s), gauss_blur(&ground, DRAPE_OF_RADIUS * r, GW, GH, false));
            let worst = thickness(&e, &s).iter().map(|c| (near.at(c.0) - f64::from(whole[c.0])).abs()).fold(0.0, f64::max);
            assert!(worst < 1e-6, "radius {r}: off by {worst}");
        }
    }

    /// Protects: a cone over a planet's date line lies on the ground of both sides: the same land and cone moved half round the planet give the same ground under the lava. MUTATIONS: `wrap` as `false` in `Smooth::under`'s window
    /// or in `at`; red (the smoothed ground is then another, or the read is outside it).
    #[test]
    fn a_cone_over_the_date_line_is_a_cone_anywhere() {
        let s = map(true, model(false, false));
        let half = GW / 2;
        // As wide a swell as the planet has, so that the smoothing keeps it.
        let ground: Vec<f32> = (0..GW * GH).map(|i| 0.5 + 0.1 * ((i % GW) as f32 / 80.0 * std::f32::consts::PI).sin()).collect();
        let turned: Vec<f32> = (0..GW * GH).map(|i| ground[i / GW * GW + (i % GW + half) % GW]).collect();
        let e = |cx| row(EdificeKind::Shield, cx, 60.0, 30.0, 0.3, 500.0);
        // A cone's gullies follow from its place, so each cone's own height comes off again before the two are compared.
        let under = |ground: &[f32], cx: f64| {
            let mut f = laid(ground, e(cx), &s);
            thickness(&e(cx), &s).iter().for_each(|&(i, _, add)| f[i] -= add as f32);
            f
        };
        let (a, b) = (under(&ground, 82.0), under(&turned, 2.0));
        let worst = (0..a.len()).map(|i| (b[i] - a[i / GW * GW + (i % GW + half) % GW]).abs()).fold(0.0, f32::max);
        // A thousandth, for the foot, where the lava is too thin to reach the smoothed ground.
        assert!(worst < 1e-3, "the two differ by {worst}");
        assert!(thickness(&e(2.0), &s).iter().any(|c| c.0 % GW > GW - 20 && c.2 > 0.05), "premise: the cone lies on both sides");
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
            stamp_one_volcano(GW, GH, &mut f, &mut marks, 10_000.0, cx, 60.0, 20.0, 2000.0, age, Some(EdificeKind::Shield), None, VolcanicSetting::Hotspot, Some(&mut t), true, None, false, true, false);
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
