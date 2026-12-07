"""Mutants for `tools/text_size_drive.gd` (Preferences > Text size, owner request 2026-12-07): each must turn it RED.

  python -I text_size_mutant.py GODOT DLL OUT_DIR [form]

Exact-literal replacement, the literal must occur exactly once, the original is restored in a `finally`, and a run that
cannot start (exit 2, no status) is BUILD_ERROR, never KILLED. The unmutated run goes first and must be green (a proof that
is not green proves nothing); the launcher is `fennara_drive.py --shell <form>` with the scratch config unset (100 %).
Exit 0 = baseline green and every mutant killed.
"""
import pathlib, subprocess, sys

HERE = pathlib.Path(__file__).resolve().parent
SHELL = HERE.parent / "godot-project" / "shell"
MUTANTS = {
    # a size is stored and ticked but never applied: the census must not grow
    "setting_not_applied": (SHELL / "dcc_shell.gd",
        "	var k := DccSettings.text_size()\n	if is_equal_approx(k, _ts_k):\n		return\n",
        "	var k := DccSettings.text_size()\n	if true:\n		return\n"),
    # the menu choice stores nothing: the settings FILE must still read 1.0
    "choice_not_stored": (SHELL / "menus.gd",
        "	DccSettings.set_text_size(DccSettings.TEXT_SIZES[i])\n",
        "	pass\n"),
    # 100 % does not restore: the final census must differ from the first
    "restore_dropped": (SHELL / "dcc_text_size.gd",
        "				if was_ov:\n					n.add_theme_font_size_override(key, base)\n				else:\n					n.remove_theme_font_size_override(key)\n",
        "				pass\n"),
}


def run(godot, dll, out, tag, form):
    """One launch in the scratch root TS_ROOT (default C:/cw/ts_drive: never the shared drive_scratch, which other lanes
    use), refreshed from this tree first so a mutated shell file is what runs, with the stored text size unset (100 %)."""
    import importlib.util, os, shutil
    spec = importlib.util.spec_from_file_location("fd", HERE / "fennara_drive.py")
    fd = importlib.util.module_from_spec(spec); spec.loader.exec_module(fd)
    root = pathlib.Path(os.environ.get("TS_ROOT", "C:/cw/ts_drive"))
    proj = fd.scratch_shell(dll, root)
    for d in ("shell", "tools"):
        shutil.copytree(HERE.parent / "godot-project" / d, proj / d, dirs_exist_ok=True, ignore=shutil.ignore_patterns("*.uid"))
    cfg = root / "appdata" / "cartalith_settings.cfg"
    cfg.parent.mkdir(parents=True, exist_ok=True)
    cfg.write_text("")
    st, lines = fd.drive_shell(godot, form, "res://tools/text_size_drive.gd", dll, str(root), f"{out}/{tag}", 600)
    bad = st["status"] != "completed" or any("FAIL" in l or "SCRIPT ERROR" in l for l in lines)
    return (1 if bad else 0) if st["status"] == "completed" else 2, chr(10).join(lines)


if __name__ == "__main__":
    godot, dll, out = sys.argv[1:4]
    form = sys.argv[4] if len(sys.argv) > 4 else "desktop"
    rc, txt = run(godot, dll, out, "baseline", form)
    print("baseline rc", rc); print(txt[-600:])
    assert rc == 0, "baseline is not green: the mutants prove nothing"
    bad = 0
    for name, (path, a, b) in MUTANTS.items():
        orig = path.read_text(encoding="utf-8", newline="")
        try:
            if "\r\n" in orig:   # a Windows checkout (autocrlf) has CRLF; the literals above are written with LF
                a, b = a.replace("\n", "\r\n"), b.replace("\n", "\r\n")
            assert orig.count(a) == 1, f"{name}: literal must occur once, found {orig.count(a)}"
            path.write_text(orig.replace(a, b), encoding="utf-8", newline="")
            rc, txt = run(godot, dll, out, name, form)
            verdict = "KILLED" if rc == 1 else ("BUILD_ERROR" if rc == 2 else "SURVIVED")
            bad += verdict != "KILLED"
            print(name, verdict, "| failing lines:", [l for l in txt.splitlines() if "FAIL" in l][:2])
        finally:
            path.write_text(orig, encoding="utf-8", newline="")
    sys.exit(1 if bad else 0)
