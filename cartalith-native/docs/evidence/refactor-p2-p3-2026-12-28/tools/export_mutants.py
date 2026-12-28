"""One literal mutant for each thing the independent check asked GT-export to see; each must move at least one of its two
digests from the recorded value. Debug build (its digests equal the release gate's, shown by the control). The file is
restored in `finally`. Usage: python -I export_mutants.py CARTALITH_NATIVE TARGET_DIR [NAME-PREFIX ...]"""
import os, pathlib, re, subprocess, sys

native = pathlib.Path(sys.argv[1])
G, C = native / "crates/cartalith-godot/src", native / "crates/cartalith-civ/src"
RECORD = ["b068ddb301d8e8a7", "aff8e4ee53fe0682"]  # gate world, young-volcano world
M = {
    "control": None,
    "lava": (G / "volcano_look.rs", "a.lava_style.min(1.0)), lava_shows)", "a.lava_style.min(0.5)), lava_shows)"),
    "acid tint": (G / "volcano_look.rs", "mix(base, acid, ACID_STRENGTH * w * strength.min(1.0))", "mix(base, acid, 0.5 * ACID_STRENGTH * w * strength.min(1.0))"),
    "lake colour": (G / "render.rs", "((lc.0 * 0.9 + 12.0).min(255.0)", "((lc.0 * 0.9 + 40.0).min(255.0)"),
    "floor lake (Ruling CC area floor)": (C / "lib.rs", "((LAKE_AREA_FLOOR_REF_CELLS * share).round() as usize).max(1)", "((LAKE_AREA_FLOOR_REF_CELLS * share).round() as usize).max(8)"),
    "painted river": (G / "river_field.rs", "if paint.cov > 0.0 {", "if paint.cov > 2.0 {"),
    "valley shade (the fill)": (G / "valley_shade.rs", "out[i] = (u[k] - later) as f32;", "out[i] = (0.5 * (u[k] + surf[k]) - later) as f32;"),
    # The cut along a drawn line runs only when a look strokes its rivers (`recut = !rivers_as_water`), which no shipped
    # look does: no export reads it, so no export digest can.  `valley_shade`'s own tests (GT-par) hold it.
    "valley re-cut (no shipped look)": (G / "valley_shade.rs", "const DEPTH_REACH_CELLS: f64 = 1.5;", "const DEPTH_REACH_CELLS: f64 = 3.0;", False),
    "multi-sun": (G / "render.rs", "0.20 * sz + 0.10).min(1.0)", "0.20 * sz + 0.30).min(1.0)"),
    "coast edge": (G / "render.rs", "Some(((0.5 + v / fw).clamp(0.0, 1.0), kind))", "Some(((0.8 + v / fw).clamp(0.0, 1.0), kind))"),
}
env = dict(os.environ, CARGO_TARGET_DIR=sys.argv[2])
bad = 0
for name, m in M.items():
    if sys.argv[3:] and not name.startswith(tuple(sys.argv[3:])):
        continue
    keep = None
    try:
        if m:
            p, old, new = m[:3]
            keep = p.read_bytes()
            assert keep.count(old.encode()) == 1, (name, keep.count(old.encode()))
            p.write_bytes(keep.replace(old.encode(), new.encode()))
        r = subprocess.run("cargo test -j 3 -p cartalith-godot --lib export_digest -- --ignored --nocapture --test-threads 1".split(),
                           cwd=native, env=env, capture_output=True, text=True, errors="replace")
        log = r.stdout + r.stderr
        got = re.findall(r"EXPORT digest-of-digests ([0-9a-f]{16})", log)
        arts = len([1 for l in log.splitlines() if re.search(r"EXPORT \S+\s+\d+ bytes", l)])
        panic = [l for l in log.splitlines() if "panicked" in l or l.startswith("error[")]
        moved = got != RECORD
        bad += moved != bool(m and m[3:] != (False,))
        note = f"  red in the test: {panic[0][:120]}" if panic else ""
        print(f"{name:<36} exit {r.returncode} {' '.join(got) or '-'} ({arts} artifacts) {'MOVED' if moved else 'unchanged'}{note}", flush=True)
    finally:
        if keep is not None:
            p.write_bytes(keep)
sys.exit(1 if bad else 0)
