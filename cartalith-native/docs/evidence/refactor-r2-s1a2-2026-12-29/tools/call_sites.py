"""S1-a2: every call site turned back, and nothing else changed.

python -I call_sites.py <repo> <parent> [<commit>, default the working files]
For each `.gd` file that differs from the parent: the step's file, with each new call written as the old one and the new
functions taken out, must be the parent's file without the deleted functions, token by token (`dups.py`'s tokens: comments
and blank lines dropped, every value, operator, order and indent kept). Prints a line a file; exit 1 on any other difference."""
import pathlib, re, subprocess, sys
sys.path.insert(0, str(pathlib.Path(__file__).resolve().parent))
from dups import toks
BACK = [("DccWidgets.ignore_mouse(", "_ignore_mouse("), ("DccWidgets.padded(", "_pad("), ("DccWidgets.popup_full(self, _host)", "_popup_full()"),
        ("DccWidgets.popup_full(win, w._host)", "w._popup_full()"), ("DccBrowseDialog.overwrite_guard(_host, ", "_overwrite_guard("),
        ("DccTheme.field_h(", "_field_h("), ("CommandIndex._gather_menu_buttons(", "_gather_menu_buttons("),
        ("Workspace.engine_busy(bridge, app, ", "_engine_busy("), ("engine_busy(bridge, app, ", "_engine_busy("),
        ("bridge.ramp_metres", "_ramp_metres"), ("DccUnits.pyramid_tiles(", "_pyramid_tiles("),
        ("counterfactual: `popup_full()`", "counterfactual: `_popup_full()`")]  # a probe's own message, which names it
GONE = {"browse_dialog": ["_ignore_mouse", "_pad"], "open_project_dialog": ["_ignore_mouse", "_pad"], "phone_project_picker": ["_ignore_mouse"],
        "asset_library_window": ["_popup_full", "_overwrite_guard"], "data_manager_window": ["_popup_full", "_overwrite_guard"],
        "llm_assistant_window": ["_field_h"], "llm_settings_window": ["_field_h"], "cartography_workspace": ["category_expander"],
        "civilization_workspace": ["category_expander"], "shortcuts_dialog": ["_gather_menu_buttons"], "right_dock": ["_engine_busy", "_ramp_metres"],
        "world_workspace": ["_engine_busy", "_pyramid_tiles"], "render_workspace": ["_ramp_metres"], "menus": ["_pyramid_tiles"]}
NEW = {"dcc_widgets": ["ignore_mouse", "padded", "popup_full"], "browse_dialog": ["overwrite_guard"], "dcc_theme": ["field_h"],
       "workspace": ["category_expander", "engine_busy"], "engine_bridge": ["ramp_metres"], "dcc_units": ["pyramid_tiles"]}
def without(t, names):
    L = t.split("\n")
    for n in names:
        i = [k for k, l in enumerate(L) if re.match(r"(static )?func " + n + r"\(", l)]
        assert len(i) == 1, (n, i)
        e = i[0] + 1
        while e < len(L) and (L[e].startswith("\t") or not L[e].strip()): e += 1
        L = L[:i[0]] + L[e:]
    return "\n".join(L)
repo, parent = sys.argv[1:3]; commit = sys.argv[3] if len(sys.argv) > 3 else None
git = lambda *a: subprocess.run(["git", "-C", repo, *a], capture_output=True, check=True).stdout.decode("utf-8")
files = [f for f in git("diff", "--name-only", parent, *([commit] if commit else []), "--", "*.gd").split() if "/godot-project/" in f]
bad = calls = 0
for f in files:
    k = pathlib.PurePath(f).stem
    old = without(git("show", parent + ":" + f).replace("\r\n", "\n"), GONE.get(k, [])).replace("CivilizationWorkspace.category_expander(", "category_expander(")
    new = without((git("show", commit + ":" + f) if commit else open(repo + "/" + f, encoding="utf-8", newline="").read()).replace("\r\n", "\n"), NEW.get(k, []))
    for a, b in BACK:
        if k in ("shortcuts_dialog",) or not a.startswith("CommandIndex"): calls += new.count(a); new = new.replace(a, b)
    if k == "command_index": new = new.replace("static func _gather_menu_buttons(", "func _gather_menu_buttons(")
    a, b = toks(old, 0), toks(new, 0)
    ok = a == b; bad += not ok
    print("%s %s" % ("same " if ok else "DIFFERS", f))
    if not ok:
        q = next((i for i, (x, y) in enumerate(zip(a, b)) if x != y), min(len(a), len(b)))
        print("   parent: %r\n   step:   %r" % (" ".join(a[max(0, q - 6):q + 12]), " ".join(b[max(0, q - 6):q + 12])))
print("files=%d call sites turned back=%d differ=%d" % (len(files), calls, bad)); sys.exit(1 if bad or not files else 0)
