# Check of C-5 (volcano ageing, NQ-6, the dome cap) and C-6b (craters, variant A), and of the two merged

2026-12-22, branch `r1.5-c5c6-verify`: `r1.5-c6b` (`a66d90fec`), `r1.5-c5` (`82648ea36`), `claude/codebase-refactor` (`47326f6ce`); code tree
`f8d6ccb4d`. Not pushed. I built neither step. Every number here is from my own runs; tools and raw output are beside this file.

**C-6b: MERGE. C-5: MERGE.** With both switches off nothing moves but the domes. Fault 1 must be mended **before
C-5 is switched on**, and tests for the wiring should come with the switch-on. Neither is in the rules themselves.

## 1. Faults

| # | Step | How bad | What |
|---|---|---|---|
| 1 | C-5, at its switch-on | medium | **An old project's tiles stop matching its ground.** Open a project saved before the switch-on and zoom in, without regenerating. Its ground is the stored, age-blind one, but `apply_saved_state` now puts `volc.age_weathering` on (`R15_FIXES`), and `lod_snapshot_inputs` passes `self.params.volc.age_weathering` to the tiles, together with the volcano table the project carries (`geology_save::restore_into`). So the zoomed tiles draw no furrows on a volcano under 10 000 years whose ground is gullied, and 1.6 times deeper ones on an old volcano. `EdificeFrame::with_ages` says itself that it is only for a world generated with the ageing. Found by reading the four symbols; no window was opened. Cure: the world must say how it was stamped (the save's own value read before the fixes are settled, "off" when absent), not the live parameter |
| 2 | C-5 | low, a gap | **No default test turns the switch on in the engine.** The rule is well tested in the terrain crate, but the wiring is not: see the mutants that survive in section 8. An `engine_it` test like C-6b's `crater_own_age.rs` would close it. The switch-on closes a part of it by itself, through the fixtures |
| 3 | C-5 | low, text | **"`volcanic_field` does not move" is false** (doc of `VolcanismParams::age_weathering`, `EdificeModel::Morphometric`). It does where a supervolcano stands: its worn rim has softer scallops, so the volcanic rock's edge moves (seeds 4242 Earth-like, 1777 at 3 200 km, 246371). The rule is right; the text is not |
| 4 | C-5 | low, text | **The README leaves out the largest lake change of its own census.** The island world (seed 8) goes from 952 to 3 049 lake cells: two calderas, 89 000 and 173 000 years old, whose floors stand one metre over the sea (its own finding 4) now close and hold lakes of 787 and 1 336 cells, 150 to 180 m deep. That is the other way round from "old ones lose their lake". Not wrong, but the owner has not been told. Seed 31337 at 800 km loses a third (2 482 to 1 640) |
| 5 | C-5 | low, text | **"Nothing else is involved: height, rock, rivers and climate"** holds in the harness, not in the app, which also reads the **traced river lines**: section 6. The cause is still the ground |
| 6 | C-5 | low, text | `mutants.txt` has 20 of the script's 21: `dome_uncapped` is missing from the log. I ran it: section 8 |
| 7 | C-5 with C-2 | low | `stage_reference_causal.txt` turns red when the two meet, without a git conflict: section 11 |
| 8 | C-5, at its switch-on | low | `r1.5-c5-on` leaves "C-5" in `stage_graph.rs`'s `OPEN_STEPS`, and the field's doc still says "`false` here and ... in the app too" and "no `PARAMS` row" |

C-6b: no fault in the code or the README. Its wiring is as thinly tested as C-5's (section 8).

## 2. The conflict

One, in `cartalith-terrain/src/lib.rs`: both steps add a module after `pub mod belt;`. Both lines kept, `crater_age` first. No other file needed a hand;
`stages/relief.rs`, the engine's `lib.rs` and `volcano_appearance.rs` merged by themselves and I read them: C-6b's belt weight and crater relief, and
C-5's three switches, touch different lines of different stages. Merging `claude/codebase-refactor` after it: no conflict, documents only.

## 3. Off is off

`tools/verify_off.rs`: 20 worlds (16 with the app's defaults, 4 with the parity defaults; most with a seed or a size the builders did not use), 19 fields each, 380 digests, on four trees.

| Compared | Result |
|---|---|
| C-6b against the common base `c7a3e8d61` | **380 of 380 the same** |
| C-5 against the base | 20 lines differ: `field` and the volcano table of 10 worlds. **They are exactly the 10 with a dome that stood over 300 m.** The two worlds whose domes were lower, and the eight without one, do not move |
| Merged against C-5 | 380 of 380 the same |

- **The cap:** 27 domes on my worlds. Before: up to 26 185 m in the table and 10 759 m on the ground (planets), 2 632 m at 3 200 km, 619 m at 800 km. After: none over
  300.0 m, in the table or on the ground (measured against the same world without domes).
- **The first difference is S23b,** the stage that stamps domes, in all 9 of the 19 reference worlds that moved; after it only S23c to S25, `field` and `volcanoes`: 72 lines, 8 a world.
- GT-lod `24554e6069c08462`, GT-bench CPU `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`, GT-world 420 lines with only the 7 `params` lines moved (the two new fields): as the builders say.

## 4. The rules

`tools/rules.py` works out both rules from the tables in the two READMEs and the two calibration sheets, in its own code.

- **7 134 values agree to rounding** (worst relative difference 7e-15): new depth, bowl, rim and shock mark for 12 widths from 1 to 300 km, 8 ages, 6 belt weights and 4 slider
  places; height, crater and gully of seven kinds at ten ages.
- **2 to 4 km:** 283.9 m to 259.4 m, straight on logarithmic axes, no jump.
- **Bar 2 (b), my own draw of 200 000 craters:** 35.1, 44.8, 49.7 and 100 %. The bar says 35, 45, 50 and 100. Drawn on my ten worlds: 40 of 116 at 800 km, 5 of 19, 47 of 91, 106 of 106. **(a)**
  332 of 332 keep a quarter. **(c)** none of 43.
- **Volcanoes through the engine:** 257 rows on ten worlds, height with the switch over height without it, against the law: equal to 2e-16.
- **Unknown age:** no weathering at all, not a guess.
- **Under 10 000 years: exactly as built.** Not the same as *today's* picture: today every volcano is lowered by its draw and gullied, so the 103 young ones on my worlds
  come out 0.1 to 8.7 % higher and without gullies. The README says so for the gullies.

## 5. The lake exception

`lake.txt`: the test's caldera at 28 ages from 0.63 to 3.33 million years, on ground that falls 0.25 to 6 m a cell.

| Ground falls, across the caldera | Lake at 0.63 Myr, cells | Gone from |
|---|---|---|
| 20 m | 2 422 | still there at 3.33 Myr (783) |
| 60 m | 2 364 | 2.93 |
| **120 m, the test's** | 2 297 | **2.53** |
| 240 m | 2 195 | 1.93 |
| 480 m | 1 941 | 1.33 |

**There is no threshold in the rule.** The depth falls smoothly by the law, `exp(-(years - 631 000) / 1.1 million)`, and the age at which the lake goes is set by the ground under it. The
last step is a jump (770 cells to 0) because the lake classifier asks for a least depth (`LAKE_DEPTH`), the same for every lake.

## 6. The towns

`tools/verify_c5c6.rs`, through the app's own `compute_civilisation` (its lakes, roads, junction hamlets and names), which the builder's harness is not. Three of the six worlds and 4242, C-5 alone and both steps.

| World, 800 km | Off > on, C-5 | Within 3 cells | Off > on, both | Within 3 cells |
|---|---|---|---|---|
| 8, islands | 28 > 26 | 18 | 28 > 26 | 18 |
| 246371 | 44 > 45 | 30 | 44 > 43 | 27 |
| 24601, archipelago | 42 > 42 | 28 | 42 > 43 | 27 |
| 4242 | 45 > 43 | 30 | 45 > 42 | 30 |

**In the app about two thirds stay** (63 to 71 %), junction hamlets and villages counted. The builder's harness gave 52 to 98 %, the app's worlds in it 72 to 100 %.

- The switch-off world given the switch-on world's height and sea level, rock, discharge and climate gives the same places on the island world, but on 246371 only 30 of the 45. **The missing input is the traced river
  lines,** which the app's placement reads (`map_river_network`). With them every town, name, rank, road and sea lane is equal, on all four worlds and both ways. So: **the ground is the
  whole cause**, and Ruling LC item 30 is met.
- The volcano table alone (which the app reads for maar lakes) moves nothing on these worlds. Ages of the ground, crust, plates and boundaries are the same in both.
- **Not traced:** which site set off which, the builder's 35 groups.

## 7. The two together

`both.txt`, `both.py`: ten worlds of 2 048 cells, seed 4242 three times, one island world, three planets, each off, C-5, C-6b, both, and both without a crater.

| Asked | Found |
|---|---|
| Not a number | 0 on every world |
| River cell in the sea | 0 of 429 028 path cells |
| Lake without a basin | 0. (2 122 cells of an inland sea under sea level on planet 9001 are the same in all four) |
| Land share | moves by at most 0.0004; both together never more than the two apart |
| Lakes, ten worlds: off, C-5, C-6b, both | 634, 616, 558, 541; cells 210 976, 213 036, 202 678, 204 824 |
| Lakes of 1 to 3 cells | 222, 210, 216, 203 |
| Craters | 1 107, the same places in every arm |
| **Deeper than a new one** | 2 of 415 on land. A river cuts through both; with the carve off 0. Before: 12 on one of the two worlds |
| **Volcano rule with craters on** | every row (257) equal to C-5 alone |
| **A crater on a volcano** | 14 (2 on land): as deep as the rule leaves it, median 0 m off, worst 9 m |
| **A volcano struck by a crater** | 17: its ground outside the crater is the same to 0.02 m in the middle, 15 m at the most |

Neither rule breaks the other. The volcanoes are stamped first, the crater cuts what it finds, and each reads its own age.

## 8. Mutants

`mutants.txt`, `tools/mut.py`, on the merged tree; none is one of the builders' but the last.

| | Mutant | |
|---|---|---|
| C-6b | A crater's rim is levelled away with the ground | KILLED |
| | A crater floor under the sea is lifted | KILLED |
| | **World Structure worlds get the wrong metres** (the level not solved) | **SURVIVED** |
| | **The "Crater age" slider never reaches the craters** | **SURVIVED** |
| | **The world's diffusivity never reaches them** | **SURVIVED** |
| | **The central peak never wears; the shock mark never fades** (two) | **SURVIVED** |
| | The belt is kept only when the land levelling is on | SURVIVED; the app always has it on, so it shows nowhere |
| C-5 | Every kind wastes as a whole, like a scoria cone | KILLED |
| | The dome cap taken out (theirs, missing in their log) | KILLED |
| | **The switch never reaches the stamp** | **SURVIVED** the whole engine suite (410) |
| | **Calderas are cut again without age** | **SURVIVED** |
| | **Domes cross the edge of a regional map** | **SURVIVED** |
| | **Water across the seam is not seen; the pocket fill stops at the seam** (two) | **SURVIVED** |
| | **An old caldera's inner dome is not buried; its scallops stay crisp** (two) | **SURVIVED** |
| | **The zoomed tiles keep blind furrows** | **SURVIVED** |

4 of 18 killed. The builders' own mutants are mostly on the rules, and all die; mine are mostly on what **joins the rule to the world**, and there little holds. Each ran against the terrain crate, the engine's tests (all of them for C-5's; the crater tests and the stage graph for C-6b's) or the tile worker's; no other default test turns either switch on (searched). **The code is right in
each of these places:** the heights of 257 rows, the 14 craters on volcanoes on World Structure and classic worlds and the ten worlds of section 7 came out as the rules say; the slider,
the diffusivity, the seam water and the tiles I read. So it does not stop the merge, but a later step (C-7 moves these very lines) could break any of
them unseen. **Put these tests in with the switch-on:** one engine test that a world with the ageing has the law's row heights and an aged caldera, one planet and one region for
the seam, one World Structure world for the craters, one slider case through `stamp_craters_on`, one tile case.

## 9. Changed expectations

| What | Checked | Result |
|---|---|---|
| `stage_reference.txt`, 72 lines | all, and the run | true; first difference S23b |
| `knowledge_eval_*.json`, 35 numbers | all | claimed cells, border cells and the relation values made from them; nothing else |
| `fh_r2_baseline` 11 rows, `g1_baseline` 15 rows and 6 hashes (ignored) | run: 7 and 5 pass | |
| `params_mapping`, two digests | run | |
| `layering.rs`: 1 384, 1 294, 3 855 lines | GT-par | |
| `stage_graph.txt`, `stage_graph.rs` (C-6b) | read, all lines, and GT-par | the crater stage reads the belt and the level estimate and hands its relief to S12: as the code does |

**Is the cap the only reason?** I took the cap out and put the base's own files back (five fixtures, two baselines, the two digests): every old expectation held:
`committed_fixture_worlds_equal_what_the_engine_produces_today`, 7 and 5 ignored baselines, `stage_reference` 10 of 10, the old-save test. **Yes.** (With the cap in, the new ones hold.)

`r1.5-c6b-on`'s records (13 and 20 rows, the 6 hashes, 134/8/148, 246/1/43, 14) I did not run: they are of craters alone and must be taken again.

## 10. Gates on the merged tree

| Gate | Result |
|---|---|
| GT-par, whole workspace, once | **7 679 passed, 0 failed**, 250 ignored, 86 binaries, doctests 1 / 0 / 2 |
| GT-trace (`stage_reference`, trace on, all tests) | 10 passed, 0 failed; 19 worlds |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235` |
| GT-world | 420 lines, only the 7 `params` lines moved |
| GT-lod | `24554e6069c08462`, one process |
| Ignored baselines | `fh_r2` 7, `g1` 5, all pass |
| Clippy, capped, against R0 | 988 against 991; the 5 not in R0's list are the known ones, none in these steps' files; no error |

## 11. The combined switch-on

Read from `r1.5-c2-on` (`87ffe97aa`), `r1.5-c2`'s `switch_on.patch`, `r1.5-c6b-on` (`10c04ce41`), `r1.5-c5-on` (`3fcbb0872`) and C-2's check (`3915cc4b8`); the conflicts from
`git merge-tree`, in the order C-2, C-6b, C-5 on this branch.

**How:** do not merge the two `-on` branches of C-6b and C-5. Each holds records of its own step alone, and C-5's holds a copy of the load rule under other commits. Merge this branch, then `r1.5-c2-on` (code and
load rule, two small conflicts), then write **one** switch-on commit by hand from the table.

| File | Conflict | What it must say |
|---|---|---|
| `cartalith-civ/tests/civ_it/volcano_cx_bars.rs` | yes, C-2 | both arms, `aged` and `causal_tail`. **After the switch-on both are the same as `app`**: `town_trace` and the bars then compare a world with itself. They need an arm that turns the switch off |
| `cartalith-engine/tests/stage_graph.txt` | yes, C-2 and C-6b | C-6b's hand-written lines (one stale value, two order rules) stay; the generated part: `STAGE_GRAPH_WRITE=1` |
| `cartalith-engine/tests/stage_graph.rs` | none in git, **red without a hand** | `RULES` 44 and 69; `OPEN_STEPS` without C-5 and C-6b (`r1.5-c5-on` forgets it), and C-3, which is done inside C-2 |
| `cartalith-godot/src/params.rs` | yes | three defaults, three rows, three `JS_PATHS`; `NOT_OFFERED` with all three; `R15_FIXES = ["gen.causal_tail", "crater.own_age", "volc.age_weathering"]`; C-6b's comment on `crater.age`. Not the comment "records which order made its world": a saved old world says `true` too |
| `cartalith-godot/src/param_catalogue.rs` | yes | three keys in `EXCLUDED`; C-6b's text of `crater.age` |
| `cartalith-godot/src/lib.rs`, `project_bridge.rs` | no | the cure of fault 1. `port_candidates_move_onto_the_shore`: seed 314159, chosen for C-2 alone, so look again |
| `cartalith-engine/src/lib.rs` | no | the docs of `causal_tail`, `own_age`, `age_weathering`; fault 3's text |
| `tests/params_it/param_catalogue.rs` | yes | **203** rows; `NOT_OFFERED` with three; the "loads off, or is a fix" rule once (three wordings of one rule) |
| `tests/params_it/{project,save}_round_trip.rs` | none in git, three ways of one thing | C-5's `settle_fixes(&mut p, R15_FIXES)` once |
| `tests/params_it/gf0_geology_harness.rs` | no | C-2's `causal_tail = false` |
| `tests/params_mapping.rs` | yes, four places | three `neutral` lines; the round trip settles the fixes once; one helper for "fixes off" (C-5 `before_fixes`, C-6b `without_fixes`). **The two digests stay those of this branch,** `0x1cb0_c51d_202c_0989` and `0x208c_1e74_0e96_eaa0` |
| `cartalith-engine/tests/layering.rs` | yes, two places | the lines as counted then. By sum: `params.rs` about 2 929, `param_catalogue.rs` 437; `fh_r2_baseline.rs` and `g1_baseline.rs` from 1 384 and 1 294 by the length of one note each |

**Records to take once, on that tree, after everything else is green:**

- `knowledge_eval_{24601,71077345,9137}.json` (`regenerate_knowledge_fixtures`);
- `fh_r2_baseline` `AT_CURRENT`: relations, belief, urban; the roster must not move. `M2_BELIEF` if it reads red;
- `g1_baseline`: manpower, 20 of 20 expected; governments must not move; `ea0`'s verdict counts, six hashes, industrial and capped counts. Every ordering stays 290 of 290: a bar, not a record;
- `resave_gate/*.app.tsv`: `params.json` gains three keys, nothing else;
- GT-bench, GT-coast, GT-world, GT-lod, GT-export, GT-info, GT-switch, GT-func, GT-frame, named in `REFACTOR_PLAN.md`;
- **must not move:** `stage_reference.txt`, the JS goldens, the two digests above.

**Prove the cause of each:** every recorded number of this branch must hold with all three switches forced off in `params::defaults`.

**Texts:** `DECISIONS.md` §7p three lines and §7l-i; `GENERATION_PARAMETERS.md` 203 rows, `crater.age`, `crater.surface_age_myr`; `STATUS.md`; `PROGRAM_OUTLINE.md`.

**Tried on this branch with `r1.5-c2-on` merged in, not committed** (`trial.log`): the two conflicts resolved as above, the stage graph green (`trial_stage_graph.txt` is that file, ready to use), and four worlds with all
three switches on (`both3.txt`): no bad number, no river cell in the sea, every volcano row by the law, both craters over their new depth cut by a river, as in today's order. What it also showed:

- **Red without a git conflict, and no default test sees it: `stage_reference_causal.txt`.** C-2 recorded its worlds before the dome cap. Four of them have a dome (`app_800`, `no_carve`, `ice`, `volcanoes_near`); each first
  differs at S23b. **Record it again as soon as C-2 and C-5 stand on one tree, switches off or not.** The gate is `#[ignore]`d.
- The island world's new caldera lakes are one instead of two in C-2's order (959 to 2 237 cells).

## 12. Not run

- GT-coast (the builder's "33 of 90"), GT-export, GT-info, GT-switch, GT-func, GT-frame, the app route of GT-save, GT-bench on the GPU.
- No window, no device, no timing (the PC was busy). I did not look at the owner's sheets.
- Fault 1 in the running app; it is read, not shown.
- The builder's 60-planet scan for NQ-6. The unit test holds a dome's stamp across the seam; the search for water and the pocket fill there are held by no test (section 8), only read.
- The archipelago's two extra causes, and why one dome on planet 810621 is refused.
