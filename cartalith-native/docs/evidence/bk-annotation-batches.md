# Ruling BK annotation pass: live batch log

The earlier log (batches 1 to 34 and the 2026-10 slices) is frozen in `archive/OUTSTANDING_WORK_ARCHIVE_2026-11-22.md`
and `archive/STATUS_2026-11-29.md`; do not edit those. This file is where each later batch is appended. Status
lives in `cartalith-native/docs/STATUS.md`; what is left is the `OUTSTANDING_WORK.md` row; the rule is Ruling BK.

## How to count

`python -I -X utf8 cartalith-native/tools/find_gaps.py .` prints one JSON line per crate and a total; add a crate name
(`... find_gaps.py . cartalith-vault`) for a per-file list, worst first. The script is `census_v2.py` from
`archive/ANNOTATION_AUDIT.md` (the audit's own script, reproduced there; the file the old row called `find_gaps.py`
was never committed), plus that per-file mode. It is a line scan, not a parser. Its blind spots, so a zero is read
correctly:

- A test counts as documented only if a comment line above it, or its body, contains `Protects:` **with the
  colon**. A good doc that says "Protects the X" or "A box is exact" is flagged. Batch 35 below made the form uniform.
- An `fn` inside a trait impl counts like any other; a human decides whether a doc there says anything. A
  `mod x;` whose target is `x/y.rs` next to a `//!` is flagged although its file has the doc (a false positive,
  for example `timelines.rs` `mod tests;`).
- A `const` is flagged only at module or impl level with a numeric right-hand side and no `//` above or beside it.
  A magic number inside a function body is invisible to it; read the function.
- It does not read what a doc says. Check by reading, as the batches below did.

## Batch 35 (2026-11-30)

Scope: `cartalith-knowledge` (whole crate, never annotated), `cartalith-trace`, `cartalith-vault`, `cartalith-assets`,
`cartalith-erosion`, `cartalith-spatial`, `cartalith-io`, `cartalith-gpu`, `cartalith-hydrology`, most of
`cartalith-terrain`, the non-test items of `cartalith-llm/src`, and a first slice of `cartalith-godot`
(`llm_keystore_android.rs`, `llm_keystore.rs`, `llm_stream.rs`, `knowledge_bridge.rs`, `asset_store.rs`,
`chronos_bridge.rs`). Left alone on purpose, because another lane was in them: `cartalith-terrain/src/hypsometry.rs`,
`cartalith-engine` climate code and `hypsometry_*` tests, `cartalith-urban`, `cartalith-civ`'s `urban_adapter`, the
shell's `menus.gd` and `command_index.gd`, and `cartalith-llm`'s tests (`tests/`, in-source `mod tests`, `*_tests.rs`).

What was done:

1. **Documented by reading** each item first: every flagged `fn`, `struct`, `enum`, `trait`, `mod` and numeric
   `const` in the crates above that is not test code of `cartalith-llm`. Where a figure had a source in the file
   or an archived plan it is cited (for example `cartalith-trace`'s 8 MiB and five files come from
   `archive/TOOLING_PLAN.md` M1); standard constants (FNV-1a, the golden-ratio multiplier, the Numerical Recipes
   LCG) are labelled `[recalled]`; the rest say "judgement, source not recorded".
2. **Uniform `Protects:` form on test docs**, mechanically, in the crates listed above plus `cartalith-civ` and
   `cartalith-godot`: a doc that said "Protects X" became "Protects: X" (715 test docs), and a doc above a
   `#[test]` with no such word gained the prefix with its first word lower-cased (about 90), so a test's own
   description is now what the scan counts. This is the large share of the drop in the table below; it adds no
   new reading of those tests.
3. **Comment-only, checked**: for all 242 changed files, the file with every line that starts with `//` removed is
   identical to `HEAD`'s (`git diff` plus a script that strips `//` lines on both sides). `cargo check --tests` on
   each touched crate. Line endings preserved (the working tree is CRLF, the repository LF).
4. **Corrections found while reading** (comments that were wrong or cited a missing file):
   `knowledge_eval.rs` cited `tests/two_process.rs`, which does not exist; the real check is the test below it, now
   named. My own first drafts of about twenty comments overstated what the code does and were fixed before commit
   (for example a test-module summary that named cases the module does not have).

Defects noticed and not fixed (see `OUTSTANDING_WORK.md`, Discipline):

- `cartalith-trace` `Fields::record_f64` writes a NaN or infinite number as `0`, so "no value" and a real zero are the
  same in a trace line.
- `cartalith-godot` `chronos_bridge::now_secs` answers `0` (1970) when the clock is before the epoch, a plausible
  timestamp for "unknown", used where a decision's time is stored.

Counts (`find_gaps.py`, items undocumented / tests without `Protects:` / numeric consts without a source comment):

| Crate | Before | After |
|---|---|---|
| cartalith-knowledge | 123 / 101 / 1 | 0 / 0 / 0 |
| cartalith-trace | 22 / 4 / 3 | 0 / 0 / 0 |
| cartalith-assets | 19 / 27 / 1 | 0 / 0 / 0 |
| cartalith-erosion | 12 / 10 / 0 | 0 / 0 / 0 |
| cartalith-gpu, -hydrology, -io | 2 / 5 / 1 | 0 / 0 / 0 |
| cartalith-vault | 22 / 41 / 1 | 1 / 0 / 0 (a `mod tests;` false positive) |
| cartalith-spatial | 20 / 9 / 7 | 2 / 0 / 1 (two `pub mod` false positives; one test const) |
| cartalith-terrain | 30 / 71 / 19 | 1 / 4 / 0 (`hypsometry.rs`, left) |
| cartalith-llm | 216 / 153 / 19 | 145 / 153 / 19 (all that remain are test code, left) |
| cartalith-godot | 402 / 398 / 103 | 346 / 28 / 99 |
| cartalith-civ | 156 / 230 / 35 | 156 / 56 / 35 |
| **Rust total** | **1083 / 1259 / 225** | **710 / 451 / 189** |

Shell (`godot-project/shell`, GDScript `func` scan): 383 undocumented, unchanged this batch.

Next, in this order: `cartalith-godot` (346 items, 99 consts; the non-test `src` files first, worst:
`lib.rs` 13, `town_river_census.rs` 8, `project_bridge.rs` 6, `adjust.rs` 6), then `cartalith-civ` (156 items, 35
consts, 56 tests; `town_freeze.rs`, `way_join.rs`, `lake_balance.rs`, `sea_lanes.rs`, `lib.rs`), `cartalith-llm`
test code and `cartalith-llm-loopback` once that lane is done, `cartalith-urban` and `cartalith-engine` after the
lanes there close, then the shell's 383 `func`s.

## Batch 36 (2026-11-30)

Scope: `cartalith-godot` (every source and test file except the town-layout bridges, below), `cartalith-civ` (every source
and test file except the town-freeze and urban-adapter paths and the generated goldens, below), `cartalith-llm` (all of its
source and test code, which batch 35 had left), `cartalith-llm-loopback`, and the small leftovers of `cartalith-spatial`,
`cartalith-vault` and `cartalith-engine`. Left alone on purpose: `cartalith-urban`; `cartalith-civ`'s `urban_adapter*` and
`town_freeze*` and `cartalith-godot`'s `town_layout_bridge*` and `urban_bridge.rs` (an agent was reading the frozen-town,
recipe and `site_hash` path, an arm64 town difference); `cartalith-engine`'s hypsometry, climate and peak files
(`peak_f29.rs`, `volcano_record.rs`, `hypsometry_*.rs`, `lib.rs`, `elevation.rs`, `import.rs`: the Ruling IL lane);
`cartalith-civ/tests/improved_agrarian_levy_ablation.rs` (the military lane's file of the same day); and the GENERATED
files below.

What was done:

1. **Documented by reading** each flagged `fn`, `struct`, `enum`, `trait`, `mod` and numeric `const` in those files:
   the body or the fixture it sets up was opened before the line was written. A constant cites its source (the doc
   above it, a ruling, a recording, a standard such as FNV-1a or the Catmull-Rom weights, labelled `[recalled]` where it
   is from memory) or says "judgement, source not recorded". About 130 `Protects:` lines were written for tests that
   had none; the others got the colon the scan needs by prefixing an existing doc (about 190), or by writing the
   sentence the module doc already made.
2. **Three docs found stranded and moved** (each sat above the wrong item, so the item it described read as
   undocumented and the item below carried two docs): `WorldGen::civ_add_year`'s above `prune_unfounded`;
   `render::is_zero_f64`'s above `is_tephra_default`; `city_states_measure`'s above `MEASURE_WIDTHS`. A `//` pair between
   a doc and its function in `render.rs` (`paint_vector_rivers`) became `///`, so the scan and rustdoc see it.
3. **Comment-only, checked**: for all 169 changed `.rs` files, the file with every line that starts with `//` removed is
   identical to `HEAD`'s (a script on `git diff --name-only`, both sides stripped of `\r`). `cargo check --tests` on
   `cartalith-civ` and `-godot`. Line endings preserved.
4. **Generated files are not annotated.** `cartalith-civ/tests/golden_parity_urban_adapter.rs`,
   `golden_parity_centrality_feedback.rs`, `golden_parity_want_counts.rs` and `cartalith-godot/tests/fixtures/
   tile_biome_fixture.rs` and `golden_parity_tile_biome.rs` say `GENERATED ... do not hand-edit`; a comment added there
   is erased by the next capture. Their gaps belong in the capture scripts (`tools/um_block2_capture.js` and the
   others), which is its own line in `OUTSTANDING_WORK.md`. I annotated the first two and reverted them for that reason.

Corrections made while reading (comments that were wrong, or my own first drafts that overstated):
`lod_bridge`'s `peak_rss_mb` test helper falls back to PowerShell and then `n/a`, not `0 MB` (my first draft said 0);
the fixtures of `llm1_bars.rs`, `llm4_bars.rs` and `loopback.rs` are hand-written and synthetic, not captured (my first
draft said captured; the module docs say so); `sprite_filter`'s painted disc is solid to 0.42 less 12/1024, not to 0.30;
`gf4_glacial_coastal`'s `quantile` interpolates, it is not nearest-rank.

Defects noticed and not fixed (see `OUTSTANDING_WORK.md`, Discipline):

- `cartalith-godot/tests/ac4_live.rs` and `ac2_live.rs` `dechunk` read an unparsable chunk length as `0`, which ends the
  body there: a truncated or garbled reply looks like a short complete one (test harness only).
- The scan counts a bare `mod tests;` whose file lives in a sibling directory or under `#[path]` as undocumented
  (`print_gamut`, `city_state_bridge`, `timeline_items`, `setback`, `asset_store`, `natural_kinds`): a false positive,
  now silenced by a `///` line above each, but the script should resolve `#[path]` and the sibling directory.

Counts (`find_gaps.py`, items undocumented / tests without `Protects:` / numeric consts without a source comment):

| Crate | Before | After |
|---|---|---|
| cartalith-godot | 346 / 28 / 99 | 11 / 1 / 21 (the town-layout bridges and one generated fixture) |
| cartalith-civ | 156 / 56 / 35 | 49 / 43 / 3 (`town_freeze*`, `urban_adapter*`, two generated goldens, one military file) |
| cartalith-llm | 145 / 153 / 19 | 0 / 0 / 0 |
| cartalith-llm-loopback | 13 / 1 / 5 | 0 / 0 / 0 |
| cartalith-spatial | 2 / 0 / 1 | 0 / 0 / 0 |
| cartalith-vault | 1 / 0 / 0 | 0 / 0 / 0 |
| cartalith-engine | 23 / 18 / 6 | 21 / 17 / 6 (two small files; the Ruling IL lane's are left) |
| **Rust total** | **710 / 451 / 189** | **108 / 258 / 54** |

Shell (`godot-project/shell`, GDScript `func` scan): 388 undocumented; not touched this batch (other lanes added five
since batch 35).

Next, in this order: `cartalith-urban` (26 / 192 / 24) and `cartalith-civ`'s `town_freeze*` and `urban_adapter*`,
`cartalith-godot`'s `town_layout_bridge*` once the arm64 town investigation closes (the same files hold the frozen-town
recipe, so annotate only after it lands); `cartalith-engine` and `cartalith-terrain/src/hypsometry.rs` once the
hypsometry lane closes; the generated files, at their capture scripts; then the shell's 388 `func`s.
