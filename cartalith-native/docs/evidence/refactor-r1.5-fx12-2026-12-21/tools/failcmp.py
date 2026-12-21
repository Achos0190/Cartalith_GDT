"""Compare FAIL-line sets per cell between a reference log folder and a run log folder (paths and digits normalised)."""
import sys, re, pathlib
def fails(p):
    out = []
    for l in p.read_text(errors="replace").splitlines():
        if re.search(r"\bFAIL\b", l) and "0 FAIL" not in l:
            l = re.sub(r"[A-Za-z]:[/\\][^ ')\"]*", "<path>", l)
            l = re.sub(r"\d+(\.\d+)?", "#", l)
            out.append(l.strip())
    return out
def build(p):
    m = re.search(r"Cartalith shell build (\S+)", p.read_text(errors="replace"))
    return m.group(1) if m else "?"
ref, run = pathlib.Path(sys.argv[1]), pathlib.Path(sys.argv[2])
for lg in sorted(run.glob("*.log")):
    base = re.sub(r"_(b|d\d)$", "", lg.stem)
    r = ref / (base + ".log")
    if not r.exists():
        print(f"{lg.stem}: no reference log"); continue
    a, b = set(fails(r)), set(fails(lg))
    print(f"{lg.stem}: ref {len(fails(r))} FAIL lines, run {len(fails(lg))}; build ref={build(r)} run={build(lg)}")
    for x in sorted(a - b): print("   only in ref:", x[:170])
    for x in sorted(b - a): print("   only in run:", x[:170])
