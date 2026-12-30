# A dry run for T5-a1: three fields into `WorldSession` by script (2026-12-30)

Made in a scratch clone of `r2-t5a0` at `ba356b139`; nothing of it is in the branch but this page and `tools/move_fields.py`.

| Field | Why this one | Places |
|---|---|---|
| `sea_level` | a number that starts at 0.42; about 45 functions that read it also have a local, parameter or literal field `sea` or `sea_level` | 105 in 21 files |
| `drawn_water_cache` | a cache, `RefCell<Option<(String, Arc<[u8]>)>>` | 5 |
| `forced_lakes_epoch` | a counter read inside `format!` in three key functions | 7 |

`move_fields.py` cut the declarations with their doc and the lines of `init`, and wrote `self.s.` in 117 places. **By hand:** PT-3's three lines, and one read
through another name (`w.sea_level` in `Ef9Cache::key_for`). The compiler named both (E0027, E0609). Then `cartalith-godot`'s tests: 1,306 passed, 0 failed.

## What `move_check` said of the honest move

`self-prefix s: used 117 times`. Of 27,883 items 27,877 have equal tokens and 6 are "edited": `WorldGen`, its `init`, `WorldSession`, its `new`, PT-3's test, and
`Ef9Cache::key_for`. Two `doc` lines. **No `value`, `two-places`, `othertype` or `unprefixed` line.** With those eight in the list it is GREEN.

## The planted faults, each in the honest move

| Fault | `move_check` | compiler | PT-3's test | `cartalith-godot`'s 1,306 tests |
|---|---|---|---|---|
| `sea_level` starts at 0.40 in `new` | **red**, `value … 0.42 => 0.40` | silent | **red**, "left: 0.4 right: 0.42" | green |
| in `set_sea_level_live`, `let prev = self.s.sea_level` became `let prev = sea_level`, the parameter | **red**, `edited … 1 difference` | silent, no new warning | green | green |
| the field stayed on `WorldGen` too, and `sea_water_counts` reads the old one | **red**, `two-places` and `unprefixed` | silent, no new warning | green | green |
| `snap_zoom`, a field that stays, starts at 2.0 | **red**, `value … 1.0 => 2.0` | not run | cannot see it: not a session field | not run |

So the wrong local has **one** gate, and only as an `edited` line. The screen cells and the probes were not run on the faults.

## A look ahead, as text only (not compiled)

Eight fields whose types come from lower crates, and then 129 fields at once (every one that holds no Godot type and is not one of the eight that stay; more than T5-a1 takes):

- Types written with their full path in `session.rs` give two `value` lines a field (11 lines for the eight). With the parent's names brought in by `use`, **none**.
- `two-places` lines come for fields whose name another struct inside `WorldSession` has too: `civ`, `gh`, `gw`, `map_width_km`, `sea_level`, `world` (all in `WorldParams`), `stages`
  (`StageGraph`), `conflicts` (`ConflictStore`). They are expected; each still needs its reason.
- 3,163 places for the 129 fields, and still only four `edited` items before the hand work.

## What T5-a1's brief must know

1. **Read the `edited` lines before listing them.** Expected: `WorldGen`, `init`, `WorldSession`, `new`, PT-3's test, and one item for each read through another name. Any other body is a fault
   until read. A list made from the tool's own output, unread, would pass the wrong local, and nothing else sees it.
2. **Run the script again on a clean tree rather than mend its output**, and commit the hand work apart: then the script's commit has no `edited` body at all, and the few of the hand commit can be read.
   (Such a commit does not build by itself. Where every commit must build, name the hand places in the list with a reason each.)
3. **PT-3's literals come from the parent's `init`**, not from the new `new()`. The script prints which fields need a line; `move_check`'s `value` line is the second opinion.
4. In `session.rs`, bring the types in with `use` under the names `lib.rs` has for them (`render`, `params`, `pack`, …); each crate it needs goes into `Cargo.toml` and into the row of
   `cartalith-rng`'s `crate_layering.rs`.
5. **Two text tests hold `self.civ`** (`rock_column_tests.rs`, the rows for `lib.rs` and `export_raster.rs`): they go red with `civ` and change in the same commit.
6. **Prose:** 36 doc links name a field as `[`Self::x`]` or `[`WorldGen::x`]`, and 91 comments say `self.x`. A moved doc that links to a method which stays (`Self::drawn_water_key`) no longer
   resolves. No gate reads either.
7. Take the `#[expect(dead_code)]` off `s` with the first field that is read: the compiler warns ("unfulfilled"), and GT-lint would be red.
8. **Order of dropping.** `s` stands second in `WorldGen`, so what moves in is dropped before everything that stays. `export_session` is the one field with work of its own at the end
   (`impl Drop for ExportSessionCore`); no field of these three has any. Say in the evidence that it was looked at.
9. gdext's `Base` keeps `WorldGen` out of every Rust test: a body that reads the wrong thing is for `move_check` and the screen cells, never for `cargo test`.

`python -I move_fields.py <cartalith-native> <field>...` takes 2 s for the three fields. It counts braces in code only (comments and strings are blanked), and never touches `self.x(`.
