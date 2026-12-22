# R1.5 FX-06: panics in `#[func]` bodies

`REFACTOR_PLAN.md` §3.3, FX-06. Branch `r1.5-fx06` from `de0c4642`, worktree `C:/cw/fx06`. Not pushed.

**The row's premise does not hold.** `tools/pan.py` finds the same 16 of 929 `#[func]` bodies the census named, holding
26 panic calls. None can fire from any GDScript input: each is behind a check in its own body or in the function it has
just called. All 26 stay, each with its proof in a comment (`9ae80b58`, comments only).

**The census missed one reachable `#[func]` body.** `WorldGen.export_print_sheet` read `page`, `landscape` and `date`
with `Variant::to`, which panics on a wrong type; the census looked for `unwrap`/`expect` only. Fixed in its own commit
(`578f7bd7`), so it can be dropped alone.

## The 16 bodies, all kept

| `#[func]` | Calls | Why it cannot fire |
|---|---|---|
| `civ_promote_sphere` | 1 | `promote_seat` returns `Ok` only after `sphere_undo.push` |
| `civ_trade_flows`, `civ_food_shed`, `civ_place_smelting`, `civ_salt_access` | 4 | the rows helper returns `Some` only when `self.civ` is `Some`; `&self` cannot clear it |
| `labels_generate` | 5 | returns first when `labels` is `None`; nothing it calls clears `labels`; `LabelBridge::place` sets `generated` |
| `label_style_set`, `label_style_reset`, `label_place_set`, `label_lock_set` | 4 | `labels` checked first; `anno_scope` runs the closure before any other write |
| `get_param_info` | 1 | `params::get` searches `PARAMS`, the table being walked |
| `stale_stages` | 1 | `stale_tiles` is not empty and is exactly the tiles whose `staleness` is `Some` |
| `tl_edit` | 8 | `get` found the id with origin `Custom`, all `get_mut` asks; `*_apply_pairs` cannot change `id` or `origin` |
| `civ_polity_reassign` | 1 | `civ_polity_move_plan` returns `Err(NoClaimGrid)` without tools, and the plan is `Ok` here |
| `set_sea_level_live` | 1 (`unreachable!`) | `source` checked in the same body, not written in between |
| `get_civ_date` | 1 | `civ_day` is only ever 0 or clamped to `0..DAYS_PER_YEAR` by its one writer |

A logged error on a branch that cannot run could not be tested with "the input that used to panic", so none was added.

## The changed site

`export_print_sheet` (`export_raster.rs`), called by `shell/export_dialog.gd` (its only GDScript caller), which passes the
right types and shows `error` when `ok` is false. Now `{ok: false, error}`, the refusal it already documented, logged
through the module's `fail` (`godot_print!`) with the function's name.

| Input | Before (`logs/wrong_type_before.log`) | After (`logs/wrong_type_after.log`) | Mutant (old line back) |
|---|---|---|---|
| `page: 4`, `page: null` | panic, no answer | `page must be a string, got 4` | KILLED |
| `landscape: "yes"` | panic, no answer | `landscape must be a bool, got yes` | KILLED |
| `date: 20261221` | panic, no answer | `date must be a string, got 20261221` | KILLED |
| no `page` | `unknown page size ""` | the same | |
| valid | PDF sha256 `10146283…` | the same bytes | |

A `Variant` needs a running Godot, so the panicking call itself is made by `tools/wrong_type_probe.gd` (real engine,
headless; no pixel is read). The `cargo test` guard is a source scan, `godot_it::variant_type_guard`: every `.to::<` in
`cartalith-godot/src` must follow a `VariantType` check. It is what the mutants turn red (`logs/mutants.txt`); it sees a
spelling, not behaviour.

## What gdext does with a panic (the census's open question)

Observed on gdext 0.5.6, Godot 4.8, debug DLL: the panic is caught at the boundary and printed as an `ERROR`; the
**calling GDScript function is cut off** at that line ("Invalid call error code 1337") and the process lives on. So in
practice a panic is a broken action, not a crash. Not checked: a release DLL, Android, a panic on another thread.

## Reachable, outside `#[func]` bodies, not changed

`bank_site.rs`: `bank_points_marker` and `market_job_start` call `spawn_tracked(..).expect(..)`. They panic when the
OS refuses a thread. No GDScript argument causes it, but it can happen on a phone out of threads; the comment in
`bank_points_marker` accepts it. A decision for the owner of that code.

Scope of the look beyond the 16 bodies: every panic macro/`unwrap`/`expect` in non-test code of the crate was listed and
the ones on paths from GDScript input were read at the code. Indexing and slicing in `#[func]` bodies was skimmed, not
proven; other crates' internals were not reviewed.

## Gates (on `578f7bd7`, the final code commit; `tools/gates.sh`)

| Gate | Result | |
|---|---|---|
| GT-par | 7 626 passed, 0 failed, 238 ignored, 84 binaries; names against R0: 24 added (1 from this step, `variant_type_guard`; 23 already on `de0c4642`), 0 gone | HIT |
| GT-world | 420 lines, sha256 `a24bdcc1abe33e8a407d939fc283c45db692c86b66c97bfbc7f649da9db7cb7b` | HIT |
| GT-bench CPU | `terrain=c88c4ad7cf4a64f9 civ=23d3e0d8aa93d235 settlements=43 ways=60` (digest only; other lanes were building, so no timing) | HIT |
| GT-switch | the four R0 hashes | HIT |
| GT-save, io route | 4 passed, 1 ignored (the app route, not asked for) | HIT |
| GT-has | the 12 known names | HIT |
| GT-layer | 13 passed; no ceiling re-pinned | HIT |
| GT-lint | 988 unique against R0's 991. The 4 not in R0 are in `layering.rs`, `export_digest.rs` and `info_tile_digest.rs` (R2-0 files this step does not touch); none in a file changed here | HIT |
| GT-func | windowed, 534 lines, 0 differ from `run5_after_fix_shapes.tsv` | HIT |

Not run (not in this step's brief): GT-coast, GT-base, GT-frame, GT-export, GT-lod. Raw logs beyond `logs/` were not kept.
