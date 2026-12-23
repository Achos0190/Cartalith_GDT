# C-10 checked apart: the continents' sediments (2026-12-23)

Branch `r1.5-c10-cover` (`f4f45e2a8`) against `bacd8704d`. Checked on `r1.5-c10-verify`; no source changed here. Everything "on" was measured on the builder's trial tree
(`c10-switch-trial-throwaway`: the date line and the largest sea on as well), with `geology_cover`, `rebound_lifts_beds` and `civ.rock_column` on together. 20 worlds: 16 of my own seeds, four of the builder's.

**Verdict: MERGE with the switch off. Mend fault 1 (one line) before it goes live.**

**The mountains.** The ranges are not worse: cores, folds and summits stand as before. The low arches in front of a range are, on regions: their crests lose a fifth on average, a third to 37 % on two of four maps. Forearcs on regions lose
4 % of their height and 9 % of their relief, 20 % of the height at worst.

## 1. Faults

1. **The bed the erosion met is not the bed the map shows, wherever the ground stood higher than the cover's top.** `rock_at` reads a depth under 0 as 0, so a hill wears the full bed. `build_geology` then
   adds the cut to the **negative** depth and reads that as 0 again: the bed grows back while the hill is cut down. Example (`samples.txt`): 400 m of sand over granite, depth -849 m, cut 523 m. The erosion
   went through the sand into the granite; the map shows sandstone with granite 399 m below.
   - It hits 5 to 85 % of the forearc on regions (150 km: 85, 1 600 km: 50, 400 km: 21), 1 % on planets.
   - The builder's README says "the bed it met and the bed the map shows are one".
   - **Repair, tried:** `f64::from(c.cover.depth_m[i]).max(0.0) + c.cut_m...` in `build_geology`. The forearc falls to 0 to 1 %. The heights stay within some metres, because the erosion itself was right. The rock changes much on small maps
     (`repair.txt`): my 150 km map from 96 to 46 % sediments, seed 11 from 63 to 36, 400 km from 83 to 64; from 800 km up by 1 to 3 points. That is also the better picture: a coast range of old
     granite with sand in its low ground.
   - The tests of the two crates that touch it stay green with the repair and are green without it.
2. **The erosion knows two beds, the map knows all.** Where the belt's cut goes through both, the erosion goes on cutting sediment while the map shows basement: 14 to 16 % of the high plateaus of two planets (1.6 to 2 % of the arches). It is part of why those
   plateaus lose 9 % of their median height (4 943 to 4 510 m, 4 552 to 4 164). Not a blocker.
3. **"Basement-cored" arches show no basement when they are low.** On regions 94 to 100 % sediments in that zone (three of my four worlds with arches of note; seed 810621: a third of the land, all shale up to 1 257 m high). On planets 65 to 81 % crystalline, as it
   should be. The rule asks how high the ground stands over the sea, not how far the arch was lifted. So the erosion meets soft shale to the bottom where it should soon meet the hard core, and the crests lose a third. This is the one place where I call it too much.
4. **Four promises have no test** (`mutants.txt`): S14 may forget the belt's cut; the belt may erode without reading the cover; volcanoes may count as worn ground; a region may lie at the pole. Two more survive: the margins without the date line, and limestone cut by a
   fifth of the scale. Fault 1 lived in that gap. One small world with a causal belt, compared cell by cell, would close the first two.
5. A region's limestone does not agree with its planet's, because a new region keeps 55 to 5 degrees wherever it lies on the planet. `cover.rs` says "a region cut from a planet must show the planet's rock"; that holds for the rest (section 3).
   The rule reads the climate's latitude on purpose. The sentence should say so.

## 2. The rock and its pattern

By area, mean. Earth without water and ice in the last row.

| | sediments | limestone | crystalline | granite | volcanic |
|---|---|---|---|---|---|
| My four planets, today | 26 | 5 | 67 | 58 | 7 |
| **My four planets, on** | **65** | **25** | **33** | **11** | 2 |
| My twelve regions, today | 26 | 11 | 67 | 62 | 6 |
| **My twelve regions, on** | **75** | 17 | 22 | 10 | 2 |
| Earth ([GLiM](https://csdms.colorado.edu/wiki/Alldata:GLiM)) | 71 | 24 | 22 | 8 | 7 |

- **It is a believable pattern.** Shields, covered platforms, cores 87 to 100 % crystalline (the rest volcanic), folds 52 to 98 % sediment. On planets low land is richer in sediment than high old land (85 against 41 % on one). One Classic map of 150 km is mostly shield (27 % sediments): right for a map that small.
- **Speckle:** 0.03 to 0.9 % of the land lies in patches under 9 cells. **Circles:** none that stand out (at most 11 near-round patches of 2 300 on a planet).
- **Grid marks:** contacts are spread evenly over the noise's lattice (0.8 to 1.2 of the mean in every tenth). **Straight edges, two sorts.** On planet 4669 a shield's edge
  runs 43 cells, 840 km, straight north to south, with two shorter ones beside it; on the other planets the longest is 20 to 29 cells, like their coasts. On maps of 150 to 800 km a contact runs straight for up to 60 to 171 cells (4 to 24 km; coasts there up to 55 cells): the rule's finest noise is 30 km wide, so on a small map
  a rock boundary is a smooth line without detail. Cosmetic; it shows in the rock layer only.
- **Date line:** no step. The rock changes on 1.6 to 2.5 % of its rows, on other columns 7 % in the middle. Steps 4 to 25 m, others 15 to 26 in the middle. Three of the five planets have land enough there to tell.

## 3. The rule, and the same ground on another map

- **In kilometres: yes.** Outside the belts, with the region at its planet's latitude, planet and region name the same three beds on 96.4 to 97.0 % of the points (four windows of 800 to 6 400 km); thickness differs by 9 to 24 m in the middle, the age by 0.00 to 0.02 (`windows.txt`). At the region's
  own latitude the same windows give 46 to 84 %: fault 5, and the forearc's own sand, which each map lays by its own zones.
- **The rest is the land's blur in cells: confirmed.** Eight worlds at 1 024 against 2 048 cells: sediments differ by 1.7 points on average, 3.9 at most. With the blur as wide in kilometres: 0.9 and 2.5. No world misses the 4 points.

## 4. Causal order

- The cover is laid before the relief, and its depths are set once, before the belt's erosion. That erosion's cut is added once. Nothing is taken off twice.
- **Not taken off at all:** what other stages move between the two moments. Mostly under 10 m; on planet 2718's cores 72 m in the middle and 491 at the top twentieth, on seed 5385's back slope 119 m, on the 400 km belt map some 180 m everywhere. The beds move with the ground there, so no wrong rock shows.
- Cell by cell, erosion against map: cores 0.0 to 0.6 % of the cells differ, folds 0.0 to 0.2, foreland 0 to 6. Forearc and plateau: faults 1 and 2.

## 5. The mountains

Change over today, mean of the worlds with the zone; worst world in brackets.

| Zone | Median height, planets / regions | Highest hundredth, regions | Relief (90th percentile), regions |
|---|---|---|---|
| Cores | 1.00 / 0.99 (0.92) | 1.00 | 1.01 |
| Folds | 1.00 / 1.00 | 1.00 | 1.00 |
| Inner sheets | 0.99 (0.97) / 1.03 | 1.00 | 1.01 |
| Forearc | 1.00 / 0.96 (0.80) | 0.95 (0.89) | 0.94 (0.85) |
| **Arches** | 0.97 / **0.86 (0.63)** | **0.79 (0.63)** | **0.81 (0.61)** |
| Plateau, two planets | 0.91 | - | - |
| Summit of the map | 1.00 | 0.98 to 1.00 | |

- **Forearc: the softer rock doing its work.** Sandstone over granite there is cut 1.6 times faster. After fault 1's repair the granite shows where it was reached.
- **Arches: too much**, by fault 3.
- **Shale five times faster than broken granite: the direction is sourced, the size is mild.** Stock and Montgomery 1999 ([abstract](http://earthref.org/ERR/42355/)): mudstone 100 to 100 000 times as erodible as granite and metamorphic rock. The Black Hills
  ([abstract](https://studio.m-anage.com/gsa/2013AM/webprogram/Paper231796.html)): shale and sandstone went at about 146 m a million years, the basement after it at 37 (my division of its figures): four times. On flat ground the erosion does little whatever the rock, because it
  goes by slope and water; plains outside the belts move by under 1 %. I did not check dry ground apart.

## 6. The stuck water of seed 71077345

**Two one-cell dams, not a new lake.** The figure is read right after the belt's own erosion, by following the steepest way down on the raw surface. There I get 0.29 and 0.38 of the belt (the builder 0.42 and 0.59, by its own mask). The difference is two hollows: one in the trench behind a sill
of 4 cm (0.084 of the belt), one in the back slope behind 2 cm (0.032). A sill of centimetres decides where a whole valley counts. On the finished land, after the breach and the carve, the share **falls**, from 82 to 75 % of all land. Most of what counts as stuck there lies on carved rivers with a sill of 0.00 m: the reading
itself is that crude. No reason to act (`stuck.txt`).

## 7. With all three on

- **One rock:** town, soil, ore and panel agree on every land cell of 20 worlds. **The drawn map does not:** its rock tint is still the old label and names another class than the panel on 70 to 98 % of the land. Known (GF-9), but larger to see now; the owner should hear it.
- **People on the land:** planets 0.89, 0.87, 0.89, 1.18 (and 0.89); regions 0.79 to 2.11, most over 1. **Places:** as many as before within eight, but only 14 to 59 % of them on their old cell.
- **Goods on planets:** lead and flint on 15 to 45 % of the land, building stone, iron and tin present on all. **On small maps of one rock trade thins out:** on the tropical 1 600 km map 78 % of the land is limestone, so lead, flint and building stone are everywhere and nobody sells them; on forearc maps lead, flint and iron are gone. That follows from the rock.
- **An old project** (`old_project.txt`, two): opened, the land, the rock column, the trade and the factions' figures are the same, on the older label; Recompute keeps them. Regenerated, it gets the new land and towns on the new rock. Its missing keys read as on, as for the other fixes.

## 8. Sources opened

- **Bare shield, 35 %:** Goodwin 1986, table 1, read: 23.6 of 68.4 million km2. Right.
- **The cover's edge:** Geological Atlas of the Western Canada Sedimentary Basin, chapter 2: from a zero edge to "between 3 and 5 km" over "between 600 and 1200 km". Right; 5 m a km is about the steep end.
- **Rock shares:** GLiM's page. Right.
- **Black Hills:** 2 463 m, of them 2 286 sediments. Right. It took a rise far greater than today's height: see fault 3.
- Not confirmed: shale, sandstone and limestone as 50, 30, 20 (the page did not open for me).

## 9. The switch-on table

It names every file the last switch-on touched. To add: fault 1's repair comes first and moves the numbers again (GT-bench on the trial, `AT_CURRENT`, `G1_0`, the `ea0` lines and the seed 31337 premise are to be taken after it); C-8's and this step's owner notes: the drawn map's old rock tint, the arches. **Full suite on the trial tree, all three on: 7830 passed, 14 failed. Every red test is in the builder's table**, none is new (`suite_on.txt`).

## 10. Gates, the switch off

- 48 worlds of mine (256 cells, 150 km to a planet, both orders, belts, cold, the date line on in half, six with the rock processes), base and branch built apart: equal line by line (`many.txt`).
- GT-world: 1 890 lines equal, 7 new (`params.geology_cover`). GT-bench CPU: `terrain=0ea1661af214cc3c civ=6d83c248aadf3130`.
- Full suite: 7 829 passed, 0 failed, 258 ignored, 89 binaries.

## 11. Mutants

Twelve runs, `mutants.txt`: five killed (the cut twice, 1.7 m a metre, a sea 100 m high, more shields, 1 500 m in the forearc), six survive (fault 4), one is the repair and stays green. The unit tests of the two crates were run, not the whole suite; nothing else in it lays the cover.

## 12. Not run

A window, a device, timing, GT-lod, GT-export, GT-info, GT-frame, GT-coast by me, the belt study's own bars again, clippy (the builder's run read only). The sheets: not looked at. Landmarks and caves.

`tools/`: `wire.py` builds my reader into the library's tests and puts the sources back; `v_c10.rs` is the reader (`V_FIX=1` is the repair); `many.py`, `many.rs`, `mutants.py`.

## 13. Recheck of the mend (`8b4c3ee1f` to `dde3e743a`, 2026-12-23, evening)

**MERGE. Nothing has to be mended before the go-live.** Sections 1 to 12 are from before the mend; its tools are now fitted to the mended code (`V_FIX` is gone). Records: `recheck.txt`, `recheck_mutants.txt`. Measured on the branch itself, not the trial tree.

| Arches, today > new | Highest hundredth, m | Median, m | Bare basement |
|---|---|---|---|
| my 1 600 km | 1 960 > 1 894 | 360 > 310 | 9 % |
| my 3 200 km | 1 956 > 1 935 | 694 > 723 | 12 % |
| my 6 400 km | 4 353 > 4 312 | 1 577 > 1 523 | 100 % (on a shield) |
| seed 810621 | 1 254 > 1 248 | 256 > 196 | 11 % |
| **new:** seed 6037, 1 600 km | 3 908 > 3 852 | 473 > 432 | 50 % |
| **new:** seed 6053, 800 km | 1 918 > 1 791 | **352 > 222** | 25 % |

- **The basement shows where it should.** By lift, on five of the six maps (the sixth stands on a shield): under 50 m 0 to 1 % bare, 400 to 800 m 33 to 97 %, over 1 500 m 100 %. Speckle inside the zone 0.0 to 0.2 % on regions.
- **2.2 m for each metre: the right use, the wrong word.** The Black Hills figure is rock lost for each metre the uplift *stands* today, not for each metre it was lifted (that would be about 0.7). The belt's envelope is such a standing height, so the number fits. The comment and `WORN_PER_LIFT` should say so. Lifted by nothing, an arch only loses
  what old country loses; a negative lift counts as 0; very high (3 000 m and more) it is bare basement and cannot go wrong. The belt's own cut comes on top, so the total is somewhat over the source's.
- **Small: "at most 2 km of cover" does not hold everywhere.** The cover is read at the cell, the belt drew the arch by the cover elsewhere on its front. On my 3 200 km map the arches wear 2.5 to 3.9 km in the middle, and those lifted 800 to 1 500 m are bare on 16 % only. `min(BASEMENT_COVER_KM)` would mend it; it moves land, so it belongs with the erosion's two beds (section 1, fault 2).
- **The bed met is the bed shown:** forearc 0.0 to 1.0 % of the cells differ (5 to 85 before), interior 0.00 to 0.02, folds and cores 0.0 to 0.6, arches 0.0 to 3.3, foreland up to 3.9. What is left is the two beds; the plateau of planet 1618 keeps its 15.6 %.
- **Mutants:** of my six survivors five are killed. One still lives at its call: S14 handing on the ground with its volcanoes (the new helper is tested, its use is not). Of three new ones two are killed; **one lives: S4k not handing on the lift**, which is the arches' whole mend. One assertion in the belt test would hold it.
- **Switch off:** my 48 worlds and GT-world's 1 890 lines equal the base; 7 new lines, the switch's own.

Not run: the full suite (as asked), clippy, the baselines, a planet but one, the sheets.
