# A confluence town binds to the river it stands beside (2026-12-07)

`cartalith-native/docs/STATUS.md` ("A confluence town binds to the river it stands beside") has the summary. Every run
used a project copy with its own `config/name` and a scratch `APPDATA`, `LOCALAPPDATA`, `USERPROFILE` and
`CARTALITH_CONFIG_PATH` under `C:/cw/rbw/`; the owner's world is regenerated from his parameter list
(`C:/cw/owner_repro/seed532187_params.txt`) by the engine call, never read from his saves.

## The trace (the owner's 532187 #4 at 384 x 288)

- `plots/532187_384_4_off.png` (`plot.py`, the census dump's drawn-water lattice, `3` = the map's river stroke): the
  town stands at the end of a tributary (drawn run 202, from the north) where it meets the trunk (run 221, north-east
  to west). Both are drawn 0.78 cells (about 1 633 m at 2 083 m a cell) wide near the junction. The host stood the box
  centre 890 m off the trunk's centreline (`bank_site::origin_point`, `river_m`); the layout bound the tributary, 935 m
  away, because Ruling HN's junction rule in `urban_adapter::drawn_stretch` takes the run with the wider mean drawn
  width through the box, and the trunk's run also carries its narrower north-east branch (0.68 to 0.78 cells).
- Bound to the tributary, the trunk is stamped as other water, the river port and quay are laid on the tributary
  inside the trunk's drawn water (the port at (1 188, 520), its quay at x about 2 011), and `grow` refused every
  candidate near them as wet (instrumented, not committed: 1 548 illegal candidates, 1 street made); the two primaries
  are single 1.9 km segments, so no tap lands within the growth front (195 to 513 m) of the market. 5 buildings,
  housed 26 of 2 564. The 1 641 m `river_w` is the map's drawn width, not a lake read as a river.
- With the switch on (the run whose centreline runs nearest the box centre first) the town binds the trunk:
  `plots/532187_384_4_on.png`, 836 buildings, housed 3 952.

## The census (`census_runs.sh`, `compare.py`)

`dump.sh ARM SEED GW GH [PARAMS]` runs `cs0_probe.gd` (Ruling JA's, copied here) headless. Arms: `base` = the switch
off, `near` = on. The arms were made with an experiment build that read the rule from an environment variable; the
committed build reproduces both arms town for town on the owner's world at 384 (`final` = app defaults against `near`,
`final_off` = `urban_junction_nearest: false` against `base`: 0 of 34 towns differ either way). `census/compare_off_on.txt`
lists every town whose layout moved, with housed before and after and the bound river's width.

| World | Towns | Moved | Housed off | Housed on | p10 off / on | Better / worse |
|---|---|---|---|---|---|---|
| 532187 (owner) 384 x 288 | 34 | 8 | 92.3 % | 96.6 % | 98.8 / 98.8 % | 1 / 1 |
| 532187 (owner) 2 048 x 1 311 | 43 | 5 | 95.3 % | 95.3 % | 98.4 / 98.4 % | 0 / 0 |
| 483920 384 x 288 | 236 | 24 | 98.4 % | 98.4 % | 98.8 / 98.8 % | 4 / 1 |
| 483920 2 048 x 1 311 | 246 | 12 | 93.9 % | 93.9 % | 100 / 100 % | 0 / 1 |

Housed is the sum of `min(housed, target)` over the sum of targets. In every moved town the bound river is now the one
the host measured `river_m` to (box centre to bound centreline equals the host's `river_m` to 0.1 m; checked on the
four towns below). Towns housed less with the switch on: 483920 #97 at 384 (a village in the wedge of a confluence,
260 -> 156 of 400; `plots/483920_384_97_*`), the owner's #20 at 384 (640 -> 582 of 640; `plots/532187_384_20_*`) and
483920 #31 at 2 048 (400 -> 390 of 400). Not addressed here.

## Unit test and mutants

`urban_adapter::tests::at_a_junction_the_switch_binds_the_run_nearest_the_town`. `mutants.py` (exact literals, restored
in a `finally`, graded against a green control): the nearest key ignored, the switch not passed to the bind, the
farther run first: all killed (`mutants_result.txt`).

## The City Viewer frames (`frames/`, opened)

`cartalith-native/godot-project/tools/junction_drive.gd` through `tools/fennara_drive.py --shell desktop` (1 600 x 900,
the real shell, `C:/cw/.win_lock` held only while the window was open): the owner's world made by the engine call,
`urban_junction_nearest` set live off then on with `param_set`, #4 opened in the City Viewer at x1 and x4. `drive.log`:
off 5 buildings / housed 26, on 836 / 3 952; 81 342 sampled pixels of the x1 frame differ. Off: four houses round an
empty square. On: a walled town on the trunk's bank with its quays.
