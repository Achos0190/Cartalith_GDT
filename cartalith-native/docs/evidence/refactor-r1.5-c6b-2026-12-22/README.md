# Softer variants, for the owner's choice (Ruling LC item 29)

The owner saw the first frames: **too much gone**. Sections 1 to 7 below describe the approved numbers; this part is what came after.

**The depth no longer jumps at 3.2 km.** From 2 to 4 km a new crater's depth now runs straight from the simple law (284 m) to the complex
one (259 m). The range is Grieve 1987's: about 2 km in sedimentary rock, about 4 in crystalline. Osinski et al. 2022 find the two rocks less
far apart, near 3 km; Collins et al. 2005 use 3.2 (read in the paper's own text; the other two only as search extracts). The depth still falls by
9 % over that range, because the two laws are 9 % apart; no join can remove that. **Bar 3** therefore holds but for that range, where the
share kept falls by at most 0.02 (before: 0.12 in one step). Test and mutant `jump_at_4_km`.

## The variants

The same rule with other numbers (`WearRule`; `CraterParams::wear`, temporary). Surface age stays at 100 million years in all of them: a
lower one makes no crater younger, it only takes the old ones away.

| Number | Range | Approved | A | B | C |
|---|---|---|---|---|---|
| Share left after settling | 0.45-0.59, data | 0.52 | **0.59**, top | 0.52 | 0.52 |
| Quiet ground, m per million years | 1-8, sources | 4 | **1**, bottom | 4 | **1**, bottom |
| Mountain belt, m per million years | 180-600, judgement | 367 | **180**, bottom | 367 | 367 |
| How the belt weight bites | no source | as it is | **squared**, spares a belt's edge | as it is | as it is |
| Rim's own fading, per million years | 0.13-0.62, extrapolated | 0.30 | **0.13**, bottom | **0, outside** | **0, outside** |

B and C let a rim wear only with its ground, which is **outside the sheet's range**. At 0.13 every rim is gone after about 20 million years, so
B inside the range would look like the approved rule. The support is thin: Deep Bay (13 km, about 99 million years) still has a ridge of up to
100 m round it, from an encyclopedia; against it, Brent (396 million years) has no rim. C is not "A with belts as approved": that would look like
A on every sheet but the belt edge, so I used the column to show lasting rims on slow ground.

| Truth and effect | Today | Approved | A | B | C |
|---|---|---|---|---|---|
| Miss, 16 real craters, points of 100 (12 fitted / 4 held out / all) | 47 / 46 / 47 | 19 / 17 / 19 | 20 / 14 / 18 | 19 / 17 / 19 | 18 / 16 / 17 |
| Miss, six real rims | - | 36 | 41 | 46 | 46 |
| Median depth left, quiet land | - | 88 m | 143 m | 88 m | 125 m |
| Median depth left, belt weight 0.1 to 0.9 | - | 0 m | 64 m | 0 m | 8 m |
| Craters on quiet land with a rim over 10 m | - | 6 % | 18 % | 92 % | 100 % |

(The last three rows are arithmetic over the 837 land craters of the 20 worlds: `tools/variant_counts.py`, before later stages. The misses are the
engine's own: `c6b_variant_miss`.)

**Being more visible costs nothing against the real bowls.** The 16 craters even prefer slower ground; 4 m was chosen from erosion studies,
not fitted. Craters that lasted sit on the slowest ground, so they do lean that way. It costs something on the rims, which rest on six craters.

**What the eye gets** (`data/variant_contrast.txt`: spread of brightness inside the crater at x16):

| Crater | Today | Approved | A | B | C |
|---|---|---|---|---|---|
| 136 km, 83 million years, planet | 49 | 24 | **45** (its lake stays) | 19 | 19 |
| 4.7 km, 79 million years | 16.0 | 10.2 | **14.4** | 10.0 | 13.4 |
| 7 km, 3 million years, lowland | 25.9 | 13.3 | **14.6** | 12.5 | 12.8 |
| 5.3 km, 2.7 million years | 17.5 | 9.2 | **9.6** | 8.5 | 8.5 |
| 9.5 km, 99 million years, belt edge (weight 0.30) | 34.6 | 26.2 | 25.8 | 26.2 | 25.6 |

(On the belt edge the mountainside's own light and dark hides the difference from this measure. A does keep a hollow there: 38 % of the
depth, against 1 % in the approved rule.)

**I would choose A.** It is the only one that brings old craters back, every number is inside its range, and it misses the real craters no more
than the approved rule. **Lasting rims do not help the eye**, which I had expected them to: the sheet fixes the depth from rim to floor, so a rim
that stays takes that height from the bowl.

**What A does not do:** young and lowland craters stay about half as strong as today. Today draws them 1.2 to 3.9 times deeper than real new
ones, and no number inside the sources gives that back. If they still look too faint, the honest way is a drawing choice (for example all craters
1.5 times too deep), said as such. It is not built.

**If A is chosen, bar 2 must be set again.** It asks that 45 to 70 % of the quiet land craters keep over a quarter; A and C keep 100 % (approved
62 %). In belts A keeps 10 %, just inside. Lakes with A: 116 -> 102 on 4242 and 39 -> 37 on 246371 at 800 km (approved: 100 and 36). The other
worlds' lakes were not counted for the variants.

Sheets, five columns, rows x1, x4, x16, in `sheets/variants/`:
- `1_old_large.jpg`: only A keeps the lake that today's crater has.
- `2_old.jpg`: a faint hollow in A, almost nothing in the others.
- `3_belt.jpg`: the middle of a belt; no variant keeps this one.
- `3b_belt_edge.jpg`: the edge of a belt; A keeps a hollow, the others nearly nothing.
- `4_lowland.jpg`: all variants are much shallower than today, A least.
- `5_young.jpg`: about as sharp as a crater on a normal map gets, in every variant.
- `6_region.jpg`: a whole map, and the part of it with the most craters.

## Why 4242 at 800 km loses 8 towns

**It loses no town.** The 40 places the generator sites (its cap at this size) are there in every arm. What goes are 8 roadside hamlets, founded
by a dice roll where roads meet away from a town: the meetings fall from 35 to 9 (`data/why_4242.txt`).

The chain: today's over-deep craters pull land under the sea. The sea level is solved for a fixed share of land, so without them it comes out 1.14 m
higher (the reason is read from the rule; the 1.14 m is measured). 4242's shore is flat: 3 437 coast cells change side. 19 of the 40 towns move,
17 of them by the sea. Other towns give other roads and fewer meetings. Sea level, ground, rivers and weather each do part of it: any one alone
costs 3 to 4 hamlets.

**It is not a fault of the craters, and not of one crater's shape.** Towns follow the changed shore. But the placement is touchy: taking one of
today's craters away (count 99 instead of 100) moves 10 of the 40 towns and costs 3 hamlets, while 3 cm of noise on the ground moves nothing.
**All variants give the same result on 4242** (40 towns, no hamlet). On the other five worlds the variants stay within 4 places of today
(`data/settlements_by_rule.txt`).

## The unexplained crater (bar 5)

4242 at 1 600 km, cell (837, 809): **a river mouth**. The crater lies two cells from a steep shore; the river that passed next to it now runs through
the bowl and leaves at 1 m above the sea. With the river carve off the crater is 41 m deep, as the rule says; ice, karst, pit fill and volcanoes
make no difference (`data/probe_837_809.txt`). The census missed it because the river's cells lie beside the crater's centre, not on it.

---

# R1.5 step C-6b: craters wear by their own age and by where they lie

2026-12-22, branch `r1.5-c6b` on `17abf8ab`. CO-4 and CO-10 of `CAUSAL_ORDER_DESIGN.md`; owner Ruling LC items 8, 11, 13 and 20; the
rule and its constants are those of `refactor-r1.5-c6a-2026-12-21/CRATER_CALIBRATION_SHEET.md`. Behind `crater.own_age`, **off in the
app until the owner has seen the frames** (OG-10).

Not merged and not switched on. What was not run is in section 6.

## 1. What was built

- `cartalith-terrain/src/crater_age.rs`: the rule (`kept`), the depth of a new crater (`fresh_depth_m`), the slider (`slider_speed`), the
  two crater shapes (`CraterForm`), and the levelling under craters (`level_under_craters`).
- `stamp_craters` is now `place_craters` (every random draw) followed by the stamp. `stamp_craters_on` takes the ground the craters strike.
  With the switch off both are the old arithmetic, bit for bit.
- Stage S9 (`relief::craters`) reads the belt weight S6 made, at each crater's centre, and an estimate of the sea level, from which it gets
  metres per height unit. Stage S12 (`relief::remap_land`) levels the ground under the craters and puts each back.
- "Mountain belt" is `orogen::belt_weight`, 0 to 1, the weight that already protects ranges in the levelling. Between the two speeds the
  blend is geometric: 4 m/Myr at 0, about 38 at a half, 367 at 1. `None` means the relief stage did not run; the craters then wear at the
  quiet speed.
- The slider: `4^(2s - 1)`, so 1 at the middle, a quarter at the left end, four times at the right. **The reach of 4 is my choice**: the
  owner set the middle, the direction and "never zero". Four puts the left end's quiet ground at 1 m/Myr, the lowest the sources allow.
- Two more judgements the sheet leaves open: the rim is a fifth of a new crater's rim-to-floor depth (the proportion the stamp always
  drew), and the central peak shrinks with the bowl as well as with the rim, so a filling floor buries it.

### CO-10 is not a protection mask, and why

The plan has the levelling spare craters "as it spares volcanoes", with a protection weight. That is wrong for a hole. A protected cell
keeps its height above the sea while the land round it sinks: right for a cone, but it lifts a crater's floor out of the ground. On a test
mountainside a 200 m deep bowl became a hill about 1 800 m high (`a_protection_weight_would_turn_a_crater_into_a_hill`). A closed bowl
escapes that only because Ruling II already keeps basins. So the craters are lifted off, the ground levelled, and each crater put back at
its own depth: 200 m stays 200 m, on flat ground and on a slope. Without either, the bowl on the slope kept 49 m of its 200.

## 2. The sheet's nine bars

Six worlds are the sheet's own (its section 6); "all" adds 14 more (`data/census_tables.txt`, every crater in `data/census.tsv`).

| # | Bar | Result | |
|---|---|---|---|
| 1 | The sheet's 16 rows within 0.01, miss at most 0.21 | all 16 equal the sheet's two-decimal column; miss under 0.21 (today 0.47) | HIT |
| 2 | Belt: at most 10 % keep over a quarter. Quiet: 45 to 70 % | belt 2 of 48 (4 %), quiet 70 of 118 (59 %); all worlds 3 % and 64 % | HIT |
| 3 | Kept never rises with age or speed, never passes 1, rises with size | all true but one: **across 3.2 km it falls**, because the approved depth law drops from 459 m to 237 m there | **NOT HIT** at that one width; since joined from 2 to 4 km, at most 0.02 |
| 4 | Surface 10 000 years old: bowl at least 80 %, rim 99 % | 81 % and 99.7 % for a 1.2 km crater | HIT |
| 5 | Same depth in metres at every grid; never deeper in the finished map than a new one | as stamped 0.93 to 1.02 of itself from 2 048 to 4 096 cells; 8 of 2 270 deeper than new, 6 of them under a river | HIT for the grid; depth HIT, all explained |
| 6 | Count, place and size the same; switch off byte-identical | same craters and the same shock-mark cells in every pair; off-gates in section 5 | HIT |
| 7 | Crater lakes before and after | reported below | done |
| 8 | CO-10: crater depth survives the levelling, height curve in its bar | on a levelled world without later stages every crater standing alone keeps its depth within 10 % and 8 m; land height quantiles of the classic worlds move by 0 to 1 m | HIT |
| 9 | Frames at four zooms: a belt, a quiet lowland, a large old crater, a young surface | `sheets/` | made; the owner judges |

**Bar 3** was answered by the owner: see the first part of this file.

**Bar 5.**
- *Grid.* The same craters at 2 048 and 4 096 cells (`data/grids.txt`): stamped depth 0.93 to 1.02 of itself. In the finished map the
  typical crater is 1.03 times as deep at 4 096 (before: 1.29 to 1.38 times), but single ones differ more (middle half 0.90 to 1.48),
  because rivers and ice fall differently on the finer grid. **8 192 cells was not run as a whole world** (memory, with two other lanes
  working); the unit test covers three grids at the stamp only.
- *Never deeper than new.* On the sheet's six worlds 0 of 607 (today 295). On all worlds 8 of 2 270 (today 803; `data/deeper_than_new.txt`).
  One lies at sea inside a 139 km crater. Six of the seven on land have a carved river through their middle, against 27 of 316 land craters
  on those worlds, so the river cut them (the bar allows that). The seventh (3.45 km on 4242 at 1 600 km, 343 m against 245) has none and
  its cause is in the first part of this file.

**The 16 dated craters through the engine's own code** (`the_rule_is_the_sheets_on_its_sixteen_craters`): the share kept is the sheet's
"Proposal" column. The large misses are therefore the same: Pingualuit 0.51 against 0.89, Meteor Crater 0.54 against 0.86, Deep Bay 0.20
against 0.52 (too worn), Wolfe Creek 0.52 against 0.28 (too fresh).

## 3. What changes

2 270 craters on 20 worlds, 837 on land and 1 433 at sea.

| Land craters | Number | Over a quarter kept | Median depth in the finished map, before -> after | Crater lakes, before -> after |
|---|---|---|---|---|
| in a belt (weight 0.5 up) | 167 | 3 % | 147 -> 0 m | 18 -> 0 |
| between | 44 | 11 % | 192 -> 3 m | 11 -> 1 |
| quiet (under 0.1) | 626 | 64 % | 170 -> 65 m | 228 -> 85 |

- By age on quiet land, median share kept: under 10 million years 0.49, 10 to 50 0.39, older 0.20.
- **A sharp young crater is rare**: 6 of 837 land craters are under a million years old, none under 100 000 years. To show one I had to
  make a surface 2 million years old with the crater count at 2 500 (the slider's normal is 100).
- By width on land: 294 under 2 km, 112 to 3.2 km, 224 to 20 km, 124 to 60 km, 83 wider.
- **Lakes.** All lakes on the 20 worlds: 1 543 -> 1 348 (13 % fewer), lake cells 804 574 -> 794 196 (1.3 % fewer). A bowl of a few tens of metres often holds none.
- **The finished map holds 79 % of the stamped depth** (median; half the craters 55 to 91 %). Carving and ice take the rest. On planets
  70 %.

**Better.** Craters in mountains vanish instead of standing brand new; depth no longer depends on the grid; no 1 600 m deep pit from a
13 km crater, no 2 700 m one inside a 139 km crater.

**Worse, or a cost.**
- About two thirds of the crater lakes go, on quiet ground too. Lakes are already short in the app (`POST_REFACTOR_DECISIONS.md` item 1).
- Craters are harder to see at x1 and x4. Few are sharp.
- The sea level moves a little on Earth-like worlds, because it is solved on the land with its craters: 0 to 0.0003 height units, at most
  about 8 m. The coast moves on 0 to 0.2 % of the map's cells (most: seed 4242, 3 437 cells at 800 km and 4 768 at 1 600 km).

**Settlements, time and memory.** 
- Settlements (`data/settlements.txt`, before -> after): five of the six worlds keep 41 to 56 towns within 4 of the old count, and 37 to 44 stand
  within 20 cells of where they were. **4242 at 800 km changes much more: 48 -> 40 towns, 21 on the same cell, 4 of the ten largest stay**, and its
  roads go from 76 to 57. Its coast is flat and moved most. 314159 goes from 41 to 45.
- Time: 16.4 s [10.4..33.0] off against 18.4 s [8.4..35.5] on (median of 5 pairs, seed 12345 Classic, 800 km, 2 048 cells). Two other lanes
  were building, so the spread is far wider than any difference: **no time cost can be read from this**.
- Memory, counted from the code and not measured: two more grids of 4 bytes a cell between S9 and S12 on worlds the substrate did not level
  (21 MB at 2 048 x 1 311), and one short-lived one for the sea estimate.

## 4. Frames (`sheets/`, before left, after right, rows x1, x4, x16, x64)

`tools/judge.py` compared every pair (`data/judge.txt`): the change lies inside the crater, and 0 to 2.5 % of the pixels round it move at x1 and
x4. More moves at x16 and x64 where a lake or a river changed (most: 31 % and 85 % round the 12 km crater in a belt on 246371). The detail
outside the crater is the same to within 2 % on the 800 and 3 200 km worlds, with one exception up (246371's belt, x64, 7 % more). On the
planet it falls by up to 12 % (`lowland`, x64) and 9 % (`young`, x4): neighbouring craters lost their edges there too.
**I judged by numbers, not by eye**, as the brief asked.

- `old_*`: an old, wide crater on quiet ground. After: a soft, shallow, rimless bowl. The clearest is `old_4242_earth_planet` (136 km).
- `belt_*`: a crater in a mountain belt. After: all but gone. The clearest is `belt_246371_earth_800` (12 km).
- `lowland_*`: a crater in quiet lowland. After: shallower, still there.
- `young_*`: the youngest land crater of each map, 1 to 12 million years old.
- `youngsurface_*`: the 2-million-year surface. `youngsurface_young` is 20 000 years old, 1.2 km, with its rim.
- `region_*`: the whole map. Under 0.3 % of it changes at x1.
- `slider_*`: the switch on, the slider at its left end, middle and right end.

## 5. Gates with the switch off

`gates/off_gates.txt`; run again with `tools/gates_off.sh`.

| Gate | Result |
|---|---|
| `cartalith-terrain`, `cartalith-engine` tests, goldens untouched | 603 and 410 passed, 0 failed |
| GT-coast | 90 of 90 identical |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` |
| GT-world | 413 of 420 lines equal; the other 7 are the `params` folds, which hold the whole parameter table |
| GT-trace, `stage_reference` | 19 worlds, both orders, equal; `stage_graph` 15 passed, its text extended (section 7) |
| GT-switch | only `CraterParams.own_age: false` is new (since then also `CraterParams.wear`, temporary; not run again) |
| GT-layer, clippy | 13 passed; no diagnostic in the new files or `relief.rs` |

20 mutants, one or more per rule, all killed (`data/mutants.txt`, `tools/mutants.py`). Three survived the first run (the slider's hold on
rims, each crater's own age, metres per unit); the first two got a test, the third a sharper mutant, since its value lay within 3 % of the
right one.

## 6. Not run, and open

- **Not run:** the full workspace suite (the verifier's), GT-save, GT-base, GT-lod, GT-export, GT-info, GT-frame, the GPU arm of GT-bench,
  the whole-workspace lint comparison, a finished world at 8 192 cells, the app itself in a window (the frames come from the shipped render
  functions, not the shell), a clean timing.
- **Open for the owner:** which variant. (The step at 3.2 km, the lakes and the slider's reach are answered: Ruling LC item 29.)
- Craters at sea wear at the quiet speed, as the sheet says, with no source.

## 7. For the merge

- **C-2** (drivers, tails, stage graph): `lib.rs` `generate_terrain_inner`, the calls of `relief::craters` (two arguments more, returns
  `crater_relief`) and `relief::remap_land` (one argument more); `CraterParams::own_age` beside C-2's fields. `tests/stage_graph.txt`: two
  rules added by hand (S6 before S9, S9 before S12), one allowance (`crater_relief <- field`), the generated part to be rewritten with
  `STAGE_GRAPH_WRITE=1` on the merged tree; `tests/stage_graph.rs` names `stamp_craters_on` in I-7.
- **C-5** (volcanoes): `cartalith-terrain/src/lib.rs`, only the crater functions touched (`stamp_one_crater`, `stamp_craters`, new
  `place_craters` and `stamp_craters_on`) and one `pub mod` line; `cartalith-godot/tests/volcano_appearance.rs`, one `mod` line. The frame
  harness draws without C-5's `with_edifice_frame`, so rebuild it after that merge if its frames are to show the furrows.
- `relief::ceiling` lost its inline "old top" to `under_old_top`, which S9 shares. Same arithmetic.

**The switch-on commit** waits for `R15_FIXES` from C-2 (D-2 as corrected). It adds together: `crater.own_age` on in `params::defaults`, a
`PARAMS` row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`, the roster line in `params_mapping.rs`, the `DECISIONS.md` §7p line, and
these texts, which become false that day:
- `GENERATION_PARAMETERS.md`, `crater.age`: "How fast craters wear down. Middle: as measured on Earth. Left: slower (a quarter of the speed),
  right: faster (four times). Never stops the wear. Each crater's own age and the ground it lies on decide the rest."
- `param_catalogue.rs`, the help line of `crater.age` ("Raise: older, shallower, infilled craters..."): "Raise: craters wear down faster.
  Lower: slower; they never stay as new."
- `DECISIONS.md` §7l-i's amendment ("effective when C-6b lands") becomes effective then, not at this merge.
