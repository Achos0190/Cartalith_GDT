# T7-a: independent check (2026-12-28)

**PASS.** `r2-t7a` at `4d4945b0b` against `6b98b6683`. No change of behaviour or public surface found. Nothing was mended.

## What was checked, by other means than the builder's

| What | How | Result |
|---|---|---|
| The planner's text | parent `lib.rs` lines 11456 to 20840 against `journey.rs` at `aad5a4db1`, line by line, comments and attributes included | 9,385 lines, the only differences the seven `pub(crate)` |
| The tests' text | the parent's block, one indentation level off, against `tests.rs` | 10,707 lines equal. The 16 lines left at column 0 are inside two multi-line strings; a tokenizer found no other string whose leading spaces the dedent reaches. One line is new: `use cartalith_jsmath::js_fixed;` (the parent's import was inside the planner block) |
| Public surface | rustdoc JSON of `cartalith-civ`, parent and head (`RUSTC_BOOTSTRAP=1 cargo rustdoc -p cartalith-civ --lib -- -Z unstable-options --output-format json`): paths, signatures, fields, variants, methods, trait impls, attributes | 5,604 entries each, none lost or new. Two signatures print `Way` and `RoadEdge` as `crate::Way`, `crate::RoadEdge` |
| All targets | `cargo check --workspace --all-targets`, `cargo test --workspace --no-run` | exit 0 |
| `move_check` | the three commits with their lists | GREEN, output equal to the committed files; the list lines read at the symbols hold |
| GT-bench, GT-world, GT-base, GT-lint | run again, `tools/rr_gates.py`, clean tree at `4d4945b0b` | equal to RR-1's records |
| GT-par | their logs say `commit=90c832c8e dirty=0`; the commit after changes documents only. Names and ignored names against the record | 7,971 and 259, equal |
| The prose of `90c832c8e` | each symbol it places in a file | true. The removed banner was history that no longer held |
| The printed text in `_jpunits_probe.gd` | it goes into an `OK` check line (`known_hit`) | neither `run_probe.py` nor `frame_gate.py` names that probe |

## Mutants

On copies of the move commits (dangling commit objects), with the builder's lists:

| Mutant | `move_check` |
|---|---|
| one `///` line lost from a moved item | red |
| `pub use journey::*` to `pub(crate) use` | red |
| four spaces added inside a multi-line string of a test | red |
| `#[test]` lost from a moved test | red |
| one `//` line lost from moved code | **green** (a `note comment line gone`) |
| a private planner const made `pub` | **green** (a `note wider`) |
| `mod journey;` to `pub mod journey;` (908 new public paths) | **green, with no note** |

In the worktree, then restored: `f64::hypot` for `js_hypot` in `journey.rs` turns `std_maths_ban` red and names the file, so the
source scan followed the move. The rustdoc comparison is red on the `pub mod` mutant.

## To repeat this way of proving on the next step

`move_check` proves the items' tokens, not the edges. Add: (1) read every `wider` and `comment line gone` note, or make them need a
list line; (2) compare the public surface by rustdoc JSON, which matters more when items cross crates (T1 to T3). The P-1 README's
table of blind spots names lost `//` comments but not the two visibility cases.

## Left, small

- By `REFACTOR_PLAN.md` §2 the window gates (GT-frame, GT-func, GT-save's app route) are asked for because `cartalith-godot` and the
  shell are touched. Not run by either; the changes there are comments and one probe string, so this is the coordinator's to waive.
- `golden_parity_sea_routes.rs` line 14 is untrue, as the README says.
- README: the `js_fixed` line is not mentioned, and `move-3.list` has one reason for the whole list, not one a line.
- No other local branch with commits past `6b98b6683` edits civ's `lib.rs`. Uncommitted edits in other worktrees were not looked at.
