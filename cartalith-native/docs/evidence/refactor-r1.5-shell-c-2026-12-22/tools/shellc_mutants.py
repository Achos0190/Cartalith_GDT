"""Named literal mutants of R1.5 block C's shell items, against `_shellc_probe.gd` (headless).

usage: python -I shellc_mutants.py <project copy> <godot console exe> <scratch dir>

The project copy must be nobody else's: each mutant edits one script in it, runs the probe and restores the file in a
`finally`. A mutant is KILLED only when the probe ran to its RESULT line and a FAIL line names the item the mutant
belongs to; a script error or a missing RESULT line is BUILD_ERROR, never a kill. The unmutated copy must pass first.
"""
import os, pathlib, subprocess, sys

PROJ, GODOT, SCRATCH = pathlib.Path(sys.argv[1]), sys.argv[2], pathlib.Path(sys.argv[3])
# name, item prefix that must fail, file, exact old text (once in the file), new text
MUTANTS = [
    ("no_row_key", "FX-03", "shell/dcc_widgets.gd", "return a[0] > b[0] if a[0] != b[0] else a[1] < b[1])", "return a[0] > b[0])"),
    ("absent_garrison_is_zero", "FX-03", "shell/faction_roster_window.gd", "return [int(p.has(\"garrison\")), int(p.get(\"garrison\", 0))", "return [int(p.get(\"garrison\", 0))"),
    ("vault_no_row_key", "FX-03", "shell/vault_window.gd", "return int(a[\"index\"]) < int(b[\"index\"]))", "return false)"),
    ("sign_is_a_digit", "FX-13", "shell/dcc_units.gd", "var from := 1 if text.begins_with(\"-\") else 0", "var from := 0"),
    ("ordinary_space", "FX-13", "shell/dcc_units.gd", "const THOUSANDS_SEP := \"\\u202f\"", "const THOUSANDS_SEP := \" \""),
    ("plain_does_nothing", "FX-13", "shell/dcc_units.gd", "return text.replace(THOUSANDS_SEP, \" \")", "return text"),
    ("route_name_not_plain", "FX-13", "shell/right_dock.gd", "[mode_label, DccUnits.plain(DccUnits.format_thousands(measured_km))]", "[mode_label, DccUnits.format_thousands(measured_km)]"),
    ("blank_submenu_lost", "S-03", "shell/dcc_widgets.gd", "if stop == true or sub == \"\":", "if stop == true or sub == \"\" or popup.get_item_text(i) == \"\":"),
    ("visitor_cannot_stop", "S-03", "shell/dcc_widgets.gd", "if stop == true or sub == \"\":", "if sub == \"\":"),
    ("shortcut_on_submenu_lost", "S-03", "shell/shortcuts_dialog.gd", "	if accel != 0:\n		out.append(", "	if accel != 0 and popup.get_item_submenu(i) == \"\":\n		out.append("),
    ("fit_without_water", "S-04", "shell/city_viewer_window.gd", "var grown := fit_with_water(built, layout)", "var grown := built"),
    ("old_threshold", "S-05", "shell/overlay_adjust.gd", "if a <= 0.04045 else", "if a <= 0.03928 else"),
]


def run():
    """One headless probe run under a scratch settings folder: (all output, FAIL lines, reached RESULT without a script error)."""
    SCRATCH.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, APPDATA=str(SCRATCH), LOCALAPPDATA=str(SCRATCH), CARTALITH_CONFIG_PATH=str(SCRATCH / "c.cfg"))
    t = subprocess.run([GODOT, "--headless", "--path", str(PROJ), "--script", "res://_shellc_probe.gd"], env=env,
                       capture_output=True, timeout=600).stdout.decode("utf8", "replace")
    return t, [l for l in t.splitlines() if l.startswith("FAIL ")], "SHELLC RESULT" in t and "SCRIPT ERROR" not in t


_, fails, ran = run()
if fails or not ran:
    sys.exit("control is red: %s ran=%s" % (fails, ran))
print("control: green")
bad = 0
for name, item, f, old, new in MUTANTS:
    p = PROJ / f
    raw = p.read_bytes()
    text = raw.decode("utf8").replace("\r\n", "\n")
    assert text.count(old) == 1, (name, text.count(old))
    try:
        p.write_bytes(text.replace(old, new).encode("utf8"))
        _, fails, ran = run()
    finally:
        p.write_bytes(raw)
    mine = [l for l in fails if l.startswith("FAIL " + item)]
    verdict = "BUILD_ERROR" if not ran else ("KILLED" if mine else "SURVIVED")
    bad += verdict != "KILLED"
    print("%-26s %-6s %-11s %s" % (name, item, verdict, mine[0][:120] if mine else ""))
_, fails, ran = run()
print("restored: %s" % ("green" if ran and not fails else "RED"))
sys.exit(1 if bad or fails or not ran else 0)
