# The shore-wall staircase (2026-11-29, owner Ruling IB, `OUTSTANDING_WORK.md` 1a)

The result, the cause and the fix are in `cartalith-native/docs/STATUS.md` ("Shore-wall staircase"). BEFORE is
`origin/main` at `73caec05` (rules v9); AFTER is this change (rules v10). Every run is the app's rules
(`params::defaults`, so `civ.bank_sites` and `urban_parallel_streets` on); the owner's world uses the owner's own list.

| File | What it is |
|---|---|
| `frames/viewer_483920_<id>_x<z>_<before/after>.png`, `frames/sheet_<id>.png`, `frames/log_*.txt` | City Viewer frames of the shell's world (seed 483920 at 384 x 288, made as `EngineBridge.generate` makes it), towns #16 (PS-6's staircase), #5 and #4, at the opening frame (x1), x4 and x16 centred on the wall vertex nearest the town's drawn water; `_shorewall_probe.gd` (scratch, `scratch_code/`), windowed under `C:/cw/.win_lock` with an owner file, scratch APPDATA and `CARTALITH_CONFIG_PATH`; `RESULT: PASS` both runs (each frame non-blank). Sheets: BEFORE left, AFTER right, x1 / x4 / x16 top to bottom. The zoomed frames centre on each build's own ring, so #4's before and after crops differ in place. |
| `plots/<seed>_<id>.png` | `town_debug_json` plots (`plot_town.py`, `sheet.py`) of six census towns, BEFORE left, AFTER right: the wall orange, the City Viewer's shore magenta (`drawn_town_shore`), the town's raster where the map draws land pale blue. `483920_32` is the 2 048 x 1 536 world, `532187_1` the owner's. |
| `metric_table.txt` | `shore_metric.py --view` on the ten shore-walled towns of the six worlds (towns 0-39 dumped at 2 m, those with a wall within 30 m of open water), BEFORE / AFTER: stair steps, turns, the shore stretch's distance and its parallel deviation. Definitions in the script's header. |
| `gates/` | `_towncensus_probe.gd --rows` and `_roadattach_probe.gd` on Ruling HZ's six worlds, BEFORE and AFTER (`tc.sh`); `gates_table.txt` (`gates.py`), `fate.txt` (`fate.py`, crossings). |
| `cs0/` | The CS-0 probe and `cs0_hazard_census` on 483920 at 2 048 x 1 311, BEFORE and AFTER (`cs0.sh`): Ruling HS's setback classes and refusals. |
| `shoreport.txt` | `_shoreport_probe.gd`: the Rust port of the viewer's shore (`drawn_town_shore`) against `urban_shore.gd`'s own smoothing of the same layouts' `water_mask_runs`, three towns: largest distance 0.12 mm. |
| `mutants_result.txt`, `measured_result.txt` | 20 unit mutants (`mutants.py`, all killed) and 3 measured ones (`measured.py`, 246371 #2 at 384 x 288 dumped per mutant: 2 killed, D2 not reached). Exact literal replace, restored in `finally`, hash checked. |
| `baselines.txt`, `workspace_test.txt` | The 12 ignored `fh_r2_baseline` / `g1_baseline` tests, and `cargo test --workspace --no-fail-fast` on the final tree after the last rebase. |
| `scratch_code/` | Every runner named above, as text. |

A project copy made from a fresh worktree needs the owner's `*.import` files and `.godot` folder (`MISTAKES.md`); every
copy here had them (`fonts/*.ttf.import` present, the frames draw text).
