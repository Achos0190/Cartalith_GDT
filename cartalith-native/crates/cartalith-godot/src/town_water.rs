//! The session's side of the map's drawn water: what [`WorldGen`] caches of it, and the inputs it is built from.
//!
//! The point test, its build and the setback's switches name no Godot type and stand in `cartalith-render`'s
//! `town_water_core.rs` (`REFACTOR_PLAN.md`, T3-b); this module passes their names on.
//!
//! **Must never** decide where water is: a rule here would be a second one beside the tiles' own.

pub(crate) use cartalith_render::town_water_core::*;
use crate::{WorldGen, WorldSource};

impl WorldGen {
    /// The map's drawn lake and sea for the world as it stands ([`DrawnWater`]), cached under `drawn_water_key` (one
    /// priority flood and one shore pass per world state). `None` before a world and for a loaded save, which lays
    /// out no town.
    pub(crate) fn town_water(&self) -> Option<std::sync::Arc<DrawnWater>> {
        if let Some(w) = self.town_water_cached() {
            return Some(w);
        }
        let Some(WorldSource::Generated(ws)) = self.source.as_ref() else { return None };
        let w = build_town_water(&self.water_in(ws))?;
        *self.town_water_cache.borrow_mut() = Some((self.drawn_water_key(), w.clone()));
        Some(w)
    }

    /// [`Self::town_water`]'s cache, read and never built: the drawn water for the world as it stands when it is
    /// already there (Ruling HU, 2026-11-29: the markers' job builds it on its own thread when it is not).
    pub(crate) fn town_water_cached(&self) -> Option<std::sync::Arc<DrawnWater>> {
        let key = self.drawn_water_key();
        self.town_water_cache.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, w)| w.clone())
    }

    /// What [`build_town_water`] reads, from the live world: the one place the in-place build takes its inputs from
    /// (the markers' job takes the same ones, owned, in `bank_site::Cold`).
    fn water_in<'a>(&'a self, ws: &'a cartalith_engine::WorldState) -> WaterIn<'a> {
        WaterIn {
            field: &ws.field,
            rainfall: &ws.rainfall,
            flow: &ws.flow_discharge,
            temperature: &ws.temperature,
            volcanoes: ws.volcanoes.as_deref().map(|v| v.as_slice()),
            forced: self.forced_lakes.as_deref(),
            lake_balance: self.params.lake_balance,
            lake_inflow_fill: self.params.lake_inflow_fill,
            gw: self.gw.max(0) as usize,
            gh: self.gh.max(0) as usize,
            sea_level: self.sea_level,
            world: self.world,
        }
    }

    /// **Ruling HS: the setback's hazard fields** for the world as it stands (`cartalith_civ::setback::SetbackFields`:
    /// the flood field, the wetland mask and the landform classes, about 65 ms at 2 048 x 1 311), cached under
    /// `drawn_water_key` (the terrain, climate and sea level they are built from), the peak and the two switches.
    /// `None` with both `urban_coastal_setback` and `urban_floodplain_setback` off (every town is laid out as
    /// before), before a world and for a loaded save.
    pub(crate) fn setback_fields(&self) -> Option<std::sync::Arc<cartalith_civ::setback::SetbackFields>> {
        let key = self.setback_key()?;
        if let Some(f) = self.setback_cached(&key) {
            return Some(f);
        }
        let (Some(WorldSource::Generated(ws)), Some(civ)) = (self.source.as_ref(), self.civ.as_ref()) else { return None };
        let (gw, gh) = (self.gw.max(0) as usize, self.gh.max(0) as usize);
        let f = std::sync::Arc::new(cartalith_civ::setback::SetbackFields::build(
            &ws.field, &ws.flow_discharge, &ws.temperature, &ws.rainfall, &civ.water_bodies, gw, gh, self.sea_level, self.world, self.map_width_km, self.params.peak_m, setback_switches(&self.params),
        ));
        *self.setback_cache.borrow_mut() = Some((key, f.clone()));
        Some(f)
    }

    /// [`Self::setback_fields`]' cache key (every switch of [`setback_switches`] is in it), `None` with both switches off (every town is laid out as before).
    pub(crate) fn setback_key(&self) -> Option<String> {
        let sw = setback_switches(&self.params);
        (sw.coast || sw.river).then(|| format!("{};p{};{sw:?}", self.drawn_water_key(), self.params.peak_m.to_bits()))
    }

    /// [`Self::setback_fields`]' cache for `key` ([`Self::setback_key`]), read and never built.
    pub(crate) fn setback_cached(&self, key: &str) -> Option<std::sync::Arc<cartalith_civ::setback::SetbackFields>> {
        self.setback_cache.borrow().as_ref().filter(|(k, _)| k == key).map(|(_, f)| f.clone())
    }

    /// [`Self::town_water`] for the town layout: `None` with the `civ.bank_sites` switch off, so a world made
    /// before Ruling HN keeps the reference's lake and sea test until the switch is turned on.
    pub(crate) fn town_map_water(&self) -> Option<std::sync::Arc<DrawnWater>> {
        self.params.civ.bank_sites.then(|| self.town_water()).flatten()
    }
}

/// Tests of the drawn-water point test against the deep-zoom tiles' own water mask. Test code only.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::{lod_bridge, render, sea_live_bridge};

    /// Protects: Ruling HN's premise: [`DrawnWater::class_at`] is the water the map's deep-zoom tiles draw
    /// (`lod_bridge::synthesize_tile_water_mask`, the renderer's own `tile_water_class`), pixel for pixel, on a world
    /// with a sea, a lake with a smooth shore band, and land. Every pixel of every level-3 tile is compared; the
    /// counts of each class and of lake-band pixels (a lake cell beside a land cell) are the positive controls.
    /// Mutating the sea test, the corner counts, the shore's sign or the half-cell frame turns it red.
    #[test]
    fn the_point_test_is_the_tiles_own_water_mask() {
        let (gw, gh) = (96usize, 72usize);
        let sea = 0.42f64;
        // A west-to-east ramp (sea in the west third) with a pit in the east that pools a lake, and a ripple so the
        // shores are not straight. Fixture judgement.
        let field: Vec<f32> = (0..gw * gh)
            .map(|k| {
                let (x, y) = ((k % gw) as f64, (k / gw) as f64);
                let pit = 0.30 * (-((x - 70.0).powi(2) + (y - 36.0).powi(2)) / 60.0).exp();
                (0.25 + 0.5 * x / gw as f64 + 0.03 * (x * 0.7).sin() * (y * 0.5).cos() - pit) as f32
            })
            .collect();
        let temp = vec![12.0f32; gw * gh];
        let rain = vec![0.6f32; gw * gh];
        let a = render::TerrainAppearance::default();
        assert!(a.smooth_shores, "the default look draws the smooth shore this test is about");
        let pre = render::GridPrecompute::build(&field, &temp, &rain, Some(&field), gw, gh, sea, false, &a, Some(800.0));
        let ctx = render::RenderCtx::from_precomputed(&field, &temp, &rain, Some(&field), gw, gh, sea, false, 55.0, 5.0, a, &pre).expect("context");
        let tf = render::TileFields::new(&ctx, None);
        // As `WorldGen::town_water` builds it.
        let b = sea_live_bridge::water_bodies_at(&field, &rain, gw, gh, sea, false, None, None, None);
        let shore = render::shore_field_forced_with(&field, &b.classification, &b.fill_level, &rain, true, None, gw, gh, sea, false);
        let dw = DrawnWater::new(std::sync::Arc::from(b.classification.clone()), shore, gw, gh, sea).expect("drawn water");
        let z = 3;
        let n = lod_bridge::tiles_per_axis(z) as i32;
        let (mut seen, mut diff, mut band) = ([0usize; 3], 0usize, 0usize);
        for row in 0..n {
            for col in 0..n {
                let mask = lod_bridge::synthesize_tile_water_mask(&ctx, &tf, z, col, row, 7).expect("tile mask");
                let tb = lod_bridge::tile_bounds(gw, gh, z, col, row).expect("bounds");
                let (w, h) = lod_bridge::tile_size_px(gw, gh, z);
                assert_eq!(mask.len(), w * h);
                for y in 0..h {
                    for x in 0..w {
                        let (wx, wy) = (tb.x + x as f64 * tb.w / (w - 1) as f64, tb.y + y as f64 * tb.h / (h - 1) as f64);
                        let got = dw.class_at(&field, wx, wy);
                        seen[got as usize] += 1;
                        diff += usize::from(got != mask[y * w + x]);
                        let (cx, cy) = ((wx as usize).min(gw - 2), (wy as usize).min(gh - 2));
                        let lakes = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().filter(|&&(i, j)| b.classification[(cy + j) * gw + cx + i] == LAKE).count();
                        band += usize::from(lakes > 0 && lakes < 4);
                    }
                }
            }
        }
        assert!(seen[LAND as usize] > 1000 && seen[SEA as usize] > 1000 && seen[LAKE as usize] > 1000, "land, sea and lake must all be drawn: {seen:?}");
        assert!(band > 1000, "the smooth lake band must be crossed: {band} pixels");
        assert_eq!(diff, 0, "the point test disagrees with the tiles' water mask on {diff} pixels");
    }
}
