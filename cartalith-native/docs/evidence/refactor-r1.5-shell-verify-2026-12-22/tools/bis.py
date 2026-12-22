"""Exit-crash comparison, plain runs (no debugger): bis.py <first index> <rounds> <forms> <trees>. Two runs per lock hold."""
import sys, time, os, itertools; sys.path.insert(0, "C:/cw/shv/tools"); sys.stdout.reconfigure(encoding="utf-8")
import shv
b, n = int(sys.argv[1]), int(sys.argv[2]); forms = sys.argv[3].split(","); trees = sys.argv[4].split(",")
jobs = [(t, f, i) for i in range(b, b + n) for f in forms for t in trees]
for k in range(0, len(jobs), 2):
    me = f"shv-bis-{os.getpid()}"
    while True:
        try: shv.LOCK.mkdir(); (shv.LOCK / "owner").write_text(me); break
        except FileExistsError: time.sleep(0.2)
    try:
        for t, f, i in jobs[k:k + 2]:
            out = shv.T / "mine" / f"{t}_bis_{f}_{i}"; sav = sys.stdout; sys.stdout = open(os.devnull, "w")
            try: rc, txt = shv.go(t, f, "bis", tag=str(i), scene="_fgui2_walk_probe.tscn", user=["--out", str(out)], timeout=500, quiet=True, nolock=True)
            finally: sys.stdout = sav
            print(f"BIS {t} {f} {i} rc={rc if isinstance(rc, str) else hex(rc)} {[l[5:] for l in txt.splitlines() if 'WALK ----' in l]}", flush=True)
            for p in out.glob("*.png"): p.unlink()
    finally:
        if (shv.LOCK / "owner").read_text() == me: (shv.LOCK / "owner").unlink(); shv.LOCK.rmdir()
    time.sleep(7)
print("BIS DONE")
