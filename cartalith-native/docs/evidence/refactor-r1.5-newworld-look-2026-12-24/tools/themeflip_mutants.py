"""Mutants for `_themeflip_probe.gd` (exact literal, occurs once, restored in `finally`; BUILD_ERROR is told from SURVIVED).
   python -I themeflip_mutants.py <worktree> <godot console exe> [name ...]
Each mutant must turn `--leg flip` or `--leg boot --theme light` red (a `RESULT fails=N` with N > 0)."""
import os, subprocess, sys, tempfile
root, godot = sys.argv[1], sys.argv[2]
proj = os.path.join(root, "cartalith-native", "godot-project")
MUTANTS = {
    # the painters answer theme_changed during the flip again
    "no_hold": ("shell/dcc_shell.gd", "\tDccWidgets.palette_hold()\n\t_recolor_subtree(self, old_pal)", "\t_recolor_subtree(self, old_pal)", "flip"),
    # a box shared by many controls is recoloured once per control again
    "no_seen_node": ("shell/dcc_shell.gd", "\t\t\t\tif _flip_seen.has(sb.get_instance_id()):\n\t\t\t\t\tcontinue", "\t\t\t\tif false:\n\t\t\t\t\tcontinue", "flip"),
    # a name nobody walks
    "no_focus_name": ("shell/dcc_shell.gd", '"font_focus_color", "icon_focus_color", "guide_color",', '"icon_focus_color", "guide_color",', "flip"),
    # the painters never run after the flip
    "no_release": ("shell/dcc_widgets.gd", "\tif _palette_hold == 0:\n\t\t_palette_repaint(root)", "\tif _palette_hold == 0:\n\t\tpass", "flip"),
    # window chrome written first again, then read by the walk as the old palette's
    "chrome_first": ("shell/dcc_shell.gd", "\t_recolor_subtree(self, old_pal)\n\t_recolor_project_theme(old_pal)\n\t_style_window_chrome()", "\t_style_window_chrome()\n\t_recolor_subtree(self, old_pal)\n\t_recolor_project_theme(old_pal)", "flip"),
    # a window check with a world open (windowed, tablet or phone form): the map's zoom buttons / the tab bar / the black scrim
    "no_hp_name": ("shell/dcc_shell.gd", '"icon_hover_pressed_color", "title_button_color",', '"title_button_color",', "wflip_tablet"),
    "no_tab_names": ("shell/dcc_shell.gd", '"tab_hovered", "tab_selected", "tab_unselected", "tab_focus", "tab_disabled", "tabbar_background",', '"tab_unselected", "tab_focus", "tab_disabled", "tabbar_background",', "wflip_phone"),
    "no_literal": ("shell/dcc_shell.gd", "if node is ColorRect and not node.has_meta(PALETTE_LITERAL_META):", "if node is ColorRect:", "wflip_phone"),
}
WORLD = "crates/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl"
LOCK = "C:/cw/.win_lock"
def run_windowed(leg):
    """The `_wflip_probe.gd` world leg under the window lock (same mkdir protocol as the other probes' runners)."""
    import time
    res = "393x852" if leg.endswith("phone") else "1280x800"
    ad = tempfile.mkdtemp(prefix="tfm_")
    env = dict(os.environ, APPDATA=ad, LOCALAPPDATA=ad, CARTALITH_CONFIG_PATH=os.path.join(ad, "cfg.cfg"))
    while True:
        try: os.mkdir(LOCK); break
        except FileExistsError: time.sleep(3)
    try:
        open(LOCK + "/owner", "w").write("themeflip-mutants")
        args = [godot, "--path", proj, "--resolution", res, "res://_wflip_probe.tscn", "--", "--leg", "world", "--world", os.path.join(root, "cartalith-native", WORLD), "--force-touch"]
        p = subprocess.Popen(args, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
        try: out = p.communicate(timeout=300)[0]
        except subprocess.TimeoutExpired:
            subprocess.run(["taskkill", "/PID", str(p.pid), "/T", "/F"], capture_output=True); return "TIMEOUT"
    finally:
        os.remove(LOCK + "/owner"); os.rmdir(LOCK)
    for l in out.splitlines():
        if l.startswith("RESULT"): return l
    return "NO RESULT"
def run(leg):
    if leg.startswith("wflip"): return run_windowed(leg)
    ad = tempfile.mkdtemp(prefix="tfm_")
    env = dict(os.environ, APPDATA=ad, LOCALAPPDATA=ad, CARTALITH_CONFIG_PATH=os.path.join(ad, "cfg.cfg"))
    args = [godot, "--headless", "--path", proj, "res://_themeflip_probe.tscn", "--", "--leg", leg] + (["--theme", "light"] if leg == "boot" else [])
    out = subprocess.run(args, env=env, capture_output=True, text=True, timeout=400).stdout
    for l in out.splitlines():
        if l.startswith("RESULT"): return l
    return "NO RESULT"
for name in (sys.argv[3:] or MUTANTS):
    rel, old, new, leg = MUTANTS[name]
    path = os.path.join(proj, rel)
    src = open(path, encoding="utf-8").read()
    if src.count(old) != 1:
        print(name, "BUILD_ERROR (literal occurs %d times)" % src.count(old)); continue
    try:
        open(path, "w", encoding="utf-8", newline="").write(src.replace(old, new))
        res = run(leg) if name != "no_hold" else run("flip")
        print(name, "KILLED" if ("fails=" in res and "fails=0" not in res) else "SURVIVED", res)
    finally:
        open(path, "w", encoding="utf-8", newline="").write(src)
    assert open(path, encoding="utf-8").read() == src
