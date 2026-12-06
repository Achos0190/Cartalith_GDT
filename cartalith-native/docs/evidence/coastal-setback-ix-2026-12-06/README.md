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

## Point 3: the river rule on a coarse grid, and the coast's "no reading" (`m2/`, `inspect/`)

| File | What it is |
|---|---|
| `m2/m2_runs.sh`, `m2/status.txt` | The headless runs at 384 x 288 on seeds 483920, 912345, 246371 and 83744, with `urban_coarse_terrace` off (the build's behaviour before the switch) and on: a `cs0_probe.gd` dump of every town, then `_towncensus_probe.gd` with its gates (`--max-quartered 6 --rows`). The two census runs exit 1 in both arms, for reds that are the same with the switch off (STATUS "Ruling IX"). |
| `m2/m2_table.py`, `m2/m2_table.txt` | Per seed, from the dumps: river towns recording floodplain, how many walk, the recorded distances, housing, markets that moved (it asserts every moved market is a walked town or a guard refusal). |
| `m2/census_off_384.txt`, `m2/census_on_384.txt` | The census's summary, gate and per-town lines for each arm. |
| `m2/frames_*.log`, `m2/combine_m2.py`, `m2/coarse_walk_frames.png` | `tools/town_bank_drive.gd` (desktop 1600 x 900, real shell) on three walked hamlets of seed 483920, off and on; every check `ok`. The sheet was opened and looked at. |
| `m2/mutants_m2.py`, `m2/mutants_m2_result.txt` | 16 named literal mutants (the walk's gate, the "no reading" test, the switch's path to the raster, the record, the market candidates, the defaults and the load rule): all killed. |
| `inspect/si_all.sh`, `inspect/status_point3.txt`, `inspect/*_point3.log` | `tools/setback_inspect_drive.gd` in the real shell on desktop, tablet and phone: 22 checks each, 0 FAIL, the rows read back from the live tree after wheeling the page to them. The mutant (`_build_setback_rows` not called) fails 5 checks. |
| `inspect/inspect_rows_point3.png` | The City layout section as drawn: a walked hamlet (desktop), then one town with a record and an unread coast on desktop, tablet and phone. Opened and looked at; the first version cut the phrase at "(floo", which is why it is two rows. |
| `workspace_test_point3.txt` | `cargo test --workspace --no-fail-fast` on this commit's tree. |
