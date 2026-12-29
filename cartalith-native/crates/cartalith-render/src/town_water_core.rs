//! **Ruling HN (owner, 2026-11-23): where the map draws lake and sea**, as a
//! point test, so a town's lake and sea edges are the map's and a census can
//! measure a town's footprint against them.
//!
//! The map decides water per pixel in `render::tile_water_class`: sea where
//! the height is under sea level, else lake by `render::is_lake_pixel`, whose
//! smooth band (the default look's `smooth_shores`) is water where the
//! bilinear of the four corner cells' shore depth is positive (all four
//! corners lake is water outright, none is land). The deep-zoom amplifier
//! never moves a pixel across sea level (`render::tile_water_differs`' doc),
//! so a pixel's sea side is its bilinear base's. [`DrawnWater::class_at`] is
//! that rule from the same inputs (`WorldGen::drawn_water_bodies`, forced
//! lakes included; `render::shore_field_forced_with`, the field
//! `map_shore.gdshader` contours), and
//! `town_water.rs`'s `the_point_test_is_the_tiles_own_water_mask` (`cartalith-godot`) holds it to
//! `lod_bridge::synthesize_tile_water_mask`.
//!
//! **The default look's rule, whatever look is on**: a town layout is cached,
//! hashed and frozen in a save, so it must read nothing a view can change
//! (the same reason `bank_site::town_origin` reads the river's ground width).
//! A look with `smooth_shores` off draws cell-shaped lakes the town does not
//! follow.
//!
//! Coordinates are the tiles' sample frame (cell `c`'s value at `c`), which is
//! the urban adapter's frame and the traced frame less a half
//! (`viewport_host.gd::_lod_tile_rect`).

use crate::render;

/// [`DrawnWater::class_at`]'s answers, `build_water_bodies`' own classes.
pub const LAND: u8 = 0;
// Ocean: `build_water_bodies`' class 1.
pub const SEA: u8 = 1;
// Lake: `build_water_bodies`' class 2.
pub const LAKE: u8 = 2;

/// The map's drawn lake and sea for one world state (module doc). `PartialEq` for the tests that hold the markers' job's
/// build to the in-place one.
#[derive(Debug, PartialEq)]
pub struct DrawnWater {
    /// `0` land, `1` ocean, `2` lake per cell: what the map draws.
    class: std::sync::Arc<[u8]>,
    /// `render::shore_field_forced_with` per cell.
    shore: Vec<f32>,
    gw: usize,
    gh: usize,
    sea_level: f64,
}

impl DrawnWater {
    /// From the drawn classification `class`, and the shore field built from it. `None` when either is not `gw * gh`.
    pub fn new(class: std::sync::Arc<[u8]>, shore: Vec<f32>, gw: usize, gh: usize, sea_level: f64) -> Option<DrawnWater> {
        (gw >= 2 && gh >= 2 && class.len() == gw * gh && shore.len() == gw * gh).then_some(DrawnWater { class, shore, gw, gh, sea_level })
    }

    /// What the map draws at sample point `(wx, wy)` of height field `field` (the world's height, never the shaded
    /// valley field): [`SEA`], [`LAKE`] or [`LAND`]. Land off the grid, where the map draws nothing.
    pub fn class_at(&self, field: &[f32], wx: f64, wy: f64) -> u8 {
        let (gw, gh) = (self.gw, self.gh);
        if !(wx >= 0.0 && wy >= 0.0 && wx <= (gw - 1) as f64 && wy <= (gh - 1) as f64) || field.len() < gw * gh {
            return LAND;
        }
        // `is_lake_pixel`'s own corner cells and weights.
        let fx = wx.clamp(0.0, gw as f64 - 1.001);
        let fy = wy.clamp(0.0, gh as f64 - 1.001);
        let (x0, y0) = (fx as usize, fy as usize);
        let (x1, y1) = ((x0 + 1).min(gw - 1), (y0 + 1).min(gh - 1));
        let (tx, ty) = (fx - x0 as f64, fy - y0 as f64);
        let k = [y0 * gw + x0, y0 * gw + x1, y1 * gw + x0, y1 * gw + x1];
        let wgt = [(1.0 - tx) * (1.0 - ty), tx * (1.0 - ty), (1.0 - tx) * ty, tx * ty];
        let bil = |v: &dyn Fn(usize) -> f64| (0..4).map(|i| wgt[i] * v(k[i])).sum::<f64>();
        if bil(&|i| f64::from(field[i])) < self.sea_level {
            return SEA;
        }
        match k.iter().filter(|&&i| self.class[i] == LAKE).count() {
            4 => LAKE,
            0 => LAND,
            _ if bil(&|i| f64::from(self.shore[i])) > 0.0 => LAKE,
            _ => LAND,
        }
    }
}

/// Everything [`build_town_water`] reads, borrowed. One definition for the in-place build (`WorldGen::town_water`)
/// and the markers' job (`bank_site::MarketSnap::warm`), so the two cannot disagree about an input.
#[derive(Clone, Copy)]
pub struct WaterIn<'a> {
    pub field: &'a [f32],
    pub rainfall: &'a [f32],
    /// `WorldState::flow_discharge` and `temperature`: the lake balance's inputs (Ruling ET), read only with `lake_balance`.
    pub flow: &'a [f32],
    pub temperature: &'a [f32],
    /// The world's volcano table (Ruling DJ item 2: a maar's lake stands under the floor).
    pub volcanoes: Option<&'a [cartalith_terrain::PlacedEdifice]>,
    /// `WorldGen::forced_lakes` as stored; the shore field takes it only when it is a whole grid.
    pub forced: Option<&'a [u8]>,
    pub lake_balance: bool,
    /// `WorldParams::lake_inflow_fill` (Ruling JN), read only with `lake_balance`.
    pub lake_inflow_fill: bool,
    pub gw: usize,
    pub gh: usize,
    pub sea_level: f64,
    pub world: bool,
}

/// **The map's drawn lake and sea as a point test** ([`DrawnWater`]) from its inputs: `WorldGen::drawn_water_bodies`'s
/// flood and floor (`cartalith_civ::water::water_bodies_at`), then `render::shore_field_forced_with` over it. A pure
/// function of `i`, so it gives the same answer on the main thread and on the markers' job (Ruling HU). `None` for an
/// empty grid or a field shorter than it, as `drawn_water_bodies` refuses, and when [`DrawnWater::new`] refuses.
pub fn build_town_water(i: &WaterIn) -> Option<std::sync::Arc<DrawnWater>> {
    let (gw, gh) = (i.gw, i.gh);
    if gw == 0 || gh == 0 || i.field.len() < gw * gh {
        return None;
    }
    let balance = render::LakeBalanceInputs::when(i.lake_balance, i.lake_inflow_fill, Some(i.flow), i.temperature);
    let b = cartalith_civ::water::water_bodies_at(i.field, i.rainfall, gw, gh, i.sea_level, i.world, i.forced, i.volcanoes, balance);
    let forced_mask = i.forced.filter(|m| m.len() == gw * gh);
    let shore = render::shore_field_forced_with(i.field, &b.classification, &b.fill_level, i.rainfall, render::lakes_rain_gated(balance), forced_mask, gw, gh, i.sea_level, i.world);
    DrawnWater::new(std::sync::Arc::from(b.classification), shore, gw, gh, i.sea_level).map(std::sync::Arc::new)
}

/// **The setback's switches as the parameters hold them** (`cartalith_civ::setback::SetbackSwitches`): the one place
/// a `WorldParams` field becomes a setback switch, read by `WorldGen::setback_fields`, its cache key and the
/// markers' job (`bank_site::BankSnap::warm`), so the three cannot disagree. Must never read a switch from anywhere else.
pub fn setback_switches(p: &cartalith_engine::WorldParams) -> cartalith_civ::setback::SetbackSwitches {
    cartalith_civ::setback::SetbackSwitches { coast: p.urban_coastal_setback, river: p.urban_floodplain_setback, sheltered_surge: p.urban_sheltered_surge, coarse_terrace: p.urban_coarse_terrace, landing: p.urban_landing, any_sea: p.urban_coast_any_sea, harbour_reach: p.urban_harbour_reach, sea_quay: p.urban_sea_quay, port_near_market: p.urban_port_near_market }
}

/// Test of the switches. The point test itself is held to the tiles' water mask in `town_water.rs`, which can name `lod_bridge`.
#[cfg(test)]
mod tests {
    /// Protects: [`super::setback_switches`] hands each parameter to its own switch: with exactly one parameter on,
    /// exactly that switch is on (a swapped or dropped field turns one row red), and `WorldParams::defaults` has
    /// every one off.
    #[test]
    fn each_setback_parameter_reaches_its_own_switch() {
        use cartalith_civ::setback::SetbackSwitches as S;
        let base = cartalith_engine::WorldParams::defaults(8, 8, 1);
        assert_eq!(super::setback_switches(&base), S::default(), "the parity boundary: all off");
        let on = |f: fn(&mut cartalith_engine::WorldParams)| {
            let mut p = base.clone();
            f(&mut p);
            super::setback_switches(&p)
        };
        assert_eq!(on(|p| p.urban_coastal_setback = true), S { coast: true, ..S::default() });
        assert_eq!(on(|p| p.urban_floodplain_setback = true), S { river: true, ..S::default() });
        assert_eq!(on(|p| p.urban_sheltered_surge = true), S { sheltered_surge: true, ..S::default() });
        assert_eq!(on(|p| p.urban_coarse_terrace = true), S { coarse_terrace: true, ..S::default() });
        assert_eq!(on(|p| p.urban_landing = true), S { landing: true, ..S::default() });
        assert_eq!(on(|p| p.urban_coast_any_sea = true), S { any_sea: true, ..S::default() });
        assert_eq!(on(|p| p.urban_harbour_reach = true), S { harbour_reach: true, ..S::default() });
        assert_eq!(on(|p| p.urban_sea_quay = true), S { sea_quay: true, ..S::default() });
        assert_eq!(on(|p| p.urban_port_near_market = true), S { port_near_market: true, ..S::default() });
    }
}
