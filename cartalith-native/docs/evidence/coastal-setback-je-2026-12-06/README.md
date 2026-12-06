# Ruling JE: quays at the drawn edge where the drawn river is narrower; junction ports on the market's bank (2026-12-06)

The write-up is `COASTAL_SETBACK_RESEARCH.md` section 9.13; the status is `cartalith-native/docs/STATUS.md` ("Ruling JE").
Everything ran from a project copy (`C:/cw/je/root`) with a scratch `APPDATA` and `CARTALITH_CONFIG_PATH`, against the
debug `cartalith_godot.dll` of this build. Arms: `base` (`main` at `b26de651`, before JE), `on` (this build, the app's
defaults) and `pnmoff` (this build with `urban_port_near_market` forced off, `pnmoff.txt`). Ruling JE rides the existing
switch, so "forced off" also takes away Rulings JA item 2 and JD item 2; JE's own effect is `on` against `base`.

| File | What it is |
|---|---|
| `dumps.sh` | The headless `cs0_probe.gd` dumps (seed 483920 and the owner's 532187 at 2 048 x 1 311 and 384 x 288) per arm. Every run exited 0. The dumps are not kept. |
| `compare_jd.py`, `compare_je.txt` | Per world: the towns `on` changes against `base`, whether each also differs from `pnmoff` (attribution), housed p10 in the three arms. |
| `je_table.py`, `je_table.txt` | Per changed town: equal to the switch-off layout or not (the housing guard), quay streets, the quay's gap to the dump's drawn water (every 4 m of quay line and piers), housed, buildings. |
| `cs0.sh`, `cs0/` | `town_river_census::cs0_hazard_census` over the 2 048 dumps of the three arms: B-FK1 as restated and with Ruling JD's count. |
| `gates.sh`, `gates/` | `_towncensus_probe.gd`: seed 483920 at 2 048 x 1 536 and the owner's world, the switch forced off and the app's defaults. All four exit 0. |
| `plot_zoom.py`, `plot_*.png` | Towns drawn from the dumps, `base` left, `on` right (dark blue: the map's drawn water; light blue: the town's own raster water; red: the quay line and piers; magenta: quay-class streets). The owner's #5; seed 483920's #31, #82, #216; the owner's #4 (quay streets lost) and #11 (reverted by the housing guard). **Plots, not frames.** Opened and looked at. |
| `frames.sh`, `run_frames.py`, `frames/` | `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900; `C:/cw/.win_lock` held only while the window was open): the owner's #5 and seed 483920's #31, #82, #216 at 2 048 x 1 311, `pnmoff` then `on`: the City Viewer at x1 and x4 and the map at x4 and x16 (`frames/<arm>_desktop_t<town>_on_*.png`, the drive's after state, and each run's log). All four runs exit 0 with no `SCRIPT ERROR`; each reads `RESULT FAIL` on the drive's Ruling HM marker checks (#31's press and its marker-and-market bank, #82's and #5's marker-and-market bank), the same in both arms; JE is inert with the switch off, so those four are not JE's. Opened: with `on`, #31's, #82's and #216's piers stand at their own bank by the market; #5's quay and lane stand inside the river the City Viewer draws at the town's 385 m line (with `pnmoff` its quay ran along that river's edge); the map at x4 and x16 draws the marker, not the plan, and matches between arms. |
| `mutants.py`, `mutants_je.py`, `mutants_je_result.txt` | 26 named literal mutants, each against a green control: all killed. |
| `pnmoff.txt` | The `key: value` override of the forced-off arm. |
