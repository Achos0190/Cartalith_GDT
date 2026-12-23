# C-10: continents wear their sediments (2026-12-23)

Ruling LC item 43: the rock column gets its sedimentary cover first, then the towns read it (C-8). The row is section 8 of
`refactor-r1.5-c8-2026-12-23/README.md`; why the column was granite is section 2 of its check. Branch `r1.5-c10-cover` from `bacd8704d` (the new order on), worktree `C:/cw/c5`,
not pushed. One switch, `geology_cover`, off, a struct field only (D-2).

**Checked on 2026-12-23** (`refactor-r1.5-c10-verify-2026-12-23/`): merge with the switch off. Its faults 1, 3, 4 and 5 are mended since (section 3a); fault 2 is a row (section 7). Sections 4, 5, 5b and 6 hold the figures after the mend; the resolution, the date line and the pictures' first round are from before it, where nothing it touches can move them.

## 1. Sources, before any value

Read at the page or in the paper unless it says otherwise. No data set was downloaded.

| What | Figure | Source |
|---|---|---|
| Rock at the surface of the Earth's land | sediments 64 %, a third of it carbonate; metamorphic 13, plutonic 7, volcanic 6, water and ice 10. **Without water and ice: 71, 14, 8, 7; carbonate 24** | Hartmann and Moosdorf 2012 (GLiM), at [its data page](https://csdms.colorado.edu/wiki/Alldata:GLiM) |
| Within the sediments at the surface | shale 50, sandstone 30, limestone 20 % | [Canadian Encyclopedia, "Sedimentary rock"](https://thecanadianencyclopedia.ca/en/article/sedimentary-rock) (search summary) |
| Bare shield against covered platform | of the Precambrian platforms of Europe, the Americas and Africa, 68.4 million km2, **23.6 are exposed: 35 %**; Europe 21, Africa 38 | Goodwin 1986, [table 1](https://ntrs.nasa.gov/citations/19860019072), read |
| Cratonic basins: size, spacing | 0.1 to 3.5 million km2 (360 to 2 100 km across), round or oval; **centres about 1 000 km apart** | Allen and Armitage, "Cratonic basins", chapter 30, read |
| Their thickness | typically under 5 km, rarely 6 to 7 | the same |
| Arches between them | the Transcontinental Arch took about 1 km from Cambrian to Permian; domes and arches (Ozark, Cincinnati, Wisconsin) rose between the basins | the same |
| Order of the beds | shallow-water throughout; **at low palaeolatitude mostly chemical sediments**, clastic near relief and at high latitude | the same; Leighton et al. 1992 (search summary) |
| How the cover ends against a shield | from a zero edge at the Canadian Shield it thickens over 600 to 1 200 km to 3 to 5 km: about 5 m a km | [Geological Atlas of the Western Canada Sedimentary Basin, chapter 2](https://ags.aer.ca/node/146), opened; about 6 km at most before the mountains, [chapter 1](https://ags.aer.ca/node/144), opened |
| When erosion shows the basement | Black Hills: 2 463 m gone from the middle, 2 286 of them sediments, where the ground stands at 2 200 m today and 1 070 at the rim | the thicknesses: [GSA 2013, paper 231796](https://studio.m-anage.com/gsa/2013AM/webprogram/Paper231796.html), abstract opened; uplift from about 64 to 37 million years ago. The heights: search summary |
| How much an arch lost for what it stands | the same: 2 463 m gone where the middle stands 1 130 m over the rim: 2.2 m a metre. The greater arches of the kind lost more: relief of 1.5 to 3 km, with more than 4 km of basement gone besides the beds | the figures above; the last sentence: search summary |
| High ground that kept its beds | the Colorado Plateau: 3 to 4 km of beds before it rose, about 1.9 km high today | search summary (Karlstrom and others); the height is general knowledge, not looked up |
| The sea that laid the last beds | about 170 m over today's (85 to 270), or 240 to 250 | Müller et al. 2008, opened at [a page that quotes it](http://news.mongabay.com/2008/03/cretaceous-sea-levels-were-550-feet-higher-than-today/) and at [Penn State's course](https://courses.ems.psu.edu/earth103/node/733), not the paper; Haq 2014: search summary |
| Between trench and arc | Chile's coastal range: old greywacke, schist and granite | search summary; what the ground there is made of here follows the belt study (its G-R14) |
| Carbonate by latitude | mostly under 30 degrees; platforms drifted poleward afterwards | Kiessling 2003; Walker et al. 2002 (search summaries) |
| Shield rock | granitic gneiss with granite and greenstone belts; no share found. Taken from GLiM: plutonic to metamorphic as 7 to 13 | judgement |

## 2. The bars, before the build

"Sediments": limestone, sandstone, shale. "Crystalline": granite, gneiss, schist. By area. Earth without water and ice in brackets. Six planets, ten regions of 150 to 3 200 km.

| # | Bar |
|---|---|
| 1 | Planets, mean of six: sediments 60 to 80 % (71), crystalline 12 to 32 (22), granite alone 4 to 15 (8), limestone 12 to 35 (24). No planet under 50 % sediments |
| 2 | Regions, mean of ten: sediments at least 50 %, crystalline at most 40 |
| 3 | One planet and one region at 1 024, 2 048 and 4 096 cells: each group within 4 points |
| 4 | The same ground cut from a planet and drawn 8 times finer names the same rock on at least 95 % of the area |
| 5 | Pattern. Land under 200 m at least 75 % sediments; at most 3 % of the land in cells that share their rock with fewer than 3 of 8 neighbours; the order of the beds never broken. **Height alone does not strip** (coordinator, before the build; it replaces "land over 1 500 m at least twice as crystalline as land under 500"): belt cores at least 80 % crystalline; fold tiers, inner sheets and foreland basins at least 75 % sediments; the old inside of continents over 1 500 m at least twice as crystalline as under 500; young ground outside belts over 1 500 m at least half sediments |
| 6 | The land, new against today, summed over the worlds: sea level the same to the bit; land cells within 0.5 %; median and 90th percentile height within 1 % or 10 m; median and 95th percentile slope within 3 %; lakes, number and area, within 15 %, those of 1 to 3 cells at most 1.25 times; closed hollows over 20 m at most 1.15 times; no river cell in the sea, no river ending dry; in the drawn belts at most 1 % of the cells move by over 10 m |
| 7 | With `seam_fit` on, the date line has no more rock edges and no higher steps than the ordinary columns' highest |
| 8 | Two beds are enough: after all erosion at most 2 % of the land shows a rock the full stack would not |
| 9 | With `civ.rock_column` on: planets feed at least 0.8 times the people of the old label; lead and flint on at least 8 % of their land each |

## 3. The rule as built

`cartalith_terrain::geology::cover`, every constant with its source or marked "judgement" or "fitted" there.

1. **Stage S4l lays the cover before the mountains** (order rules `S4l < S4j` and `S4l < S14` in `stage_graph.txt`). Per cell: how thick, and of what. Basins and arches 1 000 km apart, 5 km against 1; nothing on a shield, thickening by 5 m a kilometre away from it. From the bottom: sandstone (a fifth), limestone or shale (two fifths), limestone, shale or sandstone (two fifths). Limestone by latitude and away from the shields. Under it gneiss, granite and schist. Everything in **planet kilometres and the seed**; a region that has no planet gets a place on one from its latitude and seed (`PlanetFrame::region`).
2. **How deep it was worn.** The engine has no erosion for the time before its own, so this part is a rule:
   - 1.2 m gone for each metre a district stands over the last sea's level (200 m), **where there was time**; 0.4 of that on young ground. The engine has no clock for uplift. Instead: the distance from a plate margin, 300 to 1 200 km (judgement), as the reference reads the crust's age;
   - in a belt the zones say it: a core, an arc and a fold tier keep the rock the belt gave them, a basement-cored arch is worn by its lift (section 3a), a plateau behind a belt is young;
   - an arch between two basins has lost up to 900 m without standing high (judgement);
   - what the belt's own erosion cuts (CB-8) is added, so the bed it met and the bed the map shows are one.
   Beds are level sheets: a valley cuts down through them, a hill keeps the upper one.
3. **S14** stores the bed at the ground and the next one under it. The two beds and the save format stay.
4. **The two old errors are gone.** Nothing is compared with an average that holds the sea floor; every margin band has its width in km (`OROGEN_KM`, `ARC_KM`, `SHEAR_KM`, `RIFT_KM`).

**Two things the measuring found, mended before the commit.** Hills on a shield wore shale (a depth under zero read as the upper bed). And the forearc, given a platform's beds or a thick sandstone over schist, was worn 30 % lower than the belt study drew it; it now has 400 m of sand over its granite, which keeps its height within 2 % on the planets.
**Also new:** ocean crust that stands over the sea without a volcano wears a cover over its basalt. One planet of six (90210) had 52 % basalt land.

## 3a. After the check

- **Fault 1, a cut into a hill.** A hill higher than the cover's top wears it from its own ground down, so the belt's cut begins there (`Cover::deep_m`). Red first. The checker's reader finds the bed the erosion met on all but 0 to 1 % of the forearcs (5 to 85 before).
  Small belt maps show more granite for it: his 150 km map 46 % sediments (96 before), seed 11 36 (63), his 400 km map 64 (83). **That is right for them:** they lie wholly between a trench and its arc, and such a coast is an old range of granite with sand in its low ground.
- **Fault 3, arches without a core.** The belt model draws a basement arch only where the foreland's own cover is thin (under 2 km, `foreland::BASEMENT_COVER_KM`), and it knows how far it lifted each cell. Both are read now: the arch wears that thin cover; it has lost 2.2 m for each metre of the lift, and before
  that what any old high country loses; and high ground there is a lifted block, so its own height counts and not its district's. No number was fitted.
- **Fault 4, promises without a test.** Six, all killed now (`mutants.txt`). The first two by one test over three small belt worlds, cell by cell: `the_bed_the_belts_erosion_met_is_the_bed_the_map_shows`.
- **Fault 5.** `cover.rs` says now what a region does not share with its planet: its limestone follows its own climate's latitudes, on purpose, and a forearc's sand the zones each map draws.

**The arches' highest ground** (their highest hundredth, 17 maps, the checker's three among them; `measure/arches.txt`): **median loss 1.9 % (bar 5), worst 10.0 % (bar 15).** By the checker's reader on his four maps: 1 960 > 1 894, 1 956 > 1 935, 4 353 > 4 312, 1 254 > 1 248 m. He had 1 356, 1 747, 4 312 and 795.
Their middle heights still fall where beds cover them: 255 > 196, 359 > 309, 142 > 112 m on three regions, up on three others.

## 4. Against the bars

26 worlds; tables in `measure/`. "Today" is the tree without the switch.

| # | Today | With the cover | Bar |
|---|---|---|---|
| 1 | planets: sediments 23 %, crystalline 68, granite 62, limestone 4 | **68, 30, 10, 25** (Earth 71, 22, 8, 24); no planet under 62 % sediments | holds |
| 2 | regions: 33 and 62 | **64 and 33** | holds |
| 3 | not measured here | five worlds at 2 048 and 4 096 cells: each group within 2.6 points. Sixteen at 1 024 and 2 048: within 4 but for two regions, seeds 555 (4.8) and 1999 (5.9): see under the table | **two misses** |
| 4 | - | 95.9 to 97.8 % on six planets; away from a boundary between two rocks 99.7 to 100 | holds |
| 5 | under 200 m: 24 % sediments on planets | 76 %; regions 68 | **holds on planets, misses on regions** (the four Classic ones, whose low land lies in a margin's band, and one that is half a shield) |
| 5 | | speckle at most 2.0 % at 2 048 cells; at 1 024 planets have 3 to 5 | holds at the app's size |
| 5 | | belt cores 97 to 99 % crystalline; fold tiers 93 and 80 % sediments; old inside: over 1 500 m 60 % crystalline, under 500 m 23; young and high: 69 and 97 % sediments | holds |
| 6 | | all 26 worlds, new over today: land cells within 0.10 %; heights 0.994 and 0.993; steep slopes 0.980, **median slope 0.960**; lakes 1.00, small ones 1.01, hollows 1.04; no river in the sea or ending dry | median slope misses by 1.0 point |
| 6 | | **sea level** the same to the bit on 15 of 26; on the other 11, all with belts, it moves by at most 0.014 % of the highest ground (a metre or so, on one 150 km map; elsewhere centimetres) | misses |
| 6 | | **belts:** 6 to 83 % of the cells move by over 10 m | misses, section 5 |
| 7 | | `seam_fit` on: 1.3 to 6.2 % rock edges at the date line, other columns 5 to 8 at the middle and up to 54; steps 12 to 65 m, others up to 720 | holds |
| 8 | | 0.00 to 0.41 % of the land would show another rock with the full stack | holds: **no third bed** |
| 9 | | people on planets 1.03 and **0.76** times the old label's, all ten worlds 1.24; lead and flint on 15 to 16 % of the planets' land | **planet 24601 misses** (the label gave it 44 % limestone, now 16): missed, **accepted by the coordinator** on 2026-12-23 for that reason, to be named to the owner; the bar stays where it was |

**Bar 3's two misses are the land's, not the rule's.** On one ground, read at every cell and at every second one, the rule names crystalline rock on 30.48 and 30.42 % of seed 555 and on 3.49 and 3.47 % of seed 1999 (`measure/half_grid.txt`, six worlds, at most 0.15 points apart): nothing in the cover counts cells.
The land does, as before this step: its plates are blurred over `tect.blur_r` *cells*. Give the 1 024 map the blur the 2 048 one has in kilometres, and their sediments come within 1.3 and 0.2 points (55.2 against 56.5, 50.5 against 50.7).

**Is the land better, or only different?** Three gains I can show. Today limestone carries more rivers than the other sediments on 9 of the 15 worlds that have any, because it lies only in low ground; now it carries fewer on 11 of 14: dry valleys. Closed hollows on limestone, the karst, appear where limestone is (seed 71077345: 94 to 200) while all hollows grow by 4 %. The basement shows in cores, shields and worn arches. The slopes do not improve: section 7.

## 5. The belts

The movement comes only from the belt's own erosion reading the new rock where it has no folded beds. With that read blinded (eight worlds, before the forearc was mended) it falls to 0.2 to 20 % of the cells, and 0.0 to 0.8 % by over 50 m. Median height per zone, today > cover:

| Zone | Planets | Regions |
|---|---|---|
| Fold tiers | 991 > 990, 1 400 > 1 399, 3 545 > 3 547 | 817 > 817, 1 514 > 1 521 |
| Cores | 3 856 > 3 847, 4 836 > 4 815, 7 110 > 7 107 | 4 459 > 4 461, 1 458 > 1 457 |
| Forearc | 1 576 > 1 555, 1 863 > 1 858 | 766 > 728, 3 117 > 3 086 |
| Basement arches | 1 138 > 1 080, 2 071 > 2 053 | 607 > 588, **255 > 196** (seed 810621); their highest ground: section 3a |
| Plateau | **4 586 > 4 207** (seed 8675), 5 908 > 5 693 | 3 758 > 3 765 |

Small maps that lie wholly in a belt change most: at 400 km (seed 6) the high ground falls from 1 698 to 1 569 m, at 150 km (seed 11) the median from 346 to 289.

So the ranges stand and the arches' heights with them; the arches' covered flanks and one plateau are lower, because shale and sandstone wear faster than the granite they were read as.

**The belt study's own bars, run on its worlds** (coordinator, after the first report): five seeds at 800 and 3 200 km and five planets, cover off against on, read by the study's readers unchanged and by CB-7's (`tools/belts.py`, `measure/belts.txt`).

- **No bar that held fails with the cover. Two that missed now hold** (ridge length and ridge spacing on the folds of seed 31337 at 800 km: 71 > 62 km, 12.1 > 11.7 km). So nothing had to be mended.
- Many of the study's bars miss with and without the cover, by the same amount: crests per 50 km, spacing and slope nearly everywhere. That is the belts as they ship, not this step.
- Planets (B10, B11): land over 2 km and over 4 km within 0.04 points, the largest high body within 1 %. No verdict changes.
- CB-7's readers: coherence within 0.03, no new flank fails its outlets, folds' rock unchanged to the third decimal, relief of the forearc 0.79 to 1.06 times. One figure that is no bar moves: the share of water that gets stuck before it drains, at 800 km from 0.42 to 0.59 on seed 71077345 and from 0.28 to 0.34 on 31337, down from 0.48 to 0.42 on 810621; at 3 200 km it stays within 0.01.
- **Read again after the check's faults were mended**, on the ten regions and two of the planets: the same verdicts, the same two gains (`measure/belts.txt`; the other three planets are from before).

## 5b. Which land loses its slope

Median slope with the cover over today's, per part of the land (`tools/slopes.py`, `measure/slopes.txt`; 26 worlds; medians summed over the worlds, so steep small maps count most).

| Part of the land | Share of the land | Maps of 150 to 400 km (5) | 800 to 6 400 km (13) | Planets (8) | Its part in the loss |
|---|---|---|---|---|---|
| **All land** | 100 % | **0.943** | 0.988 | 1.012 | |
| Belts: folds, cores, plateaus, basins | 12 | 0.907 | 1.001 | 1.007 | none |
| Belts: basement arches | 3 | - | 0.957 | 0.989 | 7 % |
| **Belts: forearc and trench** | 19 | **0.904** | 1.027 | 0.995 | **70 %** |
| Inside, limestone or sandstone | 25 | 0.998, 0.999 | 0.964, 1.010 | 1.019, 1.010 | 2 % |
| Inside, shale or basement | 28 | 0.879 | 0.976 | 1.004 | 11 % |
| A margin's own rock, volcanoes | 14 | 0.987 | 0.933 | 0.999 | 10 % |

So it is the belts, three quarters of it, and there the forearc, on maps so small that they lie wholly in one: two 150 km maps (seeds 11 and 606) lose most. Their low coast now wears 400 m of sandstone, which the belt's erosion cuts 1.6 times faster than the broken granite before it (`beds`, G-R7 and G-R14). From 800 km up the loss is 1 %, inside the bar; planets gain 1 %.

## 6. Pictures

`sheets/`, by the app's own route, rivers in; "after" also has the towns on the rock and the beds lifted (`civ.rock_column`, `rebound_lifts_beds`), as it would go live. Judged by script (`sheets.txt`), not looked at. The rock layer changes on most of the land, the map itself on 1.5 to 3 % of its pixels: this step changes what the land is made of far more than how it looks.

## 7. The row for later: hard and soft beds in the slopes

For the plan, if the owner wants it. **Slopes and cliffs follow the rock**: a hard bed stands as a cliff, a soft one lies back.

- It is built and off: GF-2 (rivers cut soft rock faster) and GF-3 (each rock has its own steepest slope), behind `geology_processes`; the switch-on is **GF-9**.
- It failed its bars in 2026-09 and 10 (relief and slope must follow the rock) on a column that was 60 to 80 % granite. There was little for it to show. With the cover on, its first question is worth asking again.
- What it takes: (1) run the GF-0 bars again with the cover on. The harness needs two repairs first: its ice replay (B6) and a replay of the new order's tail, both in `refactor-r1.5-sw1-2026-12-23/merge/README.md`. (2) Only if B1, B2 and B4 pass: switch on, new records, pictures. (3) If they fail: nothing to build here; the reason is then the method, not the rock.
- Size: the measurement about half a day of machine time and no new engine code; the switch-on about SW-1's.

**A second row, the check's fault 2: the belt's erosion knows two beds, the map all of them.** Where its cut goes through both, the erosion goes on in the lower one while the map shows the basement: 14 to 16 % of the high plateaus of two planets, 1 to 3 % of the arches. It is part of why those plateaus lose 9 % of their middle height.
The mend: `beds::Erosion` asks the cover for the bed at each depth (`Cover::rock_at`) off the folded beds, in place of the two beds stored in `BeltBeds::off`, as it already does with its own stacks on them. No format changes; every belt moves again, so it belongs in one commit with other land-moving work. Small: a day with its records.

## 8. Switching on: `geology_cover`, `rebound_lifts_beds` and `civ.rock_column` together

**In one commit, on top of `seam_fit` and `largest_sea_open`** (`r1.5-seam-on`, `618320442`): all three move the same records, and the towns should not read a column that is about to change. I tried it on a throwaway branch
(`c10-switch-trial-throwaway`, not for merging): this branch with `r1.5-seam-on` merged in, **without a conflict**, and the three on. The four crates' tests and the baselines ran there. **(R)** is what I saw go red.
**Tried before the check's faults were mended:** the list holds, its values do not. GT-bench, `AT_CURRENT`, `G1_0`, the `ea0` lines and seed 31337's premise (`measure/switch_seeds.txt`) are to be taken on the tree that goes live.

| What | Where |
|---|---|
| Defaults | `params::defaults`: `geology_cover`, `rebound_lifts_beds`, `civ.rock_column` `true`. `WorldParams::defaults` stays `false` for all three |
| `PARAMS` | three hidden rows: `gen.geology_cover` and `gen.rebound_lifts_beds` in the group `world`, beside `gen.largest_sea_open`; **`civ.rock_column` inside the `civ` block**, not beside the others: a test asks that a group lies together (R, `keys_are_unique_and_grouped`) and counts it, 36 to 37 (R, `the_civ_group_is_a_real_contiguous_group_of_twenty_five`) |
| `NOT_OFFERED`, `EXCLUDED` (`param_catalogue.rs`), `JS_PATHS` (empty path), `R15_FIXES` | all three keys. **Not** in `LOADS_WHEN_ABSENT` |
| The fields' own comments | `WorldParams::geology_cover`, `::rebound_lifts_beds`, `CivParams::rock_column`: "off here and in the app", "no `PARAMS` row" |
| Tests with a list or a count | `params_it/param_catalogue.rs`: 205 to 208 rows and the lists (R, two tests); `params_mapping.rs`: three `neutral` lines in `exactly_the_ruled_divergences_ship_at_the_app_boundary` (R), the list `FIXES` of `an_old_save_regenerates_with_the_fixes`, and the three off in `an_old_save_without_the_causal_belts_regenerates_as_made_and_is_offered_all_three` (R); `resave_gate.rs`: `KEYS_SINCE_THE_FIXTURE`; `layering.rs`: `params.rs` 2 961, `param_catalogue.rs` 441 (R, two tests) |
| **`an_old_save_regenerates_with_the_fixes`** asks that every fix moves its world | the first two move land. `civ.rock_column` moves none, so that loop must look at the towns for it |
| The GF-0 harness | keeps the three off, as it keeps SW-1's and the date line's (R, `replica_reproduces_generate_terrain` and `..._today`): its replay does not know them |
| Tests whose world loses its premise | `port_candidates_move_onto_the_shore` (R): on seed 1 no port moves any more. `river_frontage_reaches_placement` (R): it compares the mean suitability of two sets of towns, and on the shared seed 12345 the set with the rivers is 1.6 % lower, while on 24 of 26 seeds it is higher. **Seed 31337 serves both** (`measure/switch_seeds.txt`) |
| C-8's two | `committed_fixture_worlds_equal_what_the_engine_produces_today` (R): the knowledge fixtures are made again. `a_saved_world_reopens_as_the_world_that_was_saved` (R): it saves without the rock column; give it one |
| Records that move | **All of the terrain's, regions too.** GT-bench, on the trial: `terrain=decc9a2f62562d65 civ=0d494bae12c38067`, 46 towns, 67 ways (to be taken again on the real tree); its GPU and planet arms; GT-world; `AT_CURRENT` and `G1_0`, 20 of 20 rows each (R); the `ea0` lines (R; standing 141 / 10 / 139). Not run by me, and they will: GT-coast, GT-lod, GT-export, GT-info, GT-frame, GT-switch's dumps, the three `resave_gate/*.app.tsv` |
| Records that must not move | the JS goldens, both stage references, the old-save digests with the three off, every other bar of `fh_r2` and `g1` (checked: 6 of 7 and 3 of 5 passed, the rest are the pins above) |
| Before it, the owner | the pictures (section 6), and three things to name: one plateau stands 8 % lower and the covered flanks of low arches with it (their highest ground stands: section 3a), planet 24601 feeds 0.76 times the people (accepted), the median slope of small maps wholly in a forearc falls by up to a fifth, and **the drawn map keeps its old rock tint**, which names another rock than the panel on 70 to 98 % of the land (GF-9; the check's section 7) |
| Texts, the owner's | C-8's proposed sentence for a damaged rock column (its section 7) |
| Documents | `DECISIONS.md` section 7p; `GENERATION_PARAMETERS.md`: 208 rows, three entries, and "Not parameters yet" loses its two; `SAVEFILE_COMPAT.md`: the fixes' paragraph; the rows C-8 and C-10 in `REFACTOR_PLAN.md`; `OUTSTANDING_WORK.md`, `STATUS.md` |

Not measured: time (S4l adds twelve noises and a look at every plate for each cell; it belongs in the switch-on's timing), a device, landmarks and caves as placed by the app.

## 9. Gates, with the switch off

**After the check's faults were mended**, on `6e5d80408`: all of the below again, clippy too.

`gates.txt`: every value of the switched-on tree, equal: GT-bench CPU, GPU and planet, GT-lod, GT-export, GT-info, GT-world (1 890 lines, 7 new ones for the switch), GT-coast (90), both baselines. 5 245 tests of the four crates, none failed.
GT-trace: the two records got one row a world, S4l's, empty because the switch is off (27 rows); no other line changed. `stage_graph.txt`: the stage, its product `cover`, two order rules. Layering passes with no pin raised. Clippy, run again after the last mend: nothing on the added lines. Mutants: 40 of 40 killed (`mutants.txt`).
Not run: the full suite (as asked), a window, a device, timing.

## 10. How to repeat it

`tools/wire.py test <exe>` builds the harness and puts the sources back; `measure.sh <exe> <dir>` runs it all; `shares.py`, `land.py` and C-8's `table.py` make the tables; `wire.py dll`, `tiles.sh`, `sheet.py` the pictures; `gates.sh` and `mutants.py` the checks.
