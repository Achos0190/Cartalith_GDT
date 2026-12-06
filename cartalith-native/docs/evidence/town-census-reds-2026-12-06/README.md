# The town census reds on `main`, and `urban_water_cuts` (2026-12-06)

`cartalith-native/docs/STATUS.md` ("Town census reds: `urban_water_cuts`") has the summary; `OUTSTANDING_WORK.md`
(Towns, and "Owner questions still owed") has what is left. Everything here was run from a project copy with its own
`config/name`, a scratch `APPDATA` and `CARTALITH_CONFIG_PATH` (`census/setup.sh`: the worktree's `godot-project`,
the owner's untracked `*.import` files and `.godot`, the debug `cartalith_godot.dll` of the tree under test). The
scripts' user folder is written `<user>`.

## The census, both arms in one build (`census/`)

`census/final.sh` on the tree rebased onto `main` at `9bc11de7` (Ruling JA): `_towncensus_probe.gd` with
`urban_water_cuts: false` (`census_off.sh`, a `--params` file of that one key; the owner's world takes his parameter
file plus that key) and with the app's defaults (`census.sh`). `off_*.txt` and `on_*.txt` are the `TOWN` lines of each
run; `status_*.txt` the exit codes. The worlds: 483920 at 2 048 x 1 536 (`c2048`), 483920 and 83744 at 384 (`c384a`),
912345 and 246371 at 384 (`c384b`), the owner's 532187 at 2 048 x 1 311 (`cowner`), and 912345 and 483920 at
2 048 x 1 311 (`c1311`, the Ruling GB worlds).

Before the rebase the same two arms were run on `main` at `49b7e025`: the switch-off arm's `TOWN` lines were byte
for byte those of `main`'s own DLL on all four census runs (the control that the switch off is `main`).

## How each red was traced (`plots/`)

`census/dump.sh` writes `town_debug_json` for named towns (`--dump`) and plots each with
`docs/evidence/town-on-bank-hn-2026-11-23/plot_town.py` (blue: drawn river at its ground width; navy: sea; pale
blue: the town's own water where the map draws land; orange: wall; cyan: water gate; red: market). The plots are of
`main` at `49b7e025` (the `_off`/`_on` suffix is `civ.bank_sites`), except `town_912345_200_*` and `town_912345_10_on`,
which are of this build with `urban_water_cuts` on (the reds it does not touch).

- `town_483920_0_*`, `town_83744_6_*`: a confluence; with `civ.bank_sites` on the market's piece of the plan is cut
  off by the second river and the reference's prune keeps the largest piece only, so the wall stands round an empty
  market (cause: `cleanup::remove_water_crossings_keeping` with no keep, called from `generate`).
- `town_483920_7_on`, `town_483920_17_on`, `town_532187_35_on`: wall runs over the drawn river with no water gate
  within 15 m (the town knows one river line; the map draws a second river or a wider bend).
- `town_532187_26_*`, `town_912345_193_on`: a hamlet's one road runs past the box edge and goes whole with its houses
  (`Site::off_box` in `sweep_wet_streets`); a bay hamlet's road over its shoreline was a "bridge", so a 4 m "ferry".
- `town_912345_116_on`: the street the census counts over the drawn river is under a metre inside the stroke's
  edge: a 1 m lattice of the box (`--dump-step 1`) finds no street sample on drawn water. Left (owner question).
- `town_912345_7_on` (384): Ruling HU leftover 2a(b) re-identified. A temporary `eprintln!` in
  `cleanup::ferry_long_bridges` (removed before the commit) printed every chain longer than the bridge limit with no
  landing pair over the four census runs: one town, box 3 491 x 3 041 m, a 2 063 m chain over a 1 791 m river, a
  near landing and no far one. Printing every census row matched that box to 912345 #7 (21, 105). Its far bank lies
  outside the town's box, where the town has no water raster. It houses 122 % of its target. Left (owner question).
- `town_912345_200_*` (2 048 x 1 311): a hamlet whose cell is on an islet of about 0.03 km2; with `civ.bank_sites`
  on its layout is refused ("NO RIVER", nothing laid); with it off it was laid on the mainland about 1 km away.
  Left (owner question).
- `town_912345_10_on` (2 048 x 1 311): a river-mouth capital whose wall runs from its river water gate straight
  across the bay; `wallhug::ring_round_water` skips a segment with a water gate within 15 m, so the sea stretch of
  that segment is never routed. Left (owner question).

## Mutants (`mutants/`)

`unit_mutants.py`: five named literal mutants against the new unit tests, each graded against a green control; all
killed (`unit_mutants.txt`). `census_mutants.py`: three mutants graded by the census itself (a DLL built per mutant
into a second scratch root): A2 (no water gate on a crossing run) turns the owner's world and 483920 at 2 048 red, G1
(the market's piece not kept) turns 483920 at 2 048 and 83744 at 384 red. **A1 survived**: routing a wall run round the
drawn river (`ring_round_water` against the strokes) changed no census line on either world, so it was taken out of
the commit; the census's `TOWN` lines with and without it were compared and are the same. These ran on `49b7e025`.

## Frames (`frames/`)

`frames/all.sh` drives `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900; `C:/cw/.win_lock` held with
an owner file only while the window was open), once with `urban_water_cuts: false` and once with `true`, both through
`HM_PARAMS` so both arms make the world by the same call. `sheet_<run>_<town>.png` is the sheet that was opened and
looked at: the map at x4 and x16 and the City Viewer, the switch off on the top row and on below. 483920 #0 (2 048):
an empty wall round the market, then a town filling the wedge. The owner's #26: a few houses, then the road with its
houses. 912345 #116, #7 and the owner's #35 draw alike in both rows. Every drive check printed `ok` on the final
runs. One earlier run, made without `HM_PARAMS` for the after arm, made another world and was discarded; its log is
not kept. These ran on `49b7e025`.
