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

## Mended after the independent check

The first build (`ab770fe1d`) **failed** its check (`../refactor-p1-verify-2026-12-28/README.md`): a real T7-a move with one constant's
import missing was green and silent. Every mend below has a self-test that was red on the old tool (16 of 16 failed there, `v01` to `v16`).

| Point | Now | Test |
|---|---|---|
| 1 a pattern whose import is gone binds everything | a name counts as local only when what came or went is a function, a type alias, a trait or a module. A constant, static, struct, enum or variant, ours or from outside, by name or by glob, is always a `meaning` line, both ways | `v01` |
| 2 a name both bound and called; a small name out of an outside glob | a call is never taken for local; every name without a meaning says which outside globs could give it | `v02` |
| 3 trait functions by path and in macro bodies | followed, a trait's constants too; so are the strings in macro bodies | `v03` |
| 4, 5 a nested item, `use` or glob hides an outer name | every definition in reach is compared, inside and around the item | `v04`, `v05` |
| 6 `edited` | prints every difference, its number is part of the list line, and names, docs, visibility and places are still compared. `rewritten`: over 1,500 tokens differ, nothing was compared, read it | `v06` |
| 7 `cfg(test)` inside an item that crosses a crate | a `place` line | `v07` |
| 8 `json!({KEY: 1})`, `{:>W$}` | resolved | `v08` |
| 9 a widened method that a trait of ours has too | a `visibility` line | `v09` |
| 10 `consts::PI` through an outside glob | the globs are part of its meaning; a glob that comes or goes in any module is a `glob` line | `v10` |
| 11 profile per crate, `type_name`, features, a renamed dependency | `profile`, `place ... type_name` and `depfeatures` lines; the rename is refused | `v11` |
| `map`, `self-prefix`, `meaning` | a map must name modules or crates and never changes a single word; `unprefixed` for a read that was left out; `meaning` is counted | `v12`, `v13` |
| `name` lines | not asked when the named item came along from the same file to the same file: that it is the same one is what the comparison just proved | `v14` |
| `doc`, `file` | the changed lines are printed; a moved data file is compared by its git object (`differs-from`) | small cases `h16`, `l07` |
| names mode | ignored copies are compared by number, in all and per program; a test that changes program needs a `testprogram` line and is printed with both | `v15` |
| lint mode | a finding that went is red until the list is written anew | `v16` |

**The class itself, looked for once more** (`c01`, `c02`): a program that still compiles because a name silently became something else.

| A name that is ... | Covered by |
|---|---|
| a binding in a pattern, also inside `matches!` and other macros | `meaning` (`v01`, `c01`) |
| a variant from an enum's glob, ours or `Ordering::*` | the same |
| a field in shorthand, `S { LIMIT }` | the value is resolved; a field's own name (`max: 1`) is not a name to resolve |
| a prelude name (`None`, `Vec`, `drop`), a primitive, a type parameter | an item of ours of that name that comes or goes is a `meaning` line. An outside glob that holds a prelude name (`Result` in `std::fmt`) is a `glob` line |
| a macro: ours before `vec!`, a later copy, one from an outside glob | textual scope, and the globs |
| a label or a lifetime | declared inside the item (or its `impl` header), so its tokens |
| a crate's name taken by a module of ours | `meaning` |
| nothing at all: a trait's method | traits of ours: `.name()`; a trait from outside that only the new place imports: a `trait` line (new here; `h25` was a known blind spot, now red) |

**Rerun on the mended tool:** of the verifier's 42 mutants 37 compile and all 37 are red (`verifier_mutants.tsv`), `t7-01` and `t7-15` with
`meaning BIOME_SHRUB ... => nothing-of-ours`. `t3-14` changes no meaning; it is red for one new `glob` line, to be read. Of the 34 small cases 33 are
red; `l07` (a listed `doc` line) is green and prints the old and the new text (`verifier_small_cases.txt`). My 13 rehearsal mutants and 50
random edits are red. The honest moves are green: T7-a's commits with 7 and 5 list lines (with the verifier's written imports: 5), T1 with
22, the T3-a shaped one with 45 instead of 89 (`t3a.list`).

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

**The rehearsal** (a scratch worktree; not kept; `rehearsal_t7a.py` and the verifier's `t1.py` make it again): T7-a's two commits (350 tests, then 315 planner items) and T1 (`params.rs` to the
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
run `cargo test` in its folder after changing it (45 tests).

**The names mode** on real lists of `cartalith-civ` (parent and T7-a): 1,639 names, 33 ignored, green; a renamed test red; an ignored list
with one line cut out red. The verifier ran it on the whole workspace's lists; after the mends
it is green on the lists of civ, engine and jsmath before and after T7-a (2,144 names, 46 ignored, 15 programs), and red when one ignored test is another one.

## What it cannot see, and which gate must

| Blind spot | Covered by |
|---|---|
| `added`, `deleted` and `rewritten` items, and the changed words of an `edited` one: it only says that they are | reading them; put edits in a commit of their own |
| A small local name that an outside glob could also give, when one glob is exchanged for another: only the two `glob` lines say so. A constant from outside in small letters through a glob is of this kind | reading the `glob` lines |
| `Cargo.toml`, `Cargo.lock`, shell files, fixtures: printed, never judged. The features of a dependency are compared over the whole workspace (`depfeatures`), but which package is built decides which are on: `serde_json`'s `float_roundtrip` comes from `cartalith-io` alone, so a test run with `-p` in another crate can parse floats differently | reading; GT-par, GT-save |
| Names made inside a macro (about 230 uses of 60 names here): it says `unknown` and wants a line, no more | the compiler; reading the line |
| Methods: traits of ours are followed, and an outside trait that is new in scope is printed. Which of two in scope is meant is not, nor is type inference, nor a private field behind `Deref` that becomes visible | the compiler; GT-world, GT-bench |
| The order of items in a file, but for macros. gdext lists `#[func]`s in source order | GT-func |
| Inlining and code layout across crates: speed, never a result by Rust's rules | GT-time, GT-bench |
| Tests that share a process, a working directory or a relative file path and move to another program | GT-par on the whole suite |
| Tests and scripts that read source text: files that lost items are searched as text and printed, not failed | the rows in `std_maths_ban.rs`, `gui_text_words.rs`; GT-has |
| `//` comments: lines that vanished are printed, not failed | reading |
| `file!`, `line!` and panic places inside `assert!` and `unwrap` change with every move | nothing depends on them |
| Targets other than by cargo's folder rules, `cfg_attr(path)`, a `mod` in a function: refused | the refusal |
| One `cfg` line in the list covers every item with that change; the items are printed | reading them |
| A path changed by a `map` inside `stringify!` or an `assert!` changes that text | nothing reads one here |
| `lint`: a finding that goes and another with the same text that comes in the same step cancel out | clippy's own output |
| Names mode: cargo prints no crate, so two test programs of one name count as one | reading the `testprogram` notes |

**Text must move verbatim.** rustfmt in the move commit makes red lines (a new trailing comma is a token). Indentation is free, also
in strings continued with `\`; in a plain multi-line string it is text, and red.

**Clippy's list:** 1,055 findings, 171 different, by lint and message and not by place, because a move changes every place. It holds the
four warnings P-2 mends. R0's 991 were another tree.

**Not run:** the full suite (no product code, no crate changed), a whole-workspace names list, and any later step's kind of move
(an impl split between types, T5) but in a self-test. The mended tool has not had its second check.
