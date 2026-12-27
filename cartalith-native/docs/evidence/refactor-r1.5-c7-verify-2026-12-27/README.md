# Independent check of C-7 (`volc.young_after_ice`, built and off), 2026-12-27

Branch `r1.5-c7` at `277d4b4c0`, base `383d4a526`. Checked by an agent that did not build it. No product code changed; sources compared after every wired build and mutant.

**Verdict: FAIL for the switch-on. The switch off is clean.** Two faults, both under and around young volcanoes, both in the builder's own worlds too:

1. **Volcanic islands are flattened to a plate at 1 m** (section 2). Visible. Must be fixed.
2. **K7 does not take a volcano off again where it reached the top of the world** (section 3). Heights on the volcano are off by up to 3.5 km. Must be fixed.

## 1. Switch off (measured)

GT-bench CPU, GPU and planet, GT-lod, GT-export, GT-info: equal to `../refactor-r1.5-c4-on-2026-12-26/`. GT-world: 1 925 lines, the 1 918 equal and seven new ones, `params.volc.young_after_ice` one a route. GT-coast: 90 of 90 digests
equal to `../refactor-r1.5-merge10-2026-12-23/coast_digests.txt`. GT-trace references 5 passed, fh_r2 7, g1 5. Tests of `cartalith-terrain` and `cartalith-engine`: 1 122 passed, 0 failed. Binaries built from the clean commit.

## 2. Fault 1: islands become plates (`measure/shelf.txt`, `tools/shelf.py`)

`lay_down` puts a cone on the ground smoothed over a third of its radius, and gives a cell `level + add - ground`. Where the ground under the young cone is itself a peak (an older volcano, a ridge), the smoothed level lies kilometres under it, so the young summit
ends kilometres lower than planned. If that is under the sea, `coast_hold` lifts every cell that was land at the remap to 1 m. What is left is a flat plate at 1 m beside deep sea.

| Map | Cells of young cones at exactly 1 m, off > on | Of those over 1 000 m today | Largest plate, off > on | |
|---|---|---|---|---|
| 7106 (builder's) | 12 > 650 | 548 | 1 > 271 km2 | |
| 9103 | 16 > 238 | 131 | 1 > 77 km2 | |
| 7107 (builder's) | 21 > 72 | 12 | 10 > 59 km2 | |
| 9102 | 26 > 145 | 71 | 8 > 43 km2 | |
| 9104 | 84 > 281 | 60 | 7 > 38 km2 | |
| 7108 (builder's, strongest ice) | 13 > 32 | 7 | 17 > 37 km2 | |
| 9109 | 25 > 207 | 81 | 2 > 36 km2 | the 831-year stratocone at (518,387): highest cell 3 349 m > **1 m**, no land over 100 m left |
| 7103 (builder's) | 37 > 80 | 9 | 10 > 21 km2 | |
| 9101 | 46 > 143 | 45 | 2 > 11 km2 | |
| 7101 (builder's) | 97 > 231 | 34 | 3 > 5 km2 | |

One cell traced, 9109 (519,388), metres: planned 4 582 (3 389 after an older neighbour's caldera); K7 leaves -5 302; K8 gives -43 instead of about +3 400; coast hold 1.
**Cause proved:** the same worlds with the cones laid on the bare ground (`V_BARE=1`, `measure/shelf_no_smoothing.txt`) have 7, 10, 25 and 25 such cells (7106, 9103, 9102, 9109), as today or fewer.
The fix is the builder's choice; what it has to hold: a cell that was land under a young cone must not end under the sea because of the smoothing. For instance the smoothing may fill a hollow but not lower a summit under what the bare ground would give.

The builder's README says of this "a scoria island that now ends just under the sea is held 1 m over it", "no cone lost" (judged on cones that stand alone) and, for 7106, "the pile of a younger cone on an older one is lower than their sum".

## 3. Fault 2: what K7 leaves near the top of the world (`k7error`, `ring`, `at` lines)

`take_off` works the ground out from the squeezed height. Where the land remap or the clamp of the caldera stage moved a summit, or it stands at the top, that height no longer holds the ground. Compared with the same world whose young cones were never stamped (same sea level, same top):

| Map | Cells planned over nine tenths of the top | Ground K7 leaves, off by (middle; range p10 to p90) |
|---|---|---|
| 9102 | 342 | +11 142 m; +691 to +16 029 |
| 7103 (builder's) | 160 | +3 852 m; +1 759 to +11 489 |
| 9103 | 16 | +6 297 m; +4 477 to +22 569 |
| 7106 (builder's) | 40 | +687 m; -852 to +3 189 |
| 7108 (builder's) | 52 | +3 m; 0 to +1 825 |
| 9101 | 814 | +11 m; -198 to +144 |

So part of the peak stays and is worn by the rivers and the ice (what C-7 is to prevent), and elsewhere there is a hole: 2 735 m in the middle of the 3 608-year cone of 9101, 1 764 m in the 641-year cone of 7108. Laid on the right ground the finished map differs on the cones by up to 3 534 m (9103), 3 113 m (9102), 2 953 m (9104);
by over 100 m on 45 to 56 % of the cone cells of 9102, 9103 and 7106 and on 29 % of 7103's. Away from peaks K7 is exact (0 m at half the top or lower on most maps). `CAUSAL_ORDER_DESIGN.md` §3.3 asks for a planning copy; keeping the ground without the young cones instead of working it back out would remove this.
The comment at `stages::late::stamped` ("a little too low", only with `orogen_relief` off) and `take_off`'s "What is left is the ground they were planned on" are not true there.

## 4. The rest of the switch on (measured)

15 worlds of this check (9101 to 9110 regions, hot, cold, volcanic; planets 9201 to 9203; strongest ice 9301, 9302), 8 of the builder's by name, 30 small planets for the date line.

- **Duties:** sea level, marks and impacts equal to the bit; the held-back set and its order equal to this check's own rule from the table; lava floor 0.00 m off, no soil on it, on every world. Twice on: field, rivers, rain and table equal. `land_at_remap` from the planned land: yes.
- **Dry rivers 0, towns in water 0**, off and on, everywhere. No cell lowered by K8. No cone twice.
- **Hidden cones:** 3 of 123 keep under half their planned top.
- **Rise and fall, one cell.** Late stamp itself: +34 985 m (7106), own worlds +29 425 m (9108). Finished, on cones: own +7 949 m (9102) and -7 574 m (9103); builder's -11 257 / +5 217 m reproduced (7106). Away from cones on land: +668 / -583 m (9301, strongest ice), otherwise +125 (9107) / -487 m (9103); on the sea floor +1 944 / -2 329 m (9108: another way of a trench at 30 km depth).
  Neighbours before and after: the `largest` lines. On cones the neighbours move alike; the falls end on the plates of section 2.
- **Spikes, pits, steps:** on cones fewer in total (steps over 2 000 m: 9102 428 > 138, 7106 486 > 197) but not on 9109 (24 > 64, the plates' edges: 1 m beside -3 877 m). Away from cones the counts stay within a few; new single ones with the strongest ice: a pit of 255 m at (132,305) and a step of 1 321 m at (131,301) on 9301.
- **-2 622 m on 7108, reproduced and explained:** cell (471,535), a one-cell gorge through a wall of 2 700 m. Off, the river leaves by the neighbour (471,536), at -63 m after the ice. On, the ice leaves that neighbour at +8 m, the way out is shut, the belt breach takes 1 064 m off (471,535) and the river cuts it to 7 m. The same gorge one cell over. It comes from the changed climate, not from a cone, and needs the strongest ice.
- **Rivers that climb over 50 m along their own course:** 9102 0 > 2 (298 m), 9101 9 > 13; 7106 25 > 14. Not explained.
- **Date line:** three planets with a young cone over it, whole on both sides; last paragraph of section 7.

## 5. The open points

- **a. Domes.** A dome gets eight fixed places on its parent. On 7201 and 7205 the parent is 2 cells wide and the rivers at its foot moved, so all eight are refused, all for a river. It can happen on any map: 9104 4 > 3, 9109 1 > 0, 9201 0 > 1; maars 7107 1 > 2.
- **b. Volcanoes of 34 km (7106).** The same with the switch off: they are planned before it acts (the table is equal). Cause: the height law draws 5.8 km, and a drawn metre becomes 0.9 / (1 - sea level) metres on the map: 5.76 on 7106, whose sea level is 0.84. Not cell size, not stacking. Its foot is at -32.9 km, so 11.6 km show. Also 9108 39 km, 9103 32 km.
- **c. Scoria cones.** As planned, height to width 0.40 in the middle (99 young ones; 68 % over 0.35): twice 0.18, so the builder's figure holds for the drawn shape. Finished, on the 19 that stand alone on land: 0.03 to 0.27, most 0.10 to 0.16, equal off and on, no trend with age. Those are 2.5 cells in radius, so the grid cuts the tip.
- **d. The lake.** 7106. The largest, 70 cells, lay between two cones at 5 900 m; the new shape there has no hollow: reasonable. The other two (25 and 9 cells) lay at 3 111 and 2 245 m on ground that is now the plate at 1 m: fault 1.
- **e. Towns on young cones.** Own maps 5 > 11, builder's 7 > 7. Own maps, on: 9 of 11 at 1 m, 6 within 9 km of a vent (0 off). Four of 1 366 to 1 895 people stand on the plates, 2.8 to 8.7 km from the vent of a volcano 14 to 1 228 years old. No realistic town. Slopes, heights and distances: `conetown` lines. Expected to go with fault 1; check again.
- **f. The first climate.** It does see the cones and rain on them differs (9102: p1 -0.60 of a mean 0.62), but the finished land does not show it: against a world with a clean first climate the middle is under 5 m on cones, 0 m beside and elsewhere, no ring and no rain shadow. Single river cells move by up to 172 m, 612 m on 7101, 2 593 m on 7108 (the gorge above).
- **g. Save and load** (`tools/save_policy.py`, `measure/save_policy.txt`). Today no save can carry the switch: it has no row. With the row wired as C-4's was: three worlds saved as text, read and made again are equal (field, rain, volcanoes, sea level); a project without the key, and one that says `false`, makes the new land, as `R15_FIXES` says. `an_old_save_regenerates_with_the_fixes` passes with the key added.

## 6. Mutants

11 of the builder's 55, run again: 11 red. 8 of this check: 4 red, **4 alive, each run again alone** (`measure/mutants_own.txt`): every cone laid on the ground as it was before the first one; the disc a row short at the south edge; the cell's kilometres taken from the map's height; the age law not handed to K7 and K8 by `stages::late::stamped`.
And no test holds either fault: `the_ends_of_the_scale_stay_on_it` asks only for a finite height, and `every_young_volcano_stands_once` skips every cone that does not stand alone.

## 7. Pictures (`tools/sheets_check.py`, `measure/sheets_check.txt`), by script only

12 sheets, no empty half, off and on not swapped (7101, 7103: the 84 and 245 cells that rose from the sea are blue on the left and not on the right). On 7101, 7102, 7103 70 to 100 % of the difference lies on or beside young volcanoes, which are 1 to 10 % of the map.
On 7206 and 7109 almost none does: a few patches of colour far away (7206 round (944,336)) where the land moves by under 32 m; inferred, not proved: borders of vegetation that follow the last climate. **Clearest: `7103_sat`, `7102_sat`, `7103_nat`.** No sheet shows fault 1; after a fix the owner should also see 7106 or 9109.

**Date line** (section 4): 30 small planets of 3 000 km with 120 volcanoes; three have a young cone over the line (9414, 9417, 9419). The laid height steps by 1 423, 100 and 0 m across it, less than between other columns (5 382 m and more): no wall there. They cross with the outer flank only. The large planets had none there.

## 8. Not run

The full suite; the gates with the switch on; the graphics card with the switch on; GT-frame, Godot, a device; the Erode tool and the rock painter on a young cone; the app's own save file route (only `save_state` and `apply_saved_state` through text). Nobody has looked at the pictures.

Tools: `wire.py` with `c7v.rs` (the harness; its options are in its head), `shelf.py`, `save_policy.py`, `own_mutants.py`, `sheets_check.py`. `measure/<seed>.txt` is the raw output of each world.
