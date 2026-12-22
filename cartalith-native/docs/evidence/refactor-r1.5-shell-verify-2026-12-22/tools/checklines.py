"""Every PROBES cell of the merged tree against its reference check lines: FX-12's run a where it exists, R0's log otherwise. Uses frame_gate.py's own normalisers."""
import importlib.util, pathlib, sys, collections, re
sys.stdout.reconfigure(encoding="utf-8")
R = pathlib.Path("C:/cw/shellc/cartalith-native"); sys.path.insert(0, str(R / "tools"))
sp = importlib.util.spec_from_file_location("fg", R / "tools/frame_gate.py"); fg = importlib.util.module_from_spec(sp); sp.loader.exec_module(fg)
E = R / "docs/evidence"; N = fg._NORMALISERS
def norm(l):
    try: l = l.encode("cp1252").decode("utf-8")      # the committed reference logs hold UTF-8 read as cp1252
    except UnicodeError: pass
    l = l.replace("\u202f", " ")
    for rx, to in N: l = rx.sub(to, l)
    return re.sub(r"\s+", " ", l).strip()
OK = re.compile(r"\b(ok|OK|PASS|pass)\b"); BAD = re.compile(r"FAIL|ABORT|SCRIPT ERROR|WATCHDOG")
def cls(t):
    o, b = collections.Counter(), collections.Counter()
    for l in t.splitlines():
        n = norm(l)
        if BAD.search(n) and not re.search(r"\b0 (FAIL|fail)|fails?=0", n): b[n] += 1
        elif OK.search(n): o[n] += 1
    return o, b
bare = lambda c: collections.Counter(re.sub(r"[-+]?\d[\d. ]*", "#", l) for l in c.elements())
for p in sorted(pathlib.Path("C:/cw/shv/out_after/logs").glob("*.log")):
    a = E / "refactor-r1.5-fx12-probes-2026-12-21/check_lines" / f"{p.stem}_a.txt"; b = E / "refactor-r0-2026-12-21/baseline_gui/logs" / p.name; ref = a if a.exists() else b
    if not ref.exists(): print(f"{p.stem}: no reference"); continue
    o, f = cls(p.read_text("utf-8", "replace")); ro, rf = cls(ref.read_text("utf-8", "replace"))
    miss = ro - o; hard = bare(ro) - bare(o)
    print(f"{p.stem}: ok {sum(o.values())} (ref {sum(ro.values())}, {'FX-12 a' if ref == a else 'R0'}), FAIL {sum(f.values())} (ref {sum(rf.values())}); reference ok lines missing {sum(miss.values())}, still missing once numbers are masked {sum(hard.values())}")
    for l in list((f - rf))[:3]: print("     NEW FAIL", l[:200])
    for l in list(hard)[:3]: print("     MISSING ", l[:200])
