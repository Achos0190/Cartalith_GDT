# Test consolidation (refactor R1.5, 2026-12-28)

Fewer tests by consolidation, ahead of the refactor's own step T3-f. Tests only: no product code, no world moves. Tree: `8ecf7d2c0`.

## 1. The count before

`tools/suite.py` (the programs of `par_test.py`, two at a time with five threads, a time per test): **7 987 passed, 0 failed, 257 ignored in 92
programs**, plus 1 passed and 2 ignored doctests. Source: **7 943 tests** (260 ignored). Run: 435 s on the wall, 2 768 s summed over the
tests, on a PC that was compiling for three other lanes, so the times compare only with each other. Clean build, `-j 3`, same load: 18 min 32 s
on the wall; 1 896 s of compile and link time for the 92 test programs. Per test: `tests_before.tsv.gz` (program, test, outcome, seconds); per
program: `programs_before.tsv`; compile time: `build_before.tsv`.

The census is `tools/test_census.rs` (its own lexer, no dependency): `census.exe <crates> <off_limits.txt> <out>`; its lists are in `census/`.
At the census the 86 `.rs` files that `r1.5-volcano-groups` and `r1.5-soft-relief` change were off limits (1 715 of the tests); `r1.5-soft-relief`
was merged during the work and freed its own. `off_limits.txt` is the list that stayed: the files of `r1.5-volcano-groups`.

## 2. What is in each category

| | What | Count | Run time | Compile and link | What consolidation saves |
|---|---|---|---|---|---|
| a | one test compiled into several programs (`dups.py`) | 127 names, 307 extra copies (129 and 309 at `0025ffd60`) | **0.2 s** for all extra copies | 82 s: `volcano_appearance` 33, `ki_frames` 28, `mrb_belts` 22 | `ki_frames` and `mrb_belts` carry 120 of the copies: done. `volcano_appearance`'s 60 (61 since the merge) wait for its branch, the other 127 for T1 and T3 |
| b | groups that differ only in their inputs | same shape: 76 groups, 125 tests over; loosely the same: 101 and 165; short tests of one call: 137 and 242 | 1.6 s for the 170 that qualify | none worth measuring | about 115 tests; hardly any time |
| c | checks wholly inside another test at the same symbol | 2 | under 0.01 s | none | 2 tests |
| d | constant against itself, "does not crash", gone behaviour | 117 without an assertion of their own and 43 that compare a thing with itself were read: **1** guards nothing. The others hand their checks to a helper, or run the same thing twice on purpose (determinism) | 0 | none | 1 test |
| e | the same world generated again | see section 5 | the 60 slowest tests are half of the 2 768 s | none | see section 5 |
| f | integration files that could be modules of one program | 56 files outside the `*_it` programs | none | the 31 that can move: 166 s | 30 programs fewer; done for 30 files, 29 programs (`volcano_appearance` waits) |

**The honest reading.** Of about 8 000 tests, some 300 can go today without losing a check, and most of those are second copies. The number is large
because the rules are many: the near-twin list (`census/near.tsv`) comes to 411 tests at most, and 126 of them are goldens (RR-4), 69 are in files two
other branches change, and most of the rest check different rules with similar words. Ruling KH's pass of 2026-12-13 had already taken the easy part.

## 3. Left alone, on purpose

- **For RR-4:** the golden-named tests and the guards of the HTML path. `params_mapping.rs` (68 tests) alone has 14 tests of one shape,
  "a save without key X loads as ...", that are one table; the near-twin list has 126 goldens. One assertion there is always true:
  `site::tests::golden_data_is_not_vacuous` compares `x.min(y)` with `x.min(y)` (`cartalith-urban/src/site/tests.rs`).
- **Gates called by their own name:** `coast_detail`, `resave_gate`, `switch_dump`, `regen_keep_gate`, `no_platform_maths`, `layering`, `stage_graph`,
  `stage_reference`, the digests, `damaged_saves`, `library_pin_condition`, `gui_text_words`, `planner_audit_*`, `thread_pool_setter_*` (the last need a process of their own).
- **The files of `r1.5-volcano-groups`** in round one; round two took them (section 8).

## 4. What was done

| Category | Done | Proof |
|---|---|---|
| f, a | 30 files became modules: `ki_frames`, `mrb_belts` of `render_it`; `mountain_relief` of `params_it`; thirteen of `civ_it`; the fourteen geology, hypsometry and orogeny files of the engine share the new `rules_it`. With the two `render_it` files went their `#[path]` copies of `render.rs`, and 120 second runs with them | the test bodies did not change; every name is in the ledger; `layering.rs` now lists 20 includes (26 before) |
| b | 174 tests became 58: one test per group, with its cases in a table or a short list | 168 mutants over 57 groups and one by hand for the last: see below |
| c | 2 tests went: `timeline::tier_for_population_reaches_metropolis_above_its_own_floor` (its three assertions stand in both golden tables of `civ_it`) and `ac4_live::dechunk_rejects_garbled_bodies` (helper and test stood byte for byte in `ac2_live`, which `ac4_live` now uses) | the metropolis floor moved by one soul, up and down: both golden tables red each time. **RR-4 must know:** those two goldens are now that rule's only tests |
| d | 1 test went: `infra_tools_bridge::a_named_settlement_constructs_for_context_tests` had no assertion | none needed |
| e | the same worlds and towns are made once per run, section 5 | no assertion changed; a mutant per shared set, below |

**Mutants** (`tools/mutants.py`, results `mutants_old.tsv`, `mutants_new.tsv`; the knowledge pair by hand, `mutants_knowledge.txt`). Not a sample: every
one of the 58 merged groups has at least one, 169 in all. Each group has a mutant that its old tests caught, and the merged tests catch all 162
the old ones caught. Six survive old and new alike: the old tests did not catch them either, so nothing is lost, and nothing is
mended. Two are the drive and `..` rules of `is_safe_relative_path`: on Windows, where this ran, the host's own component check refuses the same paths
(on Linux or Android they should show; not run). The other four are rules no case reaches: `find`'s loop in `trade.rs`, a weight of zero in `split_rows` read as a small one,
the start after the frontmatter in `textscan.rs`, and a chronos fence at least as long as its opener.
**One slip of this work was found by the control run:** a wrong expected value in the `split_rows` table, committed red in `b97e60651` and put right in
`a0f126b0d`. After it, every group's old and new values were compared by script, and the groups it flagged by eye. One merged test is stronger than what it replaces: in `a_click_picks_the_more_prominent_place_within_its_reach`
the old cases never let the farther place win, so a mutant that ignored prominence survived them; one case was added.

**The ledger**, `ledger.tsv`: category, old program, old name, new program, new name (`-` when none), reason; one row per test and program that ran
before and does not run under that name now. `tools/ledger.py` builds it from the two runs' name lists and fails when a name went that no row
explains, or when a new home does not exist. GT-par can read it as its rename list.

## 5. One world per run (category e)

CPU time of the same program before and after, minutes apart on the same loaded PC (`tools/cpu.ps1`, five test threads):

| Program | What is shared | CPU before | CPU after | Peak memory |
|---|---|---|---|---|
| `cartalith-urban` lib | `riverbank`'s twelve river towns and the reference one; `wallhug`'s case set, which nine tests each laid out | 296 s | 240 s | 45 to 71 MB |
| `cartalith-civ` lib, `town_freeze` | its nineteen fixture towns, laid out by thirteen tests | 89 s | 25 s | 97 to 63 MB |
| `rules_it` | the reference worlds that eight files each generated (166 worlds, 98 different ones) | about 203 s | about 148 s | 139 to 253 MB |

A test that changes a town or a world, and both sides of a determinism test, still make their own. The other expensive tests were looked at and
left: `multi_gpu`'s 94 s is one 8192 run, `engine_it`'s `seam_fit` and `young_cones` and `urban_adapter`'s stretch tests ask for a different world
each time, `knowledge_bridge` shares its three worlds already, `params_mapping` is RR-4's.

**Proof** (`tools/shared_mutants.py`, `mutants_shared.txt`): six mutants, at least one per shared set, run with the test files of before and of now: the
same tests go red each time. A seventh, `p.hypsometry_il &&` dropped before Ruling KI's bound, changes nothing (no share, no lift to bound);
`hypsometry_ki.rs`'s comment said it would go red and was corrected.

## 6. What waits

- **For the file split (T1, T3, T4, T5):** the second runs that are left, about 124. `cartalith-godot` is a `cdylib` only, so an integration test
  cannot use it as a crate; the modules must move to a library first.
- **For RR-4:** 126 near twins among the goldens and `params_mapping.rs`'s table (section 3).

## 7. After round one

`a0f126b0d`, with `claude/codebase-refactor` as of `0d1ac39ba` merged in. Clean build and one full run, as in section 1 (`programs_after.tsv`, `build_after.tsv`).

| | Before (`8ecf7d2c0`) | That tree at `0d1ac39ba` | After |
|---|---|---|---|
| Tests in the source | 7 943 | 7 952 | **7 833** (119 fewer) |
| Runs passed / failed / ignored, without doctests | 7 987 / 0 / 257 | 8 000 / 0 / 257 | **7 755 / 0 / 257** |
| Test programs | 92 | 92 | **63** |
| Runs of a test a second time | 307 | 311 | 185 |

The 245 runs: 122 second runs (120 of them in the first column's tree), 120 for (b), 4 of which were second runs of merged tests, 2 for (c), 1 for (d).

**Time, plainly.** The two measured runs are 435 and 291 s on the wall, 2 768 and 1 889 s summed; the two clean builds 1 112 and 949 s. **Most of that is not
this work**: the PC was busier the first time (`cartalith-godot`'s own test build, which hardly changed, took 484 s then and 416 s now). What can be
laid at this work's door: about 170 s of CPU per run (section 5) and the 30 programs that went, 133 s of compile and link time on the summed clock
(6 s of it back for `rules_it`, and a little in the programs that took them in). With `-j 3` that is well under a minute of each. Merging
the 174 small tests saves no time that can be measured; it saves reading.

The gate harnesses run under their own names: `coast_detail`, `resave_gate`, `switch_dump`, `regen_keep_gate`, `damaged_saves`, `params_mapping`, `volcano_appearance`,
`no_platform_maths`, `layering`, `stage_graph`, `stage_reference`, `multi_gpu`, and the digests `world_digest` and `info_tile_digest` in the `cartalith-godot` lib.

## 8. Round two

On `r1.5-volcano-groups` as of `fd91b2c98`, merged in, so the files of `off_limits.txt` were free.

| | What | Count |
|---|---|---|
| merge | every test the switch-on changed or added stands here with its new body (`tools/names2.py`: names and bodies by script, 152 of them) | none missing, none different |
| f, a | `volcano_appearance.rs` is a module of `render_it` (its 61 second runs go), the files of `rules_it` are modules of `engine_it` | 2 programs, 2 `#[path]` includes (20 to 18) |
| b | near twins that are one rule: 18 groups in `cartalith-civ`, 5 in `cartalith-godot`, 2 in `cartalith-gpu` | 73 tests to 25 |

Source: 8 012 tests on `fd91b2c98`, 7 893 after the merge, **7 845** now. The rest of the near twins in those files were read and are different rules
(`assign_territory`, `place_resource_context`, `pick_species`, the lake fallback of `build_water_bodies`, the tile and band refusals of `export_session`, the
drainage flag of `project_bridge`, `thin_mask`), or goldens (RR-4).

**Mutants:** 72, runs 21 to 26 of `mutants_old.tsv` and `mutants_new.tsv`. Every one of the 73 old tests went red under at least one; the merged tests
caught all 72. Two merged tests are stronger than what they replace:
- `trade_balance_...`: the old "missing key" test gave the key as 0.0 and so never left it out. A row does now (mutant 27, new side only).
- `gpu_warp_matches_cpu_reference_plain_and_wrapped`: the tiling check compared column 0 with column 512 of a grid 512 wide, behind an `if` that was never
  true. The wrapped case is 520 wide now. `tools/tile_mut.py` moves the period in the shader and in its twin alike: only that check goes red (`tile_mut.txt`).

**One world per run, `engine_it`:** 798 worlds are made, 710 of them different; the repeats cost 21 of 248 s and half of them are determinism
tests. Nothing more to share there.

**The crater-lake mend** (`e8619066b`) and `claude/codebase-refactor` (`db34aa796`) were merged in after that, without a conflict. Source: 8 017 tests on the
mend, **7 850** here. `names2.py e8619066b`: 158 tests changed or added by that branch, none missing, none different; the mend's five new and four edited ones among them.

## 9. The closing run

`409ffc3ce`: both rounds, with `r1.5-volcano-groups` (`439e6e0d8`, the mend and its recheck) and `claude/codebase-refactor` (`db34aa796`) in it.

| | Before (`8ecf7d2c0`) | The same content without this work | Final |
|---|---|---|---|
| Tests in the source | 7 943 | 8 017 (`e8619066b`) | **7 850** (167 fewer) |
| Runs passed / failed / ignored, without doctests | 7 987 / 0 / 257 | 8 065 / 0 / 257 (counted, not run) | **7 711 / 0 / 257** (354 fewer) |
| Test programs | 92 | 92 | **61** |
| Runs of a test a second time | 307 | 311 | 124 |
| Suite, on the wall / summed over the tests | 435 s / 2 768 s | | 237 s / 1 451 s |

**The times are not a fair pair:** the PC compiled for other lanes during the first run and for none during the last. What is this work's own is in section 7: about 170 s of
the summed time, and the compile and link time of 31 programs.

The middle column: `fd91b2c98` ran 8 060 without doctests, and the mend adds five tests. The ledger agrees from the other side: 598 names of the first run are gone, each with a
row in `ledger.tsv`; the 75 new names all come from the merged branches (`tools/ledger.py`, exit 0; `tools/names2.py e8619066b`: none missing, none different).

**The gates, once each** (`gates.txt`; `tools/gates.sh`). All as the crater mend recorded them, so the consolidation moved nothing. The `export_raster` census is a test of the suite
(`adjust_census_tests::empty_stacks_render_every_consumer_byte_identical_to_head`, with its fingerprints): green.
