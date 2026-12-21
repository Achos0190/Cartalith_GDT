# R0 census, lane C: `cartalith-godot` and the small crates (`cartalith-llm`, `-llm-loopback`, `-assets`, `-vault`, `-knowledge`, `-trace`)

Tree read: the frozen baseline worktree `C:/cw/r0` (detached at main `926d06b9`), `cartalith-native/crates/`.
Read-only: no code changed, nothing built, no agents spawned, nothing committed, no windowed Godot, no device.
Date of the cut: 2026-12-21. Author: Sonnet 5.5 census lane C.

Conventions. "LOC" is physical lines (`wc -l` agrees with my script to the line for each crate total). "Code LOC" excludes
inline `#[cfg(test)]` items, `tests.rs`, `*_tests.rs`, and whole-file test/harness/bench files; "test LOC" is those plus
`tests/`. "SLOC" is non-blank, non-comment, non-test lines. Every count names the script or command that produced it. The
scripts are scratch Python in the session scratchpad (`all.py` per-file census with a `#[cfg(test)]` brace-balanced mask;
`cls.py`, `graph.py`, `reach2.py`, `dead_small.py`); they are not committed. Anything I did not check is marked UNVERIFIED.
Section 12 lists what I did not read. I read the headers, signatures and grep hits of most modules and the bodies of a few; I
did **not** read `lib.rs` (31 280 lines) or `render.rs` (16 764 lines) in full, and no one should read this file as if I had.

The central question the brief put: the Godot-facing layer should be thin, so the GUI could be replaced without touching the
engine crates. Short answer, measured below: it is not thin. Of 123 234 non-test code lines in `cartalith-godot`, 38 731 are in
modules that are mostly gdext glue, **55 964 are in modules that import no gdext and compute**, and 28 539 are mixed. Moreover
the civilisation pipeline driver, the save-document schema and a large part of the renderer sit in this crate (section 5).

---------------------------------------------------------------------------------------------------------------------

## 1. Totals

| crate | files (src, `tests/`, `examples/`) | LOC | code | test | `pub` items | `#[test]` | `#[ignore]` attrs |
|---|---|---|---|---|---|---|---|
| `cartalith-godot` | 227 | 235 605 | 123 234 | 112 371 | 1 667 | 2 359 | 184 |
| `cartalith-llm` | 43 | 23 152 | 16 024 | 7 128 | 676 | 348 | 1 |
| `cartalith-llm-loopback` | 2 | 510 | 11 | 499 | 0 | 8 | 0 |
| `cartalith-assets` | 35 | 20 143 | 10 722 | 9 421 | 401 | 349 | 0 |
| `cartalith-vault` | 21 | 18 208 | 11 045 | 7 163 | 398 | 292 | 1 |
| `cartalith-knowledge` | 22 | 8 255 | 5 802 | 2 453 | 262 | 101 | 1 |
| `cartalith-trace` | 2 | 524 | 419 | 105 | 11 | 5 | 0 |

Command: `python all.py <crate_dir> A_<crate>.json` over each crate, then summing the JSON; the LOC column was cross-checked with
`find <crate> -name '*.rs' | xargs wc -l | tail -1` (godot 235 605; llm 23 152; llm-loopback 510; assets 20 143; vault 18 208;
knowledge 8 255; trace 524).

`pub` is a regex over `^\s*pub( \(crate\))?( const| unsafe| async)* (fn|struct|enum|const|static|type|trait|mod)`. In `cartalith-godot`
the `lib.rs` shows `pub` 0 because it is a `cdylib`: its items are private and Godot reaches them through `#[godot_api]`. The 1 667 is
therefore mostly `pub` inside the Godot-free modules the integration tests include by path (section 2).

`cartalith-godot` split: 227 files = 126 in `src/` (100 non-test modules; 26 whole-file test/harness/census files, 16 454 LOC) and 101
in `tests/` (54 767 LOC, 729 `#[test]`).

`#[ignore]` harnesses (`grep -rn -E '^\s*#\[ignore' <crate> --include=*.rs`, 184 attributes in `cartalith-godot`). Concentration, by file
(`all.py`): `tests/params_it/gf0_geology_harness.rs` 19, `src/town_river_census.rs` 10, `src/way_census.rs` 10,
`tests/render_it/colour_paint_frames.rs` 8, `src/fh_r2_baseline.rs` 7, `src/peak_refit_harness.rs` 7, `tests/planner_audit_journey.rs` 6,
`tests/render_it/lava_flows.rs` 6, `src/g1_baseline.rs` 5, `tests/params_it/river_comb_harness.rs` 5, `src/river_leg_current_census.rs` 4,
`tests/render_it/zoom_detail_ladder.rs` 4, `src/lod_bridge.rs` 3, `src/sample_bridge.rs` 3, `src/sea_site_census.rs` 3 (the rest are 1 or 2
per file; the full list is in `A_cartalith-godot.json`, key `ign`, which holds the names). Small crates: `cartalith-llm`
`regenerate_static_sources`; `cartalith-vault` `ct0_corpus_pass_over_a_real_vault`; `cartalith-knowledge`
`cold_build_and_query_latency_at_2k_5k_10k_notes`; `cartalith-assets`, `-llm-loopback`, `-trace` none.

## 2. Why so much of `cartalith-godot` is Godot-free

`cartalith-godot/Cargo.toml` (read in full): `crate-type = ["cdylib"]` only, depends on `godot` (gdext 0.5.x). A cdylib cannot be linked
by an integration test, so `tests/` includes source modules with `#[path = "../../src/X.rs"] mod X;`. The modules that are included
this way, and so must be Godot-free: `render.rs` (4 test targets), `params.rs` (8), `pack.rs`, `paint_bridge.rs`, `export_stream.rs`,
`export_options.rs`, `param_catalogue.rs`, `knowledge_service.rs`, `world_summary.rs`, `substrate.rs`, `geology_save.rs`,
`river_straight.rs`, `river_realism.rs`. Command: `grep -rn '#\[path' cartalith-godot/tests`. Consequence: 178 `allow(dead_code)`
(`grep -rn 'allow(dead_code)' cartalith-godot/src | wc -l`; `render.rs` 81, `river_field.rs` 7, `river_stroke.rs` 3, `river_realism.rs` 3) because a
test target compiles the file and sees only part of it. The small crates have 0.

## 3. Cargo dependencies and fan-in / fan-out

Read from each `Cargo.toml`.

| crate | normal dependencies (workspace) | fan-in (normal) |
|---|---|---|
| `cartalith-godot` | assets, civ, climate, engine, gpu, hydrology, io, jsmath, knowledge, llm, noise, rng, spatial, terrain, trace, vault; dev: erosion | none (the app) |
| `cartalith-llm` | vault | godot, llm-loopback |
| `cartalith-llm-loopback` | llm | none |
| `cartalith-assets` | jsmath, noise | engine, godot |
| `cartalith-vault` | none | civ, godot, knowledge, llm |
| `cartalith-knowledge` | vault | godot |
| `cartalith-trace` | none | godot |

`cartalith-godot` does **not** list `cartalith-urban` or `cartalith-erosion` as a normal dependency and has zero `cartalith_urban`
or `cartalith_erosion` code uses (`grep -rn 'cartalith_urban\|cartalith_erosion' cartalith-godot/src | wc -l`; erosion appears only as a dev-dependency);
it reaches urban through `cartalith-civ`.

How heavily `cartalith-godot` code uses each crate (token count of `cartalith_<name>` in non-comment lines, and the number of modules
that use it; `graph.py`): `civ` 1 131 (48 modules), `engine` 171 (35), `terrain` 147 (23), `vault` 111 (9), `assets` 90 (16), `llm` 82 (9),
`spatial` 78 (23), `hydrology` 60 (20), `io` 57 (13), `jsmath` 33, `gpu` 28 (1 module), `knowledge` 18 (3), `rng` 14, `climate` 12, `trace` 7,
`noise` 5. The boundary crate is the largest consumer of `cartalith-civ` in the workspace by a long way.

Release profile (`Cargo.toml`): `lto = "fat"`, `codegen-units = 1`; panic strategy not set, so it is the default (unwind).

### 3.1 Module fan-in / fan-out inside `cartalith-godot` (`graph.py`: `crate::<mod>` and `use super::*` references)

Highest fan-in: `render` 18, `river_stroke` 9, `civ_roster_bridge` 8, `sample_bridge` 7, `lod_worker` 6, `journey_bridge` 6,
`civ_tools_bridge` 6, `river_field` 6, `annotation_undo` 5, `gen_watch` 5. Highest fan-out: `lib` 51, `project_bridge` 14,
`bank_site` 11, `export_raster` 7, `export_session` 6, `knowledge_bridge` 6, `lod_worker` 6. 75 files reference `WorldGen`, `CivData`
or `use super::*` (the glob import means the real coupling is higher than the count of named `crate::` edges; UNVERIFIED how much).

## 4. The `#[func]` surface

Command: `grep -rn -E '^\s*#\[func' cartalith-godot/src --include=*.rs | wc -l` gives **929** (`all.py` agrees). `#[func(rename = ...)]`: 0
(`grep -rn 'func(rename' cartalith-godot/src | wc -l`), so the Rust name is the GDScript name everywhere.

Per class (`cls.py`, which walks `#[godot_api] impl <Class>` blocks):

| class | `#[func]` | impl LOC (godot_api blocks) |
|---|---|---|
| `WorldGen` | 867 | 32 099 |
| `LlmStream` | 31 | 743 |
| `LlmBridge` | 11 | 304 |
| `LodSweepMetrics` | 7 | 129 |
| `LlmModels` | 5 | 79 |
| `Trace` | 5 | 43 |
| `GenerationProgress` | 2 | 44 |
| `WalkingSkeleton` | 1 | 45 |

Per file (line-anchored `#[func` count), largest: `lib.rs` 497 (496 `WorldGen` + 1 `WalkingSkeleton`), `vault_bridge` 87, `llm_stream` 31,
`river_stroke` 19, `export_raster` 18, `colour_paint_bridge` 17, `project_bridge` 17, `bank_site` 15, `chronos_bridge` 14, `poi_bridge` 14,
`town_layout_bridge` 12, `llm_bridge` 11, `name_style_bridge` 11, `urban_bridge` 11; every other file has 9 or fewer. The per-file/per-class
list is in `class_funcs.json` (key `perfile`, `funcs`). `WorldGen` is one class with 867 methods spread over 13 secondary `impl` blocks
(`lib.rs` 17138-30465) plus the primary block (`lib.rs` 9664-17120, 7 457 lines) and ~35 bridge files that each add an `impl WorldGen`. gdext
allows that; it means the god object's surface is split by file but not by type.

Size of `#[func]` bodies (SLOC, `all.py`): 641 are 15 lines or fewer (4 333 SLOC in total), 248 are 16 to 60 (7 118 SLOC), **40 are over 60
(4 243 SLOC)**. Fifty-three gdext-touching functions (func or not) exceed 60 SLOC. The heaviest gdext-touching functions: `project_bridge::project_open` 453,
`urban_bridge::layout_dict` 313, `project_bridge::project_save_with_documents` 275, `civ_trade_flows` 220, `build_color_texture` 194,
`llm_stream::prepare_params` 185, `jp_compute` 169, `llm_stream::prepare` 159, `WorldGen::init` 140, `export_geojson` 138.

## 5. Module table with LOC, class and fn-level split

Per-fn class, from `all.py`:
- **G** = the function is a `#[func]`, or its signature or body mentions a gdext type or macro (`Gd<`, `Packed*Array`, `GString`, `Variant`,
  `VarDictionary`/`Dictionary`, `Array`, `godot::`, `godot_print!`, `vdict!`, `Image`, `ImageTexture`).
- **F** = no gdext token, and not a method of `impl WorldGen`.
- **W** = no gdext token, and a method inside an `impl WorldGen`/`impl LlmStream` block (needs the god object but not Godot).

Module class (my rule, applied by script to the SLOC shares; it is a heuristic, not a judgement of design):
**(i) pure boundary glue**: G is at least 70 % of fn SLOC; **(ii) Godot-free logic**: F+W is at least 90 % of fn SLOC and the file has no `#[func]`;
**(iii) mixed**: everything else.

| class | files | code LOC | SLOC | `#[func]` |
|---|---|---|---|---|
| (i) glue | 24 | 38 731 | 20 657 | 734 |
| (ii) Godot-free logic | 53 | 55 964 | 27 580 | 0 |
| (iii) mixed | 23 | 28 539 | 16 859 | 195 |
| total | 100 | 123 234 | 65 096 | 929 |

(`python` over `A_cartalith-godot.json` and `modclass.json`; 100 = the non-test `src/` files.) Fn-level SLOC, all 100 files:
G 20 618, F 31 260, W 4 144, other (types, consts, `use`, `impl` headers) 9 074. So at the function level **gdext-touching code is
37 % of the crate's function SLOC (20 618 of 56 022)**; the Godot-free fns (F+W) are 35 404 SLOC.

Two caveats on the class column. (a) `lib.rs` classifies as (i) by the 70 % rule (9 262 G of 12 287 fn SLOC) but it is the crate's biggest
logic holder too: `CivData` and `compute_civilisation` (lib.rs 426-6504), 1 723 F and 1 302 W SLOC. Read it as (iii) with a glue majority. (b)
A Godot-free file can still be tangled to `WorldGen`: 20 modules reference `crate::WorldGen` or `CivData` (section 3.1), so (ii) means "no gdext",
not "movable as is". Of 53 (ii) files only `llm_keystore_android.rs` mentions gdext at all (2 lines, `Os::singleton().get_user_data_dir()`
under `cfg(android)`; check: grep of gdext tokens in the (ii) files).

Full per-module table (non-test `src/` and the 26 whole-file test files, sorted by code LOC; `class` is `-` for the whole-file test files):

| module | LOC | code | test | SLOC | pub | #[test] | #[ignore] | #[func] | G sloc | F sloc | W sloc | class |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| `lib.rs` | 31280 | 27201 | 4079 | 13271 | 0 | 114 | 0 | 497 | 9262 | 1723 | 1302 | i |
| `render.rs` | 16764 | 15846 | 918 | 6362 | 298 | 34 | 0 | 0 | 0 | 5340 | 0 | ii |
| `project_bridge.rs` | 12050 | 6940 | 5110 | 4148 | 0 | 137 | 0 | 17 | 1094 | 2125 | 52 | iii |
| `vault_bridge.rs` | 3250 | 3129 | 121 | 1877 | 0 | 10 | 0 | 87 | 1284 | 183 | 300 | i |
| `params.rs` | 2867 | 2867 | 0 | 1238 | 27 | 0 | 0 | 0 | 0 | 289 | 0 | ii |
| `sample_bridge.rs` | 4279 | 2778 | 1501 | 1740 | 33 | 39 | 3 | 0 | 0 | 1435 | 0 | ii |
| `river_stroke.rs` | 3939 | 2748 | 1191 | 1417 | 77 | 44 | 0 | 19 | 248 | 1031 | 0 | iii |
| `bank_site.rs` | 3316 | 2507 | 809 | 1534 | 26 | 27 | 1 | 15 | 463 | 464 | 454 | iii |
| `export_raster.rs` | 4588 | 2460 | 2128 | 1162 | 0 | 38 | 1 | 18 | 694 | 248 | 132 | iii |
| `lod_worker.rs` | 3813 | 2174 | 1639 | 1165 | 51 | 37 | 0 | 0 | 0 | 945 | 0 | ii |
| `llm_stream.rs` | 2011 | 2011 | 0 | 1499 | 0 | 0 | 0 | 31 | 1350 | 39 | 0 | i |
| `asset_bridge.rs` | 3267 | 1993 | 1274 | 1239 | 60 | 51 | 0 | 0 | 0 | 1087 | 0 | ii |
| `urban_bridge.rs` | 1930 | 1879 | 51 | 1050 | 0 | 1 | 0 | 11 | 564 | 300 | 124 | iii |
| `pack.rs` | 1539 | 1539 | 0 | 784 | 31 | 0 | 0 | 0 | 0 | 680 | 0 | ii |
| `civ_military_bridge.rs` | 1572 | 1476 | 96 | 876 | 0 | 4 | 0 | 7 | 314 | 330 | 147 | iii |
| `label_bridge.rs` | 2771 | 1437 | 1334 | 625 | 67 | 72 | 1 | 0 | 0 | 541 | 0 | ii |
| `paint_bridge.rs` | 2395 | 1409 | 986 | 570 | 48 | 46 | 0 | 0 | 0 | 481 | 0 | ii |
| `infra_tools_bridge.rs` | 2439 | 1394 | 1045 | 680 | 69 | 53 | 0 | 0 | 0 | 547 | 0 | ii |
| `context_pick_bridge.rs` | 2194 | 1392 | 802 | 868 | 51 | 33 | 0 | 7 | 187 | 527 | 60 | iii |
| `river_delta.rs` | 2101 | 1343 | 758 | 725 | 42 | 23 | 0 | 0 | 0 | 601 | 0 | ii |
| `lod_bridge.rs` | 3485 | 1311 | 2174 | 396 | 32 | 48 | 3 | 0 | 0 | 355 | 0 | ii |
| `town_layout_bridge.rs` | 1196 | 1194 | 2 | 922 | 0 | 0 | 0 | 12 | 211 | 357 | 270 | iii |
| `volcano_look.rs` | 1252 | 1143 | 109 | 575 | 32 | 6 | 0 | 0 | 0 | 459 | 0 | ii |
| `story_bridge.rs` | 1266 | 1073 | 193 | 677 | 0 | 5 | 0 | 9 | 285 | 106 | 236 | iii |
| `travel_bridge.rs` | 1811 | 1050 | 761 | 698 | 37 | 28 | 0 | 0 | 0 | 626 | 0 | ii |
| `river_field.rs` | 2001 | 1016 | 985 | 497 | 34 | 32 | 0 | 0 | 0 | 411 | 0 | ii |
| `civ_trade_bridge.rs` | 1008 | 1008 | 0 | 636 | 0 | 0 | 0 | 9 | 369 | 40 | 204 | iii |
| `icon_bridge.rs` | 1938 | 952 | 986 | 367 | 38 | 66 | 0 | 0 | 0 | 278 | 0 | ii |
| `export_session.rs` | 2112 | 903 | 1209 | 525 | 24 | 34 | 0 | 0 | 0 | 388 | 0 | ii |
| `civ_roster_bridge.rs` | 1488 | 892 | 596 | 466 | 47 | 26 | 0 | 0 | 0 | 412 | 0 | ii |
| `undo.rs` | 1600 | 849 | 751 | 304 | 46 | 42 | 0 | 0 | 0 | 239 | 0 | ii |
| `sculpt_bridge.rs` | 1539 | 843 | 696 | 442 | 25 | 33 | 0 | 0 | 0 | 385 | 0 | ii |
| `export_stream.rs` | 931 | 810 | 121 | 409 | 17 | 0 | 0 | 0 | 0 | 357 | 0 | ii |
| `measure_bridge.rs` | 1185 | 709 | 476 | 406 | 17 | 29 | 0 | 0 | 0 | 311 | 0 | ii |
| `lod_sweep.rs` | 1140 | 708 | 432 | 414 | 20 | 21 | 0 | 7 | 104 | 265 | 0 | iii |
| `knowledge_bridge.rs` | 1192 | 698 | 494 | 544 | 0 | 12 | 2 | 9 | 105 | 358 | 37 | iii |
| `name_style_bridge.rs` | 925 | 690 | 235 | 522 | 4 | 11 | 0 | 11 | 149 | 212 | 101 | iii |
| `chronos_bridge.rs` | 700 | 677 | 23 | 516 | 0 | 2 | 0 | 14 | 429 | 49 | 8 | i |
| `adjust.rs` | 1127 | 664 | 463 | 379 | 25 | 19 | 0 | 0 | 0 | 300 | 0 | ii |
| `print_gamut.rs` | 662 | 659 | 3 | 362 | 12 | 0 | 0 | 0 | 0 | 314 | 0 | ii |
| `river_realism.rs` | 854 | 646 | 208 | 318 | 43 | 12 | 0 | 0 | 0 | 255 | 0 | ii |
| `colour_import.rs` | 646 | 646 | 0 | 379 | 16 | 0 | 0 | 0 | 0 | 337 | 0 | ii |
| `city_state_bridge.rs` | 634 | 632 | 2 | 434 | 0 | 0 | 0 | 3 | 65 | 203 | 89 | iii |
| `journey_bridge.rs` | 1290 | 594 | 696 | 315 | 18 | 29 | 0 | 0 | 0 | 287 | 0 | ii |
| `timeline_bridge.rs` | 1174 | 572 | 602 | 295 | 10 | 20 | 0 | 0 | 0 | 247 | 0 | ii |
| `geojson_bridge.rs` | 599 | 564 | 35 | 316 | 0 | 1 | 0 | 3 | 292 | 12 | 0 | i |
| `label_bridge/style.rs` | 725 | 554 | 171 | 409 | 32 | 8 | 0 | 0 | 0 | 315 | 0 | ii |
| `llm_keystore_android.rs` | 615 | 553 | 62 | 377 | 13 | 3 | 0 | 0 | 5 | 325 | 0 | ii |
| `llm_bridge.rs` | 535 | 535 | 0 | 379 | 0 | 0 | 0 | 11 | 332 | 7 | 0 | i |
| `civ_tools_bridge.rs` | 997 | 535 | 462 | 239 | 16 | 33 | 0 | 0 | 0 | 224 | 0 | ii |
| `label_bridge/generate.rs` | 613 | 522 | 91 | 265 | 0 | 5 | 0 | 7 | 202 | 22 | 22 | i |
| `valley_shade.rs` | 904 | 513 | 391 | 247 | 1 | 19 | 0 | 0 | 0 | 228 | 0 | ii |
| `asset_store.rs` | 515 | 512 | 3 | 384 | 9 | 0 | 0 | 0 | 0 | 349 | 0 | ii |
| `region_edit_bridge.rs` | 498 | 498 | 0 | 392 | 0 | 0 | 0 | 5 | 336 | 14 | 20 | i |
| `annotation_undo.rs` | 636 | 472 | 164 | 256 | 40 | 8 | 0 | 0 | 0 | 181 | 0 | ii |
| `poi_bridge.rs` | 723 | 471 | 252 | 325 | 0 | 10 | 0 | 14 | 170 | 62 | 23 | iii |
| `geojson_apply.rs` | 893 | 465 | 428 | 248 | 10 | 14 | 0 | 0 | 0 | 214 | 0 | ii |
| `export_options.rs` | 457 | 457 | 0 | 233 | 33 | 0 | 0 | 0 | 0 | 167 | 0 | ii |
| `geology_save.rs` | 456 | 456 | 0 | 312 | 0 | 0 | 0 | 0 | 0 | 271 | 0 | ii |
| `erode_bridge.rs` | 695 | 452 | 243 | 164 | 0 | 8 | 0 | 3 | 106 | 46 | 0 | iii |
| `town_measures.rs` | 510 | 450 | 60 | 284 | 0 | 2 | 0 | 0 | 0 | 259 | 0 | ii |
| `conflict_bridge.rs` | 566 | 444 | 122 | 292 | 0 | 3 | 0 | 9 | 202 | 70 | 3 | i |
| `ops_bridge.rs` | 439 | 439 | 0 | 137 | 0 | 0 | 0 | 5 | 127 | 0 | 0 | i |
| `icon_bridge/generate.rs` | 522 | 438 | 84 | 249 | 1 | 4 | 0 | 2 | 95 | 23 | 111 | iii |
| `param_catalogue.rs` | 432 | 432 | 0 | 331 | 9 | 0 | 0 | 0 | 0 | 73 | 0 | ii |
| `annotation_bridge.rs` | 452 | 430 | 22 | 293 | 0 | 1 | 0 | 5 | 21 | 21 | 224 | iii |
| `colour_paint_bridge.rs` | 423 | 423 | 0 | 271 | 0 | 0 | 0 | 17 | 198 | 10 | 37 | i |
| `civ_religion_bridge.rs` | 555 | 419 | 136 | 280 | 0 | 4 | 0 | 5 | 187 | 65 | 0 | i |
| `print_sheet.rs` | 583 | 392 | 191 | 246 | 15 | 10 | 0 | 0 | 0 | 204 | 0 | ii |
| `substrate.rs` | 416 | 387 | 29 | 211 | 0 | 1 | 0 | 0 | 0 | 170 | 0 | ii |
| `ef9_bridge.rs` | 434 | 382 | 52 | 213 | 0 | 2 | 0 | 7 | 53 | 35 | 72 | iii |
| `label_bridge/style_api.rs` | 401 | 350 | 51 | 275 | 0 | 2 | 0 | 6 | 216 | 42 | 0 | i |
| `bake_bridge.rs` | 664 | 348 | 316 | 121 | 18 | 14 | 0 | 0 | 0 | 88 | 0 | ii |
| `vault_saf.rs` | 344 | 325 | 19 | 130 | 2 | 1 | 0 | 1 | 68 | 45 | 0 | iii |
| `info_tile.rs` | 540 | 288 | 252 | 166 | 12 | 8 | 0 | 0 | 0 | 112 | 0 | ii |
| `sea_live_bridge.rs` | 441 | 282 | 159 | 143 | 0 | 5 | 0 | 3 | 82 | 47 | 0 | iii |
| `label_bridge/line.rs` | 264 | 245 | 19 | 157 | 1 | 1 | 0 | 5 | 131 | 14 | 0 | i |
| `knowledge_service.rs` | 404 | 232 | 172 | 159 | 9 | 5 | 0 | 0 | 0 | 142 | 0 | ii |
| `river_straight.rs` | 303 | 228 | 75 | 159 | 10 | 3 | 0 | 0 | 0 | 137 | 0 | ii |
| `legacy_import.rs` | 311 | 222 | 89 | 154 | 0 | 4 | 0 | 0 | 0 | 146 | 0 | ii |
| `llm_models.rs` | 221 | 221 | 0 | 155 | 0 | 0 | 0 | 5 | 124 | 3 | 0 | i |
| `selection.rs` | 390 | 216 | 174 | 99 | 15 | 15 | 0 | 0 | 0 | 85 | 0 | ii |
| `label_bridge/auto.rs` | 211 | 211 | 0 | 146 | 0 | 0 | 0 | 7 | 122 | 0 | 12 | i |
| `undo_group_bridge.rs` | 300 | 210 | 90 | 89 | 3 | 6 | 0 | 3 | 45 | 33 | 0 | iii |
| `town_water.rs` | 291 | 206 | 85 | 123 | 0 | 2 | 0 | 0 | 0 | 40 | 52 | ii |
| `landmark_bridge.rs` | 374 | 194 | 180 | 72 | 11 | 10 | 0 | 0 | 0 | 68 | 0 | ii |
| `rock_detail_bridge.rs` | 183 | 183 | 0 | 112 | 0 | 0 | 0 | 4 | 84 | 0 | 16 | i |
| `llm_keystore.rs` | 234 | 183 | 51 | 111 | 6 | 2 | 0 | 0 | 0 | 97 | 0 | ii |
| `gen_watch.rs` | 216 | 182 | 34 | 108 | 8 | 1 | 0 | 0 | 0 | 84 | 0 | ii |
| `landmark_bridge/rejects.rs` | 233 | 172 | 61 | 40 | 0 | 3 | 0 | 2 | 29 | 3 | 0 | i |
| `river_meander.rs` | 270 | 168 | 102 | 87 | 4 | 6 | 0 | 0 | 0 | 83 | 0 | ii |
| `label_bridge/manager.rs` | 158 | 158 | 0 | 94 | 3 | 0 | 0 | 4 | 69 | 0 | 12 | i |
| `world_art.rs` | 315 | 151 | 164 | 110 | 6 | 6 | 0 | 0 | 0 | 97 | 0 | ii |
| `icon_bridge/brush.rs` | 144 | 144 | 0 | 49 | 0 | 0 | 0 | 3 | 15 | 0 | 24 | iii |
| `world_summary.rs` | 129 | 129 | 0 | 73 | 3 | 0 | 0 | 0 | 0 | 60 | 0 | ii |
| `campaign_bridge.rs` | 126 | 126 | 0 | 88 | 0 | 0 | 0 | 1 | 80 | 0 | 0 | i |
| `progress_bridge.rs` | 82 | 82 | 0 | 34 | 0 | 0 | 0 | 2 | 19 | 0 | 0 | i |
| `trace_bridge.rs` | 65 | 65 | 0 | 39 | 0 | 0 | 0 | 5 | 21 | 0 | 0 | i |
| `label_bridge/pick.rs` | 29 | 29 | 0 | 10 | 0 | 0 | 0 | 1 | 4 | 0 | 0 | i |
| `icon_bridge/pick.rs` | 27 | 27 | 0 | 12 | 0 | 0 | 0 | 1 | 6 | 0 | 0 | i |
| `zero_factions_tests.rs` | 369 | 0 | 369 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | - |
| `way_join_census.rs` | 531 | 0 | 531 | 0 | 0 | 2 | 2 | 0 | 0 | 0 | 0 | - |
| `way_drag_window_census.rs` | 157 | 0 | 157 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | - |
| `way_census.rs` | 1190 | 0 | 1190 | 0 | 0 | 14 | 10 | 0 | 0 | 0 | 0 | - |
| `wall_gap_census.rs` | 162 | 0 | 162 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | - |
| `town_river_census.rs` | 3931 | 0 | 3931 | 0 | 0 | 12 | 10 | 0 | 0 | 0 | 0 | - |
| `town_layout_bridge/tests/census.rs` | 244 | 0 | 244 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | - |
| `town_layout_bridge/tests.rs` | 320 | 0 | 320 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | - |
| `sea_site_census.rs` | 677 | 0 | 677 | 0 | 0 | 3 | 3 | 0 | 0 | 0 | 0 | - |
| `river_leg_current_census.rs` | 1283 | 0 | 1283 | 0 | 0 | 4 | 4 | 0 | 0 | 0 | 0 | - |
| `print_gamut_tests.rs` | 221 | 0 | 221 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | - |
| `peak_refit_harness.rs` | 1089 | 0 | 1089 | 0 | 0 | 7 | 7 | 0 | 0 | 0 | 0 | - |
| `lod_tile_bench.rs` | 169 | 0 | 169 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | - |
| `junction_timeline_tests.rs` | 148 | 0 | 148 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | - |
| `junction_census.rs` | 96 | 0 | 96 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | - |
| `g1_baseline.rs` | 1288 | 0 | 1288 | 0 | 0 | 6 | 5 | 0 | 0 | 0 | 0 | - |
| `fh_r2_baseline.rs` | 1454 | 0 | 1454 | 0 | 0 | 7 | 7 | 0 | 0 | 0 | 0 | - |
| `device_stage_bench.rs` | 331 | 0 | 331 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | - |
| `colour_import_tests.rs` | 704 | 0 | 704 | 0 | 0 | 23 | 0 | 0 | 0 | 0 | 0 | - |
| `city_state_bridge/tests.rs` | 222 | 0 | 222 | 0 | 0 | 5 | 1 | 0 | 0 | 0 | 0 | - |
| `bugsweep_seed707.rs` | 212 | 0 | 212 | 0 | 0 | 1 | 1 | 0 | 0 | 0 | 0 | - |
| `border_harness.rs` | 592 | 0 | 592 | 0 | 0 | 4 | 2 | 0 | 0 | 0 | 0 | - |
| `asset_store_tests.rs` | 327 | 0 | 327 | 0 | 0 | 9 | 0 | 0 | 0 | 0 | 0 | - |
| `asset_bridge_pins_tests.rs` | 174 | 0 | 174 | 0 | 0 | 6 | 0 | 0 | 0 | 0 | 0 | - |
| `asset_bridge_move_tests.rs` | 183 | 0 | 183 | 0 | 0 | 7 | 0 | 0 | 0 | 0 | 0 | - |
| `asset_bridge_ap89_tests.rs` | 380 | 0 | 380 | 0 | 0 | 10 | 0 | 0 | 0 | 0 | 0 | - |

### 5.1 Section sizes of `lib.rs` (31 280 lines; section boundaries read at the symbols, SLOC from `all.py`)

| section | lines | code LOC | SLOC |
|---|---|---|---|
| prelude, logger, `init` | 1-425 | 393 | 165 |
| `CivData` and the civ pipeline free fns (`compute_civilisation` 5457-6504, `civ_merge`, `civ_polity_move_plan`, `coarse_ocean_wind_fields`, `faction_economy_aggregates`) | 426-7188 | 3 530 | 1 491 |
| `WorldGen` struct | 7189-8318 | 1 130 | 140 |
| `IRefCounted::init` and helpers (`release_world` 8912, `absorb` 9079-9316) | 8319-9663 | 1 202 | 550 |
| primary `#[godot_api] impl WorldGen` | 9664-17136 | 7 473 | 3 310 |
| 13 secondary impl blocks | 17137-31281 | 13 474 | 7 615 |

`compute_civilisation` is 1 048 lines (519 SLOC), a free fn, Godot-free; its doc says it "must never read `self`" (so it is already shaped to be moved).
Other large Godot-free fns inside the boundary crate: `sample_bridge::debug_raster_with` 696 SLOC, `render::land_color` 390, `project_bridge::civ_from_project`
312, `render::render_biome_tile_rgba_water` 296, `lib::river_draws` 210 (a `WorldGen` method, class W), `vault_bridge::entity_values` 203 (W),
`lod_worker::digest` 198, `river_delta::delta_fans` 182, `knowledge_bridge::input` 175.

### 5.2 Mixed modules: where the gdext tokens sit (class iii)

Token lines = non-comment lines of the whole file that mention `Gd<`, a `Packed*Array`, `GString`, `Variant`, `Dictionary`, `Array<`, `Image::` or `ImageTexture`
(script `mixed.py`; includes test lines, so a slight over-count).

| module (class iii) | G sloc | F sloc | W sloc | gdext-type token lines (non-test, non-comment) | #[func] |
|---|---|---|---|---|---|
| `project_bridge.rs` | 1094 | 2125 | 52 | 46 | 17 |
| `export_raster.rs` | 694 | 248 | 132 | 42 | 18 |
| `urban_bridge.rs` | 564 | 300 | 124 | 59 | 11 |
| `bank_site.rs` | 463 | 464 | 454 | 20 | 15 |
| `civ_trade_bridge.rs` | 369 | 40 | 204 | 31 | 9 |
| `civ_military_bridge.rs` | 314 | 330 | 147 | 18 | 7 |
| `story_bridge.rs` | 285 | 106 | 236 | 10 | 9 |
| `river_stroke.rs` | 248 | 1031 | 0 | 19 | 19 |
| `town_layout_bridge.rs` | 211 | 357 | 270 | 28 | 12 |
| `context_pick_bridge.rs` | 187 | 527 | 60 | 27 | 7 |
| `poi_bridge.rs` | 170 | 62 | 23 | 19 | 14 |
| `name_style_bridge.rs` | 149 | 212 | 101 | 19 | 11 |
| `erode_bridge.rs` | 106 | 46 | 0 | 7 | 3 |
| `knowledge_bridge.rs` | 105 | 358 | 37 | 19 | 9 |
| `lod_sweep.rs` | 104 | 265 | 0 | 12 | 7 |
| `icon_bridge/generate.rs` | 95 | 23 | 111 | 8 | 2 |
| `sea_live_bridge.rs` | 82 | 47 | 0 | 8 | 3 |
| `vault_saf.rs` | 68 | 45 | 0 | 7 | 1 |
| `city_state_bridge.rs` | 65 | 203 | 89 | 9 | 3 |
| `ef9_bridge.rs` | 53 | 35 | 72 | 15 | 7 |
| `undo_group_bridge.rs` | 45 | 33 | 0 | 3 | 3 |
| `annotation_bridge.rs` | 21 | 21 | 224 | 3 | 5 |
| `icon_bridge/brush.rs` | 15 | 0 | 24 | 2 | 3 |

Reading the table: `project_bridge.rs` (2 125 F SLOC against 1 094 G) is the clearest leak: the `*Doc` serde structs, `civ_from_project` (312) and the
restore logic sit beside the `#[func]` shells. `river_stroke.rs` (1 031 F, 248 G) is a render-side rasteriser with 19 thin `#[func]`s.
`bank_site.rs` (464 F, 454 W, 463 G) is the one that owns threads (section 7). `context_pick_bridge.rs` (527 F) holds `nearest_polyline`/`point_segment`.

## 6. Where gdext types leak into code that otherwise computes

The brief asked for every place. I did not enumerate every line; I measured at the fn level and listed the structural ones.

1. **`WorldGen` itself** holds `Gd<ImageTexture>` fields, 8 of them (`grep -n 'Gd<ImageTexture>' lib.rs` inside the struct, 7189-8318), next to the engine state (`source`,
   `params`, `civ`, caches). 136 field lines, 32 `RefCell`, 47 `Cell<`, 1 `Mutex`. The texture handles are the fields I found that tie the struct to the main thread; I did not check that every other field is `Send` (UNVERIFIED; `wg_fields.txt` lists them).
2. **`build_*_texture` fns** in `lib.rs` (`build_color_texture` 13734, `build_territory_texture` 14263, `build_province_boundary_texture` 16032,
   `build_sculpt_preview_texture` 16900, `build_paint_preview_texture` 18468, `build_debug_texture` 25635): each is a long body that computes a byte buffer
   and ends in `Image::create_from_data(..., &PackedByteArray::from(bytes))` plus `ImageTexture::create_from_image`. `build_color_texture` alone is 194 SLOC and
   builds a whole `RenderCtx` (lakes, lithology, volcano index, colour paint, splat textures) in the boundary. The computing is Godot-free; only the last two calls are gdext.
3. **Dictionary shaping inside computing fns**: `urban_bridge::layout_dict` 313 SLOC, `civ_trade_flows` 220, `jp_compute` 169, `export_geojson` 138 build
   `VarDictionary`s field by field from engine structs. There is no DTO layer; the dictionary keys are the contract with the GDScript shell (section 9).
4. **`vault_bridge::entity_values`** (203 SLOC, W): reads `CivData` and answers the vault's registry keys, a Godot-free method kept in the boundary because it reads `CivData`.
5. **`llm_stream.rs`**: `prepare`/`prepare_params` (159/185 SLOC) build a `VarDictionary` result around `cartalith_llm` calls; the decisions are in `cartalith-llm`, the glue is thick.
6. **`PackedByteArray::from(Vec<u8>)` is a copy** (gdext copies on that conversion; UNVERIFIED in gdext's source, which is outside the allowed search roots), so every texture hand-off
   pays one extra full-buffer copy; relevant to `warm_render_caches` and the LOD tile hand-off. Measured? No.
7. **Whole (ii) modules are clean**: only the 2 `cfg(android)` lines in `llm_keystore_android.rs` mention gdext in the 53 files.
8. **Name-glob leaks.** A grep for `use godot::prelude::*` misses modules that get gdext through `use super::*` (`name_style_bridge.rs` is one). The per-fn token classification above does not.

## 7. Thread owners

| owner | where | what it is | note |
|---|---|---|---|
| generate worker | `godot-project/shell/engine_bridge.gd` `Thread.new()` at lines 1133 (`_worker`), 1291 (`_import_worker`), 3387 (`_open_warm_worker`), 7546 (`_region_new_world_worker`), 10822 (`_landmark_worker`), 10877 (`_landmark_refine_worker`) | **a Godot `Thread`, not a Rust thread**; it calls `WorldGen` `#[func]`s from a worker thread | while `generating`, the shell must call no other `#[func]`; the rule lives in GDScript (`_has("...")`, `generating` flag). gdext is built without `experimental-threads` (the doc at `llm_stream.rs` and `lib.rs`), so any Dictionary/Array/GString op there would panic. `generate_sized` returns plain `bool`; the worker touches no Variant except the scalar args. |
| `LodWorker` | `lod_worker.rs` (3 813 lines): `LodWorker`, `build_pool`, `static POOL: Mutex<PoolSlot>`, `shutdown_pool`, `shutdown_jobs`, `static LIVE_JOBS: AtomicUsize` | own `rayon::ThreadPool`; threads named `cartalith-lod-<i>`, spawned by hand so the JoinHandles are kept | `Arc<LodWorker>` is the only thing crossing; no `Gd`; a generation counter drops stale tiles; the pool has a `.panic_handler` that logs and drops the tile. One fn, `LodSnapshot::render_tile`, is the single tile colouriser for main and worker (doc: "identity by control flow"). |
| `spawn_tracked(name, f)` | `lod_worker.rs`; used by `bank_site.rs` (2 sites), `ef9_bridge.rs` and indirectly the LOD jobs | named `std::thread` plus a live-job count so a shutdown can wait | grep `spawn_tracked` |
| bank/markets pool | `bank_site.rs` | `rayon::ThreadPoolBuilder`, threads `cartalith-markers-{i}` | a second rayon pool |
| export session | `export_session.rs` | a band-render thread (`BandFeed`) and a closer thread, `sync_channel(0)` | Ruling AZ: render off the main thread |
| export stream | `export_stream.rs` | `cartalith-export-writer` | PNG/BigTIFF/JPEG encoder thread |
| generation watchdog | `gen_watch.rs` | `cartalith-gen-watch`; statics `CUR` (Mutex), `DEPTH`, `STALLS` | logs stalls; used by `generate_sized` via `gen_watch::begin` |
| engine rayon (global) | `cartalith_engine::ensure_thread_pool` called at `lib.rs` ~11716; `set_configured_thread_count` at ~10350 | the global rayon pool for generation | |
| LLM wire | `godot-project/shell/llm_wire.gd` (`Thread.new()` at line 85) | `HTTPClient` polling in GDScript | `llm_stream.rs` owns no thread and no socket |

Process-wide statics: `NEXT_STEP_ID` (`undo.rs` ~186), `COUNTER` (`llm_stream.rs` ~731, `Mutex<TokenCounter>`), `FIT_PPC_BITS`/`START_BITS`
atomics and `thread_local! SCALE_OVERRIDE` in `river_stroke.rs`, `STDERR_LOGGER`. Commands: `grep -rn -E 'thread::|spawn|ThreadPool|static [A-Z_]+:|thread_local' cartalith-godot/src`
(read, not exhaustively counted). UNVERIFIED: that no other Rust thread exists in `cartalith-godot`; I read the named sites only.

## 8. Shared mutable state in `WorldGen`

`WorldGen` is `#[class(base=RefCounted)]`, `lib.rs` 7189-8318 (struct) and `init` at ~8364; `wg_fields.txt` lists the 136 field lines.
It holds, by role: the world (`source: Option<WorldSource>` as `Generated(Box<WorldState>)` or `Loaded(save)`, `params`, `civ: Option<CivData>`, `gw`, `gh`,
`sea_level`, `map_width_km`, `world_epoch`, `world_origin`), history (undo/redo, a ledger, `bake` atlas state), editors (`sculpt`, `icons`, `civ_tools`, `paint`, `labels`, `infra`),
content stores (`vault: cartalith_vault::VaultSession`, `knowledge`, `landmark_store`, `pois`, `town_layouts`, `name_styles`), render inputs (`asset_pack`, `color_space`, the
`appearance` and ramp state), ~30 memo caches as `RefCell<Option<(String, Arc<...>)>>` (`river_*`, `bank_index`, `town_water`, `setback`, `valley_shade`,
`drawn_water`, `prewarm_*`, `LodCtxCache`), `lod_worker: Arc<LodWorker>` and `export_session`. Counts (`grep -c` over the struct block): 32 `RefCell`, 47 `Cell<`, 1 `Mutex`, 8 `Gd<ImageTexture>`.

Consequences, as read:
- Interior mutability on `&self` methods (every `build_*_texture` takes `&self` yet writes caches), so a `#[func]` that reads is not read-only. `WorldGen` is not `Sync`; the LOD
  worker design exists because of that (module header of `lod_worker.rs`).
- Invalidation is by hand: each cache has a key string or epoch (`world_epoch`, the cache's own fingerprint); `release_world` (8912) drops what a regenerate invalidates and its doc
  records that it **also drops user-authored `icons`, `labels`, `infra` and `paint`**, "the four names above are the list". That is a documented data-loss path, not fixed at this cut.
- The god object is also the save/load facade: `project_open` and `load_save` write into dozens of these fields.

## 9. How panics are kept from crossing the boundary

What the code does (read): `catch_unwind` appears in two places only, `lib.rs` ~9494 (`preview_checked`) and `llm_keystore.rs` ~216. The convention everywhere else is
return-a-Result: `{ok:false,"error":...}` dictionaries (`vault_bridge::err`, `LlmBridge`), `bool`, or `Option`. Headers of `vault_bridge.rs` and `llm_bridge.rs` state the rule ("a panic crossing the gdext
boundary takes the Godot process down"). The LOD pool has a `panic_handler`.

**The repository contradicts itself on what gdext does with a panic.** `lib.rs` ~212 and `lod_worker.rs` say gdext catches it; the doc near `lib.rs` ~8851 and the `vault_bridge.rs`/`llm_bridge.rs` headers say a panic ends the
process (`cartalith-rust-conventions`). gdext's source is outside my allowed search roots, so which is right is UNVERIFIED. Treat the safe reading (a panic is fatal) as the contract.

Sampled count of panic sites inside `#[func]` bodies (script `pan.py`: a `#[func]` body containing `.unwrap(`, `.expect(`, `assert!`, `panic!`, `unreachable!`): **16 of 929**. All 16 I opened are
guarded invariants (`.expect("checked above")` after a length test): `civ_trade_flows`, `civ_food_shed`, `civ_place_smelting`, `civ_salt_access`, `labels_generate` (5 sites), `tl_edit` (8 sites), `get_civ_date`,
`stale_stages`, `get_param_info`, `civ_polity_reassign`, `civ_promote_sphere` and the `label_*_set` fns. Index-like `name[` appears in 52 `#[func]` bodies by a crude regex; whether any can go out of range is UNVERIFIED. Non-func,
non-test `unwrap`/`expect`-like occurrences in the crate: 259 (script). I did not prove any one reachable from untrusted input.

## 10. Name-reached surface: which `#[func]`s the shell actually calls

Checks I ran (`reach2.py`, regenerating `reach_precise.json`):
1. Extract each `#[func]` name (928 of 929; one attribute's name was not captured by my parser).
2. Search for `\.name\b` or `"name"` or `'name'` in: `godot-project/shell/**/*.gd` (shell), `godot-project/tools/*.gd`, the 843 root `.gd` (840 are `_*_probe.gd`), other `.gd`, `.tscn`, `.tres`, `.cfg`,
   shaders, and `tasks.json` at `cartalith-native/docs/evidence/assistant-actions-ac0-2026-10-31/tools/tasks.json`. Comment-only lines excluded.
3. A first, looser pass searched the word token only; it gave 62 with no shell hit, the precise pass 64.
4. Dynamic dispatch. `grep -rn -E 'call\("|callv\(|has_method\(|_has\(|\.connect\(' shell/*.gd`: the shell's only dynamic call of an engine method is one `callv(op, args)` in `engine_bridge.gd` (~2481) over the literal
   list `COLOUR_PAINT_LAYER_OPS`. `_has(method)` (`engine_bridge.gd` 544) is a `world_gen.has_method` wrapper; the file has 727 `_has("` literals and 835 `world_gen.` references. The 62 `call(` hits whose first argument is
   not a string literal were **not reviewed one by one**: UNVERIFIED that none builds an engine method name from data.

Results:

| set | count |
|---|---|
| `#[func]`s with a precise shell reference | 864 |
| no shell reference | 64 |
| of those 64: **no reference anywhere** (shell, tools, probes, other, `.tscn`, `tasks.json`) | **14** |
| of those 64: only probes and/or tools | 50 (45 probe only; 3 probe and tools; 2 tools only) |

Class check: `WorldGen` 811 reached / 55 not; `LlmStream` 28 / 3; `LodSweepMetrics` 3 / 4 (a probe class); `Trace` 4 / 1; `WalkingSkeleton` 0 / 1.

**The 14 `#[func]`s with no reference in any `.gd`, `.tscn` or `tasks.json`** (a candidate list, not a deletion list; Rust-side tests may still call them): `chronos_bridge`: `timeline_export`, `timeline_imported_counts`;
`geojson_bridge`: `geojson_inspect`; `knowledge_bridge`: `knowledge_world_input_json`; `lib.rs`: `asset_pack_colour`, `route_join_ways` (a getter; its setter is probe-only);
`llm_stream`: `is_cancelled`, `is_finished`; `name_style_bridge`: `ns_can_undo_rename`; `ops_bridge`: `arc_label_line_width`; `river_stroke`: `set_river_deltas`, `set_river_meander`;
`rock_detail_bridge`: `rock_lod_detail`; `town_layout_bridge`: `town_frozen_count`. For 10 of them a Rust token search finds only the definition line; for `route_join_ways`, `is_cancelled`, `is_finished` and
`arc_label_line_width` the name collides with other Rust symbols, so I did not use Rust-side silence as evidence. `ops_bridge.rs`'s header already says "no caller", and `geojson_bridge.rs`'s header notes the same for part of it.
`llm_stream::is_cancelled`/`is_finished` may be reached by the wire in a way my string search missed: the doc says the wire thread "reads `is_cancelled`", yet no `.gd` match was found (UNVERIFIED which is right; one of the two is stale).

**The 50 probe/tools-only `#[func]`s** (kept for tests, not for the shell; they are an API a GUI replacement does not need): `bank_site::{drawn_river_crosses, bank_points_stats, market_points_stats, town_bank_census,
town_debug_json, bank_census, bank_snap_census}`; `export_raster::{export_image, export_session_finish, export_session_state}`; `knowledge_bridge::{knowledge_world_documents, knowledge_clear, knowledge_eval_prepare,
knowledge_gate_inputs, embeddings_request_body, embeddings_parse}`; `lib::{ping, as_premultiplied_bake, pack_trait_art_status, drawn_water_digest, valley_shade_stats, river_network_key, geology_digest,
set_route_join_ways, atlas_world_key, view3d_stats}`; `llm_stream::debug_record_usage`; `lod_sweep::{temporal, pops, holes, luma_diff}`; `project_bridge::{project_read_document, paint_document_json,
sculpt_document_json, asset_library_document_json, travel_library_document_json}` (names as printed by the script, approximate); `river_stroke::{river_field_stats, set_river_width_max_cells, river_comb,
river_delta_stats, debug_set_river_paint}`; `rock_detail_bridge::{set_rock_lod_detail, rock_lod_detail_stats, rock_lod_detail_active}`; `sea_live_bridge::sea_water_counts`;
`story_bridge::{journey_timeline_cache_stats, journey_timeline_cache_clear}`; `trace_bridge::is_on`; `vault_bridge::{vault_note_tags, vault_note_aliases}`. (`export_image` is the E3 banded-export entry the
shell does not call yet: its own doc says "no menu or dialog calls that yet".) Full per-name rows, with counts by location, are in `reach_precise.json`.

Reading for the refactor: the shell reaches 864 of 929 functions. A refactor that keeps every `#[func]` name and argument shape keeps the shell working; 14 names can be removed after a Rust-side check.
The shell reaches the engine **only** through `world_gen.<name>`, so the 864 names are the real boundary contract (plus the dictionary keys each returns).

## 11. Behavioural contracts

Each contract below is what I read in the cited symbol, with the depth said. "Not read" means exactly that.

### 11.1 `WorldGen` generate, open, save

- **`generate(seed, width_km, grid)` / `generate_sized(seed, width_km, gw, gh) -> bool`** (`lib.rs` 10530, 10564; read). Refuses (returns `false`, changes nothing) while the bake atlas is finalized
  (`self.bake.check(Mutation::Generation)`); clamps the grid to at least 4; resolves the peak (`resolve_peak`); `release_world()` (drops the outgoing world's caches and the four authored editors; clears undo/redo);
  `generate_terrain(&p)` in `cartalith-engine`; `absorb(ws, &p, seed, ORIGIN_GENERATED)` (237 lines: stores the field, builds `coarse_ocean_wind_fields`, stores the civ layer built by
  `compute_civilisation` (inferred from the `CivData` doc and the module layout; I read only the head of `absorb`), records `gpu_stages_used`). Wrapped in a `gen_watch::begin` span. Side effects: the whole `WorldGen` state. Error case: returns `false` only for the finalized-atlas refusal.
  A panic inside would not be caught. **Called from a Godot `Thread`.**
- **`generate_world_structure_sized(seed, width_km, gw, gh, archetype)`** (11553): the archetype path, same `absorb`; body not read.
- **`import_heightmap`** (10617): returns `false` on any error and leaves the old world (doc, read); same `absorb` with `ORIGIN_IMPORTED`.
- **`load_save(path)`** (11709) and **`save_project`** (12067): the flat `.zip` and the project tree (`SAVEFILE_COMPAT.md`); known from `PROGRAM_OUTLINE.md` 4.6 and the signatures, **bodies not read**. `lib.rs` 12112 shows a
  `cartalith_io::write_atomic` call in the save path.
- **`project_save` / `project_save_with_documents` / `project_open`** (`project_bridge.rs` 3643, 3688, 4223; `project_open` is a 453-line `#[func]`). Outputs: `{ok, documents, layout, warnings, restored, ...}`;
  `ENGINE_OWNED_SLOTS` are written from engine state, `drafts/paint.json`, `drafts/sculpt.json`, `library/assets.json`, `library/travel.json` are caller-supplied text. Atomic write via `cartalith_io`. `civ_from_project`
  (312 SLOC) rebuilds `CivData` from the documents; `install_reopened_world` (lib.rs ~9055) sets the grid, `stages`, epoch, forced lakes, colour-paint rescale. Read: signatures, headers, slot lists; bodies not read.

### 11.2 `params`

`params.rs` (2 900+ lines, read: header, `Kind`, `Value`, `Outcome`, `ParamSpec`, `defaults`, `set`; skimmed the rest). Godot-free; included by 8 test targets.
- **`PARAMS: &[ParamSpec]`**: 200 rows (`sed -n 630,1775p params.rs | grep -c '^\s*ParamSpec {'`). Row: dotted key, group, `Kind` (Bool, Int, Float), min, max, step, label, unit, `reference_control` (the HTML control id or empty), `get_fn`, `set_fn`.
- **`defaults()`**: starts from `WorldParams::defaults(0,0,0)` and turns on the owner-ruled divergences (craters physical model, volcano transform exclusion, `jp_river_current_im`, `jp_hull_table_io`,
  `jp_hull_pax_io`, `jp_river_reading_ki`, `founding_year`). It deliberately differs from the engine's own `WorldParams::defaults`, which stays the golden baseline.
- **`NOT_OFFERED`**: 46 keys (script count of quoted strings in the constant) that keep a row but have no control (`get_param_info` marks them `offered:false`).
- **`LOADS_WHEN_ABSENT`**: 102 `(key, Value)` rows: what an old save loads for a key it lacks (generation rules load OFF, except `integrate_drainage`, which loads ON by Ruling BW item 4).
- **`set(p, key, Value) -> Outcome`**: unknown key, wrong type or non-finite number is `Rejected` (nothing stored); an `Int` is rounded; a value out of `[min,max]` is clamped; stored value differing from the input is `Clamped`. No panic path read.
- Also here: `save_state`, `world_key_state` (what the atlas key hashes), `apply_saved_state`, `restore_new_world_rules`, `invalidates(key) -> Option<PipelineStage>` (the staleness map).
- The `#[func]` side: `get_params` (9697) returns current state; `set_params` (9788) refuses the whole call when the bake atlas is finalized, applies key by key through `params::set`, clears `peak_auto` when `peak_m` is typed, and marks the staleness graph (SG-03). `reset_params` (9989).

### 11.3 Render, the map raster path

`render.rs` (16 764 lines, 15 846 code, 5 340 F SLOC; **not read in full**). Godot-free, included by 4 test targets. Inputs: the height, temperature, rainfall and flow fields, a `TerrainAppearance`,
and a `RenderCtx` built by `RenderCtx::with_appearance_split(...).with_lakes().with_water_detail().with_lithology().with_volcanoes().with_map_scale_forced().with_colour_paint()`. Output: RGB(A) `Vec<u8>`.
Entry points seen: `land_color` (390 SLOC, the per-pixel material), `cell_color`/`cell_color_river` (grid), `render_biome_tile_rgba{,_padded,_rivers,_water}` (LOD tiles), `bake_rect`, `bake_and_finish`,
`bake_export_band` (export), `hillshade_raster`, `finish_rgb` (the colour-space stage shared by screen and export). `WorldGen::build_color_texture` (`lib.rs` 13734) builds the context, calls the renderer, and also
builds `river_color_texture` and `river_field_tex`/`river_detail_tex` as a side effect (stored in `RefCell`s); returns `None` before the first generate. Row-parallel with `par_chunks_mut`; bytes are the serial loop's whatever the schedule (doc).

### 11.4 LOD worker and tile synthesis

`lod_worker.rs` (3 813 lines, header and signatures read). Inputs: a `SnapshotInputs` (owned or `Arc`'d fields, appearance, ink, splat, lithology) built on the main thread (`WorldGen::lod_snapshot_inputs`, `with_landmark_inputs`
for landmark tiles). `LodWorker::prepare(key, make)` returns a `PrepareState` and builds the `LodSnapshot` off-thread; `install`, `request(z,col,row,max_in_flight)`, `request_conformed`, `request_info`, `request_relief`, `take_ready(max)`
(main thread polls, uploads the `ImageTexture`), `invalidate()` bumps the generation so stale tiles are dropped on landing, `seed(StoredPyramid)` pre-loads tiles stored in the project's `cartography/tiles/`.
`LodSnapshot::render_tile(z,col,row) -> Option<(Vec<u8>,w,h)>` is the single tile colouriser; `PLAIN_TILE_CACHE = 8` plain tiles. Error cases: a tile with no snapshot returns `None`; a panicking job is logged and dropped by the pool's `panic_handler`.
Determinism claim (doc): a worker tile is byte-identical to a main-thread one, asserted by `worker_and_main_thread_tiles_are_byte_identical`. `lod_bridge.rs` holds `synthesize_tile_rgba*` (including the `_and_relief` for the 3D drape), `info_tile.rs` the information-view tiles. `ef9_bridge.rs` the continuous-LOD (EF-9) boost path. Bodies not read.

### 11.5 Export (raster and session)

`export_raster.rs` (header read) holds the `#[func]`s: `export_raster_widths`, `export_print_sheet`, `export_raster_estimate`, `export_image_estimate`, `export_image` (the E3 banded export through `export_options.rs` and `export_stream.rs`),
`export_session_begin/submit_tile/finish/close/abort/state/poll` (the E4 overlay session), `export_heightmap_png`, `export_raster_png`, `export_layer_previews`, `export_channel_atlas`.
Every picture PNG is colour-tagged (one `sRGB` chunk by default, or an embedded Display P3 ICC `iCCP` when `color_space` says so; the BigTIFF refuses Display P3). The output file is written with `cartalith_io::write_atomic` (`export_raster.rs` 945, 1234, 1668).
`export_session.rs` takes an `ExportSnapshot` of everything the terrain render reads at `begin` (owned, `Arc` bumps), so a later edit cannot reach the export; a `BandFeed` thread renders the bands in order; `poll` says whether the next band is ready; the caller submits that band's overlay tiles;
`ExportSessionCore` composites them over the terrain (`composite_premul_over`) and feeds `BandSink`. Peak memory is one band, not the image. File bytes do not depend on the band size (asserted by `tests/render_it/export_stream.rs`).
Error case: strings in `{ok:false, error}`. The shell calls `export_session_*` (`engine_bridge.gd` has `_export_session_gate`). Bodies of the `#[func]`s not read.

### 11.6 The vault bridge

`vault_bridge.rs` (87 `#[func]`, header read). `cartalith-vault` owns Markdown, sections, links; this file adds the `WorldGen::entity_values` registry reader and wraps each call in `{ok, error[, kind]}` (`err`, `err_kind`; `kind` is
`"conflict"` etc. for the editor's keep-mine/take-theirs choice). The link store is project-scoped: `project_bridge` writes `self.vault.store.to_json()` to the slot `vault.json`; `load_save` clears `vault.store.links` first. The shell keeps only the device binding in
`user://markdown_vault.json`. `vault_saf.rs` adapts a GDScript handler (a `Callable` dispatcher of `{op,args}`) into `VaultProvider` for Android storage; it does no Android work itself. `.cartalith/maps` snapshots at `vault_bridge.rs` ~1104. The vault write recipe
(`FsVault::write` in `cartalith-vault/src/provider.rs`, `.cartalith-tmp` sibling then rename) is its own, not `cartalith_io::write_atomic`.

### 11.7 The LLM stream and bridge

`LlmBridge` (11 funcs, `llm_bridge.rs`): reads the real environment and credential store (`OsKeyStore` in `llm_keystore.rs`, Windows Credential Manager or Android JNI) and hands them to pure `cartalith_llm` functions; the key never comes back (only a masked form).
`LlmStream` (31 funcs, `llm_stream.rs`): `prepare`/`prepare_params` run the gate and build the request, returning where to connect and what to send (a refused gate returns a reason and no connection data); `on_head`/`on_chunk`/`on_end` feed wire bytes to `cartalith_llm::StreamSession` and return decoded
events as dictionaries; `cancel`; a process-wide `COUNTER` and a one-retry budget kept in Rust. State: `Mutex<Inner>` (session, budget, retry flag, params-flow state). It owns no thread and no socket; the wire is `llm_wire.gd` on a Godot `Thread`, which only polls `HTTPClient` and queues raw bytes for the main thread.
Absent means absent (no `0`/`""` stand-ins). No network in Rust. Error text passes the session `Redactor`.

## 12. Data-compatibility touchpoints (proposal 3.2 item 3), Rust side

Where the Rust side reads or writes each thing a refactor must keep compatible. `cartalith_io::project::DOCUMENT_SLOTS` is the authority for the slot list.

| thing | Rust symbol / file | what it does | verified how |
|---|---|---|---|
| project tree documents (`entities/*.json`, `annotations/*.json`, `history/*.json`, `library/*.json`, `drafts/*.json`, `appearance*.json`, `vault.json`, `assistant/conversation.json`) | `cartalith_io::project::DOCUMENT_SLOTS`; `project_bridge.rs` (`ENGINE_OWNED_SLOTS`, `SLOT_*`, 21+ serde `*Doc` structs, `project_save`, `project_save_with_documents`, `project_open`) | engine-owned slots written from state; caller-owned slots (`drafts/paint.json`, `drafts/sculpt.json`, `library/assets.json`, `library/travel.json`) passed through as text | opened the slot lists and the signatures |
| `entities/town_layouts.json` | `town_layout_bridge::SLOT`; `cartalith-civ::town_freeze` (`fnv1a64` fingerprint) | written only when a town is frozen | header and the SLOT constant |
| pins and POIs | `poi_bridge.rs`; `PoisDoc`; `annotations/pois.json` | save and restore | grep, not read in full |
| timeline | `chronos_bridge.rs`; `TimelineDoc`; `history/timeline.json`; `cartalith-vault/src/{timelines,chronos}.rs` and `EventsDoc` (vault/timelines.rs ~942) | the year strip and vault timelines are fed from separate documents | grep |
| vault notes | `vault_bridge.rs`; `cartalith-vault` `FsVault`; `vault.json` (links); `.cartalith/maps` | notes live in the user's vault folder, links in the project | opened headers |
| colour paint | `colour_paint_bridge.rs`; `cartalith-spatial::colour_paint` `ColourPaintDoc` (~256); `appearance_paint.json` | marks in map kilometres | grep |
| asset library | `asset_store.rs` (`LibraryStore`, `index.json` + `img/<16hex>-<w>x<h>.png`, `cartalith_io::write_atomic`, a legacy `custom_pins.zip` migration); `asset_bridge.rs` | per-device store, not in the project | header read |
| export presets | `export_options.rs` (`appearance_preset_document`, `parse_appearance_preset`, `read_appearance_preset`, `parse_preset_style`); `lib.rs` `save_appearance_preset(path, name)` 13439, `save_appearance_preset_styled`, `load_appearance_preset` 13517, `peek_*` | the "saved look" is a JSON file at a path the shell picks; the Rust side does not know where presets live | symbols located; the on-disk location is shell-decided, UNVERIFIED which folder |
| `DccSettings` / `user://cartalith_settings.cfg` | **none on the Rust side.** The shell's `dcc_settings.gd` owns it (header: a `ConfigFile` at `user://cartalith_settings.cfg`, with `.bak.cfg` copies). `grep -rn -E 'cartalith_settings\|CARTALITH_CONFIG_PATH\|ConfigFile\|user://' cartalith-native/crates --include=*.rs` found nothing relevant | Rust receives every setting as a `#[func]` argument | grep |
| Android storage | `vault_saf.rs` (SAF via a GDScript handler), `llm_keystore_android.rs` (JNI, `get_user_data_dir`), `asset_store.rs` | | headers |
| env reads | `RUST_LOG`, the LLM key-source env var (`llm_bridge.rs`), `bank_site.rs` `env(k,d)` knobs, `CARTALITH_TRACE` (`cartalith-trace`) | | grep, not exhaustive |
| atomic writes | `cartalith_io::write_atomic` (asset store, exports, `lib.rs` save); vault's own `.cartalith-tmp` recipe; `export_stream` writer | two recipes for one job | grep `write_atomic`, `.cartalith-tmp` |
| hash-keyed identity | the atlas key `cartalith_io::atlas::fnv1a32_hex` (the JS `worldKey`), `town_freeze::fnv1a64`, the asset-store content hash (section F1 of the similarity file) | a change to any of these changes saved keys | opened |

The save-document schema lives in the **boundary crate**: serde derive lines per crate (`grep -rn -E 'derive\(.*(Serialize|Deserialize)' crates/<c>/src | wc -l`): godot 80, knowledge 44, spatial 22, vault 18, assets 13, io 8;
civ, engine and terrain 0. So `CivData` has no serde of its own; the field-by-field mapping is in `project_bridge.rs`.

## 13. Dead-code candidates in the small crates

Method (`dead_small.py`): for each `pub fn` in the crate, count word-token uses in non-test, non-comment code of the whole workspace; report 0. Then a second pass to separate "used only in tests" from "no use anywhere". **Token-based; a name used through a macro,
a trait impl, a `pub use` alias, or a string would be missed or double counted.** It does not look at `#[cfg(test)]`-gated callers beyond the file-name filter.

| crate | pub fns with zero non-test uses | of which no use anywhere |
|---|---|---|
| `cartalith-assets` | 1 (`lineart::working_image`) | 0 |
| `cartalith-knowledge` | 20 | 1 (`vault::spawn_build`) |
| `cartalith-llm` | 10 | 1 (`place_vault::plan_json`) |
| `cartalith-vault` | 4 | 0 |
| `cartalith-trace`, `-llm-loopback` | 0 | 0 |
| total | 35 | 2 |

Examples (test-only): knowledge `bm25::FIELD_NAMES`, `embed::{texts_to_send, plan_embedding, consent_text}`, `eval::{build_fixture, MIN_QUESTIONS}`, `gate::evaluate`, `live_eval::{aggregate, parse_jsonl, render_report}`, `rerank::evaluate_rerank`,
`search::doc_count`, `vault::{chunk_count, chunks_of}`, `world::WORLD_RELATIONS`, `model::vault_note_id`; llm `actions::derived_desc_count`, `note::has_model_block`, `params_flow::{action_ledger, queries_offered, answer_pending}`,
`settings::run_authorized_chat`, `stream::cancel_handle`, `transport::reply_then_fail`; vault `export::{map_radius, map_field}`, `notelinks::rename_plan`, `timelines::badge_count`.

Visibility only, same method: `pub` definitions with no use outside their crate: assets 147 of 381, knowledge 117 of 251, llm 277 of 641, vault 115 of 382, trace 3 of 11. Some are used by the crates' own `tests/` and need `pub`; UNVERIFIED how many.

`allow(dead_code)`: `cartalith-godot` 178 (section 2), small crates 0. `#[func]`s with no reference: section 10 (14).

## 14. Per-module tables, small crates

Same columns and same script (`all.py`), largest first; "code" excludes test regions.

### cartalith-llm

| file | LOC | code | test | pub | #[test] | #[ignore] |
|---|---|---|---|---|---|---|
| `src/actions.rs` | 1323 | 1273 | 50 | 48 | 3 | 0 |
| `src/place_facts.rs` | 1469 | 1205 | 264 | 28 | 13 | 0 |
| `src/catalogue.rs` | 1247 | 1183 | 64 | 45 | 11 | 0 |
| `src/edit_actions.rs` | 1591 | 1063 | 528 | 50 | 25 | 0 |
| `src/params_flow.rs` | 1848 | 1008 | 840 | 44 | 31 | 0 |
| `src/profiles.rs` | 1155 | 926 | 229 | 43 | 28 | 0 |
| `src/knowledge_tools.rs` | 1184 | 885 | 299 | 37 | 12 | 0 |
| `src/action_tools.rs` | 871 | 871 | 0 | 47 | 0 | 0 |
| `src/view_actions.rs` | 971 | 720 | 251 | 29 | 13 | 0 |
| `src/query.rs` | 1078 | 693 | 385 | 29 | 16 | 0 |
| `src/models.rs` | 664 | 664 | 0 | 31 | 0 | 0 |
| `src/prompt.rs` | 909 | 605 | 304 | 19 | 16 | 0 |
| `src/openai.rs` | 508 | 508 | 0 | 19 | 0 | 0 |
| `src/anthropic.rs` | 671 | 502 | 169 | 8 | 8 | 0 |
| `src/settings.rs` | 863 | 430 | 433 | 16 | 14 | 0 |
| `src/grounding.rs` | 500 | 391 | 109 | 3 | 9 | 0 |
| `src/place_vault.rs` | 536 | 379 | 157 | 18 | 10 | 0 |
| `src/host.rs` | 447 | 301 | 146 | 7 | 10 | 0 |
| `src/keystore.rs` | 342 | 264 | 78 | 15 | 4 | 0 |
| `src/stream.rs` | 406 | 255 | 151 | 14 | 9 | 0 |
| `src/presets.rs` | 374 | 243 | 131 | 9 | 7 | 0 |
| `src/transport.rs` | 279 | 222 | 57 | 14 | 3 | 0 |
| `src/gpu.rs` | 340 | 217 | 123 | 9 | 7 | 0 |
| `src/action_run.rs` | 263 | 162 | 101 | 8 | 7 | 0 |
| `src/sse.rs` | 214 | 139 | 75 | 7 | 6 | 0 |
| `src/error.rs` | 123 | 123 | 0 | 3 | 0 | 0 |
| `src/note.rs` | 202 | 118 | 84 | 9 | 7 | 0 |
| `src/secret.rs` | 115 | 115 | 0 | 8 | 0 | 0 |
| `src/session.rs` | 109 | 109 | 0 | 2 | 0 | 0 |
| `src/counter.rs` | 168 | 106 | 62 | 9 | 3 | 0 |
| `src/lib.rs` | 103 | 101 | 2 | 34 | 0 | 0 |
| `src/prepare.rs` | 293 | 97 | 196 | 5 | 8 | 0 |
| `src/retry.rs` | 116 | 68 | 48 | 6 | 3 | 0 |
| `src/event.rs` | 46 | 46 | 0 | 2 | 0 | 0 |
| `src/request.rs` | 60 | 32 | 28 | 1 | 1 | 0 |
| `src/action_tools_tests.rs` | 310 | 0 | 310 | 0 | 9 | 0 |
| `tests/llm_it/ac1_static_sources.rs` | 183 | 0 | 183 | 0 | 3 | regenerate_static_sources |
| `tests/llm_it/llm1_bars.rs` | 463 | 0 | 463 | 0 | 20 | 0 |
| `tests/llm_it/llm3_live_fixtures.rs` | 123 | 0 | 123 | 0 | 3 | 0 |
| `tests/llm_it/llm4_bars.rs` | 188 | 0 | 188 | 0 | 8 | 0 |
| `tests/llm_it/main.rs` | 14 | 0 | 14 | 0 | 0 | 0 |
| `tests/llm_it/models_wires.rs` | 392 | 0 | 392 | 0 | 19 | 0 |
| `tests/llm_it/no_network.rs` | 91 | 0 | 91 | 0 | 2 | 0 |

### cartalith-llm-loopback

| file | LOC | code | test | pub | #[test] | #[ignore] |
|---|---|---|---|---|---|---|
| `src/lib.rs` | 11 | 11 | 0 | 0 | 0 | 0 |
| `tests/loopback.rs` | 499 | 0 | 499 | 0 | 8 | 0 |

### cartalith-assets

| file | LOC | code | test | pub | #[test] | #[ignore] |
|---|---|---|---|---|---|---|
| `src/library.rs` | 1866 | 1607 | 259 | 55 | 19 | 0 |
| `src/lineart.rs` | 1502 | 1154 | 348 | 47 | 18 | 0 |
| `src/manifest.rs` | 1077 | 951 | 126 | 24 | 12 | 0 |
| `src/placement.rs` | 1009 | 662 | 347 | 15 | 20 | 0 |
| `src/folder_import.rs` | 856 | 659 | 197 | 19 | 8 | 0 |
| `src/scatter.rs` | 845 | 587 | 258 | 14 | 17 | 0 |
| `src/raster.rs` | 993 | 581 | 412 | 15 | 23 | 0 |
| `src/slicer.rs` | 900 | 570 | 330 | 31 | 22 | 0 |
| `src/manual.rs` | 1126 | 554 | 572 | 29 | 31 | 0 |
| `src/pack_import.rs` | 662 | 517 | 145 | 12 | 9 | 0 |
| `src/refine.rs` | 580 | 418 | 162 | 25 | 8 | 0 |
| `src/slots.rs` | 570 | 416 | 154 | 25 | 9 | 0 |
| `src/pack_report.rs` | 603 | 375 | 228 | 13 | 7 | 0 |
| `src/archive.rs` | 581 | 366 | 215 | 8 | 10 | 0 |
| `src/near_dupes.rs` | 675 | 323 | 352 | 12 | 9 | 0 |
| `src/pack_diff.rs` | 386 | 277 | 109 | 13 | 4 | 0 |
| `src/lib.rs` | 218 | 218 | 0 | 20 | 0 | 0 |
| `src/ordered_map.rs` | 234 | 170 | 64 | 13 | 4 | 0 |
| `src/seamless.rs` | 299 | 141 | 158 | 3 | 5 | 0 |
| `src/coast.rs` | 278 | 138 | 140 | 3 | 8 | 0 |
| `src/pins.rs` | 54 | 38 | 16 | 5 | 1 | 0 |
| `examples/lineart_frames.rs` | 95 | 0 | 95 | 0 | 0 | 0 |
| `tests/assets_it/golden_parity_library.rs` | 563 | 0 | 563 | 0 | 32 | 0 |
| `tests/assets_it/golden_parity_manual_icons.rs` | 518 | 0 | 518 | 0 | 7 | 0 |
| `tests/assets_it/golden_parity_pack_manifest.rs` | 575 | 0 | 575 | 0 | 9 | 0 |
| `tests/assets_it/golden_parity_pack_zip.rs` | 283 | 0 | 283 | 0 | 4 | 0 |
| `tests/assets_it/golden_parity_placement.rs` | 446 | 0 | 446 | 0 | 11 | 0 |
| `tests/assets_it/golden_parity_raster.rs` | 144 | 0 | 144 | 0 | 2 | 0 |
| `tests/assets_it/golden_parity_scatter_rules.rs` | 655 | 0 | 655 | 0 | 11 | 0 |
| `tests/assets_it/golden_parity_slicer.rs` | 540 | 0 | 540 | 0 | 5 | 0 |
| `tests/assets_it/golden_parity_zip_store.rs` | 173 | 0 | 173 | 0 | 5 | 0 |
| `tests/assets_it/hardening_asset_db.rs` | 252 | 0 | 252 | 0 | 7 | 0 |
| `tests/assets_it/hardening_v1_27.rs` | 282 | 0 | 282 | 0 | 4 | 0 |
| `tests/assets_it/lineart_ap10.rs` | 283 | 0 | 283 | 0 | 8 | 0 |
| `tests/assets_it/main.rs` | 20 | 0 | 20 | 0 | 0 | 0 |

### cartalith-vault

| file | LOC | code | test | pub | #[test] | #[ignore] |
|---|---|---|---|---|---|---|
| `src/lib.rs` | 3332 | 1659 | 1673 | 85 | 41 | 0 |
| `src/notelinks.rs` | 1274 | 1272 | 2 | 27 | 0 | 0 |
| `src/timelines.rs` | 1200 | 1198 | 2 | 47 | 0 | 0 |
| `src/links.rs` | 1857 | 1050 | 807 | 45 | 19 | 0 |
| `src/template.rs` | 1197 | 835 | 362 | 28 | 20 | 0 |
| `src/chronos.rs` | 1187 | 650 | 537 | 19 | 28 | 0 |
| `src/provider.rs` | 756 | 569 | 187 | 20 | 8 | 0 |
| `src/backlinks.rs` | 556 | 554 | 2 | 31 | 0 | 0 |
| `src/markdown.rs` | 768 | 518 | 250 | 14 | 17 | 0 |
| `src/embed.rs` | 996 | 499 | 497 | 19 | 20 | 0 |
| `src/frontmatter.rs` | 677 | 494 | 183 | 7 | 8 | 0 |
| `src/noteedit.rs` | 544 | 401 | 143 | 10 | 9 | 0 |
| `src/export.rs` | 526 | 279 | 247 | 9 | 7 | 0 |
| `src/private.rs` | 432 | 275 | 157 | 11 | 7 | 0 |
| `src/block.rs` | 371 | 265 | 106 | 11 | 7 | 0 |
| `src/textscan.rs` | 307 | 229 | 78 | 0 | 6 | 0 |
| `src/suggest.rs` | 231 | 152 | 79 | 5 | 4 | 0 |
| `src/gif.rs` | 318 | 146 | 172 | 10 | 9 | 0 |
| `src/backlinks/tests.rs` | 441 | 0 | 441 | 0 | 18 | 0 |
| `src/notelinks/tests.rs` | 611 | 0 | 611 | 0 | 32 | 0 |
| `src/timelines/tests.rs` | 627 | 0 | 627 | 0 | 32 | ct0_corpus_pass_over_a_real_vault |

### cartalith-knowledge

| file | LOC | code | test | pub | #[test] | #[ignore] |
|---|---|---|---|---|---|---|
| `src/world.rs` | 1227 | 1088 | 139 | 23 | 7 | 0 |
| `src/eval.rs` | 1037 | 1009 | 28 | 41 | 2 | 0 |
| `src/search.rs` | 944 | 745 | 199 | 36 | 11 | 0 |
| `src/vault.rs` | 846 | 625 | 221 | 28 | 8 | 0 |
| `src/live_eval.rs` | 748 | 518 | 230 | 18 | 13 | 0 |
| `src/embed.rs` | 648 | 506 | 142 | 41 | 9 | 0 |
| `src/gate.rs` | 543 | 413 | 130 | 13 | 6 | 0 |
| `src/rerank.rs` | 539 | 408 | 131 | 20 | 7 | 0 |
| `src/bm25.rs` | 357 | 241 | 116 | 19 | 7 | 0 |
| `src/tokenize.rs` | 161 | 113 | 48 | 4 | 4 | 0 |
| `src/model.rs` | 140 | 103 | 37 | 8 | 3 | 0 |
| `src/lib.rs` | 33 | 33 | 0 | 11 | 0 | 0 |
| `examples/misses.rs` | 26 | 0 | 26 | 0 | 0 | 0 |
| `examples/rk11_trials.rs` | 41 | 0 | 41 | 0 | 0 | 0 |
| `examples/rk8_report.rs` | 47 | 0 | 47 | 0 | 0 | 0 |
| `examples/rk9_gate.rs` | 82 | 0 | 82 | 0 | 0 | 0 |
| `tests/knowledge_it/knowledge_embed.rs` | 142 | 0 | 142 | 0 | 4 | 0 |
| `tests/knowledge_it/knowledge_eval.rs` | 360 | 0 | 360 | 0 | 13 | 0 |
| `tests/knowledge_it/knowledge_graph.rs` | 133 | 0 | 133 | 0 | 3 | 0 |
| `tests/knowledge_it/knowledge_scale.rs` | 136 | 0 | 136 | 0 | 1 | cold_build_and_query_latency_at_2k_5k_10k_notes |
| `tests/knowledge_it/main.rs` | 13 | 0 | 13 | 0 | 0 | 0 |
| `tests/knowledge_it/no_network.rs` | 52 | 0 | 52 | 0 | 3 | 0 |

### cartalith-trace

| file | LOC | code | test | pub | #[test] | #[ignore] |
|---|---|---|---|---|---|---|
| `src/lib.rs` | 465 | 419 | 46 | 11 | 4 | 0 |
| `tests/roundtrip.rs` | 59 | 0 | 59 | 0 | 1 | 0 |

Largest modules of the small crates, for the reader in a hurry: llm `params_flow.rs` 1 848, `edit_actions.rs` 1 591, `place_facts.rs` 1 469; assets `library.rs` 1 866; vault `lib.rs` 3 332 and `links.rs` 1 857; knowledge `world.rs` 1 227; trace `lib.rs` 465.
(These are LOC, from the module tables below.)

## 15. Top logic that should move out of the boundary crate (candidates, for the plan, not a decision)

All names are inside `cartalith-godot`; the target is my suggestion and the proposal's own plan decides.

| logic | where | code LOC (class) | candidate target | blocker I can see |
|---|---|---|---|---|
| the renderer (the whole material path, hillshade, finishing, bake, tile and band render) | `render.rs` 15 846, `pack.rs`, `adjust.rs`, `print_gamut.rs`, `print_sheet.rs`, `colour_import.rs`, `valley_shade.rs`, `volcano_look.rs`, `river_field.rs`, `river_delta.rs`, `river_realism.rs`, `river_straight.rs`, `river_meander.rs`, `world_art.rs`, `substrate.rs` | roughly 30 000 (ii) | a new render crate (render and export), or `cartalith-terrain`'s render module | `render.rs` is already compiled standalone by tests, so it is cut-ready; the `allow(dead_code)` and the `crate::` references need unpicking |
| the export pipeline | `export_stream.rs`, `export_session.rs`, `export_options.rs`, `info_tile.rs` | about 6 500 (ii) | the same render crate | `export_session.rs` takes `crate::lod_worker` types |
| the LOD worker and tile synthesis | `lod_worker.rs` 3 813, `lod_bridge.rs`, `ef9_bridge.rs` (iii) | about 5 000 | the render crate | owns the rayon pool and statics; `info_tile` and `lod_bridge` are mutually referenced |
| the civilisation pipeline driver | `compute_civilisation` (1 048 lines), `CivData`, `civ_merge`, `faction_economy_aggregates`, the `civ_*_bridge` computations | about 3 500 in `lib.rs` plus the (iii) bridges | `cartalith-civ` | `CivData` is defined here and reached by 48 modules; the function is already free of `self` |
| the project save schema and restore | `project_bridge.rs` (6 940 code, 2 125 F SLOC), `town_layout_bridge.rs`, `geology_save.rs`, `legacy_import.rs`, `undo.rs` | about 9 000 | `cartalith-io` (documents) with `cartalith-civ` DTO mapping | the `*Doc` structs are serde-only; civ has no serde, so the mapping needs a home; this is the save-compat risk surface |
| parameter table and catalogue | `params.rs`, `param_catalogue.rs` | about 3 800 (ii) | `cartalith-engine` (it is a typed view of `WorldParams`) | `NOT_OFFERED` and `reference_control` carry GUI facts; the assistant catalogue depends on both |
| knowledge and summary services | `knowledge_service.rs`, `world_summary.rs`, `knowledge_bridge.rs` (iii) | about 1 500 | `cartalith-knowledge` | they read `CivData` |
| asset library store and bridge | `asset_store.rs`, `asset_bridge.rs` | about 2 500 | `cartalith-assets` | `asset_store.rs` re-exports `cartalith_io::write_atomic` |
| keystores | `llm_keystore.rs`, `llm_keystore_android.rs` | about 600 | `cartalith-llm` | the Android file calls `godot::Os::singleton`; two lines to inject |
| `bank_site` (river bank and town water sites), `town_water.rs`, `town_measures.rs`, `river_stroke.rs` (rasteriser) | | about 3 500 | `cartalith-urban` or civ | owns the markets rayon pool and env knobs |

The sizes are code LOC from `A_cartalith-godot.json`, summed by hand from the module table; they are approximate and I did not check each file's own dependencies on `WorldGen`.

## 16. What I did NOT read

- **`lib.rs` in full.** I read the headers, the `CivData` struct, the `WorldGen` struct field list, `generate`, `generate_sized`, `import_heightmap`, `release_world`'s doc, `absorb`'s head, `install_reopened_world`'s head, `set_params`, parts of `build_color_texture`, and signatures by grep. Not read: `load_save`, `save_project`, `compute_civilisation`'s body, `warm_render_caches`, `river_draws`, `with_landmark_inputs`, the other 800-odd `#[func]` bodies.
- **`render.rs`** (16 764 lines): the module header and signatures only.
- **`project_bridge.rs`, `lod_worker.rs` beyond its header, `export_session.rs`, `export_raster.rs`, `vault_bridge.rs`, `llm_stream.rs`, `llm_bridge.rs`, `asset_store.rs`**: headers, signatures and targeted greps, not bodies.
- **The gdext source** (outside the allowed roots): whether a panic is caught, and whether `PackedByteArray::from(Vec<u8>)` copies, are UNVERIFIED.
- **Bodies of the small crates.** I counted and graphed them; I read no body in `cartalith-llm`, `-assets`, `-vault`, `-knowledge` (a few headers). Their `pub` use counts are token-based.
- **The 62 non-literal `call(` sites in the shell** (section 10).
- **The `tests/` directory** (101 files, 54 767 LOC): counted, not read.
- **The `.tscn`/`.gd` dynamic strings** other than the greps stated: a method name built at run time would be missed.
- **Any figure for runtime behaviour.** I measured nothing by running code; this is a static read.
