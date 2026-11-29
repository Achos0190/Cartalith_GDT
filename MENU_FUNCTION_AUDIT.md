# Menu and function placement audit

**What this is.** Queue item 5 of `OUTSTANDING_WORK.md` (owner, 2026-11-17): every user-facing function mapped to every
place it can be reached on the desktop, the tablet and the phone, with the doubles, misplacements, dead entries and
per-form gaps that fall out. It is the index Ruling IA's reorganisation (queue item 5a, `LARGE_ITEM_RULINGS.md`) is to be
designed from. It defines no design and records no status: `STATUS.md` still answers "is it built".

**State read.** `origin/main` at `68b3885e` (2026-11-29), read from a separate worktree so other lanes' uncommitted
shell edits are not in it. Every claim below was read at a symbol (file `::` function) or dumped from the running shell;
documents were used only to find the symbols and to cite the ruling that makes a double deliberate.

**This document has not been verified.** It is the walk (Sonnet); queue item 5 names an Opus-high verifier with Fable as
advisor. Section 6 lists exactly what was and was not run.

## 0. How to read the tables

**The three forms** (`DccTheme.layout()` / `DccShell.is_phone()`):

| Form | What it is | Menu bar |
|---|---|---|
| **Desktop** | window of 900 dp or more, no touch | the eight menus File · Edit · Assets · Records · Story · Preferences · Window · Help (`menus.gd::build`) |
| **Tablet** | touch, 900 dp or more wide | **wide** (1 180 dp or more, `DccTheme.TABLET_WHOLE_BAR_DP`): the same eight menus as the desktop. **Short** (under 1 180 dp): ☰ · File · World · Records · Story (`menus.gd::_overflow`, `_world`) -- see 1.2 |
| **Phone** | touch, under 900 dp | the eight menus are built too, in a hidden model node, and `phone_menu.gd::_fill_root` re-presents them **row for row** under MENU (Ruling DX Q13). It adds Quick and Status bands |

Because the phone's MENU and the wide tablet read the same popups, **"M" in the tablet or phone column means the same
menu row at the same path**; only the differences are written out. The dumps behind this (section 6) found the row sets
identical apart from the touch and phone exceptions in 1.3.

**Column legend** (desktop column unless stated):

| Mark | Surface | Symbol that builds it |
|---|---|---|
| `M:` | a menu row, `Menu ▸ Row`, with its accelerator | `menus.gd` builder for that menu |
| `K:` | a key that is not a menu accelerator | `app.gd::_unhandled_key_input`, `dcc_widgets.gd::_tool_entry` (tool letters), `layers_popover.gd::_register_hotkeys` |
| `Dock:` | the left dock category of a domain (the rail node opens it) | `workspaces/*_workspace.gd`, `DccWidgets.category` |
| `Rail:` | a rail node (desktop and tablet only) | `DccShell.RAIL_NODES` |
| `Pal:` | a cell of the tool palette (desktop and tablet: the bar above the map; phone: the row at the top of the domain sheet) | `app.gd::_install_tool_palette_bar`, `_sync_phone_tool_palette`, `DccWidgets.tool_palette_flow` |
| `Ring:` | a cartwheel slot (desktop RMB-drag, hold or Q; tablet touch-hold; phone tool fan, same slots) | `GlobalTools.ring_cardinals` plus each workspace's `ring_slots` |
| `Card:` | a row of the right-click / hold context card (phone: the peek card) | each provider's `context_actions`, merged by `context_broker.gd::collect` |
| `RD:` | the right dock, the Context panel (desktop and tablet), the selection sheet (phone) | `right_dock.gd`, `context_modules.gd` |
| `Cmd:` | the command search: `Edit ▸ Find on map…` with the `.` scope (phone: the ⌕ app-bar overlay) | `command_index.gd::build`, `dcc_shell.gd::SEARCH_SCOPES` |

"Handler" is the function the control calls. Menu rows go through the dispatcher named in the group header.

## 1. The surfaces, per form

### 1.1 What exists on each form

| Surface | Desktop | Tablet | Phone | Symbol |
|---|---|---|---|---|
| Menu bar | 8 menus | wide 8 / short 5 (☰) | MENU tab, same 8 | `menus.gd::build`, `phone_menu.gd::_fill_root` |
| Menu-bar squares ↶ ↷ and ◐ (theme flip), and the readout cluster (world, res, cpu, gpu, mem) | yes | yes | no (the undo chip, ⋮ ▸ Theme and MENU ▸ Status instead) | `dcc_shell.gd::_build_menu_bar`, `_menu_square`, `_build_phone_undo_chip` |
| Rail (3 domain buttons, 10 expansion nodes) | yes | yes | no: bottom tab bar MAP · domain · STORY · MENU; the domain tab's hold or swipe opens the domain fan | `dcc_shell.gd::_build_rail`, `_build_phone_menu_bar`, `phone_domain_fan.gd` |
| Left dock (3 domains, accordion of categories) | docked | docked | the domain sheet (detents peek / half / full) | `dcc_shell.gd::_build_phone_tool_sheet` |
| Right dock / Context panel | Inspect · Note · Ask + 10 optional modules | same | selection sheet (no module tabs) | `right_dock.gd`, `context_modules.gd`, `dcc_shell.gd::phone_show_right_sheet` |
| Tool palette | bar above the map | same | row at the top of the domain sheet, plus the armed-tool strip | `app.gd::_rebuild_tool_strip`, `tool_strip.gd` |
| Tool options bar | one band, per armed tool | same | inside the sheet; chips on the tool strip | `dcc_shell.gd::set_tool_options`, `tool_bar.gd` |
| Quick bar (user pins, Assistant chip) | right end of the palette bar | same | quick drawer from a grip at the map edge, and MENU ▸ Quick | `quick_bar.gd`, `quick_drawer.gd`, `quick_bar_phone.gd` |
| Cartwheel | RMB-drag, RMB-hold, Q, `Edit ▸ Cartwheel at the pointer` | touch-hold | tool fan from the armed-tool pill | `context_broker.gd::ring_*`, `radial_ring.gd`, `tool_fan.gd` |
| Context card | RMB, Shift+F10, Menu key, `Edit ▸ Context card` | touch-hold | peek card on a 480 ms hold | `context_card.gd`, `phone_menu.gd::peek_card` |
| Element chips on a tapped element | no | yes | yes | `element_chips.gd` (Ruling EO) |
| Map navpad (zoom −/+, pan latch, reset view) | **no** | yes | yes | `viewport_host.gd::_build_navpad` (returns at once when not touch) |
| Layers button and popover | yes | yes | yes, plus the MAP sheet | `viewport_host.gd::_build_chrome`, `layers_popover.gd` |
| Timeline strip | bottom strip (year, step, play, speed, six layer toggles) | same | collapsed row opens the floating sim strip | `dcc_shell.gd::_build_timeline`, `app.gd::_fill_timeline_strip`, `_fill_phone_timeline_row` |
| Status bar | yes | yes | no (rows under MENU ▸ Status) | `dcc_shell.gd::_build_status_bar`, `phone_menu.gd::_fill_status` |
| Edge sliders (brush radius, strength) | no | yes | no | `edge_sliders.gd` |
| Search | `Edit ▸ Find on map…` (Ctrl+F) dialog | same | app-bar ⌕ overlay | `dcc_shell.gd::open_find_on_map` |
| Phone ⋮ popover | -- | -- | Save project · Theme · Close world | `dcc_shell.gd::_build_phone_overflow` |

### 1.2 The short tablet bar (under 1 180 dp), where each menu's rows went

`menus.gd::_overflow` moves rows out of the desktop menus; every row is still reachable (Ruling DS-03, "keep everything,
reflow only"; `_menutab_probe.gd`).

| Desktop home | Short-bar home |
|---|---|
| `Edit ▸ Undo / Redo / Undo history…` | ☰ top level |
| `Assets ▸ ⧉ Asset library`, `Landmark types…`, `Marker style` | ☰ top level (Marker style is a submenu there) |
| `Preferences ▸ Theme` (3 choices) | ☰ ▸ Preferences ▸ Theme **and** ☰ ▸ Toggle theme (a flat flip) |
| `Preferences ▸ Units` | ☰ ▸ Units (top level only) |
| `Help ▸ Keyboard reference…`, `About` | ☰ top level |
| rest of Edit, Assets, Preferences, Window, Help | ☰ ▸ the menu's name (a submenu) |
| `File ▸ Generate world` (Ctrl+R) | `World ▸ Generate world` (File leaves its row out, `_generate_in_world`) |
| `Edit ▸ Reset generation parameters`, `Reset one stage` | `World ▸ …` (not under Edit) |
| -- | `World ▸ Generation pipeline / Sculpt` (radio, `select_domain_mode`), `World ▸ Seed & size…` (opens New world) |

### 1.3 Row-set differences between forms (dumped)

| Row | Desktop | Wide tablet | Short tablet | Phone |
|---|---|---|---|---|
| `Edit ▸ Previous / Next context window` (Ctrl+[ ]) | yes | no | no | no (`menus.gd::_build_selection_rows`: not on touch, the trail is desktop only) |
| `Edit ▸ Context card`, `Cartwheel at the pointer` | yes | yes | yes (☰ ▸ Edit) | **no** (Ruling DX PQ10) |
| `Window ▸ Context panel` modules, Reset panel | yes | yes | yes | **no** (Ruling DY, "not on the phone") |
| `Preferences ▸ Open panels in their own window` | live | disabled with reason | disabled with reason | absent |
| `Preferences ▸ Stylus ▸ Pen link (Stylo 2)` | absent | yes | yes | yes |
| `Preferences ▸ Handedness`, `UI scale`, `Brush edge sliders (tablet)` | absent | yes | yes | yes (the edge-slider row does nothing on the phone, finding X-9) |
| `Help ▸ Gesture reference…` | absent | absent | absent | yes |

## 2. Function index

Rows are grouped by menu, then tools, map actions, domain docks and chrome. A radio ladder (3D height, lighting rungs,
render quality, units and so on) is one function. **Phone and Tablet cells say `M` for "same menu row"**; a blank cell
would be a gap and none is left blank. Counts are in section 4.

### 2.1 File (`menus.gd::_file`; dispatchers `_on_file`, `_on_world`, `_on_file_export`, `_on_data`)

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| New world… | project | `M: File ▸ New world…` Ctrl+N; pointer text in WORLD dock | M; short bar also `World ▸ Seed & size…` | M | `app.open_new_world` |
| Generate world | WORLD | `M: File ▸ Generate world` Ctrl+R; `Dock: WORLD ▸ Generate ▸ Generate world` | wide M; short bar `World ▸ Generate world` | M; domain sheet GENERATE WORLD | `menus._on_world` → `world_workspace._regenerate_live` (the dock button's own guarded path) |
| Open project… | project | `M: File ▸ Open project…` Ctrl+O | M | M; entry screen `phone_project_picker.gd` | `app.open_project_picker` |
| Recent worlds | project | `M: File ▸ Recent worlds` (submenu rebuilt on popup) | M | M | `menus._on_recent_world` → `app.open_project_busy` (falls back to `open_recent_project`) |
| New world from selection… | project | `M: File ▸ New world from selection…` (needs the Region marquee) | M | M | `app.new_world_from_selection` |
| Save project | project | `M: File ▸ Save project` Ctrl+S | M | M; ⋮ ▸ Save project | `app.save_project` |
| Save as… | project | `M: File ▸ Save as…` Ctrl+Shift+S | M | M | `app.save_project_as` |
| Autosave (check) | project | `M: File ▸ Autosave` | M | M | `DccSettings.set_autosave_enabled`, `app.apply_autosave_setting` |
| Autosave interval | project | `M: File ▸ Autosave interval` (Off, 1, 5, 15 min) | M | M | `menus._on_autosave_interval` |
| Revert to last save | project | `M: File ▸ Revert to last save` | M | M | `app.revert_to_saved` |
| Close project | project | `M: File ▸ Close project` Ctrl+W | M | M; ⋮ ▸ Close world | `app.close_project` |
| Change locations… / Storage locations… | app | `M: File ▸ Change locations…` **and** `M: Preferences ▸ Storage locations…` | M, M | M, M | `app.open_storage_locations` |
| Storage readouts (4 roots) | app | `M: File ▸ projects / tile atlas cache / asset packs / exports` (disabled readouts) | M | M | `menus._refresh_storage_rows` |
| Show project on disk | project | `M: File ▸ Show project on disk` | M (no-op on touch) | M (no-op on touch) | `app.show_project_on_disk` |
| Share project… | project | `M: File ▸ Share project…` | M | M | `app.share_project` |
| Export ▸ Player map… | CARTO | `M: File ▸ Export ▸ Player map…` Ctrl+Shift+E | M | M | `menus._on_file_export` → `app.open_export_dialog("player")` |
| Export ▸ DM / full map… | CARTO | `M: File ▸ Export ▸ DM / full map…` | M | M | `app.open_export_dialog("dm")` |
| Export ▸ Export map image… | CARTO | `M: File ▸ Export ▸ Export map image…` | M | M | `menus._on_data` → `app.open_export_dialog()` |
| Export ▸ Print sheet (PDF)… | CARTO | disabled row (unconditional) | same | same | `menus._build_file_export` `_todo` |
| Export ▸ VTT battle map… | CARTO | disabled row (unconditional) | same | same | `menus._build_file_export` `_todo` |
| Export ▸ Maps (tiles) | WORLD | `M: File ▸ Export ▸ Maps` | M | M | `menus._on_data` → `app.open_data_manager_route("export_maps")` |
| Export ▸ GIS / GeoJSON | WORLD | `M: File ▸ Export ▸ GIS / GeoJSON`; `Dock: WORLD ▸ World data ▸ Export GeoJSON…` | M | M | `open_data_manager_route("export_gis")` |
| Export ▸ World Data | WORLD | `M: File ▸ Export ▸ World Data` | M | M | `open_data_manager_route("export_world")` |
| Export ▸ Assets (.zip) | assets | `M: File ▸ Export ▸ Assets` (routes to the Asset library) | M | M | `open_data_manager_route("export_assets")` |
| Signposts to Records and Assets | -- | two disabled signpost rows | same | same | `menus._signpost` |

### 2.2 Edit (`menus.gd::_edit`; dispatchers `_on_edit`, `_on_edit_selection`, `_on_reset_stage`)

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| Undo | any | `M: Edit ▸ Undo` Ctrl+Z; ↶ square; `Ring: S`; K: none | wide M; short ☰ top level; ↶ square | M; undo chip (hold: history popover) | `app.undo_last` |
| Redo | any | `M: Edit ▸ Redo` Ctrl+Shift+Z; ↷ square; **K: Ctrl+Y** | M; ↷ | M; chip popover | `app.redo_last` |
| Undo history… | any | `M: Edit ▸ Undo history…` (right dock History) | M (short: ☰ top level) | M | `app.open_undo_history` |
| Cut / Copy / Paste | CARTO | `M: Edit ▸ Cut/Copy/Paste` Ctrl+X/C/V (labels and icons only) | M | M | `menus._cut_selection`, `_copy_selection`, `_paste_clipboard` |
| Delete | any | `M: Edit ▸ Delete` Delete (the key is the row's accelerator and also handled in `app.gd::_unhandled_key_input`) | M | M | `app.delete_selection` |
| Select all / Deselect | any | `M: Edit ▸ Select all` Ctrl+A; `Deselect` Ctrl+D; K: Esc with nothing open | M | M | `menus._select_all`, `app.clear_selection` |
| Previous / Next selection | any | `M: Edit ▸ Previous selection` Alt+←, `Next selection` Alt+→; `RD: ◀ ▶` | M | M; RD sheet | `app.select_back`, `select_forward` |
| Previous / Next context window | any | `M: Edit ▸ …` Ctrl+[ ] (desktop only) | -- | -- | `app.context_window_back`, `context_window_forward` |
| Find on map… (also the command search) | any | `M: Edit ▸ Find on map…` Ctrl+F | M | M; app-bar ⌕ | `dcc_shell.open_find_on_map` |
| Context card | any | `M: Edit ▸ Context card` Shift+F10; K: Menu key; RMB | M; touch-hold | -- ; hold opens peek card | `app.open_context_card` |
| Cartwheel at the pointer | any | `M: Edit ▸ Cartwheel at the pointer` Q (key-up in `app.gd`); RMB-drag | M; touch-hold | -- ; tool fan | `app.open_cartwheel_at_pointer` |
| Reset generation parameters | WORLD | `M: Edit ▸ Reset generation parameters` | short bar: `World ▸ …` | M | `menus._on_edit` → `_bridge.reset_params` |
| Reset one stage (10 rows) | WORLD | `M: Edit ▸ Reset one stage ▸ 01…10` (09 and 10 disabled: no parameters) | short bar: `World ▸ …` | M | `menus._on_reset_stage` |

### 2.3 Assets (`menus.gd::_assets`; dispatcher `_on_assets`)

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| ⧉ Asset library | assets | `M: Assets ▸ ⧉ Asset library` Shift+A; library routes from Records ▸ Import/Export ▸ Assets | wide M; short ☰ top level | M | `app.open_asset_library` |
| ⧉ Sprite sheet slicer | assets | `M: Assets ▸ ⧉ Sprite sheet slicer` | M (short: ☰ ▸ Assets) | M | `open_asset_library("", true)` |
| Import asset pack .zip… | assets | `M: Assets ▸ Import asset pack .zip…`; Data manager Import ▸ Assets chip | M | M | `app.open_asset_pack_picker` |
| Open pack in library… | assets | `M: Assets ▸ Open pack in library…` | M | M | `app.open_pack_in_library_picker` |
| Pack report… | assets | `M: Assets ▸ Pack report…` | M | M | `asset_library_window.report_now` |
| Import folder of art… | assets | `M: Assets ▸ Import folder of art…` | M | M | `app.open_asset_folder_picker` |
| Compare pack with library… | assets | `M: Assets ▸ Compare pack with library…` | M | M | `app.open_pack_compare_picker` |
| Asset pack ▸ readouts (name, author, licence, schema, filled) | assets | five disabled readouts | M | M | `menus._refresh_asset_pack_stats` |
| Asset pack ▸ Pack metadata… | assets | `M: Assets ▸ Asset pack ▸ Pack metadata…` | M | M | `menus._open_pack_metadata` |
| Asset pack ▸ Validate pack | assets | `M: …` | M | M | `asset_library_window._on_validate` |
| Asset pack ▸ Export pack .zip… | assets | `M: …` Ctrl+Shift+P | M | M | `asset_library_window.export_pack_now` |
| Icon families (7 rows) | assets | `M: Assets ▸ Icon families ▸ …` (open the library scoped) | M | M | `menus._on_assets` → `app.open_asset_library(family)` |
| Texture sets (3 rows) | assets | `M: Assets ▸ Texture sets ▸ …` | M | M | same |
| Landmark types… | CIVIL | `M: Assets ▸ Landmark types…`; `Dock: CIVIL ▸ Landmarks` | wide M; short ☰ top level | M | `menus._open_landmark_types` → `landmark_types_window` |
| Marker style (4 rows) | CARTO | `M: Assets ▸ Marker style`; `Dock: CARTO ▸ Style ▸ Marker style` | short ☰ top level | M | `menus._on_marker_style` |
| Apply library to map | assets | `M: Assets ▸ Apply library to map` | M | M | `asset_library_window._on_apply_to_map` |
| Clear library… (destructive) | assets | `M: Assets ▸ Clear library…` | M | M | `asset_library_window` clear flow |

### 2.4 Records (`menus.gd::_data`; dispatcher `_on_data`)

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| ⧉ Data manager | data | `M: Records ▸ ⧉ Data manager` | M | M | `app.open_data_manager` |
| Factions… | CIVIL | `M: Records ▸ Factions…` Ctrl+Shift+F; `Dock: CIVIL ▸ Factions ▸ Open factions…`; `Rail: Factions`; `Card: Open <faction>…` | M | M | `menus._open_factions` → `app.open_faction_roster` |
| Places… | CIVIL | `M: Records ▸ Places…`; `Rail: Factions` (owns Settlements) | M | M | `dcc_shell.select_domain_category("civilization", "Settlements")` |
| Markdown vault… | notes | `M: Records ▸ Markdown vault…` Ctrl+Shift+V; `Dock: CIVIL ▸ Settlements ▸ Markdown vault…`; scoped rows on provinces, continents, cultures | M | M | `app.open_vault_overview` |
| Browse & edit a note… | notes | `M: Records ▸ Browse & edit a note…` | M | M | `app.open_vault_browse` |
| Places without notes… | notes | `M: Records ▸ Places without notes…`; Story shows a signpost | M | M | `app.open_places_without_notes` |
| World data tables… | WORLD | `M: Records ▸ World data tables…`; `Dock: WORLD ▸ World data ▸ World data tables…`; RD buttons | M | M | `app.open_world_data` |
| Name styles… | CIVIL | `M: Records ▸ Name styles…` | M | M | `app.open_name_styles` |
| Check frozen towns… | CIVIL | `M: Records ▸ Check frozen towns…` | M | M | `app.open_frozen_towns_report(false)` |
| Re-lay all frozen towns… | CIVIL | `M: Records ▸ Re-lay all frozen towns…` | M | M | `app.open_frozen_towns_report(true)` |
| Import ▸ Maps (tiles) | data | route row, **gap** ("no importer") | same | same | `open_data_manager_route("import_maps")` |
| Import ▸ Heightmaps (PNG) | WORLD | `M: Records ▸ Import ▸ Heightmaps`; `Dock: WORLD ▸ Generate ▸ Load heightmap…` | M | M | `open_data_manager_route("import_heightmap")`, `app.open_heightmap_import` |
| Import ▸ GIS / GeoJSON | data | `M: Records ▸ Import ▸ GIS / GeoJSON` | M | M | `open_data_manager_route("import_gis")` |
| Import ▸ World Data (.ctl) | project | `M: Records ▸ Import ▸ World Data` ("same loader as File ▸ Open project…") | M | M | `open_data_manager_route("import_world")` |
| Import ▸ Assets | assets | `M: Records ▸ Import ▸ Assets` (routes to Assets) | M | M | `open_data_manager_route("import_assets")` |
| Sources ▸ External / Connected / Registry | data | three route rows, all **gap** ("no registry") | same | same | `open_data_manager_route("sources_*")` |
| Validation ▸ Definitions | data | `M: Records ▸ Sources & validation ▸ Definitions` | M | M | `open_data_manager_route("val_defs")` |
| Validation ▸ Check Data, Repair / Normalize | data | two route rows, **gap** | same | same | `open_data_manager_route("val_check")`, `("val_repair")` |
| Timeline signpost, Export signpost | -- | two disabled signposts | same | same | `menus._signpost` |

### 2.5 Story (`menus.gd::_story`; dispatcher `_on_story`)

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| Timeline | CIVIL | `M: Story ▸ TIME ▸ Timeline` Ctrl+Shift+T; `Dock: CIVIL ▸ Timeline`; `Window ▸ Timeline` (region toggle, a different act) | M | M; STORY tab TIME | `menus._open_timeline` |
| Political history of the selection | CIVIL | `M: Story ▸ Political history…` | M | M; STORY tab | `app.open_context_tab("inspect", "history")` or place editor tab |
| Faction history… | CIVIL | `M: Story ▸ Faction history…` | M | M | `menus._open_factions("history")` |
| Journey planner | CIVIL | `M: Story ▸ JOURNEYS ▸ Journey planner`; **K: Shift+J**; `Rail: Journey planner`; `Dock: CIVIL ▸ Travel ▸ Open Journey Planner`; `Card: Plan journey from here` | M; planner swaps the main view | M; STORY ▸ JOURNEYS; domain-sheet row `DomJourneysRow` | `app.open_journey_planner` (window on desktop, `planner_in_window`) |
| Saved journeys… | CIVIL | `M: Story ▸ Saved journeys…` | M | M | `app.open_saved_journeys` |
| Travel library… | CIVIL | `M: Story ▸ Travel library…` Shift+L; `Dock: CIVIL ▸ Travel ▸ Travel library… (⇧L)` | M | M | `app.open_travel_library` |
| Conflicts… | CIVIL | `M: Story ▸ Conflicts…` | M | M | `app.open_conflicts_list` |
| Draw a conflict | CIVIL | `M: Story ▸ Draw a conflict`; `Pal: Conflict` | M | M; sheet palette | `menus._on_story` → `select_domain("civilization")`, `arm_tool("conflict")` |
| Campaigns this year | CIVIL | disabled readout | same | same | `menus._refresh_story_menu` |
| Note for the selection | notes | `M: Story ▸ Note for the selection` Ctrl+Shift+N; `Card: Note…`; `RD: Note tab` (Ctrl+2) | M | M; RD sheet | `app.open_context_tab("note")` |
| Ask the assistant about the selection | assistant | `M: Story ▸ Ask the assistant…` Ctrl+J; `RD: Ask tab` (Ctrl+3); `Card: Ask about this`; quick-bar Assistant chip | M | M; QB chip; MENU ▸ Quick | `app.open_context_tab("ask")` or `open_assistant_panel` |

### 2.6 Preferences (`menus.gd::_preferences`; dispatcher `_on_preferences` and one per submenu)

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| GPU acceleration (check) + status readout | engine | `M: Preferences ▸ GPU acceleration` | M | M | `menus._on_preferences` |
| Devices, Multi-GPU mode, VRAM budget, Fallback when VRAM full | engine | `M: Preferences ▸ …` (Split tiles, Alternate frames, Reduce working res are disabled radios) | M | M | `menus._on_gpu_*_choice` |
| CPU worker threads | engine | `M: Preferences ▸ CPU worker threads` | M | M | `menus._on_cpu_threads_choice` |
| Try the GPU again | engine | `M: Preferences ▸ Try the GPU again` (enabled after a readback failure) | M | M | `menus._on_preferences` |
| Render quality | CARTO | `M: Preferences ▸ Render quality` | M | M | `menus._on_quality` |
| Anti-aliasing · anisotropy | CARTO | disabled row (unconditional `_todo`) | same | same | `menus._preferences` |
| Colour management signpost | CARTO | disabled signpost to CARTO ▸ Colours | same | same | `menus._signpost` |
| 3D height (13 rungs) | CARTO | `M: Preferences ▸ 3D height`; 3D card HEIGHT row | M | M; MAP sheet slider | `menus._on_h3d` → `View3D.set_height` |
| 3D viewport defaults | CARTO | disabled row (unconditional `_todo`) | same | same | `menus._preferences` |
| Lighting rig defaults (azimuth, elevation, ambient, light count, reset) | CARTO | `M: Preferences ▸ Lighting rig defaults`; `Dock: CARTO ▸ Relief & light` | M | M | `menus._on_lighting` |
| Relief exaggeration (3 rungs, engine value) | CARTO | `M: Preferences ▸ Relief exaggeration`; `Dock: CARTO ▸ Relief & light` | M | M | `menus._on_relief_exag` |
| Tiled LOD (Auto / Manual, Enter or Leave deep detail now) | WORLD | `M: Preferences ▸ Tiled LOD` | M | M | `menus._on_tiled_lod` |
| Tile size · LOD levels | WORLD | `M: Preferences ▸ Tile size · LOD levels` | M | M | `menus._on_tile_size`, `_on_lod_levels` |
| Atlas cache (cap, Refine detail, Refine viewshed, Export, Import, Clear) | WORLD | `M: Preferences ▸ Atlas cache ▸ …`; WORLD dock Bake / Clear this world's atlas | M | M | `menus._build_atlas_cache_menu`, `refine_current_view`, `refine_viewshed_for_view`, `_export_atlas`, `_import_atlas` |
| Chunk debug overlay (Grid, Colors, Labels, tile borders) | WORLD | `M: Preferences ▸ Chunk debug overlay`; phone MAP "Chunk grid" | M | M; MAP sheet | `menus._on_lod_debug` |
| Undo history budget + Clear undo history now | any | `M: Preferences ▸ Undo history` | M | M | `menus._on_undo_budget` (the Clear arm calls `_bridge.clear_undo`) |
| Working set | engine | disabled readout | same | same | `menus._refresh_working_set_row` |
| Clear caches… | engine | `M: Preferences ▸ Clear caches…` | M | M | `menus._clear_caches` |
| Storage locations… | app | `M: Preferences ▸ Storage locations…` (= `File ▸ Change locations…`) | M | M | `app.open_storage_locations` |
| Assistant… (settings window) | assistant | `M: Preferences ▸ Assistant…` | M | M | `app.open_assistant_settings` |
| Quick bar… (customise) | app | `M: Preferences ▸ Quick bar…`; the quick bar's ＋; right-click on any menu row pins it | M | M; MENU ▸ Quick ▸ Customise… | `app.open_quick_bar_window` |
| Open panels in their own window | app | `M: Preferences ▸ Open panels in their own window` | disabled with reason | absent | `menus._on_preferences` → `PopoutHost` |
| Theme (Dark / Light / Follow system) | app | `M: Preferences ▸ Theme`; ◐ square at the right end of the menu bar (a flip, does not change the stored mode) | M and ◐; short bar also ☰ ▸ Toggle theme | M; ⋮ ▸ Theme | `menus._on_theme_choice`, `dcc_shell.toggle_theme` |
| Units (km, mi, nmi) | app | `M: Preferences ▸ Units` | M (short: ☰ top level) | M | `menus._on_units_choice` |
| Stylus (curve, maximum, tilt, tester, per-tool pressure) | app | `M: Preferences ▸ Stylus ▸ …`; per-tool "Pressure controls" in each brush's options bar | M | M | `menus._on_stylus_choice` |
| Pen link (Stylo 2) | app | absent | `M: Preferences ▸ Stylus ▸ Pen link` | M | `menus._on_penlink_choice` |
| Handedness | app | absent | M | M | `menus._on_handedness_choice` |
| Brush edge sliders (tablet) | app | absent | M | M (no effect on the phone) | `menus._on_preferences` → `DccSettings.set_edge_sliders_enabled` |
| UI scale | app | absent | M | M | `menus._on_ui_scale_choice` |
| Keyboard shortcuts… (rebind) | app | `M: Preferences ▸ Keyboard shortcuts…`; read-only twin `Help ▸ Keyboard reference…` | M | M | `shortcuts_dialog.open_editable` |
| Diagnostic trace (Off, Info, Debug) | app | `M: Preferences ▸ Diagnostic trace` | M | M | `menus._on_trace_choice` |
| Reset to default settings… | app | `M: Preferences ▸ Reset to default settings…` | M | M | `menus._reset_settings` |

### 2.7 Window (`menus.gd::_window`)

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| Left dock, Timeline, Status bar, Domain rail (checks) | chrome | `M: Window ▸ …` | M | M (regions are sheets and bars; the toggles act on the model) | `app.toggle_region` |
| Context panel (region check, id 61) | chrome | `M: Window ▸ Context panel` (check) | M | M | `app.toggle_region(ID_WIN_RIGHT)` |
| Context panel submenu: Inspect / Note / Ask, Pin, Follow, Reset panel | chrome | `M: Window ▸ Context panel ▸ …` Ctrl+1/2/3 | M | M: Inspect opens the selection sheet, Note opens the vault at the note, Ask opens the assistant sheet; Pin and Follow do nothing (X-16); no modules, no Reset | `menus._on_context_panel` → `app.open_context_tab`, `pin_context_panel`, `follow_selection` |
| Context panel modules (10: History, Economy, Military, Faith culture & relations, Territory, City layout, Here, Routes & journeys, Links, Recent & bookmarks) | chrome | `M: Window ▸ Context panel ▸ <module>` (check); the tab strip's `+`; "open in a window" | M (no windows) | absent | `menus._on_context_panel`, `context_modules.gd` |
| Session mode (check) | chrome | `M: Window ▸ Session mode` Ctrl+Shift+M | M | M | `menus.set_session_mode` |
| Diagnostics overlay (check) | chrome | `M: Window ▸ Diagnostics overlay` Shift+D | M | M | `app.toggle_resource_overlay` |
| 3D view (check) | CARTO | `M: Window ▸ 3D view` | M | M; MAP sheet "2D / 3D" | `menus._build_view3d_rows` → `viewport_host.set_3d` |
| 3D capability (readout, Re-test, force tier) | CARTO | `M: Window ▸ 3D capability ▸ …` | M | M | `view3d_gate.gd` |
| Workspace (WORLD / CIVIL / CARTO) | chrome | `M: Window ▸ Workspace`; rail buttons | M | M; domain tab and fan | `dcc_shell.select_domain` |
| Open windows | chrome | `M: Window ▸ Open windows` (live list) | M | M | `menus._on_open_window` |
| Reset layout | chrome | `M: Window ▸ Reset layout` | M | M | `app.toggle_region(ID_WIN_RESET)` |
| Layouts (5 seeded, Save layout as…, Forget layout…) | chrome | `M: Window ▸ Layouts ▸ …` | M | M | `menus._on_layout`, `_prompt_save_layout`, `_prompt_forget_layout` |

### 2.8 Help (`menus.gd::_help`; dispatcher `_on_help`)

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| Documentation | app | `M: Help ▸ Documentation` (disabled in every exported build) | M (same) | M (always disabled on Android) | `menus._on_help` → `OS.shell_open(_docs_dir())` |
| Keyboard reference… (read-only) | app | `M: Help ▸ Keyboard reference…` | M (short: ☰ top level) | M | `app.open_shortcuts` |
| Gesture reference… | app | absent | absent | `M: Help ▸ Gesture reference…` | `phone_menu.open_screen("gestures")` |
| Credits & academic principles | app | `M: Help ▸ …` | M | M | `app.open_credits` |
| Generation info… | WORLD | `M: Help ▸ Generation info…` | M | M | `app.open_gen_info` |
| Save diagnostic report… | app | `M: Help ▸ Save diagnostic report…` (review panel first) | M | M | `diagnostic_review_dialog.gd` |
| About | app | `M: Help ▸ About` | M (short: ☰ top level) | M | `app.open_about` |

### 2.9 Tools (`DccWidgets.GLOBAL_TOOL_ENTRIES`; each workspace's `tools_block`; arming is `app.gd::arm_tool` on every route)

All fourteen palette tools are also `kind: tool` rows in `CommandIndex` (searchable with the `.` scope and pinnable).

| Tool | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| Inspect | global | `Pal` · K: V · `Ring: N` · Esc (disarm to Inspect) | same | sheet palette; strip X; tool fan N | `app.arm_tool("inspect")` |
| Measure (6 modes, cross-section fields, Δ vertical) | global | `Pal` · K: M · `Ring: E` (6-way sub-ring) · `Card: Measure from here`, `Cross-section from here` · the SCULPT / PAINT / MEASURE chips of the options bar | same | sheet palette; MAP sheet Measure grid; fan | `global_tools.set_measure_mode`, `_measure_click` |
| Region select | global | `Pal` · K: R · `Ring: W` · `Card: Start export region here` | same | sheet palette; fan | `global_tools._on_armed` |
| Pan / zoom | global | gesture (wheel, Space-hold); the palette cell is a legend | touch pan; pan latch and −/+ on the navpad | same | `viewport_host` |
| Sculpt (13 features, 8 presets, freehand modes) | WORLD | `Pal` (SCULPT mode only) · `Ring: NW Uplift, NE Carve, SE Freehand` · `Card: Sculpt here` · `Dock: WORLD ▸ Terrain` | same | sheet palette (SCULPT mode); fan | `world_workspace._on_feature_button_armed` |
| Biome & Terrain Paint | WORLD | `Pal` (SCULPT mode only) · K: B · `Ring: SW Paint (3 layers)` · `Dock: WORLD ▸ Biomes` | same | same | `world_workspace._on_paint_layer_changed` |
| Settlement | CIVIL | `Pal` · K: S · `Ring: NW Settle (5 kinds)` · `Card: Drop settlement here` | same | same | `civilization_workspace._arm_ring_settlement` |
| Territory | CIVIL | `Pal` · K: T · `Ring: NE Territory (Add, Subtract)` | same | same | `civilization_workspace._arm_ring_territory` |
| Territory lasso | CIVIL | `Pal` · K: ⇧T · **no ring slot** | same | sheet palette only | `civilization_workspace._lasso_*` |
| Way | CIVIL | `Pal` · K: W · `Ring: SE Way (4 types)` · `Card: Start way here` | same | same | `civilization_workspace._arm_ring_way` |
| Route | CIVIL | `Pal` · K: ⇧R · `Ring: SW Route` · `Card: Start route here` | same | same | `app.arm_tool("route")` |
| Conflict | CIVIL | `Pal` · `M: Story ▸ Draw a conflict` · **no ring slot** | same | same | `civilization_workspace._conflict_click` |
| Icon | CARTO | `Pal` · K: I · `Ring: NE Icon (4 families)` · `Card: Stamp armed icon here` · `Dock: CARTO ▸ Icons` | same | same | `cartography_workspace._arm_ring_icon_family` |
| Label | CARTO | `Pal` · K: L · `Ring: NW Label` · `Card: Add label here…` · `Dock: CARTO ▸ Labels` | same | same | `app.arm_tool("label")` |
| Point of interest (named "Pins" in its options bar and in the assistant) | CARTO | `Pal` · **no ring slot** · pin palette in the right dock | same | sheet palette only | `cartography_workspace` poi handlers, `pin_palette.gd` |
| Journey (takeover) | CIVIL | not a palette cell: armed by `open_journey_planner` | same | same | `app.open_journey_planner` |

### 2.10 Map actions: context card rows and cartwheel slots

The card and the ring are second presentations of calls the docks make (`MAP_CONTEXT_SCOPE.md` §5.2 rule 5). Ids are the
`context_actions` ids; the phone shows the same rows in the peek card minus rows that carry a sub-list or a stepper.

| Group | Rows (action id) | Provider |
|---|---|---|
| Object | Rename, Edit, Delete a settlement (`el.settlement_rename`, `el.settlement_edit`, `civ.edit`, `civ.delete`); Move viewer to, Open in city viewer…, Open faction…, Claim for faction (`civ.move_viewer`, `civ.open_city_layout`, `civ.faction_open`, `civ.faction_claim`); label, icon, POI, landmark element rows (`el.label_*`, `el.icon_*`, `el.poi_*`, `el.landmark_*`, `el.sphere_promote`); route and way rows (`civ.route_delete`, `civ.route_rename`, `civ.route_open_planner`, `civ.way_delete`, `civ.way_inspect`, `civ.landmark_inspect`) | `global_tools.context_actions`, `civilization_workspace.context_actions` |
| Note | Note… | `context_note.gd`, `context_broker.note_rows` |
| Place here | Drop settlement here, Start way here, Start route here, Add event to timeline here (`civ.drop_settlement`, `civ.start_way`, `civ.start_route`, `civ.add_event`); CARTO: Label this, Add label here…, Stamp armed icon here, View field ▸, Style preset ▸ (`carto.*`) | `civilization_workspace`, `cartography_workspace` |
| Go / measure | Centre view here, Measure from here (`global.centre`, `global.measure_from`); Plan journey from here, Journey to here (`civ.journey_from`, `civ.journey_to`); Cross-section from here, Sculpt here (`world.section_from`, `world.sculpt_here`); Start export region here (`carto.region_start`) | all three providers |
| Info | Copy coordinate (`global.copy_coordinate`, `copy_km`, `copy_lat`); Info here, Select culture (`civ.info_here`, `civ.select_culture`); river Inspect, Trace, Catchment, Clear highlight (`world.river_*`); Ask about this | `global_tools`, `world_workspace`, `civilization_workspace` |
| Tool rows (while a tool is armed) | Sculpt: brush size, stamp up, down, hide, select, delete, commit, discard, undo, eyedropper (`world.*`); Paint: radius, erase, commit, discard; Territory: commit, discard; Settlement: class | `world_workspace.context_actions`, `civilization_workspace.context_actions` |

Cartwheel (8 slots per domain, `ring_collect`): **global** N Inspect, E Measure (sub-ring Distance, Bearing, Area,
Radius, Cross-section, Δ vertical), W Region, S Undo. **WORLD** NW Uplift (Mountains, Hills, Ridge, Plateau, Cliff,
Volcano), NE Carve (Canyon, Valley, River, Lake, Basin, Coastline), SE Freehand (8 modes), SW Paint (Biome, Terrain,
Splat). **CIVIL** NW Settle (5 kinds), NE Territory (Add, Subtract), SE Way (4 types), SW Route. **CARTO** NW Label, NE
Icon (Settlement, Feature, POI, Custom), SE View (8 view fields), SW Style (6 presets and "All styles…").

### 2.11 WORLD domain: left dock (`workspaces/world_workspace.gd`; rail nodes Generate and Sculpt)

All 156 offered generation parameters (`EngineBridge.param_keys`, groups World 31 · Planet 3 · World Structure 6 ·
Tectonics 16 · Volcanism 19 · Erosion 29 · Climate 9 · Weather 12 · Civ 31) are `kind: param` rows of the command index
(searchable, not pinnable) and have a dock control; some also sit in the New World dialog. They are not listed one by one.

| Function | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|
| Generate world | `Dock: Generate` | same | domain sheet GENERATE WORLD | `world_workspace._on_generate_pressed` |
| New seed | `Dock: Generate` | same | same | `world_workspace._build_generate_head` |
| Center landmasses | `Dock: Generate` | same | same | `app._center_landmasses` |
| Load heightmap… / Infer tectonics from heightmap… | `Dock: Generate`; `Records ▸ Import ▸ Heightmaps` | same | same | `world_workspace._build_import`, `app.open_heightmap_import` |
| Bake depth, Bake ALL levels & finalize, Un-finalize, Clear this world's atlas | `Dock: Generate` | same | same | `world_workspace._build_finalize`, `_on_bake_all` |
| Planet, Geology, Hydrology, Climate, Ecology dials (Advanced, per-stage groups) | `Dock:` those categories; `Edit ▸ Reset one stage` per stage | same | same | `world_workspace._build_categories` |
| Erode (droplet), Reset dials, Carve fjords | `Dock: Hydrology` | same | same | `world_workspace._build_droplet_erosion`, `_build_fjord_row` |
| Show productivity / fauna on the map | `Dock: Ecology` | same | same | `world_workspace._fill_ecology` |
| World data tables…, Export GeoJSON… | `Dock: World data` | same | same | `_build_world_data_foot` |
| Terrain: 13 feature buttons, 8 presets, brush shape, seed dice, Commit to map, Discard draft, painted-lakes toggle | `Dock: Terrain` (SCULPT mode) | same | same | `world_workspace._build_sculpt`, `_build_presets`, `_build_force_lake_row` |
| Biomes: layer, class, Commit, Discard, legend | `Dock: Biomes` | same | same | `world_workspace._build_paint` |
| PIPELINE / SCULPT mode switch | dock head; `Rail: Generate / Sculpt`; short bar `World ▸ Generation pipeline / Sculpt` | same | PIPELINE / SCULPT buttons in the sheet | `dcc_shell.select_domain_mode` |

### 2.12 CIVIL domain: left dock (`civilization_workspace.gd`, composed with `infrastructure_workspace.gd`)

| Function | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|
| Auto-populate world, Seed villages, Undo village seeding, Clear places & routes | `Dock: Populate` | same | sheet | `civilization_workspace._populate_world_now`, `_build_settlement_gaps` |
| Recompute civilisation, Compute regional population… | `Dock: Settlements` (phone status band offers "Recompute stale stages") | same | sheet; MENU ▸ Status | `civilization_workspace._recompute_civ`, `_build_regional_population` |
| Settlement lists (largest, all, by faction, coastal), ✎ place editor | `Dock: Settlements`; `Records ▸ Places…`; `Card: Edit` | same | same | `app.open_place_editor` |
| Landmarks: class filter, arm all or off per family, cap and radius reset, Run landmark pass, placed by hand | `Dock: Landmarks`; `Rail: Landmarks`; `Assets ▸ Landmark types…` | same | sheet | `civilization_workspace._lm_run`, `landmark_types_window.gd` |
| Generate roads, Clear ways & journeys, route and sea-lane lists, committed routes | `Dock: Routes & ways`; `Rail: Routes & ways` | same | sheet | `infrastructure_workspace._generate_roads` |
| Open Journey Planner, Travel library… | `Dock: Travel` | same | sheet | `app.open_journey_planner`, `app.open_travel_library` |
| Open factions…, Settlement types…, province lists | `Dock: Factions`; `Rail: Factions` | same | sheet | `app.open_faction_roster`, `app.open_settlement_types` |
| Recalculate territories, Generate provinces, Clear territory, Analyse contested borders | `Dock: Territories` | same | sheet | `civilization_workspace._fill_territories`, `_build_influence` |
| Relationships, Military, Culture (+ "which faction has which culture"), Religion (adherence, diffusion, divergence; Run diffusion) | `Dock:` those categories | same | sheet | `_fill_relations`, `_fill_military`, `_fill_culture`, `_fill_religion` |
| Economy: Match trade flows | `Dock: Economy` | same | sheet | `infrastructure_workspace._build_flows` |
| Timeline: Add year, Simulate collapse / recovery | `Dock: Timeline`; `Story ▸ Timeline` | same | sheet | `civilization_workspace._build_timeline_years`, `_build_timeline_sim` |

### 2.13 CARTO domain: left dock (`cartography_workspace.gd`, composed with `render_workspace.gd`; rail nodes Style, Layers, Labels, Icons)

| Function | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|
| Style presets (18 looks, each Dark / Light / Pastel), quality tier, map look, contour interval, marker style, Save look, Load look | `Dock: Style`; `Ring: SW Style`; `Card: Style preset ▸` | same | sheet | `render_workspace._apply_preset`, `_build_look_presets` |
| Relief & light (six groups of dials), Reset to quality tier | `Dock: Relief & light`; `Preferences ▸ Lighting rig defaults, Relief exaggeration` | same | sheet | `render_workspace._build_appearance` |
| Colours: elevation ramp (stops, blend, add, reverse), rivers, colour grade, biome colours (15 resets), adjustment stacks (Levels, Curves, Hue/Sat/Light, Gradient map), colour management | `Dock: Colours`; `RD:` ramp stops while CARTO is the domain | same | sheet | `render_workspace._build_ramp`, `_build_biome_colours`, `adjust_panel.gd` |
| Colour paint: Paint on the map, Fill an area, layers (new, rename, clear, delete), undo, redo, Clear colour paint | `Dock: Colours` | same | sheet | `colour_paint_tool.build_into`, `colour_fill.build_into` |
| Feature style (pointers to CIVIL ▸ Routes & ways, Territories, Factions) | `Dock: Feature style` | same | sheet | `cartography_workspace._build_feature_style` |
| Layers: visibility, order, blend (3 layers), landmark types, settlement classes, Data overlays… | `Dock: Layers`; Layers popover; `RD:` layers list; keys 1 to 8 pick a view | same | sheet; MAP sheet "Visible layers", "View field", "All layers" | `cartography_workspace._build_data_overlays`, `layers_popover.gd` |
| Labels: Generate labels, classes, role defaults, size mode, Apply base, Clear all labels | `Dock: Labels`; `Pal: Label` | same | sheet | `cartography_workspace._build_label_classes`, `_build_label_panel` |
| Icons: family, placement rules, Place this family, Clear all icons | `Dock: Icons`; `Pal: Icon` | same | sheet | `cartography_workspace._build_icon_placement`, `_build_icon_panel` |

### 2.14 Chrome and surfaces not on a menu

| Function | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|
| Layers popover (view fields, layer switches, opacity, filter, hotkeys 1 to 8) | map's top-left Layers button; CARTO dock "Data overlays…" | same | Layers button; MAP sheet "All layers" | `viewport_host.layers_button_pressed` → `layers_popover.open` |
| Zoom −/+, pan latch, Reset view | **none** (wheel only) | navpad | navpad; MAP sheet "Fit world" | `viewport_host._build_navpad`, `reset_view` |
| 2D / 3D | `Window ▸ 3D view` | same | MAP sheet "2D / 3D" | `viewport_host.set_3d` |
| Timeline strip: year, step, play, speed, six layer toggles | bottom strip; `Window ▸ Timeline` shows or hides it | same | collapsed "TIMELINE · year" row opens the sim strip | `dcc_shell.tl_*`, `_fill_timeline_strip` |
| Rail expansion nodes (10) | `Rail:` WORLD Generate, Sculpt; CIVIL Landmarks, Factions, Routes & ways, Journey planner; CARTO Style, Layers, Labels, Icons | same | none (the sheet is an accordion; the planner has STORY) | `DccShell.RAIL_NODES`, `_on_rail_node_pressed` |
| Quick bar: pin, unpin, reorder, Assistant chip | palette bar right end; menu row right-click; `Preferences ▸ Quick bar…` | same | quick drawer; MENU ▸ Quick | `quick_bar.gd`, `quick_bar_window.gd`, `quick_bar_phone.gd` |
| Context panel: back/forward, Pin / Follow, tabs, `+` module menu, open a tab in a window | right dock; `Window ▸ Context panel` | same (no window) | selection sheet only | `right_dock.gd`, `context_modules.gd` |
| Right dock contexts (Sample, Settlement, Route, River, Landmark, Icon, Label, POI, Conflict, Faction, Culture, Measure, Region, Wildlife, History) | follows the pick | same | same sheet | `right_dock.gd::CTX_*` |
| Element chips on a tapped element | none | yes | yes | `element_chips.gd` |
| Tool strip (armed tool chip, hint, option chips, Commit, Discard, X) | none | none | above the sheet | `tool_strip.gd` |
| Domain fan (WORLD · GENERATE, CIVIL, CARTO) | none | none | hold the domain tab | `phone_domain_fan.gd` |
| ⌕ search overlay, ⋮ popover, undo chip and history popover | none | none | app bar and map | `dcc_shell._build_phone_search_overlay`, `_build_phone_overflow`, `_build_phone_undo_chip` |
| Menu-bar squares ↶ ↷ ◐ and the readout cluster | yes | yes | none | `dcc_shell._build_menu_bar`, `_menu_square` |
| Recompute stale stages | status bar "Recompute" button beside the `stale` slot | same | MENU ▸ Status row | `app.gd::_recompute_stale`, `phone_menu.gd::_go_recompute_stale` |
| Edge sliders | none | yes (brush armed) | none | `edge_sliders.gd` |
| Pin palette (when the Pins tool is armed) | right dock | same | sheet | `pin_palette.gd` |
| New World dialog (seed, extent, resolution, archetype, auto-populate) | `File ▸ New world…`; welcome screen | same | same; phone project picker | `new_world_dialog.gd` |
| Export dialog (layers, size, format, region) | `File ▸ Export ▸ …` | same | same | `export_dialog.gd` |
| Windows with one door | Generation rules (place editor link only), Settlement types (CIVIL ▸ Factions dock only), Stylus tester (`Preferences ▸ Stylus`), Frozen towns report (Records), Undo history (Edit) | same | same | `generation_rules_window.gd`, `settlement_types_window.gd` |

### 2.15 What the assistant exposes (`cartalith-llm::actions`, `llm_actions.gd`, `llm_view.gd`)

The assistant's action catalogue is built from the same command index, not from a second list: **reviewed menu rows** 15
(`MENU_REVIEW`: Find on map, Places, Places without notes, Political history, Faction history, Ask the assistant, Browse a
note, Assistant, Quick bar and Storage settings, Keyboard shortcuts, Undo history, Slicer, Credits, About), **curated
windows** 10 (`WINDOW_REVIEW`), **context actions** 20 reviewed (`CONTEXT_REVIEW`) of the 31 that `data/action_static_sources.json`
scans out of the shell source, against about 75 distinct ids the providers build (the `el.*` element rows and most
route, way and landmark rows are not scanned), **description-only entries** 24 (`DESC_ONLY`: 18 menu rows and 6
context rows, listed but not proposable), **tools** 14 (the same file's scan of `arm_tool("…")` literals,
described by `TOOL_REVIEW`), the parameters, and the view verbs. Every other menu row is listed `unreviewed` and
cannot be proposed. Dock-only buttons (finding G-7) are in neither.

## 3. Findings

Verdict key for doubles: **deliberate** (a ruling or the code's own comment says so; cited), **unclear** (no ruling found,
the design may still be right), **accidental** (reads as drift).

### 3.1 Doubles (same function, several homes)

| # | Function | Homes | Verdict | Suggested fix |
|---|---|---|---|---|
| D-1 | Generate world | `File ▸ Generate world` (Ctrl+R) · short tablet `World ▸ Generate world` · WORLD dock button · phone sheet · EXTRAS alias "Run pipeline" | deliberate: Ruling DY ("File, after New world…"), `menus.gd::_build_generate_world_row` ("one row per command per bar") | none |
| D-2 | New World dialog | `File ▸ New world…` · short tablet `World ▸ Seed & size…` · welcome screen | deliberate: `menus.gd::_world` comment ("Two labels reaching the same dialog is an established shape") | none |
| D-3 | Storage locations | `File ▸ Change locations…` and `Preferences ▸ Storage locations…`, one dialog, two titles | deliberate: `DCC_SHELL_SPEC.md` §2.5 line 350 ("Same modal as File") | in the IA design pick one title or keep one row as a pointer |
| D-4 | Timeline | `Story ▸ Timeline` · Records signpost · CIVIL dock Timeline · phone STORY ▸ TIME · **and `Window ▸ Timeline`, which is a different act** (shows the strip) · the strip | signpost deliberate (PC-9 finding M3); the shared word is unclear | name the window toggle "Timeline strip" |
| D-5 | Journey planner | `Story ▸ Journey planner` · K: Shift+J · rail node · CIVIL dock Travel button · card "Plan journey from here" · phone STORY ▸ JOURNEYS and the CIVIL sheet row | deliberate: SM-2 / Ruling CK ("an additional entry point"), 2026-09-05 move. Shift+J is not rebindable and not in any menu column (`shortcuts_dialog.gd::UNLISTED`) | give the key a menu accelerator |
| D-6 | Travel library | `Story ▸ Travel library…` (Shift+L) · CIVIL dock button with the key hard-coded in its label "(⇧L)" | unclear | drop the hard-coded key text or read it from the live accelerator |
| D-7 | Faction window | `Records ▸ Factions…` · `Story ▸ Faction history…` (history tab) · CIVIL dock "Open factions…" · rail node · faction rows in the dock · card "Open <faction>…" | deliberate (FH-1, PC-9 W6: one opener, `menus._open_factions`) | none |
| D-8 | Markdown vault | `Records ▸ Markdown vault…` · CIVIL dock Settlements button · scoped buttons on province, continent and culture rows · card Note… · RD Note tab · `Story ▸ Note for the selection` | deliberate (SM-1, PC-5) | none |
| D-9 | Assistant | `Story ▸ Ask the assistant…` (Ctrl+J) · `Window ▸ Context panel ▸ Ask` (Ctrl+3) · card "Ask about this" · quick-bar chip · settings at `Preferences ▸ Assistant…` | deliberate (Rulings DY, EH item 3) | none |
| D-10 | "Context panel" | two rows with this exact title in `Window`: the region check (id 61) and the submenu (id 2) | unclear (Ruling DY renamed the region toggle; no ruling on the clash) | rename the toggle "Show Context panel" |
| D-11 | Layer visibility | Layers popover · CARTO dock Layers · RD layers list · phone MAP "Visible layers" | deliberate for the popover (`layers_popover.gd` header, CA-09: shares one field); the RD list is unclear | keep one editor per surface class |
| D-12 | View field (data overlay) | popover · `Ring: SE View` · `Card: View field ▸` · keys 1 to 8 · phone MAP "View field" · CARTO dock "Data overlays…" · WORLD dock "Show productivity / fauna" | deliberate (ring and card are second presentations, `MAP_CONTEXT_SCOPE.md` §5.2) | none |
| D-13 | Undo / redo | `Edit` rows · ↶ ↷ squares · Ctrl+Z / Ctrl+Y · `Ring: S` · phone undo chip · pen double-tap · tablet ☰ top level | deliberate | none |
| D-14 | Theme | `Preferences ▸ Theme` · the ◐ square in the desktop and tablet menu bar · short tablet ☰ ▸ Toggle theme **and** ☰ ▸ Preferences ▸ Theme · phone ⋮ ▸ Theme · EXTRAS pointer. Three of the four homes flip dark and light; only the menu row can pick Follow system | deliberate (DS-03, phone canvas, the ◐ square's own tooltip; `_build_theme_submenu` header) | none |
| D-15 | Measure | `Pal`/M · `Ring: E` · `Card: Measure from here` · mode chips (SCULPT · PAINT · MEASURE) in the options bar · phone MAP grid | deliberate (second presentations) | none |
| D-16 | Save, Close | File rows · phone ⋮ ▸ Save project, Close world | deliberate (phone canvas `hMenu`) | none |
| D-17 | Export data | `File ▸ Export ▸ GIS / GeoJSON` · WORLD dock "Export GeoJSON…" · RD Region "Send to Data ▸ Export" · Data manager routes | deliberate routes (SM-3), unclear for the WORLD dock button | one home plus pointers |
| D-18 | Import | `Records ▸ Import ▸ Heightmaps` and WORLD dock "Load heightmap…" (opens that route); `Records ▸ Import ▸ World Data` and `File ▸ Open project…` ("same loader") | deliberate, stated in the route text | none |
| D-19 | World data tables | `Records ▸ World data tables…` · WORLD dock World data · RD buttons | deliberate (reference's own buttons) | none |
| D-20 | Marker style | `Assets ▸ Marker style` and CARTO dock Style, one stored value | unclear: `menus.gd` says F31 moved the Preferences copy to CARTO ▸ Style and left the Assets one | keep the CARTO one; drop or point the Assets one |
| D-21 | Lighting and relief | `Preferences ▸ Lighting rig defaults`, `Relief exaggeration` (defaults for the next Generate) and CARTO dock Relief & light (live look) | unclear: related, different state | label the Preferences rows "…for new worlds" |
| D-22 | 3D height | `Preferences ▸ 3D height` · 3D card · phone MAP slider | deliberate (one state, `View3D.set_height`) | none |
| D-23 | Landmark types | `Assets ▸ Landmark types…` and CIVIL dock Landmarks | deliberate (Ruling EH item 2) | none |
| D-24 | Quick bar editing | `Preferences ▸ Quick bar…` · ＋ chip · row right-click · phone MENU ▸ Quick ▸ Customise… | deliberate (CQ-3, CQ-6) | none |
| D-25 | Stylus pressure | `Preferences ▸ Stylus ▸ Pressure controls` and each brush's own options row | deliberate (the tooltip says so) | none |
| D-26 | Keyboard | `Help ▸ Keyboard reference…` (read-only) and `Preferences ▸ Keyboard shortcuts…` (rebind) | deliberate (PC-9) | none |
| D-27 | "Clear" of derived data | `Preferences ▸ Clear caches…` · `Atlas cache ▸ Clear atlas cache now…` · WORLD dock "Clear this world's atlas" · `Undo history ▸ Clear undo history now` | unclear: four scopes, near-identical wording | one Memory group, scope in the label |
| D-28 | Selection history | `Edit ▸ Previous / Next selection` · RD ◀ ▶ · Recent & bookmarks module | deliberate (PC-1, PC-4) | none |
| D-29 | Domain switch | rail · `Window ▸ Workspace` · phone domain tab and fan · card "…in CIVIL ›" | deliberate | none |
| D-30 | Opening the card and ring | RMB · Q · Shift+F10 · Menu key · `Edit ▸ Context card`, `Cartwheel at the pointer` · touch-hold | deliberate (PC-9 M8) | none |

### 3.2 Misplacements (home contradicts the function's domain or a ruling)

| # | Function and home | Why it is misplaced | Symbol | Suggested fix |
|---|---|---|---|---|
| P-1 | `Preferences` holds actions: Clear caches…, Rescan devices…, Try the GPU again, Refine detail / viewshed for the current view, Export / Import / Clear atlas, Enter / Leave deep detail now, Stylus tester…, Reset to default settings… | a preference is a stored choice; these are verbs. Ruling U (2026-09-21) put Refine detail there, the rest has no ruling | `menus.gd::_build_atlas_cache_menu`, `_build_tiled_lod_menu`, `_preferences` | Ruling IA: verbs go to the domain they act on, settings stay |
| P-2 | `Assets ▸ Marker style` | a map display style, not an asset; CARTO ▸ Style holds the same value | `menus.gd::_build_marker_style_menu` | see D-20 |
| P-3 | Generation rules window opens only from the **place editor** (`place_editor_window.gd::_build_layout`, "Generation rules… ↗") although it is world-level (`generation_rules_window.gd` header: "World-level … not per-faction"); no menu row, no command-index row, no dock entry | a world setting behind a per-place editor | `place_editor_window.gd::_build_layout` | Records or CIVIL ▸ Settlements, with a command-index row |
| P-4 | Settlement types… only in the CIVIL **Factions** dock category | the window edits settlement bundles | `civilization_workspace.gd::_fill_factions`, `settlement_types_window.gd` | CIVIL ▸ Settlements; add a command-index row |
| P-5 | `Edit ▸ Reset generation parameters` and `Reset one stage` | WORLD functions under Edit on the desktop, under World on the short tablet bar: the home depends on the form | `menus.gd::_build_reset_generation`, `_world` | one home, with WORLD as the domain |
| P-6 | `Edit ▸ Find on map…` | it is the application's command and entity search (`.` scope, `n` notes, `f`, `s`, `r`…), named for its smallest job | `dcc_shell.gd::SEARCH_SCOPES` | rename to "Search…" and move to a top-level key |
| P-7 | `Window` carries map-view items (3D view, 3D capability, Diagnostics overlay) and there is no View menu; the command index files "Zoom to fit" and "Point sample" under a group "View" that no menu has | the retired View menu left no home | `menus.gd::_window`, `command_index.gd::EXTRAS` | a View home for 3D, fit, layers |
| P-8 | `Card: Select culture: <name>` sits in the INFO band | it changes the selection, not a reading | `civilization_workspace.gd::context_actions` (`civ.select_culture`) | OBJECT band |
| P-9 | `Records ▸ Check frozen towns…`, `Re-lay all frozen towns…` | town-layout maintenance (CIVIL / CARTO work) under the data menu's TECHNICAL band | `menus.gd::_data` | review under Ruling IA |
| P-10 | `Story ▸ Draw a conflict` is the only tool with a menu row; every other tool has none, and Conflict has no ring slot | inconsistent: a tool reachable by menu in one case only | `menus.gd::_story` | tool rows are generated from the registry or none are |
| P-11 | CARTO right dock shows the ramp stops and the layer list with nothing selected, duplicating the CARTO dock | the Context panel is meant to follow the selection (Ruling DY) | `right_dock.gd` ramp and layers builders | leave to the dock, keep the panel for the selection |
| P-12 | Three names for one tool: palette and command index "Point of interest", options bar and assistant "Pins", icon family "POI" | naming drift | `cartography_workspace.gd` tool registration, `llm` `TOOL_REVIEW` | one name |

### 3.3 Dead entries (do nothing, are unreachable, or call nothing)

"Disabled with a reason" rows are listed because they are visible controls that cannot act; whether to keep them is the
design's call.

| # | Entry | Evidence | Symbol |
|---|---|---|---|
| X-1 | `File ▸ Export ▸ Print sheet (PDF)…`, `VTT battle map (grid + walls)…` | unconditional `_todo`; no writer exists | `menus.gd::_build_file_export` |
| X-2 | `Preferences ▸ Anti-aliasing · anisotropy`, `3D viewport defaults` | unconditional `_todo` (the second one's tooltip describes behaviour that does not exist) | `menus.gd::_preferences` |
| X-3 | `Multi-GPU mode ▸ Split tiles`, `Alternate frames`; `Fallback ▸ Reduce working res` | disabled radios, "Not built" | `menus.gd::_build_gpu_mode_menu`, `_build_gpu_fallback_menu` |
| X-4 | Six route rows: `Import ▸ Maps`, `Sources ▸ External / Connected / Registry`, `Validation ▸ Check Data`, `Repair / Normalize` | `kind: "gap"`; the pane shows the reason and a disabled "Run" chip | `data_manager_window.gd::ROUTES`, route pane footer |
| X-5 | Data manager validation "Locate" button on every row | `func(): pass`, always disabled | `data_manager_window.gd::_checks_locate` |
| X-6 | CARTO right dock ▸ ACTIONS ▸ **Compare** | handler is `func(): pass`, `disabled = true` ("§1.9's own (mock)") | `right_dock.gd::_build_stops` (`compare_btn`) |
| X-7 | Timeline strip: the six layer toggles (Climate, Population, Economy, Politics, Infrastructure, Warfare) | record the choice; "no layer renders yet" (the strip prints that note) | `dcc_shell.gd::TL_LAYERS`, `TL_LAYER_NOTE` |
| X-8 | Measure options bar, Distance and Bearing: "— 3 canvas options unbuilt" | a label for three absent options | `tool_bar.gd::_build_measure_options` (the `_bar_hint` call) |
| X-9 | `Preferences ▸ Brush edge sliders (tablet)` **on the phone** | built for every touch form; `edge_sliders.gd` header says never on the phone | `menus.gd::_preferences` (the `is_touch` branch) |
| X-10 | `Help ▸ Documentation` | disabled with a reason in every exported build and on Android; works only from the project folder | `menus.gd::_help`, `_docs_dir` |
| X-11 | Command-index pointers that never run: **Zoom to fit** (no desktop control exists, G-1), Point sample, Theme, Landmark icons, Landmark label style, Records (was World), and the four aliases Import image, Notes for this place, Right dock, Run pipeline | `search_block` returns "This row points to where the command lives; it does not run." | `command_index.gd::EXTRAS`, `search_block` |
| X-12 | Retired and unused ids: `ID_PREF_QUALITY` 53 (no row), `ID_WORLD_TIMELINE` 722 (no row, still named in the assistant's `DESC_ONLY` as `menu:world_timeline`), `ID_IMPORT_IMAGE` 32 (retired). **Id collision:** `ID_DESELECT` and `ID_LOD_EXPORT_ATLAS` are both 82 (separate popups, so no clash today; the quick-bar pin key `menu:82` is disambiguated by `CommandIndex._disambiguate_pin_keys`) | `menus.gd` constants | `llm_actions.gd::pick_name` already works around it |
| X-13 | Assistant tool list disagrees with the shell's: the static scan (`data/action_static_sources.json`, `tools`) finds `journey` (an `arm_tool("journey")` literal; no palette cell or registry entry) and misses `territory_lasso` (armed through a variable); `TOOL_REVIEW` follows the scan | read, not run | `cartalith-llm/data/action_static_sources.json`, `actions.rs::TOOL_REVIEW`, `app.gd::_domain_tools` |
| X-14 | Windows that say what is not built: faction emblem, diplomacy and treaties, hand-written political entries (`faction_roster_window.gd`, "Not built" section), the place editor's list of absent fields | stated gaps drawn as content | `faction_roster_window.gd::_build_gaps`, `place_editor_window.gd` |
| X-15 | Fallback branches that cannot run any more: the `CTX_*_TODO` rows ("Not built yet … comes later with the Context panel") and the `SELECTION_HISTORY_TODO` rows; the Context panel and selection history are built | `_context_tab_ready` is true whenever the host has the methods | `menus.gd::_build_context_panel_menu`, `_build_selection_rows` |
| X-16 | `Window ▸ Context panel ▸ Pin to the current subject` and `Follow the selection` **on the phone**: the rows are built and live-looking (Ruling DX PQ13 keeps five rows), but the phone has no pin (`app.gd::open_context_tab` comment, "The phone has no pin (§3.11)"): `pin_context_panel` answers false and the row says there is nothing to pin; Follow does nothing | `menus.gd::_build_context_panel_menu`, `app.gd::pin_context_panel`, `follow_selection` |
| X-17 | Negative result: menu handlers call no missing method: every `_host.`, `_shell.` and `_bridge.` call in `menus.gd` resolves, and every `has_method` guard names a method that exists (checked by script, 2026-11-29) | -- | -- |

### 3.4 Stale text (menu paths that no longer exist)

Strings the user reads that name a row by its old place. None changes behaviour.

| # | Text | Where | Should read |
|---|---|---|---|
| T-1 | "load an asset pack first — File ▸ Import asset pack" | `cartography_workspace.gd:1699` (status hint) | Assets ▸ Import asset pack .zip… |
| T-2 | "no asset pack loaded — File ▸ Import asset pack" (shown on the disabled "Stamp armed icon here" card row, seen in the dump) | `cartography_workspace.gd:1059`, `:1552` | same |
| T-3 | "importable by Assets ▸ Import pack…" | `asset_library_window.gd:4672` | Import asset pack .zip… |
| T-4 | "(Data ▸ Travel library ⇧L)" | `journey_planner_view.gd:1970` | Story ▸ JOURNEYS ▸ Travel library… (Shift+L) |
| T-5 | "in Data ▸ Markdown vault" | `data_manager_window.gd:501` | Records ▸ Markdown vault… |
| T-6 | "Use Data > Vault > Refresh index." (a note the assistant reads) | `llm_place_facts.gd:342` | the vault window's Refresh index button |
| T-7 | button "Send to Data ▸ Export" | `right_dock.gd` (Region actions) | File ▸ Export ▸ Maps |
| T-8 | "Preferences ▸ Memory ▸ Clear caches" | `app.gd:7485`, `world_workspace.gd:1478` | Preferences ▸ Clear caches… (Memory is a band, not a submenu) |

### 3.5 Gaps per form (a function with no home on a form)

| # | Gap | Form | Detail and symbol | Suggested fix |
|---|---|---|---|---|
| G-1 | **No fit, reset-view or zoom control** | desktop | the navpad is built only when touch (`viewport_host.gd::_build_navpad`); `reset_view` has no key, no menu row, no double-click; the index lists a "Zoom to fit" pointer that runs nothing | add a View home: Reset view (a key plus a row), zoom −/+ rows |
| G-2 | Backspace-only functions: drop the last Measure point, drop the last lasso vertex | tablet, phone | `app.gd::register_tool_backspace_handler` is called by `global_tools.gd` (measure) and `civilization_workspace.gd` (lasso); no button; the options bar only offers Clear and Discard | an "Undo point" chip on those two tools |
| G-3 | Keys with no menu column: Shift+J, keys 1 to 8, Menu key, Ctrl+Y, Esc, Space-hold | desktop | `shortcuts_dialog.gd::UNLISTED` lists them; Shift+J, 1 to 8 and Ctrl+Y are not rebindable | register as rows or `Shortcut` resources |
| G-4 | Cartwheel and card rows absent | phone | stated drop (Ruling DX PQ10): the phone uses hold and the fan | none |
| G-5 | Context panel modules (10) and Reset panel | phone | Ruling DY: the phone has the selection sheet, no module tabs, so History, Economy, Military, Faith, Territory, City layout, Here, Routes, Links, Recent & bookmarks have no tab. Most reach a window by another door (faction roster, place editor, city viewer) | decide in Ruling IA whether the sheet gets modules |
| G-6 | Previous / Next context window | tablet, phone | no trail on touch (`ContextWindow.applies()`) | none |
| G-7 | **Dock-only actions are not in the command index, the quick bar, or the assistant** | all forms | the index is menu rows, 14 tools, 156 parameters and 10 pointers (`CommandIndex.build`). At least 38 named dock actions, plus the 18 style presets and their variants, have no row: New seed, Center landmasses, Load heightmap…, Infer tectonics, Bake ALL levels & finalize, Un-finalize, Clear this world's atlas, Erode (droplet), Carve fjords, Show productivity / fauna, Auto-populate world, Seed villages, Undo village seeding, Clear places & routes, Recompute civilisation, Run landmark pass, arm all / off, Generate roads, Clear ways & journeys, Settlement types…, Recalculate territories, Generate provinces, Clear territory, Analyse contested borders, Run diffusion, Match trade flows, Add year, Simulate, Generate labels, Place this family, Clear all icons or labels, Save look, Load look, the style presets and variants, Paint on the map, Fill an area, colour layers, Data overlays… | a shared action registry that docks, menus, the index and the assistant all read |
| G-8 | Tools with no cartwheel slot | all | Territory lasso, Conflict, Point of interest; the eight sculpt presets | add slots or a "More" sub-ring |
| G-9 | Rail nodes (10) | phone | no rail; the sheet is one accordion per domain; the Journey planner node is STORY ▸ JOURNEYS and the CIVIL sheet row | none |
| G-10 | Window ▸ Open panels in their own window | tablet, phone | disabled with reason, absent | none |
| G-11 | Planner opens in its own window | desktop only | `app.gd::planner_in_window`; tablet and phone swap the main view (Ruling DY PQ4) | none |
| G-12 | Pen link, handedness, UI scale | desktop | absent by design | none |

## 4. Counts

Dumped 2026-11-29 from `origin/main` `68b3885e` with the shell's own `CommandIndex` and a walk of the live menu bar.

| Count | Value |
|---|---|
| Menu rows (leaves and submenu parents) | desktop 363 (329 leaves, 34 submenus) · wide tablet 405 · short tablet 414 · phone 388 |
| Of the desktop rows: disabled commands (not readouts, not signposts) | 20: Print sheet, VTT battle map, Undo, Redo (empty stack), Reset one stage 09 and 10, Political history and Note for the selection (no world), Split tiles, Alternate frames, Reduce working res, Try the GPU again, Anti-aliasing, 3D viewport defaults, Leave deep detail, Export atlas, Clear atlas cache now, Clear undo history now, Open panels in their own window, Follow system (the last two only because the run was headless) |
| Of the desktop rows: readouts, signposts | 20, 6 |
| Of the desktop rows: check rows, radio rows, accelerators | 27, 133, 35 (no accelerator is used twice) |
| `CommandIndex` rows (desktop) | 504: 304 menu · 156 parameters · 20 readouts · 14 tools · 10 pointer rows |
| Same on tablet and phone | identical apart from the menu rows in 1.3 |
| Menu ids | 184 `ID_*` constants (one value shared by two, 82); 3 not carried by any dumped row (53, 722, and 903, which exists only where pop-outs work) |
| Tools | 14 palette tools (3 global, 2 WORLD, 6 CIVIL, 3 CARTO) plus the Journey takeover |
| Cartwheel | 8 slots per domain: 4 global, 4 domain; 11 distinct sub-rings (Measure, Uplift, Carve, Freehand, Paint, Settle, Territory, Way, Icon, View, Style) |
| Left-dock categories | WORLD 9 · CIVIL 13 · CARTO 7; rail nodes 10 |
| Windows with their own file | 27 `*_window.gd` and `*_dialog.gd` files |
| Function rows in section 2's tables | 207 (a radio ladder is one row; the 156 parameters are counted, not listed) |
| Findings | doubles 30 (22 deliberate, 8 unclear or mixed, 0 clearly accidental) · misplacements 12 · dead entries 16 (X-17 is a negative result) · stale text 8 · gaps 12 |

## 5. What Ruling IA should take from this

1. **There is no single action registry.** Menu rows, tool entries, ring slots, card rows, dock buttons and the assistant
   catalogue are six hand-built lists that agree because they call the same functions. Only the menus and the tools reach
   the command index and the quick bar, which is why G-7 is large. A registry that every surface reads would make
   "global function" and "what the selected item offers" the same query.
2. **Most doubles are deliberate and cheap to keep**: the card, ring, palette and key are presentations of one call.
   The ones worth designing out are the unclear ones (D-4, D-10, D-20, D-21, D-27) and the Preferences-as-verbs block (P-1).
3. **The desktop has the least navigation chrome**: no fit, no zoom control and no Reset view (G-1), while touch has all three.
4. **The phone is the most uniform surface** (MENU repeats the eight menus). The tablet's short bar is the only form with
   its own rearrangement, and the rearrangement moves WORLD rows from Edit to World (P-5).

## 6. Method, and what was not checked

**Run, headless, under a scratch `APPDATA` and `CARTALITH_CONFIG_PATH` (never the owner's home), one process per form
(Godot 4.7.2 console).** A scratch probe (not committed) booted `app.tscn` in a `SubViewport` at 1600 x 900 (desktop),
1280 x 800 and 1024 x 768 with `--force-touch` (wide and short tablet), and 1080 x 2340 with `--force-touch --density
2.8125` (phone), and dumped: every menu popup row by row with id, accelerator, state and tooltip; the `CommandIndex`; the
tool registry; the left dock, tool palette, tool options (each tool armed in turn), right dock, quick bar, context card
rows and cartwheel slots over a generated 512 x 384 world (seed 483920); and the phone's tab bar, app bar and sheet.

**Read at symbols** (no run): every `_on_*` dispatcher in `menus.gd`, `app.gd::_unhandled_key_input`, `phone_menu.gd`,
`tool_fan.gd`, `tool_strip.gd`, `quick_drawer.gd`, `viewport_host.gd::_build_navpad`, the three `ring_slots` providers, the
assistant's `actions.rs` tables, and the ruling and spec text cited per finding.

**Scripted checks**: every ID constant against the dispatchers and the dumped rows; every `_host.`, `_shell.`, `_bridge.`
call in `menus.gd` against the methods that exist; every `Menu ▸ Row` path in shell string literals against the dumped
titles (T-1 to T-8 are the misses, with a word-level match so a rename that keeps a prefix passes).

**Not checked, and why it matters**

- Everything is headless: **no frame was opened and no real input was sent**, so "reachable" means "built and wired", not
  "visible and tappable at that size". A windowed pass on the Pad and the 6T is the verifier's.
- The probes ran the GDScript of `68b3885e` against a Rust library copied from the main tree's `target/debug`
  (built 2026-11-29 14:19 from whatever that tree held, which may predate the last two commits, `bcc9ed2d` and
  `68b3885e`; those touch `tool_strip.gd`, `dcc_shell.gd`, `map_overlay.gd` and two workspaces, not the engine's
  bindings the menus read).
- `Preferences ▸ Theme ▸ Follow system` and `Open panels in their own window` were disabled in the dump because a headless
  run has no system theme and no sub-windows; they are live on a real display and are not counted as dead.
- A menu row's dispatcher arm was matched to its id by constant name, not by firing it. A row can have an arm and still
  fail at run time (the `has_method` guards hide that).
- Dock content that is data (settlement, route and faction rows) was not enumerated; the 156 parameters are counted, not
  listed.
- Per-tool options bars were dumped with no pen and no region, so rows that only exist mid-draft (Way, Route "Advanced")
  are partly unseen.
- The tablet column assumes a tablet at 1 280 dp and 1 024 dp; a Pad in portrait was not dumped.
- Findings D-4, D-10, D-20, D-21 and D-27 are judgements; the verdict "unclear" means no ruling was found, not that none exists.
