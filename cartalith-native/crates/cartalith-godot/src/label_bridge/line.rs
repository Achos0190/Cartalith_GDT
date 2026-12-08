//! Labels that follow a line (Ruling IT item 2, owner 2026-12-05) across the
//! gdext boundary: the drawn rivers that carry a name, and the per-glyph layout
//! `cartalith_civ::labels::line_label_layout` makes along one of them.
//!
//! A child module for `generate.rs`'s own reason: `label_bridge.rs` stays free
//! of any `godot` dependency, and `lib.rs` is shared with other lanes.
//!
//! Behind `WorldParams::labels_follow_lines` (`DECISIONS.md` section 7p): with
//! it off [`WorldGen::river_label_lines`] answers empty and the shell places
//! no river name and no point-label candidate, so nothing drawn moves.

use godot::prelude::*;

use cartalith_civ::labels::LabelClass;

use crate::WorldGen;

/// The rank `u` (0 the largest river, 1 the least: `river_stroke::visibility_ranks`)
/// a run's mouth must reach for its name to be drawn: rivers whose trunk ranks in
/// the top half of the drawn network's length by discharge. Not a new number: it is
/// the line the network already draws headwaters below
/// (`river_stroke::headwater_weight`'s `HEADWATER_U_LO`, 0.5, Ruling EN item 4),
/// so a river drawn as a headwater is never named on the map. Ruling IU item 9
/// ("river names are generated for major rivers, above a size threshold").
pub const RIVER_LABEL_MAJOR_U: f32 = 0.5;

#[godot_api(secondary)]
impl WorldGen {
    /// Every drawn river that has a name and is major enough to carry it on the
    /// map, for `map_overlay.gd`'s line labels: one dictionary per run,
    /// `{name, points, ranks, pieces, discharge}` plus the water class's type spec
    /// (`size`, `color`, `italic`, `halo_em`, `tracking_em`, as `labels_render_list` stamps it) -- `points` the drawn stroke
    /// in grid cells (`get_rivers()`' `render_points`), `ranks` the discharge
    /// rank `u` at each (what the zoom's visibility law reads), `pieces` the
    /// drawn index ranges as flat `[a, b, ...]` pairs (a stroke is cut where it
    /// crosses a lake), `discharge` the run's peak (the order names compete in).
    ///
    /// Empty when `labels_follow_lines` is off, when rivers carry no names
    /// (`name_unnamed_kinds` off: only names that already exist are placed), and
    /// under `get_rivers()`' own empty conditions. Leaves out a run the map does
    /// not draw (`parallel_of`, no `widths`) and one whose least rank is above
    /// [`RIVER_LABEL_MAJOR_U`]. Read-only; one network trace per call, so the
    /// shell asks once per world (`viewport_host.gd::refresh`).
    ///
    /// Each row also carries `key`, the river's [`crate::label_bridge::auto_key`] (Ruling IT item 2, the rest of Ruling
    /// IU item 9): this call files every returned river as a row of `LabelBridge::rivers`, so the Label tool can rename
    /// and hide it through `auto_label_set` like any generated label; [`Self::river_name_rows`] answers the edits without
    /// a second trace. `name` here is always the generated one. Writes nothing else.
    #[func]
    fn river_label_lines(&mut self) -> Array<VarDictionary> {
        if !self.params.labels_follow_lines {
            return Array::new();
        }
        let Some((rivers, draws)) = self.river_draws(1) else { return Array::new() };
        let Some(names) = self.river_style_names(&rivers) else { return Array::new() };
        // The water class's type spec (the CARTO label panel's, else the shipped defaults): a river's name is set
        // like a lake's, in the same keys `labels_render_list` stamps, so the shell draws both one way.
        let t = self.labels.as_ref().map_or(cartalith_civ::labels::LABEL_TYPOGRAPHY_DEFAULTS[LabelClass::Water.index()], |b| b.typography[LabelClass::Water.index()]);
        let (halo_em, tracking_em) = super::generate::class_multipliers(&t);
        let mut out = Array::new();
        let mut rows: Vec<((u32, u32), cartalith_civ::labels::MapLabel)> = Vec::new();
        // Ruling JK (`LABEL_MANAGER_SCOPE.md` 4.1): each named run's course, for the Label manager's faction rule.
        let mut pts: std::collections::BTreeMap<(u32, u32), Vec<(f64, f64)>> = std::collections::BTreeMap::new();
        for ((r, dr), name) in rivers.iter().zip(draws.iter()).zip(names.iter()) {
            if name.is_empty() || dr.parallel_of.is_some() || dr.widths.is_none() || dr.rp.len() < 2 {
                continue;
            }
            // `ranks` is one per render point; a run with none is unranked, which the map draws at every zoom.
            let least = dr.ranks.iter().copied().fold(f32::INFINITY, f32::min);
            if dr.ranks.len() == dr.rp.len() && least > RIVER_LABEL_MAJOR_U {
                continue;
            }
            // The row the Label tool edits: a water-class label at the mouth cell's centre, the run's type spec, `Fixed`
            // as the line labels draw it (`map_overlay.gd::_place_river_label`), so the form's size is the drawn one (times
            // the phone's map unit there, Ruling JW: `_pin_unit`, 1 on desktop and tablet).
            let (mx, my) = (r.mouth % self.gw.max(1) as u32, r.mouth / self.gw.max(1) as u32);
            let mut lb = cartalith_civ::labels::MapLabel::new(mx as f64 + cartalith_civ::labels::CELL_CENTRE, my as f64 + cartalith_civ::labels::CELL_CENTRE, name.clone());
            lb.class = LabelClass::Water;
            lb.size = t.size;
            lb.size_mode = cartalith_civ::labels::LabelSizeMode::Fixed;
            lb.color = Some(t.ink.to_string());
            let mut d = VarDictionary::new();
            d.set("key", crate::label_bridge::auto_key(&lb).as_str());
            rows.push(((r.head, r.mouth), lb));
            pts.insert((r.head, r.mouth), r.pts.clone());
            d.set("name", name.as_str());
            d.set("points", &dr.rp.iter().map(|&(x, y)| Vector2::new(x as f32, y as f32)).collect::<PackedVector2Array>());
            if dr.ranks.len() == dr.rp.len() {
                d.set("ranks", &dr.ranks.iter().copied().collect::<PackedFloat32Array>());
            }
            d.set("pieces", &dr.pieces.iter().flat_map(|&(a, b)| [a as i32, b as i32]).collect::<PackedInt32Array>());
            d.set("discharge", r.discharge);
            d.set("size", t.size);
            d.set("color", t.ink);
            d.set("italic", t.italic);
            d.set("halo_em", halo_em);
            d.set("tracking_em", tracking_em);
            out.push(&d);
        }
        if let Some(b) = self.labels.as_mut() {
            b.remember_rivers(rows);
            b.river_pts = pts;
        }
        out
    }

    /// Ruling IT item 2 (rest): every river name [`Self::river_label_lines`] last filed, as the Label tool left it:
    /// `{key, text, size, hidden, edited}`, the user's override applied. No trace, so the shell re-reads it after every
    /// label edit, undo and reopen (`viewport_host.gd::refresh_annotations`). Empty with `labels_follow_lines` off or
    /// before the first `river_label_lines`. Never edits anything.
    #[func]
    fn river_name_rows(&self) -> Array<VarDictionary> {
        let Some(b) = self.labels.as_ref() else { return Array::new() };
        let place = b.style.kind_place(crate::label_bridge::LabelKind::River);
        b.rivers
            .iter()
            .map(|(_, base)| {
                let key = crate::label_bridge::auto_key(base);
                let (lb, hidden, edited) = match b.overrides.get(&key) {
                    Some(o) => (&o.label, o.hidden, true),
                    None => (base, false, false),
                };
                let mut d = VarDictionary::new();
                d.set("key", key.as_str());
                d.set("text", lb.name.as_str());
                d.set("size", lb.size);
                d.set("hidden", hidden);
                d.set("edited", edited);
                // LM-3 and LM-6 (`LABEL_MANAGER_SCOPE.md`): the river category's style (`font`, `color`, `size`, `halo_em`,
                // `tracking_em`, `italic`, the cased `text`) and its line offset and other-places choice, each only when set.
                super::style_api::put_row_style(&mut d, &b.row_style(crate::label_bridge::LabelKind::River, lb, Some(base)), &lb.name);
                super::style_api::put_row_place(&mut d, &place, crate::label_bridge::LabelKind::River);
                d
            })
            .collect()
    }

    /// The share `f` of the drawn river network the zoom shows at `ppc` screen
    /// pixels per grid cell (`river_stroke::visible_share`, the same law the map
    /// shader fades rivers by): a point whose rank `u` is at most `f` is drawn at
    /// full strength, so the shell names a river only along such points.
    #[func]
    fn river_label_visible_share(&self, ppc: f64) -> f64 {
        crate::river_stroke::visible_share(ppc as f32) as f64
    }

    /// The rest of Ruling IT item 2 (Ruling IU item 9): the line each generated lake and ridge name may follow, for
    /// `map_overlay.gd`'s live label pass. One dictionary per name: `{key, kind, points, ax, ay}` plus `width` for a
    /// lake -- `key` the generated row's [`crate::label_bridge::auto_key`] (what `labels_render_list` stamps on it, so
    /// the Label tool's rename, size and hide reach the same row), `kind` `"lake"`, `"ridge"` or `"range"`, `points` the line in
    /// grid cells, `ax`/`ay` the generated anchor (a row the user moved off it is drawn at its point), `width` the
    /// lake's narrowest width across the line in cells (a name taller than that is not laid along it).
    ///
    /// A lake's line is `cartalith_civ::labels::lake_axis_line` over the drawn lake under the generated label's anchor
    /// (`lake_label_anchors` guarantees the anchor is on its lake); a ridge's is `crest_line` from its landmark's
    /// cell over the height field; a named major range's (Ruling JI) is its spine as the labelling run kept it
    /// (`LabelBridge::ranges`, matched by the row's anchor). Empty when `labels_follow_lines` is off, before a labelling pass, or with no
    /// generated world. Read-only: one flood fill per named lake and one short walk per named ridge, so the shell asks
    /// only when the generated rows change (`map_overlay.gd::_sync_follow_lines`). Must never change a label.
    #[func]
    fn follow_label_lines(&self) -> Array<VarDictionary> {
        let mut out = Array::new();
        if !self.params.labels_follow_lines {
            return out;
        }
        let Some(generated) = self.labels.as_ref().and_then(|b| b.generated.as_ref()) else { return out };
        let Some(f) = self.sample_refs() else { return out };
        let (gw, gh) = (f.gw, f.gh);
        let cell = |x: f64, y: f64| -> Option<usize> {
            let (cx, cy) = ((x - cartalith_civ::labels::CELL_CENTRE).round(), (y - cartalith_civ::labels::CELL_CENTRE).round());
            (cx >= 0.0 && cy >= 0.0 && (cx as usize) < gw && (cy as usize) < gh).then(|| cy as usize * gw + cx as usize)
        };
        let water = if generated.labels.iter().any(|l| l.class == LabelClass::Water) { self.drawn_water_classification() } else { None };
        // Ruling JI: each named range's spine, by its row's anchor (`LabelBridge::ranges`).
        let ranges = self.labels.as_ref().map_or(&[][..], |b| b.ranges.as_slice());
        let ridges: Vec<(usize, usize)> = self
            .landmark_store
            .last
            .as_ref()
            .map_or_else(Vec::new, |r| r.landmarks.iter().filter(|l| l.kind == "ridge").map(|l| (l.x, l.y)).collect());
        for lb in &generated.labels {
            let Some(i) = cell(lb.x, lb.y) else { continue };
            let range_pts = ranges.iter().find(|(a, _)| *a == (lb.x, lb.y)).map(|(_, pts)| pts);
            let (kind, line) = match lb.class {
                LabelClass::Water => {
                    let Some(w) = water.as_deref().filter(|w| w.len() >= gw * gh && w[i] == 2) else { continue };
                    ("lake", cartalith_civ::labels::lake_axis_line(&lake_cells(w, gw, gh, i), gw))
                }
                LabelClass::Landmark if range_pts.is_some() => {
                    ("range", range_pts.map(|pts| cartalith_civ::labels::FollowLine { points: pts.clone(), width: None }))
                }
                LabelClass::Landmark if ridges.contains(&(i % gw, i / gw)) => {
                    ("ridge", cartalith_civ::labels::crest_line(f.field, gw, gh, f.sea_level, i % gw, i / gw))
                }
                _ => continue,
            };
            let Some(line) = line else { continue };
            let mut d = VarDictionary::new();
            d.set("key", crate::label_bridge::auto_key(lb).as_str());
            d.set("kind", kind);
            d.set("points", &line.points.iter().map(|&(x, y)| Vector2::new(x as f32, y as f32)).collect::<PackedVector2Array>());
            d.set("ax", lb.x);
            d.set("ay", lb.y);
            if let Some(w) = line.width {
                d.set("width", w);
            }
            out.push(&d);
        }
        out
    }

    /// `cartalith_civ::labels::line_label_layout` for one stretch: `points` and
    /// `advances` in the same units (the shell passes local pixels), `offset`
    /// the distance off the line to the left of the reading direction.
    /// Answers `[x, y, angle, ...]` per glyph, or an empty array when no stretch
    /// carries the name (never a partial label). Pure.
    #[func]
    fn line_label_layout(&self, points: PackedVector2Array, advances: PackedFloat64Array, offset: f64) -> PackedFloat64Array {
        let line: Vec<(f64, f64)> = points.as_slice().iter().map(|p| (p.x as f64, p.y as f64)).collect();
        match cartalith_civ::labels::line_label_layout(&line, advances.as_slice(), offset) {
            Some(g) => g.iter().flat_map(|c| [c.x, c.y, c.angle]).collect(),
            None => PackedFloat64Array::new(),
        }
    }
}

/// Every cell of the drawn lake (`water` value `2`) holding cell `start`, 4-connected and not wrapping: the same
/// component rule `cartalith_civ::labels::lake_features` names lakes by, so the line is over the lake that was named.
/// Ascending order. Pure.
fn lake_cells(water: &[u8], gw: usize, gh: usize, start: usize) -> Vec<usize> {
    let mut seen = std::collections::BTreeSet::from([start]);
    let mut stack = vec![start];
    while let Some(i) = stack.pop() {
        let (x, y) = (i % gw, i / gw);
        let nbs = [(x > 0).then(|| i - 1), (x + 1 < gw).then(|| i + 1), (y > 0).then(|| i - gw), (y + 1 < gh).then(|| i + gw)];
        for j in nbs.into_iter().flatten() {
            if water[j] == 2 && seen.insert(j) {
                stack.push(j);
            }
        }
    }
    seen.into_iter().collect()
}

/// Tests of the lake-cell flood that a named lake's label line is drawn over.
#[cfg(test)]
mod tests {
    /// Protects: a named lake's line is drawn over that lake only: the flood stops at land and does not cross to a
    /// lake touching it diagonally (`lake_features`' 4-connected rule). MUTATION: adding the diagonal neighbours joins
    /// the two lakes.
    #[test]
    fn lake_cells_takes_one_four_connected_lake() {
        // 0 land, 2 lake: a 2x2 lake and a lake touching it only at a corner.
        #[rustfmt::skip]
        let w = [
            2, 2, 0, 0,
            2, 2, 0, 0,
            0, 0, 2, 2,
            0, 0, 1, 2,
        ];
        assert_eq!(super::lake_cells(&w, 4, 4, 5), vec![0, 1, 4, 5]);
        assert_eq!(super::lake_cells(&w, 4, 4, 15), vec![10, 11, 15]);
    }
}
