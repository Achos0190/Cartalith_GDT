"""IA-5 mutants (Ruling IK): exact-literal replacements, each occurring exactly once, applied together to a scratch COPY
of godot-project (never the tree), so one windowed run of `ia5_ring_card_drive.gd` shows each named check go red.

  python -I ia5_mut.py <copied godot-project dir>

Each mutant names the check that must go red:
  M1 the Lasso child deleted from CIVIL's Territory sub-ring    -> "CIVIL's Territory sub-ring holds Add, Subtract and Lasso"
  M2 the Conflict tool's "(C)" dropped                          -> "C arms Conflict in CIVIL"
  M3 the card's Bookmark row never offered                      -> "the drawn card offers ☆ Bookmark"
  M4 the Conflicts window's Delete never added to its row       -> "the Conflicts window's row for #N has Delete"
  M5 the card's Delete conflict row never offered               -> "the card offers Delete conflict while a conflict is selected"
  M6 Ctrl+B unbound (the Bookmark row's accelerator removed)     -> "Ctrl+B toggles the selection's bookmark"
Protects: the six IA-5 doors and slots named above. A copy is mutated, so the tree is never left mutated.
"""
import pathlib, sys

MUTANTS = [
    ("M1", "shell/workspaces/civilization_workspace.gd",
     '\t\t{"label": "Lasso", "callable": func() -> void: app.arm_tool("territory_lasso")},\n', ""),
    ("M2", "shell/workspaces/civilization_workspace.gd", '"label": "Conflict (C)"}', '"label": "Conflict"}'),
    ("M3", "shell/context_broker.gd", "\tvar marked: bool = app.is_bookmarked(subject)\n",
     "\treturn []\n\tvar marked: bool = app.is_bookmarked(subject)\n"),
    ("M4", "shell/conflicts_window.gd", "\trow.add_child(del)\n", ""),
    ("M5", "shell/workspaces/civilization_workspace.gd",
     'if String(sel.get("kind", "")) == "conflict" and app.right_dock_ctrl != null:',
     'if false and String(sel.get("kind", "")) == "conflict" and app.right_dock_ctrl != null:'),
    ("M6", "shell/menus.gd", '_live(p, "Bookmark the selection", ID_EDIT_BOOKMARK, KEY_MASK_CTRL | KEY_B)',
     '_live(p, "Bookmark the selection", ID_EDIT_BOOKMARK)'),
]

if __name__ == "__main__":
    root = pathlib.Path(sys.argv[1])
    for name, rel, old, new in MUTANTS:
        f = root / rel
        t = f.read_text(encoding="utf-8")
        assert t.count(old) == 1, (name, rel, t.count(old))
        f.write_text(t.replace(old, new), encoding="utf-8", newline="")
        print("applied", name, rel)
