//! The fields a channel atlas is made of (`cartalith_engine::channel_atlas`): soil, water, carrying capacity, suitability,
//! resources, biome and rock of an open world, worked out again for the export.
//!
//! Cut out of `export_raster.rs` by R2 T3-d (`REFACTOR_PLAN.md`): it names no Godot type. The `#[func]` that asks for it,
//! `WorldGen::export_channel_atlas`, stays there; it names the channels and writes the files.
//!
//! **Must never** read the session: the world, its parameters and the forced lakes come in as arguments.

use crate::render;

/// The channel atlas' inputs, built the way `compute_civilisation` builds
/// them.
///
/// **Rebuilt rather than retained.** `CivData` keeps the *results* of the
/// civilisation pass (settlements, ways, territory) and deliberately not its
/// intermediate rasters — `MEMORY_OPTIMIZATION_SCOPE.md` measured the
/// fifteen resource fields alone at ~96 MB at 2048², and holding them for
/// the lifetime of a world to serve an export the user runs once would be
/// exactly the trade that document rejected. So this recomputes, on the same
/// reasoning `sample_bridge`'s own debug views recompute theirs.
///
/// The call order and arguments mirror `compute_civilisation`'s so the
/// exported data is the data the civ layer actually scored against — with
/// one stated exception: `SuitabilityCtx`'s `corridor`/`landmass` are
/// supplied here too, unlike the `settle` debug view, which passes `None`
/// for both and says so.
pub struct AtlasFields {
    pub soil: Vec<f32>,
    pub water: Vec<f32>,
    pub carry: Vec<f32>,
    pub suit: Vec<f32>,
    pub biome: Vec<u8>,
    pub lithology: Vec<u8>,
    pub resources: std::collections::HashMap<String, Vec<f32>>,
}

impl AtlasFields {
    /// Recomputes every field the atlas needs from `ws` and the open world's parameters, grid, `(whole world, sea level, width)`
    /// and forced-lake mask (the struct doc says why they are not stored), in `compute_civilisation`'s call order. Its water is that function's too,
    /// forced lakes included (Ruling BO; left out, so exported as land, until 2026-12-22: L-05, Ruling LC item 18). `rock_column` is
    /// [`cartalith_civ::pipeline::CivData::rock_column`]: the rock, soil and resources exported are the ones the towns were placed by.
    pub fn build(
        ws: &cartalith_engine::WorldState,
        p: &cartalith_engine::WorldParams,
        (gw, gh): (usize, usize),
        (world, sea, map_width_km): (bool, f64, f64),
        forced: Option<&[u8]>,
        rock_column: bool,
    ) -> Self {
        let biome_k = p.civ.biome_k;

        // Ruling CC's floor and Ruling BO's forced lakes, as
        // `compute_civilisation` applies them (`render::water_bodies_floored`).
        // Owner Ruling DJ item 2: the maar lakes kept, as the civ layer keeps them.
        // Ruling ET: and the water balance, as the civ layer applies it.
        let wb = render::water_bodies_floored_balanced(&ws.field, &ws.rainfall, gw, gh, sea, world, forced, ws.volcanoes.as_deref().map(|v| v.as_slice()), render::LakeBalanceInputs::when(p.lake_balance, p.lake_inflow_fill, Some(&ws.flow_discharge), &ws.temperature));
        let biome = cartalith_civ::build_biome_raster(&wb.classification, &ws.temperature, &ws.rainfall);
        let soil_slope = cartalith_civ::build_slope_field(&ws.field, gw, gh, world);
        let lithology = cartalith_civ::civ_lithology(ws, sea, p.peak_m, rock_column);
        let soil = cartalith_civ::build_soil_fertility(&lithology, &ws.temperature, &ws.rainfall, &soil_slope, &ws.age_field);
        let flow_thresh = cartalith_hydrology::river_flow_thresh(gw, gh, gw, map_width_km);
        let water = cartalith_civ::build_water_access(&ws.flow_discharge, &ws.field, gw, gh, sea, flow_thresh, world);
        let wetland = if biome_k {
            Some(cartalith_civ::build_wetland_mask(&wb.classification, &ws.field, &ws.rainfall, &soil_slope, sea))
        } else {
            None
        };
        let carry = cartalith_civ::build_carrying_capacity(
            &soil, &water, Some(&biome), &ws.temperature, &ws.field, sea,
            if biome_k { 1.0 } else { 0.0 }, wetland.as_deref(),
        );
        let resources = cartalith_civ::build_resource_potentials(
            &lithology, Some(&ws.boundary_type), Some(&ws.shear_field), Some(&ws.flow_discharge), Some(&biome),
            &ws.field, &ws.rainfall, &ws.age_field, gw, gh, sea, Some(&ws.volcanic_field), true, false, world,
        );
        let raw_slope = cartalith_civ::build_raw_slope_field(&ws.field, gw, gh, world);
        let corridors = cartalith_civ::build_route_corridors(&ws.field, &raw_slope, Some(&ws.flow_discharge), gw, gh, sea, world, flow_thresh);
        let landmass = cartalith_civ::build_landmass_quality(&ws.field, Some(&carry), gw, gh, sea, world);
        // Ruling N's coastal half: proximity to a real traced OCEAN coastline,
        // not `build_coast_sdf`'s distance to the nearest water of any kind.
        let coast_reach = cartalith_civ::build_coast_reach(
            &cartalith_terrain::vector::trace_coastline(&ws.field, gw, gh, sea),
            &wb.classification,
            gw,
            gh,
        );
        let flood = cartalith_civ::build_flood_field(&ws.field, &ws.flow_discharge, &raw_slope, gw, gh, sea);
        // The networks exactly as `compute_civilisation` chooses them: Ruling
        // FF item 5's `civ.map_rivers` for Ruling N's river term, and the map's
        // network for Ruling EX's frontage term (each falling back to the
        // rebuild on a world without one).
        let civ = &p.civ;
        let map_net = if civ.river_front || civ.map_rivers || civ.site_map_terms { cartalith_civ::pipeline::map_river_network(ws, gw, gh) } else { None };
        let (river_order, river_polys) =
            cartalith_civ::pipeline::civ_river_network(ws, gw, gh, sea, world, p.river_density, map_width_km, civ.map_rivers, map_net.as_ref());
        let river_reach = cartalith_civ::build_river_reach(&river_polys, &river_order, gw, gh);
        // Ruling EX's river frontage term, exactly as `compute_civilisation` builds it.
        let river_front = civ.river_front.then(|| {
            let (polys, order): (&[Vec<(f64, f64)>], &[i16]) = match map_net.as_ref() {
                Some((p, o)) => (p, o),
                None => (&river_polys, &river_order),
            };
            cartalith_civ::build_river_front(polys, order, gw, gh, map_width_km * 1000.0 / gw as f64)
        });
        // Finding F36's confluence term, exactly as `compute_civilisation` builds it.
        let confluence = civ.site_map_terms.then(|| {
            let (polys, order): (&[Vec<(f64, f64)>], &[i16]) = match map_net.as_ref() {
                Some((p, o)) => (p, o),
                None => (&river_polys, &river_order),
            };
            cartalith_civ::build_river_confluence(polys, order, gw, gh)
        });
        let ctx = cartalith_civ::SuitabilityCtx {
            water_bodies: Some(&wb.classification),
            corridor: Some(&corridors),
            landmass: Some(&landmass.quality),
            flow: Some(&ws.flow_discharge),
            river_reach: Some(&river_reach),
            coast_reach: Some(&coast_reach),
            river_front: river_front.as_deref(),
            confluence: confluence.as_deref(),
            resources: Some(&resources),
            rain: Some(&ws.rainfall),
            flood: Some(&flood),
            slope_raw: Some(&raw_slope),
            flow_thresh,
        };
        let suit = cartalith_civ::build_settlement_suitability(&soil, &water, &carry, &ws.field, &soil_slope, gw, gh, sea, Some(&ctx));

        // `cartalith_civ`'s own `resource_field_all` is private, and its
        // doc comment says why it stays that way -- so the mapping from
        // `RESOURCE_KEYS` to `ResourcePotentials`' fields is spelled out
        // here, in the key order the atlas' file grouping depends on. The
        // `_` arm is unreachable for the const array above and returns an
        // empty field rather than panicking: this runs behind a `#[func]`,
        // where a panic takes the whole Godot process down
        // (`cartalith-rust-conventions`).
        let r = resources;
        let mut map = std::collections::HashMap::with_capacity(cartalith_civ::RESOURCE_KEYS.len());
        for k in cartalith_civ::RESOURCE_KEYS {
            let v = match k {
                "copper" => &r.copper,
                "tin" => &r.tin,
                "iron" => &r.iron,
                "gold" => &r.gold,
                "salt" => &r.salt,
                "timber" => &r.timber,
                "lead" => &r.lead,
                "silver" => &r.silver,
                "clay" => &r.clay,
                "buildstone" => &r.buildstone,
                "flint" => &r.flint,
                "obsidian" => &r.obsidian,
                "gems" => &r.gems,
                "sulfur" => &r.sulfur,
                "alum" => &r.alum,
                _ => continue,
            };
            map.insert(k.to_string(), v.clone());
        }
        AtlasFields { soil, water, carry, suit, biome, lithology, resources: map }
    }
}

/// The channel atlas' inputs, on a small generated world.
#[cfg(test)]
mod tests {
    use super::*;

    /// Protects: OG-11a's L-05. A lake the user forced is a lake in the exported atlas, in the channels that read the water,
    /// and forcing it moves no other cell's biome.
    #[test]
    fn a_forced_lake_is_water_in_the_channel_atlas() {
        let p = cartalith_engine::WorldParams::defaults(96, 64, 24601);
        let ws = cartalith_engine::generate_terrain(&p);
        let atlas = |forced: Option<&[u8]>| AtlasFields::build(&ws, &p, (p.gw, p.gh), (p.world, ws.sea_level, p.map_width_km), forced, false);
        let plain = atlas(None);
        // A block of dry land: the first 4 x 4 one the generated map has.
        let lake = cartalith_civ::build_biome_raster(&[2], &[10.0], &[0.5])[0];
        let at = |x: usize, y: usize| (0..16).map(move |k| (y + k / 4) * 96 + x + k % 4);
        let dry = |i: usize| f64::from(ws.field[i]) >= ws.sea_level && plain.biome[i] != lake;
        let (x, y) = (0..60).flat_map(|y| (0..92).map(move |x| (x, y))).find(|&(x, y)| at(x, y).all(dry)).expect("dry land");
        let mut mask = vec![0u8; 96 * 64];
        at(x, y).for_each(|i| mask[i] = 1);
        let forced = atlas(Some(&mask));
        assert!(at(x, y).all(|i| forced.biome[i] == lake), "every forced cell is lake");
        assert!((0..mask.len()).filter(|&i| mask[i] == 0).all(|i| forced.biome[i] == plain.biome[i]), "and no other cell moved");
        assert!(at(x, y).any(|i| plain.suit[i] > 0.0) && at(x, y).all(|i| forced.suit[i] == 0.0), "nobody settles in it");
    }
}
