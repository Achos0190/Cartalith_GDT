"""Literal mutants for Ruling KA (the timeline strip folded into one slim row; the read-only document's toolbar hidden).

Method of `timeline_visual_mutants.py`: each mutant is an exact literal replace that must occur exactly once, in a SCRATCH copy of
the shell (a `fennara_drive.py` root's `godot-project`), never in the repository: the scratch files are overwritten from the
repository's first, mutated, the drive is run, and they are overwritten from the repository again in a `finally` (their hashes
then equal the repository's). The mutants of one group are aimed at different checks of `timeline_fold_drive.gd` on one form, so
they are applied together and the run must print one FAIL per mutant. A named check that stays `ok` is SURVIVED (exit 1).

  python -I cartalith-native/tools/timeline_fold_mutants.py GODOT_EXE DLL SCRATCH_ROOT [group ...]

Groups: desktop, tablet and phone (each `timeline_fold_drive`). With no group named, all run.
"""
import hashlib, pathlib, subprocess, sys

REPO = pathlib.Path(__file__).resolve().parents[1]
SHELL = "godot-project/shell/"

# the app.gd literal that puts the ladder in the strip's column; the mutant puts the old rows back above it
LADDER = "	col.add_child(ChronosItemsScript.new().setup(self, false))\n	_build_timeline_more(col)\n"

# group -> (form, [(file, exact old text, new text, the check that must turn red)])
GROUPS = {
    "desktop": ("desktop", [
        ("app.gd", LADDER,
         "	col.add_child(_build_timeline_records())\n	col.add_child(_build_timeline_events())\n	col.add_child(_build_timeline_day_row())\n"
         "	col.add_child(_build_timeline_events())\n	col.add_child(_build_timeline_records())\n" + LADDER,
         "L1: the ladder is at least 70 % of the expanded strip"),
        ("app.gd", "			DccWidgets.set_segment_on(lp, lon)\n", "			DccWidgets.set_segment_on(lp, false)\n",
         "and the pill's lit look follows"),
        ("app.gd", "		if more_was_open:\n			_tl_open_more.call_deferred()\n", "		if false:\n			_tl_open_more.call_deferred()\n",
         "the strip rebuilt, and the popup it was pressed in is open again"),
        ("app.gd", "	box.add_child(_build_timeline_day_row())\n", "	pass\n", "and the day slider and the footnote"),
        ("markdown_editor.gd", '			c.visible = c == buttons.get("find")\n', "			c.visible = true\n",
         "R5: no formatting chip is on screen on the read-only document"),
    ]),
    "tablet": ("tablet", [
        ("app.gd", "	h = mini(h + maxi(0, int(ceil(vb.max_value - vb.page))), cap)\n", "	h = mini(h, cap)\n", "the popup shows all of its rows"),
        ("app.gd", "	_tl_more_pop.position = Vector2i(x, maxi(8, y))\n", "	_tl_more_pop.position = Vector2i(x, y - 2000)\n", "the popup is inside the window"),
    ]),
    "phone": ("phone_393", [
        ("dcc_shell.gd", "	row.add_child(_phone_sim_slider)\n	var more_row",
         "	var sr_ := HBoxContainer.new()\n	col.add_child(sr_)\n	sr_.add_child(_phone_sim_slider)\n	var more_row",
         "L1: the ladder is at least 70 % of the expanded strip"),
        ("dcc_shell.gd", "DccWidgets._step_button(\"\\u2212\", _phone_sim_slider, -1.0, Callable())",
         "DccWidgets._step_button(\"\\u2212\", _phone_sim_slider, 1.0, Callable())", "step back moves it back by one"),
        ("dcc_shell.gd", "	_phone_sim_more_btn.pressed.connect(func():\n", "	_phone_sim_more_btn.pressed.connect(func():\n		if true:\n			return\n",
         "More opens the speeds and the step buttons"),
    ]),
}


def sha(p):
    return hashlib.sha256(pathlib.Path(p).read_bytes()).hexdigest()


def main():
    godot, dll, root = sys.argv[1], sys.argv[2], pathlib.Path(sys.argv[3])
    names = sys.argv[4:] or list(GROUPS)
    scratch = root / "godot-project" / "shell"
    assert scratch.is_dir(), f"{scratch} is not a drive root's shell (run a drive with --root {root} first)"
    bad = 0
    for g in names:
        form, muts = GROUPS[g]
        files = sorted({m[0] for m in muts})
        try:
            for f in files:  # the repository's text first, so a mutant is a mutant of the code under test
                (scratch / f).write_bytes((REPO / SHELL / f).read_bytes())
            for f, old, new, _check in muts:
                raw = (scratch / f).read_bytes().replace(b"\r\n", b"\n")
                assert raw.count(old.encode()) == 1, f"{f}: {old!r} occurs {raw.count(old.encode())} times"
                (scratch / f).write_bytes(raw.replace(old.encode(), new.encode()).replace(b"\n", b"\r\n"))
            out = root.parent / f"mut_{g}"
            r = subprocess.run([sys.executable, "-I", str(REPO / "tools" / "fennara_drive.py"), godot, "--shell", form,
                                "res://tools/timeline_fold_drive.gd", "--dll", dll, "--out", str(out), "--root", str(root),
                                "--timeout", "900", "--fresh"],
                               capture_output=True, text=True, encoding="utf-8", errors="replace", env={**__import__("os").environ, "KA_MODE": "after"})
            lines = r.stdout.splitlines()
            if any("Parse Error" in l or "SCRIPT ERROR" in l for l in lines) or not any(l.startswith("ok") for l in lines):
                print(f"BUILD_ERROR  group {g}: the mutated shell did not run"); print(*[l for l in lines if "Parse Error" in l or "SCRIPT ERROR" in l][:6] or lines[-8:], sep="\n"); bad += 1
                continue
            for _f, old, _new, check in muts:
                hit = [l for l in lines if check in l]
                verdict = "KILLED" if any(l.startswith("FAIL") for l in hit) else ("SURVIVED" if hit else "NOT_REACHED")
                bad += verdict != "KILLED"
                print(f"{verdict:12} {g}/{form}: {check}  <- {old[:70]!r}", flush=True)
            for l in [l for l in lines if l.startswith("FAIL") and "ctx.error" not in l and not any(m[3] in l for m in muts)]:
                print(f"  also red: {l[:160]}")
        finally:
            for f in files:
                (scratch / f).write_bytes((REPO / SHELL / f).read_bytes())
                assert sha(scratch / f) == sha(REPO / SHELL / f)
    sys.exit(1 if bad else 0)


if __name__ == "__main__":
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")
    main()
