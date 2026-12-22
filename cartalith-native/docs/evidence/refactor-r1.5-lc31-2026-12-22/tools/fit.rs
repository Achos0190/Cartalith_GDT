//! LC-31's check that the rivers the app draws lie in the beds the carve cut. Wired into a throw-away library by `wire.py`; called from
//! `app_tiles.gd`. Reads the drawn geometry the tiles are painted from (`WorldGen::river_geometry`) and the world's own height.
use crate::*;

#[godot_api(secondary)]
impl WorldGen {
    /// One line per stream order: how the drawn water lies over the land, on a section across the line at every second point.
    #[func]
    fn v_fit(&self) -> GString {
        let (Some(g), Some(WorldSource::Generated(ws))) = (self.river_geometry(), self.source.as_ref()) else { return GString::from("none") };
        let (w, h) = (self.gw as usize, self.gh as usize);
        let unit = self.params.peak_m / (1.0 - ws.sea_level);
        let water = self.drawn_water_classification().unwrap();
        // Per order: cells from the line to the lowest ground of the section; the drawn water's width against the level bed's (ground
        // within a metre of the lowest); how far the ground under the drawn water rises over the lowest, m.
        let mut by: std::collections::BTreeMap<i16, [Vec<f64>; 4]> = Default::default();
        for run in &g.runs {
            for k in (1..run.pts.len().saturating_sub(1)).step_by(2) {
                let ((x, y), (ax, ay), (bx, by_)) = (run.pts[k], run.pts[k - 1], run.pts[k + 1]);
                let (tx, ty) = (f64::from(bx - ax), f64::from(by_ - ay));
                let len = tx.hypot(ty);
                if len == 0.0 { continue; }
                let half = f64::from(run.widths[k]) / 2.0;
                let reach = half + 3.0;
                let at = |s: f64| -> Option<usize> {
                    let (cx, cy) = ((f64::from(x) - ty / len * s).floor(), (f64::from(y) + tx / len * s).floor());
                    (cx >= 0.0 && cy >= 0.0 && cx < w as f64 && cy < h as f64).then(|| cy as usize * w + cx as usize)
                };
                if at(0.0).is_none_or(|i| water[i] != 0) { continue; }
                let n = (reach * 4.0).ceil() as i64;
                let sec: Vec<(f64, f64)> = (-n..=n).filter_map(|j| { let s = j as f64 / 4.0; at(s).map(|i| (s, (f64::from(ws.field[i]) - ws.sea_level) * unit)) }).collect();
                // The nearest of the lowest: the bed can be level over several cells.
                let low = sec.iter().map(|c| c.1).fold(f64::MAX, f64::min);
                let bed: Vec<f64> = sec.iter().filter(|c| c.1 <= low + 1.0).map(|c| c.0.abs()).collect();
                let rise = sec.iter().filter(|c| c.0.abs() <= half).map(|c| c.1 - low).fold(0.0, f64::max);
                let e = by.entry(run.orders[k].min(6)).or_default();
                e[0].push(bed.iter().copied().fold(f64::MAX, f64::min));
                e[1].push(half * 2.0);
                e[2].push(bed.len() as f64 / 4.0);
                e[3].push(rise);
            }
        }
        let q = |v: &mut Vec<f64>, p: f64| { v.sort_by(f64::total_cmp); v[((v.len() - 1) as f64 * p) as usize] };
        let mut out = String::new();
        for (o, mut v) in by {
            let n = v[0].len();
            let on = v[0].iter().filter(|d| **d <= 1.0).count() as f64 / n as f64;
            out += &format!("order {o} sections {n} | line to the lowest ground, cells: median {:.2} p95 {:.2}, within one cell {:.1} % | drawn width {:.2} cells, level bed {:.2} | ground under the water above the lowest, m: median {:.0} p95 {:.0}\n", q(&mut v[0], 0.5), q(&mut v[0], 0.95), on * 100.0, q(&mut v[1], 0.5), q(&mut v[2], 0.5), q(&mut v[3], 0.5), q(&mut v[3], 0.95));
        }
        GString::from(out.as_str())
    }
}
