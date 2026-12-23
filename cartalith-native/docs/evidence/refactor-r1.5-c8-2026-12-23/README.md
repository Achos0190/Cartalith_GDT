# C-8: the civilisation reads the world's rock (2026-12-23)

`REFACTOR_PLAN.md` row C-8 (RX-04; Ruling LC item 7, Q-3). Branch `r1.5-c8` from `1f47f6cdf`, worktree `C:/cw/c5`, not pushed.
Two switches, both off, both without a `PARAMS` row (D-2): `rebound_lifts_beds` (part 1) and `civ.rock_column` (part 2).

## 1. Fault 5b: the bed boundary that a rebound did not lift

**The fault.** After erosion the land rises a little (rebound). The boundary between two beds of rock stayed where it was, so it stood 1 to 2 m
too low, at most 102 m, and 0.03 to 0.16 % of the land showed the upper bed where the lower one lies open.

**Why lifting it moves single cells by hundreds of metres: a river that takes another cell, and the carve that follows it. Not the lift.** `tools/fault5b.rs` follows the land through every
stage, with and without the lift (`fault5b.txt`, three worlds, both orders):

1. At the cells that now show the right rock, mostly shale instead of limestone, karst no longer dissolves (up to 15 m) and the rain runs off
   instead of sinking in (half of it did). Up to there no cell differs by more than those 15 m. On the ice world, without limestone, the
   runoff alone does it.
2. With other runoff a river begins one cell higher up, or takes the next cell. 2 to 33 river cells of a world change.
3. The carve then cuts that one cell down to the river's floor. On a map with cells of 1.56 km that can be a whole mountain side. In the causal order the
   belt breach comes first and opens a valley by another cell in the same way (up to 343 m):

| Largest change | Height over the sea, today / lifted | Where it arises |
|---|---|---|
| belts, 3 200 km, today's order: 673 m | 1 670 / 1 670 m before the carve, 1 670 / 946 after it (the breach then takes 50 m off the first) | the river has one cell more there |
| belts, 3 200 km, causal order: 499 m | 3 447 / 3 447 before, 3 447 / 2 948 after | the same |
| 800 km, both orders: 66 m | 873 / 873 before, 873 / 807 after | the river takes another way for a few cells |
| ice, 800 km: 43 m today's order, 20 m causal | -20 / -20 before, -142 / -186 after; 358 / 338 | the depth of the cut, then the ice |

No volcano or dome changes in any run, so the second suspicion (a dome that moves with a river) is refuted.

**The control: any tiny change does it.** One cell of dry land raised by 1.3 mm after the rebound, six cells one after the other on each world: on the
ice world in the causal order two of the six move a river (7 and 15 river cells) and one cell of the map by 60 m, more than the lift itself does there
(20 m). In today's order the same millimetre moves single cells by up to 11 m, without a river. So the size of a single cell's change
says nothing about the lift; its own part is the 15 m at step 1.

**The fix.** `RockContext::rebound` lifts the boundary with the land (`lift_column`, which was there for the rock processes) behind
`WorldParams::rebound_lifts_beds`. By D-2's own test it needs no switch (the parity path has no rock column, so no golden can move), but it moves
app worlds a little and the gates of this step ask for today's worlds, so it has one. It should go on with `civ.rock_column`, in SW-1 or after it.

| Lifted against today | land cells that move | by over 10 m | over 50 m | median |
|---|---|---|---|---|
| 800 km, today's order / causal | 277 / 3 431 | 21 / 9 | 1 / 1 | 2 m / under 1 mm |
| belts 3 200 km | 7 605 / 11 694 | 380 / 477 | 22 / 8 | 1 mm / 3 mm |
| ice 800 km | 164 485 / 2 781 | 5 / 7 | 0 / 0 | 1 mm / 1 mm |

**Left:** the user's own Erode tool (`erode_op`) also ends in a rebound and does not lift the beds either. Its undo keeps the heights and not the rock column, so
mending it there needs the undo as well. Not touched; proposed as a small row of its own.

## 2. The civilisation on the rock column

`compute_civilisation` with `civ.rock_column` takes its rock classes from `cartalith_civ::column_lithology`: `GeologyColumn::exposed` at every cell of the land it is
handed, the finished one. Nothing keeps the result; every later reading makes it again from the land and the column of that moment.

**A stored civilisation keeps its rock (Q-3).** What it was placed on is a property of the civilisation, `CivData::rock_column`, not of the live switch: a new world
and Auto-populate read the switch; Recompute, Generate roads and Seed villages keep the layer's own; a saved project carries it (`rock_column` in
`entities/settlements.json`, `SAVEFILE_COMPAT.md` 9.1), left out when false, so older projects read as before. Without this the
trade, army and food figures of an old project would have changed the day the switch goes on. A world without a column (a heightmap, a project from before 2026-10-18) keeps the old path.

**Every reader of `build_lithology`**

| Reader | | Why |
|---|---|---|
| `compute_civilisation`: soil, carrying capacity, resources, siting, trade | **switches** | the step |
| `civ_trade_bridge` (food, smelting, salt), `MilWorld::aggregates_of`, `faction_economy`, `civ_regional_population`, `ore_potentials` (the mining town's side) | **switch** | they rebuild the soil and ore the towns were placed by; through `CivData::lithology` |
| `landmark_geology_inputs` | **switches** | its resources are the civilisation's; the rock formations already read the column (GF-6) |
| Sample panel, cross-section, the Lithology, Soil, Resources, Carrying capacity and Suitability layers, wildlife | **switch** | they show the civilisation's soil and ore. The wildlife cache now hashes the column too, or a painted rock would have left it stale |
| `AtlasFields` (exported data maps) | **switches** | "the data the civ layer scored against", its own doc |
| the drawn map: `build_color_texture`, `lod_worker`, `export_render`, `export_session`, `export_digest` | stays | a change of the picture, not of the civilisation: GF-9's render half |
| `carve_fjords` and the Fjord layer | stay | an edit of the land that asks for hard coast; not the civilisation. The two must stay together |
| `civ_lithology`'s own fallback | stays | worlds without a column, older civilisations |
| `compute_affordance_fields`, the GPU tests, the crate's examples and golden tests | stay | the parity path; nothing in the app calls the first |

A test reads the sources and fails when a new caller of the old label appears.

**What came with it:** a rock the user paints now reaches building stone, ore and soil at the next Recompute (the paint already marked the civilisation stale).

## 3. How the rock becomes stone, ore and soil

The column knows eleven rocks, soil and resources seven classes. The projection is `RockProps::legacy_class`, accepted with Ruling BJ; I changed no value. The numbers per class are the reference's:
weathering, HTML line 5831 ("Jenny"); resources, lines 6085 to 6172. Neither names a source for the single figures, so all of them are judgements.

| Rock of the column | Class | Building stone | Soil (weathering) | Ore and other | The choice |
|---|---|---|---|---|---|
| Granite | granite | 0.70 | 0.35 | tin, banded iron, gems, a little gold where the crust is old; kaolin where wet | the same rock |
| Gneiss, schist and slate | metamorphic | 0.40 | 0.30 | some tin, gems, lead where sheared | the class's own rocks. Slate for roofs is not told apart |
| Plateau basalt, oceanic basalt | basalt | 0.70 | 0.85 | copper near a subduction margin | the same rock. The class is still named "Basalt (oceanic)" in the panel, wrong for a plateau |
| Andesite | andesite | 0.15 | 0.70 | copper, obsidian | the same rock |
| Tuff | andesite | 0.15 | 0.70 | as andesite | **the weakest choice for stone:** tuff was the main cut stone of Republican Rome ([Jackson and Marra 2006](https://www.ajaonline.org/node/152), *AJA* 110:403; seen in a summary, not read). As soil it is right (judgement: volcanic ash weathers fast) |
| Limestone | limestone | 0.85 | 0.80 | flint, lead and silver, salt where dry, some iron | the same rock |
| Sandstone | sandstone | 0.45 | 0.55 | salt and alum where dry | the same rock |
| Shale | shale | 0.15 | 0.65 | bog iron in wet lowland, alum where dry | the same rock |
| Loose sediment | shale | 0.15 | 0.65 | as shale | lossy, and disclosed in the scope. No cell of an app world has it: only the rock processes lay it down, and they are off |

Obsidian, sulfur and alum also read the volcanoes, gold and copper the plate margins, and granite's ores the crust's age: unchanged, not from `build_lithology`.

## 4. Before and after, ten worlds, 150 km to the planet

2 048 cells wide, the app's settings, C-2, C-5 and C-6b off (`tools/compare.rs`, `compare.txt`, `table.txt`). "Before" is the label, "after" the column.

**The two models have little in common:** on 10 to 28 % of the land they name the same class.

| % of the land, mean of ten | granite | metamorphic | basalt, andesite | limestone | sandstone | shale |
|---|---|---|---|---|---|---|
| before | 9 | 38 | 4 | 15 | 15 | 19 |
| after | **56** | 7 | 4 | 8 | 19 | 6 |
| after, the two planets | **75** | 3 | 0 | **0 to 1** | 20 | 3 |
| Earth's land (GLiM, Hartmann and Moosdorf 2012; read at [the data set's page](https://csdms.colorado.edu/wiki/Alldata:GLiM), not in the paper) | 7 plutonic | 13 | 6 | about 21 (a third of the sediments) | 43 other sediments | |

**So the column shows too much granite and too little sedimentary rock, on a planet by a factor of ten.** Its rule for the inside of a continent is "granite, unless
the ground lies 30 m under a wide average of its surroundings". That is a property of the rock model since GF-1, already on the map's Rock row; this step makes the towns live on it.
The label is wrong in another way: it calls 38 % of the land metamorphic and lets rain decide between limestone and sandstone.

| | 150 | 400 | 800 | 800 belts | ice | 1 600 | 1 600 belts | 3 200 belts | planet | planet |
|---|---|---|---|---|---|---|---|---|---|---|
| People the land feeds, after / before | 1.00 | 1.12 | 0.96 | 1.23 | 1.09 | 0.83 | 0.98 | 0.98 | **0.66** | **0.49** |
| People in the places | 1.20 | 1.08 | 1.11 | 0.84 | 1.01 | 0.93 | 1.01 | 1.22 | 0.98 | 0.95 |
| Places | 40, 41 | 44, 44 | 47, 48 | 44, 45 | 41, 42 | 44, 43 | 45, 45 | 52, 50 | 56, 50 | 48, 50 |
| of those before, still on their cell | 28 | 35 | 36 | 29 | 37 | 35 | 33 | 36 | 33 | 35 |

- **Towns.** 337 of 461 places (73 %) stand on the same cell, and at 87 of the 100 largest a place still stands within three cells. The capitals stay six.
- **Resources, % of the land that has any, mean of ten:** building stone 59 to 69, tin 47 to 63, iron 24 to 17, lead 16 to 10, silver 12 to 10, flint 15 to 8, gems 13 to 10, alum 17 to 13; copper, timber, clay, gold,
  salt, obsidian and sulfur the same within a point. **On the two planets lead and flint go from 22 to 33 % of the land to 0 to 2 %, silver from 10 to 0 to 2 %**, because limestone all but disappears there.
- **Trade, places that sell, all ten worlds:** flint 161 to 77, lead 167 to 85, silver 137 to 81, gems 83 to 42, iron 178 to 112, tin 150 to 114, building stone 224 to 160; clay 308 to 320, timber 285 to 278, copper 111 to 102.
  More places buy iron (243 to 312) and building stone (117 to 156): the stone now lies in large areas instead of being scattered, so more places have either plenty or none.
- **With the beds lifted as well** (`column+beds`): the classes move by at most 0.3 % of the land, the number of places by at most two.
- **With C-2 on** (`compare_causal.txt`, three worlds): the same picture, 53, 54 and 76 % granite, 0.98, 0.99 and 0.48 times the people.

**What a user would notice** on a new world or after Auto-populate, on nothing else:

1. The Lithology row and the Rock row of the Sample panel name the same rock, and the Resources and Soil layers follow the rock that is drawn. Today they contradict each other on about five cells in six.
2. About a quarter of the towns stand elsewhere, and nearly all have another name: names are dealt out in order, so one more or fewer place shifts the rest (of 36 standing towns 1 to 6 keep theirs). That is so for every change
   of the siting.
3. On a whole world the countryside feeds half to two thirds of the people it did, and lead, silver and flint become rare.

**Pictures (OG-10), not looked at by anybody yet, judged by script** (`sheets.txt`): `sheets/k800.jpg`, `sheets/k3200b.jpg`, `sheets/planet2.jpg`. Left before, right after (both switches on): the whole map with its towns, 4 and 16
times closer where most places changed, and the app's own Lithology layer with its legend. By the app's own route, tiles with its rivers (`tools/app_tiles.gd`, `tools/tiles.sh`); the dots are mine, the places of each in `towns.txt`. The land itself is the same to the eye:
at most 0.7 % of the pixels differ clearly, and those are the dots.

## 5. For the owner

**When does the switch go on?** The step does what was asked: one rock for the map and the towns. But the rock itself has far too little limestone, sandstone and shale on whole worlds.

- **A, my advice:** give the rock column its missing sedimentary cover first (a step of its own: the interiors of continents carry wide sheets of limestone and sandstone, thin on the old shields), measured against the Earth's shares above, then
  switch this on. It moves the land a little too, through karst and the carve widths.
- **B:** switch on now. Maps up to 3 200 km change moderately; whole worlds lose half of their rural people and most of their lead, silver and flint until the cover is built.
- **C:** switch on now, and count the inside of a planet's continents as mixed sediment for soil and ore. Quick, and again a second rock beside the map's.

Two small ones, with defaults: building stone from tuff is worth 0.15, like andesite, although Rome was built of it (default: leave it with the seven classes until they are extended, as Ruling BJ says); the class name "Basalt (oceanic)" on a plateau on land
(default: "Basalt", in the text lane).

## 6. Gates, both switches off

`gates.txt` (`tools/gates.sh`). The digests come from binaries built without the whole-program pass, as in LC-31.

| Gate | |
|---|---|
| Tests of `cartalith-terrain`, `-engine`, `-civ`, `-godot`, with the goldens, layering and GT-save's io route | 5 194 passed, 0 failed, 252 ignored |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`, 43 places, 60 ways: the reference |
| GT-world | 1 855 recorded lines, all equal, by one run; 21 more, seven each of `civ.rock_column`, `params.civ.rock_column` and `params.rebound_lifts_beds` (`gt_world_lines.txt`, complete, can replace the two-file record) |
| GT-trace | the graph 15 passed; the recorded worlds, both orders, 5 passed |
| `fh_r2_baseline`, `g1_baseline` | 7 and 5 passed |
| GT-switch | the app and the engine dump hold the two new lines, both `false`; the other two dumps are R0's |
| Clippy, the four crates, all targets | nothing on an added line |
| `causal_tail` on | section 4's three worlds; section 1's three |

`crater.own_age` and `volc.age_weathering` were off throughout.

**Mutants** (`tools/mutants.py`, `mutants.txt`): 18, all killed, the controls green: 2 in the lift, 4 in the reading, 12 in the wiring (the switch, the keep rule, a world
without a column, the saved record, the trade, the army, Recompute, the layers, the panel, the wildlife cache). After the gates only a lint attribute on
`compute_civilisation` and its line pin were added; layering and the new tests ran again.

**Not run:** the full suite (the verifier's); GT-save's app route, GT-frame and any other windowed probe; GT-coast (the reference worlds and GT-world hold the terrain with the switches off), GT-lod, GT-export, GT-info; timing; a device; the suite
with the switches on.

## 7. For the merge and the switch-on

- `compute_civilisation` takes `peak_m` after `map_width_km`; `KeptCiv`, `CivData`, `MilWorld` and `FieldRefs` have a new field. A lane that adds a call or a literal of these will not compile until it names it.
- The switch-on (after SW-1, or as part of it if the owner says B): `params::defaults` on for `rebound_lifts_beds` and `civ.rock_column`, two hidden `PARAMS` rows, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`. The first moves the land a little, so every
  terrain record moves with it; the second only the `civ` ones (GT-bench `civ=`, `fh_r2_baseline`, `g1_baseline`, GT-world's `civ.` lines). A stored civilisation needs no load rule: absent reads as the older label.
- For `OUTSTANDING_WORK.md`: the rock column's missing sedimentary cover (section 5, A); the Erode tool's rebound and its undo (section 1); the drawn map still uses the label (GF-9's render half); the class name "Basalt (oceanic)".
