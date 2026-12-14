# Test suite pruning study (2026-12-13)

Owner question: *"check what we can cut/prune/consolidate from tests so we can win time and spare tokens."*

Read-only study at `c63a2736`. **No test, probe, fixture or source file was changed.** Evidence, the raw tables and the
one prototype tool are in `cartalith-native/docs/evidence/test-pruning-2026-12-13/` (`run_summaries.txt` lists every run
and its command). This document is a proposal list, not a status: progress lives in `STATUS.md`.

**Read this first about the numbers.** Every timing here was taken while other agents were building, so the CPU was
95-100 % busy for the whole study (27 `rustc` processes when it started) and all wall times are inflated by contention.
Each key timing was repeated and both values are given. Where a number is a unit-second sum rather than a wall time, it
says so. Nothing here is a single point estimate except where marked.

## 1. What the suite is

| Fact | Value | How measured |
|---|---|---|
| Tests (passed + ignored) | 10 548 passed, 0 failed, 226 ignored | `cargo test --workspace --no-fail-fast`, run twice, same totals |
| Test executables | 289 = 20 lib-test + 269 integration-test binaries, plus 19 doctest runs (308 `test result:` lines) | `--message-format=json`, count of result lines |
| `cartalith-godot` | 95 integration binaries + 1 lib-test, 5 596 tests | per-binary list |
| Integration binaries by size | 43 with 0-1 tests, 128 with 2-5, 84 with 6-20, 14 with more than 20 | `#[test]` count per `tests/*.rs` |
| `#[ignore]`d | 224 tests in `.rs` files, 361 `#[ignore` tokens | `ignored_tests.tsv` |
| Shell probes and drives | 804 `_*_probe.gd` + 120 `*_drive.gd`, 298 k lines of GDScript (13.6 MB, more than the 10.1 MB shell they test) | `probe_inventory.tsv` |

## 2. Measurements

### 2.1 Run time (full `cargo test --workspace --no-fail-fast`, binaries already built)

| Run | Wall | Sum of per-binary "finished in" |
|---|---|---|
| 1 (`--report-time`) | 704 s | 676.5 s |
| 2 (repeat, `-q`) | 632 s | 605.1 s |
| Gap (doctests, cargo, process start) | 28-27 s | doctests alone: 44.5 s contended (19 rustdoc runs for **1 real doctest**, in `cartalith-assets`) |

Cargo runs the 289 binaries **one after another**. Inside a binary the tests use up to 16 threads, so a binary lasts as
long as its slowest test. Average parallelism over the run is only 5.4 (3 645 test-seconds in 676 s).

**Where the time is.** Of 10 537 timed tests, 10 073 take under 1 s and together about 160 s. The time is in a
few hundred generated-world tests:

| Slice | Tests | Test-seconds (sum, contended) | Share of 3 645 |
|---|---|---|---|
| 30 slowest tests | 30 | 1 274 | 35 % |
| 100 slowest | 100 | 2 253 | 62 % |
| 170 tests of 5 s or more | 170 | 2 766 | 76 % |
| 464 tests of 1 s or more | 464 | 3 485 | 96 % |

Slowest binaries (run 1; the full list is `binaries_run1.tsv`): `multi_gpu` 96 s (one test, hardware-bound; 175 s in
run 2), lib `cartalith_godot` 96 s, lib `cartalith_urban` 70 s, lib `cartalith_civ` 67 s, `volcano_appearance` 35 s,
lib `cartalith_engine` 35 s. **The top 5 binaries are 54 % of the sum, the top 10 are 68 %, the top 30 are 90.5 %.**
256 of 308 binaries finish in under 1 s (15 s together).

Slowest tests (full 200 in `slowest_tests_run1.tsv`): `multi_gpu::a_full_8192_generation_on_the_integrated_gpu_completes_or_falls_back` 96 s;
`civ_pipeline_tests::recovery_keeps_every_road_on_the_settlements_it_joined` 66 s; three `urban` river-town tests 56-63 s;
seven `knowledge_bridge::tests::*_on_three_seeds` 47-50 s each; `landmark::tests::*` 17 tests, 423 s together.

Groups by module (tests of 5 s or more, contended test-seconds): `landmark` 423 (17 tests), `knowledge_bridge` 396 (10),
`civ_pipeline_tests` 188 (12), `riverbank` 177 (6), `civ_military_bridge` 165 (9), `project_bridge` 159 (11),
`cartalith_engine::tests` 143 (15), `multi_gpu` 128 (5), `town_freeze` 128 (13).

### 2.2 Build vs run

| Quantity | Value |
|---|---|
| Cold `cargo test --workspace --no-run` | **766.6 s** wall (12 m 47 s), contended; 592 compile units; the same machine then ran the tests in 704 s, so a cold cycle is about 1 470 s |
| Unit-second sum | 8 960 s (workspace 7 362, dependencies 1 598); integration-test units 5 099 s over 269 binaries, lib-test units 1 380 s over 20 |
| `cartalith-godot` integration binaries | 95 units = **3 534 s of the 5 099 s (69 %)** |
| Fixed cost per binary, measured with the machine part-loaded | cold compile + link of a small `cartalith-godot` test: **4.7, 5.7, 4.8, 4.7 s** (four files) |
| The same 12 files as **one** binary | **6.7 s**, against 12 x about 5 s = about 61 s separately: **-89 %** |
| `target/` | 44 GB, of which **28.6 GB is `.pdb`** (295 exes are 1.56 GB); a debug-level trial put one crate at 751 MB (debug), 415 MB (`line-tables-only`), 333 MB (`debug = 0`) |

**The cause is not only the count of binaries.** Of the 95 `cartalith-godot` test files, **89 re-include source modules
with `#[path = "../src/....rs"] mod ...;`** (131 includes in all), because the crate is a `cdylib` and tests cannot link
it. **57 of them recompile `render.rs` (16 675 lines)** and 49 recompile `params.rs` (2 700 lines). In the contended full
build those 57 units cost **2 816 s, median 48 s each**, against 11.8 s for the six files that include nothing and 20.3 s
for the 32 that include only `params`. So one edit to `render.rs` rebuilds 57 test binaries. The 12-into-1 trial above is
this saving measured: the shared module compiles once.

### 2.3 Output volume (tokens)

| Output | Bytes | About tokens (4 B each) |
|---|---|---|
| Full green run, `--report-time` | 1 030 121 (11 085 `test` lines) | 257 k |
| Same without the time suffix | about 828 000 | about 207 k |
| `cargo test -q` | 82 030 (of it about 20 KB build warnings: 110 `warning` lines) | about 20 k |
| The 308 `test result:` lines only | 29 085 | 7 k |
| The `awk` one-liner in `SESSION_HANDOFF.md` Step 1 | about 60 | 15 |
| One `git status --short` today | 63 108 bytes, **1 033 of 1 042 lines are untracked `.uid` (908) and `.import` (125) files** | about 16 k, every time an agent runs it |
| Cold build log | 79 827 bytes, 149 `warning` lines (46 "function never used", 16 "constant never used") | about 20 k |

Symbol searches: of 451 hits for 40 randomly chosen `shell/app.gd` function names, **37 % were in probes and drives**,
not in the shell.

## 3. Proposals, ranked

Time saved is per full green cycle unless stated; tokens are per agent that would otherwise read the output. "Risk" is
the chance the change hides a real regression. **No proposal below deletes a golden-parity, §7p byte-identity, ruling-bar
or mutation-killing assertion**; each says what keeps its coverage.

### P1. Run the test binaries concurrently, longest first, and print a summary

- **Time:** wall 704 s (run 2 baseline 632 s) -> **399.8 s** (4 workers x 4 threads) -> **279.3 s** (heavy binaries get
  12 threads): **-60 % against run 1, -56 % against the faster baseline.** Measured twice, 289 of 289 result lines, 10 547
  passed, 0 failed both times. A nextest-style scheduler would reach about 230-260 s by simulation (the 3 645 test-seconds
  packed on 16 workers give a floor of 228 s, 96 s being the longest single test).
- **Tokens:** the runner prints one line plus failures only: 257 k -> under 1 k.
- **Risk:** low. No test changes. Two things to watch: tests sharing a temp path or an environment variable across
  *binaries* (none collided in two runs), and memory (31 GB machine, 11 GB free at the time). The runner exits non-zero
  when result lines differ from binaries, which is the `MISTAKES.md` "count result lines" rule built in.
- **What still protects coverage:** every test still runs; nothing is skipped. It does not run doctests (`cargo test --doc`, 44.5 s,
  1 test), so the declaring-green command stays `cargo test --workspace --no-fail-fast` until the owner chooses.
- **Prototype:** `cartalith-native/docs/evidence/test-pruning-2026-12-13/par_test.py` (stdlib Python, reads the executables from
  `cargo test --no-run --message-format=json`). Alternative with no new script: install `cargo-nextest` (not installed today;
  one process per test, so Windows start-up cost and Defender scanning of 10 k spawns need a trial).
- **Needs the owner:** which one, and whether it may replace the declaring-green command.

### P2. Generate each world once per test binary, not once per test

- **Time:** an upper estimate of **500-900 of the 3 645 test-seconds (14-25 %)**, no assertion removed. Measured
  anchor: one `knowledge_bridge` "three seeds" test is **15.4 s and 13.2 s** alone (three 512-wide worlds, about 4.5 s each);
  five more tests in that module regenerate the same three worlds from `fh_r2_baseline::generate_world`, so four of the
  five rebuilds (about 56 s of CPU) are avoidable. In `cartalith-civ`, `landmark::tests::real_world(256, 192, 24601)` is
  called **10 times** with identical arguments (grep), plus `portages_...` loops three seeds again; the module's 17 tests
  are 423 test-seconds contended. Other groups with the same shape: `civ_pipeline_tests` 188, `civ_military_bridge` 165,
  `town_freeze` 128, `riverbank` 177 (the contended sums are not all regeneration; the share was not measured).
- **How:** a `OnceLock<Mutex<HashMap<(size, seed), Arc<World>>>>` helper per module; a test that mutates the world clones it.
  `lib.rs` and `project_bridge.rs` already do this once each (`OnceLock<(WorldParams, WorldState, ...)>`).
- **Tokens:** none directly.
- **Risk:** low to medium. A shared world can hide an order dependency or let one test's mutation leak into another, which is
  why a mutating test must clone and each converted module should be run once at `--test-threads=1` and once at full threads.
- **What still protects coverage:** the same tests with the same assertions on the same seeds. The goldens and the
  "committed fixture worlds equal what the engine produces today" test still generate their own world.

### P3. Merge the `cartalith-godot` integration binaries that re-include `render.rs` / `params.rs`

- **Time (build):** measured **12 files -> 1 binary: about 61 s -> 6.7 s of compile + link (-89 %)**. Extrapolated to the 57
  files that include `render.rs`: about 285 s -> about 30 s of unit time per full rebuild (uncontended), and **a `render.rs`
  edit stops rebuilding 57 binaries**. The contended sums were 2 816 s for those 57 units; the saving there is larger
  in seconds and smaller in proportion to the contention.
- **Time (run):** none by itself, and with P1 a merged binary is one of the binaries the scheduler packs.
- **Tokens:** 57 `Running`/`running N tests` blocks become a few.
- **How:** a `tests/render_it/main.rs` (cargo auto-discovers `tests/<dir>/main.rs`; **no `Cargo.toml` edit**) that declares
  `#[path = "../../src/render.rs"] mod render;` once; each moved test file changes its two include lines to `use crate::render;`.
  The 18 files that include only `render`/`params` and have no ignored test were the trial's pool.
- **Risk:** medium. (a) A test that sets an environment variable, the working directory or a process-global now shares
  a process with 11 others (an `ExportStream`/`OnceLock` static would carry over). (b) **113 `--test <name>` citations
  in 77 files** (scope documents and the harnesses' own doc comments) name today's binaries; keep every `#[ignore]`d
  measurement harness as its own binary (they are the cited ones) and merge only the run-by-default tests. (c) A merged
  binary reports one `test result:` line, so a `result lines >= floor` check needs its floor updated (the `MISTAKES.md`
  row quotes 157, the count is now 308).
- **What still protects coverage:** all test functions keep their names under a module prefix and run in the default
  command. The `#[path]` import is the same source text, so `render.rs` is exercised exactly as before.
- **Needs the owner:** yes, because it renames the way tests are addressed (`--test it -- module::name`).
- **Not measured:** the whole-workspace uncontended build saving (the machine was never idle); the 12-file trial is the
  measured part, the rest is arithmetic on it. Also not tried: `crate-type = ["cdylib", "rlib"]`, which would let tests link
  the library instead of including sources, and which needs a `Cargo.toml` ruling.

### P4. Tiered test rule: targeted in the loop, the full suite at the gate

- **Time:** an agent changing one module today either runs everything (704 s) or something unspecified. 256 of 308
  binaries finish in under 1 s, so `cargo test -p <crate> --test <name>` or `--lib <module>::` costs a build plus
  seconds. Of the 704 s, `cartalith-godot` is 198 s, `cartalith-engine` 128 s, `cartalith-gpu` 115 s (one test),
  `cartalith-civ` 101 s, `cartalith-urban` 70 s; the 15 crates below them total about 60 s.
- **Tokens:** an agent that runs the subset reads 10-50 lines instead of 308 result blocks.
- **Risk:** low if the rule keeps the existing "declaring green needs the whole workspace" row (`SESSION_HANDOFF.md`,
  `MISTAKES.md`). The risk is an agent calling a subset green; the rule below prevents it by stating what each tier may claim.
- **Proposed rule (for `agent_rules.md`):**
  1. *While iterating:* `cargo test -p <crate> --lib <module>::` or `--test <name>`, plus the crates that depend on it
     (dependency order: `jsmath`, `noise`, `rng`, `trace`, `vault` are leaves; `terrain` <- `spatial`, `noise`, `rng`;
     `engine` <- `terrain`, `climate`, `hydrology`, `erosion`, `spatial`, `io`, `assets`, `gpu`; `civ` <- `engine`, `urban`,
     `vault`...; `godot` <- almost everything). A subset result may be reported as "subset green", never "green".
  2. *Full workspace required* to declare green, before every push, after every rebase, and in any change touching a shared
     crate (`jsmath`, `noise`, `rng`, `terrain`, `engine`, `spatial`), `params.rs` defaults, a §7p switch, a golden fixture,
     `Cargo.toml`/`Cargo.lock`, or the toolchain.
  3. `cartalith-gpu`'s `multi_gpu` (96-175 s, one hardware-bound test) belongs to the full run only.
- **What still protects coverage:** the full run at the gate is unchanged.

### P5. Cut the output an agent reads

- **Tokens, largest single item:** `git status --short` is **63 KB (about 16 k tokens) per call, 99 % noise**. Add `*.uid`
  and `*.import` to `.git/info/exclude` (local to this clone; no tracked file changes, so no ruling needed; `.gitignore`
  itself is on the never-edit list). The 224 already-tracked `.uid` files stay tracked and would still show if changed.
- **Tokens, tests:** `cargo test ... -q` is 82 KB against 1.03 MB (-92 %); `... 2>&1 | grep -E '^test result:' | awk ...` (already
  in `SESSION_HANDOFF.md`) is about 60 bytes. Put "never read a full test log, grep `FAILED|panicked|test result`" in
  `agent_rules.md`.
- **Tokens, searches:** 37 % of symbol hits in the GDScript tree are probes and drives. A `.ignore` file in `godot-project/`
  naming `_*_probe.gd`, `_*_probe.tscn` and `tools/*_drive.gd` makes the `Grep` tool skip them unless asked (`--no-ignore`).
  Owner decision, because an agent hunting for the probe that proves a bar must then ask for it explicitly.
- **Tokens, build:** 149 warnings (dead code and unused `mut`) are about 20 k tokens on every cold or touched build.
  A one-pass `cargo fix`/dead-code cleanup removes them; most are in test-only modules and harnesses.
- **Risk:** none to coverage.

### P6. `doctest = false` on the 18 crates with no doctest

- **Time:** 44.5 s contended per full run (6-7 % of 704 s) for 19 rustdoc invocations that execute **one** test (`cartalith-assets`).
  Repeat not taken (single measurement).
- **Needs the owner:** `Cargo.toml` edits need a ruling. `[lib] doctest = false` on all but `cartalith-assets`.
- **What still protects coverage:** that crate's one doctest keeps running; rustdoc executes 1 doctest and ignores 2 across the whole workspace (run 1 log).

### P7. Retire small genuine duplicates (negligible time, tidy)

- **6 canary tests** named `crate_compiles_and_tests_run` (`assert_eq!(2 + 2, 4)`, "Protects: nothing behavioural") in
  `cartalith-climate`, `-erosion`, `-hydrology`, `-noise`, `-rng`, `-spatial` `src/lib.rs`. Each crate's other tests fail
  loudly if the crate stops compiling.
- **3 bodies identical after whitespace and comments:** `golden_parity_settlement_population.rs::catchment_density_mean_is_zero_when_every_cell_in_range_is_sea`
  = `src/timeline.rs::catchment_density_mean_returns_zero_when_no_land_cell_is_in_range`;
  `...::settlement_population_is_zero_for_a_nan_norm_b_over_an_all_sea_map` = `src/timeline.rs::settlement_population_never_negative_and_nan_norm_b_is_treated_as_zero`;
  `ac2_live.rs::dechunk_rejects_garbled_bodies` = `ac4_live.rs::dechunk_rejects_garbled_bodies`. Keep the `golden_parity_*`
  copy of the first two (it is the parity file); for the third keep one and name the other in its doc.
- **Searched and found nothing worth cutting:** sweeps over many seeds (257 loops of 20 or more iterations; the longest are
  20 000 and 5 000 iterations of arithmetic that cost milliseconds, not world generations); golden fixtures (57 files,
  3.2 MB, no two identical by hash). The "three seeds" worlds are committed fixtures with distinct worlds; **reducing them
  to one seed would lose coverage and is not proposed; P2 gets the time instead.**

### P8. The 224 `#[ignore]`d measurement harnesses

- **Run time:** none (they never run in the default suite). **Compile time:** about 12 400 lines of census/harness/baseline
  modules sit in the `cartalith-godot` lib-test (6.9 % of its 179 538 lines) and 13 integration files that are 100 % ignored
  (6 342 lines, about 4.7 s each uncontended: **about 60 s of unit time**).
- **Findings** (`ignored_tests.tsv`): 120 of 224 contain no assertion (print-only); 104 assert (bars measured on demand).
  Their reasons are all "measurement, run alone in release". Eight print-only tests in seven files have not been touched since 18 October
  (`ef3_tile_erosion.rs`, `hatch_shade_diag.rs`, `nonsquare.rs`, `paint_preview_cost.rs` (2),
  `sculpt_live_l0_bench.rs`, `export_stream.rs`'s bench, one in `appearance_ab_dump.rs`): **probable dead weight, but I did not verify that each ruling that
  cites one is closed, so this is a question, not a cut.** The 104 asserting ones are the only runnable form of several rulings' bars
  (`gf0_geology_harness`, `river_gap_bars`, `lake_floor_measurement`...); do not remove them.
- **Proposal:** put the harnesses behind a `measure` cargo feature or move them to `examples/` so the default build skips
  them; keep the source. `fh_r2_baseline::generate_world` is used by the default tests (`knowledge_bridge`), so it must stay.
- **Needs the owner:** yes (feature flag / `Cargo.toml`).

### P9. Debug-info level for the test profile

- **Disk:** `target/` is dominated by `.pdb` (28.6 GB of 44 GB). A one-crate trial (`cartalith-terrain`, fresh target dirs,
  back to back) gave **751 MB (debug), 415 MB (`line-tables-only`), 333 MB (`debug = 0`)**.
- **Time:** **not established.** The three builds took 80.6 s, 116.8 s and 75.9 s on a shared CPU; the ordering is noise. I do not
  claim a link-time saving.
- **Risk:** panic backtraces lose line detail at `debug = 0`; `line-tables-only` keeps them. `Cargo.toml` is on the
  never-edit list without a ruling.

### Probes and drives (shell side; nothing here runs under `cargo test`)

The probes are **not a suite**: no runner exists, each was written as the evidence for one change, and the playtest skill
runs them one at a time under the window lock. So they cost no run time; they cost tokens (above) and repository mass.

- **Obsolete by a removed feature:** none found by the check that was possible (every `res://` path a probe names, tested for
  existence). Four probes name a deleted shell script and are **tombstone guards, not dead**: `_factionhub_probe.gd`
  (`culture_profiles_window.gd`), `_fgui1_probe.gd` (`water_anim_layer.gd`), `_perfwin_probe.gd` (`performance_window.gd`),
  `_qbplist_probe.gd` (`quick_bar_phone_list.gd`) each assert the file stays gone. Their other checks are not read here.
- **Not measured:** whether each of the 805 probes still *parses* and runs against today's shell. That needs one windowed
  Godot pass per probe on a 4.9 GB project copy; it was not attempted on a busy machine. A parse-only sweep in a scratch
  project copy is the right first step and is a lane of its own.
- **Unreferenced:** 646 of the 924 tracked probes and drives are named in no root document, tool or skill (`probe_inventory.tsv`,
  column `doc_refs_root`). By date: 465 were last touched in October, 342 in November, 115 in December, 1 in September. This
  is a candidate for archiving to `archive/`; the guard refuses writes there, so it is an owner step.
- **Near-duplicates:** the highest line overlap between any two is 0.72 of the smaller file (`_popout_roster_id_probe.gd` /
  `_popout_windows_id_probe.gd`), then `_cartocensus` / `_civilcensus` / `_worldcensus` (0.59-0.66), `_quickbar_phoneid` /
  `_quickbar_ringid`, `_htriver` / `_imriver`, and five `tools/*_drive.gd` label/title drives (0.5-0.75). **No pair is 80 % alike,
  so there is no mechanical merge.** Consolidating those families is possible and small.
- **`.uid` leftovers:** 908 untracked `.uid` files. **904 sit beside a script that exists and Godot regenerates them on the next
  scan**; deleting them gains nothing and a stale script reference can then re-resolve by path. **Four are orphans whose script
  is gone and are safe to delete:** `_civgpu_probe.gd.uid`, `_ct_probe.gd.uid`, `shell/quick_bar_phone_list.gd.uid`,
  `shell/quick_bar_phone_row.gd.uid` (`uid_orphans_script_gone.txt`). I deleted none. 125 untracked `.import` files are
  Godot's per-asset cache and are regenerated by an import pass (which also strips `project.godot` comments: `MISTAKES.md`).
  Other untracked scratch: `_wrcap_probe.gd/.tscn`, `cs0_probe.gd`, `godot-project/AGENTS.md`, `design/settlement-editor-2026-09-21/`
  (308 KB), `.claude/resume-2026-09-12/` (717 KB), `__pycache__` folders. 74 probes have a `.gd` and no `.tscn` (they are
  loaded another way); no `.tscn` lacks its script.

## 4. Ranked summary

| # | Proposal | Time per full cycle | Tokens | Risk | Coverage kept by | Ruling |
|---|---|---|---|---|---|---|
| 1 | P1 concurrent runner | **-425 s run** (704 -> 279; repeat baseline 632) | 257 k -> under 1 k | low | every test still runs; result-line count guard | Ruling KH item 1 (chosen) |
| 2 | P2 share generated worlds | **-500-900 test-s** of 3 645 (estimate; 56 s anchored in one module) | none | low-medium | same tests, same seeds, same assertions | Ruling KH item 3 (chosen), extended 2026-12-14 |
| 3 | P3 merge godot binaries | **-250 s unit time build** (arithmetic on a measured 61 -> 6.7 s); one `render.rs` edit stops rebuilding 57 binaries | 57 blocks fewer | medium | same source via `#[path]`; harnesses stay separate | Ruling KH item 4 (chosen), extended 2026-12-14 |
| 4 | P5 output cuts + P4 tier rule | agents stop running 704 s where seconds do | **16 k per `git status`**, 250 k per accidental full log, 20 k per warning dump, 37 % of probe-symbol hits | none | full run kept at the gate | Ruling KH item 2 (chosen: P4 tier rule and the P5 git exclude) |
| 5 | P6 `doctest = false` | -44 s (6 %) | none | low | the one doctest stays | not asked; open |
| 6 | P8 gate ignored harnesses | -60 s unit time build | none | low | sources kept behind a feature | not asked; open |
| 7 | P7 duplicates | negligible | negligible | low | the kept twin / `golden_parity_*` | extended 2026-12-14 (6 canaries and 2 of 3 twins removed) |
| 8 | P9 debug level | disk -56 % to -78 %; time not established | none | low | owner ruling | not asked; open |

**Where each proposal stands** is in `cartalith-native/docs/STATUS.md` ("Tooling, tests and discipline"), not here: the *Ruling* column above names only the owner's decision that chose it (`LARGE_ITEM_RULINGS.md`, Ruling KH; on 2026-12-14 the owner extended it to "the rest of the test suite", *"Check all the other tests also and follow the same trimming regime"*). In that extension P5's `.ignore` for probes and drives was added (`cartalith-native/godot-project/.ignore`), and the four orphan `.uid` files were deleted; P6, P8 and P9 remain unasked.

## 5. What I did not do, and why

- No clean-machine timing: the CPU never went below about 60 % from other work. The tables say which numbers are contended.
- No parse sweep of the 805 probes (above) and no uncontended whole-workspace link measurement.
- No nextest trial (not installed; a new tool is the owner's call).
- No test, probe, `.uid` or `Cargo.toml` change. Scratch directories (`zz_*` merge trial, three debug-level target dirs) were
  created and deleted; `C:/cw/testprune_target` (44 GB) is removed at the end of the task.
- Mutation testing was not needed: nothing proposed here changes an assertion. P2 and P3 do move code under test, so their
  implementing lane must re-run the full suite and a named mutant per moved file.

## 6. Owner decisions

1. **Runner (P1):** adopt `par_test.py` (move it to `cartalith-native/tools/`), install `cargo-nextest`, or neither? And may the
   chosen one replace `cargo test --workspace --no-fail-fast` as the declaring-green command (doctests kept as a second line)?
2. **World sharing (P2):** approve as a lane (Opus medium, one module per batch, full-suite re-run per batch)?
3. **Merging (P3):** approve merging the run-by-default `cartalith-godot` binaries into a few `tests/<name>/main.rs` binaries, keeping
   every `#[ignore]`d harness separate, and updating the 113 `--test` citations? Or first try the `rlib` crate-type?
4. **Tier rule (P4):** adopt the three-tier rule above in `agent_rules.md` (it keeps "full workspace to declare green")?
5. **Local excludes and `.ignore` (P5):** add `*.uid` / `*.import` to `.git/info/exclude` (any agent can do this once) and a
   `godot-project/.ignore` for probes and drives?
6. **`Cargo.toml` rulings:** `doctest = false` (P6), a `measure` feature for ignored harnesses (P8), a test-profile `debug` level (P9).
7. **Probes:** archive the 646 unreferenced probes and drives (owner lifts the guard), and run a parse-only sweep first? Delete
   the four orphan `.uid` files?
8. **Ignored harnesses:** are the eight print-only harnesses untouched since October closed (P8)?
