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

## CS-3 the landing, CS-5 the census restated, and the edge cases (`m3/`, `final/`, `gates/`, `inspect/`, `edge/`)

| File | What it is |
|---|---|
| `m3/m3_runs.sh`, `m3/status.txt` | Headless, on the CS-3 build: `cs0_probe.gd` dumps of seed 483920 and the owner's 532187 at 2 048 x 1 311 with `urban_landing` off and on, one 384 dump, then the town census gates (below). |
| `m3/m3_table.py`, `m3/m3_table_*.txt` | From the dumps: the landings and hards, the walk, and proof that the switch moves no market, house or street (asserted). |
| `m3/m3_scan.sh` | Three more 2 048 worlds (912345, 246371, 83744) dumped to look for a hard: 0 in 284 landings. |
| `m3/mutants_m3.py`, `m3/mutants_m3_result.txt`, `m3/mutants_m3b.py`, `m3/mutants_m3b_result.txt` | 31 named literal mutants on the landing and the hard, and 6 on `moved_record`: all killed. `moved_record`'s call site is covered by the owner's world (its header says how). |
| `gates/census_*_off.txt`, `gates/census_*_on.txt` | `_towncensus_probe.gd` with every Ruling IX switch off and with all on: seed 483920 at 2 048 x 1 536 (`--max-quartered 2`) and the owner's world (`--cell-min-housed 90 --max-quartered 0`). Every summary and gate count is the same in both arms; both exit 1 for reds that do not depend on the switches (STATUS "Ruling IX"). |
| `final/final_runs.sh`, `final/status.txt`, `final/cs0_*.txt`, `final/census_*.txt` | The final build (with the record-only change): the restated hazard census over fresh dumps (the `IX` lines; B-FK1 with harbour works), and the town census again at 2 048 x 1 536, on the owner's world and on the four seeds at 384. Its summary and gate lines equal the earlier on arms byte for byte. |
| `inspect/win_final.sh`, `inspect/status_landing.txt`, `inspect/*_landing.log`, `inspect/inspect_rows_landing.png` | `tools/setback_inspect_drive.gd` on a 2 048 world (a record, a walked town, a landing) on desktop, tablet and phone: 22 checks each, 0 FAIL; the mutant fails 6. The sheet shows the Setback, Reason and Landing rows on the three forms (opened). |
| `inspect/status_plate.txt`, `inspect/*_plate.log`, `inspect/landing_plates.png` | `tools/landing_draw_drive.gd`: the hard and a boathouse drawn by `UrbanLayoutDraw._draw_details` on a plate in the real shell, 6 framebuffer checks on desktop, tablet and phone; handed kinds with no branch, 3 checks fail. No generated town carries a hard to frame (section 9.4). |
| `edge/press_83744_t3_t85.log` | `OUTSTANDING_WORK.md` 2a (c): `tools/town_bank_drive.gd` on seed 83744 at 384, towns 3 and 85 (desktop, zooms 1 and 4): "a press at the drawn point finds it" is `ok` for both on today's world. |
| `workspace_test_cs3.txt` | `cargo test --workspace --no-fail-fast` on the CS-3 commit's tree before the rebase. |

**Base.** Everything above was measured on the tree at `c2579124` plus these commits. `main` has since turned karst and
carve on for new worlds (GF-9), so the same seeds make other worlds after the rebase.

## After the rebase: the coarse grid's housing guard and the bars on `main`'s new worlds (`post/`)

| File | What it is |
|---|---|
| `post/post_rebase.sh`, `post/post_dump.sh`, `post/post_final.sh`, `post/status_*.txt` | Headless runs on the tree rebased onto `main` at `f501566b` (karst and carve on for new worlds): the town census with every Ruling IX switch off and with all on at 384 (four seeds) and at 2 048 x 1 536, and `cs0_probe.gd` dumps. |
| `post/census_384_off.txt`, `post/census_384_on_guard09.txt`, `post/census_384_on.txt` | Seeds 483920 and 83744 at 384: switches off; on with the guard at 0.9 (the three pushed commits: 483920's housed p10 95.0 to 92.3); on with the final guard (95.0). |
| `post/guard_table.txt` | The cause, from the dumps: which walked hamlets housed less at 0.9, and that none does at 1.0. |
| `post/census_384b_*.txt`, `post/census_2048_*.txt` | Seeds 912345 and 246371 at 384, and 483920 at 2 048 x 1 536, both arms on the final build. |
| `post/cs0_483920.txt` | The restated hazard census on the new 483920 world at 2 048 x 1 311. |
| `post/mutants_guard.py`, `post/mutants_guard_result.txt` | 4 named mutants on `housing_keep` and the version: all killed. Its use in `generate` is covered by `guard_table.txt` (the three hamlets kept at 0.9 are refused at 1.0). |
| `post/baselines.txt` | The twelve ignored `fh_r2_baseline` and `g1_baseline` tests in release on the rebased tree: 12 passed. |
| `workspace_test_final.txt` | `cargo test --workspace --no-fail-fast` on the rebased tree and on the final tree. |
