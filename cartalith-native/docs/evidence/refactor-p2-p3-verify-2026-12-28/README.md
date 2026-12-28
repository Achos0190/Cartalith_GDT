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
