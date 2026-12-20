"""Named literal mutants for CB-4b (island arcs on the front tier; Ruling KR). Exact replace (asserted to occur once,
CRLF read as LF), run the test that guards it, expect red (a build error is reported apart, never as KILLED), restore
the file's original bytes in `finally`. After CB-4's `mutants.py`. Usage: python -I mutants.py <name>... (no names: all).
CARGO_TARGET_DIR under C:/cw. Run alone, never beside another cargo build of this tree."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
B = "crates/cartalith-terrain/src/belt.rs"
E = "crates/cartalith-engine/src/lib.rs"
T = lambda name: ["-p", "cartalith-terrain", "--lib", name]
G = lambda name: ["-p", "cartalith-engine", "--lib", name]
ONLY = T("only_an_arc_at_the_front_tier_carries_an_island_arc")
FOLDS = T("an_island_arc_does_not_read_the_fold_field")
RUNON = T("a_continental_arc_runs_on_into_an_island_arc_at_the_front_tier")
JOIN = T("an_arc_rises_from_its_shelf_not_from_the_abyssal_floor")
NOISE = T("the_island_noise_is_in_planet_km_and_not_evenly_spaced")
WALL = T("a_core_cell_the_stamp_sank_is_ground_like_the_land_beside_it")
CHAIN = G("belt_causal_stands_an_island_chain_on_the_front_tier_arc")
CREST = T("only_the_arc_crest_grows_an_edifice")
COREARC = T("the_core_rule_does_not_run_on_an_arc")
ENDS = T("an_islands_ends_are_ragged_not_cliffs")
WARPJIT = T("the_island_warp_and_jitter_are_bounded_pure_and_read")
STAMPCALL = G("the_island_arc_stamp_is_taken_off_in_the_front_tier_world_only")
BREACH = G("belt_causal_leaves_an_enclosed_sea_out_of_the_late_breach")
ISLES = T("the_islands_are_the_arc_cells_raised_over_the_coast")
POOL = G("island_cells_are_left_out_of_the_sea_level_solve")
EDGE = T("the_crest_gates_edge_is_rough_where_the_island_stands")
EDGEN = T("the_edge_noise_is_in_planet_km_and_varies")
STAMP = G("a_belt_takes_the_island_arc_stamp_off_at_the_front_tier_only")
LAND = G("the_island_cells_stand_over_the_land_share_in_the_generated_world")
M = {
 "arcs_every_tier": (B, "    let arcs = inp.causal.is_some_and(|c| c.front);\n    let mut oc_at", "    let arcs = inp.causal.is_some();\n    let mut oc_at", ONLY),
 "collision_arcs": (B, "zones[i] == zone::NONE || f64::from(oc_at[i]) <= ARC_OC_MIN ||", "zones[i] == zone::NONE || false ||", ONLY),
 "folds_read": (B, " - folds.get(i).map_or(0.0, |&f| f64::from(f));", ";", FOLDS),
 "type_end_kept": (B, " || (island_arcs && t == btype::ARC_OO);", ";", RUNON),
 "island_arc_not_a_margin": (B, " && !(island_arcs && t == btype::ARC_OO) {", " {", RUNON),
 "island_arc_not_arc": (B, "btype::ARC_OO => island_arcs,\n", "btype::ARC_OO => false,\n", RUNON),
 "join_sinks_floor": (B, "if t > 0.0 && top > cur {", "if t > 0.0 {", JOIN),
 "join_weight_dropped": (B, "*f = (cur + t * (top - cur)) as f32;", "*f = top as f32;", JOIN),
 "join_top_from_zero": (B, "let top = c0 + f64::from(top_m) * per_m;", "let top = f64::from(top_m) * per_m;", JOIN),
 "noise_one_lattice": (B, "vnoise(xk / (2.7 * ARC_ISLE_KM), yk / (2.7 * ARC_ISLE_KM), s ^ 0x1f)", "vnoise(xk / ARC_ISLE_KM, yk / ARC_ISLE_KM, s)", NOISE),
 "noise_constant": (B, "(2.0 * vnoise(xk / ARC_ISLE_KM, yk / ARC_ISLE_KM, s) + ", "(2.0 * 0.5 + ", NOISE),
 "engine_arcs_dropped": (E, "top, front, belt.arc.clone()));", "top, front, Default::default()));", CHAIN),
 "ground_not_core_only": (B, "f64::from(h0) >= coast || (z == zone::CORE && f64::from(under) >= coast)", "f64::from(h0) >= coast || f64::from(under) >= coast", WALL),
 "ground_core_any_depth": (B, "f64::from(h0) >= coast || (z == zone::CORE && f64::from(under) >= coast)", "f64::from(h0) >= coast || z == zone::CORE", WALL),
 "ground_not_wall_fixed": (B, "f64::from(h0) >= coast || (z == zone::CORE && f64::from(under) >= coast)", "f64::from(h0) >= coast", WALL),
 "crest_gate_dropped": (B, "(n - ARC_ISLE_GAIN.0) * smoothstep(ARC_CORE_BAND.0, ARC_CORE_BAND.1, g);", "(n - ARC_ISLE_GAIN.0) * 1.0;", CREST),
 "core_rule_on_arc": (B, "if z == zone::CORE && v > c0 && !on_arc {", "if z == zone::CORE && v > c0 {", COREARC),
 "isles_sea_dropped": (B, ".map(|i| sea[i] && arc.top_m.get(i)", ".map(|i| arc.top_m.get(i)", ISLES),
 "isles_weight_dropped": (B, " && arc.weight[i] > 0.0 && f64::from(field[i]) > c0)", " && f64::from(field[i]) > c0)", ISLES),
 "isles_over_coast_dropped": (B, " && arc.weight[i] > 0.0 && f64::from(field[i]) > c0)", " && arc.weight[i] > 0.0)", ISLES),
 "isles_not_arc": (B, "arc.top_m.get(i).is_some_and(|t| t.is_finite()) && arc.weight[i] > 0.0", "arc.weight[i] > -1.0", ISLES),
 "pool_keeps_islands": (E, ".filter(|&(_, &k)| !k).map(|(&v, _)| v).collect();", ".map(|(&v, _)| v).collect();", POOL),
 "engine_islands_counted": (E, ".filter(|m| m.iter().any(|&k| k));\n    let causal_sea", ".filter(|_| false);\n    let causal_sea", LAND),
 # The follow-up (shore roughness, CB-4b Ruling KR (c)); the two mutants that survived the first build now have guards (STAMP, LAND).
 "edge_jitter_dropped": (B, "ARC_EDGE_JITTER * (2.0 * arc_edge_noise(xk, yk, inp.seed) - 1.0)", "0.0", EDGE),
 "edge_jitter_const_zero": (B, "pub const ARC_EDGE_JITTER: f64 = 0.35;", "pub const ARC_EDGE_JITTER: f64 = 0.0;", EDGE),
 "edge_noise_one_lattice": (B, "vnoise(xk / fine, yk / fine, s ^ 0x2b)", "vnoise(xk / ARC_EDGE_NOISE_KM, yk / ARC_EDGE_NOISE_KM, s)", EDGEN),
 "edge_noise_constant": (B, "(2.0 * vnoise(xk / ARC_EDGE_NOISE_KM, yk / ARC_EDGE_NOISE_KM, s) + ", "(2.0 * 0.5 + ", EDGEN),
 "edge_noise_wavelength_tiny": (B, "pub const ARC_EDGE_NOISE_KM: f64 = 20.0;", "pub const ARC_EDGE_NOISE_KM: f64 = 0.5;", EDGEN),
 "edge_noise_wavelength_long": (B, "pub const ARC_EDGE_NOISE_KM: f64 = 20.0;", "pub const ARC_EDGE_NOISE_KM: f64 = 400.0;", EDGEN),
 "edge_jitter_huge": (B, "pub const ARC_EDGE_JITTER: f64 = 0.35;", "pub const ARC_EDGE_JITTER: f64 = 5.0;", CREST),
 "isle_km_long": (B, "pub const ARC_ISLE_KM: f64 = 24.0;", "pub const ARC_ISLE_KM: f64 = 300.0;", NOISE),
 "engine_oo_stamp_kept": (E, " || (front && kind == cartalith_terrain::btype::ARC_OO)\n}", "\n}", STAMP),
 "engine_oo_stamp_dropped_full_tier": (E, "(front && kind == cartalith_terrain::btype::ARC_OO)", "kind == cartalith_terrain::btype::ARC_OO", STAMP),
 # The second follow-up (2026-12-20): ragged island ends, the verifier's findings 1-3.
 "warp_dropped": (B, "pub const ARC_WARP_KM: f64 = 25.0;", "pub const ARC_WARP_KM: f64 = 0.0;", ENDS),
 "jitter_dropped": (B, "pub const ARC_ISLE_JITTER: f64 = 0.10;", "pub const ARC_ISLE_JITTER: f64 = 0.0;", WARPJIT),
 "warp_y_is_x": (B, "yk + shift(ARC_WARP_SALT_Y))", "yk + shift(ARC_WARP_SALT_X))", WARPJIT),
 "warp_not_read": (B, "arc_isle_noise(wx, wy, seed) + arc_isle_jitter(xk, yk, seed))", "arc_isle_noise(xk, yk, seed) + arc_isle_jitter(xk, yk, seed))", WARPJIT),
 "jitter_not_read": (B, "arc_isle_noise(wx, wy, seed) + arc_isle_jitter(xk, yk, seed))", "arc_isle_noise(wx, wy, seed))", WARPJIT),
 "warp_doubled": (B, "ARC_WARP_KM * (2.0 * arc_rough(xk, yk, seed ^ salt) - 1.0)", "2.0 * ARC_WARP_KM * (2.0 * arc_rough(xk, yk, seed ^ salt) - 1.0)", WARPJIT),
 "warp_noise_constant": (B, "ARC_WARP_KM * (2.0 * arc_rough(xk, yk, seed ^ salt) - 1.0)", "ARC_WARP_KM * (2.0 * 0.75 - 1.0)", WARPJIT),
 "engine_stamp_call_front_false": (E, "graph.polylines.retain(|pl| !belt_replaces_stamp(pl.kind, front));", "graph.polylines.retain(|pl| !belt_replaces_stamp(pl.kind, false));", STAMPCALL),
 "engine_stamp_call_front_true": (E, "graph.polylines.retain(|pl| !belt_replaces_stamp(pl.kind, front));", "graph.polylines.retain(|pl| !belt_replaces_stamp(pl.kind, true));", STAMPCALL),
 "engine_late_breach_deep_sea_dropped": (E, "} else if belt[i] != 0 && !open_sea[i] && !deep_sea(i) {", "} else if belt[i] != 0 && !open_sea[i] {", BREACH),
 "isle_band_first_build": (B, "pub const ARC_ISLE_BAND: (f64, f64) = (0.56, 0.76);", "pub const ARC_ISLE_BAND: (f64, f64) = (0.35, 0.60);", BREACH),
 "engine_stamp_collision_kept": (E, "kind == cartalith_terrain::btype::COLLISION || ", "", STAMP),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/arc_target"))
for n in names:
    f, a, b, args = M[n]
    p = os.path.join(ROOT, f)
    raw = open(p, "rb").read()
    s = raw.decode("utf-8")
    crlf = "\r\n" in s
    lf = s.replace("\r\n", "\n")
    assert lf.count(a) == 1, (n, lf.count(a))
    try:
        m = lf.replace(a, b)
        open(p, "wb").write((m.replace("\n", "\r\n") if crlf else m).encode("utf-8"))
        r = subprocess.run(["cargo", "test", "--release", *args, "--", "--nocapture"], cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        red = r.returncode != 0 and ("FAILED" in out or "panicked" in out)
        build_error = r.returncode != 0 and not red
        line = [l for l in out.splitlines() if l.startswith("test result")]
        verdict = "KILLED" if red else ("BUILD_ERROR" if build_error else "SURVIVED")
        print(f"MUTANT {n}: {verdict} (exit {r.returncode}) {line[-1] if line else ''}", flush=True)
        ls = out.splitlines()
        for k, l in enumerate(ls):
            if "panicked at" in l:
                print("   ", l.strip()[:200], "|", (ls[k + 1].strip()[:300] if k + 1 < len(ls) else ""), flush=True)
        if build_error:
            print(out[-1500:])
    finally:
        open(p, "wb").write(raw)
