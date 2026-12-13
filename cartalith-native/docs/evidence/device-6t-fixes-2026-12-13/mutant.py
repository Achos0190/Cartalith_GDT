"""One exact-literal mutant per fix: apply it to the drive scratch copy, run one drive phase on one form, expect FAIL.
Usage: python -I mutant.py <name> <rel file under godot-project> <phase> <form> ; literals come from MUTANTS below.
The literal must occur exactly once; the file is restored from the worktree in `finally`. A run that cannot start
(exit 2 / no checks line) is reported as BUILD_ERROR, not as killed."""
import subprocess, sys, shutil, os, re
WT = "C:/cw/wt_6tfix/cartalith-native/godot-project/"
SC = "C:/cw/6t_drive/godot-project/"
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
MUTANTS = {
 "exit_lambda": ("shell/vault_saf_connect.gd", "return _on_dir_picked", "return func(a, b, c): _on_dir_picked(a, b, c)"),
 "exit_browse": ("shell/browse_dialog.gd", "return _saf_on_picked", "return func(a, b, c): _saf_on_picked(a, b, c)"),
 "spin_walk": ("shell/dcc_shell.gd", "\t\t\tif ctl is SpinBox:", "\t\t\tif ctl is SpinBox and false:"),
 "xh_close": ("shell/journey_crosshair.gd", "app._set_phone_detent(\"peek\")", "pass"),
 "xh_unit": ("shell/journey_crosshair.gd", "app.phone_fit(_bar, app.phone_scale())", "pass"),
 "mx_refit": ("shell/journey_planner_view.gd", "(6T pass 2026-12-13, `f19_mode_dd`).\n\t_phone_refit()", "(6T pass 2026-12-13, `f19_mode_dd`)."),
 "cp_foot": ("shell/journey_planner_view.gd", "_center_panel.offset_bottom = -app.phone_nav_reserve()", "pass"),
 "pr_scale": ("shell/chronos_items.gd", "d.content_scale_factor = _shell.phone_scale()", "pass"),
 "pr_to": ("shell/chronos_prompt.gd", '"%d to %d"', '"%d-%d"'),
 "when_w": ("shell/chronos_items.gd", "_table.set_column_custom_minimum_width(0, ", "_table.set_column_custom_minimum_width(0, 0 * "),
 "ro_hdr": ("shell/markdown_editor.gd", '.replace("EDITING  ", "READ-ONLY  ")', ""),
 "sheet_wrap": ("shell/chronos_items.gd", "_sheet.wrap_controls = false", "pass"),
 "chip_lm": ("shell/workspaces/cartography_workspace.gd", '"section": "object", "chip": 2,', '"section": "object",'),
 "tl_insets": ("shell/dcc_shell.gd", "\t\t_reseat_phone_sheet.call_deferred()\n\t\tphone_insets_changed.emit.call_deferred())\n\ttimeline_bar.visibility_changed", "\t\t_reseat_phone_sheet.call_deferred())\n\ttimeline_bar.visibility_changed"),
 "popup_unit": ("shell/dcc_widgets.gd", "\tif popup.has_meta(\"_dcc_phone_unit\"):", "\tif false:"),
 "prompt_max": ("shell/chronos_prompt.gd", "max_size = Vector2i(shell.get_viewport_rect().size) - Vector2i(16, 16)", "pass"),
 "tap_floor": ("shell/chronos_prompt.gd", "return float(_tap()) if DccTheme.is_phone() else maxf(h, float(_tap()))", "return maxf(h, float(_tap()))"),
 "hdr_grab": ("shell/phone_menu.gd", "hp.gui_input.connect(_on_peek_grab_input.bind(hp))", "pass"),
}
name, phase, form = sys.argv[1], sys.argv[2], sys.argv[3]
rel, old, new = MUTANTS[name]
p = SC + rel
src = open(WT + rel, encoding="utf-8", newline="").read()
nl = "\r\n" if "\r\n" in src else "\n"
o, n = old.replace("\n", nl), new.replace("\n", nl)
assert src.count(o) == 1, (name, src.count(o))
try:
    open(p, "w", encoding="utf-8", newline="").write(src.replace(o, n))
    out = "C:/cw/6t_out/mut/%s" % name
    os.makedirs(out, exist_ok=True)
    env = dict(os.environ, SIX_PHASE=phase, SIX_TAG="mut_" + name)
    if form == "vp":
        # 1080 x 2340 at 2.8125 through drive_vp_host; this script takes and releases C:/cw/.win_lock itself (own lock only)
        import time
        while True:
            try:
                os.mkdir("C:/cw/.win_lock"); break
            except FileExistsError:
                time.sleep(5)
        open("C:/cw/.win_lock/owner", "w").write("6tfix mutant.py pid %d %s" % (os.getpid(), name))
        try:
            ad = "C:/cw/6t_drive/appdata_mut"
            shutil.rmtree(ad, ignore_errors=True); os.makedirs(ad)
            env.update(APPDATA=ad, LOCALAPPDATA=ad, CARTALITH_CONFIG_PATH=ad + "/c.cfg")
            r = subprocess.run([G, "--path", "C:/cw/6t_drive/godot-project", "--resolution", "540x1000", "res://tools/drive_vp_host.tscn",
                "--", "--vp", "1080x2340", "--force-touch", "--density", "2.8125", "--drive", "res://tools/sixt_fix_drive.gd", "--out", out],
                capture_output=True, text=True, encoding="utf-8", errors="replace", env=env, timeout=900)
        finally:
            os.remove("C:/cw/.win_lock/owner"); os.rmdir("C:/cw/.win_lock")
    else:
      r = subprocess.run([sys.executable, "-I", "C:/cw/wt_6tfix/cartalith-native/tools/fennara_drive.py", G, "--shell", form,
        "res://tools/sixt_fix_drive.gd", "--dll", "C:/cw/6t_target/debug/cartalith_godot.dll", "--out", out,
        "--root", "C:/cw/6t_drive", "--fresh", "--timeout", "600"], capture_output=True, text=True, encoding="utf-8", errors="replace", env=env)
    log = r.stdout + r.stderr
    open(out + ".log", "w", encoding="utf-8").write(log)
    m = re.search(r"checks (\d+), fails (\d+)", log)
    if not m or "Parse Error" in log:
        print(name, "BUILD_ERROR exit", r.returncode)
    else:
        print(name, "KILLED" if int(m.group(2)) > 0 else "SURVIVED", "fails", m.group(2), "of", m.group(1))
        for line in log.splitlines():
            if "FAIL" in line:
                print("   ", line.strip()[:200])
finally:
    open(p, "w", encoding="utf-8", newline="").write(src)
