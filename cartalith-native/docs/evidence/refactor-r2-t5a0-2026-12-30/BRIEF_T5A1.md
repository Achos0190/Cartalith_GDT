# T5-a1: what the next session needs to start it

Written 2026-12-30, before the weekly usage reset (Saturday 2 January 2027, 19:00 local). State of record: `cartalith-native/docs/STATUS.md`
("How many steps"). This file is a starting brief, not a status.

## First, before T5-a1

1. The branch `r2-cards` (worktree `C:/cw/fx08c`, on the owner's PC only: the push guard allows no other branches) holds Rulings LC 80 and 81. It
   needs an independent check (does an open still lose nothing: `check_faults.gd`, gates `populated` and `keep`; does every way to a Generate pass the
   card, Cancel leaves the map untouched, three forms), then the merge into `claude/codebase-refactor`. If its STATUS row already says merged, skip this.
2. T5-a1 starts from the working branch after that merge, in `C:/cw/pile` with target `C:/cw/pile-target`, a new branch `r2-t5a1`. No other lane may
   edit `cartalith-godot/src` while it runs.

## The step

Move the 90 fields that no later row names from `WorldGen` into `WorldSession` (crate `cartalith-app`), by a committed script that takes a field list
and can be run again; about 614 method bodies change `self.` to `self.s.`. No behaviour changes; any is a stop. Read in this order:

- `REFACTOR_PLAN.md`: row T5-a1, "T5's start values", the safe way, PT-3, §4.1.
- `refactor-fr2-2026-12-30/FR2.md` finding 2.1 and `CHECK.md` (the 91 fields, the start values, and what the review had wrong).
- `DRY_RUN_T5A1.md` beside this file, and `tools/move_fields.py`: the trial on three fields. Its eight lessons bind.
- This folder's `README.md`, "Independent check".

What is easiest to get wrong:

- **A wrong same-named local compiles.** Of the gates tried, only `move_check`'s `edited` line shows it. Every `edited` line is read before it is
  listed; expected are `WorldGen`, `init`, `WorldSession`, `new`, PT-3's test and reads through another name.
- **PT-3 must compare every moved field with a literal from the parent's `init`.** `sea_level: _` compiles, passes and proves nothing. A mutant per
  kind of field (number, flag, text, enum, list, cache) must turn it red. `new()` also differs from the derived `Default` in `bake.tile_size` (1024) and
  the first conflict id (1).
- `s` is dropped before what stays on `WorldGen`; look at `export_session`, whose `Drop` waits for threads.
- `civ`: two text checks in `rock_column_tests.rs` hold `self.civ` and change in the same commit.
- The `#[expect(dead_code)]` on `s` goes with the first field that is read.
- 36 doc links and 91 comments name fields by the old path, and no gate reads them.

## Gates

From `cartalith-native`, `python -I tools/rr_gates.py <out> names layer lint par gold base world trace coast switch save export lod info deny has
android surface --parent <commit>` (`surface` needs `--surface-list`), windowed `func save-app populated keep`, and the screen cells with
`tools/frame_gate.py --ref C:/cw/rr_ref/gui2 --ref C:/cw/rr_ref/gui3`. GT-time too: this step touches every method. `regenflow` may show the card of
Ruling LC 81; `r2-cards`' README says where.

The screen references and the Godot runs exist on the owner's PC only. **A session elsewhere can build the step and run the cargo gates, but must not
merge it** before the windowed gates and the screen cells have passed on that PC.

Builder: Opus at xhigh (`OPUS-REQUIRED`). Checker: another agent, Opus high, since a missed fault here changes worlds or loses the user's work.
