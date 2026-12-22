"""Named literal mutants of LC-25 against `_drawnriver_probe.tscn` (headless).

usage: python -I drawnriver_mutants.py <project copy> <godot console exe> <scratch dir> [world]
Each mutant edits one script in the copy (nobody else's) and restores it in a `finally`. KILLED needs the RESULT line, no script
error and a FAIL line of the mutant's own leg. With `world`, the last two also run on the real seed 1200 (some minutes each) and must
turn the TOWN 86 check red.
"""
import os, pathlib, subprocess, sys

PROJ, GODOT, SCRATCH = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3])
V, S = "shell/city_viewer_window.gd", "shell/urban_shore.gd"
OLD_RULE = ("	if DRAW.SHORE.draws_map_river(layout):", "	if false:")  # the frame of before this step: the model's river always
REACH = ("const DRAWN_FIT_MAX_GAP := 0.8", "const DRAWN_FIT_MAX_GAP := 0.6")
# name, leg that must fail, file, exact old text (once in the file), new text, on the real world
MUTANTS = [
    ("old_rule", "DRAWN", V, *OLD_RULE, False),
    ("middle_line_for_bank", "DRAWN", V, "pair[1].move_toward(pair[0], widths[k] * 0.5)", "pair[1]", False),
    ("margin_of_the_model_river", "DRAWN", V, "widths[k] * 0.5), widths[k], DRAWN", "widths[k] * 0.5), float(layout.get(\"river_w\", 20.0)), DRAWN", False),
    ("own_test_in_the_draw", "ONE TEST", S, "	if draws_map_river(layout):\n		return PackedVector2Array()\n	return _smooth_outline(layout, \"river\"",
     "	if layout.has(\"drawn_river\"):\n		return PackedVector2Array()\n	return _smooth_outline(layout, \"river\"", False),
    ("reach_of_the_model_river", "REACH", V, *REACH, False),
    ("no_reach_limit", "REACH", V, REACH[0], "const DRAWN_FIT_MAX_GAP := 9.0", False),
    ("old_rule_world", "TOWN 86", V, *OLD_RULE, True),
    ("reach_of_the_model_river_world", "TOWN 86", V, *REACH, True),
]


def run(world=False):
    """One run under a scratch settings folder: (FAIL lines, reached RESULT without a script error)."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, APPDATA=str(SCRATCH), LOCALAPPDATA=str(SCRATCH), CARTALITH_CONFIG_PATH=str(SCRATCH / "c.cfg"))
    args = ["--", "--seed", "1200", "--out", str(SCRATCH / "world.jsonl")] if world else []
    t = subprocess.run([GODOT, "--headless", "--path", str(PROJ), "_drawnriver_probe.tscn"] + args, env=env,
                       capture_output=True, timeout=900).stdout.decode("utf8", "replace")
    return [l for l in t.splitlines() if l.startswith("FAIL ")], "DRAWNRIVER RESULT" in t and "SCRIPT ERROR" not in t


on_world = sys.argv[4:] == ["world"]
fails, ran = run(on_world)
if fails or not ran:
    sys.exit("control is red: %s ran=%s" % (fails, ran))
print("control: green")
bad = 0
for name, leg, f, old, new, world in MUTANTS:
    if world and not on_world:
        continue
    p = PROJ / f
    raw = p.read_bytes()
    text = raw.decode("utf8").replace("\r\n", "\n")
    assert text.count(old) == 1, (name, text.count(old))
    try:
        p.write_bytes(text.replace(old, new).encode("utf8"))
        fails, ran = run(world)
    finally:
        p.write_bytes(raw)
    mine = [l for l in fails if l.startswith("FAIL " + leg)]
    verdict = "BUILD_ERROR" if not ran else ("KILLED" if mine else "SURVIVED")
    bad += verdict != "KILLED"
    print("%-32s %-9s %-11s %s" % (name, leg, verdict, mine[0][:150] if mine else ""))
fails, ran = run()
print("restored: %s" % ("green" if ran and not fails else "RED"))
sys.exit(1 if bad or fails or not ran else 0)
