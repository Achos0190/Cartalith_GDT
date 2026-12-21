# R0 census, lane D: the GDScript shell (`cartalith-native/godot-project/`)

Tree: `C:/cw/r0` (detached at main `926d06b9`, confirmed with `git -C C:/cw/r0 log -1`). Read-only: nothing built, no Godot run,
nothing committed. Every number below came from a script or a grep I name; scripts are copied beside this file in
`shell_census_scripts/` (Python, read-only on the tree, `ROOT` hard-coded to `C:/cw/r0/cartalith-native/godot-project`; run from
that folder as `PYTHONIOENCODING=utf-8 python <name>.py`, **without `-I`** because they import `common.py`; `reach.py`, `eng*.py`, `dead*.py`,
`funcs.py`, `rustfuncs.py` and `dup.py` also drop a `.json` in the working directory, so run them from a scratch folder).
"UNVERIFIED" marks a claim I did not establish. **Line counts** are `src.count('\n')` (equal to `wc -l`); **code LOC** is non-blank lines
that do not start with `#`. Much of this tree is comment (Ruling BK annotation), so code LOC is roughly half of lines.

---------------------------------------------------------------------------------------------------------------------

## 1. What the shell is, split by role

Scope: every `.gd` under `godot-project/` except `addons/` (`find godot-project -name '*.gd' -not -path '*/addons/*' | wc -l` = 1138;
`git ls-files cartalith-native/godot-project | grep '\.gd$' | grep -v /addons/ | wc -l` = 1138, the two agree). Classifier = `common.py::cls()`:

- **product** = `shell/**`, `map_overlay.gd`, `credits.gd`;
- **probe** = root `_*_probe.gd`;
- **rootscratch** = every other root `_*.gd` (helpers, mock servers, bases such as `_pcl_base.gd`, `_finger_helper.gd`, `_llm_mock_server.gd`);
- **tools** = `tools/*.gd` (drive scripts and `DriveCtx`);
- **stray** = `smoke_test.gd`.

Command: `python inv.py` (equivalently `ls shell/*.gd shell/workspaces/*.gd map_overlay.gd credits.gd | xargs cat | wc -l` = 217700, and
likewise `ls _*_probe.gd | xargs cat | wc -l` = 262882, `ls tools/*.gd | xargs cat | wc -l` = 40348; those three I re-ran with `wc`).

| class | files | lines | code LOC |
|---|---:|---:|---:|
| product shell | 156 | 217 700 | 116 862 |
| probe scenes (`_*_probe.gd`) | 806 | 262 882 | 195 104 |
| root scratch (`_*.gd`, not `_probe`) | 34 | 4 423 | 3 210 |
| drives / tools (`tools/*.gd`) | 141 | 40 348 | 31 903 |
| stray (`smoke_test.gd`) | 1 | 22 | 21 |
| **total** | **1 138** | **525 375** | **347 100** |

Product by directory: `shell/` 148 files / 179 946 lines; `shell/workspaces/` 6 files / 25 224; root (`map_overlay.gd` 12 433 lines, `credits.gd`) 2 files / 12 530.
**The test and probe code is 1.4 times the product code by lines** (`262 882 + 4 423 + 40 348` = 307 653 vs 217 700).
Functions in product: 7 937 `func`s, about 106 382 function-body code LOC (`funcs.py`, which splits on `^(static )?func`; nested lambdas are inside their parent).

Non-`.gd` things in the same folder that matter to the split (`git ls-files cartalith-native/godot-project | grep -v '\.gd$'`, `ls`):
760 `.tscn` files (`find godot-project -name '*.tscn' -not -path '*/addons/*' | wc -l`); **757 are `_*_probe`-style probe scenes** (`grep -rn 'ext_resource.*type="Script"' --include=*.tscn` per file,
`comp.py`), 2 are in `tools/` (`drive_vp_host.tscn`, `phscale_vp_host.tscn`), and **exactly one is product: `shell/app.tscn`** (a single node, 241 bytes; it only attaches `app.gd`).
No `[connection]` lines in any `.tscn` (`grep -rh '^\[connection' --include=*.tscn . | wc -l` = 0): **every signal is connected in code.**
Stray, non-code, root-level scratch committed to git: 7 `_sweep_*.png`, `_thumbbench_{corpus,corpus_edges,mutate}.py`, `_thumbbench_{exact,golden}.raw`, `_gif_fixtures/` (14 KB), 8 Python mutation scripts in `tools/` (`ia2_mut.py` ... `touch_grab_mutants.py`).
`export_presets.cfg`: the Android preset excludes `_*` (`exclude_filter="...,_*"`) so root probes stay out of the APK; the **Windows preset has `exclude_filter=""`, so root probes and `tools/` ship in the exe** (read at line 11 of the file; I did not build to confirm what lands in the pck).

### 1.1 Files over 2 000 lines

Command: `python inv.py` (prints all); 61 files exceed 1 000 lines. Over 2 000 (lines / code LOC where measured):

| file | class | lines | code LOC |
|---|---|---:|---:|
| `shell/dcc_shell.gd` | product | 13 636 | 5 845 |
| `map_overlay.gd` | product | 12 433 | 5 632 |
| `shell/engine_bridge.gd` | product | 11 107 | 5 188 |
| `shell/right_dock.gd` | product | 9 818 | 5 285 |
| `shell/menus.gd` | product | 9 162 | 4 416 |
| `shell/app.gd` | product | 8 747 | 4 134 |
| `shell/workspaces/civilization_workspace.gd` | product | 8 487 | n/m |
| `shell/journey_planner_view.gd` | product | 6 853 | n/m |
| `shell/viewport_host.gd` | product | 6 529 | n/m |
| `shell/vault_window.gd` | product | 6 228 | n/m |
| `shell/asset_library_window.gd` | product | 6 002 | n/m |
| `shell/dcc_widgets.gd` | product | 5 632 | n/m |
| `shell/workspaces/world_workspace.gd` | product | 5 482 | n/m |
| `shell/workspaces/cartography_workspace.gd` | product | 4 739 | n/m |
| `shell/faction_roster_window.gd` | product | 4 278 | n/m |
| `shell/data_manager_window.gd` | product | 4 182 | n/m |
| `shell/workspaces/render_workspace.gd` | product | 4 072 | n/m |
| `shell/markdown_editor.gd` | product | 3 885 | n/m |
| `shell/llm_assistant_window.gd` | product | 3 845 | n/m |
| `_factionhub_probe.gd` | probe | 3 576 | n/m |
| `shell/new_world_dialog.gd` | product | 3 182 | n/m |
| `shell/place_editor_window.gd` | product | 2 998 | n/m |
| `shell/dcc_settings.gd` | product | 2 984 | n/m |
| `_ms1swap_probe.gd` | probe | 2 583 | n/m |
| `shell/phone_menu.gd` | product | 2 623 | n/m |
| `shell/dcc_theme.gd` | product | 2 275 | 502 |
| `shell/open_project_dialog.gd` | product | 2 100 | n/m |
| `shell/workspaces/infrastructure_workspace.gd` | product | 2 044 | n/m |
| `shell/label_manager_window.gd` | product | 2 017 | n/m |

(29 rows: 27 product and 2 probes; `git ls-files 'cartalith-native/godot-project/*.gd' | grep -v /addons/ | xargs wc -l | awk '$1>2000'` gives 29, re-run for this file.)
**The six biggest product files (`dcc_shell`, `map_overlay`, `engine_bridge`, `right_dock`, `menus`, `app`) hold 64 903 lines, 30 % of all product lines.**

---------------------------------------------------------------------------------------------------------------------

## 2. Composition graph

### 2.1 Root and boot

- Only product scene: `shell/app.tscn` -> `shell/app.gd`, `class_name DccApp`, `extends DccShell` (`dcc_shell.gd`, 13 636 lines). `project.godot` line 14 is `run/main_scene="res://shell/app.tscn"`.
- **Autoloads in `project.godot`: one, `_fennara_game_capture`** (an editor MCP capture helper under `addons/`; not product). So the shell has **no autoload singletons**: every shared service is a `class_name` with static functions
  (`DccSettings`, `DccTheme`, `DccWidgets`, `DccUnits`, `TradeStore`, `SettlementTypeStore`, `VaultStore`, ...) or an object `DccApp` owns.
- `app.gd::DccApp._ready` (around line 1960): calls `super._ready()` first (comment: must be the root window's first listener), then `bridge = EngineBridge.new(); add_child(bridge)` (line ~1984),
  `viewport = ViewportHost.new()` (~2082), `assistant_window = LlmAssistantWindow.new()` (~2167), `_mount_journey_planner()` (~2268), then `_mount_app_composition()` which calls `menus.build(self, bridge, self)` (~2337).
  `_unmount_app_composition()` / `_remount_composition()` rebuild the same pieces when the form factor reclassifies live (MS-1).
  `app.gd::_register_workspaces` registers the three domain workspaces; `_make_window(field)` is a `match` that builds roughly 25 popup windows on demand. (Counts of windows: UNVERIFIED, I did not count the match arms.)
- `dcc_shell.gd` owns the chrome: `_mount_composition` (986), `_build_desktop_shell` (1347), `_build_menu_bar` (2652), `_build_rail` (4916), `_build_viewport` (6511), `_build_timeline` (6681), `_build_status_bar` (7495), and a parallel **phone shell** (`_build_phone_shell` 7793 and ~14 `_build_phone_*` builders to line 12322). It constructs `CommandIndex`, `PhoneMenu`, `ToolFan`, `ToolStrip`, `PhoneDomainFan`, `ChronosItems`.
- Workspaces: `WorldWorkspace`, `CivilizationWorkspace`, `CartographyWorkspace` are registered by `app.gd` via `register_workspace(id, panel)` (5712). `InfrastructureWorkspace` is composed **by** the civ workspace and `RenderWorkspace` **by** the cartography workspace (domain merge, 2026-08-20); `RightDock` is appended to `_workspaces` though it is not a workspace (`app.gd::_world_workspace` comments this: "found by capability rather than by index").

### 2.2 Who constructs whom (`comp.py`: greps `ClassName.new(`)

`app.gd` constructs 50 product classes: `EngineBridge`, `DccMenus`, `ViewportHost`, the workspaces, `RightDock`, `BusyOverlay`, the windows, the stores.
Second-level builders (measured, `comp.py`): `view3d.gd` -> camera, gate, pick, pick_basic, quadtree, terrain; `context_broker.gd` -> `command_index`, `context_card`, `context_note`, `radial_ring`;
`viewport_host.gd` -> `edge_sliders`, `info_tiles`, `tool_overlay`, `view3d`; `cartography_workspace.gd` -> `colour_paint_tool`, `landmark_filter_panel`, `pin_palette`, `render_workspace`;
`vault_window.gd` -> `markdown_editor`, `vault_privacy`, `vault_side_panel`; `export_dialog.gd` -> `export_overlay` -> `map_overlay`.

### 2.3 `class_name` census (`cn.py` -> `cn_table.txt`)

80 `^class_name` declarations (`grep -rn '^class_name' --include=*.gd . | grep -v addons | wc -l`): 78 in product plus `DriveCtx` (`tools/drive_ctx.gd`) and `LlmMockServer` (`_llm_mock_server.gd`).
Most-used by distinct product files (all-files count in brackets, which includes probes): `DccTheme` 87 (489), `DccWidgets` 73 (129), `DccSettings` 54 (229), `EngineBridge` 38 (78), `DccIcons` 26, `DccApp` 25, `PopoutHost` 19.
`ExportOverlay` and `UrbanLayoutDraw` are reached only by `preload` (no registry entry needed). Registering a new `class_name` needs the `--import` pass (CLAUDE.md).

**Reachability.** From `shell/app.gd`, following `preload`/`load` paths and `class_name` tokens, all 156 product files are reachable and no non-product file is (`reach.py`). That reachability is liberal (a class-name token in a comment counts), so it proves "nothing is orphaned by name", not "everything is live".

### 2.4 Shaders and resources

Eight shader files in `shell/` (`feature_icon`, `lod_tile`, `map_shore`, `river_under_water`, `shore_field.gdshaderinc`, `view3d_quadtree`, `view3d_terrain`; `ls shell/*.gdshader*`), all `preload`ed by `viewport_host`, `map_overlay`, `journey_planner_view` (a second copy of the `lod_tile` preload, line 2912), `view3d_quadtree`, `view3d_terrain`. Theme: `theme/dark_theme.tres` is `project.godot`'s `theme/custom` (line 81); `theme/app_theme.tres` is referenced by no `.gd`, `.tscn` or `project.godot` I searched (`grep -rn 'app_theme' ...` found nothing) - a dead-resource candidate, UNVERIFIED for editor-side use.

---------------------------------------------------------------------------------------------------------------------

## 3. Logic in GDScript that belongs in Rust

Rule (`godot-shell` skill): numerically wrong-able logic belongs in Rust, GDScript only presents. I opened each function named here; LOC from `grp.py` (lines = start-to-end including comments, code = non-comment non-blank).
**Rust equivalent** column: "none found" means I searched the crates by name (`grep -rn <idea> crates/`) and found nothing, not that I proved absence.

| # | file::func | what it does | lines | code LOC | Rust today |
|---|---|---|---:|---:|---|
| 1 | `map_overlay.gd`: `_label_obstacle_grid`, `_mark_box`, `_box_hits_grid`, `_grid_add`, `_box_hits_any`, `_place_with_candidates`, `_sync_follow_lines`, `_follow_line_for`, `_lay_follow_line`, `_line_places`, `_box_hits_grid_except`, `_river_plan_begin`, `_river_view_clip`, `_place_river_label`, `_generalise_run`, `_river_stretches`, `_river_screen_points`, `_ensure_live_label_cull`; plus `_declutter_order`, `_declutter_set`, `_declutter_hidden_settlements`, `_fan`, `_draw_fan_leaders`, `_label_chunk_bounds`, `_weighted_bounds`, `_run_boxes_for` | collision-grid label placement with candidate positions, river-label placement along a polyline, settlement/landmark declutter by priority, pin fan-out | 545 + 348 = 893 | 388 + 296 = 684 | none found |
| 2 | `shell/overlay_adjust.gd` (whole file) | a deliberate **independent port** of `crates/cartalith-godot/src/adjust.rs`: Levels, PCHIP curves (`_pchip_tangents`, `_curve_eval`), OkLab/OkLCh (`srgb_to_oklab`, `oklab_to_srgb`, `_hsl_oklch`), gradient map `_ramp_sample`, sRGB EOTF/OETF; pinned by `_etc3_probe.gd` | 708 | 441 | **yes, a second copy** in Rust (so this is duplication, not missing logic) |
| 3 | `shell/view3d_pick.gd` + `shell/view3d_pick_basic.gd` | CPU mirror of the GPU vertex shaders so a ray can pick terrain | 266 + 283 = 549 | 194 + 218 = 412 | none found; coupled to shader code in `view3d_terrain.gdshader`/`view3d_quadtree.gdshader` |
| 4 | `shell/urban_shore.gd` (whole file; header says "DRAWING ONLY") | grid shoreline tracing `trace_rings`, relax and Chaikin `_smooth_outline`/`smooth_rings`, polygon boolean `_subtract`, `fill_pieces` | 488 | 332 | none found |
| 5 | `shell/pin_marker.gd`: `fan_layout`, `_fan_pass`, `_fan_cluster`, `_scan_clusters`, `_groups`, `_overlaps`, `_ring_layout` | pin declutter/fan; **duplicates** #1's `map_overlay::_fan` | 297 | 258 | none found |
| 6 | `map_overlay.gd` colour guard: `_lin`, `rel_luminance`, `contrast_ratio`, `lab_of`, `delta_e76`, `min_pair_delta_e`, `min_contrast_against`, `_pin_contrast_fix`, `_pin_raw_restyle`, `_push_apart`, `restyle_factions`, `_refresh_styled_factions`, `guard_adjusted_factions`, `_lerp_colors`, `_factions_meet`, `guard_ink_pair`, `guard_ink_pair_report`, `label_guard_summary`, `_treated_mix`; plus `markdown_highlighter.gd::contrast/_luminance` (11 lines, a second WCAG copy) | WCAG contrast, CIE76 delta-E, pushing faction colours apart until each pair clears a threshold | 387 + 11 | 242 + 8 | none found (but `adjust.rs` has the sRGB transfer functions it needs) |
| 7 | `shell/view3d_quadtree.gd`: `node_level_bound`, `pyramid_range`, `build_pyramid`, `_grid_max`, `update`, `make_patch` | CDLOD node-range maths and quadtree selection | 227 | 183 | none found |
| 8 | `shell/view3d_camera.gd` (whole file) | orbit and ortho camera arithmetic | 301 | 152 | none found; **lower value**, it is pure view state and stays correct in any presenter |
| 9 | `shell/colour_paint_tool.gd`: `_simplify`, `_simplify_keep`, `_strengths_for`, `commit_line` | Ramer-Douglas-Peucker thinning of a brush stroke in map kilometres; this feeds a **saved** colour-paint mark | 124 | 99 | `grep -rniE 'douglas|rdp|ramer' crates/` found none |
| 10 | `city_viewer_window.gd::_fit_box` + `fit_with_water`, and **a copy** `right_dock.gd::_plan_fit_box` | the fit rectangle of a town layout (wall ring, else buildings, else streets, plus nearest water) | 76 + 46 = 122 | 59 + 22 = 81 | none found |
| 11 | `shell/chronos_lanes.gd`: `_layout`, `_nice_step` | sub-row packing of timeline items and nice-step axis | 83 | 68 | none found |
| 12 | `shell/vault_compare.gd::changed_lines` (whole file) | LCS line diff for note versions | 67 | 50 | none found |
| 13 | `shell/new_world_dialog.gd::plates_for_km` (1652), `effective_plates`, `_update_derived_readout`, constants `PEAK_BYTES_PER_CELL`, `PHONE_CEILING_CELLS` | **writes `tect.plates` from the map width**: `clamp(round(6+30*ln(km/200)/ln(40075/200)),4,40)`. A generation-affecting rule that exists in no Rust file I searched. `effective_plates` mirrors the engine's `clamp(round(4+frag*24),4,40)`; the memory model (190 B/cell) is also GDScript | 86 | 42 | **none; smallest item but the only one that changes a generated world** |

Items 1-13 sum to **about 3 100 code LOC (about 4 400 lines), roughly 2.7 % of the 116 862 product code LOC**, if all were moved. Lower-confidence further candidates, **opened but not costed**
(each is a sum, sort or step that a second front end would have to redo): the "total population / largest settlement" sums in `right_dock.gd`, `faction_roster_window.gd` (~930), `civilization_workspace.gd::_fill_population` (~3464), `world_data_window.gd`;
the population-descending sort (eight settlement-sort sites plus one species sort, see `similarity_shell.md` F10); `right_dock.gd::_nearest_settlement_text` (18 lines, Euclidean grid distance **with no X-wrap handling**; whether worlds can wrap in the path this reads is UNVERIFIED, so this may be a correctness bug on wrapped worlds); `viewport_host.gd::_ef9_plan` (39 code LOC) and `_update_lod` (121 code LOC) which mostly orchestrate engine LOD queries (`lod_ef9_gain`, `lod_ef9_boost_tiles` ...) and are borderline; `llm_place_facts.gd::gather` (151 code LOC, an orchestrator of engine reads whose neighbour choice is already Rust); `markdown_editor.gd` (3 885 lines; about 900 LOC of static text transforms, a markdown-to-BBCode renderer; low priority); `data_manager_window.gd` byte-per-pixel estimates (23 B/px).
**Kept in the shell on purpose** (presentation): `DccTheme.classify` (dp classifier with hysteresis), `DccUnits` (display-only unit conversion), widget layout, the `UndoGroup`/`LookHistory` undo stacks (but see 3.2).

### 3.1 The finding that matters for "thin enough to replace the GUI"

Measured numbers say the shell is **thin in numerics (about 3 % of product code is engine-grade logic) and thick in orchestration**. Four places where a replacement GUI would have to re-implement behaviour, not just drawing:

1. **`EngineBridge` is a 1:1 mirror of the engine, not a domain API.** 820 funcs (781 public), 811 `world_gen` call sites, 759 distinct engine methods (`eng3.py`, `eng4.py`). A new front end must re-bind about 800 names; there is no smaller facade.
2. **The civilisation passes after "New world" run through UI button handlers, not engine APIs.** `auto_populate.gd::AutoPopulate.run(app, populate)` calls `civ._populate_world_now`, `_after_civ_layer_replaced`, `_clear_places_now`, `_clear_territory_now`, `infra._clear_ways_now` and `carto.*` by name after finding the workspaces with `app.get("_workspaces")` (section 9, New world). The sequence "populate, clear, recompute" is therefore owned by workspace widgets.
3. **The project save document set is assembled in GDScript.** `app.gd::_project_documents` adds `OVERLAY_ADJUST_SLOT`, `STYLE_SLOT`, `entities/journeys.json`, `annotations/measurements.json`, `BOOKMARKS_SLOT`, the assistant conversation slot, and `library/settlement_types.json` on top of `bridge.project_engine_built_documents()`; `_restore_project_documents` (5774) reads them back. A second front end that forgets one silently drops user data.
4. **Stateful stores live in the shell**, not in the engine: `TradeStore` (trade match and food shed), `SettlementTypeStore` (`document()`/`restore_document()`, saved), `LookHistory`, `UndoGroup` (grouped undo with parameter snapshots), `YearRecordHistory`, `VaultStore` (JSON under `user://`). These are the shell's own truth, so they cannot be swapped with the GUI.

### 3.2 Rust-side surface that nothing in the shell calls

`rustfuncs.py`: 929 `#[func]` attribute lines in `crates/cartalith-godot/src` (`grep -rn '#\[func' crates/cartalith-godot/src | wc -l`); my extractor matched 928 `fn`s / 927 distinct names (one attribute is not followed by a `fn` within 8 lines, UNVERIFIED which). **62 names never appear as a token in product `.gd`**; 14 appear in no `.gd` at all
(including probes): `timeline_export`, `timeline_imported_counts`, `geojson_inspect`, `knowledge_world_input_json`, `asset_pack_colour`, `route_join_ways`, `is_cancelled`, `is_finished`, `ns_can_undo_rename`, `arc_label_line_width`, `set_river_deltas`, `set_river_meander`, `rock_lod_detail`, `town_frozen_count` (12 on `WorldGen`, 2 on `LlmStream`).
Caveat from `CODEBASE_REFACTOR_PROPOSAL.md` §3.2 item 2: names can be built dynamically; I found the `"build_" + key` pattern in `context_modules.gd` and nothing else, so these are **candidates only, UNVERIFIED** against `tasks.json` (the assistant action catalogue, which I did not read).

---------------------------------------------------------------------------------------------------------------------

## 4. Engine surface the shell uses

### 4.1 The object and its guards

`EngineBridge` (`shell/engine_bridge.gd`) holds `var world_gen: WorldGen = WorldGen.new()`. In that file (`eng3.py`, plus grep):
`world_gen.call(` x3, `world_gen.callv(` x19, `_has("...")` x735 (a `has_method` wrapper), raw `has_method(` x19, **811 `world_gen` call sites**, 759 distinct engine methods.
Across all product files, 799 distinct engine method names are called (direct calls plus `call("name")`/`callv`), and 739 distinct names are `has_method`/`_has`-guarded (1 of those is never called).
**Consequence:** a Rust rename compiles and then silently returns the guard's default at run time (MISTAKES: "`cargo test` cannot see a broken shell").

### 4.2 Wrapper callers (the intended path)

`eng5.py`: 2 047 call sites of `EngineBridge` wrappers from product files, using 708 of the 820 wrapper funcs, in 82 files (receivers `bridge` 1 219, `_bridge` 291, `app.bridge` 47, others). Top callers (call sites): `right_dock` 184, `world_workspace` 169, `vault_window` 169, `cartography_workspace` 149, `civilization_workspace` 130, `menus` 110, `app` 90, `viewport_host` 85, `faction_roster_window` 77, `asset_library_window` 69.
74 public wrappers have no product caller by that pattern (UNVERIFIED: a caller through a differently named receiver or a `call(...)` string would be missed).

### 4.3 Files that bypass `EngineBridge`

Format: calls on the engine object itself (guards by `has_method`). Method names given where I read them. Regex-based, so treat as a floor. **About 81 direct calls in 21 files**, against 2 047 wrapper calls.

| file | calls (guards) | methods seen |
|---|---:|---|
| `chronos_prompt.gd` | 9 (0) | n/m |
| `app.gd` | 8 (7) | `bank_sites_offer`, `get_seed`, `get_world_name`, `town_rules_offer` |
| `view3d_quadtree.gd` | 7 (4) | `lod_prepare`, `view3d_request_tile`, `view3d_take_ready`, `view3d_world`, `get_appearance`, `get_npr` |
| `chronos_items.gd` | 6 (0) | n/m |
| `data_manager_window.gd` | 6 (6) | `export_*` |
| `llm_place_facts.gd` | 6 (4) | n/m |
| `asset_library_window.gd` | 5 (5) | `as_collections` |
| `export_dialog.gd` | 5 (4) | `export_image_estimate`, `export_print_sheet`, `export_raster_widths`, `print_sheet_plan` |
| `llm_facts.gd` | 5 (3) | n/m |
| `world_workspace.gd` | 5 (4) | `apply_force_lake`, `erode_op`, `geo_clock_readout`, `river_at`, `sea_level_live_note` |
| `dcc_shell.gd` | 4 (4) | `tl_override*`, `timeline_items`, `get_seed` |
| `view3d_terrain.gd` | 4 (3) | n/m |
| `gen_info_dialog.gd`, `llm_knowledge.gd`, `right_dock.gd` (`river_at`, `river_visible_near`) | 2 each | |
| `journey_planner_view.gd` (`jp_reroute`; 6 guards), `new_world_dialog.gd`, `resource_overlay.gd`, `view3d.gd` (`encode_png_srgb`), `civilization_workspace.gd` (`get_cultures`) | 1 each | |
| `undo_group.gd` (`get_instance_id`), `phone_menu.gd`, `menus.gd` | `has_method` only | |

Five files reach through `bridge.get("world_gen")` (alias `wg`): `llm_facts`, `llm_knowledge`, `llm_place_facts`, `view3d`, `world_workspace`.

### 4.4 Other engine classes created outside the bridge

- `LlmStream` instantiated by `ClassDB.instantiate` in `llm_run.gd` and `llm_consent.gd`; 12 methods used (`reset`, `prepare`, `prepare_continue`, `pending_needs`, `edit_revise`, `on_transport_error`, `on_connect_error`, `on_end`, `on_chunk`, `on_head`, `cancel`, `knowledge_limits`).
- `LlmModels` in `llm_models.gd` (`begin`, `cancel`, `max_body_bytes`, `on_response`, `on_fault`).
- **A second `WorldGen`** at `open_project_dialog.gd:1928` (`ClassDB.instantiate("WorldGen")`, calls `project_height_samples`) used to preview a project file without touching the live world.
- `Trace` (`app.gd:1961`, `menus.gd:4693/4695`, `llm_run.gd`).
- Inside the bridge: `GenerationProgress` (~397) and `LlmBridge` (~404; `llm_profiles_*`, `llm_key_*`, `llm_gpu_plan*`, `llm_endpoint_info`, `llm_classify_host`).

---------------------------------------------------------------------------------------------------------------------

## 5. Settings and user-data persistence

Context: MISTAKES row "Persist a per-user setting from a shell script". Command for every row: `sett.py`, plus `grep -rn 'ConfigFile' --include=*.gd shell map_overlay.gd`.

- **`ConfigFile` is used in exactly one product file: `shell/dcc_settings.gd`** (lines 149, 161, 175, 226, 253, 257). File `user://cartalith_settings.cfg` (`CODEBASE_INVENTORY.md` says 44 keys in 29 sections; my count is 31 `^const _SEC_` lines (`grep -c '^const _SEC_' shell/dcc_settings.gd`; my notes said 32, this re-run is the one to trust); the two differ by definition of "section" and I did not reconcile them).
- `DccSettings` has 211 static funcs, 75 of them writers (`set_*`, `remember_project`/`forget_project`, `save_layout`, `llm_*`, `quick_bar_*` ...). Sections include: storage_roots, recent, gpu, cpu, autosave, tiles_lod, lighting, theme, units, graphics, layout, atlas, window_sizes, handedness, stylus, ui_scale, text_size, view3d, landmark_layer, asset_library, llm, llm_profiles, popout, quick_bar, bank_sites_offer, city_look, marker_style, pin_palette, shortcuts_*, context_panel, vault_note_folders.
- Safety: `write_text_atomic` (public, also used by `vault_store.gd`), `.tmp` recovery, backup of an unreadable file, `reset_to_defaults` keeps `RESET_KEEP_SECTIONS`.
- **206 distinct `DccSettings.*` names are used outside the file.** Top callers (call sites): `menus` 200, `llm_settings_window` 50, `quick_bar_window` 48, `app` 39, `llm_assistant_window` 36, `llm_profiles` 30, `dcc_shell` 29, `map_overlay` 25, `view3d` 22.
  So settings are read directly by presentation code everywhere: there is no settings port a second GUI could replace.
- Other user-data files written from GDScript:

  | file | what |
  |---|---|
  | `vault_store.gd` | `user://markdown_vault.json`, `markdown_vault.pre_project.json`, `markdown_vault_index.json`, `markdown_vault_prefs.json` (`load_into`, `save_from`, `load_index_into`, `save_index_from`, `load_prefs_into`, `save_prefs_from`) |
  | `name_style_library.gd` | `user://name_styles/style_<id>.csv` (per-device library, Ruling FZ) |
  | `quick_bar_window.gd` | JSON export/import of the quick bar |
  | `diagnostic_report.gd` | writes a diagnostic report |
  | `engine_bridge.gd:2889` | writes a JSON file (which, not read) |
  | `menus.gd:6757` | atlas export bytes |
  | `data_manager_window.gd`, `asset_library_window.gd:4675`, `view3d.gd:1486` (PNG) | text/bytes exports |

- **Town layouts:** the shell never reads or writes `entities/town_layouts.json`; it only calls `bridge.town_layouts_rev` and `faction_roster_window::_forget_town_layouts`. Good: the layout save rules (Ruling GZ) are engine-only.
- **Export presets:** `export_dialog.gd::PRESETS` is a `const` table (Player/DM layer switches); nothing is persisted. There is no `ConfigFile` for export.
- **Vault:** the vault content lives engine-side (`bridge.vault_*`, 135 calls in `vault_window` alone); the shell persists the *store file* (above) and `vault_note_folders`. SAF below.
- **Project documents** saved from GDScript: see 3.1 item 3.
- **Android SAF touchpoints:** `vault_saf_android.gd` (272 lines, `JavaClassWrapper`/`AndroidRuntime`, `DocumentsContract`), `vault_saf_connect.gd` (158; `DisplayServer.file_dialog_show` OPEN_DIR then `bridge.vault_connect_saf`), `vault_saf_handler.gd` (560; `_saf_dispatch`), `browse_dialog.gd` (`_saf_*` materialise a picked document into a file), `lag_log.gd` (preloads the handler), `llm_net_hint.gd` (an `Intent` through `JavaClassWrapper`), `pen_link.gd` (`Engine.get_singleton("CartalithPen")`, `OS.request_permission`), `app.gd:8370/8394` (`CartalithPen`). None of this is exercised on the PC; I read none of the bodies beyond their headers and call sites.

---------------------------------------------------------------------------------------------------------------------

## 6. Threads

Commands: `grep -rn -E 'Thread\.new|WorkerThreadPool|Mutex|Semaphore|call_thread_safe' --include=*.gd shell map_overlay.gd`, `grep -c 'call_deferred' ...`.

- **`Thread` appears only in `engine_bridge.gd` and `llm_wire.gd`.** No `WorkerThreadPool`, `Semaphore`, or `call_thread_safe` anywhere in product.
- `engine_bridge.gd`: six `Thread.new()` at lines ~1133, 1291, 3387, 7546, 10822, 10877 with workers `_worker` (generate, 1197), `_import_worker`, `_open_warm_worker`, `_region_new_world_worker`, `_landmark_worker`, `_landmark_refine_worker`.
  Hand-back is always `call_deferred`: `_finish` (1217), `_finish_import`, `open_warmed.emit`, `_finish_region_new_world`, `_finish_landmark`, `_finish_landmark_refine`; plus a coalescing `annotations_edited` deferral (~4461).
  Each worker takes the engine object exclusively: the rest of the shell guards with `_engine_readable()` / `bridge.generating` (`_engine_busy()` exists twice, `right_dock.gd` and `world_workspace.gd`, see `similarity_shell.md` F7).
- `llm_wire.gd`: `Thread` plus `Mutex` (`_mutex` lock/unlock at lines ~105-179; worker `_run` at ~203) polling `HTTPClient`; the **main thread** feeds `LlmStream` (the Rust state machine). `LlmRun._exit_tree()` and `DccApp._exit_tree()` join workers (`llm_assistant_window.gd` header comment, line ~88).
- `call_deferred` tokens: 168 in product (top: `dcc_shell` 38, `app` 20, `cartography_workspace` 15, `vault_window` 15, `llm_assistant_window` 12, `engine_bridge` 8). Most are not thread hand-offs but "wait until the tree settles".
- Timer-polled engine jobs (not threads): `engine_bridge::_market_poll`, `export_overlay` `export_session_poll`, `viewport_host::_drain_lod_tiles`, `map_overlay::_feature_poll`; the Rust side owns the worker.
- **Synchronous main-thread work under `busy_overlay.busy_run`** (which waits two paint frames so the overlay shows): save, open (the non-warm path), bake, erosion ops, civ recompute/populate, finishing. This is the freeze a user sees; none of it is threaded.

---------------------------------------------------------------------------------------------------------------------

## 7. Dead-code candidates

Method (`dead.py`, `dead2.py`): for every product `func`, count the identifier as a token across all product `.gd` with `#`-comment lines stripped (strings and `call("name")` count as uses); then check non-product `.gd`
(probes, tools) and `.tscn`/`.tres` text separately; virtual overrides (`_ready`, `_draw`, `_input` ...) are excluded by a hard-coded list.

- 121 raw candidates: **90 referenced only by probes/tools ("tests_only", 410 LOC)** and **31 referenced nowhere (256 LOC)**.
- **Correction:** 9 of the 31 are `context_modules.gd::build_*`, invoked dynamically by `Callable(self, "build_" + key)` (line ~89), so they are live. **22 functions, about 150 LOC, remain.** Each re-grepped as appearing only in its own file across `godot-project` and `crates`:

  `pin_marker.gd::fan_lifts`, `llm_assistant_window.gd::_entity_fields`, `colour_paint_tool.gd::_simplify`, `dcc_settings.gd::all_roots`, `dcc_settings.gd::pressure_mapping_text`, `dcc_widgets.gd::stale_mark` (the name also appears in `civilization_workspace.gd`, apparently in a comment), `llm_profile_switch.gd::selected_id`, `markdown_editor.gd::insert_note_link`, `workspaces/workspace.gd::_not_built`, `map_overlay.gd::set_selected_label`, `map_overlay.gd::get_overlay_adjust`, `adjust_panel.gd::current_layer`, `busy_overlay.gd::message_tier`, `solid_extent`, `engine_kind`, `context_card.gd::in_submenu`, `info_tiles.gd::tile_at`, `pen_link.gd::device_name`, `phone_menu.gd::peek_grab_rect`, `right_dock.gd::note_dirty`, `view3d_quadtree.gd::node_cap`, `patch_triangles`.

  Note `colour_paint_tool.gd::_simplify` is also in the section-3 list: it is dead and `_simplify_keep` is the one that runs.
- Signals: exactly one never referenced, `DccShell.tool_changed` (its own comment says it is never emitted). `urban_layouts_needed` and `open_warmed` **are** emitted (via `.emit.call_deferred`); an early run of mine reported them dead because of a regex bug, and I withdrew that.
- Files and resources: `theme/app_theme.tres` (section 2.4); the 14 Rust `#[func]`s of 3.2 are the converse (dead on the Rust side).
- **Dead by volume, not by symbol:** the 757 probe scenes and 806 probe scripts (262 882 lines) are 40 % of everything in `godot-project/`; whether each still passes is not something I checked (no Godot run). The refactor's R4 decides their fate.
- **Checks run:** token scan across product, probes, tools, `.tscn`, `.tres`; the `"build_" +` dynamic-prefix grep; re-grep of each of the 22 across `crates/`.
  **Checks NOT run:** per-class symbol resolution (a common name such as `refresh` masks a dead method of the same name in another class, so the true dead set is larger); dynamic names beyond the one prefix; `project.godot` and shader references; the assistant action catalogue `tasks.json`; unused `const`s and `var`s; unused `signal`s beyond the one found; unused `class_name`s (all 78 are used by token).

---------------------------------------------------------------------------------------------------------------------

## 8. Probe, drive and tool code (the 1 000-file tail)

Not product, but 60 % of the tree, so its shape matters to the refactor. Details and boilerplate counts are in `similarity_shell.md` F9. Headlines: 806 probe scripts (`_*_probe.gd`), 757 scenes; 712 of 806 `extends Node`, 74 `extends SceneTree`; 624 boot `app.tscn`; 486 call `generate`/`generate_sized`; 720 call `get_tree().quit(`
with exit codes 0 pass / 1 check failed / 2 bad argument or watchdog; 128 `_*.gd`/tools files reference the shared harness `tools/drive_ctx.gd::DriveCtx` and **0 of the 806 `_*_probe.gd` do** - the probe population predates the harness and reimplements it per file.
(`boiler.py`.)

---------------------------------------------------------------------------------------------------------------------

## 9. Critical end-to-end workflows

Entry handler, then the chain of shell files and engine calls. Symbols I opened are named; line numbers drift.

**New world.** File menu (`menus.gd`) -> `app.gd::open_new_world` (~5613; refused in session mode; on phone via `DccWidgets.phone_present`) -> `new_world_dialog.gd` (`generate_checked` -> `confirm_phone_memory_then` -> `_generate_then_populate` ~2791, which arms a one-shot `bridge.generation_finished.connect(_on_created_world)`) -> `EngineBridge.generate(r, new_world)` (~1076).

**Generate.** `generate()` starts a `Thread` running `_worker` (~1197): `world_gen.generate_sized` or `generate_world_structure_sized`, then `warm_render_caches` if `warm`, then `_finish.call_deferred` (~1217) -> `generation_finished(ok)`. `busy_overlay.gd` listens to `generation_started` and `generation_stage`; `app.gd::_wire_status` writes "generated · N.Ns".

**Civilisation passes.** `new_world_dialog.gd::_on_created_world` (~2799; awaits two frames) -> `auto_populate.gd::AutoPopulate.run(app, populate)` -> UI handlers by name (3.1 item 2): `civilization_workspace.gd::_populate_world_now` (2879; `await app.busy_run("populating world…", bridge.civ_populate)`), `_after_civ_layer_replaced` (2998), `_clear_places_now` (2955), `_clear_territory_now` (2979), `infrastructure_workspace::_clear_ways_now`, `cartography_workspace` methods. Recompute of stale stages: `app.gd::_recompute_stale` (3475) -> `busy_run("finishing…", bridge.world_gen.recompute_stale_stages)` (**a bypass**, 4.3).

**Save.** `app.gd::save_project` / `save_project_as` (~6276/6288) -> `_write_project_busy` (6659) -> `busy_run("saving project…")` -> `_write_project` (6620: `_project_documents()`, `_save_blocked_by_space`, `_capture_preview_png`, `bridge.save_project` which calls `project_save_with_documents`) -> `current_project_path`, `DccSettings.remember_project`. Save as uses `DccBrowseDialog.choose_save_path`.

**Reopen.** `app.gd::open_recent_project` (5990) or `open_project_busy` (6671) -> `busy_run("opening project…")` -> `_load_project` (5911) -> `EngineBridge.load_save_warmed` (open-warm `Thread`) or `load_save` -> `_restore_project_documents` (5774) -> `new_world_dialog.adopt_opened_world` -> `world_loaded` -> `_refresh_world_dependent` (3533: clears `TradeStore`, `look_history`, `year_history`, and calls `on_world_changed` on every workspace). Warnings from `bridge.last_open_warnings` are shown by `_plain_open_warning`.

**Export.** `app.gd::open_export_dialog` (~7814) -> `export_dialog.gd::_begin_export` (~781). Image route: `export_overlay.gd::run` (~424) over `export_session_begin/poll/submit_tile/close/abort` through a local `_engine(bridge, name, args)` helper that uses `bridge.callv` (**a second wrapper beside `EngineBridge`**). PDF route: `_bridge.world_gen.print_sheet_plan` then `export_print_sheet` directly (**bypass**). `data_manager_window.gd` has the other routes (`export_raster_*`, tiles zip, GeoJSON, channel atlas), also direct.

**Vault.** `app.gd::open_vault` / `open_vault_overview` / `open_vault_browse` (~7554-7565) -> `vault_window.gd` (135 `bridge.vault_*` calls), `vault_side_panel.gd` (21), `vault_store.gd` (the `user://` JSON), `markdown_editor.gd`, `vault_compare.gd`, the SAF files of section 5; the store-changed handler is wired in `app._make_window`.

**Assistant.** `app.gd::open_assistant_panel` (~7591) / `open_assistant_settings` (~7579); `assistant_window = LlmAssistantWindow.new()` -> `_on_send` (`llm_assistant_window.gd:2125`) -> `llm_run.gd::LlmRun.begin(settings, capability, consented, args)` (170; `LlmStream` through `ClassDB`: `prepare`, `prepare_continue`, `on_chunk`, `Trace.event`) -> `llm_wire.gd` (Thread + Mutex over `HTTPClient`) -> actions applied by `llm_actions.gd`, `llm_view.gd`, `llm_edit.gd`, `llm_region.gd` (through `bridge.*` wrappers: `settlements`, `region_get`, `param_get`, `region_paint_*`, `region_edit_*`, `landmark_kinds`, ...) and facts gathered by `llm_facts.gd`, `llm_place_facts.gd`, `llm_knowledge.gd` (these three use `bridge.get("world_gen")`, a bypass); keys, profiles and consent in `DccSettings`, `llm_profiles.gd`, `llm_consent.gd`; `LlmBridge` ops via `EngineBridge._llm`.

---------------------------------------------------------------------------------------------------------------------

## 10. What I did NOT read

- **I did not read most function bodies.** The 156 product files hold 7 937 functions; I opened the ones named in this file (a few hundred lines at a time) and surveyed the rest with scripts. A claim marked with a function name was read at that function; a count was produced by a script.
- Did not run Godot, cargo, devices, or any probe. Whether probes pass, whether the shell parses, and whether the Windows exe really bundles root probes: **UNVERIFIED**.
- Did not read: `menus.gd` (9 162 lines) beyond its function list, `dcc_shell.gd` beyond the builder list, `right_dock.gd` beyond the functions named, `journey_planner_view.gd`, `faction_roster_window.gd`, `data_manager_window.gd`, `asset_library_window.gd`, `place_editor_window.gd`, `label_manager_window.gd`, the 806 probes (counted by grep only), `tools/*.gd` (counted), `addons/` (excluded by instruction), `theme/*.tres` contents.
- Did not read any Android code beyond SAF/pen file headers and call sites; the Kotlin plugin is out of scope.
- Did not read `tasks.json`, so the dead-Rust-func list (3.2) and the dead-GDScript list (7) are not checked against the assistant action catalogue.
- Did not verify the `_has("...")` guard strings against `#[func]` names (i.e. which of the 735 guarded names no longer exist in Rust); doing it needs a join of `eng_calls.json` against `rust_funcs.json`, which I computed only in aggregate (759 vs 928). **That join is the single most useful next check** because it finds shell calls that already silently do nothing.
- The reachability proof (2.3) and the dead-code scan (7) are token-level, not resolved by class or scope.
- Counts of ".new() sites by widget class" are in `similarity_shell.md`; the 25-window `match` count in 2.1 is approximate.
- `OUTSTANDING_WORK.md`, `STATUS.md` were not consulted for status (this lane is a measurement, not a status statement); I read `PROGRAM_OUTLINE.md` §2.2, 2.4, 2.5, 4.8, `CODEBASE_REFACTOR_PROPOSAL.md` §1-4, 8 and the top of `MISTAKES.md`.
