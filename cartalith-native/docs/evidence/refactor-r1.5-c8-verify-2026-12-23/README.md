# C-8 checked apart: the civilisation reads the world's rock (2026-12-23)

Branch `r1.5-c8` (`01190c817`, `1f4b64a01`) against its base `1f47f6cdf`. Checked on `r1.5-c8-verify`; no source changed here.

**Verdict: MERGE with both switches off. Fault 1 must be mended before the switch goes on.** Switch-on: not yet (section 2).

## 1. Faults

1. **A civilisation made on the column loses its rock at Recompute when the switch is off** (`switch.txt`). `compute_civilisation`:
   `opts.rock_column && column && keep.is_none_or(|k| k.rock_column)`. The live switch still counts for a kept layer, so with it off a layer on the
   column goes back to the label: Recompute and Seed villages, three worlds of three, and the trade changes. `CivParams::rock_column`'s own text, the README ("Recompute, Generate
   roads and Seed villages keep the layer's own") and Ruling LC Q-3 say the opposite. Nobody can reach it today, because no such layer exists while the
   switch is off. It becomes real when the switch-on is ever reverted, which is the plan's own way back (`REFACTOR_PLAN.md`, C-8: "revert its switch-on commit").
   The test `a_kept_civilisation_keeps_the_rock_it_was_placed_on` tries three of the four cases and misses this one.
   A repair I tried: `keep.as_ref().map_or(opts.rock_column, |k| k.rock_column) && ws.geology.column().is_some()` (the nine tests of the step stay green).
2. **The guard against a second rock has a hole** (mutant 4 below). It counts calls of `build_lithology(`. A bridge that calls the chooser itself with `false`, or
   with the live switch, passes: `cartalith_civ::civ_lithology(ws, .., false)`. Six readers at once (landmarks, faction economy, army, mining towns, regional population, data export) put back on the label that way: all 1 615 tests of the crate stay green. Counting `civ_lithology(` as well closes it.
3. **"Any tiny change does it" is too strong** (builder's README, section 1). One cell raised by 1.5 mm moved no river in 40 runs of mine (four worlds, both orders, five cells
   each) and no cell by more than 9.7 m. Only 1.5 mm on every 500th land cell at once moved a river (2 cells, 47.8 m, one run of eight). The conclusion stands on other
   evidence (section 3).
4. Two comments are stale: `stages/carve.rs` `light_erosion` ("the column when the rock processes are on") and `stages/surface.rs` `geology_column` ("a rebound lifts the land and
   not the boundary") do not name `rebound_lifts_beds`.
5. Shares of a planet were counted in cells, not in area. On the builder's second planet granite is 79.5 % of the area and 75.9 % of the cells; on the first the
   two are equal. The Earth's figures are areas. It changes nothing in the conclusion.
6. For the switch-on, missing in the builder's list: with `civ.rock_column` on in the app two more tests go red. `committed_fixture_worlds_equal_what_the_engine_produces_today` needs its
   worlds made again. `a_saved_world_reopens_as_the_world_that_was_saved` saves without the rock column. It shows a real case: a project whose column is damaged
   opens with its civilisation still marked as on the column, reads the label, and its figures change. The app's warning speaks of rock readouts and Rock paint only; it should name soil, ore and trade too.

## 2. Why so much granite

**The rock column has no sediment cover by default, and that is nearly the whole answer. Units, erosion depth and bed thickness are sound. The one rule that does lay cover also has two
real errors, which cost up to 17 points on a planet.** (`rock.txt`, `variants.txt`; `tools/v_c8_rock.rs`; seven planets and five regions.)

- **Not erosion.** Granite laid bare by erosion: 0.00 to 0.01 % of the land. It is all there before the first rain. Half of the land is cut by 0 to 12 m, a hundredth of it by more than 220 to 860 m.
- **Not thin beds.** Where the rule lays cover, the upper bed is 40 to 360 m thick (median) and the median cut there is 0 to 31 m. Erosion opens the shale below on 1 to 2 % of the land, 11 % on the 150 km map.
- **Not units.** 30 m, 20 m, 150 m and 5 m go through `m_to_norm` with the world's own peak and sea level; my rebuild of the rule from the public functions explains every granite cell.
- **The default is granite.** `build_geology` starts every continental cell as granite and lays cover only where three things hold: more than 54 cells from a plate margin, more than 30 m below a wide
  average of the ground around (sea floor included), and no belt core. Which one fails, in % of the land:

| Setting | granite | too near a margin | above the average | 0 to 30 m below it | cover laid | all sediment |
|---|---|---|---|---|---|---|
| four planets, 2 048 cells, by area | 66 (47 to 80) | 22 | 40 | 4 | 9 | 21 |
| five regions, 150 to 3 200 km | 55 (50 to 62) | 11 | 35 | 9 | 21 | 32 |
| Earth's land ([GLiM](https://csdms.colorado.edu/wiki/Alldata:GLiM)) | 7 plutonic, 13 metamorphic | | | | | 64 |

- **Error A: the sea floor is part of the average.** Land beside an ocean then always counts as high. Median land on a planet lies 110 to 430 m "above" its surroundings. On the builder's two planets 65 and 86 % of the land under 200 m
  is granite (on my two, 10 and 2 %); on Earth that is where the sediments lie. With the sea counted at sea level, granite falls by 13 and 2 points on two planets (10 and 0 at half the cells) and by 0.3 to 6 on the regions.
- **Error B: the widths are counted in cells.** `blur_r` is 18 cells at every size. On a 2 048-cell planet no cover may lie within 1 057 km of a margin, on the same planet at 1 024 cells within 2 113 km;
  on an 800 km map it is 21 km. The same planet shows 72 or 68 % granite, another 64 or 53 %, by its resolution alone, and cover in the lows falls from 10 to 2 % and from 7 to 0.3 %.
- **Both mended, a planet still has 48 to 60 % granite.** The rule itself is wrong for a craton: "low ground only". Within 300 km of a margin lies only 3 % of the land as granite. The rest of it is the bare inside of continents.
- The column cannot show basement under a cover: it has two beds, and under the shale there is nothing more. Cutting deeper stays shale.

**The three options.**

- **A, cover first: right, and I would keep the switch off until then.** Against Earth's four groups (plutonic, metamorphic, volcanic, sediment) the old label is nearer than the column: together 44 points off against 88. Switching on now
  replaces one wrong rock with a wronger one, though one that agrees with the map's Rock row.
- **B, on now:** fit for a region (people 0.83 to 1.23 times), not for a planet (0.49 and 0.66).
- **C, planet interiors as mixed sediment for soil and ore only:** no. It makes again what this step removes: two rocks at one place, and only on whole worlds.

**What a real cover step needs, roughly:** (1) the average taken with the sea at sea level, and margin distance and width in km; (2) cover as the default inside continents, bare basement as the exception: old shields as
broad patches, and belt cores and arcs as now. The patches should be drawn in the planet's own km, as `foreland::column_at` is, or a region cut from a planet gets another rock; (3) limestone, sandstone and shale by broad facies, some hundred metres to a few km thick, thinning towards the shields;
(4) basement as the bed below, or a third bed. A third bed touches the save format; without it a deep valley never reaches granite; (5) a share test against GLiM, by area. It moves the land, through karst, the runoff and the carve widths, so every
terrain record moves once. About one step of C-8's size plus the maps for the owner to see. Two switches can then go on together.

## 3. Fault 5b (`beds.txt`, `breach.txt`)

- **The lift is right.** Every bed in every world is lifted, once per rebound (two rebounds: after the light erosion and after the ice), by what the land rose, within 0.7 mm. With one bed the boundary stays empty. Switch off: no bed moves.
  The Erode tool's own rebound does not lift them, as the builder says.
- **The river is the cause, shown directly.** I kept the rivers of the unlifted world and cut the lifted one along them:

| World, 1 024 cells (the last 2 048) | lifted: largest change | the same with the rivers held | before the carve |
|---|---|---|---|
| 400 km, today / causal | 91.7 / 67.7 m | 5.7 / 7.1 m | 7.1 m |
| 1 500 km belts | 18.0 / 10.8 | 8.1 / 8.1 | 8.3 / 8.1 |
| 900 km cold belts | 346.7 / 55.8 | 117.0 / 47.8 | 15.0 / 17.0 |
| the builder's 3 200 km belts | **673.5 / 499.3** | **52.0 / 342.7** | 15.0 / 342.7 |

- What is left there is not the lift either: before the carve no cell differs by more than 17 m, except where the causal order opens the belt breach first. On the cold world the rest arises in the carve
  itself (the same river, a few cells cut to another depth; 6 cells over 50 m). On the big belts it is the belt breach, another cut (52.0 and 342.7 m, none of it there before). The builder names both. The 47.8 m came back to the same tenth from the 1.5 mm nudges, without any lift.

## 4. Both switches off (`many.txt`)

Base and branch built by me from their own sources, in their own worktrees.

| Record | |
|---|---|
| 48 worlds of mine, 256 cells, 150 km to a planet, both orders, belts, cold, six with the rock processes | all 265 lines of terrain, routes, civilisation and parameters equal on all 48 |
| GT-world | 1 855 lines equal; 21 new ones, the three the builder names in seven routes |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` |
| `fh_r2_baseline`, `g1_baseline` | 7 and 5 passed |

## 5. Who reads which rock

- By symbol (`build_lithology`, `build_soil_fertility`, `build_resource_potentials`, `legacy_class`, `exposed`): every reader of soil, stone and ore in the app goes through `CivData::lithology` or `civ_lithology`. I found none the builder missed.
- What stays on the label is meant to: the drawn map, its tiles and picture exports (GF-9's render half), Carve fjords and its layer, worlds without a column, the parity path. The user sees one result of it: the drawn map's rock tint and the Lithology layer show different rock until GF-9.
- **One panel, one rock:** with a civilisation on the column, no land cell differs between the class the towns read and the panel's Rock row (0 of three worlds). Today, on the label, about 15 000 to 20 000 of the 256-cell map's cells do.

| The remembered rock | |
|---|---|
| New world, Auto-populate | the switch |
| Regenerate | the new world's, so the switch (read in the code: `regen_apply_civ` hands on the fresh layer's flag) |
| Generate roads | the layer's own, both ways |
| Recompute, Seed villages, layer on the label | the layer's own, whatever the switch |
| Recompute, Seed villages, layer on the column | the layer's own with the switch on; **the label with it off (fault 1)** |
| Saved on either, opened with either | the layer's own; rock, trade and faction figures equal |
| Undo | restores land and column together; the flag is not part of it and does not change (read, not run) |
| Import of an old HTML project | the label; it has no column |

## 6. The seven classes: values a geologist would question

All are the reference's own numbers, older than this step. None stops the merge.

- **Andesite and tuff as building stone, 0.15: both too low.** Andesite was the Inca ashlar of Cusco ([Protzen](https://drmsh.com/PaleoBabble/Inca%20Quarrying%20and%20Stonecutting.pdf), the Rumiqolqa quarry), and was carried
  [as far as Ecuador](https://www.cambridge.org/core/journals/latin-american-antiquity/article/evidence-for-longdistance-transportation-of-building-stones-in-the-inka-empire-from-cuzco-peru-to-saraguro-ecuador/B8E7D16D8941A3FD0BF846CC744594A6). Tuff was
  the main cut stone of Republican Rome ([Jackson and Marra 2006](https://www.ajaonline.org/node/152)). Both seen in search summaries, not read in full. My judgement: andesite about 0.70, as basalt; tuff about 0.45, as sandstone. The builder names tuff only.
- **Loose sediment as shale, 0.65 for soil:** river and coast plains are among the best soils. No app cell has it now; a cover step could bring it.
- **Iron only in old granite, not in gneiss and schist:** banded iron lies in the old metamorphic belts. Gold has the same gap (judgement, no source opened).
- Gneiss as building stone, 0.40 against granite's 0.70: low, a small matter (judgement).

## 7. My mutants (`mutants.txt`, `tools/mutants.py`)

| Mutant | |
|---|---|
| each rebound lifts the beds twice | killed |
| the beds sink with the cut as well | killed |
| tuff counted as sandstone | killed |
| six readers on the label through the chooser itself | **survives the whole crate's tests** (fault 2) |
| both switches on in the app's settings | killed, by two tests (fault 6) |
| not a mutant: the repair of fault 1 | green |

## 8. Clippy and the suite

- Clippy, the four crates, all targets, base against branch: 168 and 167 messages in the touched files, 934 and 933 in all. The one that is gone is `too_many_arguments` on `compute_civilisation`, which the
  builder silenced with a reason beside it. Nothing new.
- Full suite on the final sources (`tools/par_test.py`): 7 781 passed, 0 failed, 257 ignored, 89 binaries. The base had 7 771; ten tests are new.

## 9. Not run

The shell with a window, GT-frame, GT-lod, GT-export, a device, timing. The suite with the switches on. The builder's ten-world comparison again (I read its tables; my shares of its two planets agree with it). I did not look at its pictures: they are for the owner. GT-trace's recorded worlds ran only as far as the suite holds them.

`tools/`: `probe.py` puts the instrument in and takes it out; `v_c8_beds.rs`, `v_c8_rock.rs`, `v_switch.rs`, `many.rs` are the checks; `lib_tests.py` and `many.py` put the last two in.
