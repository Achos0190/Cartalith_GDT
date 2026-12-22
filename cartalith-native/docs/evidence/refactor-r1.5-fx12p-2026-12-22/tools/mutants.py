"""Literal mutants for `_fx12p_probe.gd`: each puts an old line back in a PROJECT COPY's shell and the probe must go red.
  python -I mutants.py --proj COPY --out-root DIR --scratch DIR [NAME ...]
Each literal must occur exactly once (else BUILD_ERROR, not SURVIVED); the file's bytes are restored in `finally`."""
import pathlib, subprocess, sys

a = sys.argv[1:]
arg = lambda k: a[a.index(k) + 1]
shell = pathlib.Path(arg("--proj")) / "shell"
names = [x for i, x in enumerate(a) if not x.startswith("--") and not (i and a[i - 1].startswith("--"))]
M = {  # name: (file, literal, replacement, form, leg)
    "e1_no_scroller": ("stylus_tester.gd", "\tif DccTheme.is_phone():\r\n\t\troot.position", "\tif true:\r\n\t\troot.position", "desktop", "e1"),
    "e1_anchors_only": ("stylus_tester.gd", "\tset_anchors_and_offsets_preset(Control.PRESET_FULL_RECT)\r\n\t_ink", "\tset_anchors_preset(Control.PRESET_FULL_RECT)\r\n\t_ink", "tablet", "e1"),
    "e1_pan_to_scroller": ("stylus_tester.gd", "\t\t_gui_input(event)\r\n\t\t_scroll.accept_event()", "\t\tpass", "desktop", "e1"),
    "e1_no_follow_focus": ("stylus_tester.gd", "_scroll.follow_focus = true", "_scroll.follow_focus = false", "desktop", "e1"),
    "e2_pane_unscrolled": ("generation_rules_window.gd", "\tif _phone:\r\n\t\tcol.add_child(pad)", "\tif true:\r\n\t\tcol.add_child(pad)", "tablet", "e2"),
    "e2_column_in_dialog": ("generation_rules_window.gd", "\tif _phone:\r\n\t\tadd_child(outer)", "\tif true:\r\n\t\tadd_child(outer)", "tablet", "e2"),
    "g1_height_at_token": ("dcc_shell.gd", "tallest.get_combined_minimum_size().y + bar", "0.0 * bar", "desktop", "g1"),
    "g1_not_refitted": ("app.gd", "\t_stale_recompute.theme_changed.connect(_refit_status_height, CONNECT_DEFERRED)", "\tpass", "desktop", "g1"),
}
bad = 0
for n in names or M:
    f, old, new, form, leg = M[n]
    p = shell / f
    keep = p.read_bytes()
    s = keep.decode("utf-8")
    if s.count(old) != 1:
        print(n, "BUILD_ERROR: literal occurs", s.count(old)); bad += 1; continue
    try:
        p.write_bytes(s.replace(old, new).encode("utf-8"))
        r = subprocess.run([sys.executable, "-I", str(pathlib.Path(__file__).with_name("run_fx12p.py")), form, "--proj", arg("--proj"), "--out-root",
                            arg("--out-root"), "--scratch", arg("--scratch"), "--tag", n, "--", "--only", leg], capture_output=True, text=True, errors="replace")
    finally:
        p.write_bytes(keep)
    fails = [l for l in r.stdout.splitlines() if "FX12P FAIL" in l]
    broken = "SCRIPT ERROR" in r.stdout or "RESULT" not in r.stdout
    print(f"{n} [{form}]", "BUILD_ERROR" if broken else ("KILLED" if fails else "SURVIVED"), len(fails), "|", (fails or [r.stdout[-200:]])[0][:170], flush=True)
    bad += broken or not fails
sys.exit(1 if bad else 0)
