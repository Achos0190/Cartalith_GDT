# Builder briefs: P-1, P-2, P-3, RR-1 to RR-5

Read [`README.md`](README.md) first: section 1 (the blocker), section 4 (gate values). Gate commands are in
`REFACTOR_PLAN.md` section 2; only the values drifted. Paths below are under `cartalith-native/` unless they start at the root.

## Common to every brief

- Own worktree, own branch from `claude/codebase-refactor`. One commit per verified step, explicit paths; rollback is
  `git revert <sha>` (D-8).
- Scratch `APPDATA`, scratch save folder, `CARTALITH_CONFIG_PATH`; owner saves read only. `-j 3`.
- Strip `\r` before comparing with any record. No gate passes on an empty output or fewer tests than its record.
- Ruling BK annotation; `STATUS.md` entry in the same commit; finished rows to `archive/OUTSTANDING_DONE_LOG.md`.
- Effort: agents that change code in R2 onwards run at the top effort (plan, 2026-12-26); RR's recording steps do not.

---

## P-1: the move proof

**Goal.** A tool that fails when a commit that claims to move code did anything else. Every later R2 gate rests on it.

**Files.** New: `tools/move_check.py`, or a small Rust test or example using `syn` (2.0.119 is in `Cargo.lock`; say which and
why). Plus a committed compact clippy list. Touches no product code.

**What it compares** (the twelve points of `refactor-r2-prep-2026-12-23/FABLE_REVIEW.md` section 4.3, in full):
tokens with attributes; the surrounding `impl` header and `cfg`; visibility only wider, listed; paths only by a written
prefix map; names defined more than once in the workspace; glob imports in a destination; `env!`, `module_path!`,
`include_str!`, untargeted `log::`; statics; macro order; features; names reached as strings (`.gd`, `.tscn`, `.json`, `.py`,
`.sh`, `_func_shape_list.txt`, source-reading tests); nothing vanishes unless listed; test names, ignored set and doc tests.

**Must not.** Pass on what it cannot parse. Use line patterns for tokens.

**Gate.** Twelve mutants red: one digit; one dropped line; one swapped operand; a removed `#[inline]`; an added
`#[cfg(test)]`; a `use` naming another function of the same name; a narrowed visibility; a static that now exists twice; a
macro used before its definition; an unlisted `env!` move; an unlisted deletion; a test renamed without a rename line. A
commit against itself is green. A check in another agent: Sonnet is enough.

**Depends on:** C-7 settled. **Beside:** P-2, P-3.

## P-2: export_digest classifies as the live export does (L-08)

**Goal.** GT-export covers the floor, balance, forced and maar lakes.

**Files.** `crates/cartalith-godot/src/export_digest.rs::with_ctx` (today `cartalith_civ::build_water_bodies` and
`render::shore_field_forced`). Copy the live calls of `export_session.rs` (`render::water_bodies_floored_balanced` with
`LakeBalanceInputs::when`, `render::shore_field_forced_with`, `render::lakes_rain_gated`); `export_raster.rs`
`AtlasFields::build` shows the lithology call (`cartalith_civ::civ_lithology` with the rock column). Plus the four clippy
warnings of the R2-0 gate files (`export_digest.rs` two, `info_tile_digest.rs`, `tests/layering.rs`; not re-checked, run
clippy first).

**Must not.** Change any product path.

**Gate.** GT-export recorded twice, equal. **Its value changes from `5b3b227ee250afb5`: record both and say why.** GT-layer
(line pins of the two digest files). A mutant: force one lake by hand in the gate world and the digest must move.

## P-3: three gate repairs and one version constant

1. **Android check in the gate set.** Command on this PC: `cargo ndk -t arm64-v8a check -p cartalith-godot`
   (**[inferred]**: the plan writes `cargo check --target aarch64-linux-android`; neither was run here). `lib.rs` and others
   have `cfg(target_os = "android")` code no desktop build compiles.
2. **No gate passes on an empty or shorter output.** Each digest gate asserts it saw its artifacts and counts them.
3. **A probe run records the hash of the `.dll` it loaded:** `tools/run_probe.py` (`run`, the `result.json` dict) hashes
   frames only today. A Rust step fails when parent and step give the same `.dll` hash.
4. **`APP_VERSION`** in `cartalith-engine`, used at the five `env!("CARGO_PKG_VERSION")` sites of `cartalith-godot`:
   `export_raster.rs` (two), `geojson_bridge.rs` (one), `lib.rs` (two). All crates are `0.1.0`, so no byte changes. Leave the
   sixth, `cartalith-io/src/project.rs` (io ranks below engine and writes its own crate's version).

**Gate.** One mutant per repair; GT-export and GT-save equal.

**Beside P-2:** yes, except if repair 2 edits `export_digest.rs` or `layering.rs`; then after P-2.

---

## RR-1: record the engine

**Goal.** One evidence folder, `refactor-rr-<date>/`, that R2 and later are gated on. No code change.

**Record, each twice and equal:** GT-par names (`cargo test --workspace -- --list`), GT-coast, GT-bench CPU, GPU and planet,
GT-base, GT-switch, GT-world, GT-save (both routes), GT-func, GT-has, GT-export (after P-2), GT-info, GT-lod (**three
processes**, owed since SW-3), GT-time (quiet machine), GT-lint as configured and capped against P-1's committed list,
GT-deny, GT-trace (both commands).

**Where things are.** `crates/cartalith-godot/tests/{coast_detail,switch_dump,resave_gate}.rs`;
`src/{device_stage_bench,fh_r2_baseline,g1_baseline,world_digest,lod_tile_bench,export_digest,info_tile_digest}.rs`;
`crates/cartalith-engine/tests/{stage_graph,stage_reference,layering}.rs`; `crates/cartalith-rng` `rng_it crate_layering`;
`tools/has_func_join.sh`; `godot-project/_func_shape_probe.tscn` with `_func_shape_list.txt` (run by
`tools/run_probe.py func_shape desktop --proj <copy> --out-root <run>`, compared by
`docs/evidence/refactor-r2-0-2026-12-21/lane-c/tools/compare_shapes.py`); `_resavefix_probe` for the app save route.

**Expected** (values if C-7 is dropped; C-7 on moves most of them, README section 4).

**Watch.** GT-func's list has 942 rows (271 called) for 943 `#[func]`s; `PopoutClose.hold` is on a class outside the probe's
`CLASSES`: add the class and the row in this step, or name the gap.

**Depends on:** P-1, P-2, P-3. **Not beside** RR-2 (timings).

## RR-2: record the GUI

**Goal.** New reference frames, masks and check-line sets; the first since SW-1.

**Files.** `tools/run_probe.py::PROBES` (36 cells: viewerframe 1, declutter 3, newproj 1, newworld_sync 3, savereopen 1,
pc1roster 2, factionhub 3, civilcensus 2, exportdialog 3, vault 1, llmpanel 3, fgui2_walk 3, lmglyph 1, ctxphone 1,
func_shape 1, regenflow 3, regenflow_shots 2, townpins 2); `tools/frame_gate.py` (`INFO_CELLS`, 9 cells; `GATES_NOTHING` =
`newworld_sync`, which completes since FX-12a: **take it out**). Each probe twice on three forms where it has them.

**Must not.** Open frames to judge them by eye; compare with `frame_gate.py`. A cell leaves `INFO_CELLS` only after four
held-out runs with no leak.

**Gate.** Two runs agree under GT-frame, each with the `.dll` hash (P-3). One window user at a time (`C:/cw/.win_lock`).

## RR-3: the baseline README

The README of `refactor-rr-<date>/`: every value, command, machine and `.dll` hash. FX-07's pointer is already in
`CODEBASE_REFACTOR_PROPOSAL.md` section 5 (`f17cc9b7f`); nothing else to fill in.

---

## RR-4: our own standard

**Before it: T1 with T1-b** ([`R2.md`](R2.md)), gated on RR-1.

**Goal.** Every test that compared with the HTML becomes our own record or goes (Ruling LE). Tests and records only.

**Scope.** The 621 golden-named tests (`python -B docs/evidence/refactor-r2-prep-2026-12-23/tools/count_tests.py` prints
them; R0's list is `refactor-r0-2026-12-21/baseline/2_golden_tests.tsv`), and the HTML guards without that word:
`crates/cartalith-engine/tests/fixtures/stage_reference.txt` (19 worlds; `stage_reference_causal.txt`, 8, is the app's order),
GT-switch's engine dump, `crates/cartalith-godot/tests/params_mapping.rs`.

**Sort each:** (a) the app runs the same code at the same settings: keep the value as a regression record; (b) the app runs it
differently: re-record at `params::defaults`; (c) it tests only the HTML path or an off branch of RR-5's switches: it goes.
Where only (c) covered a stage, add a digest at app settings.

**Gate.** GT-par by name with a list of what became of each test. A mutant per crate shows the new records catch what the
old ones did. After this step GT-gold is gone from the required set.

**Depends on:** RR-1, T1, the owner having approved every world change. Effort: top (plan: Opus). **Alone.**

## RR-5: the HTML path goes

**Goal.** Remove the reference order and the switches that exist only for it or only act while generating. **No app world
moves.**

**5a, switches.** `cartalith_engine::tails::tail_reference`; the keys of `params::R15_FIXES` (ten, plus C-7's if it went on);
`WorldParams::rebound_lifts_beds`, `geology_cover`; `CivParams::rock_column`; the 18 hidden switches:
`peak_earth`, `hypsometry_ii`, `hypsometry_il`, `hypsometry_ki`, `hypsometry_kq`, `geology_carve`,
`tect.{orogen_gully_irregular, boundary_crossing_number, planet_window, belt_zones, belt_folds, belt_causal, belt_sheets,
belt_rock}`, `volc.{gully_by_kind, cinder_floor_cull, super_scalloped_rim, maar_water_sites}`; and `geology_model`. All 19
exist today with a row in `params.rs` and in `LOADS_WHEN_ABSENT`; the 18 are in `NOT_OFFERED`, `geology_model` is in
`param_catalogue::EXCLUDED`. **Read each switch's readers before removing it.** `volc.gully_by_kind` is off in the app, so
its off branch stays; for every other one the app's value decides which branch stays.

**Files** (after T1 `params.rs` is in `cartalith-engine`): `params.rs` (`PARAMS`, `NOT_OFFERED` 56 keys,
`LOADS_WHEN_ABSENT` 102, `JS_PATHS`, `R15_FIXES`, `settle_fixes`), `param_catalogue.rs::EXCLUDED` (63),
`rules_question.rs` (`BOXES`, `WITNESSES`, which names `geology_model` seven times), `params_mapping.rs`
(`FIXES`, `exactly_the_ruled_divergences_ship_at_the_app_boundary`, `an_old_save_regenerates_with_the_fixes`),
`tests/resave_gate.rs::KEYS_SINCE_THE_FIXTURE`, `stage_graph.rs` and `.txt` (the reference order's 47 rules),
`layering.rs` line pins.

**What stays.** `WorldState::volcanoes_aged` and the un-aged furrows; `CivData::rock_column` with `build_lithology` (a save
records them). Rules that act on opening (towns, planner, lakes, labels, armies). Every switch the user can see. Opening flat
HTML saves. `WorldParams::defaults` itself (5b changes only its doc comment).

**First** give GT-save a list of allowed removed keys. Add the test "a save that still carries a removed key opens".

**5c, documents:** `PARITY_TESTING.md`, `DECISIONS.md` section 7p, `ARCHITECTURE.md`, the porting skill, `CLAUDE.md`'s
lines that name the HTML as the standard.

**Gate.** Every RR-4 record unchanged; GT-save; old fixtures open; GT-func re-recorded if a `#[func]` goes.
**What stops meaning anything, to be said in the README:** GT-switch's engine dump, the reference order and worlds,
invariant I-9, D-2.

**Depends on:** RR-4. **Split:** 5a+5b code, 5c documents beside it. Effort: top.
