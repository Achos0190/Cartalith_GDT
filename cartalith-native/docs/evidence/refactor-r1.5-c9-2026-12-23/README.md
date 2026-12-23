# C-9: a caldera that collapses below the sea stays there

2026-12-23, branch `r1.5-c9` on `r1.5-merge8` (`212c0a06c`). Not pushed. One switch, `WorldParams::collapse_below_sea`, **off in both defaults and without a `PARAMS` row** (D-2). The owner has seen the sheets: "Yes, but shallower", at most 300 m
(Ruling LC item 51). All figures are from this lane's own runs, quick release build, CPU, 2 048 cells wide.

- **On, a caldera floor that fell below the sea is a bay where the rim is open and a lake where it is closed.** Until now it came back as a flat plain one metre above the sea.
- **12 of 20 worlds have such a floor,** three of them with only 1 or 2 cells. No other land moves but by the rivers.
- **Ice and fjords are not served by this,** see section 4.

## 1. The cause, in the live order

As the row says, in both orders. The coast hold (S24) keeps what was land at S12; the collapse (S13) comes after. **Behind it stood a second fault that the hold had hidden:** the collapse subtracts the drop of the cone as it was
stamped, but by then the ground has been pressed under the world's ceiling and levelled, and cones stand on each other, so each takes its drop from the same ground. The floors lay 5 km under the sea in the median of the archipelago, 7.8 km at most
(34 km on a planet 2 400 km round). Simply letting them go would have shown that.

## 2. What was changed

| Where | What |
|---|---|
| `volcano_kinds::calderas_below_the_sea`, called by S13 | finds the cells inside a caldera's rim that the collapse took under the sea, over a planet's date line too, and takes them out of the hold. **A flank that sank a few metres outside the rim is coast and stays held** (two of the 20 worlds have only such cells: nothing changes there) |
| `volcano_kinds::settle_calderas`, called by S24 | the depth: floors down to 100 m keep theirs, the deepest of the world comes to 300 m, the rest lie between by the logarithm of their own depth, so the order holds. In S24 and not in S13: moved there, the sea floor changed the first climate and with it nearly every land cell a little |

The sea half of such a caldera, today a pit kilometres deep, gets the same depth; sea floor that was deeper before stays.

Real ones: Krakatoa about 250 m ([history.com](https://www.history.com/topics/natural-disasters-and-environment/krakatoa); a secondary source), Santorini 290 and 385 m ([Nature Geoscience 2024](https://link.springer.com/10.1038/s41561-024-01392-7)), Toba 505 m
([lakepedia](https://lakepedia.com/lake/toba.html)) and Crater Lake 594 m ([USGS](https://www.usgs.gov/volcanoes/crater-lake)), both from the water's surface.

## 3. The 20 worlds, live order

`worlds.txt`. Worlds not listed do not change at all.

| World | Calderas below the sea, their cells (before: all at 1 m) | On: sea, lake, land cells | Usual depth by caldera, m | Towns |
|---|---|---|---|---|
| Archipelago 24601 | 7, 2 736 | 2 727, 0, 9 | 186 to 275 | 42 > 42, 13 moved |
| Island world 8 | 11, 2 895 | 790, 2 092, 13 | 180 to 259 | **28 > 23**, 6 moved |
| 74259, supercontinent (a supervolcano) | 1, 1 800 | 0, 1 783, 17 | 13 | 42 > 43 |
| 4242, 150 km | 3, 537 | 0, 537, 0 | 192 to 253 | 40 > 40 |
| 11003, 400 km | 2, 410 | 408, 0, 2 | 115 and 258 | 40 > 39 |
| 58445, 1 600 km | 6, 341 | 338, 0, 3 | 146 to 270 | 28 > 29 |
| 50538, 2 400 km round | 4, 181 | 181, 0, 0 | 219 to 275 | 17 > 15 |
| 90073 | 1, 138 | 138, 0, 0 | 274 | 45 > 43, 4 moved |
| 82166, 1 600 km | 2, 22 | 22, 0, 0 | 213 and 237 | 48 > 48 |
| Three planets of 40 075 km | 1 or 2 cells each | | | the same |

- **The land outside:** the median land height rises by at most 12 m (island world 8, because the plains are gone); the sea level is the same everywhere. What else moves is cells below rivers that no longer cross the old plain, on the 150 km map 2 085 cells by more than a metre.
- **Water:** no town stands in water, no river ends in a hollow (0 on all worlds before and after), no channel lies in a sunk floor. The water map calls each closed one a lake and each open one sea.
- **Towns:** they go where flat ground went. On island world 8 two stood on the old floor; the others stood on ground whose shares changed with it. Harbours 19 to 14.
- **The reference's order,** three worlds (`reference_order.txt`): the same floors, 43 > 43, 26 > 24 and 40 > 40 towns.
- **Sheets** (`sheets/`, `sheets.txt`): made by the app's own tile route with its rivers, judged by script, not looked at.

## 4. Ice and fjords: not the same fix

**The coast hold is not what keeps fjords from opening.** On the 20 worlds and three maps at 66 to 74 degrees ice takes at most 8 cells of a world below the sea, by at most 1 m; let through the hold, that is what one would see. The ice pass cuts only above
the snowline and only as fast as the ground falls, so it stops at the shore. A fjord needs ice that flows on below the snowline as a tongue, and that digs deeper than its own mouth. The tool "Carve fjords" (`cartalith_terrain::fjord`) does the second by a mask. Its row in `OUTSTANDING_WORK.md` stays,
with this cause instead of the old one; `stage_graph.txt` says so too.

## 5. Tests and gates

- `volcano_kinds::tests` (two), `stages::relief::tests` (the date line: none of 250 small planets had such a caldera on it), `engine_it/caldera_sea.rs` (whole worlds, both orders, a planet). 16 mutants, all red (`mutants.txt`).
- Switch off, against merge8's record (`gates.txt`):

| Gate | Result |
|---|---|
| Tests, 0 failed | hydrology 94, terrain 644, engine 436 (JS goldens, layering, stage graph), civ 1 617, knowledge 100, `cartalith-godot` 2 568 |
| Stage graph with trace; stage references, both orders | 15; 13 |
| GT-bench CPU, planet, GPU; GT-lod, GT-export, GT-info | the values of merge8, each |
| GT-world | all 1 897 lines equal; 7 new, the switch itself |
| GT-coast | 0 of 90 differ |
| GT-switch | one line more in the app's and the engine's dump: `collapse_below_sea: false` |
| GT-base; GT-save, io route | 7 and 5; inside `cartalith-godot`. The app route was not run: no key was added |
| Clippy, capped | 986 warnings (984 on the switch-on of the date line), no error |

## 6. Left

- **The switch-on**, as LC-32's: default, hidden row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`; the owner wants it live together with the sediments. GT-bench and the other records that hold an archipelago or an island world will move.
- **A flooded caldera is no landmark:** `landmark::pool_volcanic` asks for land at the vent, so a bay like Santorini's gets no pin. Small.
- **A closed one is a lake to the water map but is drawn in the sea's colours,** pale edge included, as every inland basin below sea level is.
- **Calderas above the sea keep the too large drop** (section 1). Not measured further; its own row if wanted.
- Not run: the full suite, GT-frame, a window, a device, timing.
