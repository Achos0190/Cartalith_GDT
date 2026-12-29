"""Writes `old_bodies.gd` (S1-a2): every body the step deleted, cut from the parent commit, so `equal_probe.gd` can run each
against the one that replaced it. python -I make_old.py <repo> <parent> <out.gd>

The members the bodies read (`bridge`, `app`, `_host`) are untyped here, so a recorder can stand in for them. The two or
three copies of one family are both taken, as `<name>__<n>`."""
import re, subprocess, sys
repo, parent, out = sys.argv[1:4]
S = "cartalith-native/godot-project/shell/"
TAKE = [("_ignore_mouse", ["browse_dialog", "open_project_dialog", "phone_project_picker"]), ("_pad", ["browse_dialog", "open_project_dialog"]),
        ("_popup_full", ["asset_library_window", "data_manager_window"]), ("_overwrite_guard", ["asset_library_window", "data_manager_window"]),
        ("_field_h", ["llm_assistant_window", "llm_settings_window"]),
        ("category_expander", ["workspaces/cartography_workspace", "workspaces/civilization_workspace"]),
        ("_gather_menu_buttons", ["command_index", "shortcuts_dialog"]), ("_engine_busy", ["right_dock", "workspaces/world_workspace"]),
        ("_ramp_metres", ["right_dock", "workspaces/render_workspace"]), ("_pyramid_tiles", ["menus", "workspaces/world_workspace"])]
o = ["extends AcceptDialog", "var bridge", "var app", "var _host", ""]
for name, files in TAKE:
    for n, f in enumerate(files):
        L = subprocess.run(["git", "-C", repo, "show", "%s:%s%s.gd" % (parent, S, f)], capture_output=True, check=True).stdout.decode("utf-8").replace("\r\n", "\n").split("\n")
        i = [k for k, l in enumerate(L) if re.match(r"(static )?func " + name + r"\(", l)]
        assert len(i) == 1, (name, f, i)
        e = i[0] + 1
        while e < len(L) and (L[e].startswith("\t") or not L[e]): e += 1
        o += [re.sub(r"\b" + name + r"\(", "%s__%d(" % (name, n), l) for l in L[i[0]:e]]
open(out, "w", encoding="utf-8", newline="\n").write("\n".join(o))
