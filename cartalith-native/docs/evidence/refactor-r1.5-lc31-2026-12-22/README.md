# LC-31: how deep rivers cut (2026-12-22)

`REFACTOR_PLAN.md` row LC-31; Ruling LC items 30, 31, 32 and 38. Branch `r1.5-lc31` from `r1.5-c2-verify`, worktree `C:/cw/t8`, not pushed.
The change is in the causal order alone (`causal_tail`), without a switch of its own. Today's order is unchanged, bit for bit.

"C-2" below is the causal order as verified (`refactor-r1.5-c2-verify-2026-12-22/`), "today" the reference's order.

## 1. The bars, written before the rule was built

| # | Bar | |
|---|---|---|
| 1 | River cells cut over 500 m and over 1 000 m: on each close map (60, 150, 400 km) and in sum over the wide ones not more than today | **HELD** |
| 2 | Channels ending on dry land 0; river mouths lifted 0; river cells whose bed is not the land 0; ocean cells on river paths 0; steps where the bed rises over half a metre not more than C-2 | **HELD** |
| 3 | No carved bed that is itself a closed hollow over 100 m deep, but for a lake with a reason | **HELD**: none over 20 m |
| 3b | Closed hollows over 20 m in sum not more than C-2 | **MISSED** by 2.6 %, section 5 |
| 4 | A river whose last step into the sea is diagonal is open to it: 0 shut mouths, and a test | **HELD** for every river: 5 768 of 5 772 channels that end at the sea are open, C-2 shut 170. The four left are channels of a single cell, which the tracer makes no river of, so no carve reaches them (`mouths.txt`) |
| 5 | Reported against both: lakes (number, area), land share, dead-flat shelves | section 5 |
| 6 | A wrapped planet and ice worlds are among the worlds; an edit undone and recomputed, and save, reopen, regenerate, give the world back bit for bit | **HELD** |
| 7 | Towns: a move is traced to changed ground (Ruling LC item 30) | **HELD**, section 6 |
| 8 | Mine: the fall of a bed on level ground lies within what rivers of that discharge have (0.01 to 5 m a km), at every map width | **HELD**: medians 0.10 to 0.48 m a km; C-2 had 9.8 to 36 |
| 9 | Mine: the drawn river lies in its bed at least as well as in C-2 | **HELD** by the height of the ground under it; section 7 |
| 10 | `causal_tail` off: every golden, stage reference and digest unchanged | **HELD**, section 9 |

## 2. The cause

Two faults that met. Neither is the 50 m cap.

1. **The fixed fall.** The carve lowered a bed by 0.0006 of the height scale at every cell, 3 to 34 m a cell on the 21 worlds. On a map 150 km wide that is
   43 m a km, on 60 km 86; a real river on level land falls a tenth to a half of a metre. So wherever the ground did not fall that fast, the river sank under it. In the
   150 km picture a row of ground at 1 400 m lay 1 m above the sea afterwards, for three kilometres (`window.txt`); it now lies at 1 343 m.
2. **The breach read canyons as hollows.** Erosion cuts valleys in eight directions and rivers are routed in eight. The breach's flood knows four. A valley
   that takes one diagonal step is closed to it by the two cells beside that step, whatever its depth, so it filled the valley to 50 m under that
   wall. On `v400c` a canyon floor 67 m above the sea became 867 m. **That was three quarters of what it filled** on the 18 wide maps: cells raised by more than 50 m fall
   from 93 612 to 24 613 once such steps are open (today 42 921), and by a quarter to two thirds on the three close ones. In today's order the rivers open them before the breach runs, which is why nobody saw it.

What is left for the breach to fill are true basins: broad sills, on `v3200b` 88 cells long. The river then runs over the filled floor at its own fall and
leaves through the notch.

Two smaller ones: a main stem's valley had the width of its mouth all the way up, 1.5 km to either side of a brook in the mountains; and the last step to
the sea was never opened when diagonal.

## 3. The rule

`cartalith_hydrology::carve_graded_network` with `RiverGrade`, `cartalith_terrain::orogen::breach_belt_valleys`. Each shares its body with the
reference's function; the driver tells the stage which to use (`stages::Causal`).

| | Rule | Source |
|---|---|---|
| Fall | `S = 1 / (3340 Q^(1/6))`, m a m, `Q` in m3/s; on steeper ground the bed follows the ground | Lacey's regime slope (1930), silt factor 1 (medium sand). Read at two textbook pages, not in the original |
| `Q` | the trace's own discharge, rain-weighted cells x cell area x 0.01 m3/s a km2 | `cartalith_civ::river_class::RUNOFF_M3S_PER_KM2`, a judgement already in the planner; a test holds the two equal |
| Depth of the bed | `0.27 Q^0.4` m under its banks | Leopold and Maddock (1953), exponent; the coefficient is the planner's judgement |
| Width of the valley | the reference's law by stream order, read at each point instead of at the mouth | the reference; the taper is mine |
| Last step | the lower cell beside a diagonal last step is cut to the bed | |
| Breach | where two cells touch at a corner and both cells beside it stand higher, the lower of these is cut to the higher of the two | mine; the level at which water passes |

**Against real rivers.** At the Rhine's 2 200 m3/s the rule falls 0.08 m a km, about what the Rhine does in the Netherlands (0.1, recalled); at 1 m3/s 0.30.
A bed is only cut as deep as the river needs to run on downhill, so a gorge appears where the relief stands in the way and nowhere else. The remaining ones have real size: the Black Canyon of the
Gunnison is 610 m deep on average and 829 m at most, falling 8 m a km and 45 at its steepest (US National Park Service, geodiversity atlas and "Canyon dimensions").

**Weighed and left out**

- *A notch as deep as the discharge can cut.* Tried as deeper caps, 200 m and 1 000 m for 50 (`sweep.txt`): on `near150_4242` the ground filled falls by a third and the flat
  shelves by 6 %; on `v400c` the shelves fall from today's level by 38 %, on `v3200b` there are none; lakes and hollows do not move. Not worth handing the breach a discharge. It is the next thing to try if filled basins look too flat.
- *Leaving the breach out:* 547 closed hollows become 14 151 (the verifier).
- *A lower way out:* the routing already takes the lowest sill there is.
- *A cap on the depth:* not needed, and a river would no longer run downhill.

## 4. Depth, before and after

| River cells the carve cuts deeper than | today | C-2 | new |
|---|---|---|---|
| **18 maps, 800 km and wider:** 200 m | 238 641 | 234 239 | **3 518** |
| 500 m | 69 446 | 69 219 | **388** |
| 1 000 m | 10 440 | 9 806 | **45** |
| 500 m, breach and carve | 69 452 | 69 559 | 7 569 |
| 1 000 m, breach and carve | 10 444 | 9 860 | 1 455 |
| **400 km:** 500 m / 1 000 m | 10 410 / 1 360 | 17 442 / 5 692 | **4 667 / 662** |
| breach and carve | 10 410 / 1 360 | 17 515 / 5 719 | 5 129 / 704 |
| **150 km:** 500 m / 1 000 m | 60 960 / 12 243 | 162 419 / 56 783 | **35 814 / 6 395** |
| **60 km:** 500 m / 1 000 m | 286 678 / 48 280 | 598 447 / 115 440 | **160 922 / 27 643** |
| Filled by over 50 m and then cut by over 200 m, all 21 | 593 | 56 070 | 131 |

On the close maps nearly all that is left lies beside the river, not on it (`v400c`: 5 of 4 667 cells): the valley's rounded side, up to 1.5 km out, taken from steep mountain walls. The river itself runs at the bottom of the
valley it found.

Per world, and every other counter: `table.txt` (`tools/table.py` over `counters.txt`). Today's and C-2's figures are the verifier's to the digit.

"Breach and carve" adds what the breach takes off: opening a corner of a canyon can cut one cell by hundreds of metres, and hiding that would flatter the rule.

## 5. The rest of the counters, 18 maps of 800 km and wider

| | today | C-2 | new |
|---|---|---|---|
| Channels ending on dry land / lifted mouths / beds that are not the land | 2 477 / 213 / 292 743 | 0 / 0 / 0 | 0 / 0 / 0 |
| Steps where the bed rises over half a metre | 14 315 | 12 527 | 10 841 |
| Mouths into the sea, of them shut | 2 463, 68 | 4 908, 163 | 4 907, 4 |
| Closed hollows on a carved bed, of them over 100 m deep | 63, 11 | 34, 7 | **0, 0** |
| Closed hollows over 20 m, of them dry, dry and over 100 m | 5 201, 4 127, 163 | 5 124, 4 094, 161 | 5 259, 4 214, 158 |
| Lakes, lake cells | 2 337, 779 827 | 2 271, 760 551 | 2 266, 736 639 |
| Land cells | 15 845 031 | 15 845 292 | 15 845 292 |
| Dead-flat shelf cells | 62 834 | 68 116 | 66 655 |

The close maps, today / C-2 / new: lakes 13 / 13 / 16, 33 / 25 / 38 and 5 / 6 / 6; steps up 693 / 325 / 188, 5 072 / 4 115 / 1 601 and 19 224 / 21 515 / 10 088; closed hollows 51 / 48 / 54, 54 / 45 / 55 and 12 / 11 / 15; the
land the same to the cell. No river cell lies in the open sea (nine worlds, two planets and an ice world among them, `mouths.txt`).

- **Closed hollows: 3b is missed.** They are pockets of one to 13 cells beside a river, 20 to 40 m deep, which the old trench next to them had drained. No carved bed is among them, and those over
  100 m deep are fewer. On the close maps most of the additional ones are small lakes that stand again.
- **Lakes:** the cells that go were no lakes. Followed on three worlds (`lost_lakes.txt`), five bodies, 8 466 cells: ground at 80 to 390 m in the median that the old trench had cut down to 2 or 3 m above the sea, and
  that the water map then drew as arms of a pool below the sea. The ground is back at its height and the pool keeps its own cells.
- **Dead-flat shelves** double on the 150 km map against today (127 765 to 197 291 cells) and come to 1.6 times on the 60 km one. A third of it are filled basins; the rest is valley floor that now falls 0.3 to 0.5 m a km instead of 40 or
  100, and "flat" is counted as less than half a metre a cell, 7 m a km there. A real flood plain counts as flat by that measure. On the wide maps the number stays.

## 6. Towns

Six worlds, among them the three whose count changes most (`towns.txt`, the verifier's test, C-2 against new).

- **The cause is the ground and what follows from it.** The old world given the new land, rivers, discharge and climate gives the new world's towns, every one at its place, on all six. The same world twice gives the same towns, and a discharge
  moved by one bit moves none.
- Of the 60 towns that moved furthest, 53 had their land, river or lake change within 12 cells; the other seven follow the towns around them.
- The number: 851 to 853 on the 18 wide maps (today 861), on single worlds from 55 to 44 up to 43 to 50; 40 on each close map, 41 before at 150 km. In place, within three cells, stay 18 to 25 of about 50, and 5 of 41 at 150 km, where three cells are 220 m.

## 7. The drawn river in its bed

`fit.rs`, on the geometry the app paints its tiles from, the four picture worlds, sections across the line (`fit.txt`). The drawn water is 0.03 to 1 cell wide on these maps, so a bed of one cell always holds it.

| Ground under the drawn water above the lowest nearby, 95th percentile, m, streams of order 1 / 3 / 4 | today | C-2 | new |
|---|---|---|---|
| 150 km | 77 / 31 / 28 | 96 / 43 / 14 | 63 / 25 / 12 |
| 400 km | 104 / 29 / 21 | 115 / 23 / 13 | 99 / 21 / 18 |
| 3 200 km | 302 / 327 / 487 | 280 / 214 / 358 | 245 / 111 / 58 |
| 800 km, 12345 | 80 / 30 / 19 | 93 / 27 / 28 | 60 / 15 / 15 |

The line keeps within one cell of the lowest ground in 63 to 96 % of the sections at 150 km (C-2 35 to 100) in 78 to 87 at 400 km (69 to 77), and in 73 to 100 % on the wide maps (C-2 77 to 92): lower there because the bed is no longer the one deep line in
the land, not because the line left it. **No misfit, so no drawing step follows from this.**

## 8. The pictures (OG-10)

`sheets/`, three columns: today, the new order as the owner saw it, the new order with this step; whole map, 4 and 16 times closer; the places he has just seen. Made by the app's own route
(`tools/app_tiles.gd`: `lod_synthesize_tile`, Quality, "Satellite relief", rivers painted by the app), headless. Judged by script only; nobody has looked at them yet.

| Sheet | In one sentence |
|---|---|
| `near150_4242.jpg` | A close map: the new order had cut half of it into deep slots; now the valleys and ridges of today's map stand again. |
| `v400c.jpg` | The same at 400 km: the picture is back at today's. |
| `v3200b.jpg` | The worst place: the slot to the sea is gone; the ground there stays at 1 951 m instead of sinking to 3. |
| `c800_12345.jpg` | A river on flat land: it lies in a shallow bed instead of a trench. |

Pixels clearly unlike today's, new order as seen and with this step: 35 and 12 % (150 km, 4 times closer), 12 and 1 % (400 km), 1 and 1 % on the two wide maps.
The 16-times picture at 150 km is darker with this step (a fifth of it against a tenth): the added dark is the green of forest, not shade; no ground there is steeper than 45 degrees, against 10 % of it in the new order as seen.

## 9. Gates, `causal_tail` off

| Gate | Output | |
|---|---|---|
| GT-bench, CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` | HIT |
| GT-coast, six arms | 90 of 90 identical | HIT |
| GT-world, by line | 1 841 of 1 841 lines of C-2's record | HIT |
| Stage references | reference order 19 of 19 traces and 19 of 19 worlds. The causal record (8 worlds) is recorded anew: no line above S22 moves on any world, nor above the carve on the one without a belt | HIT |
| JS goldens, unit and world tests | `cartalith-hydrology`, `-terrain`, `-engine`, `-erosion`: 1 215 passed, 0 failed; no golden touched. `civ_it`, the carve's: 5 passed | HIT |
| Stage graph | 14 passed; the graph itself is unchanged, its list of what the drivers pass has four more lines | HIT |
| Clippy | as configured exit 0; capped 988, the same 5 extra and 8 gone against R0 as before | HIT |

The first three ran off binaries built without the whole-program pass (`tools/gates.sh`); today's and C-2's counters came out of such a build to the digit too.

**New tests.** `cartalith-hydrology`: a river on level land falls by the kilometre, on 200 m and on 100 m cells; a big river falls less and lies deeper; a diagonal mouth is open, also on a held coast; a valley widens with its river.
`cartalith-terrain`: a canyon over corners keeps its bed; a true hollow is filled as before and no inlet opens. `cartalith-engine`: no river bed is a closed hollow, on five worlds that are run, a wrapped planet among
them. `cartalith-civ`: the planner and the carve read one river. Each names its mutant; four carry the old rule as a control.

**Mutants** (`mutants.txt`, `tools/mutants.py`): 17, all killed: three on what the stage hands the carve (the causal record), seven on the fall, the depth, the width and the mouth, one on the two crates' figures, three on the breach, three on which order gets which rule. Controls green before and after.

## 10. For `DECISIONS.md` §7p (not written there)

> - 2026-12-22 - **How deep rivers cut, in the causal order** (`causal_tail`; owner Ruling LC items 31 and 38). The reference lowers a river's bed by a fixed share of the height scale at every cell, so
>   level land gets a trench, deeper the closer the map. In the causal order a bed falls by the river's discharge and the distance (Lacey's regime slope) and lies a river's depth under its banks (Leopold and Maddock),
>   on steeper ground it follows the ground, a valley is as wide as its river is there, and a last diagonal step to the sea is open. The belt breach there opens valleys that
>   step over a corner instead of reading them as hollows and filling them. No switch of its own; today's order and the goldens do not move. Evidence:
>   `cartalith-native/docs/evidence/refactor-r1.5-lc31-2026-12-22/README.md`.

## 11. For whoever comes next

- **The switch-on list of C-2** (`refactor-r1.5-c2-verify-2026-12-22/README.md` section 9) stays as a list; its **values are of the old rule** and must be recorded anew: GT-bench's digests, `fh_r2`, `g1` and `ea0`
  pins, the knowledge fixtures, the two regenerate digests, and the seed of `port_candidates_move_onto_the_shore`.
- The timing run in `C:/cw/c2v` compares binaries without this step. The carve touches 7 % fewer cells on the wide maps and 27 % fewer at 150 and 400 km; the breach's flood gained four looks a cell; **not timed**.
- The trace keeps its discharge until the carve: 4 bytes a cell longer than before.
- `r1.5-c5c6-verify` is in `claude/codebase-refactor` by now. Merging gives two conflicts, `volcano_cx_bars.rs` and `stage_graph.txt`; both are C-2's own with it, none is from this step. The causal record must be recorded again on the merged tree.
- `STATUS.md`, `OUTSTANDING_WORK.md` and `MISTAKES.md` are not touched: the docs lane holds them. A row for `MISTAKES.md`: *before filling or draining hollows, ask along how many directions the valleys were cut and the rivers run; a flood
  over four reads every canyon with a diagonal step as a hollow.*
- `tools/measure.py`, `causal_measure.rs` and `causal_frames.rs` in this folder are the coordinator's copies; they were not used and are not committed.
- The map edge at the world's seam is still an edge to the breach, corners included (OG-11c).
- Prose elsewhere that names the old rule: `CAUSAL_ORDER_DESIGN.md` §4.2 and row C-2's README (section 3, "the carve's `drop`").

## 12. Not run

- The full suite (the verifier's). GT-bench on the graphics card, GT-switch, GT-save. Timing. The switch-on tree. Regenerate with kept data (FX-08 is not in this tree). GT-lod, GT-export, GT-frame, the progress probes. No Godot window was opened.
- Nobody has looked at the sheets.
- Lacey's and Leopold and Maddock's originals were not opened.
