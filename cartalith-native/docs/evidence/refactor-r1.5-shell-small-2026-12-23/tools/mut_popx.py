"""Mutants of the pop-out's close: each must turn a named line of `_popx_probe` red. The library's own two are built in the lane's target and the source is put back."""
import pathlib, shutil, subprocess, sys, os
S = pathlib.Path("C:/cw/ssm_run"); D = S / "mut/godot-project/shell"; R = pathlib.Path("C:/cw/docs/cartalith-native"); src = S / "item1_shell"; DLL = S / "mut/target/debug/cartalith_godot.dll"
M = [("any_button", "dcc_widgets.gd", '		if (b as Button).text == "Cancel" and (b as Button).is_visible_in_tree():', '		if (b as Button).is_visible_in_tree():', "message with only OK"), ("lower_one", "popout_close.gd", "range(inside.size() - 1, -1, -1)", "range(inside.size())", "upper one only"),
     ("in_a_run", "popout_close.gd", " and not host.gui_disable_input", "", "during a run"), ("not_native", "popout_close.gd", "if w.exclusive and host.is_ancestor_of(w):", "if false:", "cancels it too"),
     ("no_card", "dcc_widgets.gd", '		dlg.set_meta(MODAL_CANCEL_META, out["cancel"])\n', "", '"Not now"'), ("held_for_ever", "popout_close.gd", "	_held = question != null\n", "	_held = true\n", "second x closes it")]
B = [("not_taken", "    if msg == WM_CLOSE {", "    if msg == 0x7fff {", "the question is cancelled"), ("not_let_go", "} else if !on && !kept.is_null()", "} else if false && !kept.is_null()", "second x closes it")]
def probe(line):
    subprocess.run([sys.executable, "-I", "-X", "utf8", str(S / "win.py"), "mut", "popx:popx", "desktop"], capture_output=True)
    t = (S / "out_mut/logs/popx_desktop_popx.log").read_text("utf-8", "replace").splitlines(); hit = [x for x in t if "FAIL " in x and line in x]
    print(name, "KILLED" if hit else "SURVIVED", "| parse error" if any("Parse Error" in x for x in t) else "", (hit or t[-1:])[0][:170], flush=True)
for name, f, a, b, line in M:
    shutil.copytree(src, D, dirs_exist_ok=True); s = (D / f).read_bytes().decode("utf-8").replace("\r\n", "\n"); assert s.count(a) == 1, (name, s.count(a)); (D / f).write_bytes(s.replace(a, b).encode("utf-8")); probe(line)
shutil.copytree(src, D, dirs_exist_ok=True); p = R / "crates/cartalith-godot/src/popout_close.rs"; o = p.read_bytes(); env = dict(os.environ, CARGO_TARGET_DIR="C:/cw/ssm-target", RAYON_NUM_THREADS="3")
try:
    for name, a, b, line in B:
        s = o.decode("utf-8").replace("\r\n", "\n"); assert s.count(a) == 1, (name, s.count(a)); p.write_bytes(s.replace(a, b).encode("utf-8"))
        rc = subprocess.run(["cargo", "build", "-j", "3", "-p", "cartalith-godot", "--lib", "-q"], cwd=R, env=env, capture_output=True).returncode
        if rc: print(name, "BUILD_ERROR"); continue
        shutil.copy("C:/cw/ssm-target/debug/cartalith_godot.dll", DLL); probe(line)
finally: p.write_bytes(o)
subprocess.run(["cargo", "build", "-j", "3", "-p", "cartalith-godot", "--lib", "-q"], cwd=R, env=env, capture_output=True); shutil.copy("C:/cw/ssm-target/debug/cartalith_godot.dll", DLL)
