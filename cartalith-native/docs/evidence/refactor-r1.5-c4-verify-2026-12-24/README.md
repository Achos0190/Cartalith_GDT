# The check of C-4 (`relief_reads_rock`), 2026-12-24

Of `r1.5-c4` at `94d95c5b4`; branch `r1.5-c4-verify`. Own reader `tools/c4v.rs` (put in and taken out by `tools/wire.py`). Fifteen World Structure worlds (150 to 3 200 km, four planets) and three Classic, seeds 1201 to
1218, 1 024 cells, `params::defaults`; three regions again at 2 048. Nothing repaired.

**Verdict: MERGE AFTER.** Off it moves nothing. On it draws a wall along the edge of every mountain belt; that must be mended before the switch goes on, and the owner's approval was given without knowing it.

## Fault 1: a wall at the belt's edge (blocks the switch-on)

The rise fades out towards a belt, **the wear does not** (`country::wear`: `inland` multiplies `up` only). The cell outside the edge loses its hill at the full rate, its neighbour inside none. Finished map, all
stages run; a wall is a step over 30 m and over 3 times the steps beside it on the same line.

| seed, km, cells | step over the edge, middle, m | the steps beside it, on | walls, % of crossings |
|---|---|---|---|
| 1203, 500, 1 024 | 13.7 > 24.9 | 12.8 | 0.4 > 21.1 |
| 1204, 800, **2 048** | 7.3 > 33.3 | 8.7 | 0.2 > 37.9 |
| 1205, 800, **2 048** | 4.1 > 44.4 (90th 19.6 > 240.8) | 8.9 | 0.1 > 49.2 |
| 1206, 1 200, 1 024 | 6.6 > 14.1 | 7.8 | 0.5 > 6.9 |
| 1207, 1 600, 1 024 | 22.0 > 33.6 | 20.9 | 4.3 > 26.3 |
| 1208, 1 600, **2 048** | 6.4 > 44.1 | 5.7 | 0.0 > 60.5 |
| 1209, 2 400, 1 024 | 13.4 > 12.3 | 12.9 | 3.1 > 13.9 |
| 1210, 3 200, 1 024 | 17.1 > 13.8 | 16.5 | 2.1 > 10.4 |
| 1211, 3 200, 1 024 | 42.0 > 55.7 | 46.3 | 13.4 > 18.1 |

Always the belt over the country. It is there straight after the step (`before`, `after` in `measure/`) and the later erosion does not remove it. Planets, read after the step only: small (69 > 69, 41 > 53 m).
`edge_1205.jpg`, `edge_1208.jpg`: off, on, the belt's edge in white; the worst window of each map, made by script, not looked at. The README's "CB-8's moat" names only the rise, and its bar 8 reads heights
by zone, which cannot see it. The test `the_country_outside_a_belt_wears_and_the_belt_stands` asks only that the belt stands still.

## Fault 2, small: a test gap

Mutant "the low ground reads the sea floor" (`v.max(c.sea)` left out in `low_ground`) **survived** the `country` tests and the wiring test. "The rise fades over 100 km" was killed.

## The points asked

1. **Off:** 18 of 18 worlds digest the same as the engine of `602401a29` (land, climate, discharge, rock, channels, sea level). GT-bench CPU `3656d9253a701518 / 0d494bae12c38067`; GT-world 1 918 lines, the 1 911 equal, 7 new ones the switch.
2. **On:** the five without a drawn belt (150 and 300 km, three Classic) do not move. Rivers: every channel cell ends in the sea, a lake or at the map's edge, none dry, no ring. Towns: none in water. Land share within 0.0006,
   sea level within 0.0004 of the field. Median height within 2 % on all but one (500 km seed 1203, 602 > 585 m, **2.9 %**). Map edges: no mark. Date line: the change over it is under the columns' middle on all four planets.
   Hollows over 20 m, on my planets: 27 > 32, 18 > 18, 15 > 17, 17 > 15; in area 0.91, 1.00, 0.99 and 0.92 times. **Harmless**; I did not repeat the builder's two planets. Regions mostly fewer. Straight after the step a planet has
   1.3 to 1.5 times the one-cell pits; on the finished map the hollows over 20 m are as with it off.
3. **Real:** crystalline over sandstone and shale, slope, before > after the step: up or level on all twelve that have both (0.76 > 1.17, 1.01 > 1.39, 1.02 > 1.36, 0.53 > 0.78, planets 1.38 > 1.40, 1.21 > 1.24, 1.37 > 1.37,
   1.09 > 1.11, and so on). **Two of mine stay under 1** (0.74 at 500 km, 0.78 at 3 200). Hard side higher at contacts with shale: planets 47 > 86, 54 > 92, 49 > 66, 55 > 93 %; 1 200 km 2 > 63 %. The flattest quarter of hard ground stays flat
   everywhere. Grain on soft plains: middle down or level; on planets its 99th percentile rises by 11 to 35 %.
4. **The rise:** no height comes from nothing in sum: the country's mean falls by 2 to 42 m on regions and rises by 0.2 to 0.7 m on planets (the smoothing's edges). But **28 to 55 % of it stands higher than before.** The
   largest: regions 57 to 162 m (seed 1207, shale at 1 496 m); **planets 203 to 340 m** (seed 1214, 2 747 m; seed 1212 lifts sandstone at 42 m by 295 m), low ground between high hills. The country's summit falls on 11 of 13; on two planets it gains 4 and 28 m.
5. **Rock read and rock shown:** the same bed on 99.5 to 100 % of the cells no volcano covers, 98.7 % at seed 1203. The rest is mostly read as sandstone and shown as gneiss; by reading, because `Erosion` knows two beds a cell and the cover more. Harmless.
6. Clippy: nothing on the added lines.
7. **The switch-on list (its section 10) lacks:** `an_old_save_regenerates_with_the_fixes` must have a world with a drawn belt and country outside it for this key, or it moves nothing; `mrb_belts.rs`'s arms and the GF-0 harness
   keep it off by name; and first of all the mend of fault 1, with a bar and a test on the step over the edge, and new sheets for the owner. The rest is complete by reading; I did not try the switch on.

Not run: the full suite, GT-bench GPU and planet, GT-lod, GT-export, GT-coast, a window, a device, timing, the finished-map edge on planets.
