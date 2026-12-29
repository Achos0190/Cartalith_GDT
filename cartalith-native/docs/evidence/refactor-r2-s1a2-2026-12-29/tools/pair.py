"""S1-a2: the project's own probes that reach a merged family, on the parent's copy and on the step's; their check lines compared.

python -I pair.py <godot exe> <parent copy>/godot-project <step copy>/godot-project <scratch> [name...]
A row is a probe, its form's engine flags, its own flags, and whether it needs a window (then under the shared window lock).
Every run has a fresh APPDATA. Lines that say ok / FAIL / PASS / RESULT / a script error are compared as a multiset, with times,
scratch paths and memory addresses made alike. A probe red on both sides with the same lines is a reference, not a fault of the
step. SAME BUT FOR NUMBERS is
printed with the lines: a random world, a clock, a log's size. Exit 1 when a pair differs in more, printed no such line, or was killed at its bound.
The two scratch folders have names of one length: `_panemin`'s footer shows the path, and two letters more moved its widths by
12 px. For a probe that differs, run the parent against itself (the parent's copy twice) before blaming the step."""
import collections, concurrent.futures as cf, os, pathlib, re, shutil, subprocess, sys, time
exe, par, stp, scr = sys.argv[1:5]
R = [("panemin", ["-w"], ["--vp", "1152x648"]), ("panemin", ["-w"], ["--force-touch", "--vp", "1600x1000"]), ("panemin", ["-w"], ["--force-touch", "--vp", "500x1080"]),
     ("lanebpickers", ["-w", "--resolution", "1600x900"], []), ("gsw", ["-w", "--resolution", "1600x900"], []),
     ("rightdock5", ["-w", "--resolution", "1600x900"], []), ("shortcuts", ["--resolution", "1600x900"], []),
     ("cmdindex", ["--resolution", "1600x900"], []), ("lodlevels", ["--resolution", "1600x900"], []),
     ("cartocensus", ["--resolution", "1600x900"], []), ("worldcensus", ["--resolution", "1600x900"], []),
     ("llmset", ["-w", "--resolution", "1600x1000"], []), ("llmset", ["-w", "--resolution", "1280x800"], ["--force-touch"]),
     ("llmset", ["-w", "--resolution", "393x852"], ["--force-touch"]),
     ("projpicker", [], ["--force-touch", "--vp", "1080x2340", "--tag", "phone"]), ("projpicker", [], ["--vp", "1600x900", "--tag", "desktop"]),
     ("welcomepicker", ["-w"], []), ("s1a2dump", ["--resolution", "1600x900"], [])]
LOCK = pathlib.Path("C:/cw/.win_lock"); ME = "s1a2-pair-%d" % os.getpid()
def lines(o):
    out = collections.Counter()
    for l in o.splitlines():
        if re.search(r"\b(ok|fail\w*|pass\w*|result|script error|parse error)\b", l, re.I):
            l = re.sub(r"[A-Za-z]:[/\\][^\s\"')]*", "<path>", l); l = re.sub(r"\d+(\.\d+)? ?(ms|us|s|MB|MiB|GiB)\b", "<n>", l); l = re.sub(r"[@#]\d+|0x[0-9a-f]+", "<id>", l)
            out[" ".join(l.split())] += 1
    return out
def one(name, eng, own, proj, side):
    win = "-w" in eng; d = pathlib.Path(scr) / ("%s_%s_%s" % (name, abs(hash(tuple(eng + own))) % 9999, side)); shutil.rmtree(d, ignore_errors=True); d.mkdir(parents=True)
    env = dict(os.environ, APPDATA=str(d), LOCALAPPDATA=str(d), TEMP=str(d), TMP=str(d), CARTALITH_CONFIG_PATH=str(d / "cartalith.cfg"))
    cmd = [exe, *([] if win else ["--headless"]), "--path", proj, *[e for e in eng if e != "-w"], "res://_%s_probe.tscn" % name, "--", *own]
    while win:
        try: LOCK.mkdir(); (LOCK / "owner").write_text(ME); break
        except FileExistsError: time.sleep(1)
    try:
        t = time.time(); p = subprocess.Popen(cmd, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, env=env)
        try: o, _ = p.communicate(timeout=420); code = p.returncode
        except subprocess.TimeoutExpired: subprocess.run(["taskkill", "/T", "/F", "/PID", str(p.pid)], capture_output=True); o, _ = p.communicate(); code = "TIMEOUT"
    finally:
        if win and (LOCK / "owner").read_text() == ME: (LOCK / "owner").unlink(); LOCK.rmdir()
    o = o.decode("utf-8", "replace"); (d / "out.log").write_text(o, encoding="utf-8")
    return code, lines(o), time.time() - t
def pair(r):
    (ca, a, ta), (cb, b, tb) = one(*r, par, "a"), one(*r, stp, "b")
    ok = ca == cb != "TIMEOUT" and a == b and bool(a)
    num = lambda c: collections.Counter(re.sub(r"\d+(\.\d+)?", "<n>", l) for l in c.elements())
    if not ok and ca == cb != "TIMEOUT" and num(a) == num(b): ok = "numbers"
    s = "%s %s %s %s: exit %s / %s, %d check lines, FAIL-lines %d, %.0f s / %.0f s" % ("same " if ok is True else "SAME BUT FOR NUMBERS" if ok else "DIFFERS", r[0], " ".join(r[1]), " ".join(r[2]), ca, cb, sum(a.values()), sum(n for l, n in a.items() if re.search(r"\bFAIL\b", l)), ta, tb)
    for t, c in (("parent", a - b), ("step", b - a)):
        for l in list(c)[:6]: s += "\n    only %s: %s" % (t, l[:220])
    print(s, flush=True); return ok
want = [r for r in R if len(sys.argv) < 6 or r[0] in sys.argv[5:]]
with cf.ThreadPoolExecutor(2) as ex: res = list(ex.map(pair, want))
print("RESULT %d pairs, %d differ" % (len(res), sum(1 for x in res if not x))); sys.exit(0 if all(res) else 1)
