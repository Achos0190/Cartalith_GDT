"""Named literal mutants for LB-1 (the foreland column, `cartalith_terrain::foreland`, and the window's planet frame):
exact replace (asserted to occur once, matched with CRLF read as LF), run the test that guards it, expect red, restore
the file's original bytes in `finally`. Usage: python -I mutants.py <name>... (no names: all). CARGO_TARGET_DIR under
C:/cw."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
F = "crates/cartalith-terrain/src/foreland.rs"
W = "crates/cartalith-terrain/src/planet_window.rs"
T = ["-p", "cartalith-terrain", "--lib"]
M = {
 "seam_shift_dropped": (F, "            let sx = sx + (iu - i) as f64 * cw;\n            let d = (sx - x).powi(2) + (sy - y).powi(2);",
                  "            let d = (sx - x).powi(2) + (sy - y).powi(2);",
                  T + ["the_column_is_a_function_of_planet_km"]),
 "thick_range": (F, "pub const THICK_COVER_KM: (f64, f64) = (8.0, 12.0);", "pub const THICK_COVER_KM: (f64, f64) = (2.0, 12.0);",
                  T + ["the_attributes_stay_in_range"]),
 "parity_i_only": (F, "let thick = (i + j + phase).rem_euclid(2) == 0;", "let thick = (i + phase).rem_euclid(2) == 0;",
                  T + ["the_attributes_stay_in_range"]),
 "salt_band_flat": (F, "pub const SALT_P_IN_BAND: f64 = 0.63;", "pub const SALT_P_IN_BAND: f64 = 0.23;",
                  T + ["salt_covers_about_three_tenths"]),
 "salt_outside_high": (F, "pub const SALT_P_OUTSIDE: f64 = 0.23;", "pub const SALT_P_OUTSIDE: f64 = 0.43;",
                  T + ["salt_covers_about_three_tenths"]),
 "segment_long": (F, "pub const SEGMENT_KM: f64 = 460.0;", "pub const SEGMENT_KM: f64 = 1500.0;",
                  T + ["a_line_is_cut_into_segments"]),
 "blend_step": (F, "pub const BLEND_KM2: f64 = 12_000.0;", "pub const BLEND_KM2: f64 = 1.0;",
                  T + ["factors_blend_across_patch_edges"]),
 "frame_origin": (W, "PlanetFrame { x0_km: (cx - hw) * ckm,", "PlanetFrame { x0_km: cx * ckm,",
                  T + ["the_window_is_the_same_window"]),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/mb_target"))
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
