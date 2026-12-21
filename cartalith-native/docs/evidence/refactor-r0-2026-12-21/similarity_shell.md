# R0 similarity input, lane D: the GDScript shell (`cartalith-native/godot-project/`)

Tree: `C:/cw/r0` (detached at main `926d06b9`), product code = `shell/**`, `map_overlay.gd`, `credits.gd`; probe and tool code where a family names it.
Read-only; nothing built, no Godot run, nothing committed. Purpose, as for `similarity_civ_urban.md`: for each family, list every implementation I found and what
differs. **This file does not judge sameness**; a later run does. "Same" means "I read both and the cited feature matches".

How to read the columns (kept identical to `similarity_civ_urban.md` so a later tool can read both).
- **callers**: a measured count of lines containing the token as a word, `grep -rn -w -E '<name>' --include=*.gd shell map_overlay.gd | grep -v -E ':\s*#' | wc -l`, run from
  `godot-project/`. Definition lines are included; probes are excluded unless stated; a common word over-counts by homonyms. "n/m" = not measured.
- **element, precision**: the type the code works in. GDScript `float` is 64-bit; `Vector2`/`Color`/`Rect2` are 32-bit floats in a default Godot build; `Packed*Array` are 32-bit. I did not verify the build is not `double`-precision (UNVERIFIED).
- **tie-break / visit order**: what I read the code do.
- **NaN**: **n/a for nearly every shell row** (presentation code); where a row sorts or compares floats I say what I read, otherwise `not read`.
- **parity-bound**: this lane has no JS golden to match, so the column says `free` (this port's own), `engine mirror` (a copy of a Rust rule, pinned by a probe), `reference` (copied from the reference HTML by line range), or `UNVERIFIED`.
- Symbols opened are named in the implementation column with `file::func`; line numbers are at `926d06b9` and drift. The reproducible scripts are in `shell_census_scripts/`.

Order below is by cost of the duplication as I read it (ranked at the end), not by file.

---------------------------------------------------------------------------------------------------------------------

## F1. Widget builders

`DccWidgets` (`shell/dcc_widgets.gd`, 5 632 lines, 122 static funcs) is the intended single source. The table lists the builder per control kind and the places that build the same control by hand.

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `DccWidgets.slider` (~573) | 70 (`DccWidgets.slider` prefixed) | `HSlider` + value label, `float` | n/a | not read | free | the labelled slider with step/range from the caller |
| `DccWidgets.dock_slider` (~711) | 30 | same | n/a | not read | free | compact dock variant (value inside the row) |
| `DccWidgets.stack_slider_row` | n/m | same | n/a | not read | free | a slider row for an adjustment stack |
| raw `HSlider.new()` in product: `app` x2, `asset_library_window` x2, `dcc_shell`, `dcc_widgets` (the builders), `right_dock` x2, `view3d` x2, `render_workspace` x2 | 12 sites in 7 files (`grep -rn 'HSlider\.new()' --include=*.gd shell map_overlay.gd`) | `HSlider` | n/a | not read | free | each wires its own range, step, theme and signal; not routed through the builders |
| other slider-like builders: `edge_sliders.gd` (viewport edge sliders), `ramp_bar.gd` (interactive ramp), `colour_paint_tool.gd` (a slider spec dict), `quick_drawer.gd`, `quick_bar*.gd` | n/m | custom `Control` draws | n/a | not read | free | draw and hit-test their own track; none uses `DccWidgets.slider` |
| `DccWidgets.number` (~1228) | 29 | `SpinBox`/`LineEdit`, `float` | n/a | not read | free | numeric field; raw `SpinBox.new()` 15 sites in 6 files, raw `LineEdit.new()` 60 sites in 27 files |
| `DccWidgets.toggle` (~755) / raw `CheckBox.new()` | 62 / 24 sites in 11 files | `CheckBox` | n/a | n/a | free | the builder styles and labels; raw sites style by hand |
| `DccWidgets.choice` (~829) / raw `OptionButton.new()` | 109 / 25 sites in 13 files (`export_dialog` 7) | `OptionButton` | n/a | n/a | free | same split |
| `DccWidgets.chip` (~1897), `segment` (~1934) | 70 / 66 | `Button` toggles | n/a | n/a | free | other chip builders: `assistant_chip.gd`, `element_chips.gd` |
| `DccWidgets.action` (~1389), `text_button` (~3896) / raw `Button.new()` | 364, 37 / 147 sites in 43 files | `Button` | n/a | n/a | free | `action` adds the command-marking hook (`as_command`); raw buttons do not become indexable commands |
| `DccWidgets.section` / `group` / `category` / `stage_category` / `note` | 270 / 120 / 37 / n/m / 808 | `VBoxContainer` rows, `Label` | n/a | n/a | free | `category_expander` exists **twice, identical bodies** (see F15) |
| `DccWidgets.confirm` / `prompt` / `custom_dialog` (~4998) / `modal_card` (~5195) | 30 / 15 / n/m / 25 | modal dialogs | n/a | n/a | free | vs raw `AcceptDialog.new()` 11 sites in 7 files and `ConfirmationDialog.new()` 11 sites in 7 files; `vault_folder_pick.gd` reaches `custom_dialog` through an alias constant `DccWidgetsRef` |
| `DccWidgets.phone_present` / `phone_window` | 58 / n/m | presents a window as a sheet on phone | n/a | n/a | free | `menus.gd`, `asset_library_window::_popup_full` and `data_manager_window::_popup_full` re-derive the phone check (F15) |
| raw containers: `PanelContainer.new()` 112 sites / 31 files, `ScrollContainer.new()` 77 / 41, `PopupMenu.new()` 56 / 10 (`menus.gd` 43), `ColorPickerButton.new()` 12 / 8, `ProgressBar.new()` 2 | grep as above | n/a | n/a | n/a | free | `ProgressBar` only in `export_dialog.gd:355` and `right_dock.gd:3478` (an opacity readout, not progress) |

Commands: `grep -rn -E 'DccWidgets\.(slider|dock_slider|number|toggle|choice|chip|segment|action|text_button|section|group|category|note|confirm|prompt|modal_card|phone_present)\(' --include=*.gd shell map_overlay.gd | wc -l` per name; raw sites `grep -rn -E '\b(HSlider|Button|PanelContainer|ScrollContainer|PopupMenu|LineEdit|OptionButton|CheckBox|SpinBox|ColorPickerButton|AcceptDialog|ConfirmationDialog)\.new\(' ...`.
Reading: the builders are used heavily (about 2 200 prefixed call sites, the sum of the per-name counts above), and hand-built controls exist **beside** them for every kind, so a style change at the builder does not reach the raw ones. I did not open each raw site to see whether it restyles the control to match.

## F2. Theme and style constructors

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `DccTheme.panel`, `pill`, `button_box`, `field_box`, `flat`, `empty`, `inset`, `active_row` (`shell/dcc_theme.gd`) | `DccTheme` is used in 87 product files (`cn.py`) | return `StyleBoxFlat` | n/a | n/a | free | the named constructors; colours by token name via the active palette |
| `DccTheme.label`, `mono_label`, `header`, `hero`, `hero2`, `spacer`, `apply_theme` | n/m | `Label`/`Control` | n/a | n/a | free | text constructors reading `FS_*` size constants and the UI/phone scale |
| raw `StyleBoxFlat.new()` outside `dcc_theme.gd`: 40 sites in product (`dcc_widgets` 7, `label_manager_window` 3, `chronos_prompt` 3, others singly; `grep -rn 'StyleBoxFlat\.new()' --include=*.gd shell map_overlay.gd`; `dcc_theme.gd` itself holds 6) | 40 | `StyleBoxFlat` | n/a | n/a | free | bypass the theme-token API; whether they use token colours or literals I did not check per site (UNVERIFIED) |
| `theme/dark_theme.tres` (project theme, `project.godot` line 81) | 1 | resource | n/a | n/a | free | a **second style source** the code comments reference (`data_manager_window.gd:1244`, `dcc_shell.gd:3020`); `theme/app_theme.tres` has no reference I could find |

Difference worth recording: three style sources exist (the `.tres`, `DccTheme` constructors, raw `StyleBoxFlat`); which wins for a given control depends on whether the control was built through `DccTheme`/`DccWidgets` or not.

## F3. Form-factor classification (phone / tablet / desktop, touch)

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `DccTheme.classify(px, density, ui_scale, touch, density_known, current)` (`dcc_theme.gd` ~1503, 24 code LOC) | called from `dcc_shell.gd::_compute_layout_mode` | `Vector2` px to dp via `k = density * ui_scale`; returns dict `{dp, short_dp, aspect, phone, landscape, width_class}` | **hysteresis**: when `current` says phone, the aspect and size lines move by `BAND_ASPECT`/`BAND_DP` so a window does not flap | non-positive size or `k` returns `current` (or a zeroed dict) instead of dividing | free (Ruling EG 2026-11-07/08; MS-1 spec §3.1) | the one classifier; owns `PHONE_ASPECT_MAX := 0.6`, `TABLET_MIN_DP`, `WIDTH_CLASSES` |
| `DccTheme.is_phone()` (1391) / `is_tablet()` (1427) / `is_touch()` (1350) / `phone_scale()` (1414) | 89 lines in 31 files / 187 in 41 / 72 in 30 / 40 in 17 (`grep -rn -E 'DccTheme\.is_phone\(\)' ...`) | `bool`, `float` | n/a | n/a | free | read **static** state `_phone_mode`, `_touch`, `_phone_scale` set by the shell |
| `DccShell._compute_layout_mode` (1974), `_density` (1727), `_ui_scale` (1743), `_desktop_max_scale` (1764), `is_phone()` (4790), `phone_scale()` (4795), `_phone_scale_for`, field `_touch` set at ~907 | `app.is_phone()` 8 lines in 5 files | `float`/`bool` | n/a | n/a | free | **the same answers held a second time as instance state** on `DccShell` and copied into `DccTheme` by `set_layout`; the two can disagree between `_compute_layout_mode` and the next call |
| `_touch` seed: `--force-touch` and `DisplayServer.is_touchscreen_available` (`dcc_shell.gd` ~907; 2 lines in 2 files) and Android density at `dcc_shell.gd` 2499-2502 | n/a | `bool` | n/a | n/a | free | the device-detection source; `--density` argument overrides for probes |
| `DccSettings.ui_scale` (`dcc_settings.gd` ~1102) | n/m | `float` | n/a | n/a | free | user scale folded into `k` by `_ui_scale()` |
| `OS.has_feature("android")` raw: 8 lines in 6 files (`llm_net_hint`, `llm_profiles`, `llm_settings_window`, `llm_gpu_rule` ...); `OS.has_feature("mobile")` 14 lines in 9 files | as stated | `bool` | n/a | n/a | free | a **different** question ("is the OS Android") answered by the OS, not by size; `llm_gpu_rule.gd::is_phone()` (line 71) is named `is_phone` but means OS-is-Android, with a comment saying why (a desktop probe at phone size must still get the desktop rule) - **same name, different meaning** |
| `menus.gd:5172` and `popout_host.gd:93` pass the triple `(OS.has_feature("mobile"), is_phone(), is_tablet())` | 2 | `bool` x3 | n/a | n/a | free | a third spelling of "which form" built at call sites |
| `view3d_gate.gd::classify` (172) | n/m | `Dictionary` | n/a | n/a | free | **unrelated**: a 3D performance tier, not a form factor; listed only because the name collides |
| `content_scale_factor` reads in `dcc_widgets`, `chronos_items`, `chronos_prompt`, `busy_overlay` | n/m | `float` | n/a | n/a | free | each re-derives a pixel factor locally rather than asking the classifier |

Reading: classification is centralised in one pure function (a good design), but its **result is stored in three places** (`DccShell` fields, `DccTheme` statics, per-window `content_scale_factor` reads) and "is this a phone" has two meanings in the tree.

## F4. Coordinate transforms, map <-> screen

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `map_overlay.gd::_cell_to_screen` (~5687) | 3 here + others (n/m) | `Vector2` cell -> screen inside `rect`, **+0.5 cell centre** | n/a | not read | free | the base form |
| `map_overlay.gd::_point_to_screen` (~5943) | n/m | `Vector2` | n/a | not read | free | same maths **without** the +0.5 (a point already in cell coordinates) |
| `map_overlay.gd::_settle_pos` (~5808) | n/m | `Vector2` | n/a | not read | free | settlement position, wraps to the visible copy of a wrapped world (UNVERIFIED how, I read the signature and header only) |
| `map_overlay.gd::_plan_to_grid` (~5928) | n/m | `Vector2` | n/a | not read | free | inverse for the planner |
| `map_overlay.gd::_urban_to_screen` (~12116) and the rotation at ~12119 | n/m | `Vector2` with a rotation | n/a | not read | free | town-local metres to screen |
| `map_overlay.gd` ~11253 inline: `gx = (mouse.x - rect.x) / rect.size.x * _gw` | 1 | `float` | n/a | not read | free | an **inline inverse** that skips the helper |
| `tool_overlay.gd::_grid_to_screen` (~389) | n/m | `Vector2`, `x k` crisp | n/a | not read | free | adds a pixel-crisp snap |
| `viewport_host.gd::grid_to_view` (~2108) and `grid_at_view_centre` (~2094, inverse), inline at ~2060 | n/m | `Vector2` with camera offset and zoom | n/a | not read | free | works in **view** (camera) space, not overlay rect space |
| `view3d.gd::project_cell` (~1328) | n/m | `Vector2` via the 3D camera | n/a | not read | free | perspective projection of a cell |
| `menus.gd::_offset_into_grid` (~2368) | n/m | grid offset | n/a | not read | free | a one-off for placement |
| `asset_library_window.gd::_screen_to_sheet` / `_sheet_to_screen` | n/m | sheet space | n/a | not read | free | unrelated space (sprite sheet), listed for the name |
| `city_viewer_window.gd:~972` | 1 | town metre -> screen with rotation | n/a | not read | free | a second rotation variant beside `map_overlay` 12119 |

Command: `grep -rn -E 'func \w*(to_screen|screen_to|grid_to|to_grid|to_view|_to_cell|project_cell|screen_pos)\w*' --include=*.gd shell map_overlay.gd`. I read the one-liners; I did not trace each to every caller or test wrap behaviour at the world seam (a classic place for a transform copy to disagree). The `right_dock.gd` nearest-settlement distance (census_shell.md section 3) uses a straight grid distance with no wrap, which is evidence that wrap handling is not shared.

## F5. Pin and mark drawing and picking

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `pin_marker.gd::geometry` (245, 17 code LOC) / `hit` (311, 14) / `hit_styled` / `rank_distance` / `draw` / `draw_styled` / `pictogram_for` (1 225-line file) | `PinMarker` token n/m | `Vector2` tip + radius + angle; polygon of 20 arc steps plus tangent stem | `hit`: cheap distance reject, head circle, stem triangle (`Geometry2D.is_point_in_polygon`), then the three edge distances against `pad` | not read | free | **the pin's one geometry**; a teardrop with the tip as anchor |
| `map_overlay.gd::_settlement_pin_hit` (6088) -> `PinMarker.hit_styled` + `rank_distance` | n/m | `float` distance or `INF` | returns `INF` when decluttered or missed; ranked by distance | `INF`, not NaN | free | wraps the shared geometry with tilt, lift, icon set |
| `map_overlay.gd::_hit_test_settlement` (10803, 26 code LOC) | n/m | `int` index | closest wins (`closest_dist = INF`); skips off-plate, hidden, and timeline-ghost settlements | not read | free | the **same predicate as `_draw`** (its comment says so) copied in a second function; a change to the draw predicate must be made twice |
| `map_overlay.gd::_hit_test_landmark` (10851, 29), `_hit_test_icon` (10890), `_hit_test_poi` (8988, 27) | n/m | `Array` `[index, dist]` | closest by distance, a secondary `best_axis` tie-break in the landmark one | `INF` | free | three more kind-specific hit tests with the same skeleton (visibility gate, off-plate skip, nudge/tilt/lift, distance), each re-implementing the "drawn head, not the true point" rule |
| `map_overlay.gd::_pick_mark` (10925), `marker_at` (11025), `hits_at` (11120), `_hit` (11210) | n/m | `Dictionary` | merges the four hit tests into one ranked answer | not read | free | the aggregator over the per-kind tests |
| `map_overlay.gd::_draw_settlement_pin_marker` (6102), `_draw_settlement_pin` (7737), `_draw_landmark_pin` (8468), `_draw_landmark_ring` (8486), `_draw_icon_glyph` (8190), `_draw_poi_marks` (8968), `_draw_sample_pin` (7912), `_draw_trait_badges` (4344) | n/m | `CanvasItem` draw calls | n/a | n/a | free | per-kind draws; **ink choice** `Color.WHITE if contrast_ratio(WHITE, color) >= contrast_ratio(PIN_GLYPH_DARK, color)` is repeated beside `pin_glyph_ink` (5400) |
| `city_viewer_window.gd::_pins` (~917) | n/m | `Vector2` model metres | n/a | not read | free | a separate pin layer inside the town viewer |
| `urban_layout_draw.gd` / `urban_layout_look.gd` (two town looks: ink and map) | n/m | `PackedVector2Array` polygons | n/a | n/a | free | each look has its own `_draw_roofs`, `_draw_citadel`, `_draw_wall`; the two looks are parallel implementations of one drawing |
| `tool_fan.gd::_hit_test` (483), `radial_ring.gd` hit tests | n/m | polar | n/a | not read | free | UI (not map) picking, a different geometry |
| `view3d_pick.gd` and `view3d_pick_basic.gd` (266 + 283 lines) | n/m | ray vs terrain, CPU mirror of the vertex shader | n/a | not read | engine mirror (shader) | two pick implementations of the 3D terrain: one full, one "basic" |

Reading: **one pin geometry (`PinMarker`) and many callers, but the hit-test skeleton is repeated per kind** (settlement, landmark, icon, POI) inside `map_overlay.gd`, and the 2D map, the 3D view and the town viewer each have their own pick.

## F6. Menu and command-index plumbing

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `menus.gd::DccMenus.build` (the menu tree; 9 162 lines; 43 `PopupMenu.new()`) | `DccMenus` token n/m | `PopupMenu` items with ids `ID_*` (177 per `CODEBASE_INVENTORY.md`) | order of insertion | n/a | free | the source of truth for desktop menus |
| `command_index.gd::CommandIndex._walk_popup` (491) | `CommandIndex` used by 10 product files (`grep -rn 'CommandIndex\.' ...`) | walks each `MenuButton`'s `PopupMenu` **recursing into submenus**, skipping separators, signposts, readouts and disabled-without-tooltip rows, reading metadata markers `META_READOUT`/`META_SIGNPOST` | submenu by `popup.get_node_or_null(NodePath(sub))`; `_refresh_first` calls `about_to_popup` | n/a | free | builds a searchable row list; also reads parameters (`EngineBridge.param_keys`/`param_info`), tools, dock commands (`_add_dock_commands`), declared extras |
| `shortcuts_dialog.gd::_walk_popup` (290) + `_collect_from_menus` (273) | n/m | walks every `PopupMenu` and **recurses into submenus the same way**, but keeps only items with an accelerator (`accel != 0`) | same submenu lookup | n/a | free | a **second walker over the same menus** with a different filter |
| `phone_menu.gd::_menu_popup` (~1537) / `_menu_root_row` (~1616) / `_fill_popup` / `_menu_buttons()` | n/m | walks the same `MenuButton`s to draw the phone's menu screens, firing `about_to_popup` once per menu (`_refreshed`) | n/a | n/a | free | a **third** consumer of the live desktop menu tree (the phone shell renders from the desktop's `PopupMenu`s) |
| `command_index.gd::_gather_menu_buttons` (934) and `shortcuts_dialog.gd::_gather_menu_buttons` (316) | 1 + 1 | `get_children(true)` depth-first (internal children needed) | tree order | n/a | free | **identical bodies** (`dup.py`); `shortcuts_dialog._find_menu_bar` returns the list |
| `quick_bar*.gd` (`quick_bar.gd`, `quick_bar_menu_pin.gd`, `quick_bar_ring.gd`, `quick_bar_phone.gd`, `quick_bar_window.gd`) | `CommandIndex.` appears 2 (`quick_bar`), 1 (`quick_bar_menu_pin`), 2 (`quick_bar_ring`), 1 (`quick_bar_phone`), 1 (`quick_bar_window`) times | pins stored as pointers into the index (`pin_key`), `find_pin` (923) | `_disambiguate_pin_keys` (685) resolves duplicate keys | n/a | free | per-form quick bars over one index |
| `context_broker.gd::collect` (258) -> `command_index`, `context_card`, `context_note`, `radial_ring`; `context_modules.gd::build_*` via `Callable(self, "build_" + key)` | n/m | right-click card modules | order by module table | n/a | free | the context card builds its own list from `ContextModules`, not from `CommandIndex` rows |
| `DccWidgets.as_command(control, id)` | n/m | marks a dock control so `_add_dock_commands` finds it | n/a | n/a | free | the **second registration route** for commands (marking), beside the menu walk |
| `llm_actions.gd` / `llm_view.gd` (3 + 2 `CommandIndex.` uses) | n/m | the assistant picks actions from the same index | n/a | n/a | free | a third surface (assistant) over the index |

Reading: the **desktop menu tree is the data model** for three other surfaces (command index, shortcut list, phone menu), each walking the live `PopupMenu`s with its own filter. Anything that changes how a menu row is declared (id, shortcut, tooltip marker) must be re-checked in four walkers. The `_is_dynamic_id`, `_is_index_popup`, `_why_not_pinnable` helpers in `command_index.gd` (601-685) hold rules about which rows are "real" that the other walkers do not share (UNVERIFIED which rules the phone menu repeats).

## F7. Busy / progress overlays and engine-busy guards

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `busy_overlay.gd::BusyOverlay.show_busy` (208) / `hide_busy` (222) / `busy_run` (273) | `busy_run(` 18 lines in 8 files, definitions included (`app` 6, `civilization_workspace` 4, `menus` 2, `world_workspace` 2, `data_manager_window`, `infrastructure_workspace`, `open_project_dialog`, `busy_overlay`) | `Control` overlay; stage profile from `generation_stage` | `busy_run` waits two paint frames, runs the callable, hides | n/a | free | the shared modal "working..." for **synchronous** engine jobs |
| `app.gd::busy_run` (2913) | as above | wrapper | falls back to `await work.call()` when no overlay exists | n/a | free | a second entry that guards the null overlay (probe harness runs have none) |
| `export_dialog.gd` `_bar` `ProgressBar` (355), fed by `ExportOverlay.progress` | 3 | `ProgressBar`, `float` fraction | n/a | not read | free | **separate** progress UI for a polled, off-thread job |
| `generation_started` / `generation_stage` signals on `EngineBridge`, `loading_messages.gd`, status bar "generated · N.Ns" (`app.gd::_wire_status`) | n/m | strings | n/a | n/a | free | the thread-generation progress path, distinct from `busy_run` |
| `new_world_dialog.gd` preview poll and debounce | n/m | timer | n/a | n/a | free | a third progress style (live preview) |
| `viewport_host.gd::_engine_readable` (2471) / `_generating` (2492) | n/m | `bool` | n/a | n/a | free | the "is the engine free" test, viewport flavour; a move during generation sets `_engine_skipped` and re-runs after |
| `right_dock.gd::_engine_busy` (7920) and `world_workspace.gd::_engine_busy` (730) | 1 def each | `bool` + status line | n/a | n/a | free | **identical bodies** (`dup.py`); `app.gd::_engine_busy_for_history` (7999) is a third flavour for undo |

Reading: the pattern "refuse while `bridge.generating`" appears in at least three places with different wording (`_engine_busy`, `_engine_readable`, `_engine_busy_for_history`), and busy handling comes in four styles (modal `busy_run`, thread signals, poll bar, debounce). All the synchronous jobs run on the main thread (census_shell.md section 6).

## F8. File dialogs

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `browse_dialog.gd::DccBrowseDialog` (`choose_file`, `choose_folder`, `choose_save_path`, `_spawn`, `_saf_*`) | about 35 call sites in 11 files: `app`, `asset_library_window`, `data_manager_window`, `export_dialog`, `menus`, `name_styles_window`, `open_project_dialog`, `phone_project_picker`, `quick_bar_window`, `vault_window`, `view3d` | in-app file browser; `_saf_*` materialises an Android document picked through the system picker into a file | n/a | n/a | free | the common path (`grep -rn 'DccBrowseDialog\.' --include=*.gd shell map_overlay.gd`) |
| `travel_library_window.gd:713` `FileDialog.new` | 1 | Godot's own dialog | n/a | n/a | free | **outlier**: the only raw `FileDialog` |
| `vault_saf_connect.gd:40` `DisplayServer.file_dialog_show` (OPEN_DIR) | 1 | native folder picker | n/a | n/a | free | outlier: the OS picker, for the vault folder (SAF) |
| `open_project_dialog.gd` (gallery with previews, a second `WorldGen` to read heights), `phone_project_picker.gd`, `vault_folder_pick.gd` | n/m | own browsing UIs | n/a | n/a | free | each lists and picks files itself |
| `_ignore_mouse` static helper in `browse_dialog.gd` (1297), `open_project_dialog.gd` (2048), `phone_project_picker.gd` (514) and `_pad` in the first two | 3 / 2 | recursive `mouse_filter = IGNORE` | n/a | n/a | free | **identical bodies**, three copies (F15) |
| `asset_library_window.gd::_overwrite_guard` (5166) and `data_manager_window.gd::_overwrite_guard` (2995) | 1 each | confirm-before-overwrite | n/a | n/a | free | identical bodies (F15) |

Reading: one browser is the norm, but the open-project, phone picker and vault-folder paths each own part of the same job (list a directory, pick a file, confirm overwrite). Writes after a pick go straight to `FileAccess` in at least six files (census_shell.md section 5).

## F9. Probe harness boilerplate (806 probe scripts, 34 root helpers, 141 `tools/`)

Measured by `boiler.py` (extracts each `func`, normalises whitespace, groups equal bodies). Where "bodies" is given it is the number of distinct normalised bodies among the definitions.

| helper | definitions | distinct bodies | top body (copies) | what it is |
|---|---:|---:|---|---|
| `_frames(n)` | 526 | 14 | `for i in n: await get_tree().process_frame` (336; others 115, 28, 24) | wait n frames |
| `_ok(cond, what)` | 368 | 151 | `_checks += 1; print("  ok    " / "  FAIL  " + what); if not cond: _fails += 1` (58) | assertion |
| `_check` | 275 | 126 | n/m | assertion, second spelling |
| `_shot(name)` | 200 | 162 | `_frames(3)`, `await frame_post_draw`, `_vp.get_texture().get_image().save_png(_out.path_join(name))` | screenshot |
| `_settle` | 139 | 39 | n/m | wait for layout |
| `_finish` | 133 | 84 | n/m | print summary and `quit(code)` |
| `_tap` / `_press` / `_click` / `_key` | 66 / 56 / 52 / 51 | n/m | n/m | synthetic input |
| `_boot` | 23 | n/m | n/m | start the app scene |
| `_wait` | 15 | 4 | n/m | wait |

Per probe file (806 files): `get_tree().quit(` 720; `quit(2)` 477, `quit(1)` 221, `quit(0)` 125; boots `app.tscn` 624; calls `generate`/`generate_sized` 486; `extends Node` 712, `extends SceneTree` 74; `create_timer` 567; `get_cmdline_user_args` 437; `--shots` 98; `save_png` 298; `Input.parse_input_event`/`InputEventMouseButton` 182; reads `APPDATA` 89 (scratch profile); `win_lock` 16; `CARTALITH_CONFIG_PATH` 7; constructs `WorldGen.new`/`EngineBridge.new` 85.
Exit-code convention: 0 pass, 1 a check failed, 2 bad argument or watchdog.
Shared harnesses: `tools/drive_ctx.gd::DriveCtx` (395 lines; static `_frames`, `click`, `dump_ui`, `type_text`, `menu_open`, `scratch_save_dir`, `shot` ...) is referenced by 128 `_*.gd`/`tools/*.gd` files and **by 0 of the 806 `_*_probe.gd`**; `_pcl_base.gd` (12 probes extend it; its own `_ok`, `_click_at`, `_key`, `_press`, `_shot`; boots `app.tscn`, seed 4242 at 256x192); `_finger_helper.gd`; `_view3d_probe_util.gd`.
Commands: `python boiler.py`; `ls _*_probe.gd | wc -l`; `grep -l 'DriveCtx' _*_probe.gd | wc -l` (0).
Reading: this is the largest literal duplication in the tree by line count. The 806 probes reimplement a harness that `DriveCtx` already provides; the `_ok` family alone has 151 spellings. Whether any of these probes still pass is not measured.

## F10. Population sums, sorts and "nearest" lists over the settlement list

All read `bridge.settlements()` (a `Dictionary` per settlement with `population`) and sort or sum it in GDScript.

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `faction_roster_window.gd:3028` `matches.sort_custom(... population >)` | 1 | `int` | **no tiebreak** (an unstable comparison in Godot; equal populations may reorder between runs of the same data) | n/a (ints) | free | roster search results |
| `faction_roster_window.gd:4009` `mine.sort_custom(... a.data.population > b.data.population)` | 1 | `int` | no tiebreak | n/a | free | a faction's places |
| `faction_roster_window.gd:3851` `_by_garrison_then_pop` | 1 | `int` | garrison first, then population | n/a | free | the only composite key |
| `right_dock.gd:5633` `mine.sort_custom(... all[a].population ...)` | 1 | `int` (indices) | no tiebreak | n/a | free | `PC-4` faction places, largest first |
| `right_dock.gd:7665` `all.sort_custom(... float(x["pop"]) > ...)` | 1 | `float` | no tiebreak | `float()` of a missing key is 0 | free | **species** populations of a region (a different list, same pattern) |
| `workspaces/civilization_workspace.gd:2454` (seats), `:2701` (ranked) `sort_custom(... population >)` | 2 | `int` | no tiebreak | n/a | free | two inline copies |
| `workspaces/civilization_workspace.gd:3490` `rows.sort_custom(_by_population_desc)` | 1 | named comparator | no tiebreak | n/a | free | the only **named** comparator |
| `world_data_window.gd:461` `rows.sort_custom(... population >)` | 1 | `int` | no tiebreak | n/a | free | world data table |
| sums "total population", "largest settlement": `right_dock.gd`, `faction_roster_window.gd` (~930), `workspaces/civilization_workspace.gd::_fill_population` (~3464), `world_data_window.gd` | n/m | `int`/`float` sums | n/a | n/a | free | each recomputes; I read only the first lines of each |
| `right_dock.gd` nearest-settlement (about lines 4100-4125) and `_nearest_settlement_text` (about 9795-9818) | 1 each | Euclidean grid distance | n/m | n/a | free | **no X-wrap** (UNVERIFIED whether the world can wrap on this path) |

Command: `grep -rn 'sort_custom' --include=*.gd shell map_overlay.gd | grep -i -E 'pop'`. Eight settlement-population sort sites, one species sort, one composite sort. Whether the Rust side offers a population-sorted accessor I did not check; if it does, these are replaceable by one call, and if not they are the strongest example of "logic the second GUI must redo".

## F11. Number formatting (thousands grouping and unit text)

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `faction_roster_window.gd::_thousands` (4269) | 28 | `int`, string loop from the right | n/a | n/a | free | separator `" "` (space); `-` for negative |
| `place_search.gd::_thousands` (403) | 4 | same | n/a | n/a | free | **identical** to the roster's |
| `export_dialog.gd::_thousands` (584) | 3 | `int`, `while len>3` loop | n/a | n/a | free | space; **negative handling differs**: it groups `str(n)` including the sign (`-123` becomes `- 123`); the callers there are sizes so negatives do not occur (UNVERIFIED) |
| `view3d_gate.gd::_grouped` (215) | 3 | same as export | n/a | n/a | free | **identical body** to `export_dialog::_thousands` |
| `world_data_window.gd::_thousands` (259) | 2 | `int`, forward loop with modulus | n/a | n/a | free | space; `absi` plus sign, same output as the roster for integers |
| `right_dock.gd::_thousands` (7740) | 34 | `float` rounded, forward loop | n/a | `int(round(NaN))` not read | free | **separator is U+202F (narrow no-break space)**, not a space |
| `workspaces/world_workspace.gd::_thousands` (1355) | 3 | `int`, `while` loop | n/a | n/a | free | **separator is a comma** |
| `journey_planner_view.gd::_fmt_thousands` (3429) | 12 | `float` with `decimals`, `"%.*f"` | n/a | not read | free | space; keeps the fractional part |
| `viewport_host.gd::_fmt_thousands` (4769) | 4 | same | n/a | not read | free | **identical body** to the journey planner's |
| `dcc_units.gd::format_thousands` (120) / `_group_thousands` (127) | 5 in the file; `DccUnits.format_thousands` 20 lines elsewhere | `float`, `"%.0f"` | n/a | not read | free | the only one in a shared class; space |
| `new_world_dialog.gd::_format_count` (2675) / `_format_km` (2682) | n/m | unit-text helpers | n/a | n/a | free | `k cells` / `M cells`; `km` precision steps 0/1/3 decimals |
| `map_overlay.gd::_format_pop` (10774) | n/m | not read | n/a | n/a | free | not opened |
| `data_manager_window.gd::_fmt_bytes` (4058) | n/m | byte-size text | n/a | n/a | free | not opened; `browse_dialog.gd::_size_text` (1281) is a second size formatter |

Reading: **nine thousands-grouping implementations with three different separators** (space, U+202F, comma) and one shared home (`DccUnits`) that most do not use; so the same number prints differently on different screens. A `DccUnits.format_thousands` call replaces them all, but that picks a separator for the whole app - an owner-visible decision, not a pure refactor.

## F12. Colour maths (luminance, sRGB, OkLab, delta-E)

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `map_overlay.gd::_lin` (5048) / `rel_luminance` (5053) / `contrast_ratio` (5058) | n/m | WCAG relative luminance: threshold **0.03928**, exponent 2.4, weights 0.2126/0.7152/0.0722, `float` | n/a | not read | free | the guard's contrast |
| `markdown_highlighter.gd::_luminance` / `contrast` (479-488) | n/m | the same formula with threshold 0.03928 (inline lambda `f`) | n/a | not read | free | **a second copy** of WCAG luminance in a different file |
| `overlay_adjust.gd` sRGB EOTF (453) / OETF (460) | n/m | threshold **0.04045** (EOTF) and 0.0031308 (OETF), exponent 2.4 | n/a | not read | engine mirror (`crates/cartalith-godot/src/adjust.rs`, pinned by `_etc3_probe.gd`) | the **exact** IEC 61966-2-1 constants, whereas `map_overlay` and `markdown_highlighter` use the older WCAG 0.03928; the two thresholds differ in the 4th decimal, so "luminance" is computed with two slightly different curves in one app |
| `overlay_adjust.gd::LUMA_R/G/B` (69-75) | n/m | 0.2126 / 0.7152 / 0.0722 Rec.709 weights | n/a | n/a | engine mirror | the same weights a third time as constants |
| `map_overlay.gd::lab_of` (5065) / `delta_e76` (5081) / `min_pair_delta_e` (5086) | n/m | CIE76 on Lab | n/a | not read | free | colour-distinction guard for factions |
| `overlay_adjust.gd::srgb_to_oklab` / `oklab_to_srgb` / `_hsl_oklch` | n/m | OkLab/OkLCh | n/a | not read | engine mirror | a **different colour space** than the guard's CIE Lab |
| `crates/cartalith-godot/src/adjust.rs` (outside this lane) | n/m | same OkLab set in Rust | n/a | n/a | engine | the original; the GDScript file is a documented independent port |

Reading: the three GDScript sRGB paths do not share a function and disagree on the transfer-function constant; the Rust copy is a fourth. If the guard moves to Rust (census_shell.md section 3 item 6) it can reuse `adjust.rs`.

## F13. Declutter and fan-out of overlapping marks

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `map_overlay.gd::_declutter_order` (8811) / `_declutter_set` (8845, 82 code LOC) | n/m | `Rect2` boxes, `float` priority | priority order from `_declutter_order`; first to claim a grid cell wins | not read | free | hides lower-priority settlements and landmarks |
| `map_overlay.gd::_fan` (9040, 59 lines) + `_draw_fan_leaders` (9138) | n/m | `Vector2` offsets around a cluster | n/m | not read | free | spreads overlapping **landmark and POI** pins and draws a leader line |
| `pin_marker.gd::fan_layout`, `_fan_pass`, `_fan_cluster`, `_scan_clusters`, `_groups`, `_ring_layout`, `_overlaps` | n/m | cluster, then ring layout | cluster via union-find-like `_groups(parent)` (read the signature only) | not read | free | a **second fan-out algorithm** in the pin class; `fan_lifts` there is dead (census_shell.md section 7) |
| `map_overlay.gd::_place_with_candidates` (2571), `_box_hits_grid`/`_grid_add` (2541/2550), `_label_obstacle_grid` (2502) | n/m | grid of `Rect2` obstacles, candidate list | first candidate that fits | not read | free | **label** placement uses the same box-grid idea as declutter; separate code |
| `map_overlay.gd::_pin_label_candidates` (6075) | n/m | `Array[Rect2]` | candidate order | not read | free | a pin-specific candidate generator beside the generic one |

Reading: three collision-avoidance mechanisms (declutter set, fan-out, label placement grid) share the same obstacle-box idea and are separately coded across `map_overlay.gd` and `pin_marker.gd`; about 700 code LOC in total (census_shell.md section 3 items 1 and 5).

## F14. Town fit-box (bounds of a settlement layout)

| implementation | callers | element, precision | tie-break / visit order | NaN | parity-bound | differences from the family |
|---|---|---|---|---|---|---|
| `city_viewer_window.gd::_fit_box` (740, 26 code LOC) + `fit_with_water` (795, 33) | `_fit_box` 3 (lines 763, 858, 891) | `Rect2` of the wall ring, else buildings, else streets, else the `wm`/`hm` site box; grown to the nearest water by sampling each segment 8 times; 8 % padding | order: ring, buildings, streets, site | `INF` seeds, not NaN | reference (`_umDrawLayoutPreview`, lines 22909-22911 cited) | the full version with water |
| `right_dock.gd::_plan_fit_box` (9449, 22 code LOC) | 2 (9427, 9449) | same ring/buildings/streets/site order and same 8 % padding | same | same | reference | **a copy without the water step**; its comment says it follows `_fit_box` "in order and for its reasons". By reading the two bodies (not by running them), a town whose river lies outside the built mass should show the river in the viewer and not in the dock thumbnail |

## F15. Exact-duplicate small functions

Found by `dup.py` (normalises each function body of at least 5 code lines, drops the signature line and comments, hashes the rest). 13 groups, 27 functions, about 102 redundant code LOC:

| function | copies in | lines each |
|---|---|---:|
| `_fmt_thousands` | `journey_planner_view.gd` (3429), `viewport_host.gd` (4769) | 16 |
| `_ignore_mouse` | `browse_dialog.gd`, `open_project_dialog.gd`, `phone_project_picker.gd` | 5 |
| `_thousands` | `faction_roster_window.gd`, `place_search.gd` | 10 |
| `_popup_full` | `asset_library_window.gd`, `data_manager_window.gd` | 9 |
| `category_expander` | `cartography_workspace.gd`, `civilization_workspace.gd` | 9 |
| `_pad` | `browse_dialog.gd`, `open_project_dialog.gd` | 8 |
| `_thousands` / `_grouped` | `export_dialog.gd`, `view3d_gate.gd` | 7 |
| `_overwrite_guard` | `asset_library_window.gd`, `data_manager_window.gd` | 6 |
| `_field_h` | `llm_assistant_window.gd`, `llm_settings_window.gd` | 6 |
| `_engine_busy` | `right_dock.gd`, `workspaces/world_workspace.gd` | 6 |
| `_gather_menu_buttons` | `command_index.gd`, `shortcuts_dialog.gd` | 5 |
| `_write_layers` / `_apply_layer_stack` | `right_dock.gd`, `workspaces/render_workspace.gd` (different names, same body) | 5 |
| `_ramp_metres` | `right_dock.gd`, `workspaces/render_workspace.gd` | 5 |

Command: `python dup.py` (prints the groups). It finds only byte-equal bodies; near-duplicates (F11, F14) are invisible to it, so this is a floor.
Among the pairs: `right_dock.gd` appears with `world_workspace.gd`, `render_workspace.gd` and `cartography_workspace.gd` repeatedly, which is the dock/workspace overlap the domain merge (2026-08-20) left.

---------------------------------------------------------------------------------------------------------------------

## Ranking, my read (not a verdict)

By how much code is repeated and how likely a divergence is to be a bug:

1. **F9 probe harness**: 806 scripts, hundreds of copies of `_frames`/`_ok`/`_shot` with 14-162 distinct bodies each; largest by lines, lowest by risk.
2. **F6 menu walkers**: four consumers of the live `PopupMenu` tree, each with its own filter; a menu-row change touches four.
3. **F1 widget builders**: raw controls beside `DccWidgets` for every kind (about 560 raw constructor sites, the sum of the raw counts above).
4. **F5 hit-test skeleton** repeated per mark kind inside `map_overlay.gd`, plus the 2D/3D/town-viewer pick trio.
5. **F11 thousands grouping**: nine implementations, three separators, one shared home unused.
6. **F12 colour maths**: three GDScript sRGB paths with two thresholds; a Rust copy as the fourth.
7. **F13 collision avoidance**: three mechanisms, about 700 code LOC.
8. **F3 form-factor state** held in three places; and one name (`is_phone`) with two meanings.
9. **F10 population sorts/sums**: eight sort sites with no tiebreak; the no-wrap nearest list.
10. **F14 fit box**: a copy that dropped the water step (a visible disagreement).

## What I did NOT read for this file

- I did not open the bodies of: `DccWidgets.*` builders (only signatures and call counts), `map_overlay._draw_*` functions (only names), `urban_layout_draw/look`, `tool_fan`, `radial_ring`, `phone_menu` beyond two functions, `menus.gd` beyond counts.
- The raw-constructor site counts (F1, F2) are `grep` counts of `X.new(`; I did not check which of those sites then restyle through `DccTheme`.
- Callers counts marked n/m were not measured; where a number is given the command is the one named in "How to read".
- F4's list is by name; I did not test two transforms for equal results at the world seam, and did not run anything.
- F9's body counts come from `boiler.py`'s whitespace-normalised grouping; "distinct bodies" over-counts spellings that differ only in a comment or variable name I did not normalise.
- NaN/precision columns are `not read` or `n/a` for most rows by design (presentation code); nothing here was checked against `JS_SEMANTICS_AUDIT.md`.
