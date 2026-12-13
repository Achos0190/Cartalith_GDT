"""BR-1 cause ablations (the README's section 3): each is exact-literal replacements in a worktree of the BR-1 commit
`849a3cc7` holding this batch's `crates/cartalith-godot/tests/coast_detail.rs`, a release build of that harness, the
exe copied out as `<out>/<name>.exe`, the source restored and re-checked. Then run each exe with
`COAST_FIELDS=<dir> COAST_WORLDS=region800 COAST_ARMS=w1 <exe> --ignored --nocapture` and measure the dumps with
`coast_metrics.py port`. Usage: python -I ablate.py <br1_worktree_cartalith-native> <target_dir> <out>"""
import subprocess, os, shutil, glob, sys
ROOT, TARGET, OUT = sys.argv[1].rstrip("/") + "/", sys.argv[2], sys.argv[3]
PW, TL, EN = ROOT + "crates/cartalith-terrain/src/planet_window.rs", ROOT + "crates/cartalith-terrain/src/lib.rs", ROOT + "crates/cartalith-engine/src/lib.rs"
ABL = {
    "br1": [],
    "pull_zero": [(PW, "pub const PLATE_CRUST_PULL: f64 = 0.5;", "pub const PLATE_CRUST_PULL: f64 = 0.0;")],
    "cf_zero": [(PW, "c as f64 + PLATE_CRUST_PULL * plates[id as usize].base", "0.0 * c as f64 + PLATE_CRUST_PULL * plates[id as usize].base")],
    "no_shelf": [(PW, "pub const CONTINENT_PER_LAND: f64 = 1.0 / (1.0 - 0.306);", "pub const CONTINENT_PER_LAND: f64 = 1.0;")],
    "rug_one": [(TL, "let rug = (-(age[i] as f64) * (1.0 + p.age_inf * 6.0)).exp();", "let rug = 1.0f64;")],
    "no_blur": [(EN, "let base_blur_r = plate_base_blur_r(&p.tect);", "let base_blur_r = 0.0 * plate_base_blur_r(&p.tect);")],
}
env = dict(os.environ, CARGO_TARGET_DIR=TARGET, CARGO_PROFILE_RELEASE_LTO="false", CARGO_PROFILE_RELEASE_CODEGEN_UNITS="16")
for name, muts in ABL.items():
    srcs = {}
    for f, o, n in muts:
        srcs.setdefault(f, open(f, encoding="utf-8", newline="").read())
    try:
        for f, o, n in muts:
            s = open(f, encoding="utf-8", newline="").read()
            assert s.count(o) == 1, (name, o)
            open(f, "w", encoding="utf-8", newline="").write(s.replace(o, n))
        r = subprocess.run(["cargo", "test", "--release", "-p", "cartalith-godot", "--test", "coast_detail", "--no-run"], cwd=ROOT, env=env, capture_output=True, text=True)
        assert r.returncode == 0, r.stderr[-3000:]
        exe = max(glob.glob(TARGET + "/release/deps/coast_detail-*.exe"), key=os.path.getmtime)
        shutil.copy(exe, os.path.join(OUT, f"{name}.exe"))
    finally:
        for f, s in srcs.items():
            open(f, "w", encoding="utf-8", newline="").write(s)
    for f, o, n in muts:
        assert open(f, encoding="utf-8", newline="").read().count(o) == 1, ("restore", name)
    print(name, "built", flush=True)
