"""The walk probe under the stack catcher, trees and forms in turn. walks2.py <rounds> <first index> [trees]"""
import sys, os, time, shutil, pathlib; sys.path.insert(0, "C:/cw/shv/tools"); sys.stdout.reconfigure(encoding="utf-8")
import shv, dbg
EXE = shv.GODOT.replace("_console.exe", ".exe")
def one(tree, form, i, scene="_fgui2_walk_probe.tscn", user=None):
    name = f"{tree}_wd_{form}_{i}"; out = shv.T / "mine" / name; shutil.rmtree(out, ignore_errors=True); out.mkdir(parents=True)
    sc = shv.T / "scr_mine" / name; shutil.rmtree(sc, ignore_errors=True)
    for x in ("a", "t"): (sc / x).mkdir(parents=True)
    env = dict(os.environ, APPDATA=str(sc / "a"), LOCALAPPDATA=str(sc / "a"), TEMP=str(sc / "t"), TMP=str(sc / "t"), CARTALITH_CONFIG_PATH=str(sc / "a/cartalith_settings.cfg"))
    proj = shv.T / tree / "godot-project"; owner = f"shv-{name}-{os.getpid()}"
    while True:
        try: shv.LOCK.mkdir(); (shv.LOCK / "owner").write_text(owner); break
        except FileExistsError: time.sleep(0.2)
    t = time.time()
    try:
        with open(out / "log.txt", "wb") as lf: rc, info = dbg.run([EXE, "--path", str(proj), "res://" + scene, "--"] + shv.FORMS[form] + (user or ["--out", str(out)]), env, str(proj), lf, 500)
    finally:
        if (shv.LOCK / "owner").read_text() == owner: (shv.LOCK / "owner").unlink(); shv.LOCK.rmdir()
    txt = (out / "log.txt").read_text("utf-8", "replace")
    print(f"WD {tree} {form} {i} rc=0x{rc:x} {time.time() - t:.0f}s {[l for l in txt.splitlines() if 'WALK ----' in l or 'RESULT' in l][-1:]}", flush=True)
    if info: (out / "crash.txt").write_text("\n\n".join(info), encoding="utf-8"); print(info[0][:1800], flush=True)
    for p in out.glob("*.png"): p.unlink()
    shutil.rmtree(sc, ignore_errors=True)
if __name__ == "__main__":
    n, base = int(sys.argv[1]), int(sys.argv[2]); trees = sys.argv[3].split(",") if len(sys.argv) > 3 else ["after", "before"]
    for i in range(base, base + n):
        for f in ("tablet", "desktop"):
            for t in trees: one(t, f, i); time.sleep(12)
    print("WALKS2 DONE")
