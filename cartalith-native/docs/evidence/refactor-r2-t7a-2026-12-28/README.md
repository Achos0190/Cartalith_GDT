# T7-a: `cartalith-civ/src/lib.rs` split (2026-12-28)

The first step of R2 (`REFACTOR_PLAN.md`, row T7). Branch `r2-t7a` from `6b98b6683`, worktree `C:/cw/pile`. No behaviour changes.

| Commit | What | `move_check` |
|---|---|---|
| `f87bf5df1` | `mod tests` to `src/tests.rs`, one level of indentation less | green, 7 list lines (`move-1.list`, the rehearsal's): 350 items moved, 0 edited |
| `aad5a4db1` | the journey planner, `jp_fatigue` to `jp_auto_stage_picks`, to `src/journey.rs` | green, 6 lines (`move-2.list`): 315 items moved, 0 edited, 7 wider |
| `90c832c8e` | comments the moves made untrue, and one probe's printed text | green, 12 lines (`move-3.list`): no item's tokens differ |

Each list line has its reason in the list. Beside the tool, a comparison of the text itself, comments included: each new file holds one
unbroken run of the parent's lines (10,709 and 9,385), but for indentation and the seven `pub(crate)`.

| Lines | before | after |
|---|---|---|
| `src/lib.rs` | 31,556 | 11,465 |
| `src/tests.rs` | | 10,710 |
| `src/journey.rs` | | 9,385 |

**Choices.** `mod journey;` is private and the root has `pub use journey::*;`, so each planner item has one public path, the old one. The
planner names what it takes from the root (the crate's other modules do too) instead of `use super::*`, so the list has no
`glob cartalith-civ::journey super` as the rehearsal had, and one line for rayon's glob, which the planner does not use. Seven private names are `pub(crate)` now,
those that `river_stretch.rs` or the unit tests read: three `JP_COST_*`, `JP_COLUMN_FLOOR`, and `cell_km`, `river_inputs` and `wrap_dx` of `JpWorld`.

**Gates**, run once on `90c832c8e` against RR-1's records (`gates.txt`); the commit after it changes documents only.

| Gate | Result |
|---|---|
| GT-par, GT-gold (one run, the same command) | 7,712 passed, 0 failed, 259 ignored, 61 programs; doc tests 1 / 0 / 2 |
| test names | 7,971 listed and 259 ignored, the same names, no rename list |
| GT-coast | the 90 digests equal |
| GT-bench, processor | `terrain=24528f73409c9c9e civ=ff9e8355f4956a62`, 45 towns, 64 ways: equal |
| GT-base | 7 and 5 pass, every value line equal |
| GT-world | the 1,960 lines equal |
| GT-save, io route | the 79 member lines equal |
| GT-switch, GT-has (not asked for, seconds) | equal |
| GT-lint | no finding more or fewer; clippy as configured ends with 0 |
| GT-layer | 13 and 2 pass |
| the three `.gd` files and `shell/app.gd` | parse, in an imported copy of the project; a broken script as control is refused |

**The mutant** (`mutant.txt`): `JP_SURFACE_GAIN_ANIMAL` 0.35 to 0.36 in the moved planner. `move_check` is red (`edited ... 1 difference`), and so
are two unit tests, one of them `jp_surface_gain_damped_for_animal_paced_above_one`.

**Compile time of `cartalith-civ` alone** (its output removed, dependencies kept, `-j 3`, two runs, on a machine shared with other lanes, its load not controlled): library 28.0 and 31.5 s before,
29.4 and 34.7 s after; unit tests 53.3 and 64 s before, 57.7 and 58.2 s after. No change that this shows: a crate is one unit to the compiler.

**Three links in the planner's doc comments no longer resolve** for `cargo doc` (`WayType` once, `fresh_river_channels` twice: names of the root the
planner's code does not import). The crate had 381 such warnings before and has 384; nothing gates them. Left.

**The brief's list of comments to mend was wrong.** `garrison.rs`, `landmark.rs` (three places) and the resource-key comment in
`cartalith-godot/src/lib.rs` cite functions that are still in civ's `lib.rs`: read at the symbols, true, left alone. Untrue were others: `belief.rs`,
`timeline.rs`, `tools.rs`, `trade/tests.rs`, `travel_library.rs`, `lib.rs` and `journey.rs` themselves, one more in `cartalith-godot/src/lib.rs`, three `.gd` files and `FEATURES.md`.

**Left untrue, in a file of another lane:** `cartalith-civ/tests/civ_it/golden_parity_sea_routes.rs`, line 14, places the
`civ_sea_time_edge_cost` unit tests in `src/lib.rs`; they are in `src/tests.rs`.

**Not run:** GT-frame, GT-func and the save gate's app route (no window was opened: the shell and `cartalith-godot` have changed comments only,
which `move_check` shows for the Rust side); GT-time. No check apart from the builder's.
