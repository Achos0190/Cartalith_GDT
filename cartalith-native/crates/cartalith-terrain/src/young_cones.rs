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
