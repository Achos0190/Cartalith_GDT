# Independent check of `r1.5-sea-depth`: the sea floor, the held curve, and the mends (2026-12-27)

Checked: `e03209ca0` (code) and `b9158ca2d` (evidence), by someone who did not build them. No product code changed; every patch was for a scratch build and was put back.
42 worlds at the app's defaults (25 of my own, 17 of the builder's), four arms each: off; height limit (h); limit and sea floor (hf); limit, floor, lava course and crater rule (all). `measure/tables.txt` has every table.
The owner has since decided that groups of overlapping volcanoes are limited too (`r1.5-volcano-groups`); that is not judged here, only counted (section 2).

## Verdicts

| Switch | Fit to go live? |
|---|---|
| `sea_floor_earth` | **Yes, once the settled floor is stored with the world** (section 6). A default alone would draw old projects in wrong colours |
| `volc.height_limit` | **Yes, together with the floor and the crater rule.** The side effect of the first round, the changed curve, is gone. Groups: their own lane |
| `civ.crater_keep_out` | **Yes**, and never without it when the other two are on |
| `volc.lava_course` | **Yes** |
| `lava_style` | **Yes.** Night and Tanaka relief pass now |

## 1. All five off

Every gate has its value: bench CPU, GPU and planet, tiles, export, info views (`measure/gates_off.txt`). Stage references 5, `g1` 5, `fh_r2` 7, knowledge fixtures 1. GT-world: 1,953 lines, 28 of them new, the 1,925 old ones the same.

## 2. Heights: one volcano and a group

**Both figures were true.** The limit holds for each cone's own height (0 of 1,201 cones on my 42 worlds are over it, 797 today), but cones are stamped on top of each other and nothing limits the sum.
`tools/piles.py` counts it from the rows of `v14.rs`; use the same for the groups (`measure/piles.txt`, per world).

| Stand over their limit, from the middle of the ring round the foot | Off | Limit | Limit and floor |
|---|---|---|---|
| Stratocones, 412 | 284 | 166 | **99** (14 with no other cone on their summit) |
| Shields, 218 | 30 | 3 | 0 |
| Scoria cones, 571 | 377 | 98 | 62 |

- **The highest is 14.7 km, not 10.3** (world 5510, "earth", 350 km across: summit 9,528 m above the sea, four cones of 3.5 to 4.6 km on one summit, the sea floor beside them 5.2 km deep). The 10.25 km is the highest of the builder's 47 worlds (9601: 82 of 401 stratocones).
- Ordinary maps have groups too: 5514 piles 6.2 km, 5519 6.0 km.

## 3. The sea floor

- **Depths:** the deepest cell lies at 5.1 to 10.9 km on all 34 maps with a World Structure (9.8 to 77 km today), nothing is under 11 km (up to 98 % of the sea today). Mean on two worlds 3,673 and 3,680 m (Earth 3,682).
- **The coast:** 0 cells change sides at the step, on all 42 worlds, and no land cell moves by a bit. Later, before the rivers, 5 cells next to volcanoes do on 3 worlds.
- **No step, and the order stays:** on 7106 and 5523 the new depth is one factor times the old one within 2 % for 95 and 99 % of the finished cells, rank correlation 0.9995 and more, and the 20 deepest cells are among the deepest of today.
- **Ordinary maps:** all 8 equal the limit alone in every printed figure; 24601 to the pixel in both looks and to the last inhabitant.
- **Colours** (`measure/sea_colours.txt`; 7106, planet 5523 and ordinary 24601, all 18 styles, screen, tiles, export): the three agree in every style; the 3D view's tiles equal the 2D ones. The settled sea runs through the same colours as an ordinary map's; today it is nearly one flat shade in eight styles. The height and flow views too.
  **What the owner will see and the README does not say:** the deep sea of island maps turns from dark to grey in Satellite relief (lightness 24 to 44), and gets lighter with depth in Night, Tanaka relief and Nautical. That is how these looks draw every ordinary map today.
- **New land from the later stages, "about 0.3 % at the mouths": true for the two worlds named, too narrow in general.** Against today, off the volcanoes, it is 0 to 1.3 % (7106 1.3 %, 5504 1.0 %). These stages always make land: 5508 0.52 > 0.82 %, 5513 0.18 > 0.48 %, 5501 2.71 > 2.46 %. Sensible: the sea there was 2 to 10 m deep and the land is 1 to 11 m high. "At their mouths" is loose: under half of the cells lie within 3 cells of a drawn river. It is a fringe on the coast, not a sprinkle of islets: new one-cell islands 27 against 24 today on 5508, 30 against 11 on 5513, 6 against 2 on 9103, 1 against 3 on 7106.
- **Climate:** the README's range (temperature p95 0.1 to 0.26 °C, three worlds) is too small. It is over 0.26 °C on 13 of 34, mostly 0.3 to 0.5; and 10.8 °C on planet 9419, whose cells are 11.7 km wide and whose valleys are cut elsewhere (land p95 1,531 m). Rain p95 at most 0.17.
- **The "Ocean depth" slider no longer does anything to the depth.** World 7106, slider 0 to 1: mean 20.4 to 27.7 km without the floor, 3,647 to 3,639 m with it, the deepest even a little less (`measure/slider.txt`). The README does not say so. The slider should set the share, or go.

## 4. Islands

504 > 357 > 554 of 1,091 and 186 > 67 > 222 of 598 are right, recounted from the raw rows. My 42 worlds: 499 > 303 > 555 of 1,201.
**They are real cones:** 65 new islands of 4 cells and more; 64 have their top on a volcano; middle top 1,156 m, middle mean height 468 m. One is flat (5 cells, 10 m).

## 5. The held curve, and why towns move

- **Far land is still:** with the limit no land cell off the volcanoes differs by more than 0.09 m when the climate starts, on 42 worlds, and none changes sides.
- **The 16 of 355 are explained.** They are exactly the towns that moved in my first round when only the volcanoes were lowered and the curve was not (24601 0, 123456 6, 5516 3, 5518 1, 5519 6). Rain alone moves 5 of the 6 on 5519 and 4 of the 6 on 123456.
- **606 of 1,064 is the floor's own effect, not a normalisation** (`measure/why.txt`, eight worlds: today's world with one part of the new one put in): 5505 33 of 47 in all; the sea's depth alone 12, the changed coast alone 11, rain and temperature alone 6. The one world-wide score I suspected, a landmass against the best of the world, moves none: held at today's values the same towns move.
- **9419:** the river step is older (778 m, 4 steps over 50 m, all off) and comes from the last river carving. But the switches add to it: 4 > 6 > 8 steps, worst 2,899 and 1,976 m. Over all worlds 245 > 235 > 246, as claimed.

## 6. For the switch-on

1. **Crater rule with the other two:** confirmed. Towns in or by living craters: 1 today, 9 with limit and floor, 0 with all.
2. **"A hidden key, as C-7's" is not enough.** C-7's key is in `R15_FIXES`, which opening a save turns ON: the old test project says `volc.young_after_ice: true` after opening and saving, over its old ground. Done the same way, an old project's deep floor is read as settled: opened and drawn, 12 of 18 styles and both views change; in Satellite relief 90 % of the map, its mean brightness from 74 to 89 of 255.
   A key that loads as off (`LOADS_WHEN_ABSENT`) is wrong too: generated again, such a project gets lower volcanoes over a deep floor, and its islands sink.
   **It needs a fact of the ground**, saved with the world as `volcanoes_aged` is (`geology_save.rs`), which `Npr::sea_floor` and `FieldRefs::sea_floor` read in place of `params.sea_floor_earth`; and off for a world loaded from the HTML app or imported.
3. **Opening, drawing, generating again and saving** with everything on worked on both old test projects, and the saved one opens again; the seven places it cannot fit are the same as with everything off.
4. **Lava course and lava style are drawn, not generated:** existing projects show them at once, not only when generated again.
5. Readers that cannot tell: the README's list (region export's tile, thumbnail, currents, tides, sediment) lacks the New World preview (`preview::encode_heights`) and `terrain::infer`. The currents matter most: at a sea level of 0.84 all of the settled sea counts as shelf (`depth / 0.12`), so they weaken.

## 7. Lava

- **1 of 737 climbs** over 50 m (80 m, 5516), 0 over 100: confirmed, height read every tenth of a cell. Today 117 of 537.
- **Styles** on world 5505, everything on, three places: Night 12.9, 7.4 and 11.1, Tanaka relief 7.4, 11.6 and 18.7 from their own ground (bar 6). At the first place Imhof, Vintage atlas, Blueprint, Ink wash and Atlas are 4.5 to 5.1 in the middle, 20 to 32 at the upper tenth: visible, a little under the bar.
- **Satellite relief is identical** on screen, tiles, export and close up. 3D equals 2D in all 18.
- Not measured: how far Atlas, Imhof, Nautical and Vintage atlas moved from the version before.

## 8. Sheets, time, own reverts

- **Sheets:** I drew all frames again with my own library and ran the builder's composer on them: the 8 three-column sheets and the 10 style sheets are equal to the bit, so columns and labels are right.
- **Time** (seconds, middle with least and most; two other lanes were running): off and with everything on:

| | Land, 1,024 cells (5 runs) | Civilisation | Land, 2,048 cells (3 runs) | Civilisation |
|---|---|---|---|---|
| 24601 | 2.38 (2.28..2.58) > 2.41 (2.35..2.74) | 5.00 > 4.91 | 9.60 (9.25..10.13) > 10.06 (9.95..10.68) | 8.34 > 8.55 |
| 7106 | 3.32 (2.91..3.40) > 3.39 (2.98..3.41) | 4.95 > 4.97 | 12.78 (12.18..12.99) > 12.86 (12.37..12.94) | 5.64 > 6.02 |
| 5523, a planet | 4.44 (4.35..4.49) > 4.38 (4.25..4.53) | 1.92 > 1.47 | | |

  At most half a second at 2,048 cells; at 1,024 it is lost in the spread.
- **Own reverts**, each beside a green control: 6 of 6 red (`tools/own_mutants2.py`): trenches cut flat, shore not held, sea level solved again, curve fitted again, frame from the lowered volcanoes, looks reading a settled floor as an old one.

## Not run

The full test suite (the coordinator runs it); 2,048 cells for anything but time; a device; an imported heightmap and an HTML save (read in the code only); pictures judged by eye.
