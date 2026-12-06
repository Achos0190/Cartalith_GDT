# Ruling JD: B-FK1 counts the river port where the sea is across the river; moved ports go to the drawn river edge (2026-12-06)

The write-up is `COASTAL_SETBACK_RESEARCH.md` section 9.12; the status is `cartalith-native/docs/STATUS.md` ("Ruling JD").
Everything ran from a project copy (`C:/cw/jd/root`) with its own `config/name`, a scratch `APPDATA` and
`CARTALITH_CONFIG_PATH`, against the debug `cartalith_godot.dll` of this build. Arms: `ron` (Ruling JA's build, `main` at
`53cfd021`: its dumps from `docs/evidence/coastal-setback-ja-2026-12-06/`'s run, not re-made), `on` (this build, the app's
defaults) and `pnmoff` (this build with `urban_port_near_market` forced off, `pnmoff.txt`). Ruling JD item 2 rides the
existing `urban_port_near_market` switch, so "forced off" also takes away Ruling JA item 2; JD's own effect is `on`
against `ron`.

| File | What it is |
|---|---|
| `dumps.sh` | The headless `cs0_probe.gd` dumps (seed 483920 and the owner's 532187 at 2 048 x 1 311 and 384 x 288) per arm. Every run exited 0. The dumps are not kept. |
| `compare_jd.py`, `compare_jd.txt` | Per world: the towns `on` changes against `ron` (all of them also differ from `pnmoff`, so all are the switch's), housed p10 in the three arms, and per changed town its quay: samples (every 4 m) on drawn or raster water, quay streets laid, market to quay, buildings, housing, market moved. |
| `cs0.sh`, `cs0/` | `town_river_census::cs0_hazard_census` over the 2 048 dumps of the three arms: B-FK1 as before (`B-FK1 restated, over 54 m`) and with Ruling JD item 1 (`JD B-FK1 ...`, the towns it counts named with their river port's gap to drawn water). Whole outputs. |
| `gates.sh`, `gates/` | `_towncensus_probe.gd` on this build: seed 483920 at 2 048 x 1 536 and the owner's world, `urban_port_near_market` forced off (`census_*_off.txt`) and the app's defaults (`census_*_on.txt`). All four exit 0. |
| `plot_*.png` | Towns drawn from the dumps by `plot_arms.py` (in `coastal-setback-ja-2026-12-06/`), `ron` left, `on` right: seed 483920 #4, #28, #52 at 2 048; the owner's #6 at 2 048; seed 483920 #190 and #50 at 384. **Plots, not frames.** Opened and looked at. |
| `frames.sh`, `run_frames.py`, `frames/` | `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900; `C:/cw/.win_lock` held with an owner file only while the window was open) on seed 483920 #4 at 2 048 x 1 311, `pnmoff` then `on`: the City Viewer at x1 and x4 and the map at x4 and x16. Both runs `RESULT PASS (0 failed)`, no `SCRIPT ERROR`. Opened: with `on` #4's quay, back street and piers stand on the drawn river's bank below the town; with `pnmoff` the hamlet has no port works (its reference port is 996 m off). The map at x4 and x16 draws the marker, not the plan, so the two arms match there. |
| `mutants_jd.py`, `mutants_jd_result.txt` | 12 named literal mutants (the cover test, the walk across the strokes, the width cap, the quay's 4 m margin and raster walk, the raster reach, the market-bank test, the call site, the strokes not passed, the rules version, the census's river test and walk length), run with `coastal-setback-ja-2026-12-06/mutants.py` (target directory changed) after a green control of each test command; all killed. |
| `pnmoff.txt` | The `key: value` override of the forced-off arm. |
