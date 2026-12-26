# C-4's switch-on: hills outside the mountain belts follow the rock (`gen.relief_reads_rock`), 2026-12-26

Branch `r1.5-c4-on`, worktree `C:/cw/c5`, from the second check (`3993a4734`) with `claude/codebase-refactor` (`e7103d70d`) merged in. Two commits: the tests for the check's surviving mutants (`66f43d7d6`), then the switch-on
with this folder. Not pushed. The owner approved C-4 (Ruling LC item 58), and on 2026-12-26 the switch-on with the second check's two late findings of section 1, the larger rises and the rock steps (Ruling LC item 59,
recorded on the working branch).

## 1. For the owner

**What changes:** outside the mountain belts, hills on shale and sandstone become lower and calmer, hills on granite keep nearly all their height. On every map with World Structure on that has a belt and land outside it. Classic maps stay as they are.
**The two findings:**

1. **The land can rise more than was said:** up to 283 m on a region (seed 2113) and 312 m on a planet (seed 2122), not 84 and 133 m. The land's middle height stays within 2 % but on seed 2 (+2.1 %) and seed 2114 (-2.7 %).
2. **New steps one cell wide,** where hard rock meets shale outside the belts: on up to 9 % of those contacts in general, 18 % on the worst map (seed 2104, 800 km, 2 048 cells).

**Pictures** (`sheets/`, off beside on, drawn by the app's own library; whole map, 4 and 16 times closer): `2104_sat.jpg`, `2104_nat.jpg` (closer on the most new steps), `2113_*.jpg` and `2122_*.jpg` (closer on the largest rise).
Judged by script only (`sheets.txt`): no frame empty or black. Clearly different pixels, satellite: whole map 0.0, 0.2, 0.4 %; 16 times closer 2.0, 10.4, 2.4 %. Nobody has looked at them.

## 2. Tests for the surviving mutants (commit 1)

Four tests in `cartalith-terrain/src/country.rs`, on the rule itself, so the switch has no part in them; green before and after the switch-on. `mutants.txt`, `tools/mutants.py`: each mutant put in, the tests run, the source restored.

| Mutant of the second check | Red now |
|---|---|
| `NEAR_CELLS` 3 | `a_planets_low_ground_is_the_next_cell` (and the last one below) |
| no `FADE_CELLS` | `a_planets_wear_fades_over_cells` |
| `REBOUND_KM` 100 | `the_rise_is_a_wide_swell` |
| the belts wear; the sea wears | `a_belt_or_the_sea_takes_no_share_of_the_rise`, both. This explains them: a belt or sea cell counted as country takes a share of the rise that belongs to the land beside it |
| the loss without the belt's cut | moves nothing (0 m); left alone |

## 3. Reference values

They replace merge10's where they differ. **No world of any gate draws a belt, so no world value moves.**

| Gate | Value | Against `../refactor-r1.5-merge10-2026-12-23/` |
|---|---|---|
| GT-bench CPU | `terrain=3656d9253a701518 civ=0d494bae12c38067`, 46 towns, 67 ways | equal |
| GT-bench GPU (this PC's card) | `terrain=92263429a11864e6 civ=28e238d7b30d1603`, 45, 61 | equal |
| GT-bench planet | `terrain=a0e150a7df257a30 civ=009441c1bdcc4e8b`, 49, 73 | equal |
| GT-lod, GT-export, GT-info | `4207cf25c14503fc`; `5b3b227ee250afb5`, 12 artifacts; `6744e633f182a2f8`, 96 tiles | equal |
| GT-world | `world_lines.txt`, 1 918 lines, 274 a route | the 1 911 equal; one new line a route, the switch itself |
| GT-base | fh_r2 7 and g1 5 tests on their pins | equal |
| GT-coast | 90 digests | 90 of 90 equal: every arm holds the switch off |
| GT-switch | the four dumps are R0's plus the ten keys of `R15_FIXES` | one key more: `true` in the app, `false` in the engine; without the ten keys all four have R0's sha256 (`tools/switches.py`) |
| GT-save, io route | the three `*.io.tsv` | equal |
| GT-save, app route | the three `*.app.tsv` taken again | **moved, only `params.json`, 35 bytes longer.** With the one line `"gen.relief_reads_rock": true,` taken out, each file has exactly the old record's digest |
| GT-trace | graph 15 passed; both references, causal and not, 13 passed | equal |
| Parameters | 210 rows | 209 |

GT-coast's arms and the belt harness (`mrb_belts.rs`) hold the switch off, as they hold SW-3's: they compare forms of the belts. The check found that pin missing from the build's list.
Old projects: `an_old_save_regenerates_with_the_fixes` holds ten keys, and demands that each of them moves its world.

## 4. CPU and GPU (`gpu_pair.txt`, `tools/gpu_pair.rs`)

Seeds 2104, 2113, 2116 and 2122, 1 024 cells, switch off and on, the card on and off. **Both go the same way:** the same change at the 1st and 99th hundredth of the land within 11 and 4 m, the middle height moves by at most 1.5 % and
in the same direction. The GPU's planets are other worlds than the CPU's to begin with (its plates), so they are not equal cell by cell.

**The finished map moves more than the wear itself.** 6 or 7 single cells a map (none on seeds 2104 and 2116) stand 400 to 1 395 m higher, also with no volcano and no crater. The cause is the rivers (`outliers.txt`): with river carving off there is no such cell. On changed ground
a river takes another course, and a cell it had cut deep below its neighbours is no longer cut. 283 and 312 m are the wear's own step.

## 5. Tests

**The full suite, switch on: 7 928 passed, 0 failed,** 258 ignored, 92 binaries, doctests 1 / 0 / 2 (`par_test.py`; layering and the JS goldens inside). After it only documents and this folder were changed.

**The ignored tests, 258 in the suite.** **What ran with the switch on:** the gates of section 3, the app route of GT-save, the stage references, and the 11 that make maps with World Structure and check something about them (`tools/ignored.py`, `ignored.txt`): **10 passed, 1 failed, and
that one fails the same with the switch off:** `lava_flows::bench_census`, on the Classic map `s314159`, where the lava bench changes 4 cells in a way the test does not allow. Not C-4's; since when is not known.

**Left out, and why:**

- **22 with the switch pinned off:** `mrb_belts.rs` (3) and `gf0_geology_harness.rs` (19). The second check measured the belts with it on (`measure/belts.txt`).
- **About 160 that never make a map with World Structure,** so no belt and nothing for the switch to act on: Classic worlds, single functions, live language models, a real vault, the writers of fixtures.
- **50 that can meet the switch but check nothing about it:** they print a census or a time, or draw frames into a folder somebody must look at (`ignored.py x 0 list` names all 61; the 11 above are the others).

## 6. Seen, not changed

- `mrb_belts.rs`: the suffix `+cv` does nothing since SW-3, because the cover is on in `params::defaults` and the harness does not hold it off; every arm with the rock carries it.
- `lava_flows::bench_census` is red without C-4 too (section 5). No gate runs it.
- The build's section 10 says every terrain record of a World Structure map moves with the switch-on. There is no such record in the gates.
- The build's README says 1 to 6 % of a whole map's pixels differ clearly; on these three maps it is 0.0 to 0.4 % (a difference of more than 30 of 255 in a colour).

## 7. Not run

GT-frame, a device, timing. No person has looked at the pictures.

Tools: `on_tiles.gd`, `pics.sh`, `sheets.py` (pictures), `gpu_pair.rs/.py`, `outliers.rs/.py`, `save.sh`, `ignored.py`, `mutants.py`.
