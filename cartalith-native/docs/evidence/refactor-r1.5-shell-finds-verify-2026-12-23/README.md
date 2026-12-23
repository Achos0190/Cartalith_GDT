# `r1.5-shell-finds`: independent check of its five steps (2026-12-23)

Branch `r1.5-shell-finds` (`f190d49a9`), checked on `r1.5-shell-finds-verify`, not pushed. Nothing of the lane was changed. **It starts from `4277df83a`, not from `1f47f6cdf`**;
it merges into that one without a conflict (`git merge-tree`), but the merged tree was not run here.

| Step | Commit | Verdict |
|---|---|---|
| FX-16c, a right click offers no undrawn way | `1612e7b18` | **MERGE** |
| FX-16d, province lines | `fe2a4cff5` | **MERGE** |
| FX-16e, a colour drag redraws the pins only | `66816c2d9` | **MERGE on its behaviour. The gate prints FAIL: the owner's word on the rule below comes first** |
| FX-17b, a picture survives a close during a generation | `41cd556bd` | **MERGE** |
| G1, picked journey stops | `1c53e777e` | **MERGE** |

No fault was found in the five steps.

## 1. The red gate: three pixels, 1 of 255

**PROVEN HARMLESS, and the builder's explanation is wrong.** It is not the glyph store.

| What was run (phone form, each run a new process) | Relations page, column 930 |
|---|---|
| old tree, 8 runs, 3 of them with other text drawn first | old value, every time |
| branch, 5 runs, 1 with other text drawn first | new value, every time |
| **branch with an unused variable added to `map_overlay.gd`** (4 runs: once the variable alone, three times with a function nobody calls) | **old value, every time.** All of FX-16e's code runs in it |
| branch with only a comment added | new value |
| old tree with an inert edit of `dcc_shell.gd` (variable and function; function alone) or `map_overlay.gd` (both; comment) | old value |
| old tree, unchanged, through two other folder names, one with the inert edit too | old value |

So with FX-16e whole and at work the frame is the old one, to the byte outside the masks, and what tips it is a line that does nothing.

**The FX-08c lane's control did not reproduce here:** its edit of the base's `dcc_shell.gd` changed nothing in my copy. Its log agrees with the conclusion all the same: there the *base*, this same commit, shows the
**new** value and the edit brings the old one. One source, two copies, two values.

**The old tree does it to itself.** Between two of my runs of the old tree with not one shell file changed, only the probe's own script (`base_c1`, `base_ag`), ten other hub frames
differ, by 5 to 13 pixels each, all by 1 of 255, in single pixel columns at letter edges. The FX-08b lane saw the same between two runs of its base.

**What it is not** (the same in both trees at that moment, `logs/`): the letter ("A" of "NEUTRAL"), its place in the atlas, its own pixels there, the whole atlas page (one hash), the exact
floats of its label and of all 15 parents, its box. Moving the letter to another place in the atlas does not change the value. Within one process it never changes, also after the whole map is drawn anew and with up to 256
more things drawn beneath. File size alone is not it (a comment does nothing), nor the path's length. **So it is settled once when the process starts, by what the scripts compile to. I cannot name the mechanism.**

**Proposed rule for the owner** (nothing was changed or re-baselined): a frame whose only differences are **1 of 255, in at most 24 pixels, each run of them one pixel wide**, is printed as `ROUNDING` with its spots and
does not fail; everything else fails as today. The most seen is 13 pixels. It must come with two controls that still fail: a wash one step of 255 lighter, and one letter two steps off. Until then the gate stays red, for this step and for FX-08c.

## 2. FX-16e

Only the pins take a faction's colour in the map: `_faction_color` has one reader; conflicts, campaigns and the 3D view's marks have fixed inks; roads, labels, borders, town plans and province lines have their own.
Every place that reads a faction colour in the shell was listed: the others are the hub, the dock's page, the Label manager's chips, the Place editor's charts, and none of them is drawn by the overlay.

The frame after a tick against the frame after a full redraw, pixel by pixel: fit view; every civil layer on; Political control; release; Cancel; Reset; ghosts and new places marked; two zooms closer over town
plans; pins off during the drag and on after; a pin treatment; back from the 3D view. **All equal.** The 3D view shows no faction colour, before or after.

A tick in the very frame of a zoom or a pan: three seconds later 8 of 8 are right in both trees, every layer built for the view (`movetick`). My first form (`drag`) looked half a second later: the zoom was off a full
redraw in both trees, the pan only in the branch (3 463 pixels). The old tick drew every layer at once; the new one builds the pins at once and leaves the others to the background, as after any zoom without a colour
change. A passing difference, only when a colour tick and a move of the map fall in one frame.
There is no undo of a colour in the app, as the earlier step says; Cancel and Reset are the way back.

## 3. FX-16c

- The engine's nearest way at 400 points is the same in both trees, ties included.
- A pick's row says of each way what the map's own row says, for generated and hand-drawn ways of every type and sea lanes; nearest first.
- **Judged by pixels:** each way switch in turn (all on, sea lanes off, two types off, the zoom rule), every way offered at the middle of a way has ink on the map: 109 of 109. Close in, over a grid of 4 758 spots of the screen, 3 902 of 3 902.
  With pins, names and town plans on, a few spots lie under one of them (6 and 5), which is no fault: the road is drawn there.
- Callers of the removed `way_pick`, also as text: none left in code, probes, lists or the assistant's catalogue; one old mention in `STATUS.md`. The journey planner never used it.

## 4. FX-16d

After each of eleven actions the lines and washes against those of a full refresh: a border stroke, Recompute, a place moved, a recorded year and back, the last faction removed, Coastline off and on, Clear territory, Auto-populate. **24 of 24
here, on a world whose borders follow the terrain and on one with straight borders (the raster line, which the builder had not compared).** Old tree: 9 red. The timeline pays the extra 12.5 ms only when it crosses a recorded year.

## 5. FX-17b

Two processes each, the question on the screen and pressed: closed during a kept generation; the question cancelled and the generation ending by itself; a generation that fails under the close; a close during a save (the picture
is there and the project file opens whole); a first generation. **The picture is back in all.** Old tree: lost in the two tried.

## 6. G1

With stops at both ends of the map and in columns 0 and 255: two failed runs and a good one, "Center landmasses", Undo, save, Generate, open. All kept, turned with the map, named again; another project clears them. Old tree: 5 red.

## Mutants

Own ones, `tools/mut5.py`, literal, on the branch's copy, each file compared after it was put back.

| Mutant | Builder's probe | My leg |
|---|---|---|
| `c_zoom_rule_forgotten`, `c_sea_switch_ignored` | caught (11, 1 red) | |
| `d_raster_not_read`: the raster line is not read again | **survives** `_factioncolour` | caught by its premise only |
| `d_coast_asked_wrong`: the raster ignores the Coastline switch | **survives** `_factioncolour` | caught (`prov`) |
| `e_names_layer_built_instead`, `e_same_count_is_no_change` | caught (2, 11 red) | |
| `b_flag_down_before_the_wait` | caught | |
| `s_turn_mark_outlives_the_turn`: after a turn the next project keeps the old stops | **survives** `_regenflow` | caught (`stops`) |
| `s_only_x_kept` | caught | caught |

Three holes in the lane's probes, no fault in the app: a world with straight borders in `_factioncolour_probe`, and another project opened after a turn in `_regenflow_probe`.

## Full suite

Once, on this branch: **7 715 passed, 0 failed**, 249 ignored, 88 binaries, doctests 1 passed (`logs/suite5.txt`).

## Not run

The tablet and phone forms of my own legs (the builder's probes have them; the hub runs above are the phone), the merged tree with `1f47f6cdf`, a popped-out hub window (the same signal; read, not run), the overlay colour adjustments, a device, GT-world and GT-bench (no generation code changed), any timing.
No image was opened.

## How to run

`tools/fh.py`, `inert.py`, `fhcmp.py`, `mkfh.py` (the hub runs), `sf.py` with `_s3v_sf.gd`, `ex.py` with `_s3v_ex.gd`, on the copies `C:/cw/shf_run/fix` (branch) and `C:/cw/s3v_run` (`4277df83a`).
