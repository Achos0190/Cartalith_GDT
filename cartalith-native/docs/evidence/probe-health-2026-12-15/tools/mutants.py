"""Literal mutants for the 2026-12-15 probe-health lane, run on the scratch project copy (never the worktree).
Each: copy the worktree file into the scratch copy, replace ONE literal (asserted to occur once), run the light probe's
named legs windowed under the shared lock (run.sh), restore the file in `finally`, and require at least one FAIL line."""
import pathlib, subprocess, sys, shutil
WT = pathlib.Path("C:/cw/ph/cartalith-native/godot-project")
PR = pathlib.Path("C:/cw/ph_scratch/proj")
MUT = {
    # The quadtree fix: a resident wanted kid is no longer kept, so it is evicted and asked again.
    "kid_not_kept": ("shell/view3d_quadtree.gd", '\t\t\t\t_tiles[kk]["used"] = _frame\r\n', '\t\t\t\tpass\r\n', "c"),
    # The short run: leg R's one sweep row at the shader's relight_k is not taken.
    "no_default_row": ("_view3d_light_probe.gd", "SWEEP_K.filter(func(kk): return absf(float(kk) - kd) < 1e-4)",
                       "SWEEP_K.filter(func(kk): return absf(float(kk) - kd) < -1.0)", "r"),
}
names = sys.argv[1:] or list(MUT)
bad = 0
for n in names:
    rel, old, new, legs = MUT[n]
    src = (WT / rel).read_bytes().decode("utf-8")
    assert src.count(old) == 1, (n, src.count(old))
    try:
        (PR / rel).write_bytes(src.replace(old, new).encode("utf-8"))
        subprocess.run([r"C:\Program Files\Git\usr\bin\bash.exe", "C:/cw/ph_scratch/run.sh", f"mut_{n}", "1600x900", "_view3d_light_probe.tscn", "--",
                        "--out", f"C:/cw/ph_scratch/out/mut_{n}", "--legs", legs])
    finally:
        shutil.copy(WT / rel, PR / rel)
    log = pathlib.Path(f"C:/cw/ph_scratch/mut_{n}.log").read_text(encoding="utf-8", errors="replace")
    fails = [l for l in log.splitlines() if l.startswith("FAIL")]
    print(f"MUTANT {n}: {'RED (killed)' if fails else 'GREEN (SURVIVED)'}; {fails[0][:200] if fails else '-'}")
    bad += 0 if fails else 1
sys.exit(1 if bad else 0)
