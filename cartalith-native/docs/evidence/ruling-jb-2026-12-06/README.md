# Ruling JB: the town census follow-ups (2026-12-06)

`cartalith-native/docs/STATUS.md` ("Ruling JB: the town census follow-ups") has the summary. Everything here ran from a
project copy with its own `config/name` (`census/setup.sh`: the worktree's `godot-project`, the owner's untracked
`*.import` files and `.godot`, the debug `cartalith_godot.dll` of the tree under test), a scratch `APPDATA` and
`CARTALITH_CONFIG_PATH`. The user folder is written `<user>`.

## The census, the switch forced off against on in one build (`census/`)

`census/census.sh OUT off|on`: `_towncensus_probe.gd` with `urban_water_edges: false` (`off_edges.txt`; the owner's
532187 takes his parameter file plus that key) and with the app's defaults. Worlds: 483920 and 83744 at 384 (`c384a`),
912345 and 246371 at 384 (`c384b`), 483920 at 2 048 x 1 536 (`c2048`), the owner's 532187 at 2 048 x 1 311 (`cowner`),
912345 and 483920 at 2 048 x 1 311 (`c1311`). `off_*.txt` / `on_*.txt` are the `TOWN` lines (the census's own `off`/`on`
inside each file is `civ.bank_sites`). The street tolerance (Q1) is a census bar, so it is in both arms.

Towns that move (every other `TOWN on` row is byte for byte the same in both arms): 912345 #7 at 384 (a 1 955 m ferry,
its far landing 0 m inside the drawn river; none before), 912345 #10 at 2 048 x 1 311 (no wall run over the drawn sea;
`SEA w 1` before), 912345 #200 at 2 048 x 1 311 (laid on its islet, 14 % of its 400 housed; "NO RIVER", nothing laid,
before) and 483920 #10 at 2 048 x 1 311 (its wall split the same way; 811 -> 784 buildings, housed 160 -> 156 %).

## Plots (`plots/`)

`town_debug_json` dumps (`--dump`) plotted with `docs/evidence/town-on-bank-hn-2026-11-23/plot_town.py`, switch on:
#7 (the ferry is not in the dump's details; the census row carries it), #200 (the islet plan, market at the box centre),
#10 (the wall crosses the river on land at the shore and follows the coast).

## Frames (`frames/`)

`run_frames.py` drives `tools/town_bank_drive.gd` in the real shell (desktop 1600 x 900, `C:/cw/.win_lock` held only
while the window was open) once with `urban_water_edges: false` and once with `true` (`HM_PARAMS`). `sheet_912345_<n>.png`
(opened): map x4, x16 and the City Viewer, switch off above, on below. #7: the City Viewer gains the dashed ferry line out
over the river. #200: no City Viewer town before, the islet hamlet after (the map pin stands on the mainland shore by
the marker rule, unchanged). #10 sits at the map's west edge (cell x 10), so its map crops show the side panel in both
arms; its City Viewer shows the wall crossing the river on land and following the shore. The drive's "a press at #10's
drawn point finds it" is red in both arms (the same edge), and before, #200 has no layout (two more reds).

## Mutants (`mutants/`)

`unit_mutants.py`: 13 named literal mutants, each graded by its unit test against a green control: all killed.
`census_mutants.py`: 4 graded by the census on 912345 (a DLL per mutant): C1 (street tolerance 0 m) and C3 (no sea split
from `generate`) turn the census red; C2 (no far-edge strokes from `generate`) removes #7's ferry and C4 (the islet's
market rules not withheld) moves #200's market 0.68 x 1.12 cells onto the mainland (rows differ from the control).

## The rivertown curve (`rivertown/`)

`_rivertown_probe.gd --quick` at 384 (desktop) ONE CURVE: 177 of 193 at `c2579124` (the parent of GF-9), 173 of 193 at
`7b091d22` (GF-9: karst and carve on for new worlds), 173 of 194 on `main` at `b496d94b`. GF-9 moved it: it changes the
terrain of every new world, so the rivers and the towns beside them; no town rule moved. `rivertown.py` is the runner.
