"""Named literal mutants for the Pad 2026-12-13 fixes, run against a scratch copy (root_mut) of the shell.
Each mutant: exact literal, occurs once, applied, the tablet drive run, restored in `finally`.
KILLED = the drive printed a FAIL for the check the mutant targets; SURVIVED otherwise."""
import pathlib, subprocess, sys

ROOT = pathlib.Path("C:/cw/padfix_scratch/root_mut/godot-project/shell")
G = "C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
MUTANTS = [
    ("M1_no_ime_frames", "app.gd", "\t\tget_tree().process_frame.disconnect(_ime_draw_tick)\n\t\treturn\n\tqueue_redraw()\n",
     "\t\tget_tree().process_frame.disconnect(_ime_draw_tick)\n\t\treturn\n\tpass\n", "(1) touch: frames keep coming"),
    ("M2_select_sync", "vault_window.gd", "_select_file.call_deferred(rel))", "_select_file(rel))", "get_viewport() error"),
    ("M3_create_label_static", "vault_window.gd", "path_edit.text_changed.connect(func(t: String): create.text = _create_label(t))",
     "pass", "the Create button follows the edited Path"),
    ("M4_popup_unstyled", "dcc_shell.gd", "_style_touch_popup.call_deferred(node)", "pass", "(4) tablet: every dropdown's popup rows"),
    ("M6_chip_uncapped", "vault_window.gd", 'full if full.length() <= FIELD_CHIP_CHARS else full.left(FIELD_CHIP_CHARS - 1) + "…"', "full",
     "'Open to edit' ends inside the window's right edge"),
    ("M5_url_unquoted", "markdown_editor.gd", "\tif not s.contains(\"\\\"\"):\n\t\treturn \"\\\"%s\\\"\" % s\n",
     "\tif not s.contains(\"\\\"\"):\n\t\treturn s\n", "(2) the table note renders with no RichTextLabel error"),
]
only = sys.argv[1:]
for name, f, old, new, check in MUTANTS:
    if only and name not in only:
        continue
    p = ROOT / f
    orig = p.read_bytes()
    text = orig.decode("utf-8")
    crlf = "\r\n" in text
    o, n = (old.replace("\n", "\r\n"), new.replace("\n", "\r\n")) if crlf else (old, new)
    c = text.count(o)
    if c != 1:
        print(f"{name}: BUILD_ERROR literal occurs {c} times")
        continue
    try:
        p.write_bytes(text.replace(o, n).encode("utf-8"))
        out = f"C:/cw/padfix_scratch/out/mut_{name}.txt"
        with open(out, "w", encoding="utf-8") as fh:
            subprocess.run([sys.executable, "-I", "tools/_padfix_drive.py", G, "--shell", "tablet", "res://tools/pad_lag_drive.gd",
                            "--dll", "C:/cw/wt_padfix/cartalith-native/target/debug/cartalith_godot.dll",
                            "--out", f"C:/cw/padfix_scratch/out/mut_{name}", "--root", "C:/cw/padfix_scratch/root_mut", "--fresh",
                            "--timeout", "300"], cwd="C:/cw/wt_padfix/cartalith-native", stdout=fh, stderr=subprocess.STDOUT,
                           env=dict(__import__("os").environ, PADLAG_VAULT=f"C:/cw/padfix_scratch/vault_mut_{name}"))
        log = open(out, encoding="utf-8", errors="replace").read()
        hit = [l for l in log.splitlines() if l.strip().startswith("FAIL") and check in l]
        print(f"{name}: {'KILLED' if hit else 'SURVIVED'}  {hit[0].strip() if hit else ''}")
    finally:
        p.write_bytes(orig)
