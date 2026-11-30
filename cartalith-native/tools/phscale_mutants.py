"""Literal mutants for the 2026-11-30 phone scaling fixes, each run through `phscale_audit_drive.gd`'s quick pass.

Each mutant reverts ONE fix by an exact-literal replacement in a SCRATCH copy of the shell (never the worktree), runs the
quick pass in the `--vp 1080x2340 --density 2.8125` host (`tools/phscale_vp_host.tscn`, unit 2.62), and must turn the
named check red: a BAD line of the named kind on the named surface. The file is restored in a `finally`; a replacement
that does not occur exactly once is a BUILD_ERROR (the mutant never ran), reported apart from SURVIVED.

  python -I phscale_mutants.py GODOT SCRATCH_ROOT OUT_DIR [name ...]

`PHS_VP=WxH` sets the host's size (default 1080x2340; `row_label` needs the landscape 1600x960).
SCRATCH_ROOT is a copy made by `fennara_drive.py`'s `scratch_shell` (its `godot-project/` already imported) carrying the
fixed shell. The window lock `C:/cw/.win_lock` is taken per run (mkdir) and released only by the run that made it.
"""
import os, pathlib, subprocess, sys, time

# name: (file under godot-project, literal, replacement, surface tag in the BAD line, BAD kind)
MUTANTS = {
    "step_unit": ("shell/dcc_widgets.gd", "phone_step_buttons(s, on_release, 1.0)", "phone_step_buttons(s, on_release)",
                  "dock-cartography-mid", "STEPSIZE"),
    "step_font": ("shell/dcc_widgets.gd", '\tb.add_theme_font_size_override("font_size", maxi(1, roundi(DccTheme.FS_BODY * k)))\n', "",
                  "dock-cartography-mid", "SMALLFONT"),
    "tl_font": ("shell/app.gd", 'b.add_theme_font_size_override("font_size", _pfont(DccTheme.FS_MICRO))',
                'b.add_theme_font_size_override("font_size", DccTheme.FS_MICRO)', "timeline-row-civil", "SMALLFONT"),
    "stylus_present": ("shell/stylus_tester.gd", "if DccWidgets.phone_present(w, parent):", "if false:",
                       "Preferences>Stylus>Stylus tester…", "SMALLFONT"),
    "stylus_column": ("shell/stylus_tester.gd", "\tif DccTheme.is_phone():\n\t\t## The phone's window is the screen",
                      "\tif false:\n\t\t## The phone's window is the screen", "Preferences>Stylus>Stylus tester…", "OFFSCREEN"),
    "rules_flow": ("shell/generation_rules_window.gd", "\tif _phone:\n\t\tvar flow := HFlowContainer.new()",
                   "\tif false:\n\t\tvar flow := HFlowContainer.new()", "Records>Generation rules…", "OFFSCREEN"),
    "rules_refit": ("shell/generation_rules_window.gd", "\t\tapp.phone_fit(_presets_row, 1.0)\n", "\t\tpass\n",
                    "Records>Generation rules…", "SMALLTAP"),
    "rules_scroll": ("shell/generation_rules_window.gd",
                     "ScrollContainer.SCROLL_MODE_AUTO if _phone else ScrollContainer.SCROLL_MODE_DISABLED",
                     "ScrollContainer.SCROLL_MODE_DISABLED", "Records>Generation rules…", "OFFSCREEN"),
    "menu_title": ("shell/phone_menu.gd", "\t_screen_head_title.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS\n", "",
                   "Preferences>Fallback when VRAM full", "OFFSCREEN"),
    # Ruling IN item 4's leftovers (2026-11-30), one per fix. Portrait, quick pass:
    "hud_scale": ("shell/viewport_host.gd", "\t\t\t_scale_hud_label(hud, k)\n", "\t\t\tpass\n",
                  "base", "SMALLFONT"),
    "search_close_font": ("shell/dcc_shell.gd", "\tsearch_close.add_theme_font_size_override(\"font_size\", _pfont(13))\n", "",
                          "Edit>Search…", "SMALLFONT"),
    "ladder_font": ("shell/chronos_items.gd", "return _shell.phone_font(DccTheme.FS_BODY) if _shell != null and _shell.has_method(\"phone_font\") else DccTheme.FS_BODY",
                    "return DccTheme.FS_BODY", "timeline-L1", "SMALLFONT"),
    "ladder_search_font": ("shell/chronos_items.gd", "\t\t_search.add_theme_font_size_override(\"font_size\", _fs())\n", "",
                           "timeline-L2", "SMALLFONT"),
    "ladder_doc_font": ("shell/chronos_items.gd", "\t\t_doc_btn.add_theme_font_size_override(\"font_size\", _fs())\n", "\t\tpass\n",
                        "timeline-L2", "SMALLFONT"),
    # landscape only (run with PHS_VP=1600x960 and PHS_PASS=other):
    "strip_close_font": ("shell/dcc_shell.gd", "\tstrip_close.add_theme_font_size_override(\"font_size\", _pfont(13))\n", "",
                         "timeline-sim-strip", "SMALLFONT"),
    # both lines: either alone keeps the label's minimum width at 1 (Godot's Label collapses it for a clip or an overrun mode)
    "sheet_subtitle_clip": ("shell/dcc_shell.gd", "\t_phone_sheet_subtitle.clip_text = true\n\t_phone_sheet_subtitle.text_overrun_behavior = TextServer.OVERRUN_TRIM_ELLIPSIS\n", "",
                            "dock-civilization-full", "OFFSCREEN"),
    # landscape only (run with PHS_VP=1600x960): the row fits a portrait sheet either way
    "row_label": ("shell/dcc_widgets.gd", "\tif DccTheme.is_phone():\n\t\t## The phone's row gives the label the slack",
                  "\tif false:\n\t\t## The phone's row gives the label the slack", "dock-cartography-mid", "OFFSCREEN"),
}
LOCK = pathlib.Path("C:/cw/.win_lock")


def run_quick(godot, proj, out, tag):
    app = pathlib.Path(out) / f"appdata_{tag}"
    app.mkdir(parents=True, exist_ok=True)
    env = dict(os.environ, APPDATA=str(app), LOCALAPPDATA=str(app), CARTALITH_CONFIG_PATH=str(app / "c.cfg"),
               PHS_PASS=os.environ.get("PHS_PASS", "quick"))
    shots = pathlib.Path(out) / tag
    shots.mkdir(parents=True, exist_ok=True)
    while True:
        try:
            LOCK.mkdir()
            break
        except FileExistsError:
            time.sleep(5)
    (LOCK / "owner").write_text(f"phscale_mutants.py pid {os.getpid()} {proj} {tag} {time.ctime()}")
    try:
        p = subprocess.run([godot, "--path", str(proj), "--resolution", "540x1000", "res://tools/phscale_vp_host.tscn",
                            "--", "--vp", os.environ.get("PHS_VP", "1080x2340"), "--force-touch", "--density", "2.8125", "--out", str(shots)],
                           env=env, capture_output=True, text=True, encoding="utf-8", errors="replace")
    finally:
        (LOCK / "owner").unlink(missing_ok=True)
        LOCK.rmdir()
    log = p.stdout + p.stderr
    (pathlib.Path(out) / f"{tag}.log").write_text(log, encoding="utf-8")
    return log


def main():
    sys.stdout.reconfigure(encoding="utf-8", errors="replace")   # the BAD lines carry menu glyphs
    godot, root, out = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
    names = sys.argv[4:] or ["control"] + list(MUTANTS)
    proj = root / "godot-project"
    for name in names:
        if name == "control":
            log = run_quick(godot, proj, out, "control")
            bad = [l for l in log.splitlines() if l.startswith("PHS|BAD|")]
            print(f"control: {len(bad)} BAD lines", *bad, sep="\n  ")
            continue
        rel, old, new, surface, kind = MUTANTS[name]
        f = proj / rel
        orig = f.read_bytes()
        text = orig.decode("utf-8")
        if "\r\n" in text:   # a Windows checkout (core.autocrlf): the literals are written with bare newlines
            old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
        if text.count(old) != 1:
            print(f"{name}: BUILD_ERROR (literal occurs {text.count(old)} times)")
            continue
        try:
            f.write_bytes(text.replace(old, new).encode("utf-8"))
            log = run_quick(godot, proj, out, name)
        finally:
            f.write_bytes(orig)
        hits = [l for l in log.splitlines() if l.startswith(f"PHS|BAD|{surface}|{kind}|")]
        parse = "Parse Error" in log or "Failed to load script" in log
        verdict = "BUILD_ERROR (parse)" if parse else ("KILLED" if hits else "SURVIVED")
        print(f"{name}: {verdict} ({len(hits)} x {kind} on {surface})")
        for l in hits[:3]:
            print("   ", l[:200])


if __name__ == "__main__":
    main()
