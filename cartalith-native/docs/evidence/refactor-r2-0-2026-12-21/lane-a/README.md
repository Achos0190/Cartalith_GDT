# R2-0 lane A: G0-a, G0-b, G0-c (gate harnesses), 2026-12-21

`REFACTOR_PLAN.md` §3.1, owner approval Ruling LC item 12. Worktree `C:/cw/g0a`, branch `r2-0-lane-a` from
`claude/codebase-refactor` at `a3405de2`, own target dir `C:/cw/g0a-target`, `-j 4`. Not pushed.

| Commit | Step |
|---|---|
| `a533e315` | G0-a: `crates/cartalith-godot/tests/switch_dump.rs` (GT-switch) |
| `fe30857b` | G0-b: `crates/cartalith-godot/src/world_digest.rs` (GT-world) plus two `#[cfg(test)]` shims |
| `9cde4a9f` | G0-c: the `stage-trace` feature (`cartalith-terrain`, `cartalith-engine`) and the T8 reference traces |
| `ad4d467e` | this README and the final gate run on `9cde4a9f` |
| `ff137ad9` | GT-lint and Ruling BK fixes: `switch_dump.rs` (clippy `manual_pattern_char_comparison`, same characters), doc comments in `world_digest.rs`, one doc sentence in `stage_trace.rs`. No gate value moves |

No product behaviour changed: every edit outside the new test files is `#[cfg(test)]`, a Cargo feature that is off by
default, or a macro that expands to nothing with that feature off.

## Gates on the final tree (feature off, run after every mutant)

GT-coast and GT-bench ran on `9cde4a9f`. GT-par, GT-switch and GT-world ran on both `9cde4a9f` and `ff137ad9`, with
equal results. `ff137ad9` changes only the test file `switch_dump.rs`, comments in the `#[cfg(test)]` module
`world_digest.rs`, and one doc line in the feature-gated `stage_trace.rs`, none of which the coast or bench binaries
compile. On `ff137ad9`, par_test gave `passed 7608 failed 0 ignored 235 binaries 82`, and the name list is
`final_test_names_by_binary.tsv` (7 843 names, binary hashes stripped).

All commands from `cartalith-native/` with `CARGO_TARGET_DIR=C:/cw/g0a-target`.

| Gate | Command | Result | Reference (R0) | HIT? |
|---|---|---|---|---|
| GT-par | `python -I tools/par_test.py --workers 4 --out <dir>`; names by `cargo test --workspace --no-fail-fast -- --list` | `passed 7608 failed 0 ignored 235 binaries 82`, doctests 1/0/2 (`final_gt_par.txt`). Names: 7 840 to 7 843, **0 removed**, 3 added (`switch_dump`, `world_digest::world_digest`, `world_digest::world_digest_flip_isolation`) | 7608 / 0 / 232 / 81 | **HIT** (additions only: +3 ignored tests, +1 binary) |
| GT-coast | `COAST_ARMS="b1;c9;w1;k1;f1;c0" COAST_WORLDS="region800,region3200,world40k" cargo test --release -p cartalith-godot --test coast_detail -- --ignored --nocapture --test-threads 1`; compared by `gt_coast_cmp.sh` | 90 of 90 (world, seed, arm, land share, digest) tuples identical (`final_gt_coast.txt`); no `STAGE_TRACE` line printed | `baseline/3_coast_run1.log` | **HIT** |
| GT-bench (digest) | `SNAP_REPS=5 cargo test --release -p cartalith-godot --lib device_stage_bench -- --ignored --nocapture --test-threads 1` | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60` | the same | **HIT** |
| GT-bench (timing, reported not gated) | same run | terrain total median 4414.1 [4408.8..4440.9] ms, TOTAL median 6665.9 [6642.4..6717.6] ms, n=5 (`final_gt_bench.txt`) | pooled 4423.2 [4408.8..4447.3], 6700.2 [6672.5..6754.9] | within R0's range |
| GT-switch | `cargo test -p cartalith-godot --test switch_dump -- --ignored --nocapture --test-threads 1`; `gt_switch_hashes.sh` | A `99490df0…`, E `5ec467e2…`, N `6e52791f…`, K `99df3498…` (`final_gt_switch.sha256`) | `baseline/6_dump_sha256.txt` | **HIT** |
| GT-lint (plan §2; not in this lane's brief) | `cargo clippy -p cartalith-godot -p cartalith-terrain -p cartalith-engine --all-targets -- --cap-lints warn`, grepped for the new files and the shims' lines; `cargo clippy -p cartalith-engine --lib` with and without `stage-trace` | after `ff137ad9`: no diagnostic in `world_digest.rs`, `switch_dump.rs`, `stage_trace.rs` or the two shims; `cartalith-engine` 16 warnings with the feature on and 16 off. The full workspace count against `7_clippy_capped.json` was **not run** | 991 unique | HIT for the files this lane added; workspace total NOT RUN |
| GT-world (new; this is the canonical command: without `--exact` the filter also runs the flip test) | `cargo test --release -p cartalith-godot --lib world_digest::world_digest -- --exact --ignored --nocapture --test-threads 1` | 420 lines, sha256 `db6c5cb1…`, equal to the two G0-b runs (`final_gt_world.sha256`, `gt_world_runs.sha256`) | none yet (G0-k records it) | stable |

## G0-a: switch dump

The R0 scratch test `baseline/switch_dump_test.rs.txt`, byte for byte, plus one header paragraph naming the gate.
Each dump is `grep -o 'DUMPA|.*' | sed 's/^DUMPA|//'` with LF line ends (`gt_switch_hashes.sh`; `grep -o` because
libtest prints the first line after `test switch_dump ... `). Run 1 (`gt_switch_run1.*`) and the final run both give
R0's four sha256.

## G0-b: per-field world digest by four routes

**Location deviates from the plan.** `cartalith-godot` is `cdylib` only, so a `tests/` file cannot link it, and
`CivData`, `KeptCiv`, `compute_civilisation`, `civ_merge` and `civ_from_project` are crate-private. The harness is a
`#[cfg(test)]` module of the library, like `device_stage_bench`, so the GT-world command is `--lib world_digest`, not
`--test world_digest` (plan §2 should be read with that change). Files touched besides the new module: `lib.rs` (the
`mod` line), `project_bridge.rs` (`save_and_reopen_for_tests`, `ReopenedForTests`) and `erode_bridge.rs`
(`erode_with_recompute_for_tests`), all `#[cfg(test)]` and calling the real functions.

**World:** GT-bench's recipe: `params::defaults()` through `with_call_args`, seed 12345, 800 km, 2048 x 1311,
`use_gpu` off. Not applied: `resolve_peak` (GT-bench does not apply it either). `world_structure` is off in
`params::defaults()`, so belts are not on this route (GT-coast and the G0-c traces cover them). The run prints
`BENCHCHECK`, GT-bench's own digest recomputed from the fresh route: `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235`,
R0's value, so the fresh route is the gated world.

**Lines:** `params`, 35 `ws.*` lines (every `WorldState` field; the channel record and the geology column by their
own fields) and 24 `civ.*` lines (every `CivData` field, §4.2's list), 60 per route. `WorldState`, `CivData`,
`ChannelResult`, `GeologyColumn` and `SettlementExplanation` are destructured with no `..`, so a new field stops the
file compiling. Hash containers (`village_tids`, `place_extras`) are sorted by key first.

**Routes** (`gt_world_run1_summary.txt`): `fresh`; `open` (archive geology `complete`, no warning); `keep`
(`civ_merge(Downstream)`); `ops.erode` (2 684 629 cells changed, hydrology and climate re-run), `ops.sculpt` (1 stamp,
36 tiles), `ops.sea` (+0.005), `ops.recompute` (hydrology and climate re-run). Against `fresh`, `open` differs only in
`civ.explanations`, `civ.names_tracked` and `params`, and `keep` in nothing; these route differences are recorded, not
gated. Causes, read at the symbols: `civ_from_project` sets `explanations: Vec::new()` deliberately (its comment: a
diagnostic over rasters the archive does not store); `names_tracked` is read back from the name-styles document,
which `project_save_with_documents` writes from `WorldGen::name_styles` and the shim does not (it is `true` from
`compute_civilisation`); `open|params` digests the table `apply_saved_state` restores over `params::defaults()`,
which keeps that function's zero `gw`, `gh` and seed (they are save parameters, not `PARAMS` rows), while the other
routes digest the call-argument table. **Not reached** (Godot `#[func]` bodies): undo and ledger pushes, the paint clear under a sculpt, bake locks,
`load_save`'s resets, `install_reopened_world`, `civ_tools_for_reopen` (so the save's civ name stream is written
absent), the name-styles document, every non-civ save document.

**Gate proof:**
- Stable: two separate processes gave identical output, 420 lines, sha256 `db6c5cb1…`.
- Isolation, in-tree (`world_digest_flip_isolation`, `gt_world_flip_isolation.txt`): on a 384-wide app world, 55 of
  58 fields were flipped one at a time. Each flip changed exactly its own line and nothing else, and undoing it
  restored every line. Not flipped, because they are empty on that world: `ws.channels.slope` (released after
  generation by design), `civ.timeline`, `civ.belief`.
- Source mutant (`gt_world_mutant.py`: exact literal, occurs once, binary mode, restored in `finally`, file hash
  re-checked): the lowest bit of `rainfall[0]` was flipped just before the fresh route's digest. In the fresh route
  exactly `ws.rainfall` changed. `open` and `keep` reuse that world, so their `ws.rainfall` changed too; the `ops.*`
  routes re-run climate and are unchanged (`gt_world_mutant_diff.txt`).
- Latent order risk: `civ.timeline` and `civ.belief` are empty on this world, so the two-process run never digested
  their `Debug` text. The direct fields of every `Debug`-digested record type (`TimelineSnapshot`,
  `SettlementReligionState`, `Province`, `Continent`, `TradeBalance`, `SeaRoute`, `RoadEdge`, `NamedSettlement`,
  `Way`, `ReligionDef`, `PlaceExtras`, `FactionEntry`, `PlacedEdifice`, `SuitExplanation`, `SettlementPlacement`) hold
  no `HashMap`/`HashSet` (grep of each struct body). Nested types were not opened.
- Two earlier runs of the isolation test went red on harness flips that were not involutions (`ws.geology.painted`'s
  undo, and `civ.religions`, where `from_saved` floors the id counter). Both were fixed in the test before commit.

## G0-c: stage trace

`cartalith_terrain::stage_trace!` (`cartalith-terrain/src/lib.rs`, printer in `stage_trace.rs`) prints
`STAGE_TRACE|<fn>|<stage>|name=value|...`. Grids and records print FNV-1a 64 over their length then each element's
bits; scalars print themselves, with floats as bits; `None` prints `none`.

**Zero cost when off:** the macro's off definition is `($($t:tt)*) => {}`, so its arguments are never compiled, and
the printer module exists only under the feature. The engine's `stage-trace = ["cartalith-terrain/stage-trace"]`; no
manifest enables it by default. Feature off: every gate above HIT; `cargo check -p cartalith-engine` shows the same
pre-existing warnings (gpu 2, terrain 1, engine 3); the 90-world coast run printed no trace line.

**Stages:** 44 lines per generation. `tectonic_substrate` S4a-S4k (11) and `generate_terrain_inner` S1-S25 with
S19a-S19h and an S19 block summary (33). Ids are from `refactor-r0-2026-12-21/pipeline_dataflow.md`, which ends at S25.
**Mismatch:** the plan's T8-a row says "S1 to S27"; this lane's brief says S1-S25. A conditional stage prints its line
whether or not it ran (with `ran=` where the condition is readable there). S22 and S24 print after their block; whether
they ran is S6's `orogen_belt` and S12's `land_at_remap`. The insertion script is `stage_trace_insert.py`, which uses
exact anchors, each asserted to occur once.

**Feature on, digests still R0's:**
- `-p cartalith-godot --features cartalith-engine/stage-trace` (cargo accepts the dependency-feature form) on
  `device_stage_bench` (`SNAP_REPS=1 SNAP_WARM=0`) gave `DIGEST terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235
  settlements=43 ways=60`, R0's value.
- On `coast_detail` (all 6 arms x 3 worlds x 5 seeds), 90 of 90 digests were identical to R0's, with 44 trace lines
  for every world (3 960).
- 30 of the 90 worlds drew the causal envelope and all 90 drew an orogeny field, so the belt branch is in the trace.
- `cargo test -p cartalith-terrain --features stage-trace --lib stage_trace`: 1 passed. Its empty-grid literal was
  computed independently in Python from the published FNV constants.

**T8 reference (GT-trace "before"):**
- `stage_trace_bench.txt`: the GT-bench world, with its CONFIG and DIGEST lines.
- `stage_trace_coast.txt`: the 90 GT-coast worlds in run order. Each world's 44 lines are followed by its `COAST`
  line, which names it.

Stability: a second traced bench process (`stage_trace_bench_run2.txt`) is line-identical. In the coast file, the
`world40k` `b1` and `w1` blocks are line-identical for all 5 seeds, the identity GT-coast's own table shows.

**For T8:** the causal-belt sub-steps inside S4k (ground, join, level, structure, rise, beds) are one trace line, so
an error there shows only through S4k's and S6's field digests.

## Hashes and line ends

Every hash here is of LF text. The checkout has `core.autocrlf` true, so a committed text file hashes differently
until `tr -d '\r'` is applied, as with R0's `6_dump_*` files.

## Not done here, for the coordinator

- `STATUS.md` and `OUTSTANDING_WORK.md` were not edited: three R2-0 lanes run at once, and these files are
  main-loop-owned. A proposed `STATUS.md` line is in the lane report.
- G0-k should record GT-world's output as the "before" (this run's `db6c5cb1…` is on the R0 world, because nothing
  moved).
