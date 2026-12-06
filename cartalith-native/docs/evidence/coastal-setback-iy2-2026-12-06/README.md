# Ruling IY item 2: a box with any sea is coastal to the setback rule, and the 600 m cap (2026-12-06)

The tables are in `COASTAL_SETBACK_RESEARCH.md` section 9.9 and `cartalith-native/docs/STATUS.md` ("Ruling IY item 2").
Everything here was run from a project copy with its own `config/name`, a scratch `APPDATA` and
`CARTALITH_CONFIG_PATH`, against the debug `cartalith_godot.dll` built from this commit's tree (base `main` at
`8e3e1274`). The scripts' user folder is written `<user>`.

## The cap, measured before the rule was fixed

The measurement build carried two hooks in `cartalith_civ::setback::setback_ctx`, **removed before the commit**:
`IZ_TRACE` printed one `IZTRACE` line per town box holding sea under the harbour badge's 2 % (its sea cells and the
distance from the box centre to the nearest sea), and `IZ_VARIANT` chose the rule: `A` every such box is coastal;
`C` coastal where below-sea-level raster sea is within 600 m of the centre; unset (arm `B`, what was built) coastal
where the raster's sea as the rule reads it is within 600 m. B and C gave the same layouts.

| File | What it is |
|---|---|
| `measure.sh`, `measure_status.txt` | The headless `cs0_probe.gd` dumps (`docs/evidence/coastal-setback-cs0-2026-11-23/`): seed 483920 and the owner's 532187 at 2 048 x 1 311 with the switch off and under A, C and B, and at 384 x 288 off and B. Every run exited 0. |
| `sliver_trace_483920_2048.txt`, `sliver_trace_483920_2048x1536.txt` | The trace lines, one per sliver box (10 and 6; a town laid out more than once prints the same line again, removed by `sort -u`; at 2 048 x 1 536 the census lays each town with `civ.bank_sites` off and on, so a box appears with each raster). The owner's world and both 384 worlds printed none. |
| `cap_table.py`, `cap_*.txt` | Per sliver town: its box, its sea, the distance, and what each arm does (housing, how far the market moves, the record, the guard, the landing). Its last lines count the layouts that differ from the switch off, per arm. |
| `plot_arms.py`, `plot_past_cap_A.png`, `plot_89_within_cap.png` | The towns drawn from the dumps' own data (the map's drawn water lattice, streets, houses, the market in red, the box centre in blue), the switch off beside the arm. **Plots, not frames of the app.** Opened and looked at. |
| `gates.sh`, `gates/census_*.txt`, `gates/status.txt` | `_towncensus_probe.gd`: seed 483920 at 2 048 x 1 536 off, A and B, and the owner's world off and on. Off and B are the same line for line apart from timings; all exit 1 for reds that are `main`'s and the same with the switch off. The per-town timing warnings are left out. |
| `cs0/cs0_*.txt` | `town_river_census::cs0_hazard_census` (`#[ignore]`d, dev profile) over the off and B dumps: B-FK1, the towns set back without a reason, the landings. |

## The build

| File | What it is |
|---|---|
| `final.sh`, `final_compare.txt` | The final build (no hooks): seed 483920 at 2 048 x 1 311 dumped with the switch on and off; every town row compared with the measurement's B and off arms. |
| `run_frames.py`, `frames_*.log`, `frames_89.png` | `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900; `C:/cw/.win_lock` held with an owner file only while the window was open) on hamlet #89 (cell 1316, 311), the world made by `generate_sized` through `HM_PARAMS` with the switch off and on: the map at x4 and x16 and the City Viewer. The sheet was opened and looked at: off, a harbour quarter at the shore and a few houses 540 m inland; on, the hamlet round a market square at that harbour; the map's marker stands at the same point in both. Each run prints one `FAIL`, the drive's own positive control for Ruling HM ("at least one framed town is laid round the drawn edge"): #89 is not a river town, and the line is the same with the switch off. |
| `mutants.py`, `mutants_iy2.py`, `mutants_iy2_result.txt` | 20 named literal mutants (the cap's test and its comparison, the centre cell, the switch's path from `WorldParams` to the raster, the box's own count, the record, the rules version, the defaults, the load rule and `NOT_OFFERED`) against the unit tests: all killed, after a green control of each test command. |
| `workspace_test.txt` | `cargo test --workspace --no-fail-fast -j 4` on the final tree after the rebase. |
