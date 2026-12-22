"""C-5's mutants: one per rule. Each replaces one exact literal (asserted to occur once), runs the crate's unit tests, and is
undone in a `finally`. KILLED = the named test failed; SURVIVED = the suite passed; BUILD_ERROR is neither.

Run from cartalith-native/, with nothing else building this tree: python -I <this file> [name ...]
"""
import os
import subprocess
import sys
from pathlib import Path

T = Path("crates/cartalith-terrain/src")
M = [
    # name, file, old, new, crate, the test that must fail
    ("fresh_limit", T / "volcano_age.rs", "FRESH_YEARS: f64 = 10_000.0", "FRESH_YEARS: f64 = 0.0", "young_is_fresh"),
    ("cone_height_scale", T / "volcano_age.rs", "Cinder => (1.35e6,", "Cinder => (8.0e6,", "scoria_cones_follow_woods"),
    ("crater_for_caldera", T / "volcano_age.rs", "if collapse { CALDERA } else { 6.0e4 }", "if collapse { 6.0e4 } else { CALDERA }", "craters_go_before_calderas"),
    ("maar_scale", T / "volcano_age.rs", "Maar => (4.0e4, 4.0e4,", "Maar => (4.0e5, 4.0e5,", "maars_silt_up"),
    ("age_guessed", T / "volcano_age.rs", "e.crater.is_none(), e.years?)", "e.crater.is_none(), e.years.unwrap_or(1.0e6))", "an_unknown_age"),
    ("soft_min_divisor", T / "volcano_age.rs", "/ (4.0 * k)", "/ (2.0 * k)", "the_soft_minimum"),
    ("young_gullied", T / "lib.rs", "let cut = w.gully.min(1.0) * (1.0 - 2.0 * p)", "let cut = (1.0 - 2.0 * p)", "a_young_edifice_is_as_built"),
    ("tip_sharp", T / "lib.rs", "e.worn = Some(Worn { tip2,", "e.worn = Some(Worn { tip2: tip2 * 0.0,", "an_old_edifice"),
    ("crater_not_filled", T / "lib.rs", "(3.0 - 2.0 * q)) * w.crater;", "(3.0 - 2.0 * q));", "an_old_edifice"),
    ("gully_floor", T / "lib.rs", "WORN_GULLY_FLOOR: f64 = 0.15", "WORN_GULLY_FLOOR: f64 = -9.0", "an_old_gully_never_cuts"),
    ("caldera_old_profile_blind", T / "volcano_kinds.rs", "let (old, _) = shape(old_s, e.crater.is_none());", "let old = Edifice::new(old_s, e.h, e.r, e.cx, e.cy, e.age);", "an_old_caldera"),
    ("maar_not_silted", T / "volcano_kinds.rs", ".min(depth_n * w.crater)", ".min(depth_n)", "late_kinds_are_weathered"),
    ("dome_not_lowered", T / "volcano_kinds.rs", "(h_n * w.height, ring_n * w.crater)", "(h_n, ring_n * w.crater)", "late_kinds_are_weathered"),
    ("dome_uncapped", T / "volcano_kinds.rs", "(aspect * w_km * 1000.0).min(DOME_H_M.1)", "(aspect * w_km * 1000.0)", "a_dome_is_at_most_300_m"),
    ("dome_edge_steep", T / "volcano_kinds.rs", "talus + (fresh - talus) * w.crater", "talus + (fresh - talus)", "late_kinds_are_weathered"),
    ("seam_not_wrapped", T / "volcano_kinds.rs", "if wrap { Some(x.rem_euclid(gw as i64) as usize) } else", "if false { Some(x.rem_euclid(gw as i64) as usize) } else", "a_late_kind_crosses"),
    ("seam_distance", T / "volcano_kinds.rs", "(if wrap { dx.min(gw as f64 - dx) } else { dx })", "dx", "a_late_kind_crosses"),
    ("super_counted_twice", T / "volcano_kinds.rs", "(open(y), open(y) / open(SUPER_LAST_ERUPTION_YEARS))", "(open(y), open(y))", "a_supervolcanos_rim"),
    ("super_wall_fresh", T / "volcano_kinds.rs", "SUPER_WORN_WALL: f64 = 0.25", "SUPER_WORN_WALL: f64 = 0.0", "a_supervolcanos_rim"),
    ("furrows_blind", T / "edifice_furrows.rs", "sum * envelope * e.furrows", "sum * envelope", "furrows_follow"),
    ("frame_blind", T / "edifice_pits.rs", "e.furrows = w.gully;", "e.furrows = 1.0;", "the_frame_takes"),
]


def main():
    want = set(sys.argv[1:])
    bad = 0
    for name, path, old, new, test in M:
        if want and name not in want:
            continue
        raw = path.read_bytes()
        assert raw.count(old.encode()) == 1, (name, raw.count(old.encode()))
        try:
            path.write_bytes(raw.replace(old.encode(), new.encode()))
            r = subprocess.run(["cargo", "test", "-j", "4", "-q", "-p", "cartalith-terrain", "--lib"], capture_output=True, text=True, encoding="utf-8", errors="replace", env=os.environ)
        finally:
            path.write_bytes(raw)
        out = r.stdout + r.stderr
        failed = sorted({l.split("::")[-1].split()[0] for l in out.splitlines() if l.startswith("test ") and not l.startswith("test result") and "FAILED" in l} | {l.strip().split("::")[-1] for l in out.splitlines() if l.startswith("    ") and "::tests::" in l or l.startswith("    edifice_tests::")})
        if "test result:" not in out:
            verdict = "BUILD_ERROR"
        elif any(f.startswith(test) for f in failed):
            verdict = "KILLED"
        else:
            verdict = "SURVIVED"
        bad += verdict != "KILLED"
        print(f"{verdict:<11} {name:<26} {', '.join(failed)}", flush=True)
    print("all killed" if not bad else f"{bad} not killed")


main()
