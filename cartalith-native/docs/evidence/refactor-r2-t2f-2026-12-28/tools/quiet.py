"""T2-f's time gate on a quiet machine, and what of the planet's 2.3 s since G0-k is the machine. Written before it was run.

The slot: C:/cw/.quiet_wanted is made (never over another's), the other lanes' programs are waited for (at most 15 minutes; nothing is stopped), and the file is
removed at the end whatever happens. No run starts that could end after 29 minutes from the file's making.
Runs, GT-time's command with five timed generations a process:
  1. five rounds of parent (0c5eb1691), step (644394b97) and copy (byte-identical to parent), the order changed every round and written below;
  2. three rounds of g0k (6fd2a9f7e, the commit of the record of 2026-12-21) and parent.
Beside each run: the other programs seen before and after it, and the share of the whole processor that others used while it ran.
THE BAR for T2-f, set by the coordinator beforehand: a stop is step over parent by more than 3 % in the median AND by more than the copy's own difference from parent.
Nothing is left out: a disturbed run is marked, not dropped."""
import ctypes, ctypes.wintypes as w, json, os, pathlib, re, statistics as st, subprocess, sys, time
R = "C:/cw/fx08c_t2f"
FLAG = pathlib.Path("C:/cw/.quiet_wanted")
OUT = pathlib.Path(sys.argv[1])
CWD = {"g0k": "C:/cw/fx08c_g0k/cartalith-native/crates/cartalith-godot"}
ORDERS = [("parent", "step", "copy"), ("step", "copy", "parent"), ("copy", "parent", "step"), ("parent", "copy", "step"), ("step", "parent", "copy")]
OLD = [("g0k", "parent"), ("parent", "g0k"), ("g0k", "parent")]
EXE = {"parent": "parent.exe", "step": "step.exe", "copy": "parent2.exe", "g0k": "g0k.exe"}
PS = r"Get-Process | Where-Object { $_.ProcessName -match '^(cargo|rustc|link|lld|clippy|rustdoc|Godot|cartalith|build-script)' -or $_.Path -match '^C:\\cw\\' } | Where-Object { $_.Path -notmatch 'fx08c_t2f' } | ForEach-Object { $_.ProcessName + ':' + $_.Id }"
def others():
    return sorted(subprocess.run(["pwsh", "-NoProfile", "-Command", PS], capture_output=True, text=True).stdout.split())
def busy():
    """Processor seconds used by the whole machine so far (kernel holds idle)."""
    i, k, u = (w.FILETIME() for _ in range(3))
    assert ctypes.windll.kernel32.GetSystemTimes(ctypes.byref(i), ctypes.byref(k), ctypes.byref(u))
    s = lambda x: (x.dwHighDateTime << 32 | x.dwLowDateTime) / 1e7
    return s(k) + s(u) - s(i)
def log(**d):
    d["at"] = time.strftime("%H:%M:%S")
    with OUT.open("a", encoding="utf-8", newline="\n") as f: f.write(json.dumps(d) + "\n")
def run(part, rnd, side):
    before, b0, t0 = others(), busy(), time.time()
    env = {k: v for k, v in os.environ.items() if not k.startswith(("SNAP_", "RAYON", "CARGO"))} | {"SNAP_WORLD": "world40k", "SNAP_REPS": "5"}
    p = subprocess.Popen([f"{R}/exe/{EXE[side]}", "device_stage_bench", "--ignored", "--nocapture", "--test-threads", "1"], stdout=subprocess.PIPE, stderr=subprocess.STDOUT,
                         env=env, cwd=CWD.get(side, "C:/cw/fx08c/cartalith-native/crates/cartalith-godot"), text=True, encoding="utf-8", errors="replace")
    o = p.communicate()[0]; wall = time.time() - t0; used = busy() - b0
    t = [w.FILETIME() for _ in range(4)]
    assert ctypes.windll.kernel32.GetProcessTimes(w.HANDLE(int(p._handle)), *[ctypes.byref(x) for x in t])
    cpu = sum((x.dwHighDateTime << 32 | x.dwLowDateTime) for x in t[2:]) / 1e7
    stages = {}
    for name, ms in re.findall(r"^STAGE rep=\d+ +(?:\d+|--) (.+?) +([\d.]+) ms", o, re.M): stages.setdefault(name.strip(), []).append(float(ms))
    stages["TOTAL"] = [float(x) for x in re.findall(r"^TOTAL rep=\d+ ([\d.]+) ms", o, re.M)]
    assert p.returncode == 0 and len(stages["TOTAL"]) == 5 == len(stages["terrain total"]), o[-600:]
    log(part=part, round=rnd, side=side, stages=stages, cpu_s=round(cpu, 1), wall_s=round(wall, 1), others_share=round(100 * (used - cpu) / (wall * os.cpu_count()), 1),
        before=before, after=others(), digest=re.search(r"DIGEST .*", o)[0], config=re.search(r"CONFIG .*", o)[0])
made = False
try:
    with FLAG.open("x") as f: f.write(f"lane r2-t2f (C:/cw/fx08c), GT-time, from {time.strftime('%H:%M:%S')}, at most 30 minutes\n")
    made, start = True, time.time()
    log(flag="made")
    calm = 0
    while calm < 2 and time.time() - start < 900:
        seen = others(); calm = 0 if seen else calm + 1
        log(waiting=seen); time.sleep(10)
    log(quiet=calm >= 2, waited_s=round(time.time() - start))
    for part, rounds in (("t2f", ORDERS), ("g0k", OLD)):
        for n, order in enumerate(rounds):
            for side in order:
                if time.time() - start > 29 * 60 - 75: log(skipped=[part, n, side], why="the slot's time"); continue
                run(part, n, side)
finally:
    if made: FLAG.unlink(missing_ok=True); log(flag="removed", held_s=round(time.time() - start))
