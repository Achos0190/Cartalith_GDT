"""The thrust sheets' bar mutants on whole worlds (`MOUNTAIN_BELT_REALISM_STUDY.md` section 11.10, "What the Rust must
meet", its last column): each a literal change to the engine's source, applied alone, `mrb_belts` rebuilt fresh, the source
restored at once, then the mutant binary run on its worlds into a folder of its own.

    py -3.11 -I world_mutants.py <repo root> <cargo target dir> <scratch dir> [name...]

Per mutant: `<scratch>/mut/<slug>/` holds its dumps and `run.log`; the mutant binary is `<scratch>/mut/<slug>/mrb.exe`.
`bars.py` (with `BARS_OFF_DIR` at the unmutated run) and `flanks.py` read them; this script only builds and runs. The
literal must occur exactly as many times as stated, or the run stops before touching the file. Must never: leave a file
changed (it restores in `finally` and checks the restore), or build two mutants at once.
"""
import glob
import os
import re
import shutil
import subprocess
import sys

ST = "cartalith-native/crates/cartalith-terrain/src/belt/structure.rs"
FL = "cartalith-native/crates/cartalith-terrain/src/belt/structure/flank.rs"
BELT = "cartalith-native/crates/cartalith-terrain/src/belt.rs"
CAP = "        let cap = (FOLD_RELIEF_PER_KM * cover).min(FOLD_HEIGHT_SHARE * f64::from(inp.env_m[i]).max(0.0));"
CLIP = ("            if !on {\n                *v = 0.0;", "            if false && !on {\n                *v = 0.0;")
FILL = "    let s5 = fill_own(&folded, &sea, inp.zone, &grade7, gw, gh, inp.world, c);"
FILL_AFTER = ("    let s5: Vec<f64> = fill_own(&(0..n).map(|i| s3f[i] + f64::from(fold_m[i])).collect::<Vec<f64>>(), &sea, inp.zone, "
              "&grade7, gw, gh, inp.world, c).iter().enumerate().map(|(i, &v)| v.max(folded[i])).collect();")
SEA_W = ("        if share[i] <= 0.0 || sea[i] {", "        if share[i] <= 0.0 {")
SEA_F = ("            && !sea[i]\n            && !ridge(inp.zone[i]);", "            && !ridge(inp.zone[i]);")
TRIO = ["region3200:31337", "region800:31337", "region1600:483920", "region3200:12345"]

# (slug, bar, [(file, old, new, occurrences)], arm, worlds)
MUTANTS = [
    ("switch_ignored", "Switch-off identity", [(ST, "if inp.sheets {", "if true {", 2)], "c0", ["region3200:31337", "region800:31337"]),
    ("ridge_exclusion", "No sheet on fold ground", [(FL, "            && !sea[i]\n            && !ridge(inp.zone[i]);", "            && !sea[i];", 1)], "c0+sh", TRIO),
    ("toe_dropped", "No sheet on fold ground (E <= 10 clause); Low ground", [(FL, "            && f64::from(inp.env_m[i]) > E_TOE_M\n", "", 1)], "c0+sh", TRIO),
    ("cap_and_clip", "CB-F1", [(ST, CAP, "        let cap = FOLD_RELIEF_PER_KM * cover;", 1), (ST, *CLIP, 1)], "c0+sh", TRIO),
    ("share_1_2", "CB-C2(b)", [(BELT, "pub const FOLD_HEIGHT_SHARE: f64 = 0.8;", "pub const FOLD_HEIGHT_SHARE: f64 = 1.2;", 1)], "c0+sh", TRIO),
    ("joined_after_fill", "CB-R4", [(ST, FILL, FILL_AFTER, 1)], "c0+sh", TRIO),
    ("forelimb_0_5", "Forelimb", [(BELT, "pub const FORELIMB_SHARE: f64 = 0.35;", "pub const FORELIMB_SHARE: f64 = 0.5;", 1)], "c0+sh", TRIO),
    ("w0_90", "Sheet ground", [(ST, "pub const SHEET_W0_KM: f64 = 110.0;", "pub const SHEET_W0_KM: f64 = 90.0;", 1)], "c0+sh", ["region800:12345"]),
    ("sheet_k_1", "The sheets exist", [(ST, "pub const SHEET_K: f64 = 2.0;", "pub const SHEET_K: f64 = 1.0;", 1)], "c0+sh", TRIO),
    ("len_unscaled", "The sheets exist", [(ST, "let (k, salt) = (pass.len_k, pass.salt);", "let (k, salt) = (1.0, pass.salt);", 1)], "c0+sh", TRIO),
    ("clip_dropped", "CB-C3", [(ST, *CLIP, 1)], "c0+sh", TRIO),
    ("clip_and_sea", "B13a, B13b", [(ST, *CLIP, 1), (ST, *SEA_W, 1), (FL, *SEA_F, 1)], "c0+sh", TRIO),
]


def build(root, target, slug, edits, out):
    saved = {}
    try:
        for path, old, new, count in edits:
            p = os.path.join(root, path)
            src = saved.setdefault(p, open(p, encoding="utf-8", newline="").read())
            cur = open(p, encoding="utf-8", newline="").read()
            eol = "\r\n" if "\r\n" in src else "\n"
            o, n = old.replace("\n", eol), new.replace("\n", eol)
            assert cur.count(o) == count, f"{slug}: {cur.count(o)} occurrences of {old[:60]!r}, {count} expected"
            open(p, "w", encoding="utf-8", newline="").write(cur.replace(o, n))
        env = dict(os.environ, CARGO_TARGET_DIR=target)
        r = subprocess.run(["cargo", "test", "--release", "-q", "-p", "cartalith-godot", "--test", "mrb_belts", "--no-run"],
                           cwd=os.path.join(root, "cartalith-native"), env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        m = re.findall(r"\((\S*mrb_belts-[0-9a-f]+\.exe)\)", r.stdout + r.stderr)
        exe = m[-1] if m else max(glob.glob(os.path.join(target, "release", "deps", "mrb_belts-*.exe")), key=os.path.getmtime)
        if "could not compile" in r.stdout + r.stderr:
            raise RuntimeError(f"{slug}: does not compile")
        shutil.copy(exe, os.path.join(out, "mrb.exe"))
    finally:
        for p, src in saved.items():
            open(p, "w", encoding="utf-8", newline="").write(src)
            assert open(p, encoding="utf-8", newline="").read() == src, f"{slug}: restore failed"


def run(root, slug, arm, worlds, out):
    for wd in worlds:
        world, seed = wd.split(":")
        env = dict(os.environ, MRB_WORLDS=world, MRB_SEEDS=seed, MRB_ARMS=arm, MRB_FIELDS=out, MRB_STAGES="1")
        with open(os.path.join(out, "run.log"), "a", encoding="utf-8") as log:
            subprocess.run([os.path.join(out, "mrb.exe"), "--ignored", "--nocapture", "measure_multi_ridge_belts"],
                           cwd=os.path.join(root, "cartalith-native", "crates", "cartalith-godot"), env=env, stdout=log, stderr=subprocess.STDOUT)


if __name__ == "__main__":
    root, target, scratch, want = sys.argv[1], sys.argv[2], sys.argv[3], sys.argv[4:]
    for slug, bar, edits, arm, worlds in MUTANTS:
        if want and slug not in want:
            continue
        out = os.path.join(scratch, "mut", slug)
        os.makedirs(out, exist_ok=True)
        build(root, target, slug, edits, out)
        print(f"built {slug} ({bar})", flush=True)
        run(root, slug, arm, worlds, out)
        print(f"ran {slug} on {' '.join(worlds)}", flush=True)
