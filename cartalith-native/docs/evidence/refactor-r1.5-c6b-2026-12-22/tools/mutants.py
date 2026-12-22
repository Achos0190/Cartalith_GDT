"""C-6b's mutants: at least one per rule. Each replaces one exact literal (asserted to occur once), runs the tests that own it, and is
undone in a `finally`. KILLED = a named test failed; SURVIVED = the suite passed; BUILD_ERROR is neither.

Run from cartalith-native/, with nothing else building this tree: python -I <this file> [name ...]"""
import subprocess
import sys
from pathlib import Path

A = Path("crates/cartalith-terrain/src/crater_age.rs")
L = Path("crates/cartalith-terrain/src/lib.rs")
R = Path("crates/cartalith-engine/src/stages/relief.rs")
UNIT = ["-p", "cartalith-terrain", "--lib", "crater"]
WORLD = ["-p", "cartalith-engine", "--test", "engine_it", "crater_own_age"]
M = [
    ("settled_share", A, "SETTLED_SHARE: f64 = 0.59", "SETTLED_SHARE: f64 = 0.57", UNIT),
    ("settle_time", A, "SETTLE_MYR: f64 = 0.02", "SETTLE_MYR: f64 = 0.04", UNIT),
    ("quiet_speed", A, "QUIET_M_PER_MYR: f64 = 1.0", "QUIET_M_PER_MYR: f64 = 1.3", UNIT),
    ("belt_speed", A, "BELT_M_PER_MYR: f64 = 180.0", "BELT_M_PER_MYR: f64 = 200.0", UNIT),
    ("rim_fade", A, "RIM_FADE_PER_MYR: f64 = 0.13", "RIM_FADE_PER_MYR: f64 = 0.15", UNIT),
    ("shock_ratio", A, "SHOCK_SLOWER: f64 = 4.0", "SHOCK_SLOWER: f64 = 3.0", UNIT),
    ("blend_linear", A, "pow(QUIET_M_PER_MYR, 1.0 - b * b) * pow(BELT_M_PER_MYR, b * b)", "(1.0 - b * b) * QUIET_M_PER_MYR + b * b * BELT_M_PER_MYR", UNIT),
    ("weight_not_squared", A, "pow(QUIET_M_PER_MYR, 1.0 - b * b) * pow(BELT_M_PER_MYR, b * b)", "pow(QUIET_M_PER_MYR, 1.0 - b) * pow(BELT_M_PER_MYR, b)", UNIT),
    ("slider_can_stop", A, "pow(SLIDER_REACH, 2.0 * crater_age.clamp(0.0, 1.0) - 1.0)", "2.0 * crater_age.clamp(0.0, 1.0)", UNIT),
    ("slider_spares_rims", A, "-RIM_FADE_PER_MYR * wear * age_myr", "-RIM_FADE_PER_MYR * age_myr", UNIT),
    ("simple_law", A, "140.0 * pow(d, 1.02)", "200.0 * pow(d, 1.02)", UNIT),
    ("complex_law", A, "149.0 * pow(d, 0.40)", "400.0 * pow(d, 0.30)", UNIT),
    ("jump_at_4_km", A, "pow(simple(SIMPLE_UP_TO_KM), 1.0 - f) * pow(complex(COMPLEX_FROM_KM), f)", "simple(diam_km) * pow(1.0, f)", UNIT),
    ("rim_on_top", A, "depth: new * k.bowl - rim, rim,", "depth: new * k.bowl, rim,", UNIT),
    ("depth_not_in_metres", A, "fresh_depth_m(diam_km) / m_per_unit.max(1e-9)", "fresh_depth_m(diam_km) / 1.3e4", WORLD),
    ("coast_floor", A, ".max(sea + LINEAR_SHARE * (g - sea)) as f32", " as f32", UNIT),
    ("world_age_for_all", L, "c.age_draw * surface_age_myr, belt, crater_age", "surface_age_myr, belt, crater_age", UNIT),
    ("belt_not_read", L, "on.belt.map_or(0.0, |b| b[c.cy as usize * gw + c.cx as usize] as f64)", "on.belt.map_or(0.0, |_| 0.0)", UNIT),
    ("belt_not_handed_on", R, "belt: belt_weight }", "belt: None }", WORLD),
    ("craters_levelled", R, "Some(r) => cartalith_terrain::crater_age::level_under_craters(field, &r, sea_level, level),", "Some(_) => level(field),", WORLD),
    ("needs_no_model", R, "p.crater.own_age && p.crater.physical_model;", "p.crater.own_age;", WORLD),
]


def main():
    want, bad = set(sys.argv[1:]), 0
    for name, path, old, new, args in M:
        if want and name not in want:
            continue
        raw = path.read_bytes()
        assert raw.count(old.encode()) == 1, (name, raw.count(old.encode()))
        try:
            path.write_bytes(raw.replace(old.encode(), new.encode()))
            r = subprocess.run(["cargo", "test", "-j", "4", *args], capture_output=True, text=True, encoding="utf-8", errors="replace")
        finally:
            path.write_bytes(raw)
        out = r.stdout + r.stderr
        failed = sorted({ln.split()[1].split("::")[-1] for ln in out.splitlines() if ln.startswith("test ") and ln.rstrip().endswith("FAILED") and "::" in ln})
        verdict = "BUILD_ERROR" if "test result:" not in out else "KILLED" if failed else "SURVIVED"
        bad += verdict != "KILLED"
        print(f"{verdict:<11} {name:<20} {', '.join(failed)}", flush=True)
    print("all killed" if not bad else f"{bad} not killed")


main()
