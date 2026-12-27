# Second check of C-7, the mended build ("young volcanoes laid after the ice", `volc.young_after_ice`)

Independent check, 2026-12-27, of code `5c1075b03` and evidence `f3bd804a4` on `r1.5-c7`. No product code was changed. The switch is off and stays off.

## Verdict

- **(a) Switch off: PASS.** Every gate gives the old numbers; the parameter list gains only the switch.
- **(b) Switch on: PASS for showing as pictures, not yet for switching on.** The old fault (level plates on the cones) is gone, and the ground under the cones is right.
  There is **one new fault: the valley fill ends in cliffs**, up to 34 km long and over 1 000 m high. One of them lies in the second close-up of the 7106 sheets, so tell the owner before he looks.

## New fault: the fill stops dead where a valley gets wider than the closing's disc

`lay_down` fills a valley up to the closing by an octagon of a third of the cone's radius. Where the valley opens wider than that the closing drops to the floor, and the fill ends from one cell to the next: a dam across the valley.
Counted (`front` lines): a step over 200 m between neighbours on a young cone, where the bare ground hardly steps, more than twice the step of the same world without the fill (`bare`). So the fill makes it, by construction of the measure.

| Seed | Land cells at such a step (over 1 000 m) | Longest run | Worst place: heights on; without the fill; today |
|---|---|---|---|
| 7106 | 83 (58) | 43 cells, 34 km | (502,356) over (501,355): 7 006 / 4 855 m; 1 689 / 714; 1 746 / 768 |
| 9601 | 346 (20) | 61 cells, 21 km | (465,246) over (466,247): 4 768 / 3 567 m; 2 679 / 2 265; 2 686 / 2 273 |
| 9103 | 58 (16) | 14 cells, 11 km | near (277,571) |
| 9608, cells of 3.5 km | 18 (9) | 6 cells, 21 km | (90,14): 4 431 / 2 257 m |
| 9612 | 36 (1) | 12 cells, 5 km | (994,36) over (993,37): 3 096 / 2 023 m; 2 383 / 2 027; 2 646 / 1 046 |
| 9602, 9101, 9603 | 33 (0), 21 (0), 21 (2) | 9, 5, 7 cells | |
| 9109 | 11 (0) | 7 cells, 3 km | near (521,392): 900 / 89 m, in the island's close-up |

All 22 worlds: 656 land cells, 114 over 1 000 m, in 15 worlds. In proportion: steps over 1 000 m on the young cones fall from 36 621 to 34 690 in all, because the cones are no longer cut by ice and rivers.
But land steps over 500 m that are new against today are 157 without the fill and 304 with it (of about 66 000 cells).
The runs are ragged rather than straight (at most 10 cells in a line, seven worlds measured). Disc-shaped marks were looked for only through these runs and the new steps at the cones' edges, not in the pictures.

The fill also turns sea into land: 821 cells in 22 worlds that are sea without it. Most: 9601 292 cells (34 km2), 9103 155 (95 km2), 7106 144 (88 km2), 9608 15 (185 km2).

## (a) Switch off

| Gate | Result |
|---|---|
| GT-bench CPU, GPU, planet | equal, terrain and civilisation |
| GT-lod, GT-export (12), GT-info (96) | equal |
| GT-world | 1 925 lines: the 1 918 old ones equal, 7 new ones, all the switch |
| GT-coast | 90 of 90 digests equal |
| GT-trace, fh_r2, g1 | 5, 7, 5 passed |
| GT-switch | the four dumps equal R0 without the ten keys and the new field |
| Tests of terrain and engine | 1 128 passed, 0 failed, 13 ignored |

## (b) Switch on: 22 worlds

12 seeds of my own (9601-9612, three of them planets) and 10 known ones. Each world was made four times: off, on, on without the valley fill (`bare`), and `never`, in which the held-back cones are not stamped at all; `never` uses none of C-7's code. `measure/pooled.txt` has one line a world, `measure/main.txt` everything.

| Question | Result |
|---|---|
| The ground K7 leaves, against `never` | 0.0 m off at most, every world |
| Cells lowered by the laying; cells touched off the cones' discs | 0; 0 |
| Heights finite and within the scale; sea level and marks equal; held-back set as the rule | all 22 |
| Cells at 1 m on young cones | 385 today, 282 on. Larger only on 9301 (11 > 15). Largest plate larger only on 9109 (1.9 > 3.6 km2, also without the fill) |
| Summits planned over 100 m | 104: middle ratio 1.00; 67 within 5 %; 8 over a tenth too low (34 today); 12 over a fifth too high (up to 1.70, 7106), where a younger or larger cone lies on them; 1 drowned |
| Rivers | dry cells 0 > 0; climbing over 50 m 188 > 176 |
| Lake cells | 25 172 > 24 645 |
| Towns | 706 > 697, people +3.3 %; in water 0 > 0; on young cones 19 > 17; within 9 km of a young vent 4 > 3 |
| Date line, 5 planets | no seam: the laid thickness steps less over the line (at most 1 423 m, 9414) than between other columns (5 382 m) |
| Small grids (256 cells: 9414, 9419, 9608, 9611; 512: 9607) | sound, except the cliffs on 9608 and a summit on 9611 at (5,106) of 144 m against 396 planned (today 1 m) |
| GPU (9601, 9103) | 9103 the same numbers, 9601 within a few cells |

## The builder's claims

**Hold:** +8 447 m on 9103 at (308,528), with its explanation: the cone was planned at 11 513 m, the calderas of three cones 592 000 to 665 000 years old cut it to -539 m, and it now stands whole. Its size comes from the height law at a sea level of 0.836 and is the same with the switch off.
+8 108 m on 7106 at (499,368): an old caldera takes 11 498 m down to 2 741 today. -2 018 m and -3 839 m on 9105: equal to `never`, a trench that takes another way. The drowned cone on 9301 at (133,538): 544 m planned, 1 m finished, laid at -352. The three lakes of 7106 (70, 25, 9 cells). 9109's island (3 518 m, planned 3 406).

**Wrong or too narrow:**

| Claim | Found |
|---|---|
| Great rises are cones that a caldera cut | +12 329 m on 9419 at (222,16) is sea floor and the valley fill makes it: -20 377 today, -20 040 without the fill, -8 048 on. Also 9604 +9 615 m at (691,535) |
| 9101's climbing rivers, 9 > 12, are lava damming a valley a little higher, "not a fault of C-7" | the count is right, the cause is the fill: without it there are 8 |
| No lake cut off, elsewhere at most 43 cells | 9601: 495 > 132 lake cells, all under young cones (368 without the fill) |
| Away from the cones on land otherwise at most +331 and -487 m | on new seeds: 9606 -909 at (708,391), 9608 +752 at (135,34), planet 9610 -1 329 at (604,125). Equal or close to `never`: rivers that take another way (inferred) |
| Sea floor +1 944 and -2 329 m | 9604 +4 866 at (547,503) and -4 286 at (463,422) |
| The four stages take 1 to 47 ms | 29 to 83 ms at 1 024 cells, and it grows faster than the map: 550 ms at 2 048, **3 173 ms at 4 096** (9601; 5.6 % of the generation). The window in `Shoulders::under` is not clipped to the raster, the case `MISTAKES.md` has a row on |
| No wall at the foot | true of the foot; the cliffs further up are not mentioned |

## Tests: 12 mutants of my own, 9 killed, 3 survived, each survivor run again alone

- "the last claim, not the largest" (`marks_without`) and "K7 takes off only what is laid higher" (`late.rs`)
- "the ground goes on over the north and south edge" (`Shoulders::under`)

No test sees these three. I did not prove any of them harmless.

## The sheets (by script; no picture was opened)

12 sheets, none empty, no level plates. The change lies on or by the young volcanoes on 7101, 7103, 7106 and 9109 (81 to 100 % of it). On 7206 at most 47 % does, so that sheet shows little of C-7. Best three: `7103_sat`, `7106_nat`, `9109_nat`.
In the 7106 close-up the cliff shows on the satellite sheet (mean edge strength there 6.1 today, 9.0 on) and not on the natural one, where it is white, read as snow.

## Not run

The full suite; Godot and the app; a device; grids over 4 096; the GPU on more than two worlds; more than one timed run at 4 096.

## Files

`measure/`: `main.txt`, `pooled.txt`, `second.txt` (seven worlds again, with `bare`'s rivers and the runs' shape), `gpu.txt`, `time*.txt`, `gates.txt`, `coast_digests.txt`, `switch.txt`, `tests.txt`, `mutants.txt`, `mutants_again.txt`, `sheets.txt`.
`tools/`: `c7w.rs` (the measuring code), `wire.py` (puts it into the tree, builds, and restores every source), `run.sh`, `pool_w.py`, `own_mutants.py`, `sheets_w.py`.
