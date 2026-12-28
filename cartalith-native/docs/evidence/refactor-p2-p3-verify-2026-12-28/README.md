# Independent check of REFACTOR_PLAN P-2 and P-3 (2026-12-28)

Commits `4937e04fc` and `82f3d5f91` on `rr-p2-p3-gates`, worktree `C:/cw/t8`, PC, Windows, `-j 3`, other lanes running.
Question asked: does a gate stay green when it should not? Evidence only; no code was changed (mutants were restored,
`git diff` empty afterwards). The export runs used their own target folder with LTO off and 16 codegen units; the
unmutated control gave the recorded values, `b3f946c6e31d7eb8` and `7ce07033861fa30c`.

| Point | Verdict |
|---|---|
| 1. GT-export draws what the live export draws | **FAIL** |
| 1. GT-info | PASS |
| 2. `gate_check.py` | **FAIL** (small holes) |
| 3. `dll_sha256` and `--rust-step` | **FAIL** |
| 4. GT-android | PASS |
| 5. `APP_VERSION` | PASS |
| 6. Layering pins | PASS |

## 1. GT-export against the live path (`export_raster.rs::export_render_with`)

Mutants (`tools/export_mutants.py`, results `mutants.txt`). "Moved" is artifacts of 12, gate world and young world.

| One-line change | Moved | |
|---|---|---|
| lava opacity halved | 10, 10 | seen |
| lake colour | 11, 11 | seen |
| stroked river not filled | the test's river premise panics | red |
| **painted river removed** (`river_field.rs`) | **0, 0** | not seen |
| **multi-sun hillshade** (`multi_sun_from_normal`) | **0, 0** | not seen |
| **acid crater-lake tint halved** (`volcano_look::crater_lake`) | **0, 0** | not seen |

Set-up differences, live against test:

- **`npr.multi_sun`.** Live: `appearance_rebased` takes the session's `npr`, and `session_npr()` has `multi_sun: true`
  under every look. Test: `multi_sun` false. Setting it true in `of_world` moves 11 of 12 in both worlds, so the gate
  renders a different relief from the app's. Not among the module doc's stated limits.
- **Raster river tint.** Live: `save_river_flag()` is `None` for a generated world. Test: passes `ws.river_mask` as the
  save flag (`with_ctx`) and as `ink` (`snapshot_inputs`). Passing `None` moves 11 of 12 in both worlds: the recorded
  pictures hold a tint no export of a generated world has.
- **Painted river.** Live: every shipped look has `rivers_as_water`, so `river_paint_source` paints the river. Test:
  strokes it. Stated as a limit, but it is the default river drawing, and no digest gate calls it (`lod_tile_bench`
  passes `river_paint: None` too). Code reading, not mutated: GT-lod was not run.
- **Valley shade.** Live: `smooth_valleys` is on, so height and lithology come from `valley_shade_field`. Test: raw
  field. Stated as a limit; by reading, the test never calls `valley_shade.rs`.
- Absent in both by default, or user content: forced lakes, delta fans, asset pack, cell paint, colour paint. Not
  covered by either world: a whole planet (`world = true`).

Why the acid tint is unseen: it needs an active or dormant, non-maar crater with a lake. The premise "a lake inside a
volcano's crater rim" is met by a lake that takes no tint.

**Smallest mends** (each moves the values, so re-record): `a.npr.multi_sun = true` in `of_world`; `None` for the save
flag and for `ink`; in `with_ctx`, pass a `river_field::PaintSource::new(&geom, None, GATE_GW, GATE_GH, &appearance,
rasterize_colour_field_with(..))` as `paint`; assert in `volcano_premises` that the acid tint reaches a pixel, and
pick a seed where it does. The valley shade needs `valley_shade_field`'s inputs built in the test, or a written
statement that only GT-par's unit tests cover it.

GT-info: `InfoSource` in the test has the same fields from the same sources as `lod_worker::info_source`. PASS.

## 2. `gate_check.py` (`tools/gatecheck_cases.py`, `gate_check_cases.txt`)

Red, on a real log of each of the 12 gates that has one: empty, no summary line, 0 tests, a `test result: FAILED`
line. Cut to the first half: red for all but `par`, whose summary is line 1 and so is kept. Record given as its own
run: green. Selftest: 97 of 97.

Green when it should not be:

- **A test binary that dies with no summary line** (crash, stack overflow), in a plain `cargo test` log, when new tests
  elsewhere make up the total: exit 0. Mend: add `^error: test failed` to `_FAILED`.
- **GT-time accepts a GT-bench log and the reverse.** A GT-time run without `SNAP_WORLD=world40k` passes. GT-bench's
  digest would still differ; GT-time compares no value. Mend: for `time`, require the `CONFIG world=` of the record to
  equal the run's (R0's own log predates that field).
- `layer` and `trace` are a test count alone: `layer` accepts the `par` log.
- No freshness check: an older log with equal values passes. Not testable from the text alone; the plan's `<run>` folder
  per step is the only guard.
- A `test ... FAILED` line whose summaries all say ok is accepted; libtest does not write that.

Table rows without a `gate_check` entry: gold (inside `par`, by count only), func, has, frame, lint, deny, android.
`compare_shapes.py`, `has_func_join.sh` and `frame_gate.py` refuse empty input (read; `frame_gate_selftest.py` re-run:
67 checks, 0 bad). Deny and android are judged by exit status or a printed line; lint's comparison is P-1's. No saved
`trace` log was found, so that gate has no record to hold a run against yet. Nothing runs `gate_check` by itself.

## 3. The library hash (`tools/dll_cases.py`, `dll_cases.txt`)

The path is right: `run_probe.py` hashes the `windows.debug.x86_64` file of the project's `.gdextension`, which is what
Godot loads. Two holes:

- **The recorded hash can be of another library than the one loaded.** `loaded_dll` runs before `take_lock`, which
  waits without bound. With the library replaced during the wait, the result file records the old hash (shown with
  Godot and the lock stubbed). Mend: hash after the lock is taken, and again after the run; fail if they differ.
- **"Different" does not mean "the step's build".** Two builds of identical source give different hashes (shown on a
  scratch cdylib), so the parent's source relinked passes `--rust-step`, as does any stale or third library. Nothing
  ties the file to the tree, and lanes build into their own `CARGO_TARGET_DIR`, not the path the project loads. Mend:
  in `loaded_dll`, refuse when a `crates/**/*.rs` or `Cargo.toml` is newer than the library, and record `git rev-parse
  HEAD` plus a dirty flag in the result.

## 4. GT-android

`cargo ndk -t arm64-v8a check -p cartalith-godot` in a process given only the registry environment
(`Start-Process -UseNewEnvironment`), own target folder: exit 0, 19 `cartalith-*` crates compiled or checked, which is
the whole arm64 dependency closure (`cargo tree --target aarch64-linux-android`; `cartalith-llm-loopback` is not in
it). Features: default, as in the build commands of `ANDROID_BUILD_SCOPE.md` 1.2; no crate has a feature the app turns
on. Limits: `check` does not link, and the Kotlin pen plugin is not Rust. P-3's mutant was not repeated.

## 5. and 6.

`env!("CARGO_PKG_VERSION")` is left only in `cartalith-engine` (`APP_VERSION`) and `cartalith-io` `project.rs` (the
save's `generator`, documented). The five former sites read the constant; no version literal in the GDScript. Note: the
texts now follow the engine crate's version, not `cartalith-godot`'s (both `0.1.0`, set separately).
`version_text.gd` was not re-run.

Pins: `export_digest.rs` 332 to 406, `gate_world.rs` 73 to 100, `info_tile_digest.rs` 93 to 104. Each equals the
file's line count before and after, and all three modules are `#[cfg(test)]`.

## Not run

Full suite, GT-par, GT-lod, GT-bench, GT-save, GT-coast, GT-world, GT-base, GT-switch, GT-frame on real cells, GT-info
(read only), clippy, a real windowed probe.

## Recheck of the mend, commit `f7538c288` (2026-12-28)

Same verifier, nothing mended. Raw results in `recheck/`, scripts `tools/recheck_mutants.py` and
`tools/gatecheck_recheck.py`. Mutants ran in a throwaway worktree with its own target; `t8` was not edited.

**Verdict: all three points PASS.** Nothing has to be mended before RR-1 records.

All five values reproduced through `gate_check.py run` (release): GT-export `b068ddb301d8e8a7` and `aff8e4ee53fe0682`,
GT-info `6a1dcb2133c099f2` and `48d99273bbd7034f`, GT-lod `63f56503fe5b8124` in three processes.

### 1. Mutants (debug build; the control gives the recorded values)

| Mutant | GT-export | GT-lod |
|---|---|---|
| painted river removed | moved | moved |
| multi-sun changed | moved | moved |
| acid tint halved | moved | unchanged, a gap: the tile code tints (`render_biome_tile_rgba_water`), so no acid lake is in the sampled tiles (inferred) |
| valley shade fill | moved | moved |
| coast edge | moved | unchanged: `shore_cover` is not on the tile path |
| new: painted river's floodplain/bank post off | moved | unchanged: `RiverPost` is export only |
| new: tiles' local contrast halved | unchanged (exports carry none) | **unchanged: a hole** |

**What still differs from the live set-up** (read; `export_render_with`, `export_snapshot_inputs`,
`lod_snapshot_inputs`, `appearance_rebased`):

| Difference | Live | Gates | Unread |
|---|---|---|---|
| `grid_rgb` | the finished grid raster; Vibrant, the default look, has `local_contrast` 0.55 | `None` | the deep-zoom tiles' local-contrast band (`TileFields::new`) |
| delta fans | drawn in every painted look (`delta_fans_for`) | `fans: None`, `river_fans: None` | `river_delta`'s drawing, both gates (by reading, not mutated) |
| composition | `export_render_with` | copied into `export_digest::with_ctx`; only `export_river_inputs` and `with_export_rivers` are called | any wiring error inside `export_render_with` |
| river network | traced (`river_draws`) | hand-built run | the tracing |
| pack, paint cells, colour paint, forced lakes | none on a fresh world | none | their wiring |
| wrapped world | possible | GT-export is `world = false` only | the export's wrap path |

For the later moves: T3-a to T3-d are proved pure by P-1's script, so these gaps cannot hide a changed body. **T3-0
is not a pure move and cuts `export_raster`'s export composition**: GT-export does not call it, so T3-0 needs a proof
that exports through the live method (a row on T3-0, not on RR-1; I did not check which probe writes exported bytes
that GT-frame compares). Adding fans or `grid_rgb` to a gate would move its recorded value, so it is cheaper before
RR-1 than after.

### 2. `gate_check.py`

Self-test 167 of 167. A crashed binary on top of a full record is red (export, info, layer, par). The bench/time swap
is red both ways. No gate accepts another gate's log. The older runs' values are red. `run` is red for a command that
exits non-zero, prints nothing, does not exist, or is the second of two; it refuses to overwrite the record. No header
line it writes counts as a gate line.

Rows only:

- `check` judges age by file time: an old log copied just now passes, and the commit in its header is not compared.
  `run`, which RR-1 uses, is not affected.
- R0's own GT-time record names no world, so it is now red against itself. RR-1 replaces it.
- Exit 0 means the run has the record's shape; the values are still compared by hand (the message says so).

### 3. `run_probe.py`

`exportdialog desktop`, windowed, queued behind another lane's lock: PASS, 5 frames, 0 script errors, library
`0aa72a3c44cd` before and after, `f7538c288`, 0 changed. A source touched after the build is refused; a dirty tree
with an older library is refused; with a newer one it runs and records `+1 changed`.

Rows only:

- A probe verdict of FAIL still exits 0 (only the library errors exit 1); the reader must take the printed verdict.
- The library check is by time: a library built from another tree after these sources is accepted and recorded under
  this tree's commit (by reading, not run).
- `gate_world.rs`: the three `use` lines were inserted under `GATE_GW`'s doc comment, which now documents the `use`.
