//! C-9 verifier (2026-12-23): shared helpers of the throw-away measuring modules `c9v_dig.rs` and `c9v.rs`. Wired into
//! `cartalith-godot`'s lib as test modules by `wire_c9v.py` and removed again; nothing here is part of the build.
use cartalith_engine::WorldParams;
pub const GW_DEFAULT: usize = 1024;
pub fn world(seed: i32, km: f64, arche: &str, gw: usize, planet: bool) -> WorldParams {
    let mut p: WorldParams = crate::with_call_args(crate::params::defaults(), seed, km, gw, crate::reference_grid_h(gw, planet));
    (p.world, p.use_gpu) = (planet, false);
    if arche != "classic" {
        p.world_structure = if arche == "isl" { cartalith_engine::WorldStructureParams { enabled: true, continentality: 0.05, fragmentation: 0.85, tectonic_energy: 0.25, ocean_depth: 0.85, hotspot_density: 1.0 } } else { crate::archetype_knobs_str(arche).unwrap() };
        cartalith_engine::apply_world_structure_derivation(&mut p);
    }
    cartalith_engine::resolve_peak(&mut p);
    p
}
fn med(v: &mut [f64]) -> f64 { if v.is_empty() { return f64::NAN; } v.sort_by(f64::total_cmp); v[v.len() / 2] }
/// One world as the app makes it: the terrain, then the civilisation on it (towns, roads, water map).
pub fn make(p: &WorldParams) -> (cartalith_engine::WorldState, crate::CivData) {
    let ws = cartalith_engine::generate_terrain(p);
    let (o, w) = crate::coarse_ocean_wind_fields(&ws.field, p.gw, p.gh, p.world, ws.sea_level, p);
    let civ = crate::compute_civilisation(&ws, p.gw, p.gh, p.world, p.map_width_km, p.peak_m, p.river_density, &p.civ, &[], None, (&o, &w), None, p.lake_balance, p.lake_inflow_fill);
    (ws, civ)
}
/// The worlds to run: `C9V_LIST` as `tag,seed,km,arche,planet;...`, else `dflt`.
pub fn list(dflt: &[(&str, i32, f64, &str, bool)]) -> Vec<(String, i32, f64, String, bool)> {
    match std::env::var("C9V_LIST") {
        Ok(s) if !s.is_empty() => s.split(';').map(|r| { let f: Vec<&str> = r.split(',').collect(); (f[0].to_string(), f[1].parse().unwrap(), f[2].parse().unwrap(), f[3].to_string(), f[4] == "1") }).collect(),
        _ => dflt.iter().map(|&(t, s, k, a, pl)| (t.to_string(), s, k, a.to_string(), pl)).collect(),
    }
}
pub fn gw() -> usize { std::env::var("C9V_GW").map_or(GW_DEFAULT, |v| v.parse().unwrap()) }
pub fn fnv(h: &mut u64, bytes: &[u8]) { for &b in bytes { *h ^= u64::from(b); *h = h.wrapping_mul(0x0000_0100_0000_01b3); } }
