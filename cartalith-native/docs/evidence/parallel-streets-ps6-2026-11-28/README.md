# PS-6: parallel streets integrated with the rest of the town generator (2026-11-28)

The result, the fixes and the bars are in `PARALLEL_STREETS_SCOPE.md` section 19 and `cartalith-native/docs/STATUS.md`
("Parallel streets PS-6"). BEFORE is `origin/main` at `7e4ba6e1` (PS-2 + fix E as shipped); AFTER is this build. "Off"
and "on" are `urban_parallel_streets`; every other rule is the app's (`params::defaults`).

| File | What it is |
|---|---|
| `town_census/towncensus_off_*.txt` | `_towncensus_probe.gd --rows` with the switch off (BEFORE's dll; the AFTER dll's switch-off runs were identical but for timing): `384` = 483920, 912345, 246371, 83744 at 384 x 288 (`--max-quartered 6`), `2048` = 483920 at 2 048 x 1 536 (`--max-quartered 2`), `owner` = 532187 at 2 048 x 1 311 from `C:/cw/owner_repro/seed532187_params.txt` with his town (`--cell 1478,1159 --cell-min-housed 90 --max-quartered 0`). |
| `town_census/before_fix_towncensus_on_*.txt` | The same with the switch on (`--params` a file holding `urban_parallel_streets: true`), BEFORE's dll. `384` exits 1: one quay over the drawn river (483920 #1). |
| `town_census/towncensus_on_*.txt` | The same with the switch on, AFTER. Every run exits 0. |
| `town_census/gates.txt`, `cmp.txt` | Each world's bank-sites-on summary, switch off / on (`scratch_code/gates.py.txt`, `cmp.py.txt`). |
| `town_census/fate.txt`, `fate_before_fix.txt` | Each town's crossing (bridge, ferry, none) off against on (`scratch_code/fate.py.txt`): lost 0 / 1 / 0 after, 1 / 1 / 0 before. |
| `road_attach/` | `_roadattach_probe.gd` on the same six worlds: off, on before the fix, on after. No gate fails. |
| `census/cen_base/`, `census/cen_final/`, `census/table.txt` | The scope's census (`parallel_streets_audit`, `both_banks_audit`, `stretch_water_audit`; release test binaries of BEFORE and AFTER; 384 x 288 and 2 048 x 1 311): aggregates, the towns CSVs, and one row of PS-2's bars per run (`scratch_code/table.py.txt`, `ps1_agg.py.txt`, `area.py.txt`). `[off]` = switch off, `[proto]` = on. |
| `cs0/` | `cs0_hazard_census` over `cs0_probe.gd`'s dump of 483920 at 2 048 x 1 311: `cs0_off.txt` (off, AFTER), `cs0_on.txt` (on, AFTER), `cs0_on_base.txt` (on, BEFORE): 483920 #30's guard refusal with the switch on is in both on runs. |
| `plots/` | `plot_town.py` (copied from `setback-reseek-2026-11-24/`) over `--dump`: 483920 #1 at 384 off, on before (the quay into the river) and on after; 912345 #7 at 384 off / on before (the lost ferry) and on after (water gate and far landing); 483920 #19 at 2 048 x 1 536 off / on (BEFORE; AFTER is the same: no bridge). |
| `frames/combined.png` | PS-7's sheet: market-street 483920 #0, river 912345 #19, walled 912345 #25, open-water shore 483920 #16, organic core 483920 #3, the village 483920 #9, and 483920 #8 (the first-sight change). Each row: switch off, on, at the opening frame, then the same at x4 (market-centred). |
| `frames/contact_<seed>.png`, `frames/log_<seed>.txt` | Every framed settlement (483920: 18, 912345: 9) and the probe's log (`RESULT: PASS` x2; the live toggle moved 17 of 18 and 8 of 9 layouts; the villages did not move). AFTER's dll, City Viewer, the shell's world at 384 x 288, windowed under `C:/cw/.win_lock` (owner file written at once, released after Godot exited) with a scratch APPDATA and `CARTALITH_CONFIG_PATH` (`scratch_code/run_frames.py.txt`; probe `scratch_code/_ps6_probe.gd.txt`, section 18's `_ps5_probe` unchanged). |
| `mutants.py.txt`, `mutants_result.txt` | 11 named literal mutants on what ships: 10 killed, 1 equivalent (section 19). |
| `workspace_test.txt`, `baselines.txt` | `cargo test --workspace --no-fail-fast` and the 12 ignored `fh_r2_baseline` / `g1_baseline` tests on the final tree after the last rebase. |
| `scratch_code/` | The runners: `tc.sh.txt` (one census over the six worlds), `cen.sh.txt` (one scope census), `wet_edges.py.txt` (which edge of a dump stands on the map's water), `crossings.py.txt` (edges across the river in the frame dumps), `contact.py.txt` (the sheets). |

A project copy made from a fresh worktree needs the owner's `*.import` files and `.godot` folder copied in (`MISTAKES.md`).
