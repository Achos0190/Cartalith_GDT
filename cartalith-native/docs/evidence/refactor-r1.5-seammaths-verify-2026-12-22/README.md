# Check of the seam fixes (RX-07, RX-08, FU-01) and of the maths calls (FX-10b/c, first half), on one merged tree

2026-12-22, branch `r1.5-seammaths-verify`: `claude/codebase-refactor` (`338a5d17b`) + `r1.5-seam` (`dd69d7635`) + `r1.5-fx10bc` (`a37a32c80`), code tree
`026187c92`. Not pushed. I built neither. Every number is from my own runs in a build folder no other lane used; tools and raw output are beside this file.

- **Seam fixes: MERGE.** The code is right. The owner must be told one thing first: finding 1.
- **Maths calls: FIX FIRST.** The code is right, but the branch leaves **one default test red** (finding 2). With it go the ignored baselines that both branches move (finding 3): take them once, on the merged tree. No code changes.

**Updated the same day: the branch is made ready to merge, section 10.** Findings 2, 3 and 6 are closed and the mudflats' line is in; sections 1 to 9 are the check as it stood at `3d3998ebe`.

## 1. Findings

| # | Branch | How bad | What |
|---|---|---|---|
| 1 | seam | medium, for the owner | **On one of my 11 planets the seam fix re-lays a large part of the civilisation.** `planet-c` (seed 66, 1 024 cells, volcano ageing and craters on): places 54 to 49, 45 of them kept; 3 kinds change (a hamlet becomes a town of 1 901, a town and a village become hamlets); of 65 drawn roads 40 keep their course; sea lanes 4 to 5. The README and the pictures the owner approved say that roads and places stay identical. On the other ten every place and road stays, 0 to 7 places per planet get other populations and 0 to 5 other names, and on 3 of 8 between 1 and 18 border cells of 2 million change owner. **Cause, traced (section 3): the distance to copper across the date line, and nothing else.** By Ruling LC item 30 that is accepted, but it is reported |
| 2 | maths | **stops the merge** | **`knowledge_bridge::tests::committed_fixture_worlds_equal_what_the_engine_produces_today` is red,** a default test. Steps: `cargo test -p cartalith-godot --lib committed_fixture`. 764 trade volumes in `knowledge_eval_{24601,71077345,9137}.json` differ, all by at most 7e-16 of their size, nothing else. Cure: `regenerate_knowledge_fixtures`, and read the diff. The builder did not run the full suite and says so |
| 3 | both | re-record with 2 | **Two ignored baselines are red** (`MISTAKES.md`, "Change generated output": they must be run). `fh_r2_baseline` `AT_CURRENT`: 17 of 20 rows. `g1_baseline`: manpower on 17 of 20 rows and the six hashes of `ea0`. Neither README names them. Which branch moves which: section 7 |
| 4 | maths | low, for the owner | **Sea lanes: not one, but a lane now and then.** 2 more of my 79 lanes take another course: seed 90210 (1 600 km), Islaislaelybend to Brynilawash, 3.8 km aside for 17 points round (1166, 673) to (1129, 713), 433.2 to 431.6 km; seed 9099 (800 km), Loraveneshbend to Qirrahdahnfaroasis, 1.1 km aside round (246, 376) to (216, 364), 78.3 to 77.7 km. The same thing the owner approved (two courses that cost nearly the same) |
| 5 | maths | medium, for the owner | **Old imported maps with `urban_snap_inputs` off: not the houses of one hamlet, but 6 of 132 towns** on three imported worlds, the largest of 21 385 people. **And a town can be laid out anew:** the one I drew out (seed 7701, 400 km, tid 15 at (435, 197), 8 200 people) goes from 2 580 to 2 480 buildings and 158 to 150 blocks, with another wall. With the switch on: none of 132. Same cause (the last bit of a town's angle) and the same limit: a project saved before the switch, made from an imported map, the town not frozen |
| 6 | seam | low, a gap | **No test holds the wiring in the app.** The rules are well tested; the calls are not. Five wraps in `compute_civilisation` switched off together, and four in the layers, leave the suite as it was (section 6). A merge can drop one unseen |
| 7 | maths | low | **The guard can be passed** by ten forms: `<f64>::sin(x)`, `x.sin ()`, `f64 :: sin`, a type alias (`R::sin`), a line break or a comment between the path and the name, a macro, a second function with an allowed name, a file called `*_tests.rs`, another crate's `libm::sin`. The spelling forms and `libm::` are not used today (`tools/scan.py`, my own scanner, and a search); the alias, the macro and the names I did not search for. Clippy's `disallowed-methods` works on resolved names and would close the first seven |
| 8 | maths | low, text | "Listed once" means one line, **at every opening,** until the town is laid again; saving the project does not end it |
| 9 | neither | note | `cartalith-terrain` stamps craters and volcanoes with clamped columns (`stamp_one_crater`, `stamp_one_volcano`): one at the date line is cut off. Older than C-6b. Not in the seam README's list; it belongs to LC-32 |

## 2. The merge

**No conflict, in either merge.** Eight files are touched by both (`civ`: `lib.rs`, `tools.rs`, `landmark.rs`, `border_terrain.rs`, `urban_adapter.rs` and its tests, `way_join.rs`; `climate/tides.rs`): I read the
joined places, among them `build_travel_cost`, which now has both `wrap` and `js_hypot`. With the base the seam branch shares four files, the maths branch none.

**What C-5 and C-6b brought in that neither branch had seen:**

- Platform maths: none in the four guarded crates. In `cartalith-terrain` 160 calls instead of 158; the new or moved ones, for FX-10d: `crater_age.rs` (`exp`), `lib.rs` (two `powf`, the worn cone's
  tip), `edifice_pits.rs::with_ages` (`hypot`), `volcano_kinds.rs::apart` (`hypot`).
- Loops that do not see across the date line: none new found. C-5's have their `wrap`; `with_ages` compares without it, but the marks it compares are not stamped across the line either.

## 3. The seam

**Straight from the functions** (`tools/smv_seam.rs`, `seam.txt`), three planets, wrap off and on: tide, water access, copper distance, ocean distance, travel cost, town and fjord coast distance.

- **Shift test:** the planet cut at six other columns gives the same field, moved along, **bit for bit: 0 cells differ in 21 of 21 cases of six cuts.** Without the wrap 37 to 1 048 575 cells differ.
- **The step at the line,** mean over the rows, against ordinary neighbouring columns:

| | planet-a | planet-b | planet-c | ordinary, median to largest |
|---|---|---|---|---|
| Water access | 0.061 > 0.010 | 0.0036 > 0.0017 | 0.015 > 0.003 | 0.011 to 0.039 |
| Copper distance, cells | 996 > 0.74 | 23 > 0.73 | 49 > 0.64 | 0.8 to 1.0 |
| Ocean distance, cells | 92 > 0.48 | 0.32 > 0.05 | 1.07 > 0.15 | 0.36 to 0.99 |
| Tide | 0.0053 > 0.0054 | 0.020 > 0.008 | 0.020 > 0.007 | 0.001 to 0.020 |

  The tide stays among the highest 1 to 3 % of steps: the land itself does not fit there yet (LC-32). Travel cost changes only in the two edge columns.
- **FU-01:** one turn round the planet moves a sample by at most 1.5e-15.
- **Regional maps: identical.** Seven worlds, 60 fields and 13 layers each, every place, road and lane.
- **Nothing wraps that must not.** Every caller hands a whole map with the world's own flag; the patches of `region_edit` and the import pass `false`; rows never wrap.

**Finding 1, traced** (`tools/arms.py`, `arms.txt`): the five wraps of `compute_civilisation` switched off one at a time and all but one.

| | planet-a | planet-c |
|---|---|---|
| Only copper crosses the line | everything that moved, moves | everything that moved, moves |
| All but copper | nothing moves | nothing moves |

So a copper deposit across the line now counts where settlements are weighed. Three places then get another size class, and the road network is built from the sizes. That is the ground and what
placement reads from it. I did not trace the step between the scores and the three places. Whether `planet-c` also moves with ageing and craters off I did not run; the eight planets of `arms.txt` have them off.

## 4. The maths

- **All 176 read,** `pow` included, not only 40: right helper, same operands in the same order, `* 180 / PI` in place of `to_degrees` where the reference has it. My own scanner counts 186 calls before and 17 after; with
  the 7 `sqrt` spellings that is 176. The seven stand on `Math.hypot` in the reference (v2.11, lines 21310, 21350, 25593 to 25607, 25667, 25711).
- **The 17 left on std reach no world.** The nine in `labels.rs` place glyphs for one frame (`label_bridge::glyph_layout`, `line_label_layouts`); the eight in `way_audit.rs` are read by test modules only.
- **`js_pow` on the arguments the program really passes** (`tools/capture.py`, `pow_v8.txt`, `pow_node.txt`): 18 504 different pairs from four worlds and 125 unit tests, at 19 of its 28 call lines.

| | Differs |
|---|---|
| `js_pow` against V8's own `pow` | **0** |
| `js_pow` against `node` as it normally runs | 735, none as `f32` |
| the platform's `pow` against V8's own | 734 |

- **No JS golden rests on either.** With `js_pow` replaced by the platform's `pow`, four tests fail in the four crates: its own table, and three that read the port's own `PRE_PRICING_DIGEST`.

## 5. What moved

`tools/smv.rs`, `tools/cmp.py`: ten worlds, seeds and sizes the builders did not use: 400, 800, 1 200, 1 600 and 3 200 km, an archipelago, a slow planet, one with ageing and craters, three planets; 60 fields, places,
roads, lanes and 13 layers each. `worlds_seam.txt` is base to seam, `worlds_maths.txt` seam to both.

| | Seam | Maths |
|---|---|---|
| Land, climate, rivers, lakes, factions | none moved | none moved |
| Territory, provinces | none of these three planets; 3 of 8 more | none |
| Places | planets only: finding 1 | none |
| Roads | `planet-c` only | last bits on 5 worlds |
| Sea lanes | `planet-c` only | 2 of 79: finding 4 |
| Towns, 265 on three worlds, generated and imported | not run | finding 5 |

**`URBAN_RULES_VERSION` 31** (`tools/oldsave.gd`, `oldsave.txt`), on `resave_gate/populated_2026-12-21.ctl`, a save of rules 30 with one frozen town, in this tree's own library, headless: one line at opening; the
town stays frozen, the check says "unchanged", the drawing is the same after saving and reopening, and `entities/town_layouts.json` is written back **byte for byte** three times.

## 6. Mutants

`tools/mut.py`, `mutants.txt`; none is the builders'.

| | Mutant | |
|---|---|---|
| Seam | The wrapped sampler reads the last column instead of the first | KILLED |
| | No diagonal across the line in the upward pass | KILLED |
| | **The five wraps of `compute_civilisation` off** (water, copper, ocean, cost, village tracks) | **SURVIVED** |
| | **Four layer wraps off** (tides, fjord, travel cost, influence) | **SURVIVED** |
| | A regional map wraps in `compute_civilisation` (water, cost) | KILLED, by the fixture test, once its fixtures are taken again (green control) |
| | The patches of `region_edit` wrap | survived, and changes nothing: every patch has a border of source cells |
| Maths | Trade: base and exponent swapped | KILLED |
| | Bearing word, label axis: operands of `atan2` swapped (two) | KILLED |
| | Frozen town: sine and cosine swapped | KILLED |
| | Wildlife, rotation contrast, tide, channel threshold: another exponent (four) | KILLED |
| | `js_pow` without its square root; C's answer for 1 to infinity (two) | KILLED |
| | **Landmark flow term: `log(q)` for `log(1 + q)`** (`natural_kinds.rs`) | **SURVIVED** the civ suite. An old gap, not made here |

The two seam groups were run on the whole `cartalith-godot` library (1 562 tests). They print "KILLED" in `mutants.txt`, by the one test that is red without them too (finding 2), so they count as survivors. Wanted:
one test in `cartalith-godot` with a deposit across the line that checks `compute_civilisation`, and one that checks the last column of the four layers.

## 7. Gates, on the merged tree `026187c92`

| Gate | Result | Moved by |
|---|---|---|
| GT-par, once | **7 691 passed, 1 failed** (finding 2), 250 ignored, 87 binaries, doctests 1 / 0 / 2 | maths |
| Clippy against the base | 988 against 988, no new line, no error | |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`, as the base | |
| GT-world | 420 lines. Against the C-2 preparation's: 7 `params` (C-5's and C-6b's switches) and 7 `civ.sea_routes`. **New reference: `gt_world_lines.txt`** | base; maths |
| GT-lod | `24554e6069c08462`, one process, as the base | |
| GT-export | the same as the base, 13 lines. **Both differ from lane B's record in 12: C-5's dome cap; nobody had run it.** New reference: `export_digest.txt`, `ed579ee2496165c2` | base |
| GT-info | the same as lane B's record | |
| `stage_reference` with trace, all tests | 10 passed | |
| GT-save, io route | 4 passed | |
| GT-save, app route | 1 passed (6 of 6 steps of the headless probe) | |
| GT-layer | 13 passed | |
| GT-coast | 90 of 90 as the base | |
| `fh_r2_baseline` (ignored) | 6 passed, 1 failed: 17 rows of `AT_CURRENT` | relations of 3 planet rows and belief of 2: seam. Belief of the other 13: maths |
| `g1_baseline` (ignored) | 4 passed, 2 failed: manpower of 17 rows, six hashes of `ea0` | 10 planet rows: seam. 7 regional rows: maths |

- The base passes both baselines and the fixture test; the seam branch alone passes the fixture test. The values are in `records_moved.txt`. The roster, the governments, the town column and every count of `ea0` hold.
- **How large** (`belief.txt`): the maths moves a belief share by at most 4e-16 and no main faith; the seam by at most 3e-5 on one planet. Armies: the largest change 0.3 %, on a planet; no printed army of `g1_0` changes.

**GT-coast on the plain base, owed: the C-5 builder's claim holds.** 33 of 90 digests differ from R0, no land share: all arms of two planets and two 3 200 km worlds, five and one of two others, `b1` of three
800 km worlds. **The dome cap is the only cause:** with it taken out, the 36 digests of seeds 4242 and 31337 (19 of them moved) are R0's again. **New reference: `coast_digest_table.md`.**

## 8. For the merge with C-2

Read with `git merge-tree` and by hand; C-2 was not merged. The seam fixes and the maths conflict with it **nowhere**; the two conflicts there are C-5's and C-6b's, and the same without these branches.

1. **The mudflats' line.** `cartalith-engine/src/stages/passes.rs`, `tidal_flats`, line 261 (262 after C-2):
   `&TideParams { g: p.planet.g, ..TideParams::default() },` becomes
   **`&TideParams { g: p.planet.g, wrap: p.world, ..TideParams::default() },`**. It does not need C-2: it builds here now.
   - Both tails call this one function, so one line serves both orders.
   - It acts only on a planet with `passes.tidal_flats` on, which is off in the app's settings. On my planets it changes 2 477 to 31 955 sea cells, by at most 0.022 of the height range.
   - **D-2: no switch needed.** No JS golden and no reference world runs that pass on a planet: with the line in, all 410 engine tests pass and `stage_graph.txt` stays. **So nothing guards it either.** Put a test in with it.
2. `cartalith-civ/tests/civ_it/volcano_cx_bars.rs`: the conflict is about the arms. Keep the seam branch's `false` in the calls of `build_water_access` and `build_resource_potentials` below it.
3. `tests/fixtures/stage_reference_causal.txt` was recorded with the platform's maths and without the dome cap. The cap moves it (known). `stage_reference.txt` did not move with the maths, so I expect none from it; not run.
4. Records: GT-world's seven `civ.sea_routes` lines; `fh_r2` and `g1`, if they are taken once at the switch-on instead of now.
5. `r1.5-shell3-verify` and `r1.5-exit-crash` also merge without a conflict after these two.

## 9. Not run, and limits

- No window, no device, no GPU arm, no timing. That a phone gives the same world stays an argument from the code.
- GT-switch, GT-func, GT-has, GT-frame. No parameter and no `#[func]` was added.
- The release programs of the gates held my test modules besides the tree's own code; the suite, clippy and the save gates ran on the clean tree.
- The town comparison is base against both, not each branch alone; my three imported worlds are regions, which the seam fixes do not touch.
- `js_pow` was seen with real arguments at 19 of 28 call lines; not reached: landmark gravity (four), river depth and current, the forager floor, industrial upkeep, the harbour scale.
- Running the ignored knowledge tests rewrote the three fixtures; I put the committed bytes back before the suite ran.

## 10. Made ready to merge

On top of the check, asked for by the coordinator. `claude/codebase-refactor` at `a7d3bc882` is merged in (a ruling text only).

| What | Done | Shown by |
|---|---|---|
| Finding 2 | The three knowledge fixtures are taken again | 764 values differ, all `trade[].volume`, by at most 4 steps in the last place (`tools/fixdiff.py`) |
| Finding 3 | `AT_CURRENT` 17 rows, `G1_0` 17 rows, the six hashes of `ea0`; each says which fix moved it | Written from `records_moved.txt`, then all 12 ignored tests of both files run on this tree: 12 passed |
| The mudflats' line | `wrap: p.world` in `stages::passes::tidal_flats`, with `the_mudflats_see_land_across_the_date_line_on_a_planet_only` | The test is red without it |
| Finding 6 | `seam_wiring_tests.rs`, one test: a small planet cut at another column has the same places and layers, bit for bit | The mutants below |
| The builder's README | Its "identical" is limited to its two worlds, with seed 66 beside it | |

**The mudflats' line, with the pass switched on** (`mudflats_line.txt`, the ten worlds of section 5, with the line and without). The seven regional worlds are identical in all 60 fields, places, roads, lanes and layers. Planets:

| | planet-a | planet-b | planet-c |
|---|---|---|---|
| Sea cells raised more | 31 921 (1.5 %) | 2 470 (0.2 %) | 3 043 (0.6 %) |
| At most, of the height range | 0.020 | 0.014 | 0.022 |
| Land, lakes, river cells, places, people, drawn roads | the same | the same, one of three sea lanes takes another course | the same |

No cell is lowered, none becomes land. Temperature, rain and discharge follow in small amounts. With the pass off, which is the app's setting, the function does nothing.

**The seam mutants again** (`mutants_wiring.txt`, `tools/mut2.py`), each against the green new test:

| Switched off | |
|---|---|
| The five wraps of `compute_civilisation` together; the four layer wraps together (the two that survived) | KILLED, both |
| Civilisation, one at a time: water access, copper distance, travel cost | KILLED, each by its own check |
| Layers, one at a time: Tides, Travel cost, Contested borders, Water access, Resources | KILLED, each by its own check |
| One at a time: ocean distance, village tracks, the Fjord layer | **SURVIVED** |

**Not held by it:** the ocean distance in placement and the slope of the village tracks. Nothing `compute_civilisation` returns shows either alone; their rules have tests of their own in `cartalith-civ`. The Fjord
layer: no fjord stands at the date line of the test's planet. The `carve_fjords` tool, which needs Godot.

**Finding 7 is left.** Clippy's `disallowed-methods` does resolve the names: with the 25 functions listed it reports exactly the 17 known calls in the library code of the four crates. But it also reports 142 in their tests, and
its file would cover the whole workspace, where the crates of FX-10d still hold hundreds. It needs exceptions in all those places, a second list beside `ALLOWED`. Worth another look when FX-10d is done.

**Left open:** the `natural_kinds.rs` mutant of section 6 (`log(q)` for `log(1 + q)`) still survives. It is older than both branches.

**Gates.** The full workspace suite once: **7 694 passed, 0 failed,** 250 ignored, 87 binaries, doctests 1 / 0 / 2. `stage_graph` with trace: 15 passed. The 12 ignored tests of `fh_r2_baseline` and `g1_baseline`: 12
passed. Layering: 13 passed. Clippy showed two new lines in my own test; after mending them and one comment I ran `cartalith-godot` again, all of it (2 485 passed, 0 failed), layering and clippy on that crate:
nothing new.

Not run again, because nothing here can move them: GT-coast, GT-bench, GT-lod, GT-export, GT-info, GT-world, GT-save. They run no planet with the mudflats' pass, and the rest is tests and records.
