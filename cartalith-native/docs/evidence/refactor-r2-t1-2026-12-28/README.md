# R2 step T1 with T1-b: the parameter table goes to the engine (2026-12-28)

Branch `r2-t1` from `6b98b6683`, worktree `C:/cw/t8`. No value moved. Three commits, each of which can be taken back alone, last first.

| Commit | What | List |
|---|---|---|
| T1 | `git mv cartalith-godot/src/params.rs cartalith-engine/src/params.rs` (3026 lines; 17 times `cartalith_engine::` became `crate::`), the nine programs that included it, and what a test needs to stay green | [`t1.list`](t1.list) |
| T1-b | `with_call_args` and `reference_grid_h` (29 lines with their comments) from `lib.rs` into it, now `pub` | [`t1b.list`](t1b.list) |
| prose | comments and documents that named the old place; `layering.rs`'s empty allowance `GATE_HARNESS_TESTS` goes; `rr_gates.py names` reads `records/names.list`; `clippy_list.tsv` | [`prose.list`](prose.list) |

`move_check commits <parent> <commit> --list <list>` is GREEN for each; every line of a list has its reason.

## Proof, on the last of the three commits

Through `tools/rr_gates.py`, against `refactor-rr-2026-12-28/records/`:

| Gate | Result |
|---|---|
| `par`, `gold` | 7712 passed, 0 failed, 259 ignored, 61 programs: the record |
| `names` | the record's 7845 names, 7971 with copies, 80 programs, and 259 ignored; one test renamed |
| `coast` | the 90 digests |
| `bench`, `switch`, `world` | the record |
| `save`, `save-app` | the record |
| `export`, `info`, `lod` | the record |
| `layer`, `deny`, `android` | pass |
| `lint` | 1049 findings, one fewer than the list and none new: `is_new_world_rule` was unused in a program that compiled the file for itself. List written anew. Clippy as configured ends with 0 |
| `func`, `has` | the record |

`shell/app.gd`, `engine_bridge.gd` and `world_workspace.gd` (comments only) parse.

**The proof is awake.** `p.lake_balance = true` changed to `false` in the moved table:
`move_check` is red (`edited ...params.rs::defaults 2 differences`, where the list allows one and names its text), and `rr_gates.py switch` is
red (2 lines gone, 2 new, `WorldParams.lake_balance`). Restored.

**The renamed test:** `path_includes_are_the_known_18` is `path_includes_are_the_known_ones`; its name held the count, which T1 changed to 13.

## Not as the plan said

- **Nine programs included the file, not twelve:** the test consolidation of the same day had joined some.
- **`stage_graph.rs::the_tail_switch_is_read_once` went red**, which no document named: it reads every source file of the engine for `causal_tail`,
  and the table names it as data. T1 left that one file out; the check found the hole (a helper in the table that hands the switch to a stage), so
  the test now pins the table's six lines too (`TABLE_LINES`). See "Mended after the check".
- **`rules_question.rs` stays.** A comment in `layering.rs` promised that it would move with T1; it holds a `#[godot_api]` block. The comment is mended.

## Mended after the check (`check.md`)

- **`the_tail_switch_is_read_once`** pins the table's own lines and skips no file. Mutants, each red: `late_order(p) -> p.causal_tail` in `params.rs`,
  called from `stages/carve.rs::light_block` (the check's); `p.causal_tail` in a stage; `params::get(p, "gen.causal_tail")` in a stage.
- **T9's skip:** see that step's README. Mutant: `"IntegratedGPU"` in the 8192 test, red on this machine; the same in the pin, red.
- **The 43 places in prose** that gave the table to `cartalith-godot`, and two bare file names in `params.rs`.
- **Two guards that were missing before T1 too**, in `cartalith-godot/tests/params_mapping.rs`: `reference_grid_h_keeps_at_least_four_rows` (mutant: the
  floor 4 to 3, red) and `with_call_args_refuses_a_width_below_zero` (mutant: `width_km > 0.0` to `!= 0.0`, red).
- **The two plan rules** (`REFACTOR_PLAN.md`): an `include_str!` stops the build; a second rename edits the standing line.

## On the merged tree (T7-a, T1, T1-b, T9, the mend and the surface gate)

`570e55720` is the mend, `89af785bc` the merge of T7-a, `0f9e8ab5d` the merge of the surface gate. Compared with RR-1's records:

| Gate | Result |
|---|---|
| `move_check`, with its three new needs | the five lists here and in the T9 folder, T7-a's three and `mend.list`: 9 of 9 GREEN |
| `par` | 7,715 passed (RR-1's 7,712 and the three new tests), 0 failed, 259 ignored, 62 programs |
| `names`, `layer`, `lint`, `world`, `switch`, `bench` | OK |
| `surface`, parent `6b98b6683`, `surface.list` | OK: 21,832 lines to 21,899, all of them under `cartalith_engine::params` |
| `func`, `has`, `save-app` (owed for T7-a too) | OK, on the debug library of this tree and a copy of the project |
| Parse check: `shell/app.gd` and T7-a's three `.gd` files | no error |

The `mod`, `wider` and `comment-gone` lines that the surface lane wrote into `t1.list`, `t1b.list`, `prose.list` and `t9.list`, and `surface.list`, were
read against the commits: each reason is true. **Not run: GT-frame**, which needs RR-2's reference.
