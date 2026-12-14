"""Named literal mutants for LB-4 (`cartalith_terrain::geology::build_geology`'s belt branch, `belt_rock_zone`,
`GNEISS_HALF_KM`, the foreland column's cover facies, and the engine passing the belt to the rock column):
exact replace (asserted to occur once, CRLF read as LF), run the test that guards it, expect red, restore the file's
original bytes in `finally`. Usage:
python -I mutants.py <name>... (no names: all). CARGO_TARGET_DIR under C:/cw. Run alone, after the measurements,
never beside another cargo build of this tree."""
import subprocess, sys, os
ROOT = os.path.abspath(os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "..", "..", ".."))  # cartalith-native/
G = "crates/cartalith-terrain/src/geology.rs"
E = "crates/cartalith-engine/src/lib.rs"
UNIT = ["-p", "cartalith-terrain", "--lib", "a_drawn_belt_gives_cover_in_the_fold_belt_and_gneiss_only_in_the_core"]
F = "crates/cartalith-terrain/src/foreland.rs"
FACIES = ["-p", "cartalith-terrain", "--lib", "the_cover_facies_is_the_patchs_and_follows_its_edges"]
ENG = ["-p", "cartalith-engine", "--lib", "a_drawn_belt_reaches_the_rock_column"]
M = {
 "gneiss_wide": (G, "pub const GNEISS_HALF_KM: f64 = 20.0;", "pub const GNEISS_HALF_KM: f64 = 40.0;", UNIT),
 "gf1_band_back": (G, "                btype::COLLISION if inp.belt.is_some() => {}\n", "", UNIT),
 "fold_not_read": (G, "        zone::FOLD_BELT | zone::INTERNAL | zone::RETRO | zone::FORELAND_BASIN => true,",
                   "        zone::INTERNAL | zone::RETRO | zone::FORELAND_BASIN => true,", UNIT),
 "core_any_margin": (G, "        zone::CORE => near_type == btype::COLLISION,", "        zone::CORE => true,", UNIT),
 "internal_collision_only": (G, "        zone::FOLD_BELT | zone::INTERNAL | zone::RETRO | zone::FORELAND_BASIN => true,\n        zone::CORE => near_type == btype::COLLISION,",
                             "        zone::FOLD_BELT | zone::RETRO | zone::FORELAND_BASIN => true,\n        zone::CORE | zone::INTERNAL => near_type == btype::COLLISION,", UNIT),
 "basin_as_cover": (G, "top = if bz == zone::FORELAND_BASIN { Rock::Sandstone } else { cap };", "top = cap;", UNIT),
 "cap_always_limestone": (G, "let cap = if c.carbonate { Rock::Limestone } else { Rock::Sandstone };",
                          "let cap = Rock::Limestone;", UNIT),
 "facies_point_lat": (F, "let carbonate = lat < crate::geology::CARBONATE_LAT_DEG;",
                      "let carbonate = planet_lat_deg(y_km).abs() < crate::geology::CARBONATE_LAT_DEG;", FACIES),
 "facies_flipped": (F, "let carbonate = lat < crate::geology::CARBONATE_LAT_DEG;",
                    "let carbonate = lat > crate::geology::CARBONATE_LAT_DEG;", FACIES),
 "contact_fixed": (G, "                sub = Some((Rock::Shale, surface - m(t_c)));",
                   "                sub = Some((Rock::Shale, surface - m(300.0)));", UNIT),
 "clearance_cells": (G, "{ bz != crate::belt::zone::CORE }", "{ d > W_OROGEN * br }", UNIT),
 "engine_unwired": (E, "            belt: belt_rock.as_ref().map(|(zone, frame)| cartalith_terrain::geology::BeltRock { zone, frame: *frame }),",
                    "            belt: None,", ENG),
}
names = sys.argv[1:] or list(M)
env = dict(os.environ, CARGO_TARGET_DIR=os.environ.get("CARGO_TARGET_DIR", "C:/cw/lb4_dbg"))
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
