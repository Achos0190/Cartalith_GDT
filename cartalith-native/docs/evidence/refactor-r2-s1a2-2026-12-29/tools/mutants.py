"""S1-a2: does `equal_probe.gd` see a wrong shared function? python -I mutants.py <godot exe> <copy>/godot-project <scratch> [family]
The copy holds the step's shell, `equal_probe.gd` and `old_bodies.gd`. Each row is one exact literal, found once, changed in
the copy and put back. A mutant that does not load is BUILD_ERROR, not a catch; the family named must be the red one.
`popup_full`'s rows and the last control run in a window, under the shared window lock: without a screen Godot gives every
window its minimum size, whatever rect it is asked to open at, so headless runs cannot see that family."""
import os, pathlib, re, subprocess, sys, time
exe, proj, scratch = sys.argv[1], pathlib.Path(sys.argv[2]), sys.argv[3]
M = [("ignore_mouse", "dcc_widgets", "\t\t\t(child as Control).mouse_filter = Control.MOUSE_FILTER_IGNORE\n\t\tignore_mouse(child)", "\t\t\t(child as Control).mouse_filter = Control.MOUSE_FILTER_PASS\n\t\tignore_mouse(child)"),
     ("ignore_mouse", "dcc_widgets", "\t\tignore_mouse(child)\n", "\t\tpass\n"),
     ("padded", "dcc_widgets", '"margin_bottom", b)\n\tm.add_child(child)', '"margin_bottom", t)\n\tm.add_child(child)'),
     ("popup_full", "dcc_widgets", "maxi(int(vp.y) - top, dlg.min_size.y)", "maxi(int(vp.y), dlg.min_size.y)"),
     ("popup_full", "dcc_widgets", "\tvar top := DccTheme.H_MENU_BAR\n\tvar w: int = maxi(int(vp.x)", "\tvar top := 0\n\tvar w: int = maxi(int(vp.x)"),
     ("popup_full", "dcc_widgets", "\tif phone_present(dlg, host):\n\t\treturn\n\tvar vp: Vector2 = host.get_viewport_rect()", "\tvar vp: Vector2 = host.get_viewport_rect()"),
     ("overwrite_guard", "browse_dialog", "Exporting replaces it.\", \"Overwrite\", then)", "Saving replaces it.\", \"Overwrite\", then)"),
     ("overwrite_guard", "browse_dialog", "\t\tthen.call()\n\t\treturn\n\thost._confirm(", "\t\treturn\n\thost._confirm("),
     ("field_h", "dcc_theme", "\t\treturn PHONE_TAP_MIN\n\tif is_tablet():\n\t\treturn role_px(\"btn_min_h\")\n\treturn 26", "\t\treturn PHONE_TAP_MIN\n\tif is_touch():\n\t\treturn role_px(\"btn_min_h\")\n\treturn 28"),
     ("category_expander", "workspaces/workspace", '"margin_left", 14)\n\tparent.add_child(pad)', '"margin_left", 24)\n\tparent.add_child(pad)'),
     ("category_expander", "workspaces/workspace", "title: String, open: bool = true) -> VBoxContainer:", "title: String, open: bool = false) -> VBoxContainer:"),
     ("gather_menu_buttons", "command_index", "\tfor c in n.get_children(true):\n\t\t_gather_menu_buttons(c, out)", "\tfor c in n.get_children(true):\n\t\tif not n is MenuButton: _gather_menu_buttons(c, out)"),
     ("engine_busy", "workspaces/workspace", "\tif b == null or not b.generating:", "\tif b == null or b.generating:"),
     ("engine_busy", "workspaces/workspace", "Try again when it finishes.\" % what, \"warn\")\n\treturn true", "Try again when it finishes.\" % what, \"accent\")\n\treturn true"),
     ("ramp_metres", "engine_bridge", 'var peak = param_get("peak_m")', 'var peak = param_get("peak")'),
     ("ramp_metres", "engine_bridge", "\tif not params_available():\n\t\treturn 0.0\n\tvar peak", "\tvar peak"),
     ("pyramid_tiles", "dcc_units", "for z in range(0, depth + 1):", "for z in range(0, depth):"),
     ("pyramid_tiles", "dcc_units", "\t\tn += (1 << z) * (1 << z)\n\treturn thousands(n)", "\t\tn += (1 << z) * (1 << z)\n\treturn str(n)")]
env = dict(os.environ, APPDATA=scratch, LOCALAPPDATA=scratch); os.makedirs(scratch, exist_ok=True)
LOCK = pathlib.Path("C:/cw/.win_lock"); ME = "s1a2-equal-%d" % os.getpid()
def run(window=False):
    while window:
        try: LOCK.mkdir(); (LOCK / "owner").write_text(ME); break
        except FileExistsError: time.sleep(1)
    try: r = subprocess.run([exe, *([] if window else ["--headless"]), "--path", str(proj), "--script", "res://equal_probe.gd"], capture_output=True, env=env, timeout=120)
    finally:
        if window and (LOCK / "owner").read_text() == ME: (LOCK / "owner").unlink(); LOCK.rmdir()
    o = (r.stdout + r.stderr).decode("utf-8", "replace")
    if "RESULT bad=" not in o: return "BUILD_ERROR " + "; ".join(re.findall(r"(?:Parse Error|SCRIPT ERROR|Failed)[^\n]*", o)[:2]), []
    return "exit %d" % r.returncode, [f for f, b in re.findall(r"^(\w+) cases=\d+ bad=(\d+)", o, re.M) if b != "0"]
print("control:", *run()); missed = 0
for fam, f, a, b in [m for m in M if len(sys.argv) < 5 or m[0] == sys.argv[4]]:
    p = proj / "shell" / (f + ".gd"); raw = p.read_bytes(); t = raw.replace(b"\r\n", b"\n").decode("utf-8")
    assert t.count(a) == 1, (fam, a, t.count(a))
    try:
        p.write_bytes(t.replace(a, b).encode("utf-8")); verdict, red = run(fam == "popup_full")
    finally: p.write_bytes(raw)
    ok = red == [fam]; missed += not ok
    print("%s %s: %r -> %r: %s, red: %s" % ("CAUGHT" if ok else "NOT CAUGHT", fam, a[:70], b[:70], verdict, red))
print("control in a window:", *run(True)); print("RESULT %d mutants, %d not caught" % (len(M), missed)); sys.exit(1 if missed else 0)
