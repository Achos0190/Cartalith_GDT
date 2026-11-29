"""G1 draft literal mutant (exact replace, occurs once, restored in `finally` by the caller's `restore`).
  python -I cartalith-native/tools/draft_world_change_mutant.py epoch|restore
`epoch` turns the same-world early return in `_redraft_after_world_change` off, so a centring or fjord carve restarts an open Way
draft again (`draft_world_change_drive.gd` goes red on "the draft survived the same-world changes")."""
import pathlib, sys
P = pathlib.Path(__file__).resolve().parents[1] / "godot-project/shell/workspaces/infrastructure_workspace.gd"
A, B = "if bridge.world_epoch == _epoch_seen:", "if false and bridge.world_epoch == _epoch_seen:"
t = P.read_text(encoding="utf-8")
if sys.argv[1] == "restore":
    P.write_text(t.replace(B, A), encoding="utf-8")
else:
    assert t.count(A) == 1, "literal must occur exactly once"
    P.write_text(t.replace(A, B), encoding="utf-8")
print("ok", sys.argv[1])
