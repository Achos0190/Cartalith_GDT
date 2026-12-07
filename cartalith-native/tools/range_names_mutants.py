"""Rust mutants for Ruling JI's mountain range names (2026-12-07): one per rule.

Each mutant is an exact literal replacement that must occur once; the file is restored in a `finally`. A mutant is
KILLED when its test command fails with test failures, BUILD_ERROR when it does not compile (reported apart), and
SURVIVED when the tests pass. Run from `cartalith-native` with CARGO_TARGET_DIR set to your own target.
"""
import pathlib, subprocess, sys

RANGE = "crates/cartalith-civ/src/labels/range.rs"
FOLLOW = "crates/cartalith-civ/src/labels/follow.rs"
LABELS = "crates/cartalith-civ/src/labels.rs"
BRIDGE = "crates/cartalith-godot/src/label_bridge.rs"
NAMES = "crates/cartalith-godot/src/name_style_bridge.rs"
CIV_TEST = ["cargo", "test", "-j", "4", "-p", "cartalith-civ", "--lib", "labels"]
GODOT_TEST = ["cargo", "test", "-j", "4", "-p", "cartalith-godot", "--lib", "range"]

MUTANTS = [
    ("height floor 1 000 m", RANGE, "pub const RANGE_MIN_M: f64 = 1500.0;", "pub const RANGE_MIN_M: f64 = 1000.0;", CIV_TEST),
    ("length floor 100 km", RANGE, "pub const RANGE_MIN_LEN_KM: f64 = 150.0;", "pub const RANGE_MIN_LEN_KM: f64 = 100.0;", CIV_TEST),
    ("regional floor half the map", RANGE, "pub const RANGE_MIN_LEN_MAP_FRAC: f64 = 0.15;", "pub const RANGE_MIN_LEN_MAP_FRAC: f64 = 0.5;", CIV_TEST),
    ("massifs are ranges", RANGE, "pub const RANGE_MIN_ELONGATION: f64 = 2.0;", "pub const RANGE_MIN_ELONGATION: f64 = 1.5;", CIV_TEST),
    ("4-connected ranges", RANGE, "if (dx, dy) == (0, 0) || nx < 0", "if (dx, dy) == (0, 0) || dx * dy != 0 || nx < 0", CIV_TEST),
    ("spine is the plain centre line", RANGE, "&|i| (field[i] as f64 - cut).max(0.0) + one_m)", "&|_| 1.0)", CIV_TEST),
    ("weighted slice mean ignores weights", FOLLOW, "tsum[b] += t * w;", "tsum[b] += t;", CIV_TEST),
    ("ridge on a range keeps its descriptor", LABELS, 'if lm.kind == "ridge" && world.ranges', 'if lm.kind == "ridge_" && world.ranges', CIV_TEST),
    ("range ranked as a minor landmark", LABELS, "pub const RANGE_LABEL_WEIGHT: f64 = 1.0;", "pub const RANGE_LABEL_WEIGHT: f64 = 0.5;", CIV_TEST),
    ("range rows culled at their point", BRIDGE, "candidates.iter().cloned().partition(is_range)", "(Vec::<cartalith_civ::labels::LabelCandidate>::new(), candidates.to_vec())", GODOT_TEST),
    ("range named from the list index", NAMES, "feature_seed(seed, r.cells[0], r.cells[r.cells.len() - 1])", "feature_seed(seed, 0, 0)", GODOT_TEST),
    ("range named from the Rivers section", NAMES, 'r.cells[r.cells.len() - 1]), "Mountains"))', 'r.cells[r.cells.len() - 1]), "Rivers"))', GODOT_TEST),
    ("owner style ignored", NAMES, "(o.and_then(|f| styles.get(&f)).unwrap_or(world), feature_seed(seed", "(world, feature_seed(seed", GODOT_TEST),
]


def main() -> int:
    survived = 0
    for name, path, old, new, cmd in MUTANTS:
        p = pathlib.Path(path)
        src = p.read_bytes()
        text = src.decode("utf-8")
        assert text.count(old) == 1, f"{name}: literal occurs {text.count(old)} times"
        try:
            p.write_bytes(text.replace(old, new).encode("utf-8"))
            r = subprocess.run(cmd, capture_output=True, text=True, encoding="utf-8", errors="replace")
            out = r.stdout + r.stderr
            if r.returncode == 0:
                verdict = "SURVIVED"
                survived += 1
            elif "test result: FAILED" in out:
                verdict = "KILLED"
            else:
                verdict = "BUILD_ERROR"
                survived += 1
        finally:
            p.write_bytes(src)
        print(f"{verdict:12} {name}", flush=True)
    return 1 if survived else 0


if __name__ == "__main__":
    sys.exit(main())
