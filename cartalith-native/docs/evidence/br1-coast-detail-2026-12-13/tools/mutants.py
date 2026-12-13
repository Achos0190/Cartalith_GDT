"""Named literal mutants for the BR-1 coast fix (`cartalith_terrain::planet_window::window_crust`'s warp and coast
relief): exact replace (asserted to occur once), run the test that guards it, expect red, restore in `finally`.
Usage: python -I mutants.py <name>... (no names: all). Never run it while another cargo run uses the tree."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
T = "crates/cartalith-terrain/src/planet_window.rs"
E = "crates/cartalith-engine/src/lib.rs"
BAR = ["-p", "cartalith-godot", "--test", "coast_detail", "a_window_coast_is_rough"]
M = {
 # The fix reverted: no relief and no warp (BR-1's coast). The complexity bar must fail.
 "revert": [(T, "pub const COAST_DETAIL_K: f64 = 0.3;", "pub const COAST_DETAIL_K: f64 = 0.0;"),
            (T, "bilinear(cf, gw, x - 0.5 + dx / cell_km, y - 0.5 + dy / cell_km)", "bilinear(cf, gw, x - 0.5 + 0.0 * dx, y - 0.5 + 0.0 * dy)"),
            BAR],
 "coast_k0": [(T, "pub const COAST_DETAIL_K: f64 = 0.3;", "pub const COAST_DETAIL_K: f64 = 0.0;"), BAR],
 "relief_dropped": [(E, "Some(relief) => base_field.iter().zip(&relief).map(|(&b, &r)| b + r).collect(),", "Some(_) => base_field,"), BAR],
 "coast_k0_unit": [(T, "pub const COAST_DETAIL_K: f64 = 0.3;", "pub const COAST_DETAIL_K: f64 = 0.0;"),
                   ["-p", "cartalith-terrain", "--lib", "the_coast_relief_lives_at_the_coast"]],
 "band_wide": [(T, "const COAST_DETAIL_BAND: f64 = 0.4;", "const COAST_DETAIL_BAND: f64 = 4.0;"),
               ["-p", "cartalith-terrain", "--lib", "the_coast_relief_lives_at_the_coast"]],
 "no_warp": [(T, "bilinear(cf, gw, x - 0.5 + dx / cell_km, y - 0.5 + dy / cell_km)", "bilinear(cf, gw, x - 0.5 + 0.0 * dx, y - 0.5 + 0.0 * dy)"),
             ["-p", "cartalith-terrain", "--lib", "the_crust_outline_bends_with_the_margins"]],
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/coast_target"))
for n in names:
    *subs, args = M[n]
    raws = {}
    for f, a, b in subs:
        p = os.path.join(ROOT, f)
        raws.setdefault(p, open(p, "rb").read())
        assert raws[p].decode("utf-8").count(a) == 1, (n, a)
    try:
        for f, a, b in subs:
            p = os.path.join(ROOT, f)
            s = open(p, "rb").read().decode("utf-8")
            open(p, "wb").write(s.replace(a, b).encode("utf-8"))
        r = subprocess.run(["cargo", "test", *args], cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        red = r.returncode != 0 and ("FAILED" in out or "panicked" in out)
        line = [l for l in out.splitlines() if l.startswith("test result")]
        print(f"MUTANT {n}: {'KILLED' if red else 'SURVIVED'} (exit {r.returncode}) {line[-1] if line else ''}", flush=True)
        if r.returncode != 0 and not red:
            print(out[-1500:])
    finally:
        for p, raw in raws.items():
            open(p, "wb").write(raw)
    for f, a, b in subs:
        assert open(os.path.join(ROOT, f), "rb").read().decode("utf-8").count(a) == 1, ("restore", n)
