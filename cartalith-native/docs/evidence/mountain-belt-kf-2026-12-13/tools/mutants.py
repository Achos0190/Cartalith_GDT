"""Named literal mutants for Ruling KF's gate (`cartalith_terrain::belt::belts_on`, `window_reading`, `full_width_km`),
the engine's wiring of it and the app default: exact replace (asserted to occur once, CRLF read as LF), run the test
that guards it, expect red, restore the file's original bytes in `finally`. Usage: python -I mutants.py <name>... (no
names: all). CARGO_TARGET_DIR under C:/cw. Run alone, after the measurements, never beside another cargo build of
this tree."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
B = "crates/cartalith-terrain/src/belt.rs"
E = "crates/cartalith-engine/src/lib.rs"
P = "crates/cartalith-godot/src/params.rs"
T = ["-p", "cartalith-terrain", "--lib"]
GATE = T + ["the_kf_gate_reads_margin_length_and_belt_width"]
M = {
 # The gate's three numbers (Ruling KF).
 "margin_any": (B, "pub const KF_MARGIN_KM: f64 = 400.0;", "pub const KF_MARGIN_KM: f64 = 0.0;", GATE),
 "width_any": (B, "pub const KF_WIDTH_SHARE: f64 = 1.0 / 3.0;", "pub const KF_WIDTH_SHARE: f64 = 1.0;", GATE),
 "never_always": (B, "pub const KF_ALWAYS_KM: f64 = 3200.0;", "pub const KF_ALWAYS_KM: f64 = 1e9;", GATE),
 "planet_gated": (B, "    if inp.world || window_km >= KF_ALWAYS_KM {", "    if window_km >= KF_ALWAYS_KM {", GATE),
 "width_or": (B, "r.collision_km >= KF_MARGIN_KM && r.width_km.is_some_and(|w| w <= KF_WIDTH_SHARE * r.window_km)",
              "r.collision_km >= KF_MARGIN_KM || r.width_km.is_some_and(|w| w <= KF_WIDTH_SHARE * r.window_km)", GATE),
 # The reading: collision steps only, the width's terms.
 "any_step": (B, "        .filter(|w| collision(w[1]))\n", "", GATE),
 "no_retro": (B, "    let collision = s.core_km + fore + s.plateau_km + s.crest_m / s.retro_slope.max(1.0);",
              "    let collision = s.core_km + fore + s.plateau_km;", T + ["a_sections_full_width_runs_toe_to_foot"]),
 # The engine reads the gate; the app turns the switch on.
 "gate_unread": (E, ".filter(|inp| cartalith_terrain::belt::belts_on(inp, &graph.polylines, window_km));", ";",
                 ["-p", "cartalith-engine", "--lib", "belt_zones_move_only_maps_with_a_planet_frame"]),
 "default_off": (P, "    p.tect.belt_zones = true;", "    p.tect.belt_zones = false;",
                 ["-p", "cartalith-godot", "--test", "params_mapping", "exactly_the_ruled_divergences_ship_at_the_app_boundary"]),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/kf_dbg"))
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
        r = subprocess.run(["cargo", "test", *args], cwd=ROOT, env=env, capture_output=True, text=True)
        out = r.stdout + r.stderr
        red = r.returncode != 0 and ("FAILED" in out or "panicked" in out)
        line = [l for l in out.splitlines() if l.startswith("test result")]
        print(f"MUTANT {n}: {'KILLED' if red else 'SURVIVED'} (exit {r.returncode}) {line[-1] if line else ''}", flush=True)
        if r.returncode != 0 and not red:
            print(out[-1500:])
    finally:
        open(p, "wb").write(raw)
