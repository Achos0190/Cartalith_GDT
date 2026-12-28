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

## Mended after the second check

The second check passed the tool for T7-a, T1, T2 and T3 and found seven holes, three of which blocked T5
(`../refactor-p1-verify-2026-12-28/README.md`, "Second check"). Its proposal (`mend2.diff`) printed the start values and left them green;
here they are lines of the list. `w01` to `w07` were red without their mends (`w05` by switching its mend off, since its first form was red for a wrong path); `w08` tests a refusal the old mode did not have.

| Hole | Now | Test |
|---|---|---|
| 1 a field that stays behind while a reader goes on reading it | `two-places n in W and S`: a struct and the struct one of its fields holds both have `n`. Said when it is new; for the `self-prefix` field always where the step brought reads through it. `unprefixed` looks at all files of the type, not at one. `self-prefix` must name a field that holds a struct of ours | `w01` |
| 2 a start value that changes on the way | `value <item> n: 1 => 0`, for every `name: value` in the braces of an edited item, wherever the field stands now: in a nested struct, another function (`in <item>`), or nowhere (`(gone)`: a base or a derived `Default` gives it now). A field's type is told the same way | `w02` |
| (2) one listed edit exchanged for another | the `edited` line ends in a sum over the texts of its differences. Such a line, once written, fits that edit only | `w03` |
| 3 a helper whose `self.x` or `Self::X` is the other type's now | `othertype <item> x()`; also `leaves-W-with-a-trait's` when a forgotten caller would get a trait's method of that name | `w04` |
| 4 `lint --write` took new findings in | it refuses, unless `--new "<lint>: <message>"` names each. A name for nothing is red too | `w08` |
| 5 an included file under another module of the same program | its places are compared by program | `w05` |
| 6 an outside trait named elsewhere, or no longer imported | a `trait` line, also `trait a::m - <path>` for one that is gone. For a trait that an item of that module names, only the twelve common standard ones (`Write`, `Read`, `Hash`, ...) are told | `w06` |
| 7 `[features] x = ["dep/y"]`, `var("CARGO_...")` at run time | `depfeatures`, `place ... env(CARGO_...)`; new here: `notests <crate>` for `test = false` and its kind | `w07` |

Rerun with the verifier's own scripts (`third_real_mutants.tsv`, `third_small_cases.txt`): all 20 of its new real mutants
are red (`t5-01` to `t5-03`, `t3-20`, `t3-21`, `t5-07` were not), each compiled again. Of the 41 small cases 39 are red, with `n10`, `n12`, `n15` to
`n17`, `n19`, `n22` and `n26`; `n37` is green behind a listed `rewritten` line, as designed, and `n41` is a blind spot below. No old mutant
turned green: the 42 (`third_rerun_42.tsv`, not compiled again) are red, and of the 34 first small cases all but `l07`.
The honest moves are green and need no new line: T7-a slice 5, T1 21, T3-a shaped 45, T3-b shaped 27, T5 shaped 24 (`t5.list`, `t3b.list`).
In an honest T5 move no `value`, `two-places` or `othertype` line stands: **one that appears is a thing to explain, not to copy.**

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
run `cargo test` in its folder after changing it (57 tests since the three rules below).

**The names mode** on real lists of `cartalith-civ` (parent and T7-a): 1,639 names, 33 ignored, green; a renamed test red; an ignored list
with one line cut out red. The verifier ran it on the whole workspace's lists; after the mends
it is green on the lists of civ, engine and jsmath before and after T7-a (2,144 names, 46 ignored, 15 programs), and red when one ignored test is another one.

**Red until listed, since the check of T7-a** (branch `rr-surface-gate`): a `wider` visibility, a changed `mod` line (`mod -` / `mod +`, so a
`mod` made `pub`, which opens everything under it) and a lost `//` line (`comment-gone <sum>`; a line that turns up in another changed
file cancels out). Each list line gives its reason after ` #`. All three had passed green on real mutants of T7-a.

## What it cannot see, and which gate must

| Blind spot | Covered by |
|---|---|
| `added`, `deleted` and `rewritten` items, and the changed words of an `edited` one: it only says that they are. The list a builder writes from a wrong tree is green for that tree: the sum in the line proves that it was not changed since, not that it was read | reading them; put edits in a commit of their own |
| Two fields of one name in one function that exchange their values: `value` knows names, not which struct expression. A value given by a call (`n: start()`) whose function is edited is told there. The order in which fields drop | reading the `edited` line; no Rust test makes a `WorldGen` (gdext's `Base` has no public constructor), so GT-frame and GT-func for T5 |
| A small local name that an outside glob could also give, when one glob is exchanged for another: only the two `glob` lines say so. A constant from outside in small letters through a glob is of this kind | reading the `glob` lines |
| `Cargo.toml`, `Cargo.lock`, shell files, fixtures: printed, never judged. The features of a dependency are compared over the whole workspace (`depfeatures`), but which package is built decides which are on: `serde_json`'s `float_roundtrip` comes from `cartalith-io` alone, so a test run with `-p` in another crate can parse floats differently | reading; GT-par, GT-save |
| Names made inside a macro (about 230 uses of 60 names here): it says `unknown` and wants a line, no more | the compiler; reading the line |
| Methods: traits of ours are followed. An outside trait that comes or goes is printed when no item of that module names it, or when it is one of the twelve above; another one that is named there is not. Which of two in scope is meant is not known, nor is type inference, nor a private field behind `Deref` that becomes visible | the compiler; GT-world, GT-bench. Neither makes a `WorldGen`: for T5, GT-frame and GT-func |
| The order of items in a file, but for macros. gdext lists `#[func]`s in source order | GT-func, now asked for in T3-b to T3-d and all of T5 |
| Inlining and code layout across crates: speed, never a result by Rust's rules | GT-time in X1, T2-a, T2-d and H1; GT-lod's times in T3-a to T3-c (the release profile has `lto = "fat"`, one unit) |
| Tests that share a process, a working directory or a relative file path and move to another program | GT-par on the whole suite. **Not** for a test that returns early when its file is missing (`n41`): none in the tree today, a row in `OUTSTANDING_WORK.md` |
| Tests and scripts that read source text: files that lost items are searched as text and printed, not failed | the rows in `std_maths_ban.rs`, `gui_text_words.rs`; GT-has |
| `//` comments: a lost line wants its own list line, but a line rewritten under a list line is not read, and a comment that moved to the wrong item cancels out | reading |
| The public surface of a crate as its users see it: a `use` made `pub use`, a glob that now passes on more, a re-export that went. Only the `use` and `glob` lines say so | `tools/rr_gates.py <run> surface --parent <commit>` |
| What `surface` itself does not see: `#[func]`s (`cartalith-godot` has no public Rust item), items under a `cfg` off the host (Android), a type swapped for another of the same last name, a `pub(crate)` item, and docs | GT-func, GT-android, the compiler, reading |
| A `use` widened below `pub` (`use` to `pub(crate) use`); `#[macro_use]` or another attribute put on a `mod` line (found by the check of `33b59214a`) | reading the diff; the compiler |
| In `surface`'s list, a line covers everything under its path; `moved a => b` onto an item `b` that already looks the same hides the loss of `a` | reading the list against `surface.log`'s two dumps; `deleted` in `move_check` |
| `file!`, `line!` and panic places inside `assert!` and `unwrap` change with every move | nothing depends on them |
| Targets other than by cargo's folder rules, `cfg_attr(path)`, a `mod` in a function: refused | the refusal |
| One `cfg` line in the list covers every item with that change; the items are printed | reading them |
| A path changed by a `map` inside `stringify!` or an `assert!` changes that text | nothing reads one here |
| `lint`: a finding that goes and another with the same text that comes in the same step cancel out | nothing reads it; the text is the same, so is the kind of fault |
| Names mode: cargo prints no crate, so two test programs of one name count as one | reading the `testprogram` notes |

**Text must move verbatim.** rustfmt in the move commit makes red lines (a new trailing comma is a token). Indentation is free, also
in strings continued with `\`; in a plain multi-line string it is text, and red.

**Clippy's list:** 1,055 findings, 171 different, by lint and message and not by place, because a move changes every place. It holds the
four warnings P-2 mends. R0's 991 were another tree.

**Not run:** the full suite (no product code, no crate changed). The verifier ran the names and lint modes on the whole workspace; I did not
repeat it after the last mends, which leave the names mode alone. The real T5 has more fields and helpers than the shaped one. The mends of
the second check have had my own proof and the verifier's mutants, not a third check.
