# P-1, independent check: FAIL (2026-12-28)

Checked: `cartalith-native/tools/move_check` at `ab770fe1d`. The tool was not changed. **A real move with a changed result is GREEN and
nothing is printed** (`t7-01`), and the blind-spot table does not have it. The rest of the tool is good: 32 of 37 mutants in real moves are red
for the right reason, and three honest moves are green with short lists.

## How it was done

The attack list came from the source of the tool, before the builder's evidence was opened. The three moves are my own, made by script in a
scratch worktree (now gone), each compiled:

| Move | Items | Lines to list | Script |
|---|---|---|---|
| T7-a slice: the planner to `journey.rs`, with written imports instead of `use super::*` | 315 | 4 | `t7.py`, `imp.txt` |
| T3-a: `render`, `pack`, `adjust`, `colour_import`, `print_gamut`, `volcano_look`, `river_realism`, `river_straight` to a new crate | 1,005 | 89 | `prep3.py`, `t3.py`, `t3.list` |
| T1: `params.rs` to the engine, nine includes replaced | the same as the builder's | 26 with one `map` | `t1.py` |

`mut.py` puts each mutant of `mutants.py` into the move, runs `cargo check`, and asks the tool with the list of the honest move:
`real_mutants.tsv` (42 mutants, 5 do not compile and prove nothing). `mini.py` holds what this codebase has no place for: small workspaces
that are **run** before and after, so the printed difference is the proof: `small_cases.txt`.

## The mutants of the real moves that are GREEN

| Mutant | Printed? | In the table? | Verdict |
|---|---|---|---|
| `t7-01` the import of `BIOME_SHRUB` is missing, so `BIOME_SHRUB => "Mediterranean Scrub"` in `jp_biome_key` matches every later biome | **no** | **no** | **FAIL**. GT-lint is red (run on `cartalith-civ`: `unreachable_patterns`, `unused_variables`, `non_snake_case` are new); GT-par would be too, see the next row |
| `t7-15` the same with an `allow` on the `mod` line | **no** | **no** | **FAIL**. GT-lint is GREEN (run). Only GT-par stops it: `cargo test -p cartalith-civ --lib`: 1,274 passed, 2 failed |
| `t3-02` the new crate switches `serde_json/preserve_order` on for the whole app | only `listed file .../Cargo.toml` | yes | reading; GT-save was not run |
| `t1-01` a second edit in an item that is listed as `edited` | no: the output is the same, it shows the first difference only | yes | reading |
| `t3-14` a re-export through a stub module | - | - | no change of meaning; GREEN is right |

`t7-01` was not invented. With `use` lines written from the compiler's errors, rustc named every other missing
`BIOME_*` constant and never `BIOME_SHRUB`: a constant alone in its arm and used nowhere else in the file is valid Rust without its import.

## Holes, most dangerous first

"Here" is counted on `ab770fe1d` with a scan added to a copy of the tool.

| # | Hole | Cases | Here today | Smallest mend |
|---|---|---|---|---|
| 1 | **A constant in a pattern whose import is gone becomes a binding that always matches**, and the other way round for a constant from outside. `compare.rs`: `local_ok` is true as soon as `mb` is empty | `t7-01`, `t7-15`, `h01`, `h02`, `h23` | 47 places (44 names, 13 functions), among them `jp_biome_key` (T7-a), `stage_span`, `read_document`, `PaintLayers::try_from` | `local_ok` only when neither meaning is a constant, static, struct, enum or a capitalised outside name. **Tried in a copy: `t7-01` and all of these red, my three honest moves still green without a new line** (`mend1.diff`) |
| 2 | A name both bound and called, now from a glob of an outside crate or the prelude. In a file that receives nothing not even the `glob` line comes | `h21`; `h03` prints the glob | 352 bound names that are also functions of ours; outside globs are only `godot::prelude` and `rayon::prelude` | the same line, for names written with `()` (in `mend1.diff`) |
| 3 | A trait function called by path (`f64::scale(x)`) or inside a macro's body: the other trait of that name. The table says "traits of ours are followed" | `h04`, `h05` | `name`, `available`, `read`, `write` stand in two or more traits; no type of ours has two of them | in `Tree::names`, take the last part of called paths, and the macro bodies' tokens, into `methods` |
| 4 | A nested `fn` or `use` in one block hides the outer name used in another block | `h06`, `h07` | none for `fn`, 8 tests for `use` | in `names_in`, also record the outer meaning |
| 5 | A glob inside a function: a step moves a function of that name into the globbed module and it wins over the file's import. Only `moved 1` is printed | `h08` | 9 test functions glob a module of ours | in `mean`, when an inner glob and the module both know the name, record both |
| 6 | `edited`: one line covers the item, the output shows the first difference, and a name with another meaning is not said | `t1-01`, `h19`, `l06` | every listed edit | print every difference and still compare the names |
| 7 | `cfg!(test)` or `#[cfg(test)]` inside an item that crosses a crate border: the tests now run the shipped branch | `h10` | `ExportSnapshot::render_band` (T3-d), `Digest` (T3-c) | a `place` line `cfg(test)` when the crate changes |
| 8 | `Name:` is never resolved, so a constant as a key in a macro (`json!({KEY: 1})`) may change; nor is `W` in `{:>W$}` | `h09`, `h13` | none with a constant | resolve it when it means a constant; add `name$` to `captures` |
| 9 | A private inherent method made `pub` wins over a trait's method of that name; printed as `wider` only | `h14` | none | need a `visibility` line when a trait of ours has that method |
| 10 | `use std::f64::*` to `use std::f32::*` with `consts::PI`: a longer path through an outside glob is not marked as such | `h22`; `h12` prints the glob | none | add the globs to the outside name as for single names |
| 11 | Overflow checks of one crate in the profile; `type_name` of a moved type; a dependency under another name (`h17` even names the wrong crate) | `h15`, `h18`, `h17` | none | one line each in the table |

3, 4 and 5 are silent and not in the table; today they need code this tree hardly has. 1 is in the first step of R2.

## The list lines (loosest first)

- `map` takes any name: `map f64 => f32` and `map i => j` are GREEN with a changed result (`l01`, `l02`), told only by `used 1 times`. A map whose left
  side is one name that is no module and no crate should be refused. Honest maps are safe: a mapped path is still compared by meaning.
- `self-prefix s` does not ask that every read is prefixed: `self.s.n * 10 + self.n` is GREEN when both structs have `n` (`l03`). For T5: red when a field of that name stands in both.
- One `meaning` line covers every item with the same change (`l05`); the items stand in the notes. A `cfg` line does so too, but there the callers' `meaning` is red (`l04`). `meaning` should be counted, like `edited`.
- `file .../Cargo.toml`, `doc` and `edited` say that something changed, never what.
- A data file that moves with changed content is two `file` lines, as one that did not change (`h16` in place). Comparing the git object of both would tell.

## False alarms and reading

The T3-a move (24,000 lines, larger than the rehearsal's) is GREEN with 89 lines and no false one. The whole output is 605 lines: 376 are `named as text`, most of
them about `render.rs`, and 114 are `wider`. A person must read the 89 lines and the 114. 51 of the 61 `name` lines point into the moved files themselves
and say nothing; leaving those out would make the list 38 lines. rustc's lines for hole 1 are not in the output.

## The lint mode

A finding that goes while another with the same text comes is GREEN, `0 findings of the list are gone`. A finding that went leaves its place in the list:
the next step may add one of that text unseen. 1,055 findings share 171 texts, so 129 places of `type_complexity` are one line. In the table only the first is.
Mend: print the places of every text whose files changed, and write the list anew in the step that removes a finding.

## The names mode, on the whole workspace

`cargo test --workspace -- --list` and `--list --ignored`, on `ab770fe1d` and on the T7 move: 7,845 names, 7,971 with copies, 80 programs, 259 ignored,
GREEN. In those real lists a lost test is red (`test lost`), one lost copy of two is red (`testcopies 2 => 1`), and a list cut short is red.

Made-up lists show one hole. The ignored tests are compared by name only: when one of two copies was ignored and now both are, or the ignore changes from one copy to the other,
it is GREEN (only the count `with copies` in the notes moves, and in the second case not even that). A test lost in one crate while another crate gains one of that name is GREEN as well.
126 names stand in two programs today and none of them is ignored, so nothing is hidden now. Mend: compare the ignored copies per name as the tests are, and print crate and name.

## Not run

GT-save on `t3-02`; GT-world, GT-bench, GT-func and GT-has on any mutant; GT-par beyond `cartalith-civ --lib`; GT-lint on the whole workspace (only `cartalith-civ`);
the shell. T2-c and T3-b themselves: the move over a crate border was T3-a shaped. Mends 3 to 11 are proposals and were not tried. `h20` proves nothing (its result did not change).
