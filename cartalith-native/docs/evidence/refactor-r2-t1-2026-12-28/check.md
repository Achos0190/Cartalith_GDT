# Independent check of R2 steps T1, T1-b and T9 (2026-12-28)

On `0bd853951`, parent `6b98b6683`. Nothing mended.

**T1 PASS. T1-b PASS. T9 PASS.** No value or behaviour moved. Findings 1-3 should be mended before the merge.

## To mend

1. **T1 weakened `stage_graph.rs::the_tail_switch_is_read_once`.** It skips all of `params.rs`. Mutant: a `late_order(p) -> p.causal_tail` there, called
   from `stages/carve.rs::light_block`: **green**. The same read written in the stage itself: red (control). Before T1 the engine could not call the
   table. Pin the table's lines, as the test pins `lib.rs`'s, instead of skipping the file.
2. **T9's skip is silent.** Mutant: `"IntegratedGpu"` to `"IntegratedGPU"`: `ok` in 0.97 s, and `skipped` is nowhere in the output (the harness captures
   it; only `--nocapture` shows it). The line would also say the machine has no such card, which is false. A test in `cartalith-gpu`, which may name
   `wgpu`, that pins `format!("{:?}", DeviceType::IntegratedGpu)` closes it.
3. **T1's prose mend is incomplete.** 43 places still give the table to `cartalith-godot`, mostly in the form ``(`cartalith-godot`'s `params::defaults`)``:
   29 in `cartalith-engine/src/lib.rs`, 7 in `engine_it`, one each in civ's `urban_adapter.rs` and `gf6_identity_hashes.rs`, `cartalith-climate` and
   `cartalith-io` `src/lib.rs`, `GENERATION_PARAMETERS.md`, two in `PROGRAM_OUTLINE.md`. In `params.rs`, `tests/params_mapping.rs` (line 136) and the
   bare `lib.rs` of the `#[func]` comments now read as the engine's.
4. `REFACTOR_PLAN.md`, the two new rules. "They compile either way" is false for `include_str!`: a moved file stops the build. "Adds its lines" is not
   enough for a second rename or move of the same test: the standing line has to be edited; an added one is red (`stale list entry`, run).

## What was tried

- **Text:** own `diff` of `params.rs` (only `cartalith_engine::` to `crate::`, the module doc, the two helpers), the helpers (only `pub` and one doc link),
  the three moved gpu files and the 8192 test (paths in prose, the printed-name comparison, the lock gone). Every non-comment line changed elsewhere is the
  move. No `crate::`, `super::`, glob, `env!`, `module_path!`, log target or `include_str!` was in the old file. `mod params` was private in a cdylib, so
  `cartalith-godot` shows no less. `cargo check --all-targets` of gpu, engine and civ alone: green.
- **`move_check`:** all five lists GREEN. Own edits made as loose commits: two `PARAMS` rows swapped, one set closure `v != 0.0` to `v > 0.0`, the helper's
  floor 4 to 3: each NOT GREEN.
- **Names gate**, on edited copies of the record and of today's list: the 8192 test lost, its program not built, another test lost, renamed without a line,
  renamed again, moved without a line, now ignored, `names.list` empty: each red. A different test taking the declared move's place is green, as
  `testprogram` is a count; that test still runs. The new program-name reading merges no two of today's 61 names. Without the `(`: `v15` red.
- **`layering.rs`:** dropped are the stale-allowance half and the gate-harness exemption; the seen-dev-edge assertion now names civ to gpu. Nothing lost.
- **Gates run again:** `layer`, `names`, `switch`, `save`, `lint`, `bench`: 6 of 6. Full suite not run: nothing gave a reason.

## Logs

The builder's gate runs match the claims, with two notes. T1's (`g1`-`g3`) ran on `71a37bd7d`, `b16a5685a` before its amend: the code differs by one
line of `clippy_list.tsv`, `lint` is red there and green first on the T9 tree (`h1`). T9's `h1` started before `d054c4fdd`, which touches only
`tools/move_check`; `names` ran again after it. No log shows `f7815bcd6`, `ed405adc7` or `ea87dbfbb` tested on its own.

## Older than this step

`reference_grid_h`'s floor (4 to 3) and `with_call_args`'s `width_km > 0.0` (to `!= 0.0`) both stay green under the `cartalith-godot` library tests named
for them (one test runs).
