# Refactor R2-0 lane C: independent verification (Opus, 2026-12-21)

Verifier of `r2-0-lane-c` (`9a5fc40c`, `98940616` on `a3405de2`). Worktree `C:/cw/v0c`, `CARGO_TARGET_DIR=C:/cw/v0c-target`,
debug DLL copied into the project copy `C:/cw/v0c_run/godot-project` (own `config/name`, the main tree's untracked
`*.import` files, two `--import` passes, `project.godot`'s 77 `;` lines intact), scratch `APPDATA`. Nothing in the lane's
files was changed; this folder only adds evidence.

## Claims

| # | Claim | Verdict | Shown by |
|---|---|---|---|
| 1 | Test-only diff | CONFIRMED | `git diff --name-only a3405de2 r2-0-lane-c \| grep -E "/src/\|Cargo\.(toml\|lock)\|project\.godot\|\.import$\|\.uid$\|lib\.rs"`: no match (exit 1) |
| 2 | io route 4 passed 1 ignored; app route green | CONFIRMED | `test result: ok. 4 passed; 0 failed; 1 ignored`; probe `resavefix probe: PASS`, then `RESAVE_APP_OUT=... --ignored`: `test result: ok. 1 passed` (twice: first DLL, and the DLL rebuilt after mutant V4) |
| 3 | Fixtures not empty; record mode cannot pass | CONFIRMED | mutant V3 below; `RESAVE_GATE_RECORD=1 ... --include-ignored`: both gates `FAILED` at `refuse_if_recording`; the six re-written records differ from the committed blobs only in line endings (`git diff` empty) |
| 4 | Mutants turn it red | CONFIRMED | `logs/mut_io.log`, `logs/mut_app.log`: V1-V4 and the builder's `drop_readme` all KILLED; tree restored, `git status` clean |
| 5 | GT-func stable; 929 classified; exclusions genuine; CALLED side-effect-free | **REFUTED** (the CALLED part) | stable: two windowed runs here, 542 lines each, identical to each other and (CR stripped) to the builder's `run1_shapes.tsv`. 929: `grep -rnE "^\s*#\[func" crates/cartalith-godot/src \| wc -l` = 929 = list rows (1 108 raw counts doc comments). **But `market_table_ready` (called) starts the markers' job thread** (`market_points_ready` -> `market_job_start` -> `lod_worker::spawn_tracked("cartalith-markers")`): `logs/market_check.log`, `market_points_stats` `jobs` 0 -> 1 after one call on the opened fixture, and it answers `false` (timing-dependent). `get_roads_live` reaches the same start (`roads_array(false)`); `vault_all_links` reads the bound vault's files (`Vault::status` -> `read`), the reason `vault_templates` is excluded (no vault is bound in the fixture, so no read happened here) |
| 6 | GT-par 7 612 / 0; names only added | CONFIRMED | `python -I tools/par_test.py --workers 4`: `par_test: OK  passed 7612  failed 0  ignored 233  binaries 82`, doctests 1/0/2; `cargo test --workspace --no-fail-fast -- --list` against R0's `1b_test_names_by_binary.tsv` (the lane's `namediff.py`): `base 7840 now 7845 added 5 gone 0`, all five in `resave_gate` |
| 7 | Ruling BK | PARTIAL | every Rust item and test documented; in the probes `_func_shape_probe.gd` `const LIST`, `const MAX_DEPTH`, `var _fails`, `var _out`, `func _ready` and `_resavefix_probe.gd` `var _fails`, `func _init` carry no `##` line of their own (the file headers cover them) |

## Mutants (this verifier's own, plus one of the builder's)

All Python, exact literal (CRLF-aware: the checkout is CRLF), occurs-once assert, restore in `finally`, hash checked.

| Mutant | Where | Red |
|---|---|---|
| V1 `reorder_documents` | `cartalith-io` `write_project`: documents written in reverse | io: `member order changed` (record and fixture itself) |
| V2 `labels_bytes` | `write_project`: a space after `annotations/labels.json` | io: `annotations/labels.json: decompressed bytes changed (252 -> 253 bytes)`; also `a_preview_is_written_stored`'s fixed point |
| V3 `fixture_drops_colour_paint` | the populated `.ctl` rewritten raw without `appearance_paint.json` | `the_populated_fixture_carries_every_kind_of_user_data` (`appearance_paint.json missing`) and io `member dropped: appearance_paint.json` |
| V4 `app_drop_colour_paint` | `project_bridge.rs` never inserts `SLOT_COLOUR_PAINT`; DLL rebuilt, app probe, ignored test | app: `member dropped: appearance_paint.json` (record and fixture itself) |
| builder `drop_readme` | `write_project` skips `README.md` | io: `member dropped: README.md` |

## Finding 5 (the frozen town flagged on open)

Reproduced: `project_open` of the populated fixture warns "1 frozen town was drawn by older rules or other town switches".
**Cause: the two switch sets disagree by one key.** `cartalith_civ::town_freeze::switch_record` records the per-town
`civ_bank_origin` (Ruling HM: `PlaceOverrides::origin.is_some()`; `true` for this `riverthrough` town), while
`town_layout_bridge::param_switches`, which `WorldGen::town_open_report` compares it with through `town_freeze::switch_diff`,
has no `civ_bank_origin` entry, so the absent key reads as off and the town counts as "other switches". Rules version is
30 = `URBAN_RULES_VERSION`. Three edited copies of the fixture (`tools/v0c_town.py`, `logs/app2.log`): unedited but re-zipped
-> warns; `civ_bank_origin` removed from the recorded switches -> no warning; removed and `urban_wall_hug` flipped -> warns.
`towns_check_all` reads `unchanged` because `town_drift` compares the recorded recipe with a freshly built one
(`cheap_reasons`, both sides from `switch_record`, so both carry `civ_bank_origin`) and the layout hash; neither side uses
`param_switches`. The fix belongs in `param_switches` / `town_open_report` (exclude per-town keys such as
`civ_bank_origin` from the comparison, or read them per town), with a test that holds `param_switches`' key set to
`switch_record`'s; not made here.
**A real product defect, not this lane's**: every frozen town laid round a drawn river's edge (`civ.bank_sites` on, the
default) is reported on every open as needing a re-lay while its layout is unchanged. Not a data change. The lane README's
explanation (a `WorldGen.new()` with `set_params` against switches read from the save) is not the cause.

## Verdict: FIX FIRST

1. Mark `WorldGen.market_table_ready` and `WorldGen.get_roads_live` `exclude` in `godot-project/_func_shape_list.txt`
   ("starts the markers' job thread: `market_points_ready` -> `market_job_start`"); also `WorldGen.vault_all_links`
   ("reads the bound vault's files: `Vault::status`"), as `vault_templates` is. Re-run the shape dump twice
   (271 -> 268 called, 542 -> 536 lines) and update the lane README's counts and the STATUS entry's.
2. The committed shape dumps and records check out CRLF on this machine (`core.autocrlf=true`) while a fresh dump is LF:
   G0-k's comparison must strip `\r` or the files need `-text` in `.gitattributes`, or a byte compare goes red.
3. Not blocking: the `##` lines in claim 7; and record finding 5 as a product row (not this lane's to fix).

Files: `tools/` (the verifier's mutant, reproduction and runner scripts), `logs/`.
