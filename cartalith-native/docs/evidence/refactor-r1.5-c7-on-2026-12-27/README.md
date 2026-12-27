# C-7's switch-on: the young volcanoes stand on what the ice left (`volc.young_after_ice`), 2026-12-27

**Prepared, not live. This branch stays unmerged and unpushed until the owner has seen the pictures and says yes. The ruling is pending the owner; where a document needs its number it says so.**
Branch `r1.5-c7-on`, worktree `C:/cw/c5`, cut from `r1.5-c7` (`bc2d343d0`, switch off) with `claude/codebase-refactor` (`ab42eee4d`) merged in (`e59c71c99`), then one commit with the switch, the records, the documents and this folder.

## 1. For the owner

**What changes:** a cinder cone, stratovolcano or shield volcano younger than 10 000 years stands whole on the land the ice left, instead of being ground down by ice that melted before it was born. On every new map of the app that has one.
**What to look at** (`../refactor-r1.5-c7-fix2-2026-12-27/sheets/`, off beside on): `9701_sat.jpg` and `9701_nat.jpg` are the worst case, the others the usual ones. It is a quiet change: at most 0.2 % of a whole map differs clearly, up to 6 % close to such a volcano.
What it does well and badly is in sections 1 to 3 of `../refactor-r1.5-c7-fix2-2026-12-27/README.md`. Nothing new was found here.

**On:** merge this branch; section 7 says what is left. **Off:** merge `r1.5-c7` instead; the switch stays in the code, off.

## 2. An old project (`old_save.txt`; `tools/old_save.gd`, `.sh`, `.py`)

Two projects from before the switch: a new map of 1 024 cells, 350 km under strong ice (seed 9601), made and saved with the library of before C-7, and the test project of 2026-12-21.

| | Seed 9601 | Test project of 2026-12-21 |
|---|---|---|
| **Opened and saved again** | 40 of 41 files in the project equal to the byte; the settings gain one line, the switch, on | 50 of 51 equal; the settings gain the eleven switches since its day |
| Generated again, switch off | **the same land to the bit**, so the comparison is clean | 99.7 % of the cells differ: the other ten switches, and the fixes since that have none |
| **Generated again, switch on** | 5.7 % of the cells move by over 1 m, 1.8 % by over 10 m, 0.3 % by over 100 m, at most 1 609 m; 16 > 17 towns; the sea level stands | switch on against off: 6.1 %, 0.4 %, 0.2 %, at most 1 699 m; 10 > 11 towns |

**So opening a project never changes its land; generating it again does, without asking, as for the ten switches before it.** 40 % of the cells of 9601 differ at all, most of them by less than 1 m.

## 3. Reference values, old > new

**Every value that moved, moved because of C-7.** Two proofs. The merged tree with the switch off gives C-4's values in every gate (GT-coast was stopped there after 42 of 90, all equal). And `census.txt`: of the 15 worlds the gates read, the 11 with a volcano under
10 000 years moved and the 4 without one stand to the bit (`tools/census.rs`, `census.py`).

| Gate | Before (C-4) | With C-7 on |
|---|---|---|
| GT-bench CPU | `terrain=3656d9253a701518 civ=0d494bae12c38067`, 46 towns, 67 ways | `terrain=14dcc0aee843d283 civ=45f30fd714504dc8`, 46, 67 |
| GT-bench GPU (this PC's card) | `terrain=92263429a11864e6 civ=28e238d7b30d1603`, 45, 61 | `terrain=fa89a9136fcc1ab4 civ=babf422fb7e0c631`, 45, 61 |
| GT-bench planet | `terrain=a0e150a7df257a30 civ=009441c1bdcc4e8b`, 49, 73 | `terrain=0365cfb0ff33d1c1 civ=bc358b9650623306`, 49, 73 |
| GT-lod | `4207cf25c14503fc` | `47646743df22f7b0` |
| GT-export | `5b3b227ee250afb5`, 12 artifacts | **equal**: its world has no young volcano |
| GT-info | `6744e633f182a2f8`, 96 tiles | **equal**: the same world |
| GT-world | 1 918 lines, 274 a route | 1 925, 275 a route (`world_lines.txt`): 7 new lines, the switch; 172 of the 1 918 moved: the height, and the climate, rivers, borders of rock and towns read from it. Rock, plates, age and the volcano marks stand |
| GT-base, `fh_r2` | 7 tests | 7, with 14 of 20 worlds pinned anew: relations 12, belief 14, town plans 8, roster 0 |
| GT-base, `g1` | 5 tests | 5, with 14 of 20 worlds pinned anew: manpower 14, governments 0; the six sweep hashes; standing verdicts 141 / 10 / 139 > 146 / 9 / 135 (industrial 247 / 2 / 41 > 252 / 1 / 37, its levy 288 / 2 / 0 > 289 / 1 / 0); E over 1 on 109 > 115; capped armies 9 > 11. Every army is still ordered, 290 of 290 |
| The assistant's three test worlds (`cartalith-knowledge`, `knowledge_eval_*.json`) | seeds 71077345, 24601, 9137 | **taken again** with their own writer (`regenerate_knowledge_fixtures`), as at SW-1 and SW-2: trade, rivers, relations, provinces and the questions made from them; 71077345 has 46 towns (48). With the switch off the old ones hold |
| GT-coast | 90 digests | 90 of 90 equal: every arm holds the switch off |
| GT-switch | R0's four dumps plus ten keys | plus eleven; without them all four have R0's sha256. `true` in the app, `false` in the engine |
| GT-save, io route | three `*.io.tsv` | equal |
| GT-save, app route | `params.json` 8 314, 8 384, 8 385 bytes | 8 348, 8 418, 8 419: `*.app.tsv` taken again. **With the one line `"volc.young_after_ice": true,` taken out each has exactly the old digest;** every other member equal |
| GT-trace | graph 15, references 5 passed | equal: the recorded worlds hold the switch off. K7 to K10 print no rows of their own, so nothing had to be recorded again |
| GT-layer | `param_catalogue.rs` 443, `params.rs` 2 979 | 444, 2 988; the two files of GT-base's pins grew by their notes, 1 399 > 1 402 and 1 329 > 1 336 |
| Parameters | 210 rows | 211 |

`stage_graph.rs`: `OPEN_STEPS` is empty, so no stage reads ground that a later one changes under it. `coast_detail.rs`, `mrb_belts.rs` and `gf0_geology_harness.rs` hold the switch off, as they hold C-4's: they compare forms of coasts, belts and rock.

## 4. Tests

**The full suite, switch on: 7 968 passed, 0 failed,** 259 ignored, 92 binaries, doctests 1 / 0 / 2 (`par_test.py`, 223 s; layering and the JS goldens inside). After it only documents and this folder were changed.
It ran twice: the first run had 3 red tests, which is how the assistant's three worlds and two line counts of `layering.rs` came to light. Neither stood on the switch-on list of `../refactor-r1.5-c7-2026-12-26/README.md`, section 8.

**The entries of the switch-on are held by tests** (`mutants.txt`, `tools/mutants.py`): app default off, out of `R15_FIXES`, offered, out of `EXCLUDED`, a setter that writes nothing. All five red. Clippy: nothing on a new line.

**The ignored tests, 259 in the suite.** Ran with the switch on: the gates of section 3 and ten of the eleven that make worlds of the app and check something about them (`ignored.txt`, with C-4's `ignored.py`): 10 passed, `lava_flows::bench_census` among them, which was red at C-4's
switch-on and was mended on the working branch since. Left out: `c6b_crater_census` (17 minutes, about craters), and those C-4's list names as pinned, printing only or without a map.

## 5. Seen on the way

- **GT-export and GT-info cannot see C-7, nor any later change to young volcanoes:** their one world has none. GT-lod and GT-bench do. A second world for them is a line for RR-2, not done here.

## 6. Not run

GT-frame, GT-func and GT-has (no shell file and no `#[func]` changed), GT-time and any timing (other lanes were at work; the build's 0.4 to 3.5 % stands), a device. No person has looked at the pictures.

## 7. What the merge still has to do

1. Put the ruling's number where these say "ruling pending the owner": `DECISIONS.md` section 7p, `CAUSAL_ORDER_DESIGN.md` 3.3, `GENERATION_PARAMETERS.md`, `REFACTOR_PLAN.md` (three places), `STATUS.md` (three places), `cartalith-engine/src/lib.rs`, `cartalith-godot/src/params.rs` and `fh_r2_baseline.rs`; and record the ruling in `LARGE_ITEM_RULINGS.md`, which is untouched. The documents say "on since 2026-12-27": put the day of the yes there if it is another one.
2. Close the row in `OUTSTANDING_WORK.md` ("The one world change left") and take the "when merged" words out of the entry of 2026-12-27 in `archive/OUTSTANDING_DONE_LOG.md`; drop the two branch rows in `STATUS.md`.
3. If the working branch has moved since `ab42eee4d`, run the suite and GT-bench once more on the merged tree.

Tools of its own: `tools/old_save.*`, `tools/census.*`, `tools/repin.py` (writes the pins of GT-base from the two logs). The gates, the save route and the switch dump ran with `build.sh`, `gates.sh`, `save.sh` and `switches.py` of `../refactor-r1.5-c7-fix-2026-12-27/tools/`.
