"""Mutants for `_nwlook_probe.gd` (windowed: takes the window lock through the same mkdir protocol as the probe runs).
   python -I nwlook_mutants.py <worktree> <godot console exe> [name ...]
Exact literal, occurs once, restored in `finally`. Each must turn its leg red (`RESULT FAIL`)."""
import os, subprocess, sys, tempfile, time
root, godot = sys.argv[1], sys.argv[2]
proj = os.path.join(root, "cartalith-native", "godot-project")
LOCK = "C:/cw/.win_lock"
MUTANTS = {
    # the preview keeps its full height: the seed row lies below the fold again
    "fold_fixed": ("shell/new_world_dialog.gd", "\tvar want := clampf(floorf(_left_scroll.size.y - others), PREVIEW_STAGE_MIN_H, full)", "\tvar want := full",
                   ["1600x900", "--wleg", "fold", "--ui", "1.5"]),
    # dropdown rows never stack: the long entries end in an ellipsis again
    "never_stack": ("shell/new_world_dialog.gd", "\tvar cols := 2 if need <= beside else 1", "\tvar cols := 2",
                    ["1920x1080", "--wleg", "texts"]),
    # the quiet ink is the plain text_dim again
    "quiet_plain": ("shell/dcc_theme.gd", '\t\tink = c("text_dim").lerp(c("text_bright"), t)', '\t\tink = c("text_dim")',
                    ["1600x900", "--wleg", "ink", "--light", "1"]),
    # a bare LineEdit selects in Godot's white again
    "selected_stock": ("shell/dcc_shell.gd", '\t\tth.set_color("font_selected_color", type_name, DccTheme.c("text_bright"))', '\t\tpass',
                       ["1600x900", "--wleg", "ink", "--light", "1"]),
    # the spin boxes' arrows are the engine's white again (it ignores the *_icon_modulate colours)
    "arrows_stock": ("shell/dcc_widgets.gd", "\t\t\tsb.add_theme_icon_override(name, tex)", "\t\t\tpass",
                     ["1600x900", "--wleg", "ink", "--light", "1"]),
    # the plates note does not wrap: the right column needs more than the window holds on every archetype but Classic
    "plates_nowrap": ("shell/new_world_dialog.gd", "\t_plates_source.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART", "\tpass",
                      ["1920x1080", "--wleg", "survey", "--light", "1"]),
    # the phone's dropdown rows keep their ellipsis again
    "phone_nostack": ("shell/new_world_dialog.gd", "\t\t_narrow_dropdowns(body)\n\t\t## The card's width", "\t\t## The card's width",
                      ["393x852", "--wleg", "texts", "--light", "1", "--force-touch"]),
    # the columns keep their desktop widths on a narrow screen: the right column lies outside a tablet at UI 150 %
    "no_fit": ("shell/new_world_dialog.gd", "\tif is_equal_approx(want, _left_col.custom_minimum_size.x):", "\tif true:",
               ["1280x800", "--wleg", "fit", "--ui", "1.5", "--force-touch"]),
}
def run(args):
    while True:
        try:
            os.mkdir(LOCK); break
        except FileExistsError:
            time.sleep(0.5)
    open(LOCK + "/owner", "w").write("nwfix-lane-mutant")
    ad = tempfile.mkdtemp(prefix="nwm_")
    env = dict(os.environ, APPDATA=ad, LOCALAPPDATA=ad, CARTALITH_CONFIG_PATH=os.path.join(ad, "cfg.cfg"))
    cmd = [godot, "--path", proj, "--resolution", args[0], "res://_nwlook_probe.tscn", "--"] + args[1:]
    p = subprocess.Popen(cmd, env=env, stdout=subprocess.PIPE, stderr=subprocess.STDOUT, text=True)
    try:
        out = p.communicate(timeout=600)[0]
    except subprocess.TimeoutExpired:
        p.kill(); out = p.communicate()[0]
    finally:
        for f in ("owner",):
            try: os.remove(LOCK + "/" + f)
            except OSError: pass
        os.rmdir(LOCK)
    return [l for l in out.splitlines() if l.startswith("RESULT")][-1:] or ["NO RESULT"]
for name in (sys.argv[3:] or MUTANTS):
    rel, old, new, args = MUTANTS[name]
    path = os.path.join(proj, rel)
    src = open(path, encoding="utf-8").read()
    if src.count(old) != 1:
        print(name, "BUILD_ERROR (literal occurs %d times)" % src.count(old)); continue
    try:
        open(path, "w", encoding="utf-8", newline="").write(src.replace(old, new))
        res = run(args)[0]
        print(name, "KILLED" if "RESULT FAIL" in res else "SURVIVED", res, flush=True)
    finally:
        open(path, "w", encoding="utf-8", newline="").write(src)
    assert open(path, encoding="utf-8").read() == src
