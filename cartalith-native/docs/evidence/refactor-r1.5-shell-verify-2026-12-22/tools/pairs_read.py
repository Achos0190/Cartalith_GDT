"""Compare the two trees' logs of each probe pair (mine/before_pair<P>_desktop, mine/after_pair<P>_desktop)."""
import re, sys, pathlib, collections
sys.stdout.reconfigure(encoding="utf-8")
M = pathlib.Path("C:/cw/shv/mine")
def norm(l):
    l = l.replace("\u202f", "~")
    l = re.sub(r"\b\d+(\.\d+)?\s?(ms|s)\b", "<T>", l); l = re.sub(r"[A-Za-z]:[/\\][^\s'\"]*", "<PATH>", l); l = re.sub(r"@\w+@\d+", "@N", l); return re.sub(r"\s+", " ", l).strip()
bad = lambda l: re.search(r"FAIL|ABORT|SCRIPT ERROR|MISMATCH|\bBAD\b|!!|XX", l) and not re.search(r"\b0 (FAIL|fail)|fail(s|ures)?=0", l)
good = lambda l: re.search(r"(?i)\b(ok|pass)\b", l)
for b in sorted(M.glob("before_pair*")):
    p = b.name[len("before_pair"):-len("_desktop")]; a = M / f"after_pair{p}_desktop"
    if not (a / "log.txt").exists(): print(p, "after missing"); continue
    A, B = [(d / "log.txt").read_text("utf-8", "replace").splitlines() for d in (b, a)]
    fa, fb = [collections.Counter(norm(l) for l in x if bad(l)) for x in (A, B)]
    print(f"{p}: bad {sum(fa.values())} -> {sum(fb.values())}, ok {sum(bool(good(l)) for l in A)} -> {sum(bool(good(l)) for l in B)} | last: {norm(B[-1])[:90] if B else ''}")
    for l in fb - fa: print("    NEW ", l[:230])
    for l in fa - fb: print("    GONE", l[:230])
