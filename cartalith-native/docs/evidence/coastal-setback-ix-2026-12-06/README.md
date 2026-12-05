# Ruling IX: the coastal setback's three points (2026-12-06)

The tables are in `COASTAL_SETBACK_RESEARCH.md` section 9 and `cartalith-native/docs/STATUS.md` ("Ruling IX").
Everything here was run from a project copy with its own `config/name`, a scratch `APPDATA` and
`CARTALITH_CONFIG_PATH`, against the debug `cartalith_godot.dll` built from the tree of each commit. A project copy made
from a fresh worktree needs the owner's `*.import` files and `.godot` folder copied in (`MISTAKES.md`).

## Point 2: the sheltered shore and the `H_SURGE` sweep (`sweep/`)

| File | What it is |
|---|---|
| `sweep.sh` | The eight headless runs: `cs0_probe.gd` (`docs/evidence/coastal-setback-cs0-2026-11-23/`) dumping every town of seed 483920 and of the owner's 532187 at 2 048 x 1 311, with `urban_sheltered_surge` off (4 m) and on at 4, 6 and 8 m. The height was set by `CS_H_SURGE`, a sweep-only environment override in `SetbackFields::build`, removed before the commit. `sweep/status.txt`: every run exited 0. |
| `sb_table.py`, `sweep/sb_table_*.txt` | Per town: its coastal setback record in each of the four dumps, for every town where a record or the market differs. The counts in section 9.2 are read from the same dumps. |
| `sweep/cs0_*.txt`, `sweep/rows_h4_483920_2048.tsv` | CS-0's hazard census (`town_river_census::cs0_hazard_census`, `#[ignore]`d) over each dump: the classes, the `HS` lines (records, set back without a reason, guard refusals) and a row per town. The owner's world is `cs0_h4_532187.txt`. |
| `run_frames.py`, `sweep/frames_h*.log`, `sweep/combine_sweep.py`, `sweep/sweep_frames.png` | The frames: `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900; `C:/cw/.win_lock` held with an owner file only while the window was open) for towns #27, #28 and #117 of seed 483920 at each height, the map at x4 and x16 and the City Viewer. Every check of the three runs printed `ok`. `sweep_frames.png` is the sheet that was opened and looked at: a row a town, the map at x4 and the City Viewer at 4, 6 and 8 m. |
| `mutants.py`, `mutants_m1.py`, `mutants_m1_result.txt` | 14 named literal mutants on the share, the band's choice and comparison, the switch's path from `WorldParams` to the raster and the record, the defaults and the load rule, against the unit tests: all killed (the control runs are green first). |
