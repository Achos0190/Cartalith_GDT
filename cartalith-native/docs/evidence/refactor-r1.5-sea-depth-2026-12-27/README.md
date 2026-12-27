# The sea floor (C-13), and what the check of C-11 asked for, 2026-12-27

Branch `r1.5-sea-depth`, worktree `C:/cw/sea`, cut from `164e2d9f4` with the independent check (`d707e499a`) merged in. Local commits, not pushed.
**Corrected after the second check** (`refactor-r1.5-sea-depth-verify-2026-12-27/`): the sentences marked (Corrected) below. What was then mended is in `refactor-r1.5-volcano-groups-2026-12-27/`, sections 6 to 12.
**Everything is off** (D-2): `WorldParams::sea_floor_earth` is new, the other four switches are those of `refactor-r1.5-c11-2026-12-27/`. With all five off every gate has its C-7-on value (section 8).

Measured on two sets: the volcano lane's 47 worlds (`tools/sea.rs`) and the 42 of the independent check (`tools/v11s.rs`, its harness with this switch added; `measure/worlds.txt`).

## 0. For the owner

| Sheets (`sheets/`) | |
|---|---|
| `7106`, `9103`, `9108`, each `_sat` (Satellite relief) and `_nat` (Natural Vibrant) | Three columns: today, the height limit alone, the limit with the sea floor. Island worlds: the islands that sink in the middle column are back in the third |
| `24601_sat`, `24601_nat` | An ordinary map. The last two columns are the same to the pixel: the sea floor does not touch it |
| `style_night`, `style_tanakarelief`, and the other styles again | Lava off and on |

All frames come from the app's own library and were judged by script (`measure/sheets.txt`, `measure/styles.txt`), not by eye.

## 1. How deep the sea is, and why

One unit of height is `peak / (1 - sea level)` metres, on both sides of the coast. An archetype's sea level is solved for its share of land, so a world with little land has a high one; at 0.84 a unit is 57 km, and the sea floor spans most of the field. The land was put on Earth's heights by the hypsometry steps; the sea never was.

| 42 worlds | Today | Sea floor on | Earth |
|---|---|---|---|
| Deepest place of the worst world (5513, sea level 0.90) | **77.5 km** | 10.9 km | 10.9 |
| Middle depth, the 30 worlds over sea level 0.6 | 2.7 to 40 km | 1.3 to 4.9 km | mean 3.7 |
| Deepest place of the 8 ordinary maps (sea level 0.42) | 3.0 to 5.4 km | the same | |

**The "30 km" of the volcano lane's README was too low:** that was one picture's floor.

**Who reads a depth in metres:** some forty places, all by that one relation, among them the stamping of the volcanoes and what follows them (`stages/relief.rs`, `stages/late.rs`, `edifice_furrows`), the rock column (`substrate`, `carve`, `surface`), the harbours and the coastal set-back (`cartalith-civ`), Natural Vibrant's sea (`RenderCtx::sea_depth`), the profile, the sample card and the region editor. **Who reads it as a share of the sea's height:** the other looks' sea, the height and flow views (`sample_bridge::hypso`), the region export's tile, the thumbnail, the ocean currents (`depth / 0.12`), the sediment under the sea.

## 2. The choice: the terrain, once, before the volcanoes

**The terrain is corrected, not the reading.** Another relation under the sea would put a break into every slope across the coast, redraw every saved map, and leave the volcanoes standing on the old floor. One step, `cartalith_terrain::sea_floor::settle_sea_floor`, run in stage S6b, rewrites the cells under the sea, each part only where Earth's own figure is passed:
1. every depth times one factor, so that the mean depth is Earth's, 3 682 m (Charette & Smith 2010);
2. the part of a depth past 6 000 m, where the trenches begin, bent so that the deepest cell lies at 10 935 m (Greenaway et al. 2021).

It is one smooth, rising curve: no land cell moves, no cell changes sides, the order of depths stays, so trenches stay the deepest places, and there is no step at the coast, the shelf edge or the 6 000 m line (four unit tests). A map inside both figures keeps every bit: all 8 ordinary ones.

**Readers by share:** over a settled floor the sea fills little of its height and would be drawn as shallows, so the looks and the height view take the share an ordinary map has (`darkest_depth`). **Left as they are:** the region export's tile, the thumbnails and the sediment. *(Corrected: the currents and tides stood here, and the New World preview, `infer` and the imports were missing. These now know a settled sea; `refactor-r1.5-volcano-groups-2026-12-27/`, sections 7 and 8.)*

**Climate.** *(Corrected: "temperature p95 0.1 to 0.26 °C, rain p95 0.04 to 0.12" was read on three worlds and is too small.)* Over 42 worlds, land off the volcanoes, p95: temperature over 0.26 °C on 13 when the check ran and on 9 now, mostly 0.3 to 0.6, and 10.5 °C on planet 9419; rain at most 0.17. The causes are in `refactor-r1.5-volcano-groups-2026-12-27/`, section 9.

**Colours.** *(Not said here at first.)* The settled sea runs through each look's whole range, as an ordinary map's does. So on island maps whose sea was one flat dark shade the deep sea turns grey in Satellite relief, and lighter with depth in Night, Tanaka relief and Nautical. That is each look's own palette read at the true depth (`refactor-r1.5-volcano-groups-2026-12-27/`, section 12).

**The coast after the later stages:** the step moves none of it (0 cells off the volcanoes when the rivers start). Later stages then add land: 0.3 to 1.1 % more of it than today on seven worlds (0.3 % on 5508 and 5513), 2.3 % on planet 9419. *(Corrected: not "about 0.3 %", and not the rivers filling the sea at their mouths. The land and the sea bed beside it rise as the land is worn away, and over a shallow shelf the same rise lifts more cells out of the water; `refactor-r1.5-volcano-groups-2026-12-27/`, section 10.)*

## 3. The islands come back

| Volcanoes above the sea | Today | Height limit alone | **With the sea floor** |
|---|---|---|---|
| 47 worlds, 1 091 volcanoes | 504 | 357 | **554** |
| the 15 "volcanic" worlds, 598 volcanoes | 186 | 67 | **222** |
| 7106 / 9103 / 9108 / 9604 | 18 / 21 / 2 / 9 | 1 / 0 / 0 / 1 | 18 / 28 / 8 / 22 |

*(The floor as this round left it. With the groups limited and the slider at work again: 522 and 184, `refactor-r1.5-volcano-groups-2026-12-27/`, section 3.)*

More than today, with volcanoes of real size (`measure/islands.txt`, by kind). No volcano is over its limit **by itself**: a stratocone has 4.9 km at most and a shield 10.2, **counted from the settled floor**, because the floor is settled before they are stamped (test `volcanoes_rise_from_the_settled_floor`). *(Corrected: overlapping cones added up, and groups stood up to 14.7 km above the ring round their foot, on world 5510. `refactor-r1.5-volcano-groups-2026-12-27/` limits the groups too.)* About half of all volcanoes stay seamounts, as on Earth. Islands of any sort on the 42 worlds: 840 > 794 > 853.

**A planet keeps fewer:** 9609 5 > 1 > 1, 9610 18 > 12 > 12. Their floor was right already; there it is the limit alone that lowers them.

## 4. Why towns moved on ordinary maps, and the mend

**The check was right and the volcano lane's README wrong:** towns did not "follow the changed ground". The land curve (S12) is fitted to the whole map up to its highest land, which is mostly a volcano; a lower volcano changed the curve, and with it every hill. On World Structure maps the solved sea level (S11) did the same.

**The mend, stage S6b (`relief::frame_as_drawn`), with the limit or the sea floor on:** the sea level and the land curve are settled once, on a copy with the volcanoes as drawn, and kept. That is the frame the map has today. (Fitting without any volcano would be simpler and was tried: it moves the land of every map once more.) A cone still joins its surroundings, because the curve is the same on both sides of its foot.

| Towns moved by the height limit | Before the mend | Now |
|---|---|---|
| 24601 | 13 of 44 | **0** |
| 123456 | 11 of 46 | 6 |
| all 8 ordinary maps | | 16 of 355 |
| 34 maps with a World Structure, planets among them | 303 of 1 064 (201 on 13 of them) | 118 of 1 064 |

**Is far land still to the bit? Until the climate runs, yes:** at the end of generation proper no cell 10 km and more from a cone differs, on every world traced. After that the bit is out of reach for a real reason: a lower mountain casts another rain shadow, and the rivers carry the difference. Land over 50 km from every cone moves by 0.00 m in the middle and at most 0.03 m at p95 on ordinary maps; a few cells more, 425 m at most, where a river takes another bed.
**The towns that still move** (`measure/traces.txt`): on 5519 a river that comes from the volcano runs elsewhere and takes a city's place with it, 63 km away; on 123456 a new town by the volcano takes one of a fixed number of places; and each move shifts the neighbours that keep their distance. So the bar "only where a nearby volcano changed" is met for the land. For the towns it is met on four of the eight ordinary maps; on the others 1, 3, 6 and 6 towns move, some of them far from a cone.
**With the sea floor on** ordinary maps are exactly as with the limit alone. On the archetype worlds 606 of 1 064 towns stand elsewhere: rain, islands and river mouths do change there. The land and the towns of existing projects change only when generated again. *(Corrected: lava course and lava style are drawn, not generated, so existing projects show those two at once.)*

## 5. Planet 9419's river step: older than all of this

778 > 2 899 m with the limit, 1 976 with the floor. Traced stage by stage: both arms are alike to 20 m until the last river carving, which cuts one cell from 3 300 to 40 m in both, in a neighbour river's valley; only the cell it drains to differs. On this planet a cell is 11.7 km, and `cartalith_hydrology::carve_network` lets a valley cut a cell of another river below that river's own next cell. It is there with everything off (4 steps over 50 m). *(Not said here at first: the switches add to it on this planet, 4 > 6 > 8 steps.)* Over all 42 worlds: 245 > 235 (limit) > 246 (both). Left alone; a line for `OUTSTANDING_WORK.md` below.

## 6. Lava

**Climbing flows had one small common cause, mended under `volc.lava_course`:** the walk looked at the ground at the end of its half-cell step and not between. It now looks at four places on the way (`LOOK_ALONG`). Read along the drawn line, 42 worlds, volcanoes under 10 000 years:

| | Today | Before this mend (the check's figure, no sea floor) | Now, all switches on |
|---|---|---|---|
| Climb over 50 m | 117 of 537 | 17 of 617 | **1 of 737** (80 m) |
| Climb over 100 m | 98 | | **0** |

Two other rules (count the climb from the lowest ground passed; store every point) were tried and did not help.

**Lava and lakes, described and left.** 59 of 537 young flows lie partly in a lake today, 50 of 737 with all on. Lava is never drawn on water, so nearly all of them already look as if they end at the shore; 11 come out on the other side. Ending them there is not a small change: a lake is not lower than its shore by a rule the walk can read (the lakes are too shallow), so the walk would need the map's water classes, which the bench stage does not have yet and which four drawing routes (screen, tiles, export session, direct export) would each have to hand over alike.

## 7. Lava in Night, Tanaka relief and the other ramps

Lava against the ground it covers in the finished picture, OKLab times 100, the check's own measure and its two tiles (world 5505); the bar is 6:

| | Before | Now |
|---|---|---|
| Night | 4.8 / 5.5 | **8.5 / 6.5** |
| Tanaka relief | 6.6 / 5.4 | **6.4 / 6.6** |

Five rules, four of them in `volcano_look::style_lava`, all from the style's own palette:
- **A dark sheet** (Night; a ramp with nothing lighter than the style's red): nothing can be darker than the ground, so lava is light on it: fresh an ember of the style's red, old the ground with rust in it, molten the red itself.
- **Molten lava stays red under a coloured ramp.** It went to the ramp's lightest stop: right for one ink (Blueprint, Ink wash), but in Tanaka relief white cracks in dark crust gave the ground's own grey. **This also moves the molten lava of Atlas, Imhof, Nautical and Vintage atlas a little, from pale red to red;** the Atlas sheet is drawn again.
- **Old lava under a ramp is at most 0.7 as light as the ramp.** It had the tone of plain rock, which a ramp draws in the same colour as the ground.
- **Old lava half overgrown fades half as fast under a full ramp**, which draws no plants to fade among.
- **Tanaka's white and black lines are plain contours over lava** (in `land_color`): on a volcano they stand so close that they covered it.

Satellite relief is the same to the bit; the other 17 styles pass the bar on the lane's three frames (`measure/styles.txt`, `measure/near.txt`). Night and Tanaka relief stay the two closest to it.

## 8. Checks

- **All five switches off, every gate as after C-7** (`tools/gates.sh`): bench CPU `14dcc0aee843d283/45f30fd714504dc8`, GPU `fa89a9136fcc1ab4/babf422fb7e0c631`, planet `0365cfb0ff33d1c1/bc358b9650623306`, tiles `47646743df22f7b0`, export `5b3b227ee250afb5`, info `6744e633f182a2f8`; stage references 5, fh_r2 7, g1 5, knowledge fixtures 1. GT-world: 1 953 lines, all 1 925 of C-7 the same and 28 new, the four new switches on seven routes.
- **Tests:** terrain 681, engine 458, `render_it` 552, the app's library 1 651, none failing. Clippy: nothing on this lane's lines. The line pins of `layering.rs` are raised with a reason each.
- **The two wires without a test** now have one, without Godot: `civ_simulate_timeline` founds on `hamlet_ground`, which `junction_timeline_tests::a_recovery_run_founds_no_hamlet_beside_a_living_crater` runs a recovery on; `WorldSource::volcano_index` is the screen's volcano table (`volcano_wire_tests`), and that the screen and the direct export hand it on is held on their source text, the weakest kind of test.
- **Mutants** (`measure/mutants.txt`): 44, one per rule, constant and wire. 40 red at once; 4 were green because their test was too weak (a shallow floor may not be deepened; the last sea cell at a level a height can meet exactly; the walk with the switch off; the floor without the height limit), the tests were tightened and all are red.
- **Time:** S6b stamps the volcanoes once more on a copy: 0.1 s of 2.7 s on 24601, not measurable on 7106 (3.4 s) and the planet 9414 (three runs each, 1 024 and 256 cells). Off, nothing.

## 9. For the switch-on

- **Switch the crater rule on with the other two.** With the limit and the sea floor but without it, 9 towns stand in or by living craters on the 42 worlds (today 1); with it 0. The sentence "by a living crater, today: 0" of the volcano lane's README held for its worlds only and is corrected there.
- **An opened project must say whether its floor was settled.** *(Corrected: a hidden key as C-7's, asked for here, does not work. Opening a save turns such a key on, so an old project's deep floor would be coloured as a settled one, in 12 of 18 styles. It is now a fact stored with the world, `WorldState::sea_floor_settled`; `refactor-r1.5-volcano-groups-2026-12-27/`, section 7.)*
- **The "Ocean depth" slider did nothing over a settled floor** *(not said here at first)*. It scales the settled depth now (`refactor-r1.5-volcano-groups-2026-12-27/`, section 6).
- The mean depth is over cells, so on a planet the rows near the poles count for more than their ground.
- `OUTSTANDING_WORK.md`, new lines: "on coarse planets a river's carved valley cuts a neighbour river's cell below that river's next cell (`carve_network`, pass 2; 9419: 778 m)"; "a lava flow does not end at a lake (section 6)"; "the region export's tile, the thumbnails and the sediment still read the sea as a share of its height" *(corrected: the currents and tides are mended)*. Closed by this lane once it is on: "the sea floor is read at the land's metre scale".
- `STATUS.md`: "C-11, C-12, C-13 and the lava course and styles are built and checked, all off, waiting for the switch-on (`refactor-r1.5-sea-depth-2026-12-27/`)".
