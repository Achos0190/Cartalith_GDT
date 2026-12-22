//! FX-08a, Ruling LC item 22: **a same-seed regenerate applies "Center landmasses" again** and turns the user's marks
//! along with the land.
//!
//! The button turns every grid of the world and drops the settlement layer, but leaves the marks (labels, icons, pins,
//! ways, paint) at their old columns, so afterwards the map holds two kinds: marks from before the turn, whose land has
//! moved away from under them, and marks made since, which stand right. The turn therefore records a print of every mark
//! there was ([`crate::regen_keep::HeightOp::Turn`]). A regenerate turns the new ground by **the same number of
//! columns** ([`turn_ground`]), moves the marks of the first kind with it ([`WorldGen::turn_old_marks`]) and leaves the
//! second kind alone. The settlements are placed on the ground as generated and turned with it: placed on the turned
//! ground, most would stand elsewhere (measured: 1 of 13 at its own place), because placement is not the same in every
//! column. The number is the recorded one, not a new search for the emptiest column: another sea level could
//! give another column, and then the marks made since would stand wrong.
//!
//! Nothing here may build a Godot value: a regenerate runs on the shell's worker thread.

use crate::regen_keep::{self as rk, Flag, HeightLog, HeightOp};
use crate::sculpt_bridge::SculptEditor;
use crate::{CivData, WorldGen};
use cartalith_civ::timeline::TerritoryFrame;
use cartalith_civ::Continent;
use cartalith_engine::WorldState;
use cartalith_spatial::colour_paint::{ColourMark, ColourPaint, MarkShape};
use cartalith_spatial::Region;
use cartalith_engine::center::turn_grid;
use std::collections::{BTreeMap, HashMap};
use std::sync::Arc;

/// The kinds of mark that are one painted grid. When one of them was painted on again after a turn, its older cells can no
/// longer be told from the newer ones; [`grid_token`] is how that is noticed and said.
const GRIDS: [&str; 2] = ["painted_cells", "forced_lake_cells"];

/// What a turn records beside the print of a painted grid: that the grid was there at all.
fn grid_token(kind: &str, id: &str) -> String {
    format!("{kind} {id}")
}

/// One turn of a map `gw` columns wide: what stood at column `off` stands at column 0.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) struct Turn {
    pub off: usize,
    pub gw: usize,
}

impl Turn {
    /// The new column of `x`.
    pub fn x(self, x: f64) -> f64 {
        (x - self.off as f64).rem_euclid(self.gw as f64)
    }

    /// The new column of the cell column `x`.
    pub fn col(self, x: usize) -> usize {
        (x % self.gw + self.gw - self.off % self.gw) % self.gw
    }

    /// The reverse of [`Self::col`].
    pub fn col_before(self, x: usize) -> usize {
        (x + self.off) % self.gw
    }

    /// Turns the points of a line and returns its breaks (`brks`: the index a new piece starts at). A step across the
    /// map's new edge becomes a break, as every router of this app writes a step across the edge; a break at the old edge
    /// goes when its two sides meet now.
    fn line(self, pts: &mut [(f64, f64)], brks: &[usize]) -> Vec<usize> {
        // Two cells: the router's own step is one cell, its smoothing about three.
        const MEETS: f64 = 2.0;
        let off = self.off as f64;
        let was: Vec<f64> = pts.iter().map(|p| p.0).collect();
        pts.iter_mut().for_each(|p| p.0 = self.x(p.0));
        let broken = |i: &usize| {
            let (a, b) = (pts[*i - 1], pts[*i]);
            if brks.contains(i) { (a.0 - b.0).abs() > MEETS || (a.1 - b.1).abs() > MEETS } else { (was[*i - 1] < off) != (was[*i] < off) }
        };
        (1..pts.len()).filter(broken).collect()
    }

    /// The turned rectangle, and whether it was cut: one that the new edge would cut in two keeps its wider part.
    fn region(self, r: Region) -> (Region, bool) {
        let x = self.col(r.x);
        let right = self.gw - x;
        if r.w <= right {
            return (Region { x, ..r }, false);
        }
        let rest = (r.w - right).min(self.gw);
        (if right >= rest { Region { x, w: right, ..r } } else { Region { x: 0, w: rest, ..r } }, true)
    }

    /// The turned mark, twice when it lies across the new edge: each copy shows its part, the rest is off the map.
    /// `w_km`: the map's width.
    fn mark(self, m: &ColourMark, w_km: f64) -> Vec<ColourMark> {
        let by = self.off as f64 / self.gw as f64 * w_km;
        let (pts, r) = match &m.shape {
            MarkShape::Line { points_km, radius_km } => (points_km, *radius_km),
            MarkShape::Area { ring_km, edge_km } => (ring_km, *edge_km),
        };
        let (lo, hi) = pts.iter().fold((f64::MAX, f64::MIN), |(a, b), p| (a.min(p[0]), b.max(p[0])));
        let moved = |dx: f64| {
            let mut c = m.clone();
            let (MarkShape::Line { points_km: p, .. } | MarkShape::Area { ring_km: p, .. }) = &mut c.shape;
            p.iter_mut().for_each(|p| p[0] += dx);
            c
        };
        let here = |dx: f64| hi + r + dx > 0.0 && lo - r + dx < w_km;
        [-by, w_km - by].into_iter().filter(|&dx| here(dx)).map(moved).collect()
    }

    /// Turns a settlement layer that was on the map: every settlement, road, lane, recorded year and landmass of it. What a
    /// regenerate computes afresh (the claim and province grids, water, density, trade) is dropped, not turned. `lands`: the
    /// landmasses of the turned ground.
    fn layer(self, c: &mut CivData, gh: usize, lands: &[Continent]) {
        c.settlements.iter_mut().for_each(|s| s.placement.x = self.col(s.placement.x));
        c.places.each_settlement(|s| s.placement.x = self.col(s.placement.x));
        if let Some(n) = c.places.network.as_mut() {
            n.turn(|x| self.col(x));
        }
        c.ways.iter_mut().for_each(|w| w.brks = self.line(&mut w.pts, &w.brks));
        c.sea_routes.iter_mut().for_each(|r| r.brks = self.line(&mut r.pts, &r.brks));
        for y in &mut c.timeline {
            y.settlements.iter_mut().for_each(|s| s.placement.x = self.col(s.placement.x));
            y.ways.iter_mut().for_each(|w| w.brks = self.line(&mut w.pts, &w.brks));
            match &mut y.territory {
                TerritoryFrame::Key(k) => turn_grid(k, self.gw, gh, self.off as isize),
                TerritoryFrame::Delta { cells, .. } => {
                    cells.iter_mut().for_each(|c| c.0 = (c.0 as usize / self.gw * self.gw + self.col(c.0 as usize)) as u32);
                    cells.sort_unstable_by_key(|c| c.0);
                }
            }
        }
        rk::turn_landmasses(c, lands);
        (c.territory, c.provinces, c.water_bodies, c.dens) = Default::default();
        (c.road_edges, c.trade_balances, c.explanations) = Default::default();
    }

    /// `auto_key` of a generated label (`class|name|x|y`) after the turn; a key of another form as it is.
    fn label_key(self, key: &str) -> String {
        let mut p = key.rsplitn(3, '|');
        match (p.next(), p.next().and_then(|x| x.parse::<f64>().ok()), p.next()) {
            (Some(y), Some(x), Some(head)) => format!("{head}|{:.2}|{y}", self.x(x)),
            _ => key.to_string(),
        }
    }

    /// A landmark's key (`kind@x,y`) after the turn.
    fn landmark_key(self, key: &str) -> String {
        let turned = key.rsplit_once('@').and_then(|(kind, at)| {
            let (x, y) = at.split_once(',')?;
            Some(format!("{kind}@{},{y}", self.col(x.parse().ok()?)))
        });
        turned.unwrap_or_else(|| key.to_string())
    }
}

/// Applies to the freshly generated `ws` everything of `log` up to its last turn: the sculpt commits made before it, on
/// the ground they were made on, and each turn. What was sculpted after the last turn is left to the ordinary replay
/// ([`rk::replay_sculpt`]). Must run after the settlements were placed on `ws` as generated (module doc). Returns how many
/// stamps were applied.
pub(crate) fn turn_ground(ws: &mut WorldState, log: &HeightLog, (gw, gh): (usize, usize), seed: i32) -> usize {
    let mut stamps = 0;
    for op in log.until_last_turn() {
        match op {
            HeightOp::Sculpt(_) => {
                let mut ed = SculptEditor::new(gw, gh, ws.river_mask.clone(), ws.river_floor.clone(), seed as u32);
                let sea = ws.sea_level;
                let n = rk::replay_sculpt(&mut ed, Arc::make_mut(&mut ws.field).as_mut_slice(), std::slice::from_ref(op), sea);
                if n > 0 {
                    crate::store_sculpt_locks(ws, &ed.water);
                }
                stamps += n;
            }
            HeightOp::Turn { offset, .. } => {
                cartalith_engine::center::turn_world(ws, gw, gh, *offset);
            }
            HeightOp::Other(_) => {}
        }
    }
    stamps
}

/// The landmasses of `field`, listed as the settlement pass lists them, without names.
fn turned_landmasses(field: &[f32], (gw, gh): (usize, usize), sea: f64) -> Vec<Continent> {
    if field.is_empty() || field.len() != gw * gh {
        return Vec::new();
    }
    let lq = cartalith_civ::build_landmass_quality(field, None, gw, gh, sea, true);
    cartalith_civ::civ_continents_with_cultures(&lq, gw, gh, crate::CONTINENT_MIN_CELLS, None, &[])
}

impl WorldGen {
    /// Every mark that has a place on the map, as `(kind, id, print)`. The print says where it is and nothing else, so it
    /// changes when the mark moves and not when it is renamed. A painted grid is one mark: its cells cannot be told apart
    /// ([`GRIDS`]).
    pub(crate) fn mark_prints(&self) -> Vec<(&'static str, String, String)> {
        let print = |s: String| cartalith_civ::town_freeze::hex16(cartalith_civ::town_freeze::fnv1a64(s.as_bytes()));
        let mut out = Vec::new();
        let mut add = |kind: &'static str, id: String, place: String| out.push((kind, id, print(format!("{kind} {place}"))));
        if let Some(e) = self.labels.as_ref() {
            for (i, l) in e.labels.iter().enumerate() {
                add("label", i.to_string(), format!("{:?} {:?}", l.x, l.y));
            }
            e.overrides.keys().chain(e.style.locks.keys()).for_each(|k| add("label_edit", k.clone(), k.clone()));
        }
        for (i, c) in self.icons.iter().flat_map(|e| e.icons.iter()).enumerate() {
            add("icon", i.to_string(), format!("{:?} {:?}", c.x, c.y));
        }
        for q in &self.pois {
            add("poi", q.id.to_string(), format!("{} {:?} {:?}", q.id, q.x, q.y));
        }
        if let Some(t) = self.infra.as_ref() {
            t.ways.iter().enumerate().for_each(|(i, w)| add("way", i.to_string(), format!("{:?}", w.pts)));
            t.routes.iter().enumerate().for_each(|(i, r)| add("route", i.to_string(), format!("{:?}", r.pts)));
            t.journeys.iter().for_each(|j| add("journey", j.id.to_string(), format!("{:?}", j.route.points)));
            if let Some(r) = t.region {
                add("region", String::new(), format!("{:?} {:?} {:?} {:?}", r.x, r.y, r.w, r.h));
            }
        }
        if let Some(e) = self.paint.as_ref() {
            for t in crate::paint_bridge::PaintTarget::ALL {
                if let Some(c) = e.layer_cells(t).filter(|c| c.iter().any(|&v| v != 0)) {
                    add("painted_cells", t.key().to_string(), format!("{} {c:?}", t.key()));
                }
            }
        }
        if let Some(m) = self.forced_lake_mask() {
            add("forced_lake_cells", String::new(), format!("{m:?}"));
        }
        for (l, layer) in self.colour_paint_layer().iter().flat_map(|c| c.layers().layers.iter()).enumerate() {
            for (i, m) in layer.marks.iter().enumerate() {
                add("colour_mark", format!("{l}/{i}"), format!("{:?}", m.shape));
            }
        }
        self.landmark_user_names.keys().chain(self.landmark_kind_overrides.keys()).for_each(|k| add("landmark_name", k.clone(), k.clone()));
        for (tid, t) in &self.town_layouts.rows {
            add("town", tid.to_string(), format!("{tid} {:?}", town_cell(&t.row)));
        }
        out
    }

    /// Records a turn by `offset` columns, just made: what stood where before it. The settlement layer comes off the map, as
    /// it always did, and is held, turned, until a regenerate puts it back ([`WorldGen::turned_civ`]).
    pub(crate) fn log_turn(&mut self, offset: usize) {
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let prints = self.mark_prints();
        let tokens = prints.iter().filter(|m| GRIDS.contains(&m.0)).map(|m| grid_token(m.0, &m.1));
        let marks = tokens.chain(prints.iter().map(|m| m.2.clone())).collect();
        self.height_log.commit(HeightOp::Turn { offset, marks });

        // Moved first and turned where it lies: whatever could fail in between leaves it held, never lost.
        if let Some(c) = self.civ.take() {
            self.turned_civ = Some(c);
        }
        let t = Turn { off: offset, gw };
        let lands = turned_landmasses(self.live_field(), (gw, gh), self.sea_level);
        if let Some(c) = self.turned_civ.as_mut() {
            t.layer(c, gh, &lands);
        }
        // The borders are paint over that layer, so they turn with it.
        if let Some(e) = self.civ_tools.as_mut() {
            if e.territory_paint.cells().is_some() {
                turn_grid(e.territory_paint.cells_mut(gw * gh), gw, gh, offset as isize);
            }
            e.territory_base = Vec::new();
            e.discard();
        }
    }

    /// Moves every mark from before a turn to where its land is on the turned map. Everything else about a mark stays, its
    /// id first of all. A moved mark has another print, so it is never moved twice; the log forgets the old prints when the
    /// regenerate is done ([`HeightLog::after_regenerate`]). Returns a row for what could not be moved whole.
    ///
    /// Must run before the marks are taken out of the world for a regenerate, and only then: until a regenerate the app
    /// shows them where the button left them.
    pub(crate) fn turn_old_marks(&mut self) -> Vec<Flag> {
        let gw = self.gw.max(0) as usize;
        let mut out = Vec::new();
        if gw == 0 || !self.height_log.turned() {
            return out;
        }
        // A mark from before two turns moves by both.
        let by: HashMap<(&str, String), Turn> = self
            .mark_prints()
            .into_iter()
            .filter_map(|(kind, id, print)| {
                let off = self.height_log.offset_of(&print) % gw;
                (off > 0).then_some(((kind, id), Turn { off, gw }))
            })
            .collect();
        for (kind, id, _) in self.mark_prints().iter().filter(|m| GRIDS.contains(&m.0) && !by.contains_key(&(m.0, m.1.clone()))) {
            if self.height_log.offset_of(&grid_token(kind, id)) > 0 {
                out.push(Flag::stored(kind, id, id, "painted partly before and partly after the map was re-centred; what is from before lies beside its land"));
            }
        }
        let turn = |kind: &'static str, id: String| by.get(&(kind, id)).copied();

        if let Some(e) = self.labels.as_mut() {
            for (i, l) in e.labels.iter_mut().enumerate() {
                if let Some(t) = turn("label", i.to_string()) {
                    l.x = t.x(l.x);
                }
            }
            rekey(&mut e.overrides, |k, o| {
                turn("label_edit", k.to_string()).map_or_else(|| k.to_string(), |t| {
                    o.label.x = t.x(o.label.x);
                    t.label_key(k)
                })
            });
            rekey(&mut e.style.locks, |k, at| {
                turn("label_edit", k.to_string()).map_or_else(|| k.to_string(), |t| {
                    at.0 = t.x(at.0);
                    t.label_key(k)
                })
            });
        }
        for (i, c) in self.icons.iter_mut().flat_map(|e| e.icons.iter_mut()).enumerate() {
            if let Some(t) = turn("icon", i.to_string()) {
                c.x = t.x(c.x);
            }
        }
        for q in &mut self.pois {
            if let Some(t) = turn("poi", q.id.to_string()) {
                q.x = t.x(q.x);
            }
        }
        if let Some(e) = self.infra.as_mut() {
            for (i, w) in e.ways.iter_mut().enumerate() {
                if let Some(t) = turn("way", i.to_string()) {
                    w.brks = t.line(&mut w.pts, &w.brks);
                }
            }
            for (i, r) in e.routes.iter_mut().enumerate() {
                if let Some(t) = turn("route", i.to_string()) {
                    r.brks = t.line(&mut r.pts, &r.brks);
                }
            }
            for j in &mut e.journeys {
                if let Some(t) = turn("journey", j.id.to_string()) {
                    j.route.breaks = t.line(&mut j.route.points, &j.route.breaks);
                    j.resupply_stops.iter_mut().for_each(|s| s.x = t.x(s.x));
                }
            }
            if let (Some(r), Some(t)) = (e.region, turn("region", String::new())) {
                let (r, cut) = t.region(r);
                e.region = Some(r);
                if cut {
                    out.push(Flag::stored("region", "", "", "it lay across the turned map's edge, so only its wider part is selected"));
                }
            }
        }
        let gh = self.gh.max(0) as usize;
        if let Some(e) = self.paint.as_mut() {
            for target in crate::paint_bridge::PaintTarget::ALL {
                if let Some(t) = turn("painted_cells", target.key().to_string()) {
                    turn_grid(e.committed_cells_mut(target, gw * gh), gw, gh, t.off as isize);
                }
            }
        }
        if let (Some(m), Some(t)) = (self.forced_lakes.as_mut(), turn("forced_lake_cells", String::new())) {
            turn_grid(m.as_mut_slice(), gw, gh, t.off as isize);
        }
        if let Some(l) = self.colour_paint.as_ref().filter(|_| by.keys().any(|k| k.0 == "colour_mark")) {
            let mut doc = l.layers().clone();
            for (l, layer) in doc.layers.iter_mut().enumerate() {
                let moved = |(i, m): (usize, &ColourMark)| turn("colour_mark", format!("{l}/{i}")).map_or_else(|| vec![m.clone()], |t| t.mark(m, self.map_width_km));
                layer.marks = layer.marks.iter().enumerate().flat_map(moved).collect();
            }
            match ColourPaint::from_layers(doc, crate::colour_paint_bridge::index_margin_km(self.map_width_km, gw)) {
                Ok(l) => self.colour_paint = Some(Arc::new(l)),
                // Only the cap on the number of marks can refuse here: a mark across the new edge counts twice.
                Err(e) => out.push(Flag::stored("colour_marks", "", "", format!("they could not be turned with the map ({e}); they are where they were"))),
            }
        }
        for m in [&mut self.landmark_user_names, &mut self.landmark_kind_overrides] {
            rekey(m, |k, _| turn("landmark_name", k.to_string()).map_or_else(|| k.to_string(), |t| t.landmark_key(k)));
        }
        let towns = Arc::make_mut(&mut self.town_layouts);
        for (tid, row) in &mut towns.rows {
            if let (Some(t), Some([x, y])) = (turn("town", tid.to_string()), town_cell(&row.row)) {
                Arc::make_mut(row).row["recipe"]["cell"] = serde_json::json!([t.col(x), y]);
            }
        }
        out
    }
}

/// The cell a frozen town was laid out at (`entities/town_layouts.json`, `recipe.cell`). Its drawing is relative to that.
fn town_cell(row: &serde_json::Value) -> Option<[usize; 2]> {
    serde_json::from_value(row.get("recipe")?.get("cell")?.clone()).ok()
}

/// Gives every entry of `m` the key `f` answers, which may change the value too.
fn rekey<V>(m: &mut BTreeMap<String, V>, mut f: impl FnMut(&str, &mut V) -> String) {
    *m = std::mem::take(m).into_iter().map(|(k, mut v)| (f(&k, &mut v), v)).collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    use cartalith_terrain::center::shift_grid_x;

    /// A turn by 110 of 256 columns, the offset of the probe's own world.
    const T: Turn = Turn { off: 110, gw: 256 };

    /// Protects: points, cells and grids turn the same way as `shift_grid_x`, which the engine turns the ground with.
    #[test]
    fn a_mark_turns_as_its_ground_does() {
        let mut grid: Vec<u32> = (0..256).collect();
        shift_grid_x(&mut grid, 256, 1, 110);
        for x in [0, 109, 110, 255] {
            assert_eq!(grid[T.col(x)], x as u32);
            assert_eq!(T.x(x as f64 + 0.25), T.col(x) as f64 + 0.25);
            assert_eq!(T.col_before(T.col(x)), x);
        }
    }

    /// Protects: a line over the new edge is broken there, one over the old edge is whole again, others keep their breaks.
    #[test]
    fn a_line_breaks_at_the_new_edge_only() {
        let line = |xs: &[f64], brks: &[usize]| {
            let mut p: Vec<(f64, f64)> = xs.iter().map(|&x| (x, 5.0)).collect();
            let b = T.line(&mut p, brks);
            (p.iter().map(|p| p.0).collect::<Vec<_>>(), b)
        };
        assert_eq!(line(&[108.0, 109.0, 110.0, 111.0], &[]), (vec![254.0, 255.0, 0.0, 1.0], vec![2]));
        assert_eq!(line(&[254.0, 255.0, 0.0, 1.0], &[2]), (vec![144.0, 145.0, 146.0, 147.0], vec![]));
        assert_eq!(line(&[120.0, 121.0, 200.0, 201.0], &[2]), (vec![10.0, 11.0, 90.0, 91.0], vec![2]));
    }

    /// Protects: a selection and a colour mark across the new edge, and the two kinds of key that hold a cell.
    #[test]
    fn what_lies_across_the_new_edge_is_kept() {
        let r = |x, w| Region { x, y: 3, w, h: 4 };
        assert_eq!(T.region(r(120, 20)), (r(10, 20), false));
        assert_eq!(T.region(r(100, 40)), (r(0, 30), true));
        assert_eq!(T.region(r(80, 40)), (r(226, 30), true));

        let mark = |x0: f64, x1: f64| ColourMark {
            shape: MarkShape::Line { points_km: vec![[x0, 1.0], [x1, 1.0]], radius_km: 2.0 },
            rgb: [1, 2, 3], opacity: 1.0, hardness: 1.0, blend: cartalith_spatial::colour_paint::ColourBlend::Replace, land_only: true, emissive: None, strength: None,
        };
        // One kilometre a cell.
        let xs = |m: ColourMark| T.mark(&m, 256.0).iter().map(|c| match &c.shape { MarkShape::Line { points_km, .. } => points_km[0][0], _ => 0.0 }).collect::<Vec<_>>();
        assert_eq!(xs(mark(120.0, 130.0)), vec![10.0]);
        assert_eq!(xs(mark(20.0, 30.0)), vec![166.0]);
        assert_eq!(xs(mark(100.0, 120.0)), vec![-10.0, 246.0]);

        assert_eq!(T.label_key("range|The A|B Hills|10.50|7.00"), "range|The A|B Hills|156.50|7.00");
        assert_eq!(T.landmark_key("peak@169,114"), "peak@59,114");
        assert_eq!((T.label_key("odd"), T.landmark_key("odd")), ("odd".to_string(), "odd".to_string()));
    }
}
