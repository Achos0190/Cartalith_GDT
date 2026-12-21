# Refactor R2-0, lane C: G0-d (GT-save) and G0-e2 (GT-func)

Lane C of `REFACTOR_PLAN.md` §3.1, built 2026-12-21 on branch `r2-0-lane-c` from `a3405de2` (worktree `C:/cw/g0c`,
`CARGO_TARGET_DIR=C:/cw/g0c-target`, debug DLL built there and byte-copied into the project copy). Test-only: no product
code changed (`git diff a3405de2 -- '*.rs'` touches only the new `tests/resave_gate.rs`).

## Gate table

| Gate | Result | Evidence |
|---|---|---|
| G0-d green on today's tree (io route, `cargo test -p cartalith-godot --test resave_gate`) | **HIT**: 4 passed, 1 ignored | `cargo test` run in this lane |
| G0-d app route green (two-step command below) | **HIT** in 3 runs (gate1, gate2 on the first DLL; gate3 on the DLL rebuilt after the app mutant) | `logs/resavefix_gate_run*.log` |
| G0-d mutant drops one member -> red | **HIT**: `drop_readme` (io) KILLED; `drop_pois_doc` (app, `project_bridge.rs`) KILLED | `logs/io_mut.log`, `logs/app_mut.log` |
| G0-d mutant changes one member's method -> red | **HIT** (io route only): `readme_stored` (one member Deflated -> Stored), `preview_deflated` (`preview.png` Stored -> Deflated, seen by `a_preview_is_written_stored`) and `raster_deflated` (every raster Zstd -> Deflated) all KILLED | `logs/io_mut.log` |
| G0-d record mode cannot pass | **HIT**: `RESAVE_GATE_RECORD=1` writes the records and then fails (`refuse_if_recording`); the rewrite left every record byte-identical | — |
| G0-d fixtures not empty | **HIT**: `the_populated_fixture_carries_every_kind_of_user_data` checks all 13 kinds in the archive's own documents | test source |
| G0-e2 stable over two runs | **HIT**: runs c and d byte-identical (542 lines); run e on the rebuilt clean DLL identical too | `shapes/run{1,2,3_cleandll}_shapes.tsv` |
| G0-e2 exclusion list committed | **HIT**: `godot-project/_func_shape_list.txt`, all 929 `#[func]`s: 271 called, 658 excluded with reasons | below |
| G0-e2 list cannot go stale silently | **HIT**: mutant M1 (one row dropped) -> `FAIL: unclassified #[func]: WorldGen.get_seed` | `logs/mut_e2.log`, `logs/func_shape_run_m1.log` |
| G0-e2 sees a changed key | **HIT**: mutant M2 (`bank_points_stats` key `cached` renamed) -> both shape lines differ | `logs/mut_e2.log` |
| GT-par full workspace | **HIT**: 7 612 passed, 0 failed, 233 ignored, 82 binaries; names: 5 added, 0 gone | `logs/par_test_summary.txt`, `logs/test_names_vs_r0.txt` |
| `--check-only` new `.gd` and `shell/app.gd` | **HIT**: `_func_shape_probe.gd`, `_resavefix_probe.gd`, `shell/app.gd`: 0 parse errors (graded on stderr text) | — |

## G0-d: what the gate is, and what it cannot see

`crates/cartalith-godot/tests/resave_gate.rs`. Fixtures:

1. `tests/fixtures/resave_gate/populated_2026-12-21.ctl` (214 117 bytes, format 3, 51 members). **Made by the app**, not
   typed: `godot-project/_resavefix_probe.gd --build` generates seed 24601 at 96x64 / 640 km and places, each through the
   `#[func]` the shell's tool calls, a committed Lake stamp forced into the water (`apply_force_lake`), a frozen town,
   an icon (committed reference pack), a label, a `ruin` pin, a custom pin with its PNG, a planned route saved as a
   journey, a colour paint mark, a vault link, an imported vault timeline (events), a timeline start/end, and a draft
   sculpt stamp; then saves the way `DccApp._project_documents` does (`project_engine_built_documents()` plus
   `annotations/measurements.json`). The build run used is `logs/resavefix_build_run1.log`; a second build
   (`run2`) differed only in `vault.json` (its `decided` clock and vault id), which is why the fixture is committed
   bytes and the builder is not re-run by the gate.
2. `tests/fixtures/project_pre_substrate_2026-09-24.zip` (already in the tree): the old, pre-substrate, format-2 archive.
3. `crates/cartalith-io/tests/fixtures/legacy_records_seed24601.zip` (already in the tree): a flat legacy archive with records.

**Two routes.**

- **io route** (default `cargo test`): `read_project` then `write_project`, carrying everything the reader returns.
  Covers the container, both codecs, raster encodings, manifest and every document's text: what FX-09 changes.
  **It cannot see `project_bridge.rs`'s document builders** (`civ_documents`, the `*Doc` structs, `civ_from_project`):
  they are methods of `WorldGen` in a cdylib, which a `tests/` binary cannot link. This is a coverage finding, not a
  pass: until T4 moves the save documents to `cartalith-app`, a T4/T5 change to a builder is caught only by the app route.
- **app route** (`#[ignore]`d test, two steps): the probe opens each fixture in a fresh `WorldGen` (`project_open`) and
  saves it the shell's way (`project_save_with_documents`); the test compares each re-save member by member. The
  populated fixture's app re-save equals the fixture itself, every member and every compressed byte (the anchor no one
  recorded). The two old archives re-save as format 3, so they are held to committed records
  (`tests/fixtures/resave_gate/*.app.tsv`).

Every re-saved member is also held to the format-3 writer's method rule, written out in the test (rasters and history
Zstd, `preview.png` Stored, everything else Deflated), independent of any record.

Records: `*.io.tsv` and `*.app.tsv` beside the fixtures (name, method, decompressed length, FNV-1a 64 of decompressed and
compressed bytes), recorded on this tree with `RESAVE_GATE_RECORD=1`. The io route also re-saves its own output (a
second re-save must be identical) and holds the populated fixture to itself except `params.json` and `project.json`,
whose integral floats the reader coerces (`1.0` -> `1`; measured 5 804 -> 5 794 bytes for `project.json`).

Commands:

```
# io route (part of GT-par):
cargo test -p cartalith-godot --test resave_gate
# app route: build the debug DLL, copy it into a project copy, then
Godot_v4.8-stable_win64_console.exe --headless --path <project copy> --script _resavefix_probe.gd -- --out <dir> \
  --resave <crates>/cartalith-godot/tests/fixtures/resave_gate/populated_2026-12-21.ctl populated \
  --resave <crates>/cartalith-godot/tests/fixtures/project_pre_substrate_2026-09-24.zip presub \
  --resave <crates>/cartalith-io/tests/fixtures/legacy_records_seed24601.zip legacy
RESAVE_APP_OUT=<dir> cargo test -p cartalith-godot --test resave_gate -- --ignored --nocapture
# FX-09c: RESAVE_GATE_DECOMPRESSED_ONLY=1 drops the compressed-bytes comparison (decompressed and method still gate).
```

Headless is right for the app route (no pixel is read; it saves only to `--out`, an explicit scratch path, never
through the shell's dialog). Runs used a scratch `APPDATA`/`LOCALAPPDATA`/`TEMP`.

Observed, not acted on (not this lane's): opening the populated fixture warns *"1 frozen town was drawn by older rules
or other town switches"*. The builder froze the town in a `WorldGen.new()` (with `set_params({"tect.plates": 9})`), and
the reopened engine reads the town switches from the save; the frozen geometry still re-saves byte-identically. Worth a
look under FX-08 (frozen towns on regenerate).

## G0-e2: the `#[func]` shape dump

`godot-project/_func_shape_probe.gd` + `.tscn`, the list `godot-project/_func_shape_list.txt`.

**The list.** `tools/extract_funcs.py` read every `#[func]` in `crates/cartalith-godot/src` (929; this lane's own first raw grep
gave 1 108 because it also counted `#[func]` inside doc comments): class, name (rename applied), receiver, arguments, return type, file, line
(`func_extraction.tsv`). `tools/classify.py` writes the verdicts:

| Excluded | Count | Why |
|---|---|---|
| takes arguments | 508 | no fixed argument table at G0-e2 |
| `&mut self` | 82 | may change state |
| LLM classes (`LlmBridge`, `LlmModels`, `LlmStream`) | 47 | LLM |
| no-argument, excluded after reading the body | 21 | warm/poll/start async jobs (5), EF-9 boost poll (2, found unstable in run 2), export (3), LOD worker start/release (2), vault file reads (2), on-disk asset store and atlas reads (2), GPU driver enumeration (1), clears a counter (1), tracing stop/flush (2), `GenerationProgress.snapshot` and `WalkingSkeleton.ping` (2) |
| **Called** | **271** | no-argument `&self`/static readouts; bodies read (`noarg_body_scan.tsv` flags each body's risky tokens; every flag was read) |

Before calling anything the probe checks the list against `ClassDB` for all eight `GodotClass`es: a registered method the
list does not name, or a listed one not registered, is a `FAIL`.

**The output.** One line per call, `<Class>.<name>\tnoworld|world\t<shape>`, the shape being types and keys only
(sorted; data-keyed dictionaries as `Dictionary<keytype:valueshapes>`; arrays as the union of element shapes; depth 4).
No world first, then after `project_open` of the populated G0-d fixture. 271 x 2 = 542 lines. No `ERROR` line in any run log.

**Runs.** Windowed at 1600x900 in the project copy `C:/cw/g0c_run/godot-project` (own `config/name`, the 125 untracked
`*.import` files copied from the main tree, two `--import` passes in the copy; `project.godot`'s 77 `;` lines unchanged),
scratch `APPDATA`, the window lock `C:/cw/.win_lock` taken with `mkdir` plus an owner file and released only when the
owner file was ours (`tools/run_shape.sh`). Runs a and b differed in one line (`lod_ef9_boost_texture` world: an
`ImageTexture` once, `null` once): the EF-9 boost is built asynchronously by the poll inside the call, so it and
`lod_ef9_boost` were excluded; runs c and d were then byte-identical, and run e (DLL rebuilt after the mutants) too.

GT-func's runner is meant to be `tools/run_probe.py func_shape desktop` after G0-f1 (another lane); until then
`tools/run_shape.sh` is the runner (its paths are this lane's scratch paths).

## Mutants

All Python, exact literal, occurs-once assert, restored in `finally`, nothing else built from the tree while they ran.

| Mutant | Where | Verdict |
|---|---|---|
| `preview_deflated` | `preview.png` written Deflated | KILLED (io, `a_preview_is_written_stored`) |
| `drop_readme` | `cartalith-io` `write_project`: README.md never written | KILLED (io) |
| `readme_stored` | README.md written Stored | KILLED (io: method rule, record, fixture) |
| `raster_deflated` | `raster_opts` Zstd -> Deflated | KILLED (io) |
| `drop_pois_doc` | `project_bridge.rs` `annotations/pois.json` never written; DLL rebuilt, app route run | KILLED (app) |
| M1 `drop_list_row` | the run copy's `_func_shape_list.txt` loses `WorldGen.get_seed` | KILLED |
| M2 `rename_key` | `bank_site.rs` `bank_points_stats` key `cached` -> `cached_mutant`; DLL rebuilt | KILLED (2 lines differ) |

After the last mutant the clean DLL was rebuilt and copied back, the app route re-run green (gate3) and the shape dump
re-run identical (run e).

## GT-par

`python -I tools/par_test.py --workers 4` on the final tree (`CARGO_INCREMENTAL=0`; the first attempt stopped at
compile time on a full disk, `os error 112`, after which this lane's own incremental cache was deleted):
**`passed 7612 failed 0 ignored 233 binaries 82`**, doctests 1 passed / 0 failed / 2 ignored
(`logs/par_test_summary.txt`; re-run after the follow-up's test changes). Against R0's 7 608 / 232 / 81: +4 passed, +1
ignored, +1 binary, all `resave_gate`.
Test names (`cargo test --workspace --no-fail-fast -- --list`, diffed by binary stem and name with `tools/namediff.py`
against `refactor-r0-2026-12-21/baseline/1b_test_names_by_binary.tsv`): **5 added, 0 gone**
(`logs/test_names_vs_r0.txt`). **GT-par: HIT.**

## Limits and findings for the coordinator

1. **`REFACTOR_PLAN.md` §2's GT-save command runs only the io route**, which cannot see `project_bridge.rs`'s document
   builders, the code T4 and T5 move. Until T4 the plan's GT-save row should name the two-step app command above
   (a file this lane does not own).
2. **The GT-save clause "the params member may differ by exactly the step's own new switch key" is not implemented.**
   The app re-save writes every `PARAMS` row from the live params, so at the first R1.5 step that adds a switch,
   `params.json` in the populated self-anchor and in the `.app.tsv` records goes red. The step must re-record
   (`RESAVE_GATE_RECORD=1`) after checking by hand that the only difference is its own key, or the gate gets an
   allowed-key switch then.
3. **GT-func covers 271 of 929 `#[func]`s.** The 270 `&self` readouts that take arguments (and every `&mut self` one) are
   excluded by rule, not by reading their bodies. In the world phase, 30 of the 271 lines are empty or null
   (`Array[]`, `{}`, `null`), so those functions' keys are not seen either: `annotation_last_step`,
   `civ_custom_religions`, `conflict_list`, `auto_label_list`, `settlement_name_rows`, `labels_generated_counts`,
   `river_name_rows`, `follow_label_lines`, `landmark_rejects`, `gpu_last_device_usage`, `stale_stages`,
   `asset_pack_colour`, `pack_trait_art_status`, `civ_province_lines`, `build_province_boundary_texture`,
   `build_province_boundary_texture_inland`, `sculpt_get_grid_snap`, `icon_custom_slots`, `icon_armed`,
   `build_paint_preview_texture`, `build_paint_preview_patch`, `region_get`, `view3d_world`, `get_civ_territory_year`,
   `as_pin_catalog`, `as_collections`, `landmarks`, `landmark_names`, `landmark_funnels`, `journey_resnap_report`.
4. **Q-6's "exactly 14 lines".** Of Q-6's 14 names, 7 are called by the probe (`timeline_imported_counts`,
   `knowledge_world_input_json`, `asset_pack_colour`, `route_join_ways`, `ns_can_undo_rename`, `rock_lod_detail`,
   `town_frozen_count`) and 7 are excluded (take arguments, `&mut self` or LLM). X1's deletion therefore removes 14 rows
   from `_func_shape_list.txt` and 14 lines from the dump (7 functions x 2 phases): the count matches by coincidence,
   and X1 must also delete the 14 list rows or the `ClassDB` check fails.
5. **The shape dump's world is the opened G0-d fixture** (`project_open`), as the plan says ("the G0-d world"), not a
   freshly generated one.
6. **Frozen town flagged on open (possible product finding, FX-08 / TL area).** A scratch `--build` run printing
   `towns_check_all()` (not committed): after the freeze, before the save and after `project_open` the town reads
   `unchanged`, yet `project_open` warns "1 frozen town was drawn by older rules or other town switches". The drift
   is not in the geometry; the open's rules comparison disagrees with the session that froze it, in a same-build round
   trip. G0-g, G0-h and FX-08a use this world.
7. **The C: drive filled during this lane's run** (`os error 112` at 9.8 GB free, other lanes building at the same time);
   other lanes' builds may have failed for the same reason.
