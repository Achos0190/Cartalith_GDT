"""One literal mutant for each thing GT-export and GT-lod are said to see; each must move the values named for it: `g`
(GT-export's gate world), `y` (its young-volcano world), `p` (its planet), `l` (GT-lod). Both gates run in one debug
test run (the debug digests equal the release gates', shown by the control). The file is restored in `finally`.
Usage: python -I export_mutants.py CARTALITH_NATIVE TARGET_DIR [NAME-PREFIX ...]"""
import os, pathlib, re, subprocess, sys

native = pathlib.Path(sys.argv[1])
G, C = native / "crates/cartalith-godot/src", native / "crates/cartalith-civ/src"
RECORD = {"g": "f6dac009c2e44602", "y": "0ef0dc37d036bde2", "p": "fb343df8d21a5e29", "l": "cc9cbd4d43d24963"}
M = {
    "control": None,
    "lava": (G / "volcano_look.rs", "a.lava_style.min(1.0)), lava_shows)", "a.lava_style.min(0.5)), lava_shows)", "y"),
    "acid tint": (G / "volcano_look.rs", "mix(base, acid, ACID_STRENGTH * w * strength.min(1.0))", "mix(base, acid, 0.5 * ACID_STRENGTH * w * strength.min(1.0))", "yl"),
    "lake colour": (G / "render.rs", "((lc.0 * 0.9 + 12.0).min(255.0)", "((lc.0 * 0.9 + 40.0).min(255.0)", "g"),
    "floor lake (Ruling CC area floor)": (C / "lib.rs", "((LAKE_AREA_FLOOR_REF_CELLS * share).round() as usize).max(1)", "((LAKE_AREA_FLOOR_REF_CELLS * share).round() as usize).max(8)", "g"),
    "painted river": (G / "river_field.rs", "if paint.cov > 0.0 {", "if paint.cov > 2.0 {", "gypl"),
    "valley shade (the fill)": (G / "valley_shade.rs", "out[i] = (u[k] - later) as f32;", "out[i] = (0.5 * (u[k] + surf[k]) - later) as f32;", "gyl"),
    # The cut along a drawn line runs only when a look strokes its rivers (`recut = !rivers_as_water`), which no shipped
    # look does: no export reads it, so no export digest can.  `valley_shade`'s own tests (GT-par) hold it.
    "valley re-cut (no shipped look)": (G / "valley_shade.rs", "const DEPTH_REACH_CELLS: f64 = 1.5;", "const DEPTH_REACH_CELLS: f64 = 3.0;", ""),
    "multi-sun": (G / "render.rs", "0.20 * sz + 0.10).min(1.0)", "0.20 * sz + 0.30).min(1.0)", "gyl"),
    "coast edge": (G / "render.rs", "Some(((0.5 + v / fw).clamp(0.0, 1.0), kind))", "Some(((0.8 + v / fw).clamp(0.0, 1.0), kind))", "g"),
    # The finished grid the tiles measure their local-contrast band from.
    "tile local contrast": (G / "render.rs", "*v = (fine[i] as f64 - blurred[i] as f64) as f32);", "*v = (0.5 * (fine[i] as f64 - blurred[i] as f64)) as f32);", "l"),
    "delta fan widths": (G / "river_delta.rs", "widths.push(w0 * (1.0 - taper * (at / len)));", "widths.push(0.5 * w0 * (1.0 - taper * (at / len)));", "gypl"),
    # Read only when the world is a planet: GT-export's two regional worlds must not move (GT-lod has a planet world).
    "planet latitude": (G / "render.rs", "90.0 - (y / (self.gh.max(2) - 1) as f64) * 180.0", "90.0 - (y / (self.gh.max(2) - 1) as f64) * 170.0", "p"),
    "planet wrap (the relief's east-west neighbours)": (G / "render.rs", "((((x - 1.0) % gw) + gw) % gw, (x + 1.0) % gw)", "((x - 1.0).max(0.0), (x + 1.0).min(gw - 1.0))", "p"),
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
        r = subprocess.run("cargo test -j 3 -p cartalith-godot --lib -- export_digest::export_digest lod_tile_bench::lod_tile_bench --exact --ignored --nocapture --test-threads 1".split(),
                           cwd=native, env=env, capture_output=True, text=True, errors="replace")
        log = r.stdout + r.stderr
        ex = re.findall(r"EXPORT digest-of-digests ([0-9a-f]{16})", log)
        got = dict(zip("gyp", ex), **{"l": v for v in re.findall(r"BENCH digest-of-digests ([0-9a-f]{16})", log)})
        moved = "".join(k for k in RECORD if k in got and got[k] != RECORD[k])
        # The control and the unreachable re-cut must move nothing; every other mutant must move what is named for it,
        # and a planet mutant neither regional export world.
        need = m[3] if m else ""
        ok = len(got) == 4 and r.returncode == 0 and set(need) <= set(moved) and (need != "" or not moved) and (need != "p" or not set("gy") & set(moved))
        bad += not ok
        panic = [l for l in log.splitlines() if "panicked" in l or l.startswith("error[")]
        note = f"  red in the test: {panic[0][:120]}" if panic else ""
        print(f"{name:<36} exit {r.returncode} {' '.join(f'{k}={v}' for k, v in got.items())} moved [{moved}] needs [{need}] {'ok' if ok else 'NOT AS NAMED'}{note}", flush=True)
    finally:
        if keep is not None:
            p.write_bytes(keep)
sys.exit(1 if bad else 0)
