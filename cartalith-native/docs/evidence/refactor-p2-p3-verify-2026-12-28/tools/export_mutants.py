"""Verifier mutants for GT-export (REFACTOR_PLAN P-2). Each is one literal replacement that must occur exactly once; the
export digest is run and the file restored in `finally`. Built without fat LTO into its own target folder; the unmutated
control must give the recorded values, which shows the build settings move nothing.
Usage: python -I export_mutants.py WORKTREE TARGET NAME [NAME ...]   (NAME `control` is the unmutated tree)."""
import os, pathlib, re, subprocess, sys, time

SRC = "cartalith-native/crates/cartalith-godot/src/"
M = {
    # drawing changes that the gate should see
    "lava_colour": [("volcano_look.rs", "a.lava_style.min(1.0)), lava_shows)", "a.lava_style.min(0.5)), lava_shows)")],
    "crater_acid_lake": [("volcano_look.rs", "mix(base, acid, ACID_STRENGTH * w * strength.min(1.0))", "mix(base, acid, 0.5 * ACID_STRENGTH * w * strength.min(1.0))")],
    "lake_colour": [("render.rs", "((lc.0 * 0.9 + 12.0).min(255.0)", "((lc.0 * 0.9 + 40.0).min(255.0)")],
    "river_painted": [("river_field.rs", "if paint.cov > 0.0 {", "if paint.cov > 2.0 {")],
    "multi_sun_relief": [("render.rs", "0.20 * sz + 0.10).min(1.0)", "0.20 * sz + 0.30).min(1.0)")],
    "river_stroke": [("river_stroke.rs", "layer.fill_triangles(&m.pts, &m.colors, &m.indices);", "if w == 0 { layer.fill_triangles(&m.pts, &m.colors, &m.indices); }")],
    # the test's set-up brought to the live path: a value that moves shows the gate drew something else than the app
    "test_as_live_npr": [("export_digest.rs", "a.npr.peak_m = w.p.peak_m;", "a.npr.multi_sun = true;\n    a.npr.peak_m = w.p.peak_m;")],
    "test_as_live_saveflag": [("export_digest.rs", "ws.river_mask.as_deref(), |r| run(&ctx, &bf, r))", "None, |r| run(&ctx, &bf, r))"),
                              ("export_digest.rs", "ink: ws.river_mask.clone(),", "ink: None,")],
}
BASE = {}


def run(wt, target, name, out):
    edits, saved = M.get(name, []), {}
    try:
        for f, old, new in edits:
            p = wt / SRC / f
            saved.setdefault(p, p.read_bytes())
            text = p.read_bytes()
            assert text.count(old.encode()) == 1, f"{name}: {old!r} occurs {text.count(old.encode())} times"
            p.write_bytes(text.replace(old.encode(), new.replace("\n", "\r\n" if b"\r\n" in text else "\n").encode()))
        env = dict(os.environ, CARGO_TARGET_DIR=target, CARGO_PROFILE_RELEASE_LTO="false",
                   CARGO_PROFILE_RELEASE_CODEGEN_UNITS="16", CARGO_PROFILE_RELEASE_INCREMENTAL="true")
        t = time.time()
        r = subprocess.run("cargo test --release -j 3 -p cartalith-godot --lib export_digest -- --ignored --nocapture --test-threads 1".split(),
                           cwd=wt / "cartalith-native", env=env, capture_output=True, text=True, errors="replace")
        log = r.stdout + r.stderr
        (out / f"{name}.log").write_text(log, encoding="utf-8")
        arts = dict((m[1], m[3]) for m in re.finditer(r"EXPORT (\S+)\s+(\d+) bytes ([0-9a-f]{16})", log))
        totals = re.findall(r"EXPORT digest-of-digests ([0-9a-f]{16})", log)
        if name == "control":
            BASE.update(arts)
            (out / "control_arts.txt").write_text("".join(f"{k} {v}\n" for k, v in arts.items()))
        elif not BASE:
            BASE.update(l.split() for l in (out / "control_arts.txt").read_text().splitlines())
        moved = [k for k, v in arts.items() if BASE.get(k) != v]
        g = sum(not k.startswith("young/") for k in moved)
        line = f"{name:<24} exit {r.returncode} {time.time() - t:5.0f}s totals {' '.join(totals)}  moved: gate {g}/12, young {len(moved) - g}/12"
        if r.returncode:
            line += "  | " + " / ".join(l for l in log.splitlines() if "panicked" in l or l.startswith("error"))[:300]
        print(line, flush=True)
        with open(out / "results.txt", "a", encoding="utf-8") as fh:
            fh.write(line + "\n")
    finally:
        for p, b in saved.items():
            p.write_bytes(b)


out = pathlib.Path(__file__).parent / "mut_out"
out.mkdir(exist_ok=True)
for n in sys.argv[3:]:
    assert n == "control" or n in M, n
    run(pathlib.Path(sys.argv[1]), sys.argv[2], n, out)
