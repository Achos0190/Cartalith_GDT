# Test consolidation (refactor R1.5, 2026-12-28)

Fewer tests by consolidation, ahead of the refactor's own step T3-f. Tests only: no product code, no world moves. Tree: `8ecf7d2c0`.

## 1. The count before

`tools/suite.py` (the programs of `par_test.py`, two at a time with five threads, a time per test): **7 987 passed, 0 failed, 257 ignored in 92
programs**, plus 1 passed and 2 ignored doctests. Source: **7 943 tests** (260 ignored). Run: 435 s on the wall, 2 768 s summed over the
tests, on a PC that was compiling for three other lanes, so the times compare only with each other. Clean build, `-j 3`, same load: 18 min 32 s
on the wall; 1 896 s of compile and link time for the 92 test programs. Per test: `tests_before.tsv.gz` (program, test, outcome, seconds); per
program: `programs_before.tsv`; compile time: `build_before.tsv`.

The census is `tools/test_census.rs` (its own lexer, no dependency): `census.exe <crates> <off_limits.txt> <out>`; its lists are in `census/`.
`off_limits.txt` holds the 86 `.rs` files that `r1.5-volcano-groups` and `r1.5-soft-relief` change; they hold 1 715 of the tests.

## 2. What is in each category

| | What | Count | Run time | Compile and link | What consolidation saves |
|---|---|---|---|---|---|
| a | one test compiled into several programs (`dups.py`) | 127 names, 307 extra copies (129 and 309 at `0025ffd60`) | **0.2 s** for all extra copies | 82 s: `volcano_appearance` 33, `ki_frames` 28, `mrb_belts` 22 | the three programs carry 180 of the copies; the other 127 wait for T1 and T3 |
| b | groups that differ only in their inputs | same shape: 76 groups, 125 tests over; loosely the same: 101 and 165; short tests of one call: 137 and 242 | 1.6 s for the 170 that qualify | none worth measuring | about 115 tests; hardly any time |
| c | checks wholly inside another test at the same symbol | 2 | under 0.01 s | none | 2 tests |
| d | constant against itself, "does not crash", gone behaviour | 117 without an assertion of their own and 43 that compare a thing with itself were read: **1** guards nothing. The others hand their checks to a helper, or run the same thing twice on purpose (determinism) | 0 | none | 1 test |
| e | the same world generated again | see section 5 | the 60 slowest tests are half of the 2 768 s | none | see section 5 |
| f | integration files that could be modules of one program | 56 files outside the `*_it` programs | none | the 31 that can move: 166 s | 30 programs fewer |

**The honest reading.** Of about 8 000 tests, some 300 can go today without losing a check, and most of those are second copies. The number is large
because the rules are many: the near-twin list (`census/near.tsv`) comes to 411 tests at most, and 126 of them are goldens (RR-4), 69 are in files two
other branches change, and most of the rest check different rules with similar words. Ruling KH's pass of 2026-12-13 had already taken the easy part.

## 3. Left alone, on purpose

- **For RR-4:** the golden-named tests and the guards of the HTML path. `params_mapping.rs` (68 tests) alone has 14 tests of one shape,
  "a save without key X loads as ...", that are one table; the near-twin list has 126 goldens. One assertion there is always true:
  `site::tests::golden_data_is_not_vacuous` compares `x.min(y)` with `x.min(y)` (`cartalith-urban/src/site/tests.rs`).
- **Gates called by their own name:** `coast_detail`, `resave_gate`, `switch_dump`, `regen_keep_gate`, `no_platform_maths`, `layering`, `stage_graph`,
  `stage_reference`, the digests, `damaged_saves`, `library_pin_condition`, `gui_text_words`, `planner_audit_*`, `thread_pool_setter_*` (the last need a process of their own).
- **The 86 files of the two other branches** (section 6 lists what a second round would do there).
