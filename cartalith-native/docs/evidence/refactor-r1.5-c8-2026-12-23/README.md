# C-8: the civilisation reads the world's rock (2026-12-23)

`REFACTOR_PLAN.md` row C-8 (RX-04; Ruling LC item 7, Q-3). Branch `r1.5-c8` from `1f47f6cdf`, worktree `C:/cw/c5`, not pushed.
Two switches, both off, both without a `PARAMS` row (D-2): `rebound_lifts_beds` (part 1) and `civ.rock_column` (part 2).
Checked apart (`refactor-r1.5-c8-verify-2026-12-23/`): merge with both off, and leave them off for now. Its faults 1 to 6 are mended or answered here.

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

**The river is the cause, shown directly by the checker:** with the rivers of today's land kept, the 673 m become 52 and the 499 m become 343, and what is left is the belt breach's cut, not the lift's.

**The control, corrected.** I wrote first that any tiny change does the same. That is too strong. One cell of dry land raised by about a millimetre almost never moves a river: 2 of my 36 tries did (both on the ice world in the causal order, 7 and 15
river cells, one cell of the map by 60 m), none of the checker's 40. Many cells at once did in one run of my six (42 river cells, the same 60 m) and one of its eight. So a change of a millimetre can do as much as the
lift, but seldom; the lift changes the rock under some hundred cells and moves a few rivers on every world. What the control shows is only that the size of such a cell says nothing about the size of its cause.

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
and Auto-populate read the switch; Recompute, Generate roads and Seed villages keep the layer's own, whatever the switch says (until the check, a layer on the column lost its rock there with the switch off; the test now holds all
four cases); a saved project carries it (`rock_column` in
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

A test reads the sources and fails when a new caller of the old label, of the chooser (`civ_lithology`, which handed `false` is the label) or of the column itself appears; the checker had found the way through the chooser open.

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

Shares are of the area: a planet's rows count less towards the poles, as the Earth's figures do (the first version counted cells; the regions are the same either way).

**The two models have little in common:** on 8 to 28 % of the land they name the same class.

| % of the land, mean of ten | granite | metamorphic | basalt, andesite | limestone | sandstone | shale |
|---|---|---|---|---|---|---|
| before | 8 | 38 | 4 | 17 | 15 | 19 |
| after | **56** | 8 | 4 | 8 | 18 | 6 |
| after, the two planets | **73, 79** | 3, 5 | 0 | **2, 0** | 20, 13 | 3, 2 |
| Earth's land (GLiM, Hartmann and Moosdorf 2012; read at [the data set's page](https://csdms.colorado.edu/wiki/Alldata:GLiM), not in the paper) | 7 plutonic | 13 | 6 | about 21 (a third of the sediments) | 43 other sediments | |

**So the column shows too much granite and too little sedimentary rock, on a planet by a factor of ten.** The checker found why: the column starts every continental cell as granite and lays cover only in low ground, and that rule has two errors besides
(section 8). It is a property of the rock model since GF-1, already on the map's Rock row; this step makes the towns live on it. Against the Earth's four groups the old label is even the nearer of the two (44 points off, the column 88).
The label is wrong in another way: it calls 38 % of the land metamorphic and lets rain decide between limestone and sandstone.

| | 150 | 400 | 800 | 800 belts | ice | 1 600 | 1 600 belts | 3 200 belts | planet | planet |
|---|---|---|---|---|---|---|---|---|---|---|
| People the land feeds, after / before | 1.00 | 1.12 | 0.96 | 1.23 | 1.09 | 0.83 | 0.98 | 0.98 | **0.72** | **0.49** |
| People in the places | 1.20 | 1.08 | 1.11 | 0.84 | 1.01 | 0.93 | 1.01 | 1.22 | 0.98 | 0.95 |
| Places | 40, 41 | 44, 44 | 47, 48 | 44, 45 | 41, 42 | 44, 43 | 45, 45 | 52, 50 | 56, 50 | 48, 50 |
| of those before, still on their cell | 28 | 35 | 36 | 29 | 37 | 35 | 33 | 36 | 33 | 35 |

- **Towns.** 337 of 461 places (73 %) stand on the same cell, and at 87 of the 100 largest a place still stands within three cells. The capitals stay six.
- **Resources, % of the land that has any, mean of ten:** building stone 59 to 70, tin 46 to 64, iron 25 to 16, lead 17 to 10, silver 13 to 10, flint 17 to 8, gems 12 to 9, alum 16 to 12; copper, timber, clay, gold,
  salt, obsidian and sulfur the same within two points. **On the two planets lead and flint go from 24 and 44 % of the land to 0 to 3 %, silver from 13 to 1 to 3 %**, because limestone all but disappears there.
- **Trade, places that sell, all ten worlds:** flint 161 to 77, lead 167 to 85, silver 137 to 81, gems 83 to 42, iron 178 to 112, tin 150 to 114, building stone 224 to 160; clay 308 to 320, timber 285 to 278, copper 111 to 102.
  More places buy iron (243 to 312) and building stone (117 to 156): the stone now lies in large areas instead of being scattered, so more places have either plenty or none.
- **With the beds lifted as well** (`column+beds`): the classes move by at most 0.3 % of the land, the number of places by at most two.
- **With C-2 on** (`compare_causal.txt`, three worlds): the same picture, 53, 54 and 79 % granite, 0.98, 0.99 and 0.49 times the people.

**What a user would notice** on a new world or after Auto-populate, on nothing else:

1. The Lithology row and the Rock row of the Sample panel name the same rock, and the Resources and Soil layers follow the rock that is drawn. Today they contradict each other on about five cells in six.
2. About a quarter of the towns stand elsewhere, and nearly all have another name: names are dealt out in order, so one more or fewer place shifts the rest (of 36 standing towns 1 to 6 keep theirs). That is so for every change
   of the siting.
3. On a whole world the countryside feeds half to three quarters of the people it did, and lead, silver and flint become rare.

**Pictures (OG-10), not looked at by anybody yet, judged by script** (`sheets.txt`): `sheets/k800.jpg`, `sheets/k3200b.jpg`, `sheets/planet2.jpg`. Left before, right after (both switches on): the whole map with its towns, 4 and 16
times closer where most places changed, and the app's own Lithology layer with its legend. By the app's own route, tiles with its rivers (`tools/app_tiles.gd`, `tools/tiles.sh`); the dots are mine, the places of each in `towns.txt`. The land itself is the same to the eye:
at most 0.7 % of the pixels differ clearly, and those are the dots.

## 5. For the owner

**When does the switch go on?** The step does what was asked: one rock for the map and the towns. But the rock itself has far too little limestone, sandstone and shale on whole worlds.

- **A, advised by the builder and the checker:** give the rock column its missing sedimentary cover first (section 8), then switch both on together.
- **B:** switch on now. Maps up to 3 200 km change moderately; whole worlds lose a quarter to half of their rural people and most of their lead, silver and flint until the cover is built.
- **C:** switch on now, and count the inside of a planet's continents as mixed sediment for soil and ore. Both advise against it: again a second rock beside the map's.

**A question with it, nothing changed:** building stone from andesite and from tuff is worth 0.15 of 1, less than sandstone (0.45). Andesite was the cut stone of Inca Cusco, tuff of Republican Rome (sources in the check's section 6). Should andesite count as basalt
(0.70) and tuff as sandstone (0.45)? The values are the HTML's, so a change is a deliberate one, and it needs tuff as a class of its own.

One small one with a default: the class name "Basalt (oceanic)" on a plateau on land (default: "Basalt", in the text lane).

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

**After the repairs that followed the check** (`gates_after_check.txt`; both switches off): GT-bench CPU the reference; GT-world 1 876 lines, identical to the step's own; layering 13, the stage graph 15, the step's tests with those of the save, the
rebuild and the kept places 199, all passed; clippy on engine and app nothing on an added line. The fourth case of the keep rule was red before the repair. Seven mutants, all killed: the four of the keep rule and the switch in their new
wording, the trade on the label, and landmarks and data export put on the label through the chooser, which survived before.

**Not run:** the full suite (the checker ran it: 7 781 passed, 0 failed); GT-save's app route, GT-frame and any other windowed probe; GT-coast (the reference worlds and GT-world hold the terrain with the switches off), GT-lod, GT-export, GT-info; timing; a device; the suite
with the switches on.

## 7. For the merge and the switch-on

- `compute_civilisation` takes `peak_m` after `map_width_km`; `KeptCiv`, `CivData`, `MilWorld` and `FieldRefs` have a new field. A lane that adds a call or a literal of these will not compile until it names it.
- The switch-on (after SW-1, or as part of it if the owner says B): `params::defaults` on for `rebound_lifts_beds` and `civ.rock_column`, two hidden `PARAMS` rows, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`. The first moves the land a little, so every
  terrain record moves with it; the second only the `civ` ones (GT-bench `civ=`, `fh_r2_baseline`, `g1_baseline`, GT-world's `civ.` lines). A stored civilisation needs no load rule: absent reads as the older label.
- **Two tests go red at the switch-on and are part of it** (found by the check):
  1. `knowledge_bridge.rs::committed_fixture_worlds_equal_what_the_engine_produces_today`: its committed worlds are made again.
  2. `project_bridge.rs::a_saved_world_reopens_as_the_world_that_was_saved`: it saves without the rock column. Give it the column, and keep the old form as a test of the next point.
- **A project whose rock column is damaged** opens with its civilisation marked as on the column, reads the label, and its soil, ore and trade change; a Recompute then keeps the label for good. Today's warnings name only the rock readouts and Rock paint
  (`geology_save.rs`, "the world opened without its geology column", and `project_bridge.rs::project_open`, "a geology column, but not a usable world substrate"). To name the rest takes new words, so nothing is changed. **Proposed, for the owner, added to
  both only when the civilisation was on the column:** *"Its towns were placed by that rock. Until you use Auto-populate, their soil, ore and trade are read from an estimate of it and can differ from what they were."*
- For `OUTSTANDING_WORK.md`: the cover (section 8); the Erode tool's rebound and its undo (section 1); the drawn map still uses the label (GF-9's render half); the class name "Basalt (oceanic)"; the owner's question on andesite and tuff.

**Joining with `r1.5-lc32`** (read at `7d6a9e5f8`; that lane is being extended). One conflict today, `cartalith-engine/src/lib.rs`, twice the same: each branch adds a field after `WorldParams::causal_tail` and its default after `causal_tail: false`. **Keep both, side by side**, `rebound_lifts_beds` then
`seam_fit`; they are independent and neither reads the other. Then:
- `cartalith-terrain/src/geology.rs` merges by itself (a comment there, a comment here; the lane's open edit in `build_geology`, the core of a cone over the date line, is not near mine).
- `stages/carve.rs`: mine is the comment of `light_erosion`, theirs the arguments in `river_carve`. No overlap.
- Any call of `compute_civilisation` that lane adds needs `p.peak_m` after `p.map_width_km`, and any `KeptCiv` or `FieldRefs` literal the new field.
- `layering.rs`: add the two lanes' lines per file on the merged tree, do not take either number.
- Records on the merged tree with all switches off: GT-bench as it is; GT-world 1 855 lines equal and 28 more (`civ.rock_column`, `params.civ.rock_column`, `params.rebound_lifts_beds`, `params.seam_fit`, seven routes each); two more lines each in GT-switch's app and engine
  dump from here, one from there.
- With both on, a planet's rock at the date line follows LC-32: the crust's age and the volcanoes the column reads there move, so the switch-ons' records are taken once, together.

## 8. The row for the plan: the rock column's sedimentary cover

For `REFACTOR_PLAN.md`, if the owner says A. Not started. Numbers from the check's section 2 and `variants.txt`.

| Part | What |
|---|---|
| **Id, name** | C-8b: **continents wear their sediments.** Inside continents sandstone, limestone and shale lie by default, and bare granite is the exception. Behind its own switch, a struct field only (D-2): `geology_cover` |
| **Why** | On planets 47 to 80 % of the land is granite and 21 % sediment; on Earth 7 % plutonic, 13 % metamorphic, 64 % sediment. Erosion lays bare 0.01 % of it: it is all there before the first rain |
| **Error A** | `build_geology` compares a cell with a wide average of the ground around it, **the sea floor included**, so land near an ocean always counts as high. Take the average with the sea at sea level. Granite falls by 13 and 2 points on two planets, 0.3 to 6 on regions |
| **Error B** | The widths (`W_OROGEN`, `W_LOW_BLUR`, all multiples of `blur_r`) are **counted in cells**: no cover within 1 057 km of a margin on a planet 2 048 cells wide, within 2 113 at 1 024, 21 on an 800 km map. Give them in km. The same planet shows 72 or 68 % granite by its resolution alone |
| **The rule** | With both errors mended a planet still has 48 to 60 %, because "cover only in low ground" is wrong for a craton. So turn it round: cover is laid everywhere on continental crust but (1) belt cores, arcs, rifts and volcanoes, as now; (2) **old shields**, broad patches of bare basement in the crust's old inside; (3) where it thins out towards those. The patches are drawn **in the planet's own km** by `PlanetFrame`, as `foreland::column_at` draws the belts' cover, so a region cut from a planet shows the planet's rock. `PlanetFrame` must then exist on every world, not only with belts |
| **Facies** | broad: limestone where the shallow sea was warm (latitude, as now), sandstone near the shields, shale between; the seven classes take them as they are |
| **Thickness** | some hundred metres to a few km in the basins, thinning to nothing at the shields' edges. Today 40 to 360 m. The figures need sources; the lane brings them to the coordinator before pinning any |
| **Beds and the save** | the column has two beds, so under the shale there is nothing and a canyon never reaches granite. **First form, no change of format:** the basement as the bed below, one kind of cover above it. **Second form:** a third bed, `rock_base.u8` and `rock_contact2.f32`, 5 bytes a cell, as optional rasters without a new `geology` version, as the volcano table was added: an older build reads the two upper beds and drops the third when it saves. `exposed`, `beneath`, `lift_column`, Rock paint, undo and both save sides go with it. Take the first form unless its pictures fall short: the owner's choice |
| **The test** | shares **by area** against the four GLiM groups, on ten planets and ten regions: plutonic and metamorphic together at most 30 % on the planets' mean and at least 10 (Earth 20), sediment at least 50 (Earth 64), limestone 10 to 30 (Earth about 21); the same planet at 1 024 and 2 048 cells within 3 points; a region within 10 points of the same window of its planet. The bars are my proposal, to be agreed before the build |
| **What moves** | the land, through karst, the runoff and the carve widths, so **every terrain record once**: GT-bench, GT-world, GT-coast, GT-lod, GT-export, GT-info, GT-frame, `fh_r2_baseline`, `g1_baseline`, the recorded worlds that run with the app's settings, the committed fixture worlds, the re-save records. Also the Rock row and layer, the rock tones of the near tiles, rock-formation and karst landmarks. No JS golden: the parity path has no column. Saved worlds keep their column; a regenerate changes it |
| **Lakes** | more limestone inside continents means more karst: count lakes and closed hollows before and after (GF-5's bar B8 chose the 15 m on today's rock) |
| **Switch-on** | together with `rebound_lifts_beds` and `civ.rock_column`, after LC-32 and SW-1, so that the records move once. Pictures first (OG-10): the map, the rock layer and the towns, three planets and three regions |
| **Size, model** | about C-8's. Opus xhigh / Opus high |
| **Rollback** | switch off; a world made with it keeps its column |
