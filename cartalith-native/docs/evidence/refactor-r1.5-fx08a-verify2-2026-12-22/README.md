# FX-08a second verification: interim, FIX FIRST (2026-12-22)

Merged tree: `r1.5-fx08a-fix` `71c9fe98` + `claude/codebase-refactor` `c7a3e8d6` + `r1.5-nq5-io` `5d5ffaa5`, no conflict.

Found so far (`tools/_v08_probe.gd`, `logs/probe_facts.txt`):

1. "Center landmasses" panics when no border was painted (`turnplain`): `log_turn` shifts an empty claims grid. The settlements are gone, the
   turn is not recorded. **Today's shell has this button.**
2. After a turn, removed roads and a cleared world come back unreported (`turnremoved`).
3. After a turn, a town of an added faction belongs to a faction the roster does not have (`turnfaction`).

All seven faults of the first round pass their old steps (row 1 aside).
