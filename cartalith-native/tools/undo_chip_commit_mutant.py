"""Phone undo-chip literal mutant (exact replace, occurs once). Applied to a SCRATCH ROOT's copy of the shell, never to
the working tree, so a concurrent lane never sees it; delete that root afterwards.
  python -I cartalith-native/tools/undo_chip_commit_mutant.py lift <root>
`lift` drops the strip reserve from `DccShell._place_phone_undo_chip`, putting the chip back on the strip's bottom band
over Commit (`undo_chip_commit_drive.gd` goes red on the overlap and the hit test on the phone)."""
import pathlib, sys
P = pathlib.Path(sys.argv[2]) / "godot-project/shell/dcc_shell.gd"
A = "var bottom := -float(_pscale(16)) - phone_tool_pill_reserve()"
B = "var bottom := -float(_pscale(16))"
t = P.read_text(encoding="utf-8")
assert sys.argv[1] == "lift" and t.count(A) == 1, "literal must occur exactly once"
P.write_text(t.replace(A, B), encoding="utf-8")
print("ok", sys.argv[1], P)
