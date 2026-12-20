"""Step 5b's unit-test mutants: each a literal change to the engine's source, applied alone, the named tests run on a
fresh build, the source restored whatever happens (study section 11.10; `MISTAKES.md`: every fix gets a named literal
mutant, each run in isolation).

    py -3.11 -I unit_mutants.py <repo root> <cargo target dir> [name...]   # one line per mutant: KILLED or SURVIVED

A mutant is KILLED only when its tests compile and report `FAILED`; one that does not compile is reported as such (a
weaker kill, and none is expected). The literal must occur exactly as many times as stated, or the run stops before
touching the file. Must never: leave a file changed (it restores in `finally` and checks the restore), or run two
mutants at once.
"""
import os
import subprocess
import sys

ST = "cartalith-native/crates/cartalith-terrain/src/belt/structure.rs"
FL = "cartalith-native/crates/cartalith-terrain/src/belt/structure/flank.rs"
BELT = "cartalith-native/crates/cartalith-terrain/src/belt.rs"
GROUND = "the_sheet_ground_is_the_outer_half"
BESIDE = "the_sheets_stand_on_their_ground"
FORE = "a_sheets_forelimb_is_the_steeper"
SCALED = "a_sheet_is_a_fold_scaled_twice"
ARC = "a_margin_piece_reads_its_arc"
NUMPY = "the_readers_are_numpys"
TREE = "the_tree_finds_the_nearest"

# (name, file, old, new, occurrences, test filter)
MUTANTS = [
    ("S1 divide over all of a station's cells (DIVIDE_TOP 0.9 to 0)", FL, "pub const DIVIDE_TOP: f64 = 0.9;", "pub const DIVIDE_TOP: f64 = 0.0;", 1, GROUND),
    ("S3 W0 110 to 90 km", ST, "pub const SHEET_W0_KM: f64 = 110.0;", "pub const SHEET_W0_KM: f64 = 90.0;", 1, GROUND),
    ("S2 BARE_SHARE 0.5 to 0.51", FL, "pub const BARE_SHARE: f64 = 0.5;", "pub const BARE_SHARE: f64 = 0.51;", 1, GROUND),
    ("S2 BARE_SHARE 0.5 to 0.48", FL, "pub const BARE_SHARE: f64 = 0.5;", "pub const BARE_SHARE: f64 = 0.48;", 1, GROUND),
    ("S3 SHEET_INNER 0.5 to 0.45", ST, "pub const SHEET_INNER: f64 = 0.5;", "pub const SHEET_INNER: f64 = 0.45;", 1, GROUND),
    ("S3 ridge-zone exclusion dropped", FL, "            && !sea[i]\n            && !ridge(inp.zone[i]);", "            && !sea[i];", 1, GROUND),
    ("S3 toe test E > 10 to E > 0", FL, "            && f64::from(inp.env_m[i]) > E_TOE_M\n", "            && f64::from(inp.env_m[i]) > 0.0\n", 1, GROUND),
    ("S1 half-width percentile 98 to 95", FL, "pub const HALF_PCT: f64 = 98.0;", "pub const HALF_PCT: f64 = 95.0;", 1, GROUND),
    ("switch ignored (sheets built with the switch off)", ST, "if inp.sheets {", "if true {", 2, BESIDE),
    ("S9 clip dropped", ST, "            if !on {\n                *v = 0.0;", "            if false && !on {\n                *v = 0.0;", 1, BESIDE),
    ("S6 sheets drawn on the folds' ground", ST, "whalebacks(inp, &sea, &sheet_lam, strike.as_ref(), &pass)", "whalebacks(inp, &sea, &ground, strike.as_ref(), &pass)", 1, BESIDE),
    ("S8 FORELIMB_SHARE 0.35 to 0.5", BELT, "pub const FORELIMB_SHARE: f64 = 0.35;", "pub const FORELIMB_SHARE: f64 = 0.5;", 1, FORE),
    ("S8 front read up the envelope, not down", ST, "[-gx / g, -gy / g]", "[gx / g, gy / g]", 1, FORE),
    ("S5 length scaling dropped", ST, "let (k, salt) = (pass.len_k, pass.salt);", "let (k, salt) = (1.0, pass.salt);", 1, SCALED),
    ("S5 P90 left unscaled", ST, "let sigma = (LEN_P90_KM * k / len_med).ln() / Z90;", "let sigma = (LEN_P90_KM / len_med).ln() / Z90;", 1, SCALED),
    ("S6 the sheets' salt the folds' (86 to 66)", ST, "const SHEET_CANDIDATE_SALT: u64 = 86;", "const SHEET_CANDIDATE_SALT: u64 = 66;", 1, SCALED),
    ("S1 normal not oriented by the arc length", FL, "            if along < 0.0 {\n                (tx, ty) = (-tx, -ty);", "            if false {\n                (tx, ty) = (-tx, -ty);", 1, ARC),
    ("S1 MARGIN_MIN_CELLS 8 to 7", FL, "pub const MARGIN_MIN_CELLS: usize = 8;", "pub const MARGIN_MIN_CELLS: usize = 7;", 1, ARC),
    ("numpy median: the upper middle on an even count", FL, "        (v[h - 1] + v[h]) / 2.0\n", "        v[h]\n", 1, NUMPY),
    ("numpy percentile: the _lerp branch dropped", FL, "    if t >= 0.5 {", "    if false {", 1, NUMPY),
    ("KD tree: far branch on a strict bound (ties lost)", FL, "    if diff * diff <= best.0 {", "    if diff * diff < best.0 {", 1, TREE),
]


def run(root, target, name, path, old, new, count, filt):
    p = os.path.join(root, path)
    src = open(p, encoding="utf-8", newline="").read()
    eol = "\r\n" if "\r\n" in src else "\n"
    o, n = old.replace("\n", eol), new.replace("\n", eol)
    assert src.count(o) == count, f"{name}: {src.count(o)} occurrences of the literal, {count} expected"
    try:
        open(p, "w", encoding="utf-8", newline="").write(src.replace(o, n))
        env = dict(os.environ, CARGO_TARGET_DIR=target)
        r = subprocess.run(["cargo", "test", "-q", "-p", "cartalith-terrain", "--lib", filt], cwd=os.path.join(root, "cartalith-native"),
                           env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
        out = r.stdout + r.stderr
        if "could not compile" in out:
            verdict = "DOES NOT COMPILE"
        elif "FAILED" in out:
            verdict = "KILLED"
        elif "test result: ok" in out and " 0 passed" not in out:
            verdict = "SURVIVED"
        else:
            verdict = "NO TEST RAN"
        why = next((ln.strip() for ln in out.splitlines() if "panicked at" in ln or ln.startswith("assertion") or "left:" in ln), "")
        nxt = out.splitlines()
        msg = ""
        for k, ln in enumerate(nxt):
            if "panicked at" in ln and k + 1 < len(nxt):
                msg = nxt[k + 1].strip()[:160]
                break
        print(f"{verdict:16} {name} [{filt}] {msg or why}", flush=True)
    finally:
        open(p, "w", encoding="utf-8", newline="").write(src)
        assert open(p, encoding="utf-8", newline="").read() == src, f"{name}: restore failed"


if __name__ == "__main__":
    root, target, want = sys.argv[1], sys.argv[2], sys.argv[3:]
    for m in MUTANTS:
        if not want or any(w in m[0] for w in want):
            run(root, target, *m)
