//! FX-08a, Ruling LC items 22, 26 and 27: **"Center landmasses" turns everything of the user's along with the land, at the
//! moment it is pressed**, and a same-seed regenerate applies the turn to the new ground.
//!
//! At the button ([`WorldGen::turn_world`]) every mark moves by the same number of columns as the ground: labels, icons, pins,
//! ways, journeys, paint, colour marks, forced lakes, drafts, conflicts, frozen towns. The settlement layer comes off the map,
//! as it always did, and is held, turned, until a regenerate puts it back ([`WorldGen::turned_civ`]). What cannot be moved
//! whole is left or cut, and reported.
//!
//! So whatever a regenerate finds stands on the turned map already and is **not moved again**. Only what the generator makes
//! afresh has to be turned: the ground, by the recorded number of columns ([`turn_ground`]), and the settlements. The number
//! is the recorded one, not a new search for the emptiest column: another sea level could give another column, and the marks
//! would then stand wrong. The settlements are placed on the ground as generated and turned with it: placed on the turned
//! ground, most would stand elsewhere (measured: 1 of 13 at its own place), because placement is not the same in every
//! column.
//!
//! Nothing in the regenerate's half may build a Godot value: it runs on the shell's worker thread.

use crate::regen_keep::{self as rk, Flag, HeightLog, HeightOp};
use crate::sculpt_bridge::SculptEditor;
use crate::town_layout_bridge::FrozenTown;
use crate::{CivData, WorldGen};
use cartalith_civ::timeline::TerritoryFrame;
use cartalith_civ::travel_library::Journey;
use cartalith_civ::Continent;
use cartalith_engine::center::turn_grid;
use cartalith_engine::WorldState;
use cartalith_spatial::colour_paint::{ColourMark, MarkShape};
use cartalith_spatial::{PassBuffer, Region, Stamp};
use cartalith_vault::links::{self, EntityKind, LinkStore};
use cartalith_vault::timelines::EventsDoc;
use std::collections::BTreeMap;
use std::sync::Arc;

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

    /// A draft's stamps turned, each once or, across the new edge, on both sides. `at` moves a stamp by whole columns.
    fn draft<S: Stamp + Clone>(self, d: &mut PassBuffer<S>, at: impl Fn(&mut S, f64)) {
        let (w, h) = (d.width(), d.height());
        let mut out = PassBuffer::new(w, h, d.tile_size());
        for e in d.entries() {
            for dx in [-(self.off as f64), (self.gw - self.off) as f64] {
                let mut s = e.stamp.clone();
                at(&mut s, dx);
                let b = s.bounds(w, h);
                if b.w > 0 && b.h > 0 {
                    let i = out.push(s);
                    out.set_hidden(i, e.hidden);
                }
            }
        }
        *d = out;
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

    /// Turns a journey: its route and the stops the user accepted on it, which hold their own places.
    fn journey(self, j: &mut Journey) {
        j.route.breaks = self.line(&mut j.route.points, &j.route.breaks);
        j.resupply_stops.iter_mut().for_each(|s| s.x = self.x(s.x));
    }

    /// Turns a frozen town: the cell it was laid out at, to which its drawing is relative, and where its pins were.
    fn town(self, row: &mut FrozenTown) {
        if let Some([x, y]) = town_cell(&row.row) {
            row.row["recipe"]["cell"] = serde_json::json!([self.col(x), y]);
        }
        for a in row.anchors.values_mut() {
            a.at.0 = (a.at.0 - self.off as i64 * ANCHOR_UNITS).rem_euclid(self.gw as i64 * ANCHOR_UNITS);
        }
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
            HeightOp::Turn { offset } => {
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
    /// Turns the uncommitted sculpt strokes and gives the editor the turned ground's locks. No editor, no draft.
    pub(crate) fn turn_sculpt_draft(&mut self, offset: usize) {
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let Some(crate::WorldSource::Generated(ws)) = self.source.as_ref() else { return };
        if let Some(e) = self.sculpt.as_mut() {
            let fresh = SculptEditor::new(gw, gh, ws.river_mask.clone(), ws.river_floor.clone(), e.seed);
            (e.water, e.tracker) = (fresh.water, fresh.tracker);
            Turn { off: offset, gw }.draft(&mut e.draft, |s, dx| s.points.iter_mut().for_each(|p| p.x += dx));
            e.points.clear();
            e.selection.clear();
        }
    }

    /// Turns the world's belongings by `offset` columns; the ground has just been turned. Returns a row for each thing that
    /// could not be moved whole. Must be called once for each turn of the ground, and by nothing but the button.
    pub(crate) fn turn_world(&mut self, offset: usize) -> Vec<Flag> {
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let t = Turn { off: offset, gw };
        self.height_log.commit(HeightOp::Turn { offset });

        // Moved first and turned where it lies: whatever could fail in between leaves it held, never lost.
        if let Some(c) = self.civ.take() {
            self.turned_civ = Some(c);
        }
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
            t.draft(&mut e.territory_draft, |s, dx| s.cx += dx as i64);
        }
        self.turn_marks(t, gh)
    }

    /// The marks' half of [`Self::turn_world`]: each moves to where its land is now. Everything else about it stays, its id
    /// first of all.
    fn turn_marks(&mut self, t: Turn, gh: usize) -> Vec<Flag> {
        let gw = t.gw;
        let mut out = Vec::new();
        let filed = self.mark_note_ids();
        if let Some(e) = self.labels.as_mut() {
            // The last labelling run's own labels name the layer that is off the map; the next run makes new ones.
            e.forget_generated();
            e.labels.iter_mut().for_each(|l| l.x = t.x(l.x));
            rekey(&mut e.overrides, |k, o| {
                o.label.x = t.x(o.label.x);
                t.label_key(k)
            });
            rekey(&mut e.style.locks, |k, at| {
                at.0 = t.x(at.0);
                t.label_key(k)
            });
        }
        self.icons.iter_mut().flat_map(|e| e.icons.iter_mut()).for_each(|c| c.x = t.x(c.x));
        self.pois.iter_mut().for_each(|q| q.x = t.x(q.x));
        for m in [&mut self.landmark_user_names, &mut self.landmark_kind_overrides] {
            rekey(m, |k, _| t.landmark_key(k));
        }
        for c in &mut self.conflicts.conflicts {
            c.anchor_at.0 = t.x(c.anchor_at.0);
            if !t.line(&mut c.points, &[]).is_empty() {
                out.push(Flag::stored("conflict", c.id, &c.name, "it lies across the turned map's edge, so its line runs over the whole map"));
            }
        }

        if let Some(e) = self.infra.as_mut() {
            e.turn_drafts(|x| t.x(x));
            e.ways.iter_mut().for_each(|w| w.brks = t.line(&mut w.pts, &w.brks));
            e.routes.iter_mut().for_each(|r| r.brks = t.line(&mut r.pts, &r.brks));
            e.journeys.iter_mut().for_each(|j| t.journey(j));
            if let Some((r, cut)) = e.region.map(|r| t.region(r)) {
                e.region = Some(r);
                if cut {
                    out.push(Flag::stored("region", "", "", "it lay across the turned map's edge, so only its wider part is selected"));
                }
            }
        }

        if let Some(l) = self.colour_paint.as_ref() {
            let mut doc = l.layers().clone();
            for layer in &mut doc.layers {
                layer.marks = layer.marks.iter().flat_map(|m| t.mark(m, self.map_width_km)).collect();
            }
            // Only the cap on the number of marks can refuse here: a mark across the new edge counts twice.
            if let Err(e) = self.colour_paint_install_layers(Some(doc)) {
                out.push(Flag::stored("colour_marks", "", "", format!("they could not be turned with the map ({e}); they are where they were")));
            }
        }

        // Forced lakes before the paint: its land-only gate is the water as it lies now, forced lakes included.
        if let Some(m) = self.forced_lakes.as_mut() {
            turn_grid(m.as_mut_slice(), gw, gh, t.off as isize);
            self.forced_lakes_epoch = self.forced_lakes_epoch.wrapping_add(1);
        }
        if self.paint.is_some() {
            let gate = self.loaded_water_mask(gw * gh);
            if let Some(e) = self.paint.as_mut() {
                e.turn(gate, |cells| turn_grid(cells, gw, gh, t.off as isize), |d| t.draft(d, |s, dx| s.cx += dx as i64));
            }
        }

        let towns = Arc::make_mut(&mut self.town_layouts);
        for row in towns.rows.values_mut() {
            t.town(Arc::make_mut(row));
        }

        for ((kind, was), (_, now)) in filed.into_iter().zip(self.mark_note_ids()) {
            refile_notes(&mut self.vault.store, &mut self.vault.events, kind, &was.into_iter().zip(now).collect());
        }
        let notes = self.vault.store.links.iter().filter(|l| l.entity_kind.known() == Some(EntityKind::Landmark)).count();
        if notes > 0 {
            out.push(Flag::stored("link", "", "", format!("{notes} note(s) on landmarks are kept, but a landmark is known by its place, so they open nothing until you attach them again")));
        }
        out
    }

    /// The number the notes on each label, then on each icon, are filed under, in list order. It is made from the mark's
    /// place (Ruling EQ item 2), so it is another one after the turn.
    fn mark_note_ids(&self) -> [(EntityKind, Vec<i64>); 2] {
        let labels = self.labels.iter().flat_map(|e| &e.labels).map(|l| links::label_entity_id(l.x, l.y)).collect();
        let icons = self.icons.iter().flat_map(|e| &e.icons).map(|c| links::icon_entity_id(c.x, c.y)).collect();
        [(EntityKind::Label, labels), (EntityKind::Icon, icons)]
    }
}

/// Files everything that names a mark of `kind` under its new number (`moves`: old, new): its notes, map pictures, timeline
/// choices and imported events. What names a mark that is not in `moves` stays as it is.
fn refile_notes(store: &mut LinkStore, events: &mut EventsDoc, kind: EntityKind, moves: &BTreeMap<i64, i64>) {
    store.reassign_entities(kind, moves);
    rekey(&mut store.snapshots, |key, _| match rk::key_id(key, kind.as_str()).and_then(|id| moves.get(&id)) {
        // `label:7|local`: the radius stays.
        Some(to) => format!("{}{}", links::entity_key(kind, *to), &key[key.find('|').unwrap_or(key.len())..]),
        None => key.to_string(),
    });
    let refile = |k: Option<&str>, id: &mut Option<i64>| {
        if k == Some(kind.as_str()) && let Some(to) = id.and_then(|i| moves.get(&i)) {
            *id = Some(*to);
        }
    };
    store.timelines.iter_mut().for_each(|d| refile(d.entity_kind.as_deref(), &mut d.entity_id));
    events.events.iter_mut().for_each(|e| refile(Some(&e.entity_kind), &mut e.entity_id));
}

/// [`crate::town_layout_bridge::StoredAnchor::at`] counts thousandths of a cell.
const ANCHOR_UNITS: i64 = 1000;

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
    /// Protects: a journey turns whole: route, the break at the new edge, and the resupply stops the user accepted.
    #[test]
    fn a_journeys_stops_turn_with_its_route() {
        use cartalith_civ::travel_library::JourneyRoute;
        let stop = |x: f64| cartalith_civ::JpAcceptedStop { key: "k".into(), kind: "settlement".into(), name: "S".into(), x, y: 5.0 };
        let mut j = Journey {
            id: 1, name: String::new(), party_preset: String::new(), start_year: 0, start_day: None, plan: None,
            route: JourneyRoute { points: vec![(108.0, 5.0), (111.0, 5.0)], breaks: vec![], length_km: 3.0, mode: cartalith_civ::tools::RouteMode::Land },
            resupply_stops: vec![stop(109.0), stop(110.5)],
        };
        T.journey(&mut j);
        assert_eq!((j.route.points, j.route.breaks), (vec![(254.0, 5.0), (1.0, 5.0)], vec![1]));
        assert_eq!(j.resupply_stops.iter().map(|s| s.x).collect::<Vec<_>>(), vec![255.0, 0.5]);
    }

    /// Protects: a frozen town turns with its land: its cell and its pins, across the edge too; nothing else of it moves.
    #[test]
    fn a_frozen_town_turns_with_its_pins() {
        use crate::town_layout_bridge::StoredAnchor;
        use cartalith_civ::town_freeze::{Anchor, FeatKind};
        let pin = |x: i64| StoredAnchor { a: Anchor { kind: FeatKind::Ground, fid: None, off: (3, 4), tag: String::new(), u: None }, at: (x, 2000), detached: false };
        let row = serde_json::json!({"id": 5, "recipe": {"cell": [120, 9], "pop": 7}});
        let mut t = FrozenTown { id: 5, row, layout: None, problem: None, anchors: BTreeMap::from([(1, pin(120_500)), (2, pin(109_250))]) };
        T.town(&mut t);
        assert_eq!(t.row, serde_json::json!({"id": 5, "recipe": {"cell": [10, 9], "pop": 7}}));
        assert_eq!(t.anchors.values().map(|a| a.at).collect::<Vec<_>>(), vec![(10_500, 2000), (255_250, 2000)]);
    }

    /// Protects: everything filed under a mark's number follows it when all marks move at once: a mark that lands where
    /// another stood takes only its own along. Other kinds under the same number stay.
    #[test]
    fn what_is_filed_under_a_mark_follows_it() {
        let mut store = LinkStore::default();
        for (key, rel) in [("label:1", "a.png"), ("label:2", "b.png"), ("settlement:1", "c.png")] {
            store.set_snapshot(key, "local", rel);
        }
        let decision = |kind: &str, id: i64| {
            serde_json::from_value(serde_json::json!({"vault_id": "v", "relative_path": "N.md", "form": "chronos", "ordinal": 0,
                "block_hash": "h", "decision": "link", "entity_kind": kind, "entity_id": id})).expect("a decision")
        };
        store.timelines = vec![decision("label", 1), decision("settlement", 1), decision("label", 9)];
        refile_notes(&mut store, &mut EventsDoc::default(), EntityKind::Label, &BTreeMap::from([(1, 2), (2, 3)]));
        let kept: Vec<(&str, &str)> = store.snapshots.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        assert_eq!(kept, vec![("label:2|local", "a.png"), ("label:3|local", "b.png"), ("settlement:1|local", "c.png")]);
        assert_eq!(store.timelines.iter().map(|d| d.entity_id).collect::<Vec<_>>(), vec![Some(2), Some(1), Some(9)]);
    }

    /// Protects: a recorded year turns with the layer, in both ways its borders are kept.
    #[test]
    fn a_recorded_years_borders_turn() {
        let t = Turn { off: 1, gw: 3 };
        let mut c = crate::civ_timeline_tests::empty_civ(Vec::new(), vec![0; 6]);
        c.civ_add_year(1);
        c.civ_add_year(2);
        c.timeline[0].territory = TerritoryFrame::Key(vec![1, 2, 3, 4, 5, 6]);
        c.timeline[1].territory = TerritoryFrame::Delta { base_year: 1, cells: vec![(0, 9), (4, 8)] };
        let land = |cells, x| Continent { id: 1, name: "Great".into(), cells, min_x: x, min_y: 0, max_x: x, max_y: 1, cx: 0.0, cy: 0.0, faction: 0 };
        c.continents = vec![land(100, 2)];
        t.layer(&mut c, 2, &[land(101, 1)]);
        assert_eq!((c.continents[0].cells, c.continents[0].min_x), (101, 1), "a landmass is followed to where it lies now");
        assert_eq!(cartalith_civ::timeline::civ_territory_at(&c.timeline, 1), Some(vec![2, 3, 1, 5, 6, 4]));
        assert_eq!(cartalith_civ::timeline::civ_territory_at(&c.timeline, 2), Some(vec![2, 3, 9, 8, 6, 4]));
        assert!(c.territory.is_empty(), "made again with the next world, not carried");
    }
}
