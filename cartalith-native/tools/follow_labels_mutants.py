"""Rust mutants for the lake and ridge line labels (the rest of Ruling IT item 2, 2026-12-06).

Shell mutants (`--shell GODOT ROOT`): each is applied to ROOT's scratch copy of `map_overlay.gd` (never the tree's)
and graded by `follow_labels_drive.gd`'s edit phase (an optional fourth argument keeps the mutants whose name holds it) on the desktop (`fennara_drive.py`): KILLED when the drive exits 1.

Each mutant is an exact literal replacement that must occur once; the file is restored in a `finally`. A mutant is
KILLED when its test command fails with test failures, BUILD_ERROR when it does not compile (reported apart), and
SURVIVED when the tests pass. Run from `cartalith-native` with CARGO_TARGET_DIR set to your own target.
"""
import os, pathlib, subprocess, sys

CIV = "crates/cartalith-civ/src/labels/follow.rs"
LINE = "crates/cartalith-godot/src/label_bridge/line.rs"
CIV_TEST = ["cargo", "test", "-j", "4", "-p", "cartalith-civ", "--lib", "labels::follow"]
LINE_TEST = ["cargo", "test", "-j", "4", "-p", "cartalith-godot", "--lib", "label_bridge::line"]

MUTANTS = [
    ("round lakes take their principal axis", CIV, "pub const LAKE_AXIS_MIN_ELONGATION: f64 = 1.5;", "pub const LAKE_AXIS_MIN_ELONGATION: f64 = 1.0;", CIV_TEST),
    ("narrow stretches carry the name", CIV, "pub const LAKE_AXIS_WIDE_FRAC: f64 = 0.5;", "pub const LAKE_AXIS_WIDE_FRAC: f64 = 0.0;", CIV_TEST),
    ("no centre-line smoothing", CIV, "pub const LAKE_AXIS_SMOOTH_BINS: usize = 2;", "pub const LAKE_AXIS_SMOOTH_BINS: usize = 0;", CIV_TEST),
    ("slices centred on land kept", CIV, "LAKE_AXIS_WIDE_FRAC * wmax && on_lake(point(b, t))", "LAKE_AXIS_WIDE_FRAC * wmax", CIV_TEST),
    ("crest walk never stops on low ground", CIV, "pub const CREST_KEEP_FRAC: f64 = 0.6;", "pub const CREST_KEEP_FRAC: f64 = 0.0;", CIV_TEST),
    ("crest walk takes the lowest cell ahead", CIV, "if pick.is_none_or(|(_, hp)| hn > hp) {", "if pick.is_none_or(|(_, hp)| hn < hp) {", CIV_TEST),
    ("lake flood crosses a diagonal", LINE, "(y + 1 < gh).then(|| i + gw)];", "(y + 1 < gh).then(|| i + gw), (x + 1 < gw && y + 1 < gh).then(|| i + gw + 1), (x > 0 && y > 0).then(|| i - gw - 1)];", LINE_TEST),
]


SHELL = [
    ('lake names measured at their zoom size', 'if String(lb.get("size_mode", "")) != "fixed":\n\t\tml = lb.duplicate()', 'if false:\n\t\tml = lb.duplicate()'),
    ('no lake width rule', 'if fl.has("width") and lu', 'if false and lu'),
    ("a ridge's own mark blocks its name", 'if String(fl.get("kind", "")) == "ridge":\n\t\town =', 'if false:\n\t\town ='),
    ('laid names hit-tested at their point', 'if lb.has(LIVE_LINE_KEY):\n\t\t\tfor b: Rect2 in lb[LIVE_LINE_KEY]["boxes"]:', 'if false:\n\t\t\tfor b: Rect2 in lb[LIVE_LINE_KEY]["boxes"]:'),
    ('an edited name leaves its line', 'and not _follow_line_for(lb).is_empty():\n\t\t\tedited_lines.append(lb)', 'and false:\n\t\t\tedited_lines.append(lb)'),
]


def shell(godot: str, root: str, only: str = "") -> int:
    p = pathlib.Path(root) / "godot-project" / "map_overlay.gd"
    survived = 0
    for name, old, new in [m for m in SHELL if only in m[0]]:
        src = p.read_bytes()
        text = src.decode("utf-8").replace(chr(13) + chr(10), chr(10))
        assert text.count(old) == 1, f"{name}: literal occurs {text.count(old)} times"
        try:
            p.write_bytes(text.replace(old, new).encode("utf-8"))
            r = subprocess.run([sys.executable, "-I", "fennara_drive.py", godot, "--shell", "desktop", "res://tools/follow_labels_drive.gd",
                                "--dll", str(pathlib.Path(root) / "target" / "debug" / "cartalith_godot.dll"), "--out",
                                str(pathlib.Path(root) / "mutant_out"), "--root", root, "--timeout", "900"],
                               capture_output=True, text=True, encoding="utf-8", errors="replace", cwd=pathlib.Path(__file__).parent)
            fails = [l for l in r.stdout.splitlines() if l.startswith("FAIL")]
            verdict = "KILLED" if r.returncode == 1 and fails else ("SURVIVED" if r.returncode == 0 else f"NO_RUN({r.returncode})")
            if verdict != "KILLED":
                survived += 1
        finally:
            p.write_bytes(src)
        print(f"{verdict:12} {name}  {fails[:3] if verdict == 'KILLED' else ''}", flush=True)
    return 1 if survived else 0


def main() -> int:
    if sys.argv[1:2] == ["--shell"]:
        return shell(sys.argv[2], sys.argv[3], sys.argv[4] if len(sys.argv) > 4 else "")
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
