# P-1: the tool that proves a move (2026-12-28)

`cartalith-native/tools/move_check/` (Rust, `syn`; how a step uses it and an example list stand at the head of its `src/main.rs`)
and `cartalith-native/tools/clippy_list.tsv`, GT-lint's list. Branch `rr-p1-move-check`, from `265b43232`. No product code changed.

**Why Rust and not Python.** A move is judged by items, scopes and names. `syn` gives the items as rustc's own grammar has them and
refuses what it does not know; a Python tokeniser would have needed a parser of our own for modules, impls and imports, and its
mistakes would have been silent. The tool is a workspace of its own, so no crate, no lock file of the app and no layering test sees
it; `proc-macro2`, `quote`, `syn` and `serde_json` are pinned to the versions in `cartalith-native/Cargo.lock`.

**How it decides.** Both commits are read from git (never the working tree). Every file is parsed, and its tokens are compared with
what `syn` gives back, so nothing falls out unseen. Every item of the workspace, moved or not, is paired with its twin and compared:
tokens, docs, visibility, surrounding conditions, and **what each name in it means** (modules, imports, globs, re-exports, macro
scope, names in format strings and serde attributes, trait methods). `sight` measures that on this tree: `sight.txt`.
A commit against itself is green (`self.out.txt`).

## Mutants

The twelve of `FABLE_REVIEW.md` section 4.3 are `m01` to `m12` in `src/tests.rs`; each asserts its own reason. An honest move is the
control: green with its list, red when any one line of the list is missing, red with one line too many.

| # | Mutant | Red because |
|---|---|---|
| 1 | one digit | `edited` not listed |
| 2 | a dropped line | the same |
| 3 | swapped operands | the same |
| 4 | a removed `#[inline]` | the same |
| 5 | an added `#[cfg(test)]`, on the item and on its `mod` line | `edited`; `cfg - => cfg(test)` |
| 6 | a `use` that names the other function | `meaning lerp() near => far` |
| 7 | a narrower visibility | `visibility narrowed`, which no list entry excuses |
| 8 | a static twice, as text and by `#[path]` | `added static`; `static-twice` |
| 9 | a macro used before its definition | `meaning twice! => nothing-of-ours` |
| 10 | an unlisted `env!` | `place ... env!(CARGO_PKG_VERSION)` |
| 11 | an unlisted deletion | `deleted fn` |
| 12 | a renamed test | `test lost` |

**The rehearsal** (a scratch worktree; not kept): T7-a's two commits (350 tests, then 315 planner items) and T1 (`params.rs` to the
engine with its nine includes), each compiled with `cargo check` (civ's tests for T7-a, the whole workspace for T1), all three green
with `t7a-1.list`, `t7a-2.list`, `t1.list` (outputs beside them). While it was built, the tool caught two mistakes of mine: a private
import that left with the planner, and a doc comment that slid from `mod plates` to `mod params`. The compiler sees only the first.

`rehearsal_mutants.tsv`: 13 mutants hidden in those real moves, all red for the right reason: the brief's five (a changed constant, a
swapped operator, a dropped `#[cfg]`, `slope_at` from another crate with the same signature, a lost `#[ignore]`) and eight more. The
lost `#[ignore]` sits in a file the move does not touch, because T7-a's tests have none; the self-test
`docs_ignore_and_what_a_program_no_longer_compiles` loses one inside a moved test.

**Random edits:** 50 one-line edits (a digit, an operator, a line gone, doubled or swapped) in the planner move, in memory: 50 red, 4 of them
because the file no longer parsed. The unedited move is asserted green first; without that control a first run had been red for
another reason (`random_edits_in_a_real_move`, ignored; about seven minutes). `cargo test --workspace` does not reach this tool:
run `cargo test` in its folder after changing it (27 tests).

**The names mode** on real lists of `cartalith-civ` (parent and T7-a): 1,639 names, 33 ignored, green; a renamed test red; an ignored list
with one line cut out red. Not run on the whole workspace's lists.

## What it cannot see, and which gate must

| Blind spot | Covered by |
|---|---|
| `edited`, `added` and `deleted` items: it only says that they are. Not one of their names is checked | reading them; put edits in a commit of their own |
| `Cargo.toml`, `Cargo.lock`, shell files, fixtures: named, never judged. This includes the features a dependency gets: `serde_json`'s `float_roundtrip` comes from `cartalith-io` alone, so a test run with `-p` in another crate can parse floats differently | reading; GT-par, GT-save |
| Names made inside a macro (about 230 uses of 60 names here): it says `unknown` and wants a line, no more | the compiler; reading the line |
| Methods: traits of ours are followed. Another outside trait in scope is not; nor is type inference | the compiler; GT-world, GT-bench |
| The order of items in a file, but for macros. gdext lists `#[func]`s in source order | GT-func |
| Inlining and code layout across crates: speed, never a result by Rust's rules | GT-time, GT-bench |
| Tests that share a process, a working directory or a relative file path and move to another program | GT-par on the whole suite |
| Tests and scripts that read source text: files that lost items are searched as text and printed, not failed | the rows in `std_maths_ban.rs`, `gui_text_words.rs`; GT-has |
| `//` comments: lines that vanished are printed, not failed | reading |
| `file!`, `line!` and panic places inside `assert!` and `unwrap` change with every move | nothing depends on them |
| Targets other than by cargo's folder rules, `cfg_attr(path)`, a `mod` in a function: refused | the refusal |
| One `cfg` line in the list covers every item with that change; the items are printed | reading them |
| `lint`: a finding that goes and another with the same text that comes cancel out | clippy's own output |

**Text must move verbatim.** rustfmt in the move commit makes red lines (a new trailing comma is a token). Indentation is free, also
in strings continued with `\`; in a plain multi-line string it is text, and red.

**Clippy's list:** 1,055 findings, 171 different, by lint and message and not by place, because a move changes every place. It holds the
four warnings P-2 mends. R0's 991 were another tree.

**Not run:** the full suite (no product code, no crate changed), a whole-workspace names list, and any later step's kind of move
(an impl split between types, T5) but in a self-test. No independent check yet.
