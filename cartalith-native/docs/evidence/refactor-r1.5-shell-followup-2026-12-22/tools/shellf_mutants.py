"""Named literal mutants of the two shell follow-ups, against `_shellf_probe.tscn` (headless, literal checks only).

usage: python -I shellf_mutants.py <project copy> <godot console exe> <scratch dir>
The project copy must be nobody else's: each mutant edits one script in it and restores it in a `finally`. KILLED needs the
RESULT line, no script error and a FAIL line of the mutant's own leg; anything else is BUILD_ERROR or SURVIVED.
"""
import os, pathlib, subprocess, sys

PROJ, GODOT, SCRATCH = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3])
V, C = "shell/city_viewer_window.gd", "shell/workspaces/civilization_workspace.gd"
# name, leg that must fail, file, exact old text (once in the file), new text
MUTANTS = [
    ("no_limit", "RIVER", V, "var margin := Vector2(m, m).min(limit.max(Vector2.ONE * WATER_FIT_MIN_SHOWN_M))", "var margin := Vector2(m, m)"),
    ("limit_a_third", "RIVER", V, "const WATER_FIT_MIN_TOWN := 0.6", "const WATER_FIT_MIN_TOWN := 0.3"),
    ("water_may_vanish", "RIVER", V, "limit.max(Vector2.ONE * WATER_FIT_MIN_SHOWN_M)", "limit"),
    ("north_and_west_forgotten", "RIVER", V, "(most - (built.end - best_pt)).min(", "(most).min("),
    ("south_and_east_forgotten", "RIVER", V, ".min(most - (best_pt - built.position))", ""),
    ("both_sides_forgotten", "RIVER", V, ".min(most * 0.5)", ""),
    # The line of before Ruling LC item 24: the id as a place in the array.
    ("id_is_an_array_index", "FACTION", C, "String(names.get(f, \"Faction %d\" % f))",
     "\"Faction %d\" % f if f >= bridge.get_factions().size() else String(bridge.get_factions()[f].get(\"name\", \"\"))"),
]


def run():
    """One headless run under a scratch settings folder: (FAIL lines, reached RESULT without a script error)."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, APPDATA=str(SCRATCH), LOCALAPPDATA=str(SCRATCH), CARTALITH_CONFIG_PATH=str(SCRATCH / "c.cfg"))
    t = subprocess.run([GODOT, "--headless", "--path", str(PROJ), "_shellf_probe.tscn"], env=env,
                       capture_output=True, timeout=300).stdout.decode("utf8", "replace")
    return [l for l in t.splitlines() if l.startswith("FAIL ")], "SHELLF RESULT" in t and "SCRIPT ERROR" not in t


fails, ran = run()
if fails or not ran:
    sys.exit("control is red: %s ran=%s" % (fails, ran))
print("control: green")
bad = 0
for name, leg, f, old, new in MUTANTS:
    p = PROJ / f
    raw = p.read_bytes()
    text = raw.decode("utf8").replace("\r\n", "\n")
    assert text.count(old) == 1, (name, text.count(old))
    try:
        p.write_bytes(text.replace(old, new).encode("utf8"))
        fails, ran = run()
    finally:
        p.write_bytes(raw)
    mine = [l for l in fails if l.startswith("FAIL " + leg)]
    verdict = "BUILD_ERROR" if not ran else ("KILLED" if mine else "SURVIVED")
    bad += verdict != "KILLED"
    print("%-26s %-8s %-11s %s" % (name, leg, verdict, mine[0][:130] if mine else ""))
fails, ran = run()
print("restored: %s" % ("green" if ran and not fails else "RED"))
sys.exit(1 if bad or fails or not ran else 0)
