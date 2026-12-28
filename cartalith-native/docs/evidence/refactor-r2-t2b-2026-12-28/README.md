# T2-b: the civilisation pass takes its progress marks as a hook (2026-12-28)

R2 step T2-b (`REFACTOR_PLAN.md` §3.5, §4.2, D-7). Branch `r2-t2b`, commits `239e0e91b` and `94d428203` (the test's type,
for clippy) on `a58bf96b5`, worktree `C:/cw/fx08c`. No behaviour changes.

`compute_civilisation` (`cartalith-godot/src/lib.rs`) keeps its signature and hands the pass `&gen_watch::mark`; the body is
`compute_civilisation_with(mark: &dyn Fn(&'static str), ..)`. Its callers are untouched. `gen_watch.rs` and every `log!` stay in this crate.

## The body is the parent's

- **By text:** the parent's 1,070 lines with the new name and 14 times `mark(` for `gen_watch::mark(` equal the step's, byte for byte, but for the
  three lines of the hook in the signature (`body.txt`). All three `consolidate` calls and both placement passes stand where they stood (D-9).
- **By token:** `move_check` finds 15 differences in it, the hook and the 14 marks (`body.txt`). On the two real commits the tool calls
  `compute_civilisation` `rewritten`, since the wrapper took the name; the list says so and is green (`move.list`, `move.out.txt`).
- **The wrapper:** 14 parameters, the same names, types and order as the pass behind the hook, handed on in that order (compared by script). No
  world gate would see its last two exchanged: `lake_balance` and `lake_inflow_fill` are both on in the app's settings.

## The log

- One generation and one Recompute in headless Godot, the parent's library and `239e0e91b`'s (`94d428203` changes test
  code only): the 35 lines are equal but for the times (`log.txt`).
- **New test** `gen_watch::tests::the_civilisation_pass_logs_its_fourteen_steps_from_this_module`: a logger hears the wrapper's run; 14 lines, the steps
  written out in the test, in order, module path `cartalith_godot::gen_watch`, target `cartalith-gen`. The module path is what the desktop's log does
  not print and the device's tag is. The traps: one logger a process (it is the only one of the library's tests, and says so if another comes);
  it keeps the records of its own thread only; the run is opened on that thread. That run is the process's one run, so this test and
  `a_held_step_is_reported_and_a_finished_run_is_cleared` take turns by a lock.
- **Mutants** (`mutant.txt`): two marks swapped, one dropped, the line logged from `lib.rs` instead: each red; the control green.

## Gates

All on `94d428203`, against RR-1's records (`gates.txt`), debug and release as the gate has it, `-j 2`:

- **`names`:** one name more than the record, the new test's; nothing lost. **`par`,** once: 7,713 passed, 0 failed, 259 ignored (record 7,712).
- **`bench`** (processor), **`bench-planet`, `base`, `world`, `switch`, `save`, `lint`, `layer`, `has`:** equal to the records.
- **`surface`** against `a58bf96b5`: the libraries' public names are the parent's; everything here is private to the crate.
- **A red run, and why it is not the step's:** the first `names` and `par` on `94d428203` stopped at linking `render_it` (unresolved symbols between
  its own object files). I had force-stopped the compiler on that very program a run earlier, to mend the lint finding. With the incremental folders
  of the two interrupted programs deleted, the same commit links and both gates are green.
- **Not run:** a window (GT-frame, GT-func, the save gate's app route), a device, `bench-gpu`, `coast`, `gold` apart from `par`, GT-time.

## What T2-d has to move with it

Asked of the compiler: the pass and the eleven functions below, copied into a module with no glob import, compile with these names and no others.

| Name | Now in | Goes with | Also used by |
|---|---|---|---|
| `compute_civilisation_with` | `lib.rs` | T2-d, as `pub`; the wrapper stays | |
| `map_river_network`, `civ_river_network` | `lib.rs` | T2-d | `city_state_bridge`, `export_raster`, `border_harness`; the first also `sea_site_census` |
| `map_river_net` | `lib.rs` | T2-d | `infra_tools_bridge`, `story_bridge`, two censuses |
| `harbour_badge` | `lib.rs` | T2-d | the place tool (a `WorldGen` method in `lib.rs`) |
| `junction_hamlet` | `lib.rs` | T2-d | `junction_step_hook` |
| `recovery_phase_of`, `recovery_index_map`, `remap_after_recovery`, `remap_endpoints` | `lib.rs` | T2-d | tests |
| **`barred_sites`** | `lib.rs` | T2-d, **not in the plan's list** (it came with C-12) | `hamlet_ground` (the timeline's recovery hamlets), which can go too |
| **`CONTINENT_MIN_CELLS`** | `lib.rs` | T2-d, **not in the plan's list** | `label_bridge/lake.rs`, `regen_turn.rs` |
| `water_bodies_at`; `LakeBalanceInputs::when` | `sea_live_bridge.rs`; `render.rs` | T2-a | |
| `CivData`, `KeptCiv`, `SettlementExplanation` | `lib.rs` | T2-c | |
| `generation_place_extras`, `FactionRoster::seeded_with_tech` | `civ_roster_bridge.rs` | T2-c | |
| `PlaceRecord` with `PlaceRecord::of`, `Network::of` | `regen_keep.rs` | T2-c | |

And three things that follow it:

- `rock_column_tests.rs::nothing_else_chooses_a_civilisations_rock` counts the calls of `civ_lithology(` in this crate's `src/`. One of `lib.rs`'s two is
  the pass's: the count falls, and the test no longer watches the pass unless it reads civ's source too.
- `gen_watch.rs` says in two comments that the step names are literals "this crate wrote".
- `layering.rs`: the pin of `lib.rs` falls. It is 8,830 now (8,800 and the wrapper with the hook, 30). `gen_watch.rs` reads 181 against its
  pin of 216, not because code left: the counter takes the module path in the new test for a Godot line. Pin left as it is.
