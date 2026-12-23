# The big code clean-up (RR, R2, R3, R4): is every step still true?

2026-12-23. Read only: nothing compiled, no code changed. Read at `5bb023563` (the go-live tree `98f567cf7` plus rulings), beside R0 (`926d06b90`, `C:/cw/r0`)
and the open branches `r1.5-merge8`, `r1.5-fx10d` and `r1.5-c10-cover`. `REFACTOR_PLAN.md` itself is not edited; section 6 holds the text to paste.

**How it was read.** Scripts over the source text, then the symbols by hand. `tools/rustread.py` lists what each file of `cartalith-godot/src` names in its
non-test code (`module_deps.txt`); `tools/count_tests.py` counts tests without a build (`test_counts.txt`). Both read text, not types: **a glob import (`use super::*`)
and a name made by a macro are not seen**, so a dependency list here is a lower bound. Line counts are whole lines with comments.

## 0. In short

- **40 steps: 14 still true, 26 need a change, none is wholly unnecessary.** Some lose a part (section 1.6).
- Since R0: 251 files, +28 785 and -3 331 lines in the crates. `cartalith-godot/src` has 137 files (126 at R0); **11 have no home in the plan's table §4.1** (its text places four of them).
- **Most changes are not caused by R1.5. They are errors in the plan's order that were there at R0:**
  1. **T4 stands before T5-a, but T5-a creates the crate T4 moves into**, and T4's files name the editors that T5-b to T5-e move.
  2. `info_tile` (T3-b) calls `lod_bridge` (T3-c).
  3. Two censuses go to a crate below the code they use (`river_leg_current_census`, `town_river_census`).
  4. `llm_keystore` calls Android glue (`llm_keystore_android`), so it cannot go to `cartalith-llm` as written.
  5. T9 moves `multi_gpu.rs`, whose tests are the GPU crate's own but for one.
  6. Seven civilisation helpers take `CivTools`, which goes to the app crate, above civ.
- **R1.5 brought one real new knot:** `CivData` has a field `places: regen_keep::PlaceRecord`. About 1 135 lines of `regen_keep.rs` must go to civ with it (T2-c).
- **Three gates do not work for a move as they stand:** the test names (a new module changes a test's name), GT-frame (no reference pictures since SW-1), and a
  second layering test the plan does not know (`cartalith-rng/tests/rng_it/crate_layering.rs`).

## 1. Every step

"Lines" is what the step moves today. "Changes" means the step's text must change before anyone starts it.

### 1.1 RR

| Step | Verdict | What is different today | Gate today |
|---|---|---|---|
| RR-1 | **changes** | `export_digest::with_ctx` still calls bare `build_water_bodies` (L-08 open). That repair and a committed clippy list are test-only and are needed **before** the first render move, so they come first (P-1 and P-2, section 3.4) | each record twice, equal |
| RR-2 | **changes** | `run_probe.py` has three more entries (`func_shape`, `regenflow`, `regenflow_shots`); `newworld_sync` still stands in `GATES_NOTHING`. C-10, C-4, C-7 and C-9 move the pictures again, so one set for all of R2 can only be made after them. Earlier steps compare a run of the parent commit with their own run | two runs agree under GT-frame |
| RR-3 | true | | document |
| RR-4 | **changes** | 620 golden names, not 619 (section 4.2). Needs T1 first: without it every civ or engine test re-recorded at `params::defaults` needs a new `#[path]` include, which `path_includes_are_the_known_26` forbids. Crates below engine can never call `params::defaults`: there the app's values are written as literals, or the test moves up into `engine_it` | GT-par by name, with the list of what became of each test |
| RR-5 | **changes** | Two "off" branches stay for good, because saves record them (section 2.4). `WorldParams::defaults(` has 301 call sites in 122 files, most of them tests that start from everything off: cut RR-5 in three (section 6) | RR-4's records unchanged; GT-save; old fixtures open |

### 1.2 R2: X1, T1, T9, T7, T2

| Step | Verdict | Lines | What is different today | Gate today |
|---|---|---|---|---|
| X1 | **changes** | about 10 bodies, 13 `#[func]`s | Bodies read again. `bil_c` (terrain, climate) is still the same text; `sample_arr`, the three `slope_at`, `box_h`, `box_v` and `blur_once` are as DUP read them. **`d8_table` is no longer the same text**: FX-10b gave hydrology `js_hypot`, erosion has std `hypot`. FX-10d makes them equal again, so X1 waits for it. `sample_bridge::bil_c` is done (FU-01): only its guard is left. **Two of the 13 `#[func]`s are now called by probes:** `timeline_imported_counts` (`_regenkeep_cases_probe.gd`) and `ns_can_undo_rename` (`_regenkeep_probe.gd`). Delete 11, or mend the two probes. `um_primary_paths` is used by a test of `urban_adapter`. The other seven dead Rust items are still dead | as the plan; the deleted names also leave `_func_shape_list.txt` |
| T1 | **changes** | 2 931 | 11 includes, `switch_dump.rs` now among them. **Not in the plan:** `gui_text_words.rs` reads `../src/params.rs` by `include_str!`; `city_states_section_mutant.py` names the path. `cartalith-engine` already has `serde_json`, and the file names only engine types. Open lanes write to this file (section 3.3) | GT-switch (four dumps), GT-layer |
| T9 | **changes** | 752, and one test | `tests/affordance.rs` and both examples use civ and move. **`tests/multi_gpu.rs` stays:** only one of its 13 tests names `cartalith_engine` (the 8192² run), and the file includes `src/timing_harness.rs`, which would become a cross-crate include. Move that one test to `cartalith-engine/tests` (engine already depends on gpu). Two places in `layering.rs` change with it: `ALLOWED_UPWARD_DEV`, and the assertion "the T9 cycle edge must be seen" | GT-layer, rule 3 without exceptions |
| T7 | true, one rule added | 19 588 code, 11 079 tests | `cartalith-civ/src/lib.rs` is 31 875 lines (31 674 at R0). The journey planner is one block, `jp_fatigue` to `jp_auto_stage_picks` (about 9 300 lines). **Rule: the first commit moves the body of `mod tests` to `src/tests.rs` whole.** Every test keeps its name `tests::...`, and `lib.rs` drops by 11 000 lines at once. Splitting the tests with the code would rename them | GT-par by exact name, GT-bench civ |
| T2-a | **changes** | 136 | `water_bodies_floored_balanced` with its four helpers is a closed set of 124 lines. **First `keep_maar_lakes` must take `js_hypot`:** it uses std `hypot`, towns read its result, and `std_maths_ban.rs` (FX-10d) lets it pass only because the whole of `render.rs` is exempt ("LATER"). In civ the guard is red. The change can move a crater lake's cell, so it is an R1.5 step (row FX-10e, section 6) | GT-world |
| T2-b | true | 0 moved, 14 calls | 14 `gen_watch::mark` calls in `compute_civilisation`, as the plan says. Of `lib.rs` it needs named helpers (`recovery_*`, `remap_*`, `harbour_badge`, `map_river_*`, `civ_river_network`, `junction_hamlet`, `faction_rgb_default`) and the modules `regen_keep`, `sea_live_bridge`, `render`, `civ_roster_bridge` | the capturing-logger test |
| T2-c | **changes** | about 3 600, and 757 of tests | `CivData` has two fields more, `rock_column` and `places`, and a method `lithology`. **`places` pulls in the civ half of `regen_keep.rs`**: `PlaceRecord`, `ParkedPlace`, `PlaceSet`, `Network`, `GivenNames`, `OldCiv`, `reattach` and the rest, without `HeightLog`, `HeightOp`, `WorldId`, `keep_refusal`, `sculpts`, `replay_sculpt`, `lost_rows`. **Four impl blocks, not three:** the fourth is in `urban_bridge.rs`, and was there at R0. `CivRebuild` and `CivRebuilt` go along. `self.civ` stands 293 times (262) | GT-world by four routes |
| T2-d | **changes** | 1 942, and 712 of `civ_military_bridge` | All names of the plan's list exist. **Seven go to app at T5-b instead,** because they take `CivTools`: `civ_rebase_territory_paint`, `civ_commit_territory_paint`, `civ_reset_territory_paint`, `civ_clear_places_state`, `civ_year_loaded`, `civ_polity_move_plan`, `civ_polity_move_apply`. New for civ: `faction_economy`, `civ_unclaim_all`, `CONTINENT_MIN_CELLS`, `TIMELINE_MAX_YEARS`, `FACTION_RGB` | GT-bench civ, GT-base |
| T2-e | **changes** | 3 450 | `river_leg_current_census` (1 283) names `infra_tools_bridge`, `journey_bridge`, `river_meander` and `river_render_polyline`: it goes at T5-f. **The larger gap: nine files that do not move with it use `fh_r2_baseline`'s `generate_world*`, `Fnv` or `SEEDS`,** and five besides `lib.rs` use `civ_timeline_tests::empty_civ`. A `#[cfg(test)]` item cannot be seen from another crate. They need a public helper module behind a Cargo feature that only `[dev-dependencies]` switch on (`test-worlds`; the workspace has `resolver = "2"`), held off by default the way `stage-trace` is | each harness's own digests |

### 1.3 R2: T3

| Step | Verdict | Lines | What is different today | Gate today |
|---|---|---|---|---|
| T3-0 | true | seams in 3 411 and 2 597 | 19 and 21 `#[func]`s stay, as planned. `export_raster`'s use of `paint_bridge` is inside `impl WorldGen`, so it stays | GT-export after P-2, GT-lod |
| T3-a | true | 24 182 (24 349 with merge8) | No non-test code of these files names anything above render. The largest move of all: `render.rs` has 16 931 lines in merge8 | GT-export, GT-lod, frames |
| T3-b | **changes** | about 14 600 | **`info_tile` leaves for T3-c** (`lod_bridge::{tile_bounds, tile_size_px, z_base, TILE_PX}`). `town_water::setback_switches` is needed by `TownTable` and goes with the point test. `RiverDraw`, `RIVER_ORDER_RGB`, `RIVER_RDP_EPS_CELLS` and `WAY_RENDER_STEP_CELLS` go with the two polyline functions | GT-lod, frames; GT-info must stay equal |
| T3-c | **changes** | about 8 250 | Gets `info_tile`, `info_tile_digest.rs`, `gate_world.rs` | GT-lod in three processes, and **GT-info here** |
| T3-d | true | about 5 050 | Needs T2-d: `AtlasFields::build` calls `map_river_network` and `civ_river_network`. Pins of merge8: `export_raster.rs` 2 602, `export_session.rs` 2 128 | GT-export |
| T3-e | **changes** | 1 089 | Only `peak_refit_harness`. **`town_river_census` (3 931) names `way_census`, which goes to app:** T5-f | the harness's digests; layering rule 7 on |
| T3-f | true | | Counted: **128 test names run in more than one program, 305 extra copies** (`ki_frames`, `mrb_belts` and `volcano_appearance` 59 each, `render_it` 105, `params_it` 21) | GT-par by name and program |
| FR-2 | true | | | report |

### 1.4 R2: H1, T4, T5, T6, S1, M1

| Step | Verdict | Lines | What is different today | Gate today |
|---|---|---|---|---|
| H1 | true | 3 heaps, 6 step sites | H-02 is in (OG-11a merged). All sites stand as listed. **Home: `cartalith-jsmath`,** below both civ and urban; urban already depends on it. After T7 the civ sites stand in other modules | GT-bench civ, GT-base |
| T4 | **changes** | about 12 100 | **Must come after T5-a to T5-e.** `project_bridge`'s non-test code names `paint_bridge`, `sculpt_bridge`, `travel_bridge`, `landmark_bridge`, `name_style_bridge`, `town_layout_bridge`, `icon_bridge`, `label_bridge`, `infra_tools_bridge` and `journey_bridge`; `legacy_import` names `icon_bridge`, `label_bridge` and `civ_tools_bridge`; `world_art` names `asset_bridge`. `conflict_bridge::{anchor_key, anchor_from_key}` are pure and must be cut out of the glue first. The document slots stand in two lists, `cartalith_io::DOCUMENT_SLOTS` and `ENGINE_OWNED_SLOTS` (FU-05) | GT-save on both routes, GT-world |
| T5-a | **changes** | 196 | The first step of the app crate, before T4. `WorldGen` has 141 fields (136), 33 of them `RefCell`. Also `PreviewArg`, the `PREVIEW_*` constants and `parse_vm_rss_kb` | GT-layer, `crate_layering` |
| T5-b | **changes** | about 4 370 | Plus the seven `CivTools` operations of T2-d with `PolityMove` and `PolityRefusal` | GT-world post-op route |
| T5-c | **changes** | about 17 050 | Plus the Godot-free part of `regen_turn.rs` (`Turn`, `turn_ground`, `turned_landmasses`). `TownTable` calls `urban_bridge::rules_pairs` (T5-d) and must take it along; `urban_bridge::layout_dict` is glue and stays | frames, GT-save |
| T5-d | **changes** | about 6 700 | `bake_bridge` grew from 664 to 907 (`field_digest`). Plus the app half of `regen_keep.rs` (203 lines). `log!` calls in `bank_site` and `urban_bridge`: section 5, item 5 | GT-bench civ, frames |
| T5-e | **changes** | 5 815 | Without `llm_keystore` (234): its Android arm calls `llm_keystore_android::{available, read, write, delete}`, which needs `godot::classes::Os`. **Recommended: it stays glue** | GT-save (asset names) |
| T5-f | **changes** | about 10 950 | Plus the two censuses and `world_digest.rs`. The digest calls `erode_bridge::erode_with_recompute_for_tests`, in a glue file: move that helper first. `rock_column_tests` and `seam_wiring_tests` follow the functions they test | their own digests |
| T6 | **changes** | | `cartalith_engine::plates::plates_for_km` and `cartalith_spatial::stroke_simplify::simplify_keep` exist; the shell still uses its own (`new_world_dialog.gd`, `colour_paint_tool.gd`). FX-15b' is still open and comes first; the paint tool waits for the arm64 run (OG-9). 17 shell files besides `engine_bridge.gd` still call `world_gen` directly | GT-func, frames |
| S1 | **changes** | 105 dead, 11 groups | All 22 dead GDScript functions are still there and unused. The ten S-01 groups are still doubled. **New since R0: `_pyramid_tiles`** (`menus.gd`, `world_workspace.gd`). S-02 to S-05 were done in R1.5 | before and after runs of the touched probes |
| M1 | **changes** | about 12 sites | Three digests of a height field (section 2.1). `asset_bridge` and `asset_store` wait for T5-e; the other sites do not | a fixed-input test per persisted site |

### 1.5 R3 and R4

| Step | Verdict | What is different today |
|---|---|---|
| R3-1 | **changes** | O-11 gains nothing in the app: S18 (`precarve_discharge`) runs only on worlds that do not carve (DUP says so itself). O-07 was read on the old order: read again whether anything after `river_trace` in `tail_causal` writes `stream_order` or `channels` before a result is kept |
| R3-2, R3-3 | true | |
| R4-1, R4-2, R4-3 | true | No `[lints]` table exists yet |
| R4-4 | **changes** | `.build_version` still reads `4.7.2.stable`. Ruling LC item 48 asks for Windows and Android builds as soon as the look is merged, so **this step is due before that build, not at the end** |

### 1.6 Parts that fall away

`sample_bridge::bil_c` in X1; two of the 13 `#[func]`s, unless their probes are mended; `multi_gpu.rs` in T9; `llm_keystore` in T5-e; O-11 in R3-1; seven
territory helpers in T2-d; H-02 as a condition of H1 (met).

## 2. New work of the last days

### 2.1 New duplicates

Every function body in the crates and the shell was compared as text, here and at R0. Exact doubles: Rust 41 groups (40 at R0), shell 20 (23 at R0). New:

| What | Where | Do |
|---|---|---|
| `fnv` | `gate_world.rs`, `lod_tile_bench.rs` | M1, optional: test code |
| `_pyramid_tiles` | `shell/menus.gd`, `shell/workspaces/world_workspace.gd` | S1 |

Not the same text, but the same job:

| What | Do |
|---|---|
| Digest of a height field, three times: `bake_bridge::field_digest` (**inside every atlas key**), `undo_group_bridge::field_digest` (this session), `regen_keep::ground_hash` (compared within one run) | M1: `ground_hash` calls `bake_bridge`'s. The one in the atlas key keeps its value for ever. Whether the undo one may follow is read at the step |
| Which rock a civilisation reads: `cartalith_civ::civ_lithology` and `sample_bridge::civ_lithology` | Keep both: they take different inputs. `rock_column_tests::nothing_else_chooses_a_civilisations_rock` guards them |
| Two river carves and two breaches: `carve_network` and `carve_graded_network`, `breach_belt_pits` and `breach_belt_valleys` | RR-5 decides, not X1: each pair is one rule per tail order |

### 2.2 Files the plan's table has no home for

| File | Lines | Home | Step |
|---|---|---|---|
| `regen_keep.rs` | 1 445 | civ (about 1 135), app (203) | T2-c, T5-d |
| `regen_keep_tests.rs` | 757 | with the code each test calls; one needs `civ_clear_places_state` (app) | T2-c, T5-b |
| `regen_turn.rs` | 460 | godot and app | T5-c |
| `regen_bridge.rs` | 992 | godot, glue (6 `#[func]`s) | stays |
| `popout_close.rs` | 93 | godot, glue | stays |
| `rock_column_tests.rs`, `seam_wiring_tests.rs` | 279 | follow `CivData::lithology` and the map layers | T2-c, T5-f |
| `world_digest.rs` | 822 | app (tests), as §4.1's text says | T5-f |
| `export_digest.rs` | 332 | render (tests), as §4.1's text says | T3-d |
| `info_tile_digest.rs`, `gate_world.rs` | 165 | render (tests) | T3-c |

New modules outside the Godot crate stand where they belong: `stages/`, `tails.rs`, `plates.rs` (engine); `crater_age`, `volcano_age`, `stage_trace` (terrain);
`repair` (io); `stroke_simplify` (spatial). Coming with the open branches: `terrain::open_sea`, `terrain::geology::cover`.

### 2.3 Files that grew past the plan

`project_bridge.rs` 12 654 (12 050), `render.rs` 16 931 in merge8 (16 764), `lod_worker.rs` 3 914 in merge8 (3 813), `bake_bridge.rs` 907 (664), `lib.rs`
31 582 (31 280). None changes a step by itself. In `lib.rs`, about 800 lines of Godot-free items are not in §4.1's sub-table; most are constants and small
helpers that stay or follow their caller.

### 2.4 Which switches RR-5 can retire

`NOT_OFFERED` holds 49 hidden keys here, 51 in merge8. A key in `LOADS_WHEN_ABSENT` loads off from a save that lacks it: **an old save sets it on purpose.**

**A. Parity only. RR-5 removes them:**

| Switch | Remark |
|---|---|
| `gen.causal_tail` | with `tail_reference`, the reference half of `stage_graph.txt` and the 19 reference worlds. Which helpers in `stages/carve.rs` and `stages/passes.rs` go too is read there |
| `crater.own_age` | read only while generating |
| `volc.age_weathering` | **the un-aged branch of the drawn furrows stays:** `WorldState::volcanoes_aged` is saved (`geology_save.rs`), and an old project's zoomed tiles read it (`lod_worker`, `volcano_ages`) |
| `gen.seam_fit`, `gen.largest_sea_open` | on since merge8; read only while generating or importing |
| `rebound_lifts_beds`, `geology_cover` | once C-10 is on |
| `CivParams::rock_column` | once C-10 is on. **`build_lithology` stays:** `CivData::rock_column` is saved, a kept civilisation keeps the old rock label, and the drawn map uses the label too |

A switch C-4 or C-7 may bring belongs here as well.

**B. Set on purpose by an old save: 46 hidden keys. RR-5 does not touch them.** By where the code reads them (searched by field name; tests and harnesses left out):

| Read | Keys | Count |
|---|---|---|
| only while generating | `peak_earth`, `hypsometry_ii`, `_il`, `_ki`, `_kq`, `geology_carve`; `tect.` `orogen_gully_irregular`, `boundary_crossing_number`, `planet_window`, `belt_zones`, `belt_folds`, `belt_causal`, `belt_sheets`, `belt_rock`; `volc.` `gully_by_kind`, `cinder_floor_cull`, `super_scalloped_rim`, `maar_water_sites` | 18 |
| also by a climate recompute, Rock paint or the landmarks | `hypsometry_earth`, `hypsometry_climate`, `passes.glacial_ela`, `geology_karst` | 4 |
| when landmarks or the civilisation are made again | `landmark_cultural_kinds`, `landmark_pilgrim_belief`, `civ.river_ports` | 3 |
| on opening, drawing or planning | the 13 `urban_*`, the 4 `civ.jp_*`, `lake_inflow_fill`, `glacier_ela_draw`, `labels_follow_lines`, `improved_agrarian_levy` | 21 |

The first 18 exist so that an old project gives the same land again. Since SW-1 no old project does, so they protect nothing a user can still get: owner
question 2. Another 56 keys of `LOADS_WHEN_ABSENT` are not hidden, and stay.

## 3. The order

### 3.1 What depends on what

```
P-1, P-2 (tools, test-only)
T1 ---> RR-4 ---> RR-5
FX-10d ---> X1, T9 ; FX-10e ---> T2-a
X1, T7 ---> H1
T7, T2-a, T2-b ---> T2-c ---> T2-d ---> T2-e
T3-0, T2-a ---> T3-a ---> T3-b ---> T3-c ---> T3-d (also after T2-d) ---> T3-e, T3-f ---> FR-2
FR-2 ---> T5-a ---> T5-b ---> T5-c ---> T5-e ---> T5-d ---> T4 ---> T5-f ---> T6
M1: civ and terrain sites any time after T2-c ; asset sites after T5-e
S1: any time in the shell
RR-1 to RR-3: after the last world change ; R3 after RR ; R4 last (but R4-4 now)
```

### 3.2 Waves, at most six agents, three compiling

| Wave | Compiling | Beside them | Shared files |
|---|---|---|---|
| 1 | T7, T1, T9 | P-1 (script), S1 (window, no build), RR-4's sorting list (reading only) | T1 and T9 both edit `layering.rs`, in different constants |
| 2 | X1, T3-0, T2-b | FX-15b' | `lib.rs` in X1 (dead `#[func]`s) and in T2-b (marks) |
| 3 | H1; T2-a, then T3-a | M1's terrain sites | T2-a before T3-a: both in `render.rs`. H1 and M1 keep to different files |
| 4 | T2-c, then T2-d; T3-b, then T3-c | RR's records, if the worlds are settled | `lib.rs` is shared: agree on the order of merging |
| 5 | T3-d, T3-e, T3-f; T2-e | FR-2 at the end | |
| 6 | T5-a to T5-f with T4 in its place, one lane | M1's asset sites and T6 at the end | `lib.rs` and `project_bridge.rs` allow no second lane |

From wave 4 on the work is close to a single line. More agents do not make it faster.

### 3.3 Against the world changes still open

| World change | Its files | Which clean-up steps must wait |
|---|---|---|
| merge8: SW-2, LC-46 and WM-1 joined; full suite and clippy still owed | `render.rs`, `params.rs`, `late.rs`, `orogen.rs`, nine shell files | T1, S1, T2-a and all of T3 wait for this merge |
| FX-10d (branch built; conflicts with merge8 in `g1_baseline.rs` and `edifice_pits.rs`) | terrain, erosion, urban, gpu, spatial; `std_maths_ban.rs` | X1, H1, T9 |
| C-10 (built, off; only `DECISIONS.md` conflicts with merge8) | `geology.rs`, `geology/cover.rs`, `surface.rs`, `substrate.rs`, `engine/src/lib.rs` | none. Its switch-on writes `params.rs`: it lands in whichever place the file then has |
| C-4 | `stages/relief.rs`, `orogen.rs` | none; X1 touches other functions of terrain |
| C-7 | `stages/relief.rs`, terrain's volcano files | none |
| C-9 | `stages/late.rs`, `volcano_kinds.rs` | none |
| OG-11d | `civ/src/labels.rs`, `label_bridge/line.rs` | T5-c |
| **All of them** | re-pin `fh_r2_baseline.rs`, `g1_baseline.rs`, `stage_reference*.txt`, the save fixtures | **T2-e, T5-f, RR-1 to RR-5** |

**`cartalith-civ/src/lib.rs` is touched by none of the open branches.** T7 can start at once.

### 3.4 The first batch

The gate of each is its own parent commit, not RR: build the parent, build the step, compare. Values of the new tree:
`refactor-r1.5-merge8-2026-12-23/README.md` (on `r1.5-merge8`). Every step: Sonnet high builds, Sonnet high checks.

| Step | Start | Files | Gate | Brief |
|---|---|---|---|---|
| **P-1, a tool that proves a move** | now | new `tools/move_check.py`; a committed clippy list | Takes a commit. Every item removed from one file must stand in another with the same tokens, apart from `pub`, paths and `use`. Mutants (one changed digit, one dropped line, one swapped operand) turn it red. A second mode compares exact test names with the parent, given a rename list | "Write `move_check.py`. It reads only and builds nothing. It must fail on what it cannot parse." |
| **T7-a, civ `lib.rs`: the tests, then the journey planner** | now | `cartalith-civ/src/lib.rs`, new `src/tests.rs`, new `src/journey.rs` | P-1; the same civ test names; GT-bench civ; the full suite at the end | "Commit 1: `mod tests` to `src/tests.rs`, nothing else. Commit 2: `jp_fatigue` to `jp_auto_stage_picks` to `journey.rs`, with `pub use journey::*;`. Bodies byte for byte; private becomes `pub(crate)` only where the compiler asks. Some items in that block are not the planner's (`build_cart_biome`, `civ_walk_way_cells`, `civ_transshipments`): look at their callers first. D-9 binds: merge nothing." |
| **T1, `params` to engine** | after merge8 | `params.rs`, one line in `engine/src/lib.rs`, the 11 including test files, `gui_text_words.rs`, `layering.rs`, `city_states_section_mutant.py` | GT-switch: four dumps equal; GT-save, io route; GT-layer: 26 includes become 15, and `params.rs` leaves the ceiling list | "Move with `git mv`, so that C-10's switch-on follows the file. `cartalith-godot` keeps `use cartalith_engine::params;`." |
| **T9, the GPU cycle** | after FX-10d | `cartalith-gpu/{Cargo.toml, tests, examples}`, `cartalith-civ/{Cargo.toml, tests, examples}`, `cartalith-engine/tests`, `layering.rs` | GT-layer with `ALLOWED_UPWARD_DEV` empty; the moved tests by name | "`multi_gpu.rs` stays; only its one test that calls `generate_terrain` moves." |
| **S1-a, the shell's dead functions and doubles** | after merge8 | the 22 functions, the ten S-01 groups, `_pyramid_tiles` | parse check of every touched script and `app.gd`; the touched probes on three forms, parent against step; `ac1_static_sources` | "Search every name again in quoted strings, `.tscn` and probes. A shared helper goes into an existing shared script; no new `class_name`." |

If a build slot is free, give it to **P-2:** the L-08 repair of `export_digest` and the four clippy warnings (test files only). T3-0 needs it.

## 4. What the gates prove today

### 4.1 Gates that need repair or a new value

| Gate | State |
|---|---|
| **GT-par by name** | "A name may change binary, never disappear" is not enough. A test's name holds its module path, so moving tests into another module renames them. 141 last parts of names occur more than once, so comparing only the last part is not safe either. Use exact names plus a rename list the step writes by hand (P-1) |
| GT-gold | Works until RR-4. The number is 620 |
| GT-bench planet, GT-lod, GT-export, GT-info, GT-world, GT-coast | New values in merge8's README (GT-world: 1 897 lines). C-10's switch-on moves them again |
| **GT-frame** | No reference since SW-1. Until RR-2 a step runs the touched probes on its parent and on itself |
| GT-save | Its fixture tables changed in merge8. It still has no list of allowed keys (the plan says so) |
| **GT-layer** | Three hard numbers stop honest moves: `files.len() >= 120` in `measure_godot_free` (T3 and T5 take the 137 files below it), `known.len() == 26`, and T9's assertion. The step that crosses one changes it, with its reason |
| **`crate_layering.rs`** in `cartalith-rng/tests/rng_it` | **Unknown to the plan.** `ALLOWED` lists every normal dependency of every crate. T3-a, T5-a and every step that adds or drops a dependency must edit it. It overlaps with `layering.rs`; T9 may decide whether both are needed |
| **`std_maths_ban.rs`** (FX-10d) | 24 of its 42 rows name files of `cartalith-godot`. Every move rewrites the rows of its files. The `render.rs` row covers the whole file and hides `keep_maar_lakes` |
| GT-lint | The JSON it compares with is not in git. P-1 commits a compact list before the first move; RR-1 is too late |

### 4.2 Counting the tests again for RR-4

- `python -B tools/count_tests.py` follows `mod`, `#[path]` and `include!` from every test target. At `5bb023563`: **8 084 tests, 259 ignored, 620 golden-named**,
  7 779 different names. The go-live suite reported 7 823 passed and 258 ignored, 8 081 together. The three more are probably tests behind a Cargo feature,
  which the script does not evaluate; I did not trace them.
- **All 619 names of R0 are still there.** New: `libm::pow::tests::golden_js_pow_tan_and_log2_equal_v8_bit_for_bit`.
- By crate: civ 182, terrain 122, assets 86, urban 49, climate 37, erosion 34, engine 27, spatial 26, render tests 23, io 12, hydrology 11, jsmath 7, noise 3, rng 1.
- **68 of the 620 stand in the 20 golden files that call `WorldParams::defaults`.** They are the first candidates for (b), record again, or (c), goes. The others hand
  their kernel its own arguments: (a) if the app calls the kernel with the same switches, else (b) or (c). I did not sort them.
- **How to decide (c) without guessing:** put a `panic!` into the branch the test drives and run the worlds at app settings (GT-world, GT-coast, a civilisation).
  No panic is strong evidence, not proof, that only the HTML path reaches it: read the callers too.
- **The word "golden" is not the whole set.** `stage_reference.txt` (19 worlds in the old order), GT-switch's engine dump and parts of `params_mapping.rs` guard the
  HTML path without it. RR-4 lists them beside the 620.
- T3-f changes the number of runs, not of names: up to 305 extra copies go.

## 5. Where a "pure" move is not pure

1. **A test that reads source text can go quiet.** `rock_column_tests::nothing_else_chooses_a_civilisations_rock` scans only `cartalith-godot/src`. When
   `sample_bridge.rs` leaves, it turns red; deleting the row makes it green while the rule is no longer watched. **Let it scan the new crates too.**
2. **`include_str!` and `include_bytes!` paths.** `gui_text_words.rs` (reads `params`, `param_catalogue`, `sample_bridge` and `substrate`, which all move),
   `river_field.rs` and `river_realism.rs` (`map_shore.gdshader`), `project_bridge.rs` and `town_layout_bridge/tests.rs` (save fixtures). A wrong path does not
   compile, so these are loud. `export_raster.rs` and `lib.rs` read **themselves**: moving the function they search for needs a look.
3. **`impl WorldGen` cannot leave its crate.** An inherent impl must stand in the crate of its type. So a T5 step has two parts: types that move as they are, and
   methods rewritten to work on `WorldSession`. The second is not a move and P-1 cannot prove it: GT-func, GT-world and the probes must. **Two commits per step.**
4. **gdext registers `#[func]`s where the class stands.** No step may take a `#[func]` out of `cartalith-godot`. Whether the order of the class's method list changes
   when files move was not checked.
5. **The logcat tag is the module path of the `log!` call** (D-7), also where a target is given. Two calls outside `gen_watch` move with their code:
   `log::info!` in `bank_site` and `log::warn!` (`log_slow_town`) in `urban_bridge`. Hand them to the glue by a hook, as D-7 says for the marks.
6. **`#[cfg(test)]` items are private to a crate.** `generate_world*`, `empty_civ`, `way_census::civ_for`, `save_and_reopen_for_tests` and
   `erode_with_recompute_for_tests` are used across the future crate lines.
7. **Statics.** `river_stroke` holds process-wide atomics (`FIT_PPC_BITS`, `START_BITS`) and `lod_worker` a pool (`POOL`, `LIVE_JOBS`), which `bank_site` also uses
   through `spawn_tracked`. Fine as one copy; a file that is also included by `#[path]` gives a second one.
8. **Line pins.** Each move changes `GODOT_FREE_CEILING`, and two lanes always meet there. After a merge run `LAYERING_PRINT=1` on the merged tree; never add two numbers by hand.
9. **Names as strings.** 578 lines in `shell/` hold `has_method("`, `find_child` or `get_node("`. S1 and T6 search strings, `.tscn` and probes. The assistant:
   `cartalith-llm/data/action_static_sources.json` names the **shell file** of each action. When S1 moves such a literal,
   `committed_static_sources_match_the_shell_source` is red until the file is generated again.
10. **Tools name paths:** `range_names_mutants.py`, `river_names_mutants.py`, `follow_labels_mutants.py`, `city_states_section_mutant.py`, `run_probe.py`,
    `has_func_join.sh`, and every `-p cartalith-godot` in the plan's §2.
11. **Visibility.** `pub(crate)` becomes `pub` across a crate line, and the compiler then stops reporting dead code there. Look for dead code before a move, not after.
12. **Macros.** `tunables!` (render), `suitability_ctx!` (inside `compute_civilisation`) and `impl_travel_entry!` (travel) move whole with their file or function.

## 6. Text for `REFACTOR_PLAN.md`

**§3.4, two new first rows:**

> | P-1 | **A tool that proves a move** (`tools/move_check.py`): every item a commit takes out of one file stands in another with the same tokens, apart from visibility, paths and `use`; a second mode compares exact test names with the parent and a written rename list. With it a compact clippy list, committed | Sonnet high / Sonnet high | three mutants red; the parent against itself green |
> | P-2 | From RR-1, brought forward: `export_digest::with_ctx` classifies as the live export does (L-08); the four clippy warnings of the gate files | Sonnet high / Sonnet high | GT-export recorded twice, equal; test files only |

**§3.3, new row in block D:**

> | FX-10e | **The crater lakes' radius test takes our own `hypot`** (`render::keep_maar_lakes`; "LATER" in `std_maths_ban.rs`). Towns read the result, so it belongs to one seed, one world. Before T2-a, which takes it to civ, where the guard allows no std maths | `render::keep_maar_lakes` | Opus high / Opus high | lake cells before and after on the 20 worlds; GT-world | at most single cells of crater lakes |

**§3.5, before the table:**

> **Order.** T7, T1, T9, S1; X1, T3-0, T2-b; H1, T2-a; T3-a; T2-c, T2-d beside T3-b, T3-c; T3-d to T3-f, T2-e; FR-2; T5-a, T5-b, T5-c, T5-e, T5-d, **T4**, T5-f; T6; M1. A step that starts before RR is gated on its own parent commit, not on the RR record.

**§3.5, additions to the rows:**

> - **T1:** 11 includes, and `gui_text_words.rs`'s `include_str!`.
> - **T9:** `tests/affordance.rs` and both examples to civ; of `tests/multi_gpu.rs` only the test that calls `generate_terrain`, to `cartalith-engine/tests`. The file itself stays with `timing_harness.rs`.
> - **T7:** first the whole `mod tests` to `src/tests.rs`, so that no test changes its name.
> - **X1:** after FX-10d (`d8_table`). 11 `#[func]`s: `timeline_imported_counts` and `ns_can_undo_rename` are called by the `_regenkeep` probes.
> - **T2-a:** after FX-10e.
> - **T2-c:** with the civ half of `regen_keep.rs` (`PlaceRecord` is a field type of `CivData`), `CivRebuild`, `CivRebuilt`, and four impl blocks, the fourth in `urban_bridge.rs`.
> - **T2-d:** without the functions that take `CivTools` (`civ_rebase_territory_paint`, `civ_commit_territory_paint`, `civ_reset_territory_paint`, `civ_clear_places_state`, `civ_year_loaded`, `civ_polity_move_plan`, `civ_polity_move_apply`): T5-b.
> - **T2-e:** `fh_r2_baseline`, `g1_baseline`, `wall_gap_census`, `town_measures`. Their world makers and `empty_civ` become a public module behind the feature `test-worlds`, which only dev-dependencies switch on; rule 9 of `layering.rs` is widened to it.
> - **T3-b:** without `info_tile`. **T3-c:** with `info_tile`, `info_tile_digest` and `gate_world`; GT-info's `-p` changes here. **T3-d:** after T2-d. **T3-e:** `peak_refit_harness` only.
> - **T4:** after T5-d. First cut `conflict_bridge::{anchor_key, anchor_from_key}` out of the glue.
> - **T5-a:** creates `cartalith-app`. **Every T5 step is two commits:** the types as they are, then the `WorldGen` methods onto `WorldSession`.
> - **T5-b:** also the `CivTools` functions named at T2-d. **T5-c:** also the Godot-free part of `regen_turn.rs`. **T5-d:** also `HeightLog` and its kin from `regen_keep.rs`.
> - **T5-e:** `llm_keystore` stays in `cartalith-godot`, beside its Android half.
> - **T5-f:** also `river_leg_current_census`, `town_river_census`, `world_digest`.
> - **S1:** also `_pyramid_tiles`. **M1:** also `regen_keep::ground_hash`, which calls `bake_bridge::field_digest`.

**§3.4, RR-4 and RR-5:**

> - RR-4: 620 names (`refactor-r2-prep-2026-12-23/test_counts.txt`), and beside them the guards of the HTML path without that word: `stage_reference.txt`, the engine dump, `params_mapping.rs`. Needs T1.
> - RR-5a: the reference tail and the switches of `R15_FIXES`, `rebound_lifts_beds`, `geology_cover`, `CivParams::rock_column`. **What a save records stays:** `WorldState::volcanoes_aged` with the un-aged furrows, `CivData::rock_column` with `build_lithology`. RR-5b: `WorldParams::defaults` (301 calls in 122 files). RR-5c: the documents.

**§2:** GT-par: "exact names, plus the step's written rename list". GT-layer: add `cargo test -p cartalith-rng --test rng_it crate_layering`. For every step that moves a
file: "edit its rows in `std_maths_ban.rs`, `rock_column_tests.rs` and `gui_text_words.rs`; a source scan follows the code into the new crate".

**§3.7:** R4-4 comes before the builds of Ruling LC item 48. **§4.1:** the homes of section 2.2 here; `T3-b0` reads T3-0 and `T1-b` goes (no step has those names).

## 7. Questions for the owner

1. **May the clean-up begin while the last world changes are still being built?** The plan says: first all worlds, then the clean-up. Four steps (split the
   civilisation file, move the parameter table, undo a circular dependency, remove dead shell code) hardly touch the files of the world changes, and each is compared
   with the state just before it. **Recommended: yes.**
2. **When a very old project is generated again, may it use all of today's land rules?** Today it uses the new order of generation, but the rules for belts, peaks and
   height curves of its own time. The old land does not come back either way. Opening an old project changes nothing. Yes removes 18 hidden switches.
   **Recommended: yes for these 18; no for the rules that act on opening (towns, travel planner, lakes, labels, armies).** Needed before RR-5, not now.

## 8. Not sure

- Nothing was compiled. "Still true" means: the symbols, the callers seen as text and the crate order fit. The compiler may find a use I cannot see, first of all through `use super::*`.
- The 18, 4, 3 and 21 in section 2.4 are searched by field name. Before a switch is taken out, its readers are read one by one.
- The T5 and T4 line counts are partly the Godot-free lines that `layering.rs` measures. How much of `impl WorldGen` becomes `WorldSession` was not measured; it is the largest unknown of the clean-up.
- C-4, C-7, C-9 and OG-11d have no branch yet. Their files in section 3.3 come from the plan's rows.
- Whether the Android tag rule of D-7 still holds for calls with an explicit target was taken from the plan, not tested.
- The waves in section 3.2 are a judgement about files, not about how long a step takes.
