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

## Batch 37 (2026-11-30)

Scope: the GDScript shell, `cartalith-native/godot-project/shell/**.gd`, all 388 `func`s the scan flagged, in 63 files (largest gaps
first: `llm_assistant_window.gd` 30, `edge_sliders.gd` 22, `colour_paint_tool.gd`, `chronos_items.gd`, `chronos_prompt.gd`,
`view3d_quadtree.gd`, `name_styles_window.gd`, `vault_side_panel.gd`, `chronos_lanes.gd`, `journey_crosshair.gd`,
`markdown_editor.gd`, `vault_saf_android.gd`, `undo_group.gd`, then the nine each in `dcc_shell.gd`, `viewport_host.gd` and `app.gd`,
and the rest down to one per file, including `right_dock.gd`, `menus.gd` and `workspaces/`). Comments only; no `.rs` file was
touched, so no `cargo test` was run (nothing in the Rust suite can see a `.gd` comment).

What was done: each flagged `func` was read (its body, and the lines around it where the body did not say why) before a `##` doc
was written: what it does, why, and what it must never do (a null that must not be read as zero, a handler that must not run
twice, a call that must not happen while a generation holds the engine). A constant that had no source says "judgement, source
not recorded". The docs were inserted by a script keyed on line number AND function name, which refuses to write if the
line is not that function, so none landed on the wrong `func`.

How it was checked: every changed `.gd` equals its `HEAD` text with every comment line (`#` and `##`) removed, line for line (63
files, 0 differences; one comment line was MOVED, below, which that check ignores by design). Every touched `.gd` and
`shell/app.gd` parse-checks with the Godot 4.7.2 console exe (`--headless --check-only --script`, the class cache copied from
the main tree into the worktree, nothing of it staged; a deliberately broken script was run first to see that the check does
fail on a parse error). `find_gaps.py` shell scan: 388 undocumented before, 0 after (its heuristic: a `func` with no comment
line directly above it).

Corrections made while reading:

- `vault_side_panel.gd`: the sentence "Builds the tab row and the body. Call once..." sat above `_process`, five functions
  above the `setup()` it describes; it was moved onto `setup()` (comment only).
- `chronos_prompt.gd`: my first draft of `Dot._init`'s doc contradicted the class doc ("7 px"); the control is 9 px with a 7 px
  disc inside it, which both now say.
- Four of my first drafts claimed more than the code shows and were cut back to what it does: `edge_sliders.gd::_colour_tool`
  (what its null means), `name_styles_window.gd::_delete_selected` (a "no delete button" it does not show),
  `undo_group.gd::_has_tagged` (its caller filters the spent-group list with it; budget trimming is not what it is for) and
  `view3d_quadtree.gd::_ask` (why the worker refuses).

Defects noticed and not fixed (see `OUTSTANDING_WORK.md`, Discipline):

- `right_dock.gd::setup`'s world-replaced handler resets the river, settlement, landmark, icon, label and POI contexts and
  the way draft, but `CTX_ROUTE`, `CTX_FACTION`, `CTX_MEASURE`, `CTX_CONFLICT`, `CTX_REGION`, `CTX_WILDLIFE` and `CTX_HISTORY` still
  survive a regenerate holding an index into the world that is gone. The code's own comment says so ("same defect, unmeasured,
  not fixed by this clause"); it is now a line in the backlog rather than only a comment.
- `viewport_host.gd::_touch_press` and `_touch_motion` classify a touch from `_tp` state spread across five handlers; no probe
  here exercised them, so the descriptions above are read from the code, not observed on a device.

Counts (`find_gaps.py`, shell `func` scan): 388 undocumented before; 0 after. The Rust figures are unchanged from batch 36
(108 items / 258 tests / 54 consts): no `.rs` file was touched.

Next, in this order: `cartalith-urban` (26 / 192 / 24) and `cartalith-civ`'s `town_freeze*` and `urban_adapter*`,
`cartalith-godot`'s `town_layout_bridge*` once the arm64 town investigation closes; `cartalith-engine` and
`cartalith-terrain/src/hypsometry.rs` once the hypsometry lane closes; the generated files, at their capture scripts. The shell's
`func` gap is closed; the scan does not see shell constants or tests, so `.gd` constants without a source remain an unmeasured
gap (extend the scan before claiming the shell is annotated).

## Batch 38 (2026-12-07)

Scope: the order the batch 37 entry set. `cartalith-urban` (whole crate), `cartalith-civ` (`town_freeze.rs` and its tests, the `labels`
module declarations, `urban_adapter`, the test helpers), `cartalith-engine` (`lib.rs`, `elevation.rs` and the
hypsometry, peak and volcano-record test files), `cartalith-terrain/src/hypsometry.rs`, `cartalith-vault/src/lib.rs`,
`cartalith-godot` (the non-town-layout items and the `tests/` constants) and the five shell `func`s other lanes added since batch 37.
Comments only: no code line changed (a few comment blocks were moved; see the misplaced docs below).

Counts before (a fresh `find_gaps.py` at `origin/main` `c532a36a`; other lanes had added to the figures batch 37 recorded):
124 items / 335 tests / 75 consts, shell 5 `func`s. After: **26 items / 3 tests / 22 consts**, shell 0.

| crate | before | after |
|---|---|---|
| `cartalith-urban` | 26 / 217 / 24 | 0 / 0 / 0 |
| `cartalith-engine` | 21 / 17 / 6 | 0 / 0 / 0 |
| `cartalith-civ` | 55 / 78 / 5 | 15 / 2 / 1 |
| `cartalith-godot` | 20 / 16 / 40 | 11 / 1 / 21 |
| `cartalith-terrain`, `cartalith-vault` | 1 / 5 / 0, 1 / 2 / 0 | 0 / 0 / 0 |

How the test figure fell, said plainly. **About 290 of the 332 tests closed** (191 in urban, 99 elsewhere, mostly civ) already carried
a sentence "Protects the X..." / "Protects `f`'s ..." in their doc; the scan wants `Protects:` with the colon, so the colon was added
and nothing else (the same step batch 35 took). They were checked by the script that finds the first `Protects` in the comment run
above each flagged `#[test]`, not read one by one. **The other ~40 were written or moved** after reading the test body: the seven
`setback/tests.rs` tests and the 18 `field/tests.rs` tests (whose docs described the check and now open with `Protects:`), the
hypsometry, `peak_f29` and `volcano_record` files, and the ignored measurement harnesses, which say "Protects: nothing, by design"
and what they print. Every constant that was flagged names a source or says "labelled judgement" or "source not recorded"
(for example `volcano_record.rs`'s `GW`/`GH`, and `SCREEN_H` in the four volcano and snow measurement tests, which is 730 where the
ladder it was copied from uses 858).

Misplaced docs found and fixed (the doc was on the wrong item, so the item beside it scanned as undocumented and the doc read
as a lie there). Each moved comment line was compared by the strip check; no attribute or code line moved:

- `cartalith-civ/src/urban_adapter.rs`: `roads_on_the_bank`'s doc sat above `ROAD_BANK_CLEAR_CELLS`, so the const carried the function's
  Ruling HM paragraph and the function none.
- `cartalith-engine/src/lib.rs`: `refresh_climate`'s whole doc (the 2026-09-29 order divergence the file's other docs point to as
  "its own doc says why") was stacked on `roughness_for`, and its first paragraph on `climate_params_for`; `generate_terrain_inner`'s
  doc on `orogen_dissect`; the streak-switch test's `Protects:` on the basin-routing test, and the fill-edifice-pits test's on the
  gully-by-kind test.
- `cartalith-native/godot-project/shell/dcc_shell.gd`: `_on_tablet_node_added`'s doc sat above `_planner_centre`.

Defect noticed, not fixed because fixing it is a code line: `#[allow(clippy::too_many_arguments)]` was written for `refresh_climate` (8
parameters) and now stands above `roughness_for` (one), because the displaced docs pushed it there; moving it back is a one-line code
change a clippy run will ask for. Left as found.

How it was checked: every changed `.rs` and the `.gd` equals its `HEAD` text with every comment line removed, line for line (71 `.rs` files and one `.gd`, 0
differences; moved comment lines are ignored by design). `cargo check --workspace --tests -j 4` (target under `C:/cw/`) finished with no error and no
`unused doc comment` warning (doc comments on constants and an enum inside function bodies compile as items); `cargo test --doc` for
`cartalith-urban`, `-civ`, `-engine`, `-terrain` and `-vault` ran 0 failed. The `.gd` parse check against the 4.7.2 exe could not run to the
end: the worktree has no built DLL, so it stops at an unrelated `world_gen` member (`dcc_shell.gd` line 2941, far from any edit); a comment
cannot change a parse, and the strip check above holds.

Left on purpose (the 26 / 3 / 22): the generated files, `civ/tests/golden_parity_urban_adapter.rs` (16, from
`tools/um_block2_golden_header.js`, a JS function that emits the Rust text) and `golden_parity_centrality_feedback.rs` (2), and
`godot/tests/fixtures/tile_biome_fixture.rs` (19): their docs belong in the capture scripts, and a JS template literal makes every backtick an
escape, so they were not edited. The `cartalith-godot` `town_layout_bridge*` files (14: `anchor_json`, `anchor_from`, `report_dict`, the
census and the test helpers): the TL-5 arm64 town's device leg is still open in `STATUS.md`. `cartalith-civ`'s `town_freeze.rs` was done although the batch 37 note
said to wait: its code has not changed since the inputs-at-stored-precision fix, and the docs are about the codec, not the open question.

Next, in this order: the capture scripts' templates (so the three generated files scan clean when regenerated), `town_layout_bridge*`
once the arm64 town investigation closes, then extending the scan to shell constants and to what a doc says.

## Batch 39 (2026-12-07)

Scope: the generated golden files and one displaced attribute. `cartalith-civ` and `cartalith-godot` had no other non-held gap.
Comments only, except that `#[allow(clippy::too_many_arguments)]` moved back above `engine::refresh_climate`.

Counts: **26 items / 3 tests / 22 consts to 11 / 1 / 2**; what is left is `town_layout_bridge*` (held for the TL-5 device leg), civ at 0.

- The docs for `golden_parity_urban_adapter.rs`, `golden_parity_centrality_feedback.rs` and `tile_biome_fixture.rs` were written in
  `tools/um_block2_golden_header.js`, `tools/civ_tier_feedback_capture.js` and `tools/tile_biome_capture.js`, then the three files were
  regenerated by running the capture scripts (each prints the file on stdout). Each regenerated file
  differs from the committed one only by the added doc comments, which was the check: a first run of the urban header showed it had gone
  stale against two hand edits (the `river_kind_from_map` / `map_water` fields and the `Protects:` colon) and those were folded back into the template first. The scripts, not the generated files, are now the place to edit these docs.
- `engine::refresh_climate` carries `#[allow(clippy::too_many_arguments)]` again; it had been left above `roughness_for` by batch 38. `cargo clippy -p cartalith-engine` shows no `too_many_arguments` warning in `lib.rs`.
- Check: every changed `.rs` equals `HEAD` with comment lines removed (`lib.rs` as a multiset, the one moved attribute); `cargo check --workspace --tests -j 4` target under `C:/cw/`.

Next: `town_layout_bridge*` once the arm64 town investigation closes, then extending the scan to shell constants and to what a doc says.

## Census re-run after the `find_gaps.py` module-resolution fix (2026-12-07)

`resolve_mod_target` followed only a sibling `x.rs` or `x/mod.rs`, so a `mod tests;` in `foo.rs` whose file is `foo/tests.rs`, or one under `#[path = "..."]`, was counted undocumented even though the file opens with `//!`. It now resolves as rustc does (`#[path]` relative to the declaring file; `foo/x.rs` and `foo/x/mod.rs` for `foo.rs`; the sibling for `mod.rs`, `lib.rs`, `main.rs`).

Re-run (`python -I -X utf8 cartalith-native/tools/find_gaps.py .`), `TOTAL_RUST`, measured on the tree after batch 39 (batches 38 and 39 had already put a `///` above most `mod tests;` lines, so the fix shows less than it would have on the batch 37 tree, where it took items undocumented from 124 to 115): items undocumented 11 to 9, tests without `Protects:` 1 to 1, numeric consts without a source 2 to 2. By crate: only `cartalith-godot` moved; every other crate unchanged (the shell `func` scan stays at 5 of 6 007). The 2 that fell are `mod x;` declarations whose files open with `//!` and were not found; the remaining 9 were not re-read here, and batch 39's figure is the one before this fix.

## Batch 40 (2026-12-13)

Scope: the gaps new code added since batch 39 (label manager, print sheet, river ports, the vault's 6T and Pad fixes, BR-1's coast
test, the blocked blur's oracle). Comments only; no code line, attribute or test moved.

Counts (`python -I -X utf8 cartalith-native/tools/find_gaps.py .`, measured on `origin/main` `a41cbad9` before and on this tree
after): Rust **26 items / 31 tests / 4 consts to 12 / 1 / 2**; shell **3 `func`s to 0**. (The OUTSTANDING row's 22 / 28 / 4 and
shell 2 were the `8d3a5017` re-run; today's commits after it added four items, three tests and one `func`.)

- Tests: most had a "Protects the ..." sentence without the colon the scan and the convention read (`print_sheet.rs`,
  `label_bridge/style.rs`, `style_api.rs`, `project_bridge.rs`, `civ/labels.rs`, `civ/river_port.rs`, `vault/links.rs`,
  `coast_detail.rs`'s bar); the colon was added to the existing sentence. New `Protects:` lines: `print_sheet`'s `lopdf`
  parse test, `lib.rs`'s region-export test (its doc was on the `mod`), and the two ignored measurements
  (`coast_detail::measure_coast_detail`, `raised_kinds_tests::q7_measure_pilgrimage_sites_moved_by_belief`), which say
  "Protects: nothing, by design" and what they print.
- Items: test modules and helpers in `print_sheet.rs`, `label_bridge.rs` (`territory`, `cand`), `style.rs` (`kind`), `style_api.rs`
  (`world`), `river_port.rs` (`mod tests`), `urban_bridge.rs` (`Shared::of`: must never take a `TownInputs` closure, which is
  not `Sync`), `terrain/lib.rs`'s `blur_tests` (`box_h_reference`'s allow note became doc; `same_bits`).
- Consts: `print_sheet::LEGEND_ROW_H_MM` (shared a doc with the column width; now its own, labelled judgement) and
  `label_bridge::manager_tests::GH` (a fixture size).

Misplaced docs found and moved back (the doc was on the wrong item):

- `cartalith-civ/src/urban_adapter.rs`: `drawn_stretch`'s doc sat stacked above `run_dist_cells`'s, so `drawn_stretch` scanned
  undocumented; moved, with a "must never" sentence read off its two filters (`bind_cells`, `need_widths`).
- `shell/vault_window.gd`: `_build_browse_preview`'s doc was displaced by `FIELD_CHIP_CHARS` and `_field_chip` (inserted between
  it and the function in `51b7076a`), so it read as the chip constant's doc. Moved back above the function; its "outline beside a
  short excerpt" now says the excerpt shows only when the read failed, which is what the code has done since the Ruling BE render.
- `shell/markdown_highlighter.gd`: `_get_line_syntax_highlighting`'s doc sat above `var plain`'s; moved down to the function.
- `shell/engine_bridge.gd`: `vault_file_mentions`'s doc sits above its memo `var`s and `const`; a one-line doc on the function
  points there.

Skipped: `town_layout_bridge*` (12 gaps: `anchor_json`, `anchor_from`, `report_dict`, `reread`, `POIS`, `no_float`, the census's
`SEEDS`, `deflated`, `median`, `class` and `town_layout_census` twice; held until TL-5), and the `mod tests` of
`cartalith-terrain`'s `belt.rs`, `foreland.rs` and `planet_window.rs` (another agent is editing them). Those 15 are the 12 / 1 / 2 left.

Noticed, not fixed (code lines): `civ::urban_adapter::drawn_stretch` takes 8 parameters with no
`#[allow(clippy::too_many_arguments)]` (clippy's default limit is 7); clippy was not run here.

How it was checked: every changed file equals `HEAD` with its comment lines (`//`, `#`) removed, line for line (14 `.rs`, 3 `.gd`,
0 differences; moved comment lines are ignored by design). `cargo test --workspace --no-fail-fast` (target under `C:/cw/`): 308 result lines, 10 548 passed, 0 failed. Godot 4.7.2 `--check-only` parse of the three `.gd` files and `shell/app.gd` after an import pass with the freshly built DLL: exit 0, no script or parse error (`project.godot` restored from a copy).

Next: `town_layout_bridge*` once TL-5 closes; the three terrain `mod tests` when their lane lands; then extending the scan to shell
constants and to what a doc says.

## Batch 41 (2026-12-20): doc quality in `cartalith-civ`

The census was already at its floor for `cartalith-civ` (7 flagged `mod` lines in `tests/civ_it/main.rs`, all false positives: the
files carry a `//!` after an `#![allow]` line, or are `#[path]` modules). So this batch read for **thin docs**, not for missing ones:
a public `fn`, `struct`, `enum` or `type` whose doc says only what the name says, with no why and no "must never". Comments only;
no code line, attribute or test moved. 19 files, outside `town_freeze*`: `name_style.rs`, `belief.rs`, `trade.rs`,
`religion_library.rs`, `conflict.rs`, `journey_progress.rs`, `wildlife.rs`, `tools.rs`, `religion_profile.rs`, `way_audit.rs`,
`campaign.rs`, `setback.rs`, `junction.rs`, `lake_balance.rs`, `garrison.rs`, `city_states.rs`, `poi.rs`, `timeline_items.rs`,
`labels.rs`. Every claim added was read off the code beside it (a first draft of `NameStyle`'s doc said the export follows the
`BTreeMap`; the writer follows `SECTIONS`, and the text was corrected before the commit).

How the thin items were found (not part of `find_gaps.py`): a throwaway scan listed each public item above `mod tests` whose doc is
under about 110 characters and says none of never / must / why / because. It over-flags (a good short doc on a getter is flagged);
it is a worklist, not a census. Items left: about 177 in this crate by the same scan (284 before the batch), chiefly `landmark.rs` (37), `manpower.rs`
(19), `landmark/refined_view.rs` (13), `timeline.rs` (9), `urban_adapter.rs` (9), the rest of `trade.rs`, `lib.rs` (6).

"Source not recorded" (not invented): `wildlife::RosterEntry::mass_kg` (the reference's `WILD_ROSTERS` masses; where the reference
took them from is not in this file) and `name_style::check_template`'s 80-character limit (already said so before this batch).
`name_style::NameStyle::id`'s FNV-1a constants are labelled as the published constants, recalled.

How it was checked: every changed `.rs` equals `HEAD` with its `//`-lines removed, line for line (19 files, 0 differences);
`cargo build -p cartalith-civ` and `cargo test -p cartalith-civ --no-fail-fast` (target under `C:/cw/`): every result line 0 failed
(1 282 lib tests and the integration binaries). `cargo doc` warns about unresolved links as it did before: the crate's modules are
private, so a link to a sibling item does not resolve (201 warnings on this tree, the added links are of the same kind).

Next: the same read for `landmark.rs` and `manpower.rs`, then `timeline.rs` and `urban_adapter.rs`; `town_layout_bridge*` once TL-5
closes; the terrain `mod tests` when their lane lands.

## Batch 42 (2026-12-20): doc quality in `cartalith-civ`, the Batch 41 worklist

Same read as Batch 41 (thin public docs, comments only), on the files Batch 41 listed as next: `manpower.rs`, `landmark.rs`,
`landmark/refined_view.rs`, `timeline.rs`, `urban_adapter.rs`, then 17 items in `trade.rs`. The throwaway thin-doc scan (a public
item above `mod tests` whose doc is under 110 characters and says none of never / must / why / because) now reports **0** for the
first four files and **1 to 0** for `urban_adapter.rs` (`settlement_layout`, done), against 12 / 12 / 11 / 13 / 9 before; `trade.rs`
15 to 0. (`landmark.rs` listed 13 by this scan, not the 37 Batch 41 quoted: its other items already carry a wire-format or
Category C sentence.)

What was added, read off the code beside each item:

- `manpower.rs`: the six `See [...]` sibling constants (`EXTRACTION_CEILING`, `LEVY_STATE`, `LEVY_LOGISTICS`, `FIELD_LOGISTICS`,
  `DURATION_ANCHOR_SHORT`, `DURATION_MAX_DAYS`) now say what each does in the expression it is part of; the two lookups
  (`government_extraction`, `citizen_share`) state their `0.15` / `0.90` fallback as the `chiefdom` row, which
  `MILITARY_MANPOWER_SCOPE.md` names; `ForceAtDuration`, `Manpower`, `share_for_days` and `military_drivers` gained why and must-never
  sentences; `ALPHA_BRACKETS`, `CITIZEN_FLOOR`/`CEILING` and `DURATION_MIN_DAYS` cite the scope's own table or clamp. Nothing
  restates the spec in new words: where a number is the scope's, the doc says "the scope's" and points at the section.
  One accuracy catch: a first draft said the extraction ceiling is reached at `state_capacity` 1, but the code clamps
  `state_capacity` to `0.95`; the text now says it approaches the ceiling.
- `timeline.rs`: the recovery and collapse tables (`frac_band`, `name`, `weights`, `migration_bias`, the three `CIV_COLLAPSE_*` /
  `CIV_ABANDON_FLOOR` constants) say what each controls, the result structs say what each field holds, and
  `TerritoryFrame::is_key` says what a write relies on. Catch: a first draft said `RecoveryStepStats::grew` counts settlements whose
  population rose; the code sets it to the output length (every settlement processed), and the doc now says that.
- `landmark/refined_view.rs`: `ViewRect` methods, `RefineError::message`, `RefineStatus` and its tokens, `compute`/`compute_with`,
  `status`/`status_with` and `parse_key` (why strict, who consumes it).
- `landmark.rs`: `LandmarkClass::index`, `LandmarkFamily::label`, `kind_spec`, `LandmarkLimit`, `LandmarkFunnel::closes`,
  `LandmarkSettings` and its `is_armed`/`radius_km`, `LandmarkResult` (`seconds` is wall-clock: never compared in a determinism
  check), `family_summary`, `LandmarkStore::new`/`caps_total`, `LandmarkInputs::new`, and `VIEW_EYE_M`.
- `urban_adapter.rs`: `SITE_HM`, `um_site_box_km`, `um_water_near_km`, `DrawnRiver`, `SiteProfile`, `um_place_context`,
  `um_place_context_with`, `LayoutEdge`, `settlement_layout`.
- `trade.rs` (extra): `DELIVERABLE_FLOOR`, `TradeNetwork`, `FoodShed`, `ORE_TO_BLOOM_RECOVERY`, `Smelting`, `SaltAccess`, the two salt
  thresholds, `TradeCategory`, `SettlementArchetype`, `CIV_SPEC_NEEDS_FOOD`, `MANURE_MAX_UPLIFT`, `PASTURE_IDEAL_SHARE`,
  `PastoralBalance`, `TradeChecklistRow`.

"Source not recorded" (written as such, not invented): `LEVY_STATE` (0.30), `LEVY_LOGISTICS` (0.22) and `FIELD_LOGISTICS` (0.20) beyond
`MILITARY_MANPOWER_SCOPE.md`'s own expression; `CITIZEN_FLOOR` (0.20) and `CITIZEN_CEILING` (0.98) (labelled judgements);
`DURATION_MIN_DAYS` (7); the `0.15` / `0.55` / `0.45` / `0.70` / `0.60` offsets and weights in `military_drivers`; the reference's
`_CIV_COLLAPSE_CHAR_WEIGHTS`, `_CIV_COLLAPSE_MIGRATION_BIAS`, `_CIV_COLLAPSE_MAX_MORTALITY`, `_CIV_COLLAPSE_MAX_MIGRATION` and
`_CIV_ABANDON_FLOOR` (values are the reference's, no measurement recorded); `um_water_near_km`'s `1.25`; `VIEW_EYE_M` (2.0 m);
`DELIVERABLE_FLOOR` (0.01), `SALT_DEPOSIT_MEAN` (0.25), `SALT_LAKE_MAX_RAIN` (0.30), `MANURE_MAX_UPLIFT` (0.35),
`PASTURE_IDEAL_SHARE` (0.45). `ORE_TO_BLOOM_RECOVERY` cites the reference's own 41 / 13.5 kg comment; this port has not re-checked it.

How it was checked: every changed `.rs` equals `HEAD` with its `//`-lines removed, line for line (6 files, 0 differences; the check
caught one slip in `trade.rs`, a replacement that joined a `#[derive]` onto a doc line, fixed before the commit).
`cargo build -p cartalith-civ` and `cargo test -p cartalith-civ --no-fail-fast` (target under `C:/cw/`): 16 result lines, 1 606 passed, 0 failed.

Left: by the same scan about 130 items in this crate, chiefly `lib.rs` (78, mostly re-export shaped), `labels.rs` (13), the rest of
`belief.rs`, `journey_progress.rs`, `junction.rs`, `town_freeze.rs` (9), `river_stretch.rs`, `travel_library.rs`. The `landmark.rs`
pool and detector internals were not re-read for accuracy beyond the public items above (11 000 lines).
