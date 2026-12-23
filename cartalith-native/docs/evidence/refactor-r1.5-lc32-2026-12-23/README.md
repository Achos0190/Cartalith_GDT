# LC-32: the land fits at the date line

2026-12-23, branch `r1.5-lc32`, from `claude/codebase-refactor` (`1f47f6cdf`). Owner Ruling LC item 32. All figures are from this lane's own runs, quick release build, CPU, 2 048 x 1 024 cells, 40 075 km. Planets: the two of the ruling
(12345, 810621), seven of my own in every table, three more of my own with many craters. `crater.own_age`, `volc.age_weathering` and `causal_tail` off, except where said.

- **Two causes, both named by measurement:** the noise in the crust's make-up does not close round the planet, and the crust's age stops at the map's edge. **The noise is the larger.** The row named only the age.
- **Mended, both.** On nine planets the land steps at the date line as it does anywhere else: 14 to 97 m on average instead of 131 to 698 m.
- **Behind a switch, off:** `WorldParams::seam_fit`. JS goldens run these passes on whole planets (section 3). Until it is switched on nothing in the app changes.
- **For the owner:** the land far from the line hardly moves, **but the towns and roads are laid out anew over the whole planet** (section 5).

## 1. The cause

The step from the last column to the first, over the median step of all other neighbouring columns, for what each stage hands on (`passes_trace.txt`; 1 is an ordinary place). **0** columns of 2 047 step more than the bold ones.

| Handed on | ref 12345 | ref 810621 | earth | super | archi | rift | volc | with the switch, nine planets |
|---|---|---|---|---|---|---|---|---|
| warp, plates, stress, flexure, crust | 0.3 to 2.3 | 0.4 to 0.9 | 0 to 1.4 | 0 to 2.8 | 0 to 1.4 | 0.4 to 16 (a plate's edge there) | 0 to 1.5 | the same |
| **S4h age** | **34** | **25** | **48** | **72** | **43** | **38** | **62** | 0.8 to 1.1 |
| **S4i heterogeneity** | **191** | **192** | **334** | **222** | **256** | **292** | **225** | 0.6 to 1.4 |
| S4k the first land | **13** | **10** | **22** | **18** | **11** | **21** | **11** | 0.4 to 2.0 |
| S25 the finished land | **5.9** | **3.7** | **15** | **13** | **9.7** | **15** | **9.8** | 0.4 to 3.2 |

Every later stage only softens what S4k hands it; none adds to it. With one of the two mended (`arms.txt`), mean step at the line in m:

| | 810621 | 2718 | 60606 | earth | super | archi | rift | volc |
|---|---|---|---|---|---|---|---|---|
| Neither | 131 | 136 | 240 | 447 | 400 | 324 | 698 | 464 |
| Age alone | 100 | 111 | 195 | 335 | 431 | 253 | 618 | 403 |
| Noise alone | 60 | 70 | 128 | 163 | 172 | 38 | 153 | 105 |
| **Both** | **31** | **30** | **97** | **30** | **30** | **14** | **40** | **60** |

**Why the noise did not close:** `compute_heterogeneity` reads 1.5 turns of a pattern that repeats every 2. The reference has the same fault (`hf = 1.5`, `oct = max(2, round(hf))`).

### Every pass

"Cut": the pass was run on a planet's own fields and on the same planet cut half way round (`passes_cut.txt`, two planets of 1 024 cells); 0 means bit-equal to a thousandth of the range in every cell. "Trace": the table above. "Read": from the code only.

| Pass | Sees across? | Share in the misfit |
|---|---|---|
| Warp noise (period 3), land roughness (5), rock facies | closes (trace, read) | none. The roughness does not close on a map marked as a planet with cells under 0.39 km; mended too |
| Continentality (World Structure) | **no**, neither its noise nor its coarse grid | none: it is read at the plates' centres only |
| Plate assignment, stress, flexure, blurs | yes (cut: 0) | none |
| **Crust's age** | **no** (cut: 51 % of the cells) | **second** |
| **Heterogeneity** | wraps, but **its noise does not close** | **first** |
| Old mountain stamps (`trace_boundaries`, `build_orogeny_field`) | **no**: a margin is split at the line | none seen: 0.4 to 2.3, the same without and with |
| Belts in km | yes, but one 140 km arch noise does not close | none seen |
| Hardness of the rock | cell by cell from the age | follows it: 14 to 60, then 0.7 to 2.4 |
| Orogen relief, land remap | yes (trace, read) | none |
| **Volcano and crater discs, calderas, supervolcano** | **no**, cut off at the edge | none in the nine planets (no disc reaches the line at 20 km a cell); mended |
| Stream power, rebound, hillslope, filling and routing, temperature | yes (cut: 0) | none |
| Ice | yes (cut: 4 cells of 524 288, at most 0.2 %) | none |
| Coastal pass (off in the app) | yes; its ripple noise is laid out by the column | none |
| Velocity erosion (off in the app) | **no** (cut: 178 and 1 011 cells, all at a cut) | none in the app; left |
| River carve | its path yes; **the width of its valley was cut off at the edge** | none at 20 km a cell; **a cliff under 2 km a cell**. The check found it; mended, section 11 |
| Volcano flank pit fill, belt breach | **no** (cut: 0, and 1 or 2 cells) | none. OG-11b and OG-11c, not done here and **not needed for this** |
| **Rain** | the wind and rain model does, **its enlargement to the map skips one coarse cell** | none in the land. The rain itself steps up to 24 times the median at the line, before and after (over 4 times on eight of nine). Left, section 7 |
| Mudflats' tide | yes since RX-07 | none |

## 2. What changed

| Commit | Pass | Change |
|---|---|---|
| 1 | Age | `build_age_field` takes `wrap`. It shares `chamfer_dist`'s transform now (one body, two diagonals), which repeats until nothing falls. Without `wrap` it is the reference bit for bit (its three goldens) |
| 2 | Heterogeneity, land roughness | `on_the_circle`: over the last eighth of the way round the noise fades into itself one turn back. Seven eighths keep their numbers |
| 3 | Volcanoes, craters, calderas, the supervolcano | A disc at the line goes on on the other side. No draw is added, so none moves |

**Why fade and not simply two turns of noise:** that would give every planet new land everywhere. **Why an eighth:** the land inside is as steep as it was (last eighth 34.4 to 35.8, 44.5 to 43.9 and 43.9 to 43.7 m a column on three planets); a quarter is no better.

## 3. The switch (D-2)

**Needed.** The JS goldens run planets from `WorldParams::defaults` through these passes. Tried: with the switch on in the defaults 12 of them turn red, 2 in `cartalith-engine` (`golden_parity_pipeline`, `golden_parity_carve`, the wrapped worlds)
and 10 in `cartalith-civ` (affordance, carrying capacity, faction aggregates, smelting, the tools). `import.rs` calls the age too; it follows the same switch.
So `WorldParams::seam_fit` is a struct field, off, read with `world` only, **with no `PARAMS` row** (a row would write `false` into every project saved meanwhile).

**To switch it on**, after the owner's yes to the pictures, in one commit: `p.seam_fit = true` in `params::defaults`, the hidden `PARAMS` row, `NOT_OFFERED`, `EXCLUDED`, `JS_PATHS`, `R15_FIXES`, the §7p line and the `GENERATION_PARAMETERS.md` row. Only planets move; the records with planets in them are taken again.
It can go with SW-1 or after it.

## 4. The seam, before and after

`worlds.txt` (`lc32::compare`). In brackets: the other columns' median and largest.

| Planet | Rows where land stops against sea | Mean step, m | Water against land, rows | River steps over the line | Roads over it |
|---|---|---|---|---|---|
| ref 12345 | 12 > 2 (2, 51) | 177 > 40 (30, 112) | 35 > 3 | 27 > 52 | 6 > 6 |
| ref 810621 | 5 > 1 (2, 50) | 131 > 31 (36, 107) | 3 > 3 | 19 > 28 | 3 > 5 |
| 2718 | **86 > 2** (2, 48) | 136 > 30 (30, 106) | 86 > 2 | 40 > 48 | 3 > 4 |
| 60606 | 8 > 1 (1, 37) | 240 > 97 (30, 150) | 8 > 1 | 20 > 25 | 4 > 5 |
| earth 5150 | 21 > 6 (1, 37) | 447 > 30 (31, 122) | 21 > 6 | 8 > 5 | 0 > 0 |
| super 777 | 1 > 0 (2, 61) | 400 > 30 (32, 268) | 1 > 0 | 0 > 0 | 0 > 0 |
| archi 4711 | 32 > 3 (1, 35) | 324 > 14 (33, 135) | 32 > 3 | 5 > 27 | 6 > 9 |
| rift 31 | 0 > 0 (1, 40) | 698 > 40 (47, 381) | 0 > 2 | 9 > 13 | 2 > 1 |
| volc 90125 | 7 > 2 (2, 35) | 464 > 60 (48, 136) | 7 > 2 | 0 > 0 | 0 > 0 |

- Rivers run along the cliff no longer: river cells in the two edge columns fall on six of the seven planets that have any there (296 to 166, 214 to 131, 116 to 85, 42 to 15, 152 to 92, 102 to 49; 84 to 86 on 810621), and on six more of them cross.
- 60606 keeps 97 m: a range stands there (34 other columns step more).
- **Craters:** with 100 asked for, seed 31337 has one at the line: marked in 15 rows of the first column and 0 of the last before, 15 and 13 after. No volcano reached the line at this scale; the tests hold that.
- **With `causal_tail` on** (12345, 2718, archi, earth): rows 12 > 2, 86 > 2, 32 > 3, 21 > 6; step 168 > 37, 102 > 28, 307 > 13, 444 > 30 m. The same.

## 5. How much of the world changes

| | Within 5 % of the way round | 5 to 12 % | 12 to 25 % | 25 to 50 % |
|---|---|---|---|---|
| Classic planets (4): mean change of height | 37 to 81 m | 13 to 46 m | 1 to 13 m | **2 to 11 m** |
| World Structure planets (5) | 130 to 293 m | 52 to 134 m | 8 to 66 m | **8 to 63 m** |
| Land against sea, all | 0.1 to 2.0 % | 0.0 to 0.8 % | 0.0 to 0.5 % | **0.0 to 0.2 %, super 1.0 %** |

- **The land far away moves a little, all of it.** The age and the noise are each scaled by their largest value and the land by its range; where such a cell lay at the line, every cell is rescaled. World Structure also solves its sea level again (by 0.0001 to 0.0034 of the range).
- **The sea level is not what moves the towns.** On Classic planets it is fixed, and there too: **of 40 to 55 places 1 to 22 keep their cell, and 5 to 28 stay within 5 cells.** Numbers of places 40 to 57 before and after, roads likewise. Even on 12345, whose far half moves by 2 m, 22 of 53 stay.
  Places are chosen by rank over the whole planet, each choice bars its surroundings, and names are drawn in rank order.
- So a planet that is regenerated keeps its continents, ranges and seas, and gets other towns, roads and names. A saved planet that is only opened does not change.

## 6. Pictures

`sheets/own2718.jpg`, `sheets/earth.jpg`, `sheets/archi.jpg`: before left, after right; the planet turned half way round so that the line stands in the middle, then 4 and 16 times closer where the land fitted worst.
By the app's own route (`tools/app_tiles.gd`: `center_landmasses` for the turn, `lod_synthesize_tile`, Quality, "Satellite relief", rivers painted by the app), headless. For the pictures the turn was set to half way round and its smoothing of two columns each side was left out: it hides part of the cliff.
**They show no towns or roads:** the app takes those off the map when it turns.

Judged by script (`sheets.txt`): the colour step at the line against the other pixel columns.

| | Whole planet | 4 times closer | 16 times closer |
|---|---|---|---|
| 2718 | 30 > 11 (others 6) | 11 > 1.7 (2.4) | no difference: the detail of the drawing is as large |
| earth | 25 > 4.5 (3.5) | 9.8 > 2.9 (1.4) | the same |
| archi | 8.7 > 1.9 (2.0) | 16.8 > 1.8 (2.5) | the same |

2718 keeps 11 on the whole view: a coast runs north and south a few cells beside the line there. No rain line shows. Nobody has looked at the sheets yet.

## 7. Left, and why

| What | Why |
|---|---|
| **The rain steps at the line** (up to 24 times the median; the land no longer does) | `simulate_weather_with` and two correctors enlarge a 240-column grid from edge to edge, so the last coarse cell is skipped. It is climate, not land, no line shows in the pictures, and it needs its own say: worth a row. A local cure: let the last eighth of the map run over one coarse cell more |
| A volcano that its random shift puts past the edge is dropped, and its province looks for sites on its own side only | A cure draws other random numbers, so every volcano of the planet would move |
| Two big craters either side of the line may overlap | The same |
| Old mountain stamps split at the line, velocity erosion, the belts' arch, island and fold noise | No share in the misfit seen |
| Tiles, relief light and shadow of the drawing | Listed in `../refactor-r1.5-seam-2026-12-22/README.md`; drawing, not land |
| OG-11b, OG-11c, OG-11d | Rows of their own; not needed here |

## 8. Tests, mutants, gates

- `cartalith_terrain::seam_tests`: the age at any cut, 48 sets of boundaries; the two noises meet themselves, 24 seeds, and seven eighths stay bit for bit; a place warped over the edge; four kinds of disc whole. Each runs the old behaviour as its control.
- `engine_it::seam_fit`: a regional map never reads the switch, every field; six planets fit; a 60 km "planet" fits; volcanoes, craters and a supervolcano stand on both sides, 48 planets.
- **Mutants** (`mutants.txt`): 23, 22 killed, one equal by construction.

**Gates**, switch off, on `5dde1db11` (`gates.txt`, `tools/gates.sh`):

| Gate | Result |
|---|---|
| `cartalith-terrain`, `cartalith-engine`, all tests (JS goldens, layering, stage graph) | 627 and 419 passed, 0 failed |
| `cartalith-civ`'s `civ_it`; stage graph with trace; stage references, both orders | 237, 15 and 5 passed, 0 failed |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`, as required |
| GT-world | every recorded line the same; 7 more, all `params.seam_fit`. **1 862 lines printed by one run of the merged tree:** `gt_world_lines.txt`, which can be the one-file record the plan asks for |
| GT-coast | 90 of 90 the same, land share too |
| GT-save, io route | 4 passed |
| Clippy, the four crates touched | exit 0; nothing new on a changed line, after one `allow` for a long argument list (the commit after the gates; it changes no code) |

**Regional maps:** the switch is read with `world` only; `a_regional_map_does_not_change` holds every field on four maps with the switch **on**, and four mutants that drop `world` turn it red.

## 9. Not run

- The full suite (the verifier's), GT-bench on the graphics card, GT-lod, GT-export, GT-info, the app route of GT-save, a window, a device, timing. The age takes two or more pairs of passes instead of one on a planet, and the noise is read twice in the last eighth.
- The graphics card's planets: the changed passes run on the CPU on both routes (Ruling EZ item 3), so the fix holds there by reading, not by a run.
- `crater.own_age` and `volc.age_weathering` with the switch: they shape the same discs; not run.
- An imported whole-world heightmap: its age now wraps with the switch; not run.

## 10. For `DECISIONS.md` §7p (not written there)

> - **The land fits at the date line** (`seam_fit`; owner Ruling LC item 32). The reference reads 1.5 turns of a noise that repeats every 2 round a planet and measures the crust's age only as far as the map's edge, so the land
>   stepped by 130 to 700 m there. On a whole-world map the noise now fades into itself over the last eighth, the age runs across, and volcanoes and craters at the line are whole. Regional maps and the goldens do not move. Evidence:
>   `cartalith-native/docs/evidence/refactor-r1.5-lc32-2026-12-23/README.md`.

## 11. After the check

`../refactor-r1.5-lc32-verify-2026-12-23/README.md`: merge, with four things to finish before the switch goes on. All behind `seam_fit`, off. Measured with the check's own programs (`after_check.txt`).

| Finding | What changed | Before > after |
|---|---|---|
| 1. The river valley's width | `carve_network` lets the disc go on across the line (`disc_wraps`), for both carves: the reference's and LC-31's with `causal_tail` | Step beside rivers at the line over elsewhere, 6 planets a size, today's order and the causal one: 0.59 km a cell 4.2 > 1.1 and 3.1 > 1.3; 0.29 km 4.9 > 0.7 and 3.8 > 0.7; 1.2 km 1.3 > 0.7 and 1.1 > 0.8; from 2.3 km up nothing changes |
| 2. The far half of a volcano | It has its owner on both sides, for the colour, the Sample panel, the landmark texts, the dry crater and a map that is turned; its core is measured the nearer way round | Cells of the far side without an owner: 10 033 of 11 405 > 0. Andesite in arc cores there: 0 of 212 > 211 (near side 6 159 of 6 192) |
| 3. An imported planet's arcs | `stamp_volcanic_arcs` takes `wrap` | 6 to 23 times on seven of eight planets > 0.6 to 2.1, turned or not |
| 4. Tests | Below | |

**How a finished world is read.** The switch is not saved, and a world may have been made before it. So nobody asks the switch: a volcano stands over the line when every cell of its far half carries at least its own mark in `volcanic_field`
(`volcano_attr::stands_over_the_line`). A world made without it answers no. Only the generator asks its switch. A lava dome or a maar over the line was always put there whole (NQ-6, with `volc.age_weathering`), and owns both its halves now.

**One thing changes with the switch off:** on a planet that the user has turned ("Center landmasses"), a volcano that comes to stand over the *new* edge is now known on both sides, because its marks are. That column is chosen in open sea,
so it is a cone under water. Before, `center.rs` named it as not handled. No gate or record sees it.

**Tests.** The check's eight survivors that change something are all killed (`mutants2.txt`, 25 mutants, all killed):

| Survivor | Killed by |
|---|---|
| The fade as steep as a cliff | `noise_meets_itself_at_the_date_line`: no column inside the fade far steeper than outside. The land is held too: `the_land_fits_at_the_date_line` lets no column of the last eighth be the planet's steepest |
| An import's age stops at the line; a regional import reads the switch | `an_imported_planet_fits_and_a_region_does_not_change`, arcs included |
| Volcanoes without provinces cut off; calderas re-cut without the wrap | `every_way_of_making_a_volcano_reaches_over_the_line` |
| Lumps, caldera, scallops read by the column | `a_disc_keeps_its_own_pattern_over_the_date_line`: against the same disc on a map twice as wide, bit for bit |

**The owner's sheets stay:** all 18 frames made again by the same route, 0 pixels differ.

**Gates again,** switch off, on `f62692416` (`gates2.txt`):

Hydrology 92, terrain 631, engine 425, `cartalith-godot` 2 532, `civ_it` 237, stage graph with trace 15, stage references 5: 0 failed (JS goldens and layering inside). GT-bench CPU as given. GT-world: every recorded line the same.
GT-coast 90 of 90. GT-save, io route, 4. Clippy: nothing new, after one `allow` in the commit after them. Regional maps with the switch on: the same, imports now too. No full suite: the merge runs it.

**Left:**
- Lava flows and lava benches still end at the line, and so does a maar's kept lake. The zoomed tiles' own gullies take the far half for a volcano of its own (`EdificeFrame::from_volcanic_field`), as does the flank pit fill (OG-11b).
- A volcano that touches the last column without reaching over it still leaves the table when the planet is turned, as before.
- That the tiles and the export hand the index the marks is read, not tested; the index they share is.
- The rain: its own row.
- Text of the check's finding 5: a supervolcano sited by the rule never reaches the line; the wrap in its stamp serves the forced one only.
