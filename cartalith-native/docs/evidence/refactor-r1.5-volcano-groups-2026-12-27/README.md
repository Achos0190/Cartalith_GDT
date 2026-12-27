# Volcanoes on top of each other (C-11, second part), 2026-12-27

Branch `r1.5-volcano-groups`, worktree `C:/cw/pile`, cut from `b9158ca2d`. Local commits, not pushed. **Everything is off** (D-2): the rule stands behind `volc.height_limit`, which it completes.
The owner, 2026-12-27: *"Yes, limit groups too"*.

Measured on the volcano lane's 47 worlds (`tools/piles.py`) and with the independent check's own bar on its 42 (`tools/v14.rs`, `tools/piles_v14.py`, and its `piles.py` unchanged: `measure/piles_checker_bar.txt`). "Before" is the height limit with the sea floor, as the last round left them.

## 0. For the owner

| Sheets (`sheets/`) | |
|---|---|
| `9601`, `9104`, `7106`, each `_sat` (Satellite relief) and `_nat` (Natural Vibrant) | Three columns: today, before this round, after it. Rows: the map, the region, one group near by |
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

Pairs of the 357 groups of two and more: the summit is 392 m lower in the middle, 1 992 m at p90. 9601's group 7 457 > 6 042 m above the sea, 9104's highest 6 808 > 4 969 m. **No new cliffs:** the largest step between two cells of the two profiles is 542 > 547 and 757 > 756 m.

## 3. The islands

| Volcanoes above the sea | Today | Limit alone | With the sea floor | **Groups limited too** |
|---|---|---|---|---|
| 47 worlds, 1 091 volcanoes | 504 | 357 | 554 | **525** |
| the 15 "volcanic" worlds, 598 volcanoes | 186 | 67 | 222 | **199** |

Still more than today. What is lost are cones that stood above the sea only on each other's shoulders.

## 4. Other land and towns

- **Far land stays** (42 worlds, after against before): over 50 km from every cone 0.00 m in the middle and at most 1.3 m at p95; single cells up to 662 m where a river takes another bed (5514). 8 612 land cells on cones become sea, 3 off them.
- **Towns:** 52 of 1 416 stand elsewhere, 36 of them more than 10 km away. None on seven of the eight ordinary maps, 3 on 5514.

## 5. Checks

- **With everything off every gate has its value from after C-7** (`measure/gates_off.txt`): bench CPU, GPU and planet, tiles, export, info; stage references 5, fh_r2 7, g1 5, knowledge fixtures 1; GT-world 1 953 lines, 28 of them the four switches on seven routes.
- **Tests:** terrain and engine whole, 1 154 passed, none failed. Clippy: nothing on this lane's lines.
- **Mutants:** 28, one per rule, constant and wire, all red (`measure/mutants.txt`). Two were green at first. One volcano sent the long way gave the same bits on every shape stamped today, so its test now holds a cell whose sum rounds. And the young cones lifted and laid by the wrong metres nearly cancel in a finished world, so the metres have a test of their own.
