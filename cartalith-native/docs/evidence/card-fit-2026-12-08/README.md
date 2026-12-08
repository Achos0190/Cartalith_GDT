# Card height and the phone Label manager list, 2026-12-08

Frames opened and read. Probes: `godot-project/tools/jr_lock_drive.gd` (C9) and `lm36_drive.gd` (P5, T8). `run.py` is the
launcher (my worktree, scratch APPDATA through `fennara_drive.py`), `mut.py` the six exact-literal mutants run on the scratch
copy of the shell (all KILLED; the card mutant first survived a weaker C9, which was rewritten, see STATUS).
Paths in both scripts are this session's scratch roots under `C:/cw`.

Added 2026-12-08 (`_settle_card` removal): probe `godot-project/tools/asl_cards_drive.gd`, launcher `asl_run.py`, mutant `asl_mut.py`
(`_fit_card_height` disabled: KILLED on desktop and tablet, 8 checks each). Frames `asl_after_*.png`, opened and read.
