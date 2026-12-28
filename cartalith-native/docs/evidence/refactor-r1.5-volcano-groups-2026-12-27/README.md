# Volcanoes on top of each other (C-11, second part), and the sea floor's open points (C-13), 2026-12-27

Branch `r1.5-volcano-groups`, worktree `C:/cw/pile`, cut from `b9158ca2d`. Local commits, not pushed. **Everything is off** (D-2): the rule for groups stands behind `volc.height_limit`, which it completes, and the rest behind `sea_floor_earth`.
Sections 1 to 5: the groups. Sections 6 to 13: what the second check (`refactor-r1.5-sea-depth-verify-2026-12-27/`) asked for.
The owner, 2026-12-27: *"Yes, limit groups too"*.

Measured on the volcano lane's 47 worlds (`tools/piles.py`) and with the independent check's own bar on its 42 (`tools/v14.rs`, `tools/piles_v14.py`, and its `piles.py` unchanged: `measure/piles_checker_bar.txt`). "Before" is the height limit with the sea floor, as the last round left them.

## 0. For the owner

| Sheets (`sheets/`) | |
|---|---|
| `9601`, `9104`, `7106`, each `_sat` (Satellite relief) and `_nat` (Natural Vibrant) | Three columns: today, before this round, after it. Rows: the map, the region, one group near by |
| `sea_satellite.jpg` | Satellite relief's sea on two island maps, today beside the settled floor, and an ordinary map (section 12) |
| `profiles.png` | A cut through the group of 9601 and that of 9104: the ground before the volcanoes and the three states |

All frames come from the app's own library and were judged by script (`measure/sheets.txt`), not by eye.

## 1. The rule

**Volcanoes that overlap share the height their kind may reach.** Where one stands `a` high and another `b`, and the kind may reach `R`, the two stand `a + b - a*b/R` high: each new cone fills a share of the room that is left. Never over `R`, and never lower than the higher of the two.

- **Stratocones** share 4 900 m, **shields** 10 200 m. A stratocone on a shield shares the shield's 10 200 m.
- **Scoria cones** share 424 m (their rim) with each other only, and stand in full on what is under them.
- **Craters stay open.** Cones are joined as if their craters were filled to the rim; then the hollows, joined by the same rule, are cut out of the whole. So a caldera cuts an older cone, and no neighbour fills a crater, whichever is older.
- **The order does not matter**, so age needs no part in it: the same group in any order is the same land to 1e-12.
- **One volcano alone keeps every bit**, and so does a world without overlap (9602).
- **Real high ground is not limited.** The rule sees only what the volcanoes add; a cone on a range stands as high over the sea as the range lets it.

**Why not the higher of the two surfaces?** It was built and tried as a mutant: a cone no higher than the flank it stands on vanishes in it, and a crease runs where the two meet. **Sources:** Kilimanjaro, whose 4 900 m are the limit, is itself a group of three cones (Geological Society of London), so the figure is right for a group; Mauna Kea stands on Kohala's flank and Mauna Loa on its older neighbours, and rise from there (USGS). **The formula is a judgement:** the simplest smooth one that keeps the bar, forgets the order and leaves a lone cone alone.

**What follows the joined land:** the young cones lifted for the ice and laid back (K7, K8), the calderas cut in S13, the domes, the thickness of the volcanic rock, furrows and lava, which read the finished ground. Code: `cartalith_terrain::volcano_piles`, used by both placers, `young_cones` and `volcano_kinds`.

## 2. The bar

Summit above the middle height of the ring round the foot.

| | 42 worlds, the check's bar | 47 worlds |
|---|---|---|
| Stratocones whose volcanoes add over 4.9 km themselves | 68 > **0** (most 7 931 > 4 761 m) | 41 > **0** (most 7 931 > 4 849 m) |
| Stratocones that stand over 4.9 km above the ring | 99 > **58** of 412 (most 14 734 > 11 685 m) | 86 > **50** of 401 (most 10 249 > 8 834 m) |
| Shields that stand over 10.2 km | 0 > 0 of 218 | 0 > 0 of 156 |
| Scoria cones over 735 m above their ring | 62 > 42 of 571 | 45 > 30 of 534 |

**Every summit still over the bar stands on ground that was high before the volcanoes came.** `measure/piles_checker_worlds.txt` and `measure/piles.txt` split each into what the volcanoes added and how high the old ground stood above the ring.
- **5510, the highest: 14 734 > 11 685 m.** The volcanoes add 4 230 m; the ground under the summit already stood 7 455 m above the ring, which lies 5 206 m under the sea.
- **By group, 47 worlds:** 27 > **0** stratocone groups add more than the bar. 60 summits on 22 worlds stand over it for the ground's sake: five each on 7102, 7106, 9104 and 9601; four each on 7107, 9103, 9604 and 9612; three each on 7108, 9101 and 9603; two each on 7101, 9110, 24601 and 483920; one each on 7103, 9109, 9301, 9419, 9602, 9608 and 123456. On 24601, 9419 and 9612 part of that ground is a ring that sank in the levelling after the volcanoes.
- **Scoria cones, the 30 left:** 22 stand on a stratocone or shield, 8 on high open ground. None is over 735 m of its own. (Before: 45 by this measure, 37 by the check's first one.)

**With the slider of section 6**, which makes the sea of a "volcanic" map an eighth deeper, the counts are: stratocones over the bar 99 > 59 of 412 (most 11 685 m) and 86 > 48 of 401 (most 9 185), of their own **0 and 0**; shields 0 and 0; scoria cones 62 > 44 and 45 > 29 (`measure/piles_final*.txt`).

Pairs of the 357 groups of two and more: the summit is 392 m lower in the middle, 1 992 m at p90. 9601's group 7 457 > 6 042 m above the sea, 9104's highest 6 808 > 4 969 m. **No new cliffs:** the largest step between two cells of the two profiles is 542 > 547 and 757 > 756 m.

## 3. The islands

| Volcanoes above the sea | Today | Limit alone | With the sea floor | Groups limited too | **And the slider (section 6), as it stands now** |
|---|---|---|---|---|---|
| 47 worlds, 1 091 volcanoes | 504 | 357 | 554 | 525 | **522** |
| the 15 "volcanic" worlds, 598 volcanoes | 186 | 67 | 222 | 199 | **184** |

As many as today. The check's 42 worlds: 499 today, 481 now, of 1 201. What is lost are cones that stood above the sea only on each other's shoulders.

## 4. Other land and towns

- **Far land stays** (42 worlds, after against before): over 50 km from every cone 0.00 m in the middle and at most 1.3 m at p95; single cells up to 662 m where a river takes another bed (5514). 8 612 land cells on cones become sea, 3 off them.
- **Towns:** 52 of 1 416 stand elsewhere, 36 of them more than 10 km away. None on seven of the eight ordinary maps, 3 on 5514.

## 5. Checks

- **With everything off every gate has its value from after C-7** (`measure/gates_off.txt`): bench CPU, GPU and planet, tiles, export, info; stage references 5, fh_r2 7, g1 5, knowledge fixtures 1; GT-world 1 953 lines, 28 of them the four switches on seven routes.
- **Tests:** terrain and engine whole, 1 154 passed, none failed. Clippy: nothing on this lane's lines.
- **Mutants:** 28, one per rule, constant and wire, all red (`measure/mutants.txt`). Two were green at first. One volcano sent the long way gave the same bits on every shape stamped today, so its test now holds a cell whose sum rounds. And the young cones lifted and laid by the wrong metres nearly cancel in a finished world, so the metres have a test of their own.

## 6. The "Ocean depth" slider works again

**At its default (0.60) the mean depth is Earth's, 3 682 m, and elsewhere the settled depth is scaled in proportion**: by 0.625 at 0, 1.125 at 0.80 (the "volcanic" kind of map stands there) and 1.25 at 1, the ratio the slider always stood for (`relief::ocean_depths`, 0.5 + 0.5 x). Every depth, the line where trenches begin and the deepest place are scaled alike, so no cell changes sides and the coast stands. Volcanoes are stamped afterwards and count from the floor that results.

In the app, 7106, mean depth of the sea at 0, 0.3, 0.6 and 1 (`measure/slider.txt`): 24.6, 27.2, 29.9 and 33.4 km today; **2.3, 3.0, 3.7 and 4.6 km** settled. The coast still differs a little between the four in the finished map (under 1 % of the sea), because rivers and rain follow the depth.

## 7. The settled floor is a fact stored with the world

`WorldState::sea_floor_settled`, saved with the ground as `volcanoes_aged` is, only when true. `sea_floor_earth` says how the *next* world is made; whatever reads an existing world reads the record. A project without it, an imported height picture and an HTML save are not settled; a cut-out keeps its parent's record.

In the app's own library, on copies of the two old projects:

| | |
|---|---|
| Opened with the switches on, not generated again | 18 styles and 2 views **the same to the pixel** under the limit and the floor, both projects. With lava course on too, 0.03 % of Satellite relief on one: lava, which is drawn |
| Generated again | The floor is settled, the record is true; saved, reopened, saved again: **no entry of the archive differs** (41 and 51) |
| The new save opened with the switches off | Same pictures: the record colours the sea, not the switch. Generated again, it is an unsettled world and says so |

At the switch-on `sea_floor_earth` can go into `R15_FIXES` like the others.

## 8. Who reads the depth

Mended, all by the record: the ocean currents' shelf and the tides (they took the depth as a share of the height, so the whole settled sea was shelf), the New World preview, `infer`, both imports, cut-outs, all looks and the height view. **Left:** the region export's tile, the thumbnails and the sediment under the sea.

## 9. Temperature

Land off the volcanoes, today against everything on, 42 worlds (`measure/temperature.txt`): p95 over 0.26 °C on 13 of 34 before, on **9 of 42** now.

| World | p95 °C | Of it the height of the land itself | the currents |
|---|---|---|---|
| 9419 | 10.49 | 10.41 | 0.28 |
| 9604, 9414, 9108 | 0.58, 0.55, 0.52 | 0.61, 0.54, 0.55 | 0.07, 0.05, 0.13 |
| 5525, 9203 | 0.43, 0.29 | 0.17, 0.10 | **0.36, 0.21** |
| 9103, 7106, 5523 | 0.42, 0.39, 0.34 | 0.43, 0.39, 0.34 | 0.01 |

- **The side effect was the currents' shelf** (section 8); mended. No sea level or height frame moves, and cells that turn from sea to land or back are not in these figures.
- **What is left is right.** *Height:* the wear of the rivers works down to the bed in front of a coast, not to the sea's surface (`stream_power_kernel`; so it is on every map). A bed 20 to 40 km down pulled river mouths down with it, and the land behind rose as the load went. With Earth's depth both are weaker: on 9419 land within three cells of the sea stands up to 2.2 km higher (p95) and the land behind it 121 m lower in the middle; on the others 5 to 58 m lower. The air is as much warmer or colder as the height says. *Currents:* where the sea is shallow by the coast they are now weaker, as on an ordinary map; today such maps have no shelf at all.
- Rain: p95 at most 0.17 of its scale.

## 10. New land at the coast

**Not specks and not a filling fault: the land rises as it is worn away** (the isostatic rebound of S19a), a few metres, broadly, and with it the sea bed beside it. On six worlds it lifts as many sea cells out of the water today (7 339) as over the settled floor (7 003). The rivers' cuts then drown fewer cells again, because they no longer reach for a deep bed (10 126 > 4 668 land cells), and `coast_hold` has fewer to put back (6 056 > 2 722). So more of the risen shore stays.

Share of the land that was sea before the later stages, today > now (`measure/new_coast.txt`): 5501 2.71 > 3.01 %, 5504 0.69 > 1.56, 5508 0.52 > 0.85, 5513 0.18 > 0.48, 7106 0.76 > 1.84, 9103 4.19 > 4.95, 9108 0.91 > 1.68, 9419 1.62 > 3.87. At least 90 % of it touches the old shore, 2 to 5 m high where the water was 2 to 7 m deep. Islands of one cell in all: 5 > 4, 8 > 8, 32 > 34, 55 > 62, 3 > 1, 6 > 7, 12 > 11, 4 > 3. Nothing was mended.

## 11. Planet 9419's river steps

River cells that climb over 50 m to the next: 4 today, 6 with the limit, 8 with everything (worst 778, 2 899 and 1 968 m). **These switches cannot avoid it:** the last river carving (`cartalith_hydrology::carve_network`) lets one river's valley cut a cell of its neighbour below that river's own next cell, and which cells it hits changes with any change of the land. Over all 42 worlds it is 245 today and 244 now.

## 12. Satellite relief's sea

**The grey is the true depth in Satellite's own palette.** `darkest_depth` only gives a settled sea the scale an ordinary map has: the last colour at 6.5 km under a 9 km peak. Without it the sea would be drawn as shallows, dark all over. At the same share of that scale the middle lightness (0 to 100) differs from the ordinary map 24601 by at most 2.4, today and settled alike (`measure/sea_satellite.txt`).

**Not every island map changes:** 5523 goes from dark (32) to grey (40), because its sea of 21 km filled a third of a range of 58 km. 7106 is as grey today (41) as after (40).

## 13. Checks of sections 6 to 12

- **Mutants:** 21, one per rule and wire of sections 6 to 8, all red (`tools/mutants_floor.py`, `measure/mutants.txt`).
- **Harness:** the 42-world run was made just before the record was built in; three worlds run again with the committed code are the same line for line.
- **App runs** (`tools/app.sh`, the app's own library with the switches from the environment, headless, scratch `APPDATA`, copies of the projects).
- **After `claude/codebase-refactor` (`189c648bb`) was merged in, with everything off:** every gate has its known value (`measure/gates_off_merged.txt`). GT-world has 1 960 lines: the 1 925 of C-7 the same, 28 for the four switches on seven routes, and 7 new ones, `ws.sea_floor_settled`, false on every route.
- **Tests on the merged tree:** engine 468, terrain 693, climate 70, civ 1 664, the app's library 1 660, its settings 68, `render_it` 552, none failing. Clippy: nothing on this lane's lines.
- **Line pins** (`layering.rs`): set to the exact count of the merged tree, each with its reason. The other branch had lowered the pins to its own count, which showed 50 lines of this lane that had fitted under the old ones.

## 14. For the switch-on, and lines for the documents

- `sea_floor_earth` joins `R15_FIXES` with the others; nothing else is needed for old projects (section 7). Limit, floor and crater rule go on together. Lava course and lava style show in existing projects at once.
- **`STATUS.md`:** "C-11 (one volcano and groups), C-12, C-13, the lava course and the lava of each style are built and checked, all off, waiting for the switch-on (`refactor-r1.5-volcano-groups-2026-12-27/`)."
- **`OUTSTANDING_WORK.md`, new:** "`carve_network` lets a river's valley cut a neighbour river's cell below that river's next cell; worst on coarse planets (9419: 4 steps over 50 m, the switches make it 8; 245 on 42 worlds)"; "`stream_power_kernel` wears rivers down to the sea bed, not to the sea's surface, on every map"; "the region export's tile, the thumbnails and the sediment read the sea as a share of its height"; "a lava flow does not end at a lake". **Closed once on:** "the sea floor is read at the land's metre scale".
