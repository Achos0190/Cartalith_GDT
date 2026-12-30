"""T5-a0: runs `t5a0_live_probe.gd` on two project copies (parent, step) and compares what the moved code answers.

    python -I live.py <parent copy> <step copy> <scratch folder>

A copy is `make_copy.sh`'s, with its library. Equal: every `ANSWER` line and every reason a refusal prints. Free space must be
what Windows says at that moment (within 256 MB: other programs write), and not the size of the volume; memory within 5 % of the
working set `tasklist` shows. Exit 0 only when all of it holds. Must never write outside the scratch folder.
"""
import os
import pathlib
import re
import shutil
import subprocess
import sys

GODOT = r"C:\Users\Vincent\Godot\4.8-stable\Godot_v4.8-stable_win64_console.exe"
PROBE = str(pathlib.Path(__file__).resolve().parent / "t5a0_live_probe.gd")
MB = 1 << 20


def run(copy, scratch):
    """One run: (the lines to compare, the faults of its live figures)."""
    app = pathlib.Path(scratch) / pathlib.Path(copy).name
    app.mkdir(parents=True, exist_ok=True)
    env = {**os.environ, **{k: str(app) for k in ("APPDATA", "LOCALAPPDATA", "TEMP", "TMP")}, "CARTALITH_CONFIG_PATH": str(app / "cfg")}
    p = subprocess.Popen([GODOT, "--headless", "--path", copy + "/godot-project", "--script", PROBE, "--", str(app)], env=env,
                         stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True, encoding="utf-8", errors="replace")
    same, bad = [], []
    for line in p.stdout:
        line = line.rstrip()
        if line.startswith("ANSWER") or "cartalith-godot: preview_" in line:
            same.append(line)
        elif line.startswith("LIVE free"):
            path, got = line[len("LIVE free "):].split(" | ")
            root = path[:3] if re.match(r"[A-Z]:/", path) else None
            want = shutil.disk_usage(root) if root and os.path.exists(root) else None
            print("  ", line, "| Windows:", want and want.free)
            if want and not (abs(int(got) - want.free) < 256 * MB and abs(int(got) - want.total) > 256 * MB):
                bad.append(line)
            if root and not want and int(got) != -1:
                bad.append(line)
        elif line.startswith("LIVE memory"):
            pid, got = line[len("LIVE memory "):].split(" | ")
            t = subprocess.run(["tasklist", "/FI", f"PID eq {pid}", "/FO", "CSV", "/NH"], capture_output=True, text=True).stdout
            seen = int(re.sub(r"\D", "", t.strip().split('","')[-1])) * 1024
            print("  ", line, "| tasklist:", seen)
            if abs(int(got) - seen) > seen * 0.05:
                bad.append(line)
    try:
        p.wait(60)
    except subprocess.TimeoutExpired:
        p.kill()  # our own program, by its handle
        bad.append("the run did not end")
    return same, bad


faults, runs = [], []
for copy in sys.argv[1:3]:
    print(copy)
    same, bad = run(copy, sys.argv[3])
    print(f"   {len(same)} lines, {sum('| 0 ' not in l for l in same if l.startswith('ANSWER preview'))} previews drawn")
    runs.append(same)
    faults += bad
for a, b in zip(*runs):
    if a != b:
        faults.append(f"{a}\n   became {b}")
if len(runs[0]) != len(runs[1]) or len(runs[0]) < 50:
    faults.append(f"{len(runs[0])} and {len(runs[1])} lines")
print("\n".join(faults) or f"EQUAL: {len(runs[0])} lines, live figures hold")
sys.exit(bool(faults))
