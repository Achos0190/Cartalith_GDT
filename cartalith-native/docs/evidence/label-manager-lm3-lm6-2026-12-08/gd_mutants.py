"""LM-3..LM-6 shell mutants: each an exact literal replace (must occur once) in the SCRATCH copy of a shell file, one
probe launch on the form and legs it aims at, KILLED when the named check prints FAIL. Restores in `finally`, bytes kept."""
import os, re, subprocess, sys, shutil
G = r"C:/Users/Vincent/AppData/Local/Microsoft/WinGet/Packages/GodotEngine.GodotEngine_Microsoft.Winget.Source_8wekyb3d8bbwe/Godot_v4.7.2-stable_win64_console.exe"
SCR = "C:/cw/lm36_scratch/drive3/godot-project/"
WT = "C:/cw/wt_lm36/cartalith-native/"
W = "shell/label_manager_window.gd"; O = "map_overlay.gd"; C = "shell/workspaces/cartography_workspace.gd"
FORM = {"desktop": "desktop", "scale": "desktop", "tablet": "tablet", "phone": "phone_393"}
M = [
 ("narrow desktop keeps three columns", W, "_tabbed = _phone or DccTheme.is_tablet() or screen_w < DEFAULT_SIZE.x + 40.0", "_tabbed = _phone or DccTheme.is_tablet()", "scale", "touch", "T1"),
 ("tablet window stays modal", W, "(measured: `tools/lm36_drive.gd` T2 read true).\n\t\texclusive = false", "(measured: `tools/lm36_drive.gd` T2 read true).\n\t\tpass", "tablet", "touch", "T2"),
 ("desktop takes the tabs", W, "_tabbed = _phone or DccTheme.is_tablet() or screen_w", "_tabbed = true or _phone or DccTheme.is_tablet() or screen_w", "desktop", "layout", "L1"),
 ("the style column outgrows the window", W, "sc.custom_minimum_size.x = 330", "sc.custom_minimum_size.x = 1330", "desktop", "layout", "L2"),
 ("Cinzel resolves to the default face", O, '"Cinzel":\n\t\t\treturn _cinzel_label_font()', '"Cinzel_x":\n\t\t\treturn _cinzel_label_font()', "desktop", "style", "S5"),
 ("the font pick writes nothing", W, '_style_write("font", null if i == 0 else String(fonts[i - 1])))', 'pass)', "desktop", "style", "S3"),
 ("the dock does not re-read the class sizes", C, "func _reload_label_class_specs() -> void:\n\tvar rows", "func _reload_label_class_specs() -> void:\n\treturn\n\tvar rows", "desktop", "style", "S7"),
 ("the window does not follow an edit", W, "bridge.annotations_edited.connect(func() -> void:\n\t\tif visible:\n\t\t\trefresh()\n\t\t\t_sync_style())", "bridge.annotations_edited.connect(func() -> void:\n\t\tif visible:\n\t\t\trefresh())", "desktop", "style", "S10"),
 ("UPPERCASE writes lower", W, 'const CASE_VALUES := ["", "upper", "lower", "title"]', 'const CASE_VALUES := ["", "lower", "upper", "title"]', "desktop", "case", "C2"),
 ("bottom-left is top-right", O, '"bl": Vector2(-1, 1)', '"bl": Vector2(1, -1)', "desktop", "place", "P2"),
 ("the river offset is not read", O, 'float(ed.get("line_off", RIVER_LABEL_OFFSET_EM))', 'float(RIVER_LABEL_OFFSET_EM)', "desktop", "line", "R2"),
 ("the offset slider writes nothing", W, '\t\t\t\t_place_write("off", v),', '\t\t\t\tpass,', "desktop", "line", "R1"),
 ("one place only", O, "const LINE_OTHER_PLACES := 12", "const LINE_OTHER_PLACES := 1", "desktop", "line", "R4"),
 ("a locked row is culled like a generated one", O, 'var by_hand := bool(lb.get("edited", false)) or bool(lb.get("locked", false))', 'var by_hand := bool(lb.get("edited", false))', "desktop", "lock", "L4"),
 ("Lock records no point", W, 'pts[_keys[i]] = (st["box"] as Rect2).get_center()', 'pass', "desktop", "lock", "L3"),
 ("Weight sorts lightest first", W, "return _weight[a] > _weight[b]", "return _weight[a] < _weight[b]", "desktop", "keys", "K1"),
 ("Down does not move", W, "KEY_DOWN: to = mini(at + 1, rows.size() - 1)", "KEY_DOWN: to = mini(at + 0, rows.size() - 1)", "desktop", "keys", "K3"),
 ("the Style tab keeps the list", W, '_style_side.visible = _tab == "style"', '_style_side.visible = true\n\t_list_side.visible = true', "tablet", "touch", "T4"),
 ("the tabs lose their 44 dp floor", W, "t.custom_minimum_size.y = maxf(t.custom_minimum_size.y, 44.0)", "t.custom_minimum_size.y = 20.0", "tablet", "touch", "T3"),
 ("the grid buttons lose their 44 dp floor", W, "Vector2(44.0, 44.0) if _tabbed", "Vector2(30.0, 30.0) if _tabbed", "tablet", "touch", "T5"),
 ("the style tab is wider than the screen", W, "\tif _tabbed:\n\t\tsc.size_flags_horizontal = Control.SIZE_EXPAND_FILL", "\tif _tabbed:\n\t\tsc.size_flags_horizontal = Control.SIZE_EXPAND_FILL\n\t\tsc.horizontal_scroll_mode = ScrollContainer.SCROLL_MODE_DISABLED\n\t\tsc.custom_minimum_size.x = 2400", "tablet", "touch", "T6"),
 ("the phone list head does not wrap", W, '\tif _phone:\n\t\tvar flow := HFlowContainer.new()\n\t\tflow.add_theme_constant_override("h_separation", 8)', '\tif false:\n\t\tvar flow := HFlowContainer.new()\n\t\tflow.add_theme_constant_override("h_separation", 8)', "phone", "touch", "F5"),
 ("the action verbs too wide for the line", W, "\t\t\tbt.custom_minimum_size = Vector2(44.0, 44.0)", "\t\t\tbt.custom_minimum_size = Vector2(140.0, 44.0)", "phone", "touch", "F4"),
 ("the phone action line never shows", W, "_phone_acts.visible = i >= 0 and _sel.has(_anchor)", "_phone_acts.visible = false", "phone", "touch", "F1"),
 ("Region missing from Style for", W, '"global", "continental", "region", "settlement"', '"global", "continental", "regionx", "settlement"', "desktop", "style", "S1"),
 ("the size slider writes no field", W, '_style_slider(ty, "Size", 8.0, 34.0, 1.0, "size", "LmSize")', '_style_slider(ty, "Size", 8.0, 34.0, 1.0, "sizex", "LmSize")', "desktop", "style", "S6"),
 ("the footer Undo undoes nothing", W, "\t_host.undo_last()\n\trefresh()", "\tpass\n\trefresh()", "desktop", "style", "S9"),
 ("UPPERCASE renamed", W, 'const CASE_LABELS := ["As written", "UPPERCASE"', 'const CASE_LABELS := ["As written", "UPPER"', "desktop", "case", "C1"),
 ("Reset this scope resets nothing", W, "if _bridge.label_style_reset(_scope):", "if false and _bridge.label_style_reset(_scope):", "desktop", "case", "C4"),
 ("a grid place writes nothing", W, 'func() -> void: _place_write("pos", pos))', 'func() -> void: pass)', "desktop", "place", "P1"),
 ("Automatic writes nothing", W, 'func() -> void: _place_write("pos", "auto"))', 'func() -> void: pass)', "desktop", "place", "P3"),
 ("Try other places writes nothing", W, 'func(on: bool) -> void: _place_write("other", on))', 'func(on: bool) -> void: pass)', "desktop", "line", "R3"),
 ("Unlock locks again", W, "var n := _bridge.label_lock_set(_scope, on, pts)", "var n := _bridge.label_lock_set(_scope, true, pts)", "desktop", "lock", "L5"),
 ("Shift never extends", W, "if not (k.shift_pressed and at >= 0):", "if true:", "desktop", "keys", "K4"),
 ("Home stays put", W, "KEY_HOME: to = 0", "KEY_HOME: to = at", "desktop", "keys", "K5"),
 ("the Labels tab never comes back", W, '_list_side.visible = _tab == "list"', "_list_side.visible = false", "tablet", "touch", "T7"),
 ("phone rows keep their verbs", W, "acts.visible = not _phone", "acts.visible = true", "phone", "touch", "F2"),
 ("the action verbs lose their floor", W, "\t\t\tbt.custom_minimum_size = Vector2(44.0, 44.0)", "\t\t\tbt.custom_minimum_size = Vector2(10.0, 10.0)", "phone", "touch", "F3"),
 ("Records loses the Label manager row", "shell/menus.gd", '_live(p, "Label manager…", ID_LABEL_MANAGER)', "pass", "desktop", "layout", "O1"),
]
only = sys.argv[1:]
for name, rel, old, new, mode, legs, check in M:
    if only and check not in only:
        continue
    p = SCR + rel
    raw = open(p, "rb").read()
    crlf = b"\r\n" in raw
    o = old.replace("\n", "\r\n") if crlf else old
    n = new.replace("\n", "\r\n") if crlf else new
    if raw.count(o.encode()) != 1:
        print(f"NOT_ONCE     {check:4} {name} ({raw.count(o.encode())})", flush=True); continue
    try:
        open(p, "wb").write(raw.replace(o.encode(), n.encode()))
        env = dict(os.environ, LM36_MODE=mode, LM36_LEGS=legs, LM36_SHOTS="", LM36_SAVE="C:/cw/lm36_scratch/save_m")
        log = f"C:/cw/lm36_scratch/mut_{check}.log"
        with open(log, "w") as fh:
            subprocess.run([sys.executable, "-I", "tools/fennara_drive.py", G, "--shell", FORM[mode], "res://tools/lm36_drive.gd",
                            "--dll", "x", "--out", "C:/cw/lm36_scratch/out_m", "--root", "C:/cw/lm36_scratch/drive3", "--timeout", "400"],
                           cwd=WT, env=env, stdout=fh, stderr=subprocess.STDOUT)
        txt = open(log, encoding="utf-8", errors="replace").read()
        if "Parse Error" in txt or "Failed to load script" in txt:
            print(f"BUILD_ERROR  {check:4} {name}", flush=True)
        elif re.search(r"^FAIL\s+" + re.escape(check) + r" ", txt, re.M):
            print(f"KILLED       {check:4} {name}", flush=True)
        elif re.search(r"^ok\s+" + re.escape(check) + r" ", txt, re.M):
            print(f"SURVIVED     {check:4} {name}", flush=True)
        else:
            print(f"NOT_RUN      {check:4} {name}", flush=True)
    finally:
        open(p, "wb").write(raw)
