"""Named literal mutants for BR-1: exact replace (asserted to occur once), run the test that guards it, expect red,
restore in `finally`. Usage: python mutants.py <name>... (no names: all)."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
T = "crates/cartalith-terrain/src/planet_window.rs"
L = "crates/cartalith-terrain/src/lib.rs"
E = "crates/cartalith-engine/src/lib.rs"
M = {
 "applies_le": (T, "map_width_km > 0.0 && map_width_km < PLANET_KM", "map_width_km > 0.0 && map_width_km <= PLANET_KM",
                ["-p", "cartalith-terrain", "--lib", "only_a_region_narrower"]),
 "warp_at_index": (T, "let (dwx, dwy) = lattice.at(px, py);", "let (dwx, dwy) = lattice.at(x as f64, y as f64);",
                ["-p", "cartalith-terrain", "--lib", "the_window_is_the_same_window"]),
 "centre_middle": (T, "let (mx, my) = pick.map_or((gw as f64 / 2.0, gh as f64 / 2.0), |k| (edges[k].0, edges[k].1));",
                "let (mx, my) = pick.map_or((gw as f64 / 2.0, gh as f64 / 2.0), |_| (gw as f64 / 2.0, gh as f64 / 2.0));",
                ["-p", "cartalith-terrain", "--lib", "an_800_km_window_sees"]),
 "pull_zero": (T, "pub const PLATE_CRUST_PULL: f64 = 0.5;", "pub const PLATE_CRUST_PULL: f64 = 0.0;",
                ["-p", "cartalith-terrain", "--lib", "the_window_crust_keeps"]),
 "no_shelf": (T, "pub const CONTINENT_PER_LAND: f64 = 1.0 / (1.0 - 0.306);", "pub const CONTINENT_PER_LAND: f64 = 1.0;",
                ["-p", "cartalith-terrain", "--lib", "the_window_crust_keeps"]),
 "type_one_side": (L, "classify_boundary(cr[i] < 0.0, cr[j] < 0.0, c, s)", "classify_boundary(cr[i] < 0.0, cr[i] < 0.0, c, s)",
                ["-p", "cartalith-terrain", "--lib", "a_margin_is_typed_by_the_crust"]),
 "resist_no_clamp": (T, "((c as f64).max(0.0) * 0.6 + a as f64 * 0.4)", "((c as f64) * 0.6 + a as f64 * 0.4)",
                ["-p", "cartalith-terrain", "--lib", "resistance_reads_the_cells_crust"]),
 "window_on_world": (E, "p.world_structure.enabled && p.tect.planet_window && cartalith_terrain::planet_window::applies(p.world, window_km)",
                "p.world_structure.enabled && p.tect.planet_window && window_km > 0.0",
                ["-p", "cartalith-engine", "--lib", "the_planet_window_moves_only"]),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/mb_target"))
for n in names:
    f, a, b, args = M[n]
    p = os.path.join(ROOT, f)
    raw = open(p, "rb").read()
    s = raw.decode("utf-8")
    assert s.count(a) == 1, (n, s.count(a))
    try:
        open(p, "wb").write(s.replace(a, b).encode("utf-8"))
        r = subprocess.run(["cargo", "test", *args], cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        red = r.returncode != 0 and ("FAILED" in out or "panicked" in out)
        line = [l for l in out.splitlines() if l.startswith("test result")]
        print(f"MUTANT {n}: {'KILLED' if red else 'SURVIVED'} (exit {r.returncode}) {line[-1] if line else ''}", flush=True)
        if r.returncode != 0 and not red:
            print(out[-1500:])
    finally:
        open(p, "wb").write(raw)
