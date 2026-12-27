# C-7, third check: the bare thickness (`volc.young_after_ice`, off), 2026-12-27

Branch `r1.5-c7`, code `d71db464f`, the builder's evidence `943c03a4e` (`../refactor-r1.5-c7-fix2-2026-12-27/`). No product code was changed; the temporary wiring is taken back.

## 1. Verdict

- **(a) Switch off: PASS.** Every gate equals the old values.
- **(b) Switch on: PASS.** Fit to show the owner, and to go live on their yes. The cliffs are gone and the rule itself makes no fault. The notes in section 4 are roughness of a kind today's maps have too.

## 2. Switch off (`measure/gates.txt`, `coast_digests.txt`, `switch.txt`, `tests.txt`)

GT-trace 5, GT-bench (CPU, GPU, planet), GT-lod, GT-export (12), GT-info (96): equal. GT-world: 1,925 lines, the only 7 that differ are the new key `params.volc.young_after_ice`. GT-coast 90 of 90 digests equal. GT-switch: four dumps equal to R0. fh_r2 7, g1 5. Terrain and engine tests 1,125 passed, 0 failed.

## 3. Switch on: 30 worlds

22 of the last check, 6 seeds neither of us had used (9701 to 9706), and 9104 and 7113. `measure/main.txt`, `pooled.txt`.

| | Today | On |
|---|---|---|
| Cliff cells of the laying, land and sea | | **0** |
| Sea made land past the cone's own thickness | | 0 |
| Laid height against the bare thickness, at most | | 0.01 m |
| Ground under the cones against a world that never had them | | 0.0 m off |
| Summits planned over 100 m: 172 | 39 over a tenth low | 16 low, 10 over a fifth high, 121 within 5 % |
| Cells of cones at 1 m | 689 | 595 |
| Land steps over 1,000 m on cones | 47,842 | 47,947 |
| Valleys on cones over 500 m / over 1,000 m deep, cells | 2,322 / 568 | 2,323 / 483 |
| Rivers climbing over 50 m | 236 | 216 (201 where the young cones never were) |
| Rivers into a cone's disc / to within 0.6 of its radius / 0.35 | 38 / 4 / 0 | 35 / 3 / 0 |
| Single-cell spikes | 6 | 5 |
| Lake cells | 52,285 | 52,054 |
| Towns / people | 992 / 3,355,805 | 993 / 3,399,447 |
| Towns on young cones / by a vent / in water | 29 / 9 / 0 | 26 / 8 / 0 |

The step at a cone's foot is S8's own on every world. No seam at the date line (9414, 9419). The sea level and the marks are the same to the bit.

**The cliff measure can see a cliff.** The refused code `5c1075b03`, same harness (`refused.txt`): 83 land cells on 7106, 346 on 9601, 58 on 9103, 18 on 9608, 36 on 9612, as in the last check; a second measure that reads only the steps gives 380, 1,283, 357, 144 and 215. The bare thickness gives 0 in both, on all 30.

**The card** (9601, `gpu.txt`): the processor's numbers but for single cells.

## 4. What is new, and why

- **The last river pass cuts gorges into fresh cones.** It runs after the laying. 9104 has 0 climbing rivers today and 4 with the switch on; three come from this pass, not from the laying: at (499,380) the 710-year cone is laid at 1,536 m and falls to its neighbour, the river cuts 335 m, and the next cell stays 309 m higher. Also (525,404) 180 m and (513,376) 60 m. The fourth, (480,653), 159 m, lies in a lake. Over all worlds the pass cuts as many cone cells as today (over 100 m 4,065 > 4,093; over 300 m 1,544 > 1,374).
- **7108, 17 > 20:** the other past, not the laying: 19 in the world that never had the cones. The new ones are climbs of 50 to 55 m on the plain by (616 to 633, 32 to 67), off the cones.
- **9601's lakes 495 > 368:** confirmed (the card has 496 today).
- **9701 (new seed, 250 km wide, strong ice) is the roughest world.** 235 of 7,869 land cells of cones have a new step over 500 m: 103 stand in the ice's troughs below, 92 are the cone's own flank, 40 the last river pass. Worst 2,286 m at (560,633), today 1,106. Valleys over 500 m: 323 > 356 cells; the longest new one is 26 cells, 6 km, by (569,626). An old trough shows through a young cone, as the rule says it will.
- **Summits too high (10, most 1.50).** An old caldera is now cut before the young cone is laid; today it is cut into it. 7106 (five), 9103 (308,528), and the new 9701 (7,137), (8,133), (11,135): planned 5,534, 5,570, 5,220, laid 7,377, 7,259, 7,666. The tenth is 9609 (969,105), a cone two cells in radius.
- **Summits too low (16).** The builder's 13, and on new seeds 9703 (289,305) 384 > 128, 9704 (686,507) 1,434 > 944, 9702 (679,310) 2,916 > 2,609. One is drowned: 9301 (133,538).
- 9705: cells at 1 m 5 > 6, the largest level patch 34.3 > 68.7 km2, one coarse cell more.
- **9608 (90,14), 1,616 > 1,922 m, is right.** The past leaves the ground there at -3,997 m and the whole thickness, about 5,919 m, goes on it; planned 1,888. Today ice and rivers wore the cone to 1,616.

## 5. Claims of the builder that need a correction

- "26 (new steps) are both a little" of ground and thickness: on my worlds all 51 such cells are cut by the stages after the laying.
- 9103 (265,592), 11,630 > 9,690 m, "stands on ground that is lower since": the ground is 56 m lower. The rest is the summit crater: S13 swaps an old-style caldera for a crater and adds the difference after the ceiling, while K8 lays the whole cone through the ceiling at once. With nothing worn, that alone makes 1,937 m (`replay.txt`). The same makes crater cells 1,008 m low on 7108 (642,235), 1,676 m on 9102 (384,377) and 1,141 m on 9602 (745,609). The four of 7113 are the levelling, as the builder says.
- "Up to 28 m of play is the dip of a foot's roughness" holds for the test's worlds. On real ones the planned thickness dips up to 198 m under nothing (9102 (432,371), sea floor), and K8 keeps the ground there.

Everything else I compared agrees: the 13 low and seven high on its seeds, all named places, the lakes, the 1 m cells, the towns.

## 6. Time (`times.txt`; processor, three threads; another program of this computer ran beside)

| Cells wide | World | C-7 in all | Whole generation | Share | K10 | of it old calderas | of it take-off |
|---|---|---|---|---|---|---|---|
| 1,024 | 9601 / 7106 / 9604 | 78 / 27 / 21 ms | 3.3 / 2.9 / 2.6 s | 2.4 / 0.9 / 0.8 % | 70 / 20 / 15 ms | 61 / 13 / 9 | 7 / 6 / 5 |
| 2,048 | 9601 / 9604 | 442 / 40 ms | 12.8 / 9.9 s | 3.5 / 0.4 % | 344 / 33 ms | 245 / 22 | 90 / 5 |
| 4,096 | 9601 / 9604 | 2,055 / 238 ms | 58 / 40 s | 3.5 / 0.6 % | 1,651 / 180 ms | 1,257 / 109 | 368 / 47 |

The builder's figures hold. **K10's cost is cutting the calderas and craters of the old volcanoes a second time** (three quarters), then lifting the young cones off (a fifth). K8 is 380 ms at 4,096; the refused fill took 1,410.

## 7. Mutants (`mutants.txt`, `mutants_again.txt`)

12 of my own: 11 red. **One survives, also alone: `marks_without` without the date line** (`wrap: false`): no test has an old cone over the date line there. A gap in the tests, not a fault on a map. Of my three earlier survivors two are now red; the third went with the fill.

## 8. The sheets, by script (`sheets.txt`, `cliff_px.txt`)

14 sheets, none empty; my measure gives the builder's numbers. At 7106's cliff the mean brightness step is 6.34 today, 6.17 on, 10.90 on the refused code; at 9601's places 6.94 > 7.00 and 14.63 > 14.71. No cliff is in the pictures. Best three: **`7106_nat.jpg`, `7103_sat.jpg`, `9601_sat.jpg`**. The change is quiet: 1 to 6 % of a close-up, at most 0.2 % of a whole map. 7206 shows little.

## 9. Not run

The full suite (not asked again); the gates with the switch on; the app and a device; an old save generated again with the switch on; the card on more than one world; the refused code on more than six worlds. I did not look at the pictures, only measured them.

`tools/`: `c7y.rs` (the harness), `wire.py`, `run.sh`, `pool_y.py`, `own_mutants.py`, `cliff_px.py`.
