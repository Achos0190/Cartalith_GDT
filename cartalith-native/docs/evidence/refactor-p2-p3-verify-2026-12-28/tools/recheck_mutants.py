"""Verifier mutants for f7538c288: GT-export and GT-lod in one debug test run each. One literal replacement that must
occur exactly once, restored in `finally`. The unmutated control must give the recorded values.
Usage: python -I recheck_mutants.py WORKTREE TARGET OUT_DIR NAME [NAME ...]"""
import os, pathlib, re, subprocess, sys, time

SRC = "cartalith-native/crates/cartalith-godot/src/"
RECORD = {"export": "b068ddb301d8e8a7 aff8e4ee53fe0682", "lod": "63f56503fe5b8124"}
M = {
    "painted_river": ("river_field.rs", "if paint.cov > 0.0 {", "if paint.cov > 2.0 {"),
    "multi_sun": ("render.rs", "0.20 * sz + 0.10).min(1.0)", "0.20 * sz + 0.30).min(1.0)"),
    "acid_tint_half": ("volcano_look.rs", "mix(base, acid, ACID_STRENGTH * w * strength.min(1.0))", "mix(base, acid, 0.5 * ACID_STRENGTH * w * strength.min(1.0))"),
    "valley_fill": ("valley_shade.rs", "out[i] = (u[k] - later) as f32;", "out[i] = (0.5 * (u[k] + surf[k]) - later) as f32;"),
    "coast_edge": ("render.rs", "Some(((0.5 + v / fw).clamp(0.0, 1.0), kind))", "Some(((0.8 + v / fw).clamp(0.0, 1.0), kind))"),
    # new ones: the painted river's floodplain and bank line over the finished export, and the tiles' local contrast
    "river_bank_post": ("render.rs", "let land = 1.0 - bf.water_cover(ctx, gx, gy, (sx, sy));", "let land = 0.0 * bf.water_cover(ctx, gx, gy, (sx, sy));"),
    "tile_local_contrast": ("render.rs", "*v = (fine[i] as f64 - blurred[i] as f64) as f32);", "*v = (0.5 * (fine[i] as f64 - blurred[i] as f64)) as f32);"),
}
wt, target, out = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3])
out.mkdir(exist_ok=True)
for name in sys.argv[4:]:
    assert name == "control" or name in M, name
    keep = None
    try:
        if name in M:
            f, old, new = M[name]
            p = wt / SRC / f
            keep = p.read_bytes()
            assert keep.count(old.encode()) == 1, (name, keep.count(old.encode()))
            p.write_bytes(keep.replace(old.encode(), new.encode()))
        env = dict(os.environ, CARGO_TARGET_DIR=target, TILE_REPS="1", TILE_DIGESTS=str(out / f"{name}_lod.txt"))
        t = time.time()
        r = subprocess.run("cargo test -j 3 -p cartalith-godot --lib -- export_digest::export_digest lod_tile_bench::lod_tile_bench --exact --ignored --nocapture --test-threads 1".split(),
                           cwd=wt / "cartalith-native", env=env, capture_output=True, text=True, errors="replace")
        log = r.stdout + r.stderr
        (out / f"{name}.log").write_text(log, encoding="utf-8")
        ex = " ".join(re.findall(r"EXPORT digest-of-digests ([0-9a-f]{16})", log))
        lod = " ".join(re.findall(r"BENCH digest-of-digests ([0-9a-f]{16})", log))
        word = lambda got, want: "-" if not got else ("MOVED" if got != want else "unchanged")
        line = f"{name:<20} exit {r.returncode} {time.time() - t:4.0f}s  GT-export {ex or '-'} {word(ex, RECORD['export'])}  GT-lod {lod or '-'} {word(lod, RECORD['lod'])}"
        if r.returncode:
            line += "  | " + " / ".join(l for l in log.splitlines() if "panicked" in l or l.startswith("error[") or "assert" in l)[:250]
        print(line, flush=True)
        with open(out / "results.txt", "a", encoding="utf-8") as fh:
            fh.write(line + "\n")
    finally:
        if keep is not None:
            p.write_bytes(keep)
