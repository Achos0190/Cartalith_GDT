# R1.5 volcano groups, sea-floor record and slider: the last check before the switch-on

Independent check of `r1.5-volcano-groups` at `90a9b31a3`, everything off. New since the second check (`6b01d9618`): the group rule, the record `sea_floor_settled`, the "Ocean depth" slider, the currents and tides, the merge of `189c648bb`. Arms: **off** is today, **on** is the four generation switches (with the lava style where stated). 42 worlds unless stated. No product code was changed.

| Point | Verdict |
|---|---|
| 1 Groups | PASS with notes |
| 2 The record | PASS |
| 3 The slider and the preview | PASS |
| 4 Currents, tides, 9419's temperature | PASS |
| 5 New shore and river steps | PASS with a note |
| 6 The merge and the gates | PASS |
| 7 Dry run of the switch-on | No panic. **One test fails for a reason of its own**: a lake cell in a living volcano's summit zone |

## 1. Groups (`measure/groups.txt`, `measure/groups_sizes.txt`, `measure/piles.txt`)

- **The bar holds.** Stratocones whose volcanoes add over 4.9 km: 0 of 412, shields 0 of 218. 59 stratocones stand over 4.9 km above their ring; the highest, 5510, at 11,686 m, of which the volcanoes add 4,230.
- **A lone cone is bit-equal:** 24,069,259 cells under at most one cone, 0 differ. **Order:** reversed or shuffled, at most 2.6e-12 m.
- **Craters stay open:** 0 of 24 shut (2 when heights were added up).
- **No new cliffs or moats.** On seven worlds, steps over 300 m between neighbours fall from 11,025 to 4,087 and over 600 m from 1,164 to 412. The hollows under the old ground and under the highest cone are the gullies that were there before: same count, same or smaller size (at most 75 m).
- **Note: "stands on ground that was high before" is true for 58 of the 59, not for 24601's highest.** It stands 5,567 m; the volcanoes add 4,290 and the old ground was only 193 m above the ring. The ring sank from 3,403 to 1,119 m in the levelling after the volcanoes. 24601's second is alike, and on 9419 the sunken ring is about half of the excess. The builder's README says so for these worlds in the next lines. No volcano is too high; the land round it sinks.

## 2. The record (`measure/record_off.txt`, `measure/record_on.txt`, `measure/boxes.txt`)

In the app's own library, switches from the environment, scratch folders, copies of saves; 20 pictures (18 styles, 2 views).

| | |
|---|---|
| An old project opened with the switches off and on | 20 of 20 pictures the same; its cut-out also |
| A settled world saved, reopened, saved, reopened, saved | No entry of the archive differs (41); pictures 20 of 20 |
| The same opened with the switches off | 19 of 20; one pixel shade in one style, the lava, which is drawn |
| Eroded, then undone | The record stays. Rain, temperature and discharge differ from before the erosion, **with everything off as well**: an older matter |
| A cut-out of the settled world, switches on and off | The same archive; keeps the parent's record and depth (3,285 m) |
| A height picture; an HTML save | The same archive under both; no record. Opening one after a settled world leaves nothing behind |
| Four old projects generated again, two of them box by box (borders, towns, roads, states, rivers, land, journeys, names; none; all) | The record is true exactly when the switch was on, whatever is ticked; the depth agrees |

Last time's main fault is gone.

## 3. The slider (`measure/slider.txt`, `measure/preview.txt`)

- 7106 at 0, 0.3, 0.6 and 1: mean depth **2,285, 2,958, 3,638 and 4,555 m**. Earth's is about 3.7 km. The coast moves by under 1 % of the sea.
- Without a World Structure (24601) nothing follows the slider, as before. Its sea is shallower than Earth's and stays so.
- The New World preview against the world made: land and sea agree on 98.4 to 99.4 % of the points, and depth goes with shade at r 0.98 to 0.99. The darkest colour stands for 6.4 to 6.5 km at every slider value, so a deeper sea looks deeper.

## 4. Currents, tides and 9419 (`measure/bed.txt`)

With the switches off nothing moves (section 6). The claim was tested with the bed changed **only for the rivers of the long past**, all else as today. Land off the volcanoes, against today:

| World | Height by the shore, p95: everything on / only the rivers | Temperature, p95: on / only the rivers |
|---|---|---|
| 9419 | +2,184 / +2,151 m | 10.49 / 10.37 C |
| 9604 | +223 / +224 m | 0.58 / 0.63 C |
| 7106 | +87 / +89 m | 0.39 / 0.42 C |
| 9414 | +127 / +142 m | 0.55 / 0.56 C |

**The claim is right.** On 9419 the rivers cut 2,954 m by the shore at p95 today and 916 m now. The land there is now nearer to the land as made (middle 4,273 m made, 2,343 today, 3,360 now). It is a steep, high coast because 9419 is high everywhere (middle of the inland 6.8 km), not because of the switch.

## 5. New shore and river steps (`measure/shore.txt`, `measure/climbs.txt`)

- **River steps: a fair reading.** On 64 other worlds, river cells that climb over 50 m to the next: 262 today, 266 with everything on; over 500 m 45 and 44. Coarse planets go from 67 to 64. No switch makes a fault here.
- **New land: the cause is older, the amount is the switch's.** Over the worlds with these stages 18,856 cells of new land become 27,948, and land that had to be held up at a metre falls from 38,598 to 25,028. The new land is low (middle height under 10 m on 35 of 42 worlds, 49 m on 9419), touches the old shore, and islands of one cell grow less (162 and 185). No land is lost. Not a fault, but the owner will see slightly wider flat shores on volcanic maps.

## 6. The merge (`measure/gates_off.txt`)

The merge made again gives the committed tree, apart from `layering.rs`, the one conflict, whose pins are joined rightly. Every gate has its known value; GT-world has 1,960 lines, 1,925 as before and 35 new. Ordinary tests of the engine, terrain, climate, civ, io and app crates, everything off: 5,722 passed, 0 failed, the line pins among them.

## 7. The dry run (`tools/dryrun.py`, `measure/dry_run_tests.txt`, `measure/gates_on.txt`)

All five on in `params::defaults` and `TerrainAppearance::default`, with rows in `PARAMS`, `NOT_OFFERED`, `R15_FIXES` and the list of hidden switches. Built, run, written back. No panic outside the tests' own assertions, on GT-bench (an ordinary map, on the processor and on the graphics card, and a planet), GT-world and the two 20-world baselines, and none in the app on 7106 (volcanic) or 24601.

**Must be mended first: `volcano_appearance::an_active_crater_holds_no_lake_and_glows_on_an_app_world`.** 24601 of that test (2048 x 1311, archipelago, its own plates): 1 lake cell in a living volcano's summit zone, 0 today. It comes with `volc.height_limit` alone, and also when heights are added up, so not from the group rule. **It is not a lake in a crater.** The volcano stands at the shore of a lake whose bed is 62 m under sea level; the cell is on its foot, at 0.397 of the radius where the zone ends at 0.400, 28 m under sea level. `edifice_pits::dry_active_craters` leaves cells under sea level alone (`field[i] >= sea_level`), as if all of them were sea. The best mend looks like holding both the step and the test to the inside of the rim: a lake at the foot is no lake in the crater. Not tried. On the 42 worlds, with 135 living volcanoes: none, off or on.

The same step shows a second thing there. It lifts the foot that the lake laps on to a flat terrace at 572 m, against a lake bed at -62: a wall of over 600 m beside the water (`measure/lake_ground.txt`; first half off, second half the limit). Off, the taller cone stands 1,085 m high at that cell and has no lake at its foot. **This is one world:** on the 42, the step lifts no cell on the slope below a rim, off or on, and fewer cells by over 100 m than today (`measure/drying.txt`).


**Tests to edit by hand** (each fails only because it counts or names the switches or a look):

- `params_it/param_catalogue.rs`: 211 rows become 215; the list of hidden switches.
- `params_mapping.rs`: the authorised differences, the civ group's 37 rows become 38, `keys_are_unique_and_grouped` (put `gen.sea_floor_earth` beside the other `world` rows; my patch did not), and `an_old_save_without_the_causal_belts...` (hold the new switches off).
- `project_bridge::substrate_tests::the_manifest_records_each_optional_grid_as_it_was`: expects the record false.
- `render_it/lava_flows.rs`: `lava_flows_are_satellite_relief_only` and `lava_flows_serialises_only_when_set`; `volcano_appearance::every_other_look_is_byte_identical_with_the_table_attached`. All three state the old rule, lava in Satellite relief only.
- `resave_gate.rs`: `KEYS_SINCE_THE_FIXTURE` and the three `.app.tsv` files (read in the code; that gate needs the app's probe and was not run).

**Records that move, off > on:**

| Record | Off | On |
|---|---|---|
| GT-bench CPU | `14dcc0aee843d283` / `45f30fd714504dc8` | `102dda51bd4380fd` / `28d9be07a7fea673` |
| GT-bench GPU | `fa89a9136fcc1ab4` / `babf422fb7e0c631` | `12775145ef6d79e4` / `3a8688dffe0884e1` |
| GT-bench planet | `0365cfb0ff33d1c1` / `bc358b9650623306` | `94f1d385f5e84499` / `d2e3de4f7ce48f94` |
| GT-lod | `47646743df22f7b0` | `470bbac77a258b43` |
| GT-world | 1,960 lines | 256 move: 35 to 37 on each of the 7 routes |
| `fh_r2_baseline` | 7 pass | 9 of 20 worlds move |
| `g1_baseline` | 5 pass | 12 of 20 worlds move; standing verdicts 146, 9, 135 > 147, 9, 134 |
| Knowledge fixtures | equal | 71077345 moves, where the test stops; make all three again |
| `export_raster` census | equal | The looks' fingerprints |

**Not moved:** GT-export `5b3b227ee250afb5`, GT-info `6744e633f182a2f8`, GT-coast's ordinary test, `mrb_belts`, `resave_gate`'s io route.

## May wait

- `deflectFlow` in `cartalith-climate` (about line 615) still reads the shallow sea as a share of the height, so on a settled sea the wind takes water down to about 1 km partly for land. Small: the temperature bars above include it.
- `lava_style` is written only when it is not 0. Once 1 is the default, an off cannot be saved; that matters only if a control for it comes.
- Erosion undone does not bring back rain, temperature and discharge (section 2).
- The region export's tile, the thumbnails and the sediment read the sea as a share of the height (the builder's list).
