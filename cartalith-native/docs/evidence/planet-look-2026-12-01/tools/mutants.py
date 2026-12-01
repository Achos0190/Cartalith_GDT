"""Literal mutants for the planet-look constants. Exact replace, occurs-exactly-once, restore in finally (MISTAKES.md).
Usage: python -I mutants.py   -- prints KILLED / SURVIVED / BUILD_ERROR per mutant."""
import subprocess, sys, os
R = "C:/cw/pl_wt/cartalith-native/crates/cartalith-godot/src/render.rs"
MUT = [
 ("anchor <= -> <", "    if gs.km_per_cell <= LAND_GRAIN_ANCHOR_KM_PER_CELL {\n        return (f, 1.0);", "    if gs.km_per_cell < LAND_GRAIN_ANCHOR_KM_PER_CELL {\n        return (f, 1.0);", "the_anchor_and_finer_maps_are_untouched"),
 ("anchor km/cell 800/2048 -> 1.0", "pub const LAND_GRAIN_ANCHOR_KM_PER_CELL: f64 = 800.0 / 2048.0;", "pub const LAND_GRAIN_ANCHOR_KM_PER_CELL: f64 = 1.0;", "the_planet_draws_the_anchors_wavelengths"),
 ("nyq 2.5 -> 0", "const LAND_GRAIN_NYQ_PX: f64 = CANOPY_NYQ_PX;", "const LAND_GRAIN_NYQ_PX: f64 = 0.0;", "the_blotch_fades_at_the_fit_and_arrives_with_zoom"),
 ("km_keyed gate inverted", "    let km_keyed = a.land_grain_km > 0.0;", "    let km_keyed = a.land_grain_km < 0.0;", "the_stage_gives_flat_ground_a_mottle"),
 ("km floor max -> min", ".relief_floor: ZOOM_DETAIL_KM_RELIEF_FLOOR.max(", None, None),
 ("default snow spread off", "            snow_cell_spread: 1.0,\n            land_data_tint: 1.0,", "            snow_cell_spread: 0.0,\n            land_data_tint: 1.0,", "the_defaults_and_the_reference"),
 ("spread K 4 -> 0", "pub(crate) const SNOW_SPREAD_RELIEF_K: f64 = 4.0;", "pub(crate) const SNOW_SPREAD_RELIEF_K: f64 = 0.0;", "the_spread_follows_the_cells_relief"),
 ("gh weight 2/3 -> 1", "let mix = |c: f64, w: f64, k: f64| c * (2.0 / 3.0) + (w + k) / 6.0;", "let mix = |c: f64, w: f64, k: f64| c * 1.0 + (w + k) / 6.0;", "a_cell_over_the_snowline_is_partly_snow"),
 ("data weight not inverted", "a.land_data_tint.min(1.0) * (1.0 - grain_lattice_km(0.06, gs).1)", "a.land_data_tint.min(1.0) * (grain_lattice_km(0.06, gs).1)", "the_data_tint_fills_what_the_noise_cannot"),
]
MUT[4] = ("km floor max -> min", "relief_floor: ZOOM_DETAIL_KM_RELIEF_FLOOR.max(floor_km", "relief_floor: ZOOM_DETAIL_KM_RELIEF_FLOOR.min(floor_km", "the_km_floor_lifts_only_coarse_maps")
orig = open(R, encoding="utf-8").read()
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/pl_target")
only = sys.argv[1:]
try:
    for name, old, new, test in MUT:
        if only and name not in only:
            continue
        assert orig.count(old) == 1, (name, orig.count(old))
        open(R, "w", encoding="utf-8", newline="").write(orig.replace(old, new))
        r = subprocess.run(["cargo", "test", "-p", "cartalith-godot", "--lib", "-j", "4", test], cwd="C:/cw/pl_wt/cartalith-native", capture_output=True, text=True, env=env)
        out = r.stdout + r.stderr
        if "error[" in out or "could not compile" in out:
            print("BUILD_ERROR", name)
        elif r.returncode != 0 and "FAILED" in out or " failed" in out and r.returncode != 0:
            print("KILLED", name, "by", test)
        else:
            print("SURVIVED", name, "(rc", r.returncode, ")")
        sys.stdout.flush()
finally:
    open(R, "w", encoding="utf-8", newline="").write(orig)
