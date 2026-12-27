# Verifier mutants: 8 of the builder's (by name, from its own list) and 4 of mine; each alone; source restored in finally.
import os, subprocess, sys, hashlib, ast
ROOT = "C:/cw/exitc/cartalith-native/"
src = open(ROOT + "docs/evidence/refactor-r1.5-dateline-names-2026-12-27/tools/mutants.py", encoding="utf-8").read()
ns = {}
exec(src.replace("\nmain(sys.argv[1:])", ""), ns)
theirs = {m[0]: m for m in ns["MUTANTS"]}
pick = ["range_union_unturned", "range_relabel_one", "land_no_snap", "land_long_way", "chain_is_piece", "claim_no_alias",
        "river_rows_not_settled", "one_feature_no_lake"]
R, C, F, L = ns["R"], ns["C"], ns["F"], ns["L"]
mine = [
    ("v_diagonal_down_only", R, "for ny in y.saturating_sub(1)..=(y + 1).min(gh - 1) {", "for ny in y..=(y + 1).min(gh - 1) {", ns["CIV"]),
    ("v_snap_floor_cell", C, "if cells.binary_search(&(cy.round() as usize * gw + cx.round() as usize)).is_err() {", "if cells.binary_search(&(cy as usize * gw + cx as usize)).is_err() {", ns["CIV"]),
    ("v_alias_claim_not_same_spot", L, "return Some(Claim { row, same_key: false, same_spot: true, rank });\n        }\n        // By place", "return Some(Claim { row, same_key: false, same_spot: false, rank });\n        }\n        // By place", ns["GODOT"]),
    ("v_join_only_two_sides", R, "labelled.iter().for_each(|&f| found[f].1.joined = Some(name));", "labelled.iter().take(2).for_each(|&f| found[f].1.joined = Some(name));", ns["CIV"]),
]
env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/exitc-target")
names = sys.argv[1:]
survivors = []
for name, path, old, new, args in [theirs[n] for n in pick] + mine:
    if names and name not in names:
        continue
    p = ROOT + path
    orig = open(p, "rb").read()
    o, n = old.encode(), new.encode()
    if b"\r\n" in orig:
        o, n = o.replace(b"\n", b"\r\n") if b"\r\n" not in o else o, n.replace(b"\n", b"\r\n") if b"\r\n" not in n else n
    assert orig.count(o) == 1, (name, orig.count(o))
    try:
        open(p, "wb").write(orig.replace(o, n))
        if os.environ.get("WHOLE"):
            args = args[:3]
        r = subprocess.run(["cargo", "test", "-q", "-j", "3"] + args, cwd=ROOT, env=env, capture_output=True, text=True, errors="replace")
        out = r.stdout + r.stderr
        if "could not compile" in out:
            v = "DID NOT COMPILE"
        elif r.returncode == 0:
            v = "SURVIVED"
            survivors.append(name)
        else:
            v = "red: " + ", ".join(l.strip().split("::")[-1] for l in out.splitlines() if l.startswith("    ") and "::" in l)[:200]
        print(f"{name}: {v}", flush=True)
    finally:
        open(p, "wb").write(orig)
        assert hashlib.sha256(open(p, "rb").read()).digest() == hashlib.sha256(orig).digest()
print("survivors:", survivors)
