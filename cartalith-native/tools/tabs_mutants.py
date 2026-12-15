"""Mutants for the 2026-12-15 bottom-nav, lag-log and cosmetic fixes (`OUTSTANDING_WORK.md` "Found on the 6T 2026-12-15").

  python -I tabs_mutants.py GODOT DLL ROOT OUT [NAME ...]

Each mutant is an exact-literal replacement (the literal must occur exactly once; a literal that does not is a BUILD_ERROR, never
a kill) in the SCRATCH ROOT's copy of one shell file, never in the repository; the root's copy is restored from the repository's in
a `finally`. The drive that must turn red is run on the phone form (393 x 852, density 1) through `fennara_drive.py`, which holds
the window lock while it runs. Baselines first: a drive that is not green unmutated proves nothing. Exit 0 = every baseline green
and every mutant killed (rc 1); rc 2 or no status is BUILD_ERROR; rc 0 under a mutant is SURVIVED.
"""
import os, pathlib, shutil, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
PROJ = HERE.parent / "godot-project"

LAG = ("shell/lag_log.gd", "res://tools/lag_chain_drive.gd", {})
TABS = ("shell/dcc_shell.gd", "res://tools/tabswitch_drive.gd", {})
AFTERDEL = "res://tools/after_delete_drive.gd"
COS = "res://tools/cosmetics_1215_drive.gd"
# name: (file, old, new, drive, env)
MUTANTS = {
    # the chain rule is off: a second stall beginning where a printed one ended is skipped again (the 6T's planner card)
    "lag_chain_off": (LAG[0], "if not blamed and _prev_printed and prev_frame - _last_input_ms <= INPUT_WINDOW_MS:",
                      "if false:", LAG[1], {}),
    # the chain has no window: every stall after a printed one is printed, so a stuck main thread floods the log
    "lag_chain_unbounded": (LAG[0], "if not blamed and _prev_printed and prev_frame - _last_input_ms <= INPUT_WINDOW_MS:",
                            "if not blamed and _prev_printed:", LAG[1], {}),
    # every long gap is blamed on an input, however old: an idle app logs
    "lag_idle_blamed": (LAG[0], "var blamed := now - _last_input_ms <= maxi(INPUT_WINDOW_MS, gap)", "var blamed := true", LAG[1], {}),
    # every step is listed however short
    "lag_steps_unfiltered": (LAG[0], "if _done_usec[i] >= STEP_MIN_MS * 1000:", "if true:", LAG[1], {}),
    # the dock is reparented out on every non-domain body refresh again (the 8 448-control move)
    "dock_reparent_back": (TABS[0], "	if dom:\n		_mount_dock_in_sheet(true)\n	_sync_dom_host_visible()   ## a no-op mount (the dock never left the host) does not sync it, so this always does\n", "	_mount_dock_in_sheet(dom)\n", TABS[1], {}),
    # the host's visibility is not re-synced after a no-op mount: the domain tab shows a blank sheet (found by this drive's own check)
    "dock_host_not_synced": (TABS[0], "	_sync_dom_host_visible()   ## a no-op mount (the dock never left the host) does not sync it, so this always does\n", "", TABS[1], {}),
    # the right dock's rebuilds are not held: four rebuilds per domain pick again
    "right_dock_unheld": ("shell/right_dock.gd", "	if _rebuild_hold > 0:\n		_rebuild_held = true\n		return\n", "", TABS[1], {}),
    # item 2: the strip's own visibility flip announces nothing again, so the undo chip and zoom pill keep the hidden strip's reserve
    "strip_visibility_silent": ("shell/tool_strip.gd", "	visibility_changed.connect(func() -> void:\n		if app != null and is_instance_valid(app):\n			app.phone_insets_changed.emit())\n", "", AFTERDEL, {}),
    # item 4b: only the 3D height box hides in 2D, so its heading and spacer wrappers keep a bare "3D HEIGHT" at the sheet's foot
    "height_wrappers_left_visible": ("shell/dcc_shell.gd", "	for w in _phone_height_wrappers:\n		if is_instance_valid(w):\n			(w as Control).visible = on\n", "", COS, {"COS_PHASE": "height"}),
    # item 4c: the raised card's rows keep the theme's 4 dp inset again
    "card_row_margin_zero": ("shell/phone_menu.gd", "		sb.content_margin_left = _ps(16)\n", "		sb.content_margin_left = _ps(0)\n", COS, {"COS_PHASE": "margin"}),
    # item 4a: the vault entry is the one-line sentence form on the phone again (three lines in the pill)
    "vault_pill_sentence": ("shell/vault_window.gd", "		if DccTheme.is_phone():\n			b = DccWidgets.action(sec, \"%s%s %s\\n%s%s\"", "		if false:\n			b = DccWidgets.action(sec, \"%s%s %s\\n%s%s\"", COS, {"COS_PHASE": "pill"}),
}


def run(godot, dll, root, out, drive, form, env):
    e = dict(os.environ, **env)
    r = subprocess.run([sys.executable, "-I", str(HERE / "fennara_drive.py"), godot, "--shell", form, drive, "--dll", dll, "--root", root,
                        "--out", out, "--timeout", "900"], capture_output=True, text=True, encoding="utf-8", errors="replace", env=e)
    return r.returncode, r.stdout


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")   # a drive's failing line can carry a non-cp1252 glyph
    godot, dll, root, out = sys.argv[1:5]
    want = sys.argv[5:] or list(MUTANTS)
    bad = 0
    if os.environ.get("SKIP_BASELINES"):   # the caller has just run each drive green on this very tree (recorded in the evidence)
        want_base = []
    else:
        want_base = want
    for drive, benv in sorted({(MUTANTS[n][3], tuple(sorted(MUTANTS[n][4].items()))) for n in want_base}):
        rc, txt = run(godot, dll, root, f"{out}/base_{pathlib.Path(drive).stem}{''.join(v for _, v in benv)}", drive, "phone_393", dict(benv))
        print("baseline", drive, "rc", rc, "|", [l for l in txt.splitlines() if "FAIL" in l][:3])
        bad += rc != 0
    if bad:
        print("a baseline is not green: the mutants prove nothing"); sys.exit(1)
    for name in want:
        rel, old, new, drive, env = MUTANTS[name]
        target = pathlib.Path(root) / "godot-project" / rel
        orig = (PROJ / rel).read_text(encoding="utf-8", newline="")
        crlf = "\r\n" in orig
        a, b = (old.replace("\n", "\r\n"), new.replace("\n", "\r\n")) if crlf else (old, new)
        if orig.count(a) != 1:
            print(name, "BUILD_ERROR literal occurs", orig.count(a), "times"); bad += 1; continue
        try:
            target.write_text(orig.replace(a, b), encoding="utf-8", newline="")
            rc, txt = run(godot, dll, root, f"{out}/{name}", drive, "phone_393", env)
        finally:
            target.write_text(orig, encoding="utf-8", newline="")
        verdict = "KILLED" if rc == 1 else ("BUILD_ERROR" if rc == 2 else "SURVIVED")
        bad += verdict != "KILLED"
        print(name, verdict, "| failing lines:", [l for l in txt.splitlines() if "FAIL" in l][:3])
    sys.exit(1 if bad else 0)
