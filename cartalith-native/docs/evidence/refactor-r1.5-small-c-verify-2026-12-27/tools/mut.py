"""mut.py [names...] : literal mutants in the copy C:/cw/fx08c_m; each runs probes and must turn red. Restored in finally; md5 compared."""
import hashlib, pathlib, subprocess, sys
M = pathlib.Path("C:/cw/fx08c_m"); V = pathlib.Path("C:/cw/fx08c_v"); G = M / "godot-project"
BASE = pathlib.Path("C:/cw/fx08c_b/godot-project")
def base(*fs): return [(f, None, None) for f in fs]
MUTS = {
 "theme_old": (base("shell/dcc_theme.gd"), ["theme_collide", "theme_flip"]),
 "menus_old": (base("shell/menus.gd"), ["menuwire"]),
 "credits_old": (base("credits.gd"), ["credits_dk"]),
 "nw_old": (base("shell/new_world_dialog.gd"), ["NW_tab200", "NW_ph"]),
 "offer_old": (base("shell/right_dock.gd", "shell/app.gd"), ["undo_dk", "undo_tb"]),
 "force_native": ([("shell/popout_host.gd", "dlg.force_native = native\n", "dlg.force_native = true\n")], ["popset_dk", "popdlg"]),
 "create_no_ask": ([("shell/new_world_dialog.gd", "if bridge.unsaved_work() and app != null", "if false and app != null")], ["projpath"]),
 "modules_not_saved": ([("shell/dcc_settings.gd", "static func set_context_panel_tabs(tabs: PackedStringArray) -> bool:\n", "static func set_context_panel_tabs(tabs: PackedStringArray) -> bool:\n\treturn true\n")], ["pc10mod"]),
 "answers_hidden": ([("shell/dcc_widgets.gd", "\tvar out := {\"row\": row}\n\tvar default_action := Callable()\n", "\tvar out := {\"row\": row}\n\tvar default_action := Callable()\n\trow.child_entered_tree.connect(func(n): n.visible = false)\n")], ["backnav_ph", "backnav_dk"]),
 "metropolis_hidden": ([("shell/new_world_dialog.gd", "\tDccWidgets.as_param(metropolis_check, \"civ.metropolis\")", "\tDccWidgets.as_param(metropolis_check, \"civ.metropolis\")\n\tmetropolis_check.visible = false")], ["nwcard_ph"]),
}
NW = {"NW_tab200": ("1180x720", ["--wleg", "fit", "--ui", "2", "--force-touch"]), "NW_ph": ("393x852", ["--wleg", "fit", "--force-touch"])}
def md5(p): return hashlib.md5(p.read_bytes()).hexdigest()
for name in sys.argv[1:] or MUTS:
    edits, probes = MUTS[name]; saved = {f: (G / f).read_bytes() for f, _, _ in edits}
    try:
        for f, old, new in edits:
            if old is None: (G / f).write_bytes((BASE / f).read_bytes()); continue
            src = saved[f].decode("utf-8")
            if "\r\n" in src: old, new = old.replace("\n", "\r\n"), new.replace("\n", "\r\n")
            assert src.count(old) == 1, (name, f, src.count(old))
            (G / f).write_bytes(src.replace(old, new).encode("utf-8"))
        for t in probes:
            if t in NW:
                res, extra = NW[t]
                r = subprocess.run([sys.executable, "-I", str(V / "run.py"), str(M), "mut_%s_%s" % (name, t), "res://_nwlook_probe.tscn", res, "--"] + extra, capture_output=True, text=True).stdout
            else:
                r = subprocess.run(["C:/Program Files/Git/bin/bash.exe", "C:/cw/fx08c_v/regress.sh", str(M), "mut_" + name, t], capture_output=True, text=True).stdout
            print("MUTANT", name, r.strip()[:700], flush=True)
    finally:
        for f, b in saved.items(): (G / f).write_bytes(b)
        for f, b in saved.items():
            assert (G / f).read_bytes() == b and md5(G / f) == md5(V / "godot-project" / f), ("not restored", f)
        print("RESTORED", name, list(saved), flush=True)
