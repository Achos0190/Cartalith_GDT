"""Ruling IC item 5 remainder: literal mutants for `own_slider_step_drive.gd` (exact replace, occurs once).
  python -I cartalith-native/tools/own_slider_step_mutant.py off|year|restore [ROOT]
`off`  : `DccWidgets.phone_step_buttons` returns at once on the phone too (every own-built slider loses its buttons).
`year` : the phone year scrub's call is dropped (only the year checks go red; the library's stay green).
ROOT (optional) is a drive scratch root (`.../godot-project` inside it): mutate THAT copy, since the launcher reuses a root
and refreshes only tools/ (MISTAKES.md, 2026-11-29). Without ROOT the repository's own shell is mutated; restore after."""
import pathlib, sys
base = pathlib.Path(sys.argv[2]) / "godot-project" if len(sys.argv) > 2 else pathlib.Path(__file__).resolve().parents[1] / "godot-project"
M = {
    "off": ("shell/dcc_widgets.gd", "\tif not DccTheme.is_phone():\n\t\treturn\n\tvar p := s.get_parent()",
            "\tif true or not DccTheme.is_phone():\n\t\treturn\n\tvar p := s.get_parent()"),
    "year": ("shell/dcc_shell.gd", "\tDccWidgets.phone_step_buttons(_phone_sim_slider)\n",
             "\tpass # MUTANT DccWidgets.phone_step_buttons(_phone_sim_slider)\n"),
}
if sys.argv[1] == "restore":
    for f, a, b in M.values():
        p = base / f; t = p.read_text(encoding="utf-8"); p.write_text(t.replace(b, a), encoding="utf-8")
else:
    f, a, b = M[sys.argv[1]]
    p = base / f; t = p.read_text(encoding="utf-8")
    assert t.count(a) == 1, "literal must occur exactly once"
    p.write_text(t.replace(a, b), encoding="utf-8")
print("ok", sys.argv[1], base)
