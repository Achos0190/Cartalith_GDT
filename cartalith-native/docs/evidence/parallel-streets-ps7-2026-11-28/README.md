# PS-7: the two crossings fixed, parallel streets on for new worlds (2026-11-28, owner Ruling IB)

The result, the causes, the fixes and the bars are in `PARALLEL_STREETS_SCOPE.md` section 20 and
`cartalith-native/docs/STATUS.md` ("Parallel streets PS-7"). "Off" and "on" are `urban_parallel_streets`; every other
rule is the app's (`params::defaults`). Since this change turns the switch on in `params::defaults`, every "off" run sets
it off explicitly (`--params` a file holding `urban_parallel_streets: false`; the owner's list already says `false` and
the "on" file appends `true`). AFTER is this build; PS-6's evidence (`../parallel-streets-ps6-2026-11-28/`) is BEFORE
for the censuses, and its switch-off rows are identical to these.

| File | What it is |
|---|---|
| `plots/483920_19_*.png`, `plots/483920_30_*.png`, `*_sheet.png` | `plot_town.py` over `--dump` of the two towns: switch off, on BEFORE, on AFTER (sheets left to right; #19's cropped to the market and the bridge). BEFORE is this build with the three changes reverted together (`scratch_code/before.py.txt`), which reproduces PS-6's two failures: #19 no bridge, #30 refused. |
| `town_census/towncensus_{off,on}_{384,2048,owner}.txt`, `gates.txt`, `fate.txt` | `_towncensus_probe.gd --rows` on Ruling HZ's six worlds (`scratch_code/tc.sh.txt`): 483920, 912345, 246371, 83744 at 384 x 288; 483920 at 2 048 x 1 536; the owner's 532187 at 2 048 x 1 311 (`--cell 1478,1159`). Every run exits 0. `fate.txt`: crossings lost 0 / 0 / 0, gained 5 / 5 / 6. |
| `road_attach/` | `_roadattach_probe.gd` on the same worlds, off and on. Every run exits 0; over 4 px 0 everywhere. |
| `cs0/cs0_{off,on}.txt` | `cs0_hazard_census` over the CS-0 probe's dump of 483920 at 2 048 x 1 311 (`scratch_code/cs0.sh.txt`): with the switch on, coast set back without a reason 3, guard refusals 0 (PS-6: 4 and 1). |
| `census/` | The scope's census (`parallel_streets_audit`, `both_banks_audit`, `stretch_water_audit`, at 384 x 288 and 2 048 x 1 311; `scratch_code/cen.sh.txt`): aggregates and `table.txt`, one row of PS-2's bars per variant (`[off]`, `[proto]` = on). |
| `frames/combined.png`, `frames/contact_<seed>.png`, `frames/log_<seed>.txt` | City Viewer, the shell's world at 384 x 288, windowed under `C:/cw/.win_lock` (owner file written at once, released after Godot exited) with a scratch APPDATA and `CARTALITH_CONFIG_PATH` (`scratch_code/run_frames.py.txt`, probe `scratch_code/_ps7_probe.gd.txt`, `--parallel 3`): first the app's default, which the probe asserts is on, then the switch turned off live. Sheets: switch off, on by default, at the opening frame, then both at x4 (market-centred). `combined.png` re-shoots PS-6's PS-7 sheet. |
| `mutants_result.txt`, `measured_result.txt` | 10 unit mutants (`scratch_code/mutants.py.txt`) and 3 measured mutants (`scratch_code/measured.py.txt`: DLL rebuilt, the two towns dumped). All killed. |
| `baselines.txt`, `workspace_test.txt` | The 12 ignored `fh_r2_baseline` / `g1_baseline` tests and `cargo test --workspace --no-fail-fast` on the final tree after the last rebase. |
| `scratch_code/` | The runners named above, plus `dump.sh.txt` (one traced town dump), `gates.py.txt`, `fate.py.txt`, `cmp.py.txt`, `plot_town.py.txt`. The `PS7_TRACE` instrumentation that found the causes was removed before commit. |

A project copy made from a fresh worktree needs the owner's `*.import` files and `.godot` folder copied in (`MISTAKES.md`):
the first frames run of this lane missed `fonts/*.ttf.import`, drew only pins, and was discarded and re-shot.
