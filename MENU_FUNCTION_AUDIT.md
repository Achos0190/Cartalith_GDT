# Menu and function placement audit

**A dated cut (2026-11-29).** Ruling IK's IA-0 to IA-7 have since moved, renamed and dropped rows (proposal sections
2, 4 and 6; `STATUS.md` "Menu reorganisation"). The paths below are the menus as they were; read `menus.gd` for today's.

**What this is.** Queue item 5 of `OUTSTANDING_WORK.md` (owner, 2026-11-17): every user-facing function mapped to every
place it can be reached on the desktop, the tablet and the phone, with the doubles, misplacements, dead entries and
per-form gaps that fall out. It is the index Ruling IA's reorganisation (queue item 5a, `LARGE_ITEM_RULINGS.md`) is to be
designed from. It defines no design and records no status: `STATUS.md` still answers "is it built".

**State read.** `origin/main` at `68b3885e` (2026-11-29), read from a separate worktree so other lanes' uncommitted
shell edits are not in it. Every claim below was read at a symbol (file `::` function) or dumped from the running shell;
documents were used only to find the symbols and to cite the ruling that makes a double deliberate.

**Verified (2026-11-29, adversarial pass).** Every finding in sections 3.1 to 3.5 (X-17, a negative result, excepted) was re-opened at its
symbol and given a verdict in the right-hand column (CONFIRMED, PARTLY or WRONG, each with its reason); 134 function names
the walk could have missed were sampled in three samples (section 2.16 adds the ones it did; section 7.3); and a windowed pass with real input
was run on the desktop, the tablet (wide and short bar) and the phone (section 7.2, frames in 7.4). **This pass is not the one the queue names:**
the session ran as Sonnet 5.5 (the model its commit trailer names), not Opus at high effort, and **no Fable advisor was available** (the session had no `advisor`
tool), so nobody advised on the verdicts. An Opus pass over the PARTLY and WRONG verdicts and over the completeness claims in 7.3 would close that gap.
Where a row still reads as the walk wrote it, its verdict column says it held. Section 7.5 lists what the walk got wrong.

**Opus pass (2026-11-29, the one the queue names).** A Claude Opus 5.5 session at high effort, from `origin/main` at
`a2cb7e4d`. **No Fable advisor**: the session had no `advisor` tool, so no verdict was put to one. It re-judged every
PARTLY and WRONG verdict and G-15 at their symbols (P-12 and G-7 are now CONFIRMED, X-2, X-10 and G-15 PARTLY, T-8 WRONG
upheld), spot-checked 22 CONFIRMED rows adversarially (all held; D-10 and T-5 are wider than written), traced with real
input in a window the two anomalies the queue named (the touch-tablet File rows of 7.6: the Sonnet harness's mouse
click over a real pointer hazard, X-19; and G-15, a real gap), reached three of the four
phone surfaces the Sonnet pass did not (the ⋮ popover, the quick drawer, the tool fan; the undo chip only as a hidden
node, its shown state is `a2cb7e4d`'s drive's), found a dead pin key
(X-18) and a hidden phone door (G-16), and added the selection-scoped actions and every window's internals (sections
2.17 and 2.18), which section 7.3 showed the index lacked. Each Opus verdict is marked **Opus:** in its row; the method
and the runs are section 7.7.

## 0. How to read the tables

**The three forms** (`DccTheme.layout()` / `DccShell.is_phone()`):

| Form | What it is | Menu bar |
|---|---|---|
| **Desktop** | window of 900 dp or more, no touch | the eight menus File · Edit · Assets · Records · Story · Preferences · Window · Help (`menus.gd::build`) |
| **Tablet** | touch, **shortest side 900 dp or more** at a known density (Ruling EG and EM, `DccTheme.classify`); with no `--density` the legacy aspect rule decides (aspect above 0.6). *The walk wrote "900 dp or more wide"; see section 7.5 item 1.* | **wide** (1 180 dp or more, `DccTheme.TABLET_WHOLE_BAR_DP`): the same eight menus as the desktop. **Short** (under 1 180 dp): ☰ · File · World · Records · Story (`menus.gd::_overflow`, `_world`) -- see 1.2 |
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
| Quick bar (user pins, Assistant chip) | right end of the palette bar | same | quick drawer from a grip at the map edge, and MENU ▸ Quick; **both appear only once something is pinned or the Assistant chip shows** (until then `Preferences ▸ Quick bar…` is the one door, G-16) | `quick_bar.gd`, `quick_drawer.gd`, `quick_bar_phone.gd` |
| Cartwheel | RMB-drag, RMB-hold, Q, `Edit ▸ Cartwheel at the pointer` | touch-hold | tool fan from the armed-tool pill | `context_broker.gd::ring_*`, `radial_ring.gd`, `tool_fan.gd` |
| Context card | RMB, Shift+F10, Menu key, `Edit ▸ Context card` | touch-hold | peek card on a 480 ms hold | `context_card.gd`, `phone_menu.gd::peek_card` |
| Element chips on a tapped element | no | yes | yes | `element_chips.gd` (Ruling EO) |
| Map navpad (zoom −/+, pan latch, reset view) | **no** | yes | yes | `viewport_host.gd::_build_navpad` (returns at once when not touch) |
| Layers button and popover | yes | yes | yes, plus the MAP sheet | `viewport_host.gd::_build_chrome`, `layers_popover.gd` |
| Timeline strip | bottom strip (year, step, play, speed, six layer toggles) | same | collapsed row opens the floating sim strip | `dcc_shell.gd::_build_timeline`, `app.gd::_fill_timeline_strip`, `_fill_phone_timeline_row` |
| Status bar | yes | yes | no (rows under MENU ▸ Status) | `dcc_shell.gd::_build_status_bar`, `phone_menu.gd::_fill_status` |
| Edge sliders (brush radius, strength) | no | yes | no | `edge_sliders.gd` |
| Search | `Edit ▸ Find on map…` (Ctrl+F) dialog | same | app-bar ⌕ overlay | `dcc_shell.gd::open_find_on_map` |
| Phone ⋮ popover | -- | -- | Save project (value: when last saved, "—" before) · Theme (value dark or light; a tap flips it) · Close world; reached windowed by the Opus pass (section 7.7) | `dcc_shell.gd::_build_phone_overflow` |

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

**Verifier note on reaching the short bar.** At a known density a touch window is a tablet only when its shortest side is
900 dp or more (`DccTheme.classify`: `class_short_dp = min(px) / density`, `TABLET_MIN_DP`); the whole bar needs 1 180 dp
of width on top of that (`TABLET_WHOLE_BAR_DP`). So the short bar (width under 1 180 dp) exists only in a near-square or
portrait window, such as 1 000 x 1 500 dp; a 1 280 x 800 or 1 024 x 768 window at density 1.0 is a **phone**. The walk's
two tablet dumps ran with no `--density`, which selects the legacy aspect rule (aspect above 0.6 is a tablet), a rule real
devices never meet. The rows it dumped are still right for the bars they name, but "wide" and "short" are reached by width
alone only off a device. Measured windowed (section 7.2): 1 280 x 800 with `--density=1.0` booted as a phone.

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
| Quick bar… (customise) | app | `M: Preferences ▸ Quick bar…`; the quick bar's ＋; right-click on any menu row pins it | M | M; MENU ▸ Quick ▸ Customise… **only once a pin or the Assistant chip exists** (`phone_menu.gd::_fill_quick` returns when `QuickBarPhone.entries` is empty, G-16) | `app.open_quick_bar_window` |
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
| Icon | CARTO | `Pal` · K: I · `Ring: NE Icon (4 families)` · `Card: Stamp armed icon here` · `Dock: CARTO ▸ Icons`. **Since `a2cb7e4d`** a press on an icon selects it and a drag moves it (`IconDragMode.MOVE`, `EngineBridge.icon_move`, one undo step); the resize handle still resizes | same, plus a one-finger drag on the **selected** icon moves it (on touch its box wins over the finger-sized handle); a drag on bare map pans (`CartographyWorkspace._touch_grab` → `_icon_touch_grab`, through `ViewportHost.touch_grab_cb`) | same as tablet; a moved icon closes the selection sheet its press opened | `cartography_workspace._arm_ring_icon_family`, `_on_icon_click`, `_on_icon_drag` |
| Label | CARTO | `Pal` · K: L · `Ring: NW Label` · `Card: Add label here…` · `Dock: CARTO ▸ Labels` | same | same | `app.arm_tool("label")` |
| Point of interest (also "PINS" on the phone pill, "Pins" in the right dock, the asset library and the assistant, "POI" as an icon family: P-12) | CARTO | `Pal` · **no ring slot** · pin palette in the right dock; a mouse press on a pin moves it | same, plus **since `a2cb7e4d`** a one-finger drag on any placed pin moves it (`CartographyWorkspace._touch_grab`, `MapOverlay.poi_at`) | sheet palette only; drag as tablet | `cartography_workspace` poi handlers, `pin_palette.gd` |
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
| Style presets (18 looks, each Dark / Light / Pastel), quality tier, map look, contour interval, marker style, Save look, Load look; Painter styles (`render_workspace.gd::_build_npr`) with its Water switches Coastal wave lines and Village map (Opus pass) | `Dock: Style`; `Ring: SW Style`; `Card: Style preset ▸` | same | sheet | `render_workspace._apply_preset`, `_build_look_presets` |
| Relief & light (six groups of dials), Reset to quality tier, Multi-sun lighting (`_build_map_view`; Opus pass) | `Dock: Relief & light`; `Preferences ▸ Lighting rig defaults, Relief exaggeration` | same | sheet | `render_workspace._build_appearance` |
| Colours: elevation ramp (stops, blend, Add stop, reverse), rivers, colour grade, biome colours (15 resets and Reset all biome colours), adjustment stacks (Levels, Curves, Hue/Sat/Light, Gradient map; their actions in 2.17), colour management | `Dock: Colours`; `RD:` ramp stops while CARTO is the domain | same | sheet | `render_workspace._build_ramp`, `_build_biome_colours`, `adjust_panel.gd` |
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
| Domain fan (WORLD · GENERATE, CIVIL, CARTO) | none | none | hold the domain tab, slide to a domain, lift (windowed: switched WORLD to CIVIL, frame `phone_domain_fan_open`) | `phone_domain_fan.gd` |
| Tool fan (the armed tool's 8 compass slots) | none | none | hold the armed-tool pill on the tool strip at least 260 ms and slide up; release on a slot runs it, release on nothing goes sticky. Windowed in WORLD: N Inspect, E Measure, W Region, S Undo, NW Uplift, NE Carve, SE Freehand, SW Paint (frame `phone_tool_fan_open`); a plain tap on the pill raises the sheet to the tool's options | `tool_fan.gd` (`FAN_HOLD_MS`, `ContextBroker.ring_collect`) |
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

### 2.16 Functions the walk's index missed (added by the verifier)

Found by sampling (section 7.3): shell functions with no row above. Most are inside a window the index lists as one row, so they are a scope choice more than an error. The **single-door** ones, reached from no menu, card, ring or index row, are the measure actions (row 1) and Delete conflict (row 3); bookmarks (row 5) have no phone home. Rows are read at their symbols; the measure actions were also seen on screen (section 7.2).

| Function | Domain | Desktop | Tablet | Phone | Handler |
|---|---|---|---|---|---|
| Save measurement, Copy reading, Copy saved as CSV, Plan a journey (from the reading) | global | `RD:` Measure context ▸ ACTIONS group (windowed: all four present, Copy saved as CSV disabled until one is saved) | same | the actions exist in the right dock's tree and are **hidden** on the phone: after two Measure taps the sheet stayed on GENERATE and showed no reading (windowed, section 7.2); a route to them through the selection sheet was not found in the pass (G-15) | `right_dock.gd::_build_measure_actions` (`_on_measure_save`, `_on_measure_copy`, `_on_measure_csv`, `_on_plan_journey`). In no menu, card, ring or index row |
| Layer properties… | CARTO | `RD:` layers list (`_append_layers`); opens CARTO ▸ Layers | same | selection sheet (same panel) | `right_dock.gd::_append_layers` (`select_domain_category("cartography", "Layers")`) |
| Delete conflict | CIVIL | `RD:` Conflict context only. `Story ▸ Conflicts…` lists and selects, it does not delete | same | selection sheet (same panel) | `right_dock.gd` (`bridge.conflict_delete`, whose only caller this is) |
| Open in Factions…, Show settlement, Show landmark | CIVIL | `RD:` Faction context ▸ Open in Factions…; Icon context ▸ Show settlement, Show landmark (they select what the icon stands on) | same | selection sheet | `right_dock.gd::_build_faction`, `_build_icon` |
| Bookmark and unbookmark a subject; open a bookmark | notes | `Window ▸ Context panel ▸ Recent & bookmarks` module tab (a "☆ Bookmark <name>" button in its Bookmarks section) | same (module tab) | **none**: no module tab, no menu row, no card row (`app.toggle_bookmark` has one caller, `context_modules.gd`) | `context_modules.gd` (Recent & bookmarks), `app.toggle_bookmark`, `is_bookmarked` |
| Pop out (each window), Fit screen | chrome | a Pop out button in each pop-out-capable window; `Preferences ▸ Open panels in their own window` makes it the default | disabled with reason (window switch) | absent | `popout_host.gd` |
| Hide colour paint | CARTO | `Dock: CARTO ▸ Colours` toggle | same | sheet | `colour_paint_tool.gd::set_hidden` |
| Convert line art (and its Undo) | assets | Asset library window, sprite families | same | same window | `lineart_refine.gd`, `asset_library_window.gd` |
| Name styles window: Import CSV…, Export template…, Export .csv, Reseed, Use as world default, Clear default, Give to this faction, Give to every faction, Rename all…, Undo rename all | CIVIL | `Records ▸ Name styles…` window only | M | M | `name_styles_window.gd` |
| Vault window: Connect vault…, Disconnect, Attach existing note, Attach, Detach, Show on map, Open to edit, Rename folder, Move folder, Save local copy, Insert updated section into source…, Preview & write Cartalith block…, Remove the Cartalith block…, Re-scan vault | notes | `Records ▸ Markdown vault…` / `Browse & edit a note…` windows and the Note tab | M | M | `vault_window.gd`, `vault_side_panel.gd` |
| Data manager: Run all validators, Export heightmap…, Export channel atlas…, Export NK map…, Change folder…, Unlink, Save as preset, Dry run, Export N tiles | data | `Records ▸ ⧉ Data manager` and its routes | M | M | `data_manager_window.gd` |
| Faction window: Transfer…, Claim cells for this faction, Focus on capital, Run belief model, New religion…, Analyse influence, + Add faction, − Remove last | CIVIL | `Records ▸ Factions…` window | M | M | `faction_roster_window.gd` |
| Place editor: Go to year, Run simulation, Run & overwrite, Focus camera on settlement, Delete place | CIVIL | `Card: Edit`, `Records ▸ Places…`, ✎ in the dock | same | same | `place_editor_window.gd` |
| Journey planner internals: isolate stage, fill down, copy to all land stages, save journey, export table, accept, decline, capture party… | CIVIL | `Story ▸ Journey planner` (window) | planner swaps the main view | planner swaps the main view | `journey_planner_view.gd` |
| Export dialog: Current look, Cancel export | CARTO | `File ▸ Export ▸ …` | same | same | `export_dialog.gd` |
| Layers popover landmark filter: Show all, Hide all, Scale with zoom | CARTO | Layers button popover | same | Layers button; MAP sheet | `landmark_filter_panel.gd` |
| Colour fill: Automatic cap, Land only, Commit fill | CARTO | `Dock: CARTO ▸ Colours` Fill an area | same | sheet | `colour_fill.gd` |
| Assistant settings: Allow knowledge search on a hosted endpoint, Token counter visible, Choose a model… | assistant | `Preferences ▸ Assistant…` | M | M | `llm_settings_window.gd` |
| Quick bar: Remove from quick bar, Move left, Move right, Hide the Assistant chip | app | chip menu; `Preferences ▸ Quick bar…` | same | MENU ▸ Quick ▸ Customise… | `quick_bar.gd`, `quick_bar_window.gd` |
| Stylus options: Pen draws and finger pans, Tilt shapes the brush, Pen link on, Flip slide direction, Low-battery notice | app | `Preferences ▸ Stylus ▸ …` (the pen link rows are touch only) | M | M | `menus.gd::_build_stylus_submenu`, `_build_penlink_submenu` |
| Pin palette: Add or edit pins…, Use this label | CARTO | `RD:` pin palette while the Pins tool is armed | same | sheet | `pin_palette.gd` |
| Welcome card; phone worlds list: Open project .ctl…, + New world | project | welcome card at boot (Continue without a world) | **since `a2639bc8` (Ruling HO, landed during the Opus pass, not walked by it)** the full-screen worlds grid at boot: NEW WORLD, OPEN, IMPORT tiles and the saved worlds (`open_project_dialog.gd`'s tablet composition) | worlds list at boot | `app.open_welcome`, `open_project_dialog.gd`, `phone_project_picker.gd` |
| POI card and the City Viewer marker card | CARTO | a click on a pin or a marker | same | tap | `app.open_poi_card`, `app.open_viewer_marker_card` |
| Open one Context-panel tab in its own window | chrome | a Context-panel tab's menu: open in a window | same (no windows) | absent | `app.open_context_tab_window` (`right_dock.gd`) |
| Open the planner on a given route (route list and crosshair) | CIVIL | `RD:` route context, route crosshair, `Card: Plan journey` | same | same | `app.open_journey_planner_with_route` |

### 2.17 Selection-scoped actions: right-dock contexts, Context-panel modules, tool options (added by the Opus pass)

Ruling IA's second axis is "what the selected item offers". Most of those actions live in the right dock's per-context
builders and in the tool options bars, which sections 2.1 to 2.16 listed as one summary row each. Inventory method: a
scan of `right_dock.gd`, `context_modules.gd` and `tool_bar.gd` for every `DccWidgets.action`, `chip`, `text_button`,
`toggle`, `confirm`, `add_item` and button `.text` with a literal label, grouped by the builder function that draws it
(the scan script is in the Opus evidence folder, section 7.7), then each builder opened. Labels built at run time are
given by what they show. **Phone** means the selection sheet (`phone_show_right_sheet`), which a map tap on a mark
raises; the Measure and Region readings do not raise it (G-15).

| Context (builder) | Actions it offers | Desktop / tablet | Phone | Also reachable from |
|---|---|---|---|---|
| Panel header (`right_dock.gd::_build_context_header`) | ◀ back, ▶ forward, Pin, Ask about this, Pin to it (banner), Follow (banner) | right dock | ◀ ▶ in the sheet; Pin and Follow do nothing (X-16) | `Edit ▸ Previous / Next selection`; `Window ▸ Context panel ▸ Pin / Follow` |
| Tab strip (`_open_tab_menu`, `refresh_note`) | per tab: Move left, Move right, Open in a window, Remove; `+` adds a module; Note tab: Pop out | right dock (windows desktop only) | none (no tabs) | `Window ▸ Context panel ▸ <module>` |
| Settlement (`_build_settlement`, `_settlement_sphere_rows`) | Edit / Done editing (inline); Economy (opens World data tables at Economy), Politics (selects its faction), Logistics (opens the Journey planner); Make this sphere a faction | right dock | sheet | `Card: Edit`, place editor |
| Conflict (`_build_conflict`) | Ongoing (toggle), **Delete conflict** (single door, G-14) | right dock | sheet | `Story ▸ Conflicts…` selects only |
| Icon (`_build_icon`) | Show settlement, Show landmark | right dock | sheet | -- |
| Faction (`_build_faction`) | Open in Factions… | right dock | sheet | `Records ▸ Factions…` |
| Measure (`_build_measure_actions`, `_build_saved_measurements`) | Save measurement, Copy reading, Copy saved as CSV, Plan a journey; saved list: Clear all | right dock | sheet, reached only through `MENU ▸ Window ▸ Context panel ▸ Inspect` (G-15) | -- |
| Region (`_build_region`) | Send to Data ▸ Export (stale name, T-7) | right dock | sheet, same route as Measure | `File ▸ Export ▸ Maps` |
| History (`_history_discard`, `_confirm_revert`) | ✕ discard the undone steps; revert to a state (with confirm) | right dock (`Edit ▸ Undo history…`) | sheet | `Edit ▸ Undo history…` |
| Sculpt draft (`_build_sculpt`, `_build_selected_stamp`) | Undo, Redo, Commit to map, Discard draft; per stamp: select, Deselect, Show, Move up, Move down, Delete | right dock while Sculpt is armed | sheet | options bar Commit / Discard; `Card:` sculpt rows |
| Paint and rock paint (`_build_paint`, `_build_rock_paint`, `_paint_legend_row`) | Commit, Discard draft; legend rows arm a class | right dock while Paint is armed | sheet | options bar |
| Ramp stops, CARTO with nothing selected (`_build_stops`, `_build_selected_stop`) | + add, reverse, Compare (dead, X-6), select a stop, Delete stop | right dock (P-11) | sheet | `Dock: CARTO ▸ Colours` |
| Labels and annotations (`_build_anno`, `_build_anno_selected`) | Clear all; ✕ delete label | right dock | sheet | `Dock: CARTO ▸ Labels ▸ Clear all labels`; `Edit ▸ Delete` |
| Layers list (`_append_layers`) | Layer properties… (opens CARTO ▸ Layers) | right dock | sheet | Layers popover |
| Pins palette (`_build_pins`, `pin_palette.gd`) | choose a kind, Add or edit pins…, Use this label, Cancel (keep the current kind) | right dock while Pins is armed | sheet | -- |
| Module: Faith (`context_modules.gd::build_faith`) | Select culture: <name> | module tab | none (no modules, G-5) | `Card: Select culture` (P-8) |
| Module: City layout (`build_city`) | City viewer… | module tab | none | `Card: Open in city viewer…` |
| Module: Routes and journeys (`build_routes`) | Plan a journey from here | module tab | not on the phone's sheet as far as found: `tools/touch_grab_drive.gd` (`a2cb7e4d`) found no visible `ModulePlanFromHere` on the phone and built the module into a box to press it | `Card: Plan journey from here` |
| Module: Recent and bookmarks (`context_modules.gd`) | ☆ Bookmark / unbookmark, open a recent or bookmarked subject | module tab | **none** (G-13) | -- |
| Module links (`_subject_link`) | open the linked subject | module tabs | none | -- |
| Tool options bar (`tool_bar.gd`) | Sculpt: Commit, Discard; Paint and rock paint: Land only, Commit, Discard, Spacing; Way: Smooth; Symmetry: Press the map…, Reset centre; Measure: Clear (and the "3 canvas options unbuilt" label, X-8); per-tool Pressure controls | one band above the map | inside the domain sheet and as chips on the tool strip (`tool_strip.gd`) | `Card:` tool rows (2.10) |
| Cross-section strip (`section_strip.gd`) | close | under the map while Measure is in Cross-section | same | -- |
| Colour adjustment stacks (`adjust_panel.gd`) | + add a layer, Reset layer, Up, Down, Delete; Curves: Add point, Remove point | `Dock: CARTO ▸ Colours` | sheet | -- |
| Colour paint and fill (`colour_paint_tool.gd`, `colour_fill.gd`) | Paint on the map, Land only, Undo, Redo, Hide colour paint, Clear colour paint; per layer: show, lock, ▲ ▼, rename, delete; Fill an area, Automatic cap, Land only, Commit fill, Discard | `Dock: CARTO ▸ Colours` | sheet | -- |

### 2.18 Window internals, per window (added by the Opus pass)

Every user action inside each window the index lists as one row. Same scan as 2.17 over the 27 `*_window.gd` and
`*_dialog.gd` files plus the panels they host; a row of a data list (a settlement, a faction, a note) counts once as
"open the row". Rows already given in 2.16 are not repeated. These are destinations, not homes: Ruling IA moves where
a window is opened from, not (unless it says so) what is inside it.

| Window (file) | Opened from | User actions inside |
|---|---|---|
| Asset library (`asset_library_window.gd`) | `Assets ▸ ⧉ Asset library`, `Records ▸ Import ▸ Assets`, `File ▸ Export ▸ Assets` | Sort (slot order, name); ★ Favourites and the other pinned rows; family: Delete…; slot: Tag…, Collect…, Rename…, Duplicate, Delete, Add pin…; Select (multi); ☆ favourite; Apply name and colour; Validate; Make seamless (a texture's inspector); Apply to map; Export pack .zip; Convert line art and its Undo (2.16); sprite slicer: Reset view, Slice, Slice N cells, Slice this cell; phone drop strip `+ <family>`; Close |
| Folder and file picker (`browse_dialog.gd`) | every import, export and storage chooser | ⌂ Home, pick, Cancel |
| City viewer (`city_viewer_window.gd`) | `Card: Open in city viewer…`, City layout module, place editor | Map look, Ink plan, Fit, + / − zoom; Freeze this town, Re-lay with current rules; banner Re-lay / Keep; preview Show before / Apply / Cancel; town picker; New variant, Original |
| Conflicts (`conflicts_window.gd`) | `Story ▸ Conflicts…` | select a conflict (opens it in the right dock); Draw a conflict |
| Context window (`context_window.gd`, desktop) | `Edit ▸ Previous / Next context window` | FOLLOW, ‹ BACK, FORWARD ›, "Follow the selection?" |
| Context module window (`context_module_window.gd`) | a tab's "Open in a window" (desktop) | the module's own actions (2.17) |
| Data manager (`data_manager_window.gd`) | `Records ▸ ⧉ Data manager` and its routes | per route: Import heightmap…, Import GeoJSON…, Open project…, Import asset pack .zip…, Assets from a folder…, Export pack .zip…, Run; validation: Run all validators, Locate (dead, X-5); world-data export: Browse…, Export channel atlas…, Export NK map…, Export heightmap…; tiles: Choose…, Save as preset, Dry run, Export N tiles; vault: Re-scan vault, Change folder…, Unlink; Close |
| Diagnostic report review (`diagnostic_review_dialog.gd`) | `Help ▸ Save diagnostic report…` | Include the seed and generation parameters, Include the project file path, save, cancel |
| Export (`export_dialog.gd`) | `File ▸ Export ▸ …` | layers, size, format, region, Current look, Choose…, Export, Cancel export, Replace file? |
| Factions (`faction_roster_window.gd`) | `Records ▸ Factions…`, `Story ▸ Faction history…`, dock, rail, card | + Add faction, − Remove last; colour Reset; Run belief model; New religion…, Edit, Delete, Create religion, Cancel; Capital ›, Claim cells for this faction, Focus on capital; Analyse influence; Transfer… (per settlement); pointers Trade flows →, Full breakdown → Military, Linked notes…, How heavily it paints → Feature style; garrison and conflict rows open their subject |
| Generation info (`gen_info_dialog.gd`) | `Help ▸ Generation info…` | Copy to clipboard |
| Generation rules (`generation_rules_window.gd`) | place editor "Generation rules… ↗" only (P-3) | the rules, preset Reset, Close |
| Landmark types (`landmark_types_window.gd`) | `Assets ▸ Landmark types…` | Open <family> in the dock; Landmark icons…, Landmark label style… |
| Assistant (`llm_assistant_window.gd`) | `Story ▸ Ask the assistant…`, Ask tab, quick-bar chip | Settings…, New, Open in a window, Paint region (with Undo stroke, `llm_region.gd`), Use the box, Clear region, View what is sent, View facts, Refresh, Reload, Reset, Stop, Send, Save to note; save card Save with the world / Not now; proposals Dismiss, Apply N actions, Apply N view changes |
| Assistant settings (`llm_settings_window.gd`) | `Preferences ▸ Assistant…` | Turn on Assistant enabled, Refresh, Use for this run, Forget, Save key, Forget key, Review consent…, Withdraw all consent; profiles New…, Duplicate, Rename…, Delete…, Make default, Reset; Choose a model…, Type a name… (and the 2.16 rows) |
| Name styles (`name_styles_window.gd`) | `Records ▸ Name styles…` | 2.16's rows plus Duplicate, Delete |
| New world (`new_world_dialog.gd`) | `File ▸ New world…`, short bar `World ▸ Seed & size…`, welcome card, phone worlds list | seed, dice, LOCK, extent, size, plates − / +, resolution, archetype; switches Imperial-seat tier, Biome carrying-capacity residual, Village seeding, Auto-populate the world, Lake water balance, Fixed settlement counts; Cancel, Generate world (phone CANCEL, CREATE WORLD; Large world confirm) |
| Open project (`open_project_dialog.gd`) | `File ▸ Open project…`, welcome | open a world tile, New world…, Open project .ctl…, Import a heightmap…, Continue without a world, Open selected, Cancel |
| Place editor (`place_editor_window.gd`) | `Card: Edit`, `Records ▸ Places…`, ✎ in the dock | year chips, Add year, Go to year, Remove, Run simulation, Run & overwrite, Add event; ⟳ (re-roll the name); traits; Linked notes…; backlinks; Generation rules… ↗; Focus camera on settlement, Open in City Viewer, Delete place |
| Journey planner (`planner_window.gd` hosting `journey_planner_view.gd`) | `Story ▸ Journey planner` etc. | 2.16's row |
| Quick bar (`quick_bar_window.gd`) | `Preferences ▸ Quick bar…`, the bar's ＋, phone `MENU ▸ Quick ▸ Customise…` (once a pin exists, G-16) | ＋ Add to bar, ▲ Up, ▼ Down, ✕ Remove, Reset to empty, Export layout…, Import layout…, ＋ Replace the slot, Put every built-in back, per-pin domains |
| Saved journeys (`saved_journeys_window.gd`) | `Story ▸ Saved journeys…` | open a journey, Open the Journey planner |
| Settlement types (`settlement_types_window.gd`) | CIVIL dock Factions only (P-4) | + New type, Duplicate, Delete, trait chips, the Factions ▸ Identity pointer |
| Keyboard shortcuts (`shortcuts_dialog.gd`) | `Preferences ▸ Keyboard shortcuts…` (rebind), `Help ▸ Keyboard reference…` (read-only) | capture a key, per-row reset, Restore all to defaults |
| Travel library (`travel_library_window.gd`) | `Story ▸ Travel library…`, CIVIL dock | ‹ Entries, Close, Reset tab to stock…; rail: + new blank definition, ⧉ duplicate, ⇪ import definitions .csv…, ✕ delete; save definition, duplicate, revert |
| Vault (`vault_window.gd`, `vault_side_panel.gd`) | `Records ▸ Markdown vault…`, `Browse & edit a note…`, Note tab, scoped dock buttons | 2.16's rows plus Change vault…, Search, Build the content index, Create <kind>, Unlink, Attach an existing note…, Attach to <subject>, Open place editor, Reload source, Compare…, Rename…, ⧉ split / ✎ write, Panel, Centre on map, Open, Fill the note's own fields…, Don't ask again, Find settlements, Connect a vault folder…, Show N more, New from template…, Attach existing…, Refresh index, Rebuild |
| World data tables (`world_data_window.gd`) | `Records ▸ World data tables…`, WORLD dock, RD buttons | table tabs and rows only (no literal buttons) |

## 3. Findings

**Verifier verdict column** (added 2026-11-29): CONFIRMED means the finding was re-opened at its symbol (or seen in a dump or a windowed run) and holds as written; PARTLY says what held and what did not; WRONG says why; ADDED marks a row the verifier appended. The doubles' "deliberate" verdicts were checked only as far as the cited comment or ruling reads that way.

Verdict key for doubles: **deliberate** (a ruling or the code's own comment says so; cited), **unclear** (no ruling found,
the design may still be right), **accidental** (reads as drift).

### 3.1 Doubles (same function, several homes)

| # | Function | Homes | Verdict | Suggested fix | Verifier verdict |
|---|---|---|---|---|---|
| D-1 | Generate world | `File ▸ Generate world` (Ctrl+R) · short tablet `World ▸ Generate world` · WORLD dock button · phone sheet · EXTRAS alias "Run pipeline" | deliberate: Ruling DY ("File, after New world…"), `menus.gd::_build_generate_world_row` ("one row per command per bar") | none | CONFIRMED: File and short-bar World rows in the dumps; `menus.gd::_build_generate_world_row` exists; the dock button is `world_workspace._on_generate_pressed` |
| D-2 | New World dialog | `File ▸ New world…` · short tablet `World ▸ Seed & size…` · welcome screen | deliberate: `menus.gd::_world` comment ("Two labels reaching the same dialog is an established shape") | none | CONFIRMED: `menus.gd::_world` comment "Two labels reaching the same dialog is an established shape" read |
| D-3 | Storage locations | `File ▸ Change locations…` and `Preferences ▸ Storage locations…`, one dialog, two titles | deliberate: `DCC_SHELL_SPEC.md` §2.5 line 350 ("Same modal as File") | in the IA design pick one title or keep one row as a pointer | CONFIRMED: both rows in the dump (ids 17 and 56), `DCC_SHELL_SPEC.md` line 350 reads "Same modal as File"; windowed: both open the same dialog **Opus: held** (`menus.gd`: `ID_STORAGE` 17 in `_on_file` and `ID_PREF_STORAGE` 56 in `_on_preferences` both call `_host.open_storage_locations()`). |
| D-4 | Timeline | `Story ▸ Timeline` · Records signpost · CIVIL dock Timeline · phone STORY ▸ TIME · **and `Window ▸ Timeline`, which is a different act** (shows the strip) · the strip | signpost deliberate (PC-9 finding M3); the shared word is unclear | name the window toggle "Timeline strip" | CONFIRMED: `Window ▸ Timeline` is a region check (id 62), `Story ▸ Timeline` opens the timeline (windowed) |
| D-5 | Journey planner | `Story ▸ Journey planner` · K: Shift+J · rail node · CIVIL dock Travel button · card "Plan journey from here" · phone STORY ▸ JOURNEYS and the CIVIL sheet row | deliberate: SM-2 / Ruling CK ("an additional entry point"), 2026-09-05 move. Shift+J is not rebindable and not in any menu column (`shortcuts_dialog.gd::UNLISTED`) | give the key a menu accelerator | CONFIRMED: `shortcuts_dialog.gd::UNLISTED` lists Shift+J; `app.gd::_unhandled_key_input` handles it **Opus: held** (`shortcuts_dialog.gd` lists "Shift+J" among the unlisted keys; `app.gd::_unhandled_key_input` tests `KEY_J` with Shift). |
| D-6 | Travel library | `Story ▸ Travel library…` (Shift+L) · CIVIL dock button with the key hard-coded in its label "(⇧L)" | unclear | drop the hard-coded key text or read it from the live accelerator | CONFIRMED: `infrastructure_workspace.gd` button text is the literal "Travel library… (⇧L)" **Opus: held** (`infrastructure_workspace.gd`: `DccWidgets.action(lib, "Travel library… (⇧L)", …)`). |
| D-7 | Faction window | `Records ▸ Factions…` · `Story ▸ Faction history…` (history tab) · CIVIL dock "Open factions…" · rail node · faction rows in the dock · card "Open <faction>…" | deliberate (FH-1, PC-9 W6: one opener, `menus._open_factions`) | none | CONFIRMED: menu homes in the dumps; the card and rail rows read at their providers |
| D-8 | Markdown vault | `Records ▸ Markdown vault…` · CIVIL dock Settlements button · scoped buttons on province, continent and culture rows · card Note… · RD Note tab · `Story ▸ Note for the selection` | deliberate (SM-1, PC-5) | none | CONFIRMED: menu homes in the dumps |
| D-9 | Assistant | `Story ▸ Ask the assistant…` (Ctrl+J) · `Window ▸ Context panel ▸ Ask` (Ctrl+3) · card "Ask about this" · quick-bar chip · settings at `Preferences ▸ Assistant…` | deliberate (Rulings DY, EH item 3) | none | CONFIRMED: menu homes in the dumps |
| D-10 | "Context panel" | two rows with this exact title in `Window`: the region check (id 61) and the submenu (id 2) | unclear (Ruling DY renamed the region toggle; no ruling on the clash) | rename the toggle "Show Context panel" | CONFIRMED: dump rows id 61 (check) and id 2 (submenu), both titled "Context panel"; windowed on the phone MENU: two rows with that title **Opus: held, and wider**: one constant, `menus.gd::CONTEXT_PANEL_LABEL`, titles the submenu, and `_region_label()` gives the id-61 check the same words; a third row with that title appears in `Window ▸ Open windows` while the panel is shown (`_refresh_open_windows`), which raises it. |
| D-11 | Layer visibility | Layers popover · CARTO dock Layers · RD layers list · phone MAP "Visible layers" | deliberate for the popover (`layers_popover.gd` header, CA-09: shares one field); the RD list is unclear | keep one editor per surface class | CONFIRMED: read at `layers_popover.gd` and the CARTO dock |
| D-12 | View field (data overlay) | popover · `Ring: SE View` · `Card: View field ▸` · keys 1 to 8 · phone MAP "View field" · CARTO dock "Data overlays…" · WORLD dock "Show productivity / fauna" | deliberate (ring and card are second presentations, `MAP_CONTEXT_SCOPE.md` §5.2) | none | CONFIRMED: read at the ring and card providers |
| D-13 | Undo / redo | `Edit` rows · ↶ ↷ squares · Ctrl+Z / Ctrl+Y · `Ring: S` · phone undo chip · pen double-tap · tablet ☰ top level | deliberate | none | CONFIRMED: menu and square homes in the dumps |
| D-14 | Theme | `Preferences ▸ Theme` · the ◐ square in the desktop and tablet menu bar · short tablet ☰ ▸ Toggle theme **and** ☰ ▸ Preferences ▸ Theme · phone ⋮ ▸ Theme · EXTRAS pointer. Three of the four homes flip dark and light; only the menu row can pick Follow system | deliberate (DS-03, phone canvas, the ◐ square's own tooltip; `_build_theme_submenu` header) | none | CONFIRMED: Theme row, the ◐ square and the short bar's ☰ ▸ Toggle theme all present |
| D-15 | Measure | `Pal`/M · `Ring: E` · `Card: Measure from here` · mode chips (SCULPT · PAINT · MEASURE) in the options bar · phone MAP grid | deliberate (second presentations) | none | CONFIRMED: read at `global_tools.gd` |
| D-16 | Save, Close | File rows · phone ⋮ ▸ Save project, Close world | deliberate (phone canvas `hMenu`) | none | CONFIRMED: phone ⋮ popover rows read at `dcc_shell.gd::_build_phone_overflow` |
| D-17 | Export data | `File ▸ Export ▸ GIS / GeoJSON` · WORLD dock "Export GeoJSON…" · RD Region "Send to Data ▸ Export" · Data manager routes | deliberate routes (SM-3), unclear for the WORLD dock button | one home plus pointers | CONFIRMED: read at the dock and the data manager routes |
| D-18 | Import | `Records ▸ Import ▸ Heightmaps` and WORLD dock "Load heightmap…" (opens that route); `Records ▸ Import ▸ World Data` and `File ▸ Open project…` ("same loader") | deliberate, stated in the route text | none | CONFIRMED: read at the route text |
| D-19 | World data tables | `Records ▸ World data tables…` · WORLD dock World data · RD buttons | deliberate (reference's own buttons) | none | CONFIRMED: menu row and dock button read |
| D-20 | Marker style | `Assets ▸ Marker style` and CARTO dock Style, one stored value | unclear: `menus.gd` says F31 moved the Preferences copy to CARTO ▸ Style and left the Assets one | keep the CARTO one; drop or point the Assets one | CONFIRMED: dump rows `Assets ▸ Marker style` (ids 627-637); `menus.gd` comment names F31 |
| D-21 | Lighting and relief | `Preferences ▸ Lighting rig defaults`, `Relief exaggeration` (defaults for the next Generate) and CARTO dock Relief & light (live look) | unclear: related, different state | label the Preferences rows "…for new worlds" | CONFIRMED: dump rows read |
| D-22 | 3D height | `Preferences ▸ 3D height` · 3D card · phone MAP slider | deliberate (one state, `View3D.set_height`) | none | CONFIRMED: dump row `Preferences ▸ 3D height` (id 13) |
| D-23 | Landmark types | `Assets ▸ Landmark types…` and CIVIL dock Landmarks | deliberate (Ruling EH item 2) | none | CONFIRMED: dump row `Assets ▸ Landmark types…` (id 503) |
| D-24 | Quick bar editing | `Preferences ▸ Quick bar…` · ＋ chip · row right-click · phone MENU ▸ Quick ▸ Customise… | deliberate (CQ-3, CQ-6) | none | CONFIRMED: read at `quick_bar.gd` and the Preferences row (id 902) |
| D-25 | Stylus pressure | `Preferences ▸ Stylus ▸ Pressure controls` and each brush's own options row | deliberate (the tooltip says so) | none | CONFIRMED: dump shows the `Pressure controls` band under Stylus |
| D-26 | Keyboard | `Help ▸ Keyboard reference…` (read-only) and `Preferences ▸ Keyboard shortcuts…` (rebind) | deliberate (PC-9) | none | CONFIRMED: both rows in the dump |
| D-27 | "Clear" of derived data | `Preferences ▸ Clear caches…` · `Atlas cache ▸ Clear atlas cache now…` · WORLD dock "Clear this world's atlas" · `Undo history ▸ Clear undo history now` | unclear: four scopes, near-identical wording | one Memory group, scope in the label | CONFIRMED: all four rows in the dump (ids 59, 149, 22, and the WORLD dock button `Clear this world's atlas`) |
| D-28 | Selection history | `Edit ▸ Previous / Next selection` · RD ◀ ▶ · Recent & bookmarks module | deliberate (PC-1, PC-4) | none | CONFIRMED: dump rows and the module |
| D-29 | Domain switch | rail · `Window ▸ Workspace` · phone domain tab and fan · card "…in CIVIL ›" | deliberate | none | CONFIRMED: read at `DccShell` rail and the phone tabs |
| D-30 | Opening the card and ring | RMB · Q · Shift+F10 · Menu key · `Edit ▸ Context card`, `Cartwheel at the pointer` · touch-hold | deliberate (PC-9 M8) | none | CONFIRMED: windowed on desktop: RMB opened the card, Q opened the ring, `Edit ▸ Context card` opened the card |

### 3.2 Misplacements (home contradicts the function's domain or a ruling)

| # | Function and home | Why it is misplaced | Symbol | Suggested fix | Verifier verdict |
|---|---|---|---|---|---|
| P-1 | `Preferences` holds actions: Clear caches…, Rescan devices…, Try the GPU again, Refine detail / viewshed for the current view, Export / Import / Clear atlas, Enter / Leave deep detail now, Stylus tester…, Reset to default settings… | a preference is a stored choice; these are verbs. Ruling U (2026-09-21) put Refine detail there, the rest has no ruling | `menus.gd::_build_atlas_cache_menu`, `_build_tiled_lod_menu`, `_preferences` | Ruling IA: verbs go to the domain they act on, settings stay | CONFIRMED: every named row is under `Preferences` in the dump (Clear caches…, Try the GPU again, Atlas cache ▸ Refine/Export/Import/Clear, Tiled LOD ▸ Enter/Leave deep detail, Stylus ▸ tester, Reset to default settings…) |
| P-2 | `Assets ▸ Marker style` | a map display style, not an asset; CARTO ▸ Style holds the same value | `menus.gd::_build_marker_style_menu` | see D-20 | CONFIRMED: dump `Assets ▸ Marker style`; `menus.gd` header says F31 moved the Preferences copy |
| P-3 | Generation rules window opens only from the **place editor** (`place_editor_window.gd::_build_layout`, "Generation rules… ↗") although it is world-level (`generation_rules_window.gd` header: "World-level … not per-faction"); no menu row, no command-index row, no dock entry | a world setting behind a per-place editor | `place_editor_window.gd::_build_layout` | Records or CIVIL ▸ Settlements, with a command-index row | CONFIRMED: only caller of `generation_rules_window.open()` is `place_editor_window.gd` ("Generation rules… ↗"); no menu, index or dock entry (grep of the shell) **Opus: held** (the one caller of `generation_rules_window.open()` is `place_editor_window.gd::_build_layout`). |
| P-4 | Settlement types… only in the CIVIL **Factions** dock category | the window edits settlement bundles | `civilization_workspace.gd::_fill_factions`, `settlement_types_window.gd` | CIVIL ▸ Settlements; add a command-index row | CONFIRMED: only caller of `open_settlement_types()` is `civilization_workspace.gd::_fill_factions` **Opus: held** (the one caller of `app.open_settlement_types()` is `civilization_workspace.gd`'s Factions category). |
| P-5 | `Edit ▸ Reset generation parameters` and `Reset one stage` | WORLD functions under Edit on the desktop, under World on the short tablet bar: the home depends on the form | `menus.gd::_build_reset_generation`, `_world` | one home, with WORLD as the domain | CONFIRMED: desktop dump has the rows under Edit, the short-tablet dump has them under World |
| P-6 | `Edit ▸ Find on map…` | it is the application's command and entity search (`.` scope, `n` notes, `f`, `s`, `r`…), named for its smallest job | `dcc_shell.gd::SEARCH_SCOPES` | rename to "Search…" and move to a top-level key | CONFIRMED: `dcc_shell.gd::SEARCH_SCOPES` has eight scopes including notes and commands |
| P-7 | `Window` carries map-view items (3D view, 3D capability, Diagnostics overlay) and there is no View menu; the command index files "Zoom to fit" and "Point sample" under a group "View" that no menu has | the retired View menu left no home | `menus.gd::_window`, `command_index.gd::EXTRAS` | a View home for 3D, fit, layers | CONFIRMED: `command_index.gd::EXTRAS` files "Zoom to fit" and "Point sample" under group "View"; no View menu in any dump |
| P-8 | `Card: Select culture: <name>` sits in the INFO band | it changes the selection, not a reading | `civilization_workspace.gd::context_actions` (`civ.select_culture`) | OBJECT band | CONFIRMED: `civilization_workspace.gd::context_actions` builds `civ.select_culture` with `"section": "info"` and its callable is `app.select("culture", …)`; whether that belongs in OBJECT is a judgement |
| P-9 | `Records ▸ Check frozen towns…`, `Re-lay all frozen towns…` | town-layout maintenance (CIVIL / CARTO work) under the data menu's TECHNICAL band | `menus.gd::_data` | review under Ruling IA | CONFIRMED: dump rows under Records |
| P-10 | `Story ▸ Draw a conflict` is the only tool with a menu row; every other tool has none, and Conflict has no ring slot | inconsistent: a tool reachable by menu in one case only | `menus.gd::_story` | tool rows are generated from the registry or none are | CONFIRMED: `Story ▸ Draw a conflict` is the only tool row in any menu (dump); Conflict has no ring slot (`civilization_workspace.ring_slots`) **Opus: held** (`menus.gd::_story`: `_live(p, "Draw a conflict", ID_STORY_DRAW_CONFLICT)` is the only tool row; `civilization_workspace.gd::ring_slots` fills NW Settle, NE Territory, SE Way, SW Route). |
| P-11 | CARTO right dock shows the ramp stops and the layer list with nothing selected, duplicating the CARTO dock | the Context panel is meant to follow the selection (Ruling DY) | `right_dock.gd` ramp and layers builders | leave to the dock, keep the panel for the selection | CONFIRMED: right dock builds the ramp stops (`right_dock.gd::_build_stops`) with nothing selected; judgement stands |
| P-12 | Three names for one tool: palette and command index "Point of interest", options bar and assistant "Pins", icon family "POI" | naming drift | `cartography_workspace.gd` tool registration, `llm` `TOOL_REVIEW` | one name | PARTLY: palette label "Point of interest" (`cartography_workspace.gd`), the assistant text says "Arm Pins" (`actions.rs`), the code says "Pins tool"; the options bar label itself was not found as "Pins" **Opus: CONFIRMED, wider than written** (re-judged from PARTLY). Five names: palette and command index "Point of interest" (`cartography_workspace.gd` tool entry), the phone tool pill "PINS" (`tool_fan.gd::pill_label`, whose comment calls it "the palette's own name", which it is not), the right dock's "Pins" section (`right_dock.gd::_build_pins`) beside its "Point of interest" context title, the asset family "Pins" (`asset_library_window.gd`) and icon family label "POI" (`cartography_workspace.gd`), the Marker style rows "Pins", "Pins: icons", "Pins: painted", and the assistant's "Pins tool" (`actions.rs`). The desktop options bar has no "Pins" string (`tool_bar.gd`): the walk's "options bar" is the phone pill. |

### 3.3 Dead entries (do nothing, are unreachable, or call nothing)

"Disabled with a reason" rows are listed because they are visible controls that cannot act; whether to keep them is the
design's call.

| # | Entry | Evidence | Symbol | Verifier verdict |
|---|---|---|---|---|
| X-1 | `File ▸ Export ▸ Print sheet (PDF)…`, `VTT battle map (grid + walls)…` | unconditional `_todo`; no writer exists | `menus.gd::_build_file_export` | CONFIRMED: `_todo` calls read; windowed row read shows both disabled |
| X-2 | `Preferences ▸ Anti-aliasing · anisotropy`, `3D viewport defaults` | unconditional `_todo` (verifier: the tooltips say truthfully what is and is not wired; 3D height is wired, detail, light and flatten are not) | `menus.gd::_preferences` | PARTLY: both rows are unconditional `_todo`; the claim that the 3D viewport defaults tooltip "describes behaviour that does not exist" is wrong, it states what is and is not wired (3D height is wired, detail and light are not). Its text does name `Preferences ▸ Graphics ▸ 3D height`, which is valid (GRAPHICS is a band) **Opus: PARTLY upheld.** Both rows are `_todo` (`menus.gd::_preferences`). The 3D viewport defaults tooltip is accurate: `view3d.gd::VERTICAL_EXAGGERATION_DEFAULT` is 1.0 and `View3D.set_height` writes `DccSettings.set_view3d_exaggeration`. (The "Heights at 4.00×" the Sonnet pass's 3D card printed is a stored `view3d/exag`, clamped 1 to 4, from that scratch run, not the default; not traced.) |
| X-3 | `Multi-GPU mode ▸ Split tiles`, `Alternate frames`; `Fallback ▸ Reduce working res` | disabled radios, "Not built" | `menus.gd::_build_gpu_mode_menu`, `_build_gpu_fallback_menu` | CONFIRMED: `set_item_disabled` on all three radios (`menus.gd::_build_gpu_mode_menu`, `_build_gpu_fallback_menu`) |
| X-4 | Six route rows: `Import ▸ Maps`, `Sources ▸ External / Connected / Registry`, `Validation ▸ Check Data`, `Repair / Normalize` | `kind: "gap"`; the pane shows the reason and a disabled "Run" chip | `data_manager_window.gd::ROUTES`, route pane footer | CONFIRMED: `data_manager_window.gd::ROUTES` has exactly six `"kind": "gap"` entries |
| X-5 | Data manager validation "Locate" button on every row | `func(): pass`, always disabled | `data_manager_window.gd::_checks_locate` | CONFIRMED: `_checks_locate` is `func(): pass` and disabled **Opus: held** (`data_manager_window.gd::_checks_locate`: `DccWidgets.chip(row, "Locate", func(): pass, …)`, `disabled = true`). |
| X-6 | CARTO right dock ▸ ACTIONS ▸ **Compare** | handler is `func(): pass`, `disabled = true` ("§1.9's own (mock)") | `right_dock.gd::_build_stops` (`compare_btn`) | CONFIRMED: `right_dock.gd::_build_stops` builds Compare with `func(): pass` and `disabled = true` **Opus: held** (`right_dock.gd::_build_stops`: `compare_btn` with `func(): pass`, `disabled = true`). |
| X-7 | Timeline strip: the six layer toggles (Climate, Population, Economy, Politics, Infrastructure, Warfare) | record the choice; "no layer renders yet" (the strip prints that note) | `dcc_shell.gd::TL_LAYERS`, `TL_LAYER_NOTE` | CONFIRMED: `dcc_shell.gd::TL_LAYER_NOTE` reads "they record which layer you want; no layer renders yet" |
| X-8 | Measure options bar, Distance and Bearing: "— 3 canvas options unbuilt" | a label for three absent options | `tool_bar.gd::_build_measure_options` (the `_bar_hint` call) | CONFIRMED: `tool_bar.gd::_build_measure_options` prints "— 3 canvas options unbuilt" |
| X-9 | `Preferences ▸ Brush edge sliders (tablet)` **on the phone** | built for every touch form; `edge_sliders.gd` header says never on the phone | `menus.gd::_preferences` (the `is_touch` branch) | CONFIRMED: `menus.gd::_preferences` builds it under `DccTheme.is_touch()` (phone included); `edge_sliders.gd` header says tablet only **Opus: held** (`menus.gd::_preferences` builds the row under `DccTheme.is_touch()`). |
| X-10 | `Help ▸ Documentation` | disabled with a reason in every exported build and on Android; works only from the project folder | `menus.gd::_help`, `_docs_dir` | PARTLY: the row is disabled with its reason whenever `_docs_dir()` finds no README.md two or one level above `res://`; windowed under a scratch project outside the repository it was disabled. "Every exported build" is a little strong: `_docs_dir`'s own comment says an exported build run from inside the repository has the documents; it is by design, not a fault **Opus: PARTLY upheld.** `menus.gd::_docs_dir` looks for `README.md` one and two levels above `globalize_path("res://")`; on Android there is no such folder, so the row is always disabled there, and a Windows export has the documents only when it is run from inside the repository. "Every exported build" is too strong; the row is disabled with its reason, by design. |
| X-11 | Command-index pointers that never run: **Zoom to fit** (no desktop control exists, G-1), Point sample, Theme, Landmark icons, Landmark label style, Records (was World), and the four aliases Import image, Notes for this place, Right dock, Run pipeline | `search_block` returns "This row points to where the command lives; it does not run." | `command_index.gd::EXTRAS`, `search_block` | CONFIRMED: ten `kind=action` rows in the dump; `command_index.gd::search_block` returns the "does not run" text; windowed on desktop: `. zoom to fit` lists "ZOOM TO FIT, View menu" (1 of 504 commands) and pressing it left the zoom at 1.6349 (section 7.2) |
| X-12 | Retired and unused ids: `ID_PREF_QUALITY` 53 (no row), `ID_WORLD_TIMELINE` 722 (no row, still named in the assistant's `DESC_ONLY` as `menu:world_timeline`), `ID_IMPORT_IMAGE` 32 (retired). **Id collision:** `ID_DESELECT` and `ID_LOD_EXPORT_ATLAS` are both 82 (separate popups, so no clash in dispatch; both dump rows carry `pin=menu:82` and only Deselect is pinnable, because `Atlas cache ▸ Export atlas…` is never pinnable (`CommandIndex.UNSAFE_OPEN_HANDLERS`), so `_disambiguate_pin_keys` never fires: a latent collision, not a resolved one) | `menus.gd` constants | `llm_actions.gd::pick_name` already works around it | PARTLY: ids 53, 722 and 32 and the shared value 82 are confirmed (184 `ID_*` constants, exactly one duplicate value). The mechanism is wrong: `_disambiguate_pin_keys` does not engage, because `Atlas cache ▸ Export atlas…` is never pinnable (`UNSAFE_OPEN_HANDLERS` holds `_refresh_atlas_cache_menu`), so both dump rows keep `pin=menu:82` and only Deselect can be pinned. The collision is latent, not resolved **Opus: CONFIRMED as corrected, and the collision family is wider: see X-18** (a row added without an id takes its index as its id; one pinnable command already resolves to the wrong row). |
| X-13 | Assistant tool list disagrees with the shell's: the static scan (`data/action_static_sources.json`, `tools`) finds `journey` (an `arm_tool("journey")` literal; no palette cell or registry entry) and misses `territory_lasso` (armed through a variable); `TOOL_REVIEW` follows the scan | read, not run | `cartalith-llm/data/action_static_sources.json`, `actions.rs::TOOL_REVIEW`, `app.gd::_domain_tools` | CONFIRMED: `data/action_static_sources.json` `tools` holds `journey` and not `territory_lasso` |
| X-14 | Windows that say what is not built: faction emblem, diplomacy and treaties, hand-written political entries (`faction_roster_window.gd`, "Not built" section), the place editor's list of absent fields | stated gaps drawn as content | `faction_roster_window.gd::_build_gaps`, `place_editor_window.gd` | CONFIRMED: read at `faction_roster_window.gd::_build_gaps` |
| X-15 | Fallback branches that cannot run any more: the `CTX_*_TODO` rows ("Not built yet … comes later with the Context panel") and the `SELECTION_HISTORY_TODO` rows; the Context panel and selection history are built | `_context_tab_ready` is true whenever the host has the methods | `menus.gd::_build_context_panel_menu`, `_build_selection_rows` | CONFIRMED: `app.gd::context_tabs()` always returns inspect, note, ask, so every `CTX_*_TODO` branch is unreachable; their text still names `Story ▸ Notes for this place` and `Story ▸ Assistant panel…`, rows that no longer exist **Opus: held** (`menus.gd::_context_tab_ready` reads `app.context_tabs()`, which always returns inspect, note, ask). |
| X-16 | `Window ▸ Context panel ▸ Pin to the current subject` and `Follow the selection` **on the phone** | the rows are built and live-looking (Ruling DX PQ13 keeps five rows), but the phone has no pin (`app.gd::open_context_tab` comment, "The phone has no pin (§3.11)"): `pin_context_panel` answers false and the row says there is nothing to pin; Follow does nothing | `menus.gd::_build_context_panel_menu`, `app.gd::pin_context_panel`, `follow_selection` | CONFIRMED: `app.gd::pin_context_panel` returns `right_dock_ctrl.pin()`, which returns false when `_panel_chrome()` is false (phone); `follow()` returns at once when not pinned. Windowed on the phone: MENU ▸ Window ▸ Context panel lists Pin and Follow as ordinary rows whose text describes a banner the phone lacks; Pin was enabled, pressing it changed nothing visible (frame `phone_window_context_panel_sub`) |
| X-18 | **A pin of `File ▸ Change locations…` is dead** (ADDED by the Opus pass). A menu row added without an id (`menus.gd::_readout`, `_todo`, `_signpost`: `PopupMenu.add_item(text)`) takes its index as its id. In File the four storage readouts take their indices as ids; the third, "asset packs", sits at index 17, and `ID_STORAGE` is 17, so it and Change locations share the pin key `menu:17`. `CommandIndex._disambiguate_pin_keys` renames only clashes between pinnable rows, and `find_pin` returns the first row with the key, the readout | windowed desktop (`mvo_pin_drive.gd`): of 106 pinnable rows exactly one resolves to another row (Change locations → the asset-packs readout); 15 `menu:` keys are shared by two or more rows. Stored as the right-click and Customise paths store it (`DccSettings.quick_bar_add("bar", row.pin_key, row.title)`), the bar draws a disabled chip "asset packs /…" ("unavailable: a readout shows a value"), frame `desktop_pin_change_locations`; the phone drawer and MENU ▸ Quick show the same dead row (frame `phone_quick_drawer_open`) | `menus.gd::_readout` (and `_todo`, `_signpost`), `command_index.gd::find_pin`, `_disambiguate_pin_keys` | ADDED by the Opus pass; filed in `OUTSTANDING_WORK.md` |
| X-19 | **A pointer click on `File` can run `New world…` on a short touch bar** (ADDED by the Opus pass; the Sonnet pass's anomaly 2). On a touch bar the File popup (21 entries plus separators and the storage band, at the touch row height) is 951 px tall at density 1.0; where the window is shorter than about 1 002 dp (bar 51 plus popup), Godot shifts the popup up over its own bar button (to y −20 or y 0 in the 900- and 800-tall windows), so the release of the click that opened it lands on row 0 and emits `New world…` (id 10) | windowed with real input on a known-density tablet 1600 x 900 `--density=1.0` (and the legacy 1280 x 800): a mouse press and release on File opened the popup and the release ran `menus._on_file` → `app.open_new_world` (stack logged), every time, whatever row was wanted next; at 1700 x 1000 (popup at y 29, below the click) it did not. A finger sent through Godot's own touch emulation (`Input.parse_input_event` of a `ScreenTouch`) opened the popup and left it open at every height, and Down and Enter then ran Change locations… (id 17): the finger path did not misfire here (not checked on glass). Frames `tablet900_os_change_open`, `tablet900_m_change_open` | `menus.gd::_file` (its length), `dcc_shell.gd::add_menu` (touch row height) | ADDED by the Opus pass; filed in `OUTSTANDING_WORK.md` (pointer on a touch-class window under about 1 000 dp tall) |
| X-17 | Negative result: menu handlers call no missing method: every `_host.`, `_shell.` and `_bridge.` call in `menus.gd` resolves, and every `has_method` guard names a method that exists (checked by script, 2026-11-29) | -- | -- | NOT RE-RUN: a negative result. The verifier did not repeat the script |

### 3.4 Stale text (menu paths that no longer exist)

Strings the user reads that name a row by its old place. None changes behaviour.

| # | Text | Where | Should read | Verifier verdict |
|---|---|---|---|---|
| T-1 | "load an asset pack first — File ▸ Import asset pack" | `cartography_workspace.gd:1699` (status hint) | Assets ▸ Import asset pack .zip… | CONFIRMED: string in `cartography_workspace.gd` ("File ▸ Import asset pack"); the row is `Assets ▸ Import asset pack .zip…` **Opus: held** (three strings in `cartography_workspace.gd` name `File ▸ Import asset pack`: T-1's and T-2's two). |
| T-2 | "no asset pack loaded — File ▸ Import asset pack" (shown on the disabled "Stamp armed icon here" card row, seen in the dump) | `cartography_workspace.gd:1059`, `:1552` | same | CONFIRMED: two strings in `cartography_workspace.gd` |
| T-3 | "importable by Assets ▸ Import pack…" | `asset_library_window.gd:4672` | Import asset pack .zip… | CONFIRMED: string in `asset_library_window.gd` ("Assets ▸ Import pack…") **Opus: held** (one string in `asset_library_window.gd`). |
| T-4 | "(Data ▸ Travel library ⇧L)" | `journey_planner_view.gd:1970` | Story ▸ JOURNEYS ▸ Travel library… (Shift+L) | CONFIRMED: string in `journey_planner_view.gd` **Opus: held** (one string in `journey_planner_view.gd`). |
| T-5 | "in Data ▸ Markdown vault" | `data_manager_window.gd:501` | Records ▸ Markdown vault… | CONFIRMED: string in `data_manager_window.gd` **Opus: held, three occurrences** in `data_manager_window.gd`, not one. |
| T-6 | "Use Data > Vault > Refresh index." (a note the assistant reads) | `llm_place_facts.gd:342` | the vault window's Refresh index button | CONFIRMED: string in `llm_place_facts.gd` **Opus: held** (one string in `llm_place_facts.gd`). |
| T-7 | button "Send to Data ▸ Export" | `right_dock.gd` (Region actions) | File ▸ Export ▸ Maps | CONFIRMED: button text in `right_dock.gd` **Opus: held** (one button text in `right_dock.gd::_build_region`). |
| T-8 | "Preferences ▸ Memory ▸ Clear caches" | `app.gd:7485`, `world_workspace.gd:1478` | **not stale** (verifier): MEMORY is a labelled band of the Preferences menu and Clear caches… sits under it; the same holds for "Preferences ▸ Graphics ▸ …" and "Preferences > Tiles & LOD > …" | WRONG: `Preferences` has the bands PERFORMANCE, GRAPHICS, TILES & LOD, MEMORY and APPLICATION (separators in the dump), and Clear caches… sits under MEMORY, so "Preferences ▸ Memory ▸ Clear caches" is a correct path. The same holds for "Preferences ▸ Graphics ▸ …" and "Preferences > Tiles & LOD > …" (not stale) **Opus: WRONG upheld.** `menus.gd::_preferences` draws `add_separator("MEMORY")` above Clear caches…, and `menus.gd`'s own id comments use the same `Preferences ▸ Memory ▸ …` notation; the path names a labelled band, not a submenu. |
| T-9 | "(Render ▸ Display)" in the exported PNG colour-space tooltip | `data_manager_window.gd` (the colour-space row of the export route) | Preferences ▸ Colour management signpost, or CARTO ▸ Colours ▸ Colour management; there is no Render menu | ADDED by the verifier: `data_manager_window.gd` row tooltip names "Render ▸ Display"; no Render menu exists in any dump |
| T-10 | "World ▸ Generate" (and "World ▸ Terrain ▸ Sculpt") used as a path in about a dozen user-visible strings | `tool_bar.gd` (Sculpt and Paint tooltip), `civilization_workspace.gd` (three notes), `infrastructure_workspace.gd`, `world_workspace.gd`, `right_dock.gd`, `new_world_dialog.gd` | **judgement:** these name the WORLD domain's Generate category (rail node Generate), not a menu. No menu is called World on the desktop, the wide tablet or the phone (Records since Ruling DY); the short tablet bar has one. A reader looking for the menu will not find it: say "WORLD dock ▸ Generate" | ADDED by the verifier (judgement): see the row; the strings were found by a scan of non-comment lines for `World ▸` |

### 3.5 Gaps per form (a function with no home on a form)

| # | Gap | Form | Detail and symbol | Suggested fix | Verifier verdict |
|---|---|---|---|---|---|
| G-1 | **No fit, reset-view or zoom control** | desktop | the navpad is built only when touch (`viewport_host.gd::_build_navpad`); `reset_view` has no key, no menu row, no double-click; the index lists a "Zoom to fit" pointer that runs nothing | add a View home: Reset view (a key plus a row), zoom −/+ rows | CONFIRMED: windowed on the desktop, the wheel zoomed the map (1.236 to 1.635, the positive control); Home, 0, keypad 0, =, -, +, keypad + and -, End, each alone and with Ctrl, changed nothing; no control with the tooltip Reset view, Zoom in or Zoom out is on screen; the eight menus hold no row naming fit, zoom or reset view (the one "zoom" hit is Tiled LOD, Auto on zoom); `viewport_host.gd::_build_navpad` returns at once when not touch. The same windowed pass found the navpad on the tablet (zoom 1.984, in twice 3.615, Reset view 1.500) and on the phone (3.467, 6.318, 3.467; MAP sheet Fit world) **Opus: held** (`viewport_host.gd::_build_navpad` opens with `if not _touch: return`). |
| G-2 | Backspace-only functions: drop the last Measure point, drop the last lasso vertex | tablet, phone | `app.gd::register_tool_backspace_handler` is called by `global_tools.gd` (measure) and `civilization_workspace.gd` (lasso); no button; the options bar only offers Clear and Discard | an "Undo point" chip on those two tools | CONFIRMED: `register_tool_backspace_handler` is called only by `global_tools.gd` (measure) and `civilization_workspace.gd` (lasso); `_measure_drop_last` and `_lasso_drop_last` have no other caller **Opus: held** (`register_tool_backspace_handler` has two callers: `global_tools.gd` for measure and `civilization_workspace.gd` for the lasso). |
| G-3 | Keys with no menu column: Shift+J, keys 1 to 8, Menu key, Ctrl+Y, Esc, Space-hold | desktop | `shortcuts_dialog.gd::UNLISTED` lists them; Shift+J, 1 to 8 and Ctrl+Y are not rebindable | register as rows or `Shortcut` resources | CONFIRMED: `shortcuts_dialog.gd::UNLISTED` has all six keys (it also lists Delete / Backspace) |
| G-4 | Cartwheel and card rows absent | phone | stated drop (Ruling DX PQ10): the phone uses hold and the fan | none | CONFIRMED: the phone MENU root reported Edit with 14 rows (windowed), against 18 in the desktop dump; the four missing are Previous and Next context window, Context card and Cartwheel at the pointer (Ruling DX PQ10) |
| G-5 | Context panel modules (10) and Reset panel | phone | Ruling DY: the phone has the selection sheet, no module tabs, so History, Economy, Military, Faith, Territory, City layout, Here, Routes, Links, Recent & bookmarks have no tab. Most reach a window by another door (faction roster, place editor, city viewer) | decide in Ruling IA whether the sheet gets modules | CONFIRMED: `menus.gd::_build_context_panel_menu` skips the MODULES band on the phone. Added: bookmarks have no phone home at all (G-13) |
| G-6 | Previous / Next context window | tablet, phone | no trail on touch (`ContextWindow.applies()`) | none | CONFIRMED: read |
| G-7 | **Dock-only actions are not in the command index, the quick bar, or the assistant** | all forms | the index is menu rows, 14 tools, 156 parameters and 10 pointers (`CommandIndex.build`). At least 38 named dock actions, plus the 18 style presets and their variants, have no row: New seed, Center landmasses, Load heightmap…, Infer tectonics, Bake ALL levels & finalize, Un-finalize, Clear this world's atlas, Erode (droplet), Carve fjords, Show productivity / fauna, Auto-populate world, Seed villages, Undo village seeding, Clear places & routes, Recompute civilisation, Run landmark pass, arm all / off, Generate roads, Clear ways & journeys, Settlement types…, Recalculate territories, Generate provinces, Clear territory, Analyse contested borders, Run diffusion, Match trade flows, Add year, Simulate, Generate labels, Place this family, Clear all icons or labels, Save look, Load look, the style presets and variants, Paint on the map, Fill an area, colour layers, Data overlays… | a shared action registry that docks, menus, the index and the assistant all read | PARTLY: `CommandIndex.build` adds parameters, menu rows, tools and `EXTRAS` only. Windowed (`. ` scope): New seed, Generate roads and Settlement types return "No matches". "Seed villages" returns a row, but it is the generation PARAMETER of that name (group Civ), not the dock action, which still has no row. The list of 38 was not recounted **Opus: CONFIRMED** (re-judged from PARTLY). `CommandIndex.build` adds `_add_parameters`, `_add_menu_commands`, `_add_tools` and `EXTRAS`, nothing else. Of the named dock actions, 36 labels were re-found in the dock code (`grep -F` over `shell/`) and none is a menu row: `menus.gd` names "Bake ALL levels & finalize" only inside tooltips and comments. "Load heightmap…" has a route row (`Records ▸ Import ▸ Heightmaps` opens the data manager's route, not the button). The figure "38" counts "arm all / off" and the style presets, which were not recounted. |
| G-8 | Tools with no cartwheel slot | all | Territory lasso, Conflict, Point of interest; the eight sculpt presets | add slots or a "More" sub-ring | CONFIRMED: `ring_slots` of the three workspaces read; no slot for Territory lasso, Conflict or Point of interest **Opus: held** (`ring_slots` of the CIVIL and CARTO workspaces read; no slot names the lasso, Conflict or Point of interest; the phone fan reads the same slots, section 7.7). |
| G-9 | Rail nodes (10) | phone | no rail; the sheet is one accordion per domain; the Journey planner node is STORY ▸ JOURNEYS and the CIVIL sheet row | none | CONFIRMED: read |
| G-10 | Window ▸ Open panels in their own window | tablet, phone | disabled with reason, absent | none | CONFIRMED: `PopoutHost.unsupported_reason` for is_tablet and is_phone |
| G-11 | Planner opens in its own window | desktop only | `app.gd::planner_in_window`; tablet and phone swap the main view (Ruling DY PQ4) | none | CONFIRMED: read |
| G-12 | Pen link, handedness, UI scale | desktop | absent by design | none | CONFIRMED: read (`menus.gd::_preferences` `DccTheme.is_touch()` branch) |
| G-13 | **Bookmarks have no phone home** | phone | `app.toggle_bookmark` has one caller, the Recent & bookmarks module of the Context panel (`context_modules.gd`); the phone has no module tabs (G-5), no menu row and no card row for it, so a phone user can neither bookmark nor open a bookmark | decide with G-5 whether the selection sheet gets a star | ADDED by the verifier: `grep -ln bookmark` over the shell lists only `app.gd`, `context_modules.gd`, `menus.gd`; the menus.gd hits are the module row and its tooltip, not a bookmark action **Opus: held** (`app.toggle_bookmark` has one caller, `context_modules.gd`). |
| G-14 | **Delete conflict is single-door** | all | `bridge.conflict_delete` is called only from the Conflict context of the right dock (`right_dock.gd`); `Story ▸ Conflicts…` lists a conflict but cannot delete one, and the card, ring and index carry no delete | a row in the Conflicts window and a card row | ADDED by the verifier: `grep conflict_delete` finds one GDScript caller **Opus: held** (`bridge.conflict_delete` has one GDScript caller, `right_dock.gd`; `conflicts_window.gd` offers only Draw a conflict). |
| G-16 | **The phone's quick-bar door is hidden until something is pinned** (ADDED by the Opus pass) | phone | with no pins and no Assistant chip, MENU's root has no Quick section and no Customise… row (`phone_menu.gd::_fill_quick` returns when `QuickBarPhone.entries` is empty) and no drawer grip is mounted (`QuickBarPhone.refresh`), so the only way to pin is `MENU ▸ Preferences ▸ Quick bar…`, near the bottom of a 34-row list. Windowed on a fresh settings file (section 7.7). Once one pin exists, MENU ▸ QUICK lists it with Customise…, and the grip appears at the map's left edge (right-handed, portrait) | keep MENU ▸ Quick ▸ Customise… visible when empty, or say where pins come from | ADDED by the Opus pass |
| G-15 | **Measure on the phone shows no reading and none of its actions** | phone | windowed (`phone2_04_measure_points`): the Measure pill and the line draw, two taps later the sheet is still GENERATE; `Save measurement`, `Copy reading`, `Copy saved as CSV` and `Plan a journey` are in the right dock's tree and hidden. The audit says the phone reaches the Context panel through the selection sheet (`phone_show_right_sheet`); no step that opens it for a reading was found | a reading chip on the tool strip, or open the sheet on the second point (to check on a device) | ADDED by the verifier (windowed, one pass; a possible defect, not a certainty: the selection sheet was not opened by hand) **Opus: PARTLY, now traced windowed** (phone 450 x 975 at density 1.171875, a 384 x 832 dp window, OS-path taps): two taps put 2 points down and the reading is computed (right dock context `measure`), but nothing on screen shows it: the sheet stays on its domain, the strip keeps its static hint (`tool_strip.gd::HINTS`). The reading and all four actions **are** reachable, four taps away: `MENU ▸ Window ▸ Context panel ▸ Inspect` opens the selection sheet with "67 km", segments, derived values, Save measurement, Copy reading, Copy saved as CSV (disabled) and Plan a journey (frame `phone_measure_via_context_panel`). Cause: `right_dock.gd::show_measure` does not call `_show_on_phone()` (the selection builders do); `show_region` does not either. Filed in `OUTSTANDING_WORK.md`. |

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
| Function rows in section 2's tables | 207 in the walk (a radio ladder is one row; the 156 parameters are counted, not listed), plus 25 added in 2.16 |
| Findings (walk) | doubles 30 (22 deliberate, 8 unclear or mixed, 0 clearly accidental) · misplacements 12 · dead entries **16** (X-1 to X-16; X-17 is a negative result, and the commit message of `decf2cb3` counts it as a 17th) · stale text 8 · gaps 12 |
| Findings (after verification) | of the walk's 79 table rows (X-17 included): CONFIRMED 72, PARTLY 5 (P-12, X-2, X-10, X-12, G-7), WRONG 1 (T-8), not re-run 1 (X-17); added by the verifier: stale text +2 (T-9, T-10), gaps +3 (G-13, G-14, G-15), function rows +25 (section 2.16) |
| Findings (after the Opus pass) | re-judged: P-12 and G-7 PARTLY → CONFIRMED; X-2, X-10 PARTLY upheld; X-12 CONFIRMED as corrected (widened by X-18); T-8 WRONG upheld; G-15 PARTLY (the reading is four taps away, not absent). Spot-checked and held: 22 CONFIRMED rows (D-3, D-5, D-6, D-10, P-3, P-4, P-10, X-5, X-6, X-9, X-15, G-1, G-2, G-8, G-13, G-14, T-1, T-3 to T-7). Added: dead entries +2 (X-18, X-19), gaps +1 (G-16), index sections 2.17 (24 rows of selection-scoped actions) and 2.18 (27 window rows) |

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

## 6. Method, and what was not checked (the walk)

*Superseded in part by section 7: the windowed pass it asks for was run there.*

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

## 7. Verification (2026-11-29; 7.1 to 7.6 a Sonnet 5.5 session, 7.7 the Opus pass at high effort; no Fable advisor in either)

### 7.1 Method

* **State read.** `origin/main` at `decf2cb3` (the walk's own commit, which sits on `cbd6577d`), in a separate worktree (`C:/cw/mv_wt`), so
  other lanes' edits were not in what was read. `origin/main` has since moved to `66b8ba06` (zoom-regression work in `viewport_host.gd`, `engine_bridge.gd` and `map_overlay.gd`); a
  grep of that diff for the navpad, `reset_view`, `zoom_step`, menus, keys and the command index found no line, so no finding here depends on it. The windowed runs used the main tree's `godot-project` (tracked files identical to
  `cbd6577d`; its untracked `*.import` files were needed) copied to a scratch root with its own `config/name`, an empty `APPDATA`
  and `LOCALAPPDATA`, and its own `CARTALITH_CONFIG_PATH`; the Rust library was the main tree's `target/debug/cartalith_godot.dll`
  built 2026-11-29 14:19 (the commits since then touch no engine binding the menus read, as the walk also noted). No owner save was
  opened, no setting outside the scratch root was written.
* **Findings re-opened.** 78 of the 79 rows of sections 3.1 to 3.5 were checked (X-17, a negative result, was not re-run) at the symbol it names (grep of the constant or the
  function, a read of the builder), against the walk's dumps in `C:/cw/menu_audit_scratch/` where the claim is about what a menu draws, and
  against the ruling or comment it cites. The verdict is in each table's last column.
* **Completeness.** Three samples, below (7.3). Function names were taken from the code, not from the audit: a regex over every
  `_live(`, `add_item(`, `add_check_item(`, `DccWidgets.action(`, `DccWidgets.chip(` and button-builder call in `shell/*.gd`
  (294 distinct labels not found in the audit's text), every `func open_*`, `toggle_*`, `show_*`, `run_*`, `export_*`, `import_*` of
  `app.gd`, and every branch of `app.gd::_unhandled_key_input`.
* **Windowed pass.** One launch per form through a copy of `tools/fennara_drive.py` (the repo's launcher: Fennara's runtime
  helper, `DriveCtx` for real events). The script pushes `InputEventMouseButton`, `InputEventKey` and `InputEventScreenTouch` into the
  root viewport, reads state back from the live tree, and captures the framebuffer after each step (frames are opened, 7.4). It
  calls no handler. Menu rows are chosen with Down and Enter key events; when Down never landed (a stale keyboard owner), the row was
  placed with `PopupMenu.set_focused_item` and Enter was still a real key. `C:/cw/.win_lock` was held only while a window was
  open. The script and the run logs are in the evidence folder.
* **Forms.** Desktop 1600 x 900 (no touch). Tablet 1280 x 800 `--force-touch` and the short bar 1100 x 800 `--force-touch`, both with no
  `--density`, because with `--density=1.0` the shell classes 1280 x 800 as a phone (7.5 item 1). Phone: the brief's 1080 x 2340 at
  density 2.8125 is 384 x 832 dp, but the display is 1680 x 1050, so Windows clamped a 1080 x 2340 window to about 1080 x 1031 and the
  shell drew its landscape phone layout; the pass that counts used a 432 x 936 window at density 1.125, the same 384 x 832 dp. A second phone launch (`phone2`) did the touch-only checks: a
  finger is pushed as an `InputEventScreenTouch` plus the emulated left-button events with `device = -1`, which is what `ViewportHost._is_touch_mouse`
  tests (plain mouse events never reach the touch router; the first attempt with them found no card and no fan, which was the harness, not the app).

### 7.2 Windowed pass: real input, one launch per form

| Form | Window and flags | Booted as | Result lines | Rows not reached |
|---|---|---|---|---|
| desktop | 1600 x 900, no touch | desktop | 87 | none |
| tablet | 1280 x 800, `--force-touch`, no `--density` | tablet, wide bar | 90 | `file_new_world`, `file_change_locations`, `file_export_map_image` |
| tablet_short | 1100 x 800, `--force-touch`, no `--density` | tablet, short bar | 64 | `short_file_new_world`, `short_burger_help_documentation_read` |
| phone | 432 x 936, `--force-touch --density 1.125` (384 x 832 dp) | phone | 31 | `phone_file_new_world`, `phone_tab_GENERATE`, `phone_tab_CIVIL` |
| phone2 | the same window, a second launch (touch holds and the sheet) | phone | 7 | none |

A line is `ROW|form|id|result|detail`; below, each form's lines as the script logged them (long details cut; the `g1_key_*` lines and the Export and Context panel submenu lines are folded into the notes after the tables). `ABSENT` is a result, not a failure: it is the answer to "is there a control called this". Rows the script could not reach are listed above and are **not** counted as passes.

**desktop** (87 result lines; rows folded into the notes below: 37)

| Row | Result | What was read or seen |
|---|---|---|
| `help_documentation` | ROW-READ | Help > Documentation disabled=true tip=There is no in-app manual. The documents live in the project folder, which an installed copy does not carry; this row works when C… |
| `file_print_sheet` | ROW-READ | File > Export disabled=false tip= |
| `file_new_world` | OK | File > New world via keys; new: PREVIEW · HEIGHT · 320 × 205; Approximate preview: plate layout, land/ocean split and a ro; land 53% · 14 plates · region |
| `help_keyboard_reference` | OK | Help > Keyboard reference via keys; new: Read from the menus themselves each time this opens, so it c; Ctrl+N; File — New world…; Ctrl+R; File — Generate world; Ctrl+O; … |
| `pref_quick_bar` | OK | Preferences > Quick bar via keys; new: Pin commands to the bar beside the tool palette. Pins belong; Show the Assistant chip when the assistant is ready; The Assistant c… |
| `pref_storage_locations` | OK | Preferences > Storage locations via keys; new: One folder picker per root. Each change saves immediately.; Projects; C:/cw/mv_scratch/root/appdata/Godot/app_userdata/car… |
| `file_change_locations` | OK | File > Change locations via keys; new: One folder picker per root. Each change saves immediately.; Projects; C:/cw/mv_scratch/root/appdata/Godot/app_userdata/cartalith_d… |
| `help_credits` | OK | Help > Credits via keys; new: [b]Cartalith Terrain Generator[/b] is a native Rust/Godot po; Close |
| `help_about` | OK | Help > About via keys; new: Cartalith v.26.11.24-003 (build dc3039230d6f) |
| `help_generation_info` | OK | Help > Generation info via keys; new: § PARAMETERS; The current generation's parameters, as plain text -- select; No world generated yet.; Copy to clipboard; Close |
| `g1_wheel_positive_control` | OK | zoom 1.236 -> 1.635 |
| `g1_navpad_controls_visible` | ABSENT | visible controls with tooltip Reset view / Zoom in / Zoom out: 0 of 3 |
| `g1_menu_row_with_fit_zoom` | FOUND | Preferences > Tiled LOD   Auto on zoom |
| `g1_menu_scan` | SOME | rows named fit/zoom/reset view in the eight menus (not their submenus): 1 |
| `file_export_map_image` | OK | File > Export > Export map image via keys; new: FORMAT; PNG; Lossless: every line and letter exactly as rendered. The lar; SIZE; 16 384 x 10 240 px  ·  about 29 MB (esti… |
| `assets_asset_library` | OK | Assets > Asset library via keys; new: ⧉ ASSET LIBRARY; map hidden while open; Sort: slot order; ▤ Sprite sheet…; ☐ Select · 0; Apply to map; Export pack .zip; Close ✕; F… |
| `records_factions` | OK | Records > Factions via keys; new: 6 factions  ·  124 255 total settled population  ·  215 sett; Aurelia — 30 settlements, 2 456 pop; Veldmark — 27 settlements, 21 239 po… |
| `records_places` | OK | Records > Places via keys; new: CIVIL · INSPECT; Settlement, Territory, Way and Route tools are armed from th; FACTIONS; CIVILIZATION; ▸  Populate; ▾  Settlements; § REC… |
| `records_markdown_vault` | OK | Records > Markdown vault via keys; new: § VAULT; No Markdown vault connected. Any folder of .md files works —; Connect vault…; § PLACES WITHOUT NOTES; No vault connected… |
| `records_data_manager` | OK | Records > Data manager via keys; new: ⧉ DATA MANAGER; import · export · sources · validation; Close ✕; ROUTES; IMPORT; Maps; tiles; Heightmaps; PNG; GIS / GeoJSON; World… |
| `records_name_styles` | OK | Records > Name styles via keys; new: → NAME STYLES; Records ▸ Name styles; a CSV per style · weights · a section per kind of name; Drop a .csv here, or; Import CSV…; Com… |
| `story_timeline` | OK | Story > Timeline via keys; new: ▸  Settlements; ▸  Landmarks; ▸  Routes & ways; ▸  Travel; ▸  Factions; ▸  Territories; ▸  Relationships; ▸  Military; ▸  Culture; ▸  Rel… |
| `story_journey_planner` | OK | Story > Journey planner via keys; new: JOURNEY PLANNER; journey; (no committed route); set-up; party set-up…; capture party…; carriage: auto; re-route for Walking…; ⇧ dr… |
| `story_conflicts` | OK | Story > Conflicts via keys; new: ◇ CONFLICTS; Story ▸ Conflicts; every conflict · select one to edit it in the right dock; 0 conflicts · 0 active in year 0; No conflict … |
| `edit_undo_history` | OK | Edit > Undo history via keys; new: HISTORY; 1; STEPS; 01; ◼ Generate world; seed 4242 - 256 x 160 — history starts here; No COMMITTED rule: this project has not been sav… |
| `edit_context_card` | OK | Edit > Context card via keys; new: Here; -2 m · ocean · Ocean; cell 128, 80 → 200 km E · 125 km S; PLACE HERE; Drop settlement here; Start way here; Start route here; Ad… |
| `pref_theme_dark` | OK | Preferences > Theme via keys; new: GPU acceleration; GPU off: every stage runs on the CPU; Devices   Automatic (highest-performance GPU); Multi-GPU mode   Single device;… |
| `window_3d_view` | OK | Window > 3D view via keys; new: 3D VIEW; 3D runs in Basic mode here: the 256 terrain layers Standard ; Basic terrain, tile level 2. Heights at 4.00× (1× is true sc; HEIG… |
| `window_3d_view_off` | OK | Window > 3D view via keys; new: |
| `card_rmb` | OPENED | new: Here; -571 m · ocean · Ocean; cell 127, 79 → 200 km E · 125 km S; PLACE HERE; Drop settlement here; Start way here; Start route here; Add event to timeline here; GO… |
| `dock_new_seed` | PRESSED | WORLD dock New seed clicked (seed field before ?) |
| `domain_CIVIL` | SHOWN | Compare: absent; Seed villages: in-tree enabled hidden; Generate roads: in-tree enabled hidden |
| `domain_CARTO` | SHOWN | Compare: in-tree disabled visible; Seed villages: in-tree enabled hidden; Generate roads: in-tree enabled hidden |
| `key_tool_measure` | OK | armed_tool=measure |
| `key_tool_region` | OK | armed_tool=region |
| `key_tool_inspect` | OK | armed_tool=inspect |
| `ring_region` | OK | OK armed=region |
| `rd_measure_actions` | READ | right-dock Measure actions: Save measurement=in-tree enabled visible, Copy reading=in-tree enabled visible, Copy saved as CSV=in-tree disabled visible, Plan a journey=in… |
| `cmd_query` | RESULTS | query=. zoom to fit rows=[1 of 505 commands · rebuilt on open; MATCHED THE NAME; ZOOM TO FIT; View menu; Close] |
| `cmd_zoom_to_fit_press` | DID-NOT-ZOOM | row text [ZOOM TO FIT]; zoom 1.6349 -> 1.6349; status after: . zoom to fit; s settlements; f factions; c cultures; lb labels; r routes |
| `cmd_query` | RESULTS | query=. fit rows=[1 of 505 commands · rebuilt on open; MATCHED THE NAME; ZOOM TO FIT; View menu; Close] |
| `cmd_query` | RESULTS | query=. reset view rows=[0 of 505 commands · rebuilt on open; No matches; Close] |
| `cmd_query` | RESULTS | query=. New seed rows=[0 of 505 commands · rebuilt on open; No matches; Close] |
| `cmd_query` | RESULTS | query=. Seed villages rows=[1 of 505 commands · rebuilt on open; MATCHED THE NAME; SEED VILLAGES; Civ menu; Close] |
| `cmd_query` | RESULTS | query=. Generate world rows=[3 of 505 commands · rebuilt on open; MATCHED THE NAME; GENERATE WORLD; File menu; ☆; MATCHED THE DESCRIPTION; RECORDS (WAS WORLD); Records m… |
| `cmd_query` | RESULTS | query=. Generate roads rows=[0 of 505 commands · rebuilt on open; No matches; Close] |
| `cmd_query` | RESULTS | query=. Settlement types rows=[0 of 505 commands · rebuilt on open; No matches; Close] |
| `cmd_query` | RESULTS | query=. Print sheet rows=[1 of 505 commands · rebuilt on open; MATCHED THE NAME; PRINT SHEET (PDF); No print or PDF writer exists. The streaming writer has PNG,; Close] |
| `navpad_present_end` | ABSENT | tooltip Reset view |
| `menubar_squares` | FOUND | undo square |

**tablet** (90 result lines; rows folded into the notes below: 37)

| Row | Result | What was read or seen |
|---|---|---|
| `help_documentation` | ROW-READ | Help > Documentation disabled=true tip=There is no in-app manual. The documents live in the project folder, which an installed copy does not carry; this row works when C… |
| `file_print_sheet` | ROW-READ | File > Export disabled=false tip= |
| `file_new_world` | NOT-REACHED | File > New world via ; new: PREVIEW · HEIGHT · 320 × 205; Approximate preview: plate layout, land/ocean split and a ro; land 75% · 14 plates · region |
| `help_keyboard_reference` | OK | Help > Keyboard reference via keys; new: Read from the menus themselves each time this opens, so it c; Ctrl+N; File — New world…; Ctrl+R; File — Generate world; Ctrl+O; … |
| `pref_quick_bar` | OK | Preferences > Quick bar via keys; new: Pin commands to the bar beside the tool palette. Pins belong; Show the Assistant chip when the assistant is ready; The Assistant c… |
| `pref_storage_locations` | OK | Preferences > Storage locations via keys; new: One folder picker per root. Each change saves immediately.; Projects; C:/cw/mv_scratch/root/appdata/Godot/app_userdata/car… |
| `file_change_locations` | NOT-REACHED | File > Change locations via ; new: PREVIEW · HEIGHT · 320 × 205; Approximate preview: plate layout, land/ocean split and a ro; land 75% · 14 plates · region |
| `help_credits` | OK | Help > Credits via keys; new: [b]Cartalith Terrain Generator[/b] is a native Rust/Godot po; Close |
| `help_about` | OK | Help > About via keys; new: Cartalith v.26.11.24-003 (build dc3039230d6f) |
| `help_generation_info` | OK | Help > Generation info via keys; new: § PARAMETERS; The current generation's parameters, as plain text -- select; No world generated yet.; Copy to clipboard; Close |
| `g1_wheel_positive_control` | OK | zoom 1.500 -> 1.984 |
| `g1_navpad_controls_visible` | PRESENT | visible controls with tooltip Reset view / Zoom in / Zoom out: 3 of 3 |
| `g1_menu_row_with_fit_zoom` | FOUND | Preferences > Tiled LOD   Auto on zoom |
| `g1_menu_scan` | SOME | rows named fit/zoom/reset view in the eight menus (not their submenus): 1 |
| `file_export_map_image` | NOT-REACHED | File > Export > Export map image via ; new: PREVIEW · HEIGHT · 320 × 205; Approximate preview: plate layout, land/ocean split and a ro; land 73% · 14 plates · region |
| `assets_asset_library` | OK | Assets > Asset library via keys; new: ⧉ ASSET LIBRARY; map hidden while open; Sort: slot order; ▤ Sprite sheet…; ☐ Select · 0; Apply to map; Export pack .zip; Close ✕; F… |
| `records_factions` | OK | Records > Factions via keys; new: 6 factions  ·  124 255 total settled population  ·  215 sett; Aurelia — 30 settlements, 2 456 pop; Veldmark — 27 settlements, 21 239 po… |
| `records_places` | OK | Records > Places via keys; new: CIVIL · INSPECT; Settlement, Territory, Way and Route tools are armed from th; FACTIONS; CIVILIZATION; ▸  Populate; ▾  Settlements; § REC… |
| `records_markdown_vault` | OK | Records > Markdown vault via keys; new: § VAULT; No Markdown vault connected. Any folder of .md files works —; Connect vault…; § PLACES WITHOUT NOTES; No vault connected… |
| `records_data_manager` | OK | Records > Data manager via keys; new: ⧉ DATA MANAGER; import · export · sources · validation; Close ✕; ROUTES; IMPORT; Maps; tiles; Heightmaps; PNG; GIS / GeoJSON; World… |
| `records_name_styles` | OK | Records > Name styles via keys; new: → NAME STYLES; Records ▸ Name styles; a CSV per style · weights · a section per kind of name; Drop a .csv here, or; Import CSV…; Com… |
| `story_timeline` | OK | Story > Timeline via keys; new: ▸  Settlements; ▸  Landmarks; ▸  Routes & ways; ▸  Travel; ▸  Factions; ▸  Territories; ▸  Relationships; ▸  Military; ▸  Culture; ▸  Rel… |
| `story_journey_planner` | OK | Story > Journey planner via keys; new: JOURNEY PLANNER; journey; (no committed route); set-up; party set-up…; capture party…; carriage: auto; re-route for Walking…; JOUR… |
| `story_conflicts` | OK | Story > Conflicts via keys; new: ◇ CONFLICTS; Story ▸ Conflicts; every conflict · select one to edit it in the right dock; 0 conflicts · 0 active in year 0; No conflict … |
| `edit_undo_history` | OK | Edit > Undo history via keys; new: HISTORY; 1; STEPS; 01; ◼ Generate world; seed 4242 - 256 x 160 — history starts here; No COMMITTED rule: this project has not been sav… |
| `edit_context_card` | OK | Edit > Context card via keys; new: Here; -2 m · ocean · Ocean; cell 128, 80 → 200 km E · 125 km S; PLACE HERE; Drop settlement here; Start way here; Start route here; Ad… |
| `pref_theme_dark` | OK | Preferences > Theme via focus+enter; new: |
| `window_3d_view` | OK | Window > 3D view via keys; new: 3D VIEW; 3D runs in Basic mode here: the 256 terrain layers Standard ; Basic terrain, tile level 1. Heights at 4.00× (1× is true sc; HEIG… |
| `window_3d_view_off` | OK | Window > 3D view via keys; new: |
| `card_rmb` | OPENED | new: Here; -571 m · ocean · Ocean; cell 127, 79 → 200 km E · 125 km S; PLACE HERE; Drop settlement here; Start way here; Start route here; Add event to timeline here; GO… |
| `dock_new_seed` | PRESSED | WORLD dock New seed clicked (seed field before ?) |
| `domain_CIVIL` | SHOWN | Compare: absent; Seed villages: in-tree enabled hidden; Generate roads: in-tree enabled hidden |
| `domain_CARTO` | SHOWN | Compare: in-tree disabled visible; Seed villages: in-tree enabled hidden; Generate roads: in-tree enabled hidden |
| `key_tool_measure` | OK | armed_tool=measure |
| `key_tool_region` | OK | armed_tool=region |
| `key_tool_inspect` | OK | armed_tool=inspect |
| `ring_region` | OK | OK armed=region |
| `rd_measure_actions` | READ | right-dock Measure actions: Save measurement=in-tree enabled visible, Copy reading=in-tree enabled visible, Copy saved as CSV=in-tree disabled visible, Plan a journey=in… |
| `cmd_query` | RESULTS | query=. zoom to fit rows=[1 of 537 commands · rebuilt on open; MATCHED THE NAME; ZOOM TO FIT; View menu; Close] |
| `cmd_zoom_to_fit_press` | DID-NOT-ZOOM | row text [ZOOM TO FIT]; zoom 1.9837 -> 1.9837; status after: . zoom to fit; s settlements; f factions; c cultures; lb labels; r routes |
| `cmd_query` | RESULTS | query=. fit rows=[1 of 537 commands · rebuilt on open; MATCHED THE NAME; ZOOM TO FIT; View menu; Close] |
| `cmd_query` | RESULTS | query=. reset view rows=[0 of 537 commands · rebuilt on open; No matches; Close] |
| `cmd_query` | RESULTS | query=. New seed rows=[0 of 537 commands · rebuilt on open; No matches; Close] |
| `cmd_query` | RESULTS | query=. Seed villages rows=[1 of 537 commands · rebuilt on open; MATCHED THE NAME; SEED VILLAGES; Civ menu; Close] |
| `cmd_query` | RESULTS | query=. Generate world rows=[3 of 537 commands · rebuilt on open; MATCHED THE NAME; GENERATE WORLD; File menu; ☆; MATCHED THE DESCRIPTION; RECORDS (WAS WORLD); Records m… |
| `cmd_query` | RESULTS | query=. Generate roads rows=[0 of 537 commands · rebuilt on open; No matches; Close] |
| `cmd_query` | RESULTS | query=. Settlement types rows=[0 of 537 commands · rebuilt on open; No matches; Close] |
| `cmd_query` | RESULTS | query=. Print sheet rows=[1 of 537 commands · rebuilt on open; MATCHED THE NAME; PRINT SHEET (PDF); No print or PDF writer exists. The streaming writer has PNG,; Close] |
| `navpad_present_end` | PRESENT | tooltip Reset view |
| `tablet_burger_menu` | ABSENT | short bar has ☰ (form tablet) |
| `navpad_controls` | PRESENT | Zoom in true, Zoom out true, Reset view true |
| `navpad_zoom_in_then_reset_view` | OK | zoom 1.984 -> in x2 3.615 -> Reset view 1.500 |
| `pref_edge_sliders` | ROW-READ | Preferences > Brush edge sliders (tablet) disabled=false tip=On a tablet, while a brush is armed, two thin sliders (radius and strength) sit on the screen edge nearest y… |

**tablet_short** (64 result lines; rows folded into the notes below: 0)

| Row | Result | What was read or seen |
|---|---|---|
| `short_bar_menus` | READ | bar menu titles: ☰, File, World, Records, Story |
| `short_burger_rows` | ROW-READ | ☰ > Edit disabled=false tip= |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Cut disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Copy disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Paste disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Delete disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Select all disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Deselect disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Previous selection disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Next selection disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Find on map… disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Context card disabled=false |
| `short_burger_rows_sub` | SUBROW | ☰ > Edit > Cartwheel at the pointer disabled=false |
| `short_world_generate_world` | OK | World > Generate world via keys; new: GENERATING — STAGE 04; generating…; pass 4 / 10; repaint 137 ms |
| `short_world_seed_and_size` | OK | World > Seed & size via keys; new: PREVIEW · HEIGHT · 320 × 205; Approximate preview: plate layout, land/ocean split and a ro; land 85% · 14 plates · region |
| `short_file_new_world` | NOT-REACHED | File > New world via ; new: PREVIEW · HEIGHT · 320 × 205; Approximate preview: plate layout, land/ocean split and a ro; land 85% · 14 plates · region |
| `short_burger_asset_library` | OK | ☰ > Asset library via keys; new: ⧉ ASSET LIBRARY; Sort: slot order; ▤ Sprite sheet…; ☐ Select · 0; Apply to map; Export pack .zip; Close ✕; FAMILIES; QUICK ACCESS; ★ Fav… |
| `short_burger_undo_history` | OK | ☰ > Undo history via keys; new: |
| `short_burger_keyboard_reference` | OK | ☰ > Keyboard reference via keys; new: Read from the menus themselves each time this opens, so it c; Ctrl+Z; ☰ — Undo; Ctrl+Shift+Z; ☰ — Redo; Shift+A; ☰ — ⧉ Asset librar… |
| `short_burger_about` | OK | ☰ > About via keys; new: Cartalith v.26.11.24-003 (build dc3039230d6f) |
| `short_burger_help_documentation_read` | NOT-REACHED | ☰ > Help > Documentation via ; new: Undo; Redo; Undo history…; ⧉ Asset library; Landmark types…; Marker style; Toggle theme; Units — kilometres; Keyboard reference…; Abo… |
| `short_records_factions` | OK | Records > Factions via keys; new: 6 factions  ·  142 349 total settled population  ·  51 settl; Aurelia — 13 settlements, 26 323 pop; Veldmark — 1 settlements, 18 639 po… |
| `short_records_places` | OK | Records > Places via keys; new: CIVIL · INSPECT; Settlement, Territory, Way and Route tools are armed from th; FACTIONS; CIVILIZATION; ▸  Populate; ▾  Settlements; § REC… |
| `short_story_timeline` | OK | Story > Timeline via keys; new: ▸  Settlements; ▸  Landmarks; ▸  Routes & ways; ▸  Travel; ▸  Factions; ▸  Territories; ▸  Relationships; ▸  Military; ▸  Culture; ▸  Rel… |
| `short_story_journey_planner` | OK | Story > Journey planner via keys; new: JOURNEY PLANNER; journey; (no committed route); set-up; party set-up…; capture party…; carriage: auto; JOURNEY; § JOURNEYS; Drop w… |
| `short_burger_window_3d_view` | OK | ☰ > Window > 3D view via keys; new: 3D VIEW; 3D runs in Basic mode here: the 256 terrain layers Standard ; Basic terrain, tile level 1. Heights at 4.00× (1× is true sc; … |
| `short_burger_window_3d_view_off` | OK | ☰ > Window > 3D view via keys; new: |
| `short_burger_toggle_theme` | ROW-READ | ☰ > Toggle theme disabled=false tip= |
| `short_burger_preferences` | ROW-READ | ☰ > Preferences disabled=false tip= |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > GPU acceleration disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences >    GPU off: every stage runs on the CPU disabled=true |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Devices disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Multi-GPU mode disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > CPU worker threads disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > VRAM budget disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Fallback when VRAM full disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Try the GPU again disabled=true |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Render quality disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Anti-aliasing · anisotropy disabled=true |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Colour management — CARTO ▸ Colours ▸ Colour management disabled=true |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > 3D height disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > 3D viewport defaults disabled=true |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Lighting rig defaults disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Relief exaggeration disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Tiled LOD disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Tile size · LOD levels disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Atlas cache disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Chunk debug overlay disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Undo history disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Working set   756 MB of 31.2 GB disabled=true |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Clear caches… disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Storage locations… disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Assistant… disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Quick bar… disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Open panels in their own window disabled=true |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Theme disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Handedness disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Brush edge sliders (tablet) disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Stylus disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > UI scale disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Keyboard shortcuts… disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Diagnostic trace disabled=false |
| `short_burger_preferences_sub` | SUBROW | ☰ > Preferences > Reset to default settings… disabled=false |
| `short_navpad` | PRESENT | Zoom in true Reset view true |

**phone** (31 result lines; rows folded into the notes below: 0)

| Row | Result | What was read or seen |
|---|---|---|
| `phone_boot_texts` | READ | visible texts: 20 km; equirect · zoom 347% · relief · Default; WORLD · RESOLVED; 16:40; ▲ ▮▮ --; CARTALITH; Rahnashwell · 4242; ⋮; Tap selects · hold opens the card; GEN… |
| `phone_menu_File` | OPEN | labels(37): 20 km // MENU // program · data · preferences // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔ // … |
| `phone_menu_Edit` | OPEN | labels(33): 20 km // MENU // program · data · preferences // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔ // … |
| `phone_menu_Assets` | OPEN | labels(42): 20 km // MENU // program · data · preferences // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔ // … |
| `phone_menu_Records` | OPEN | labels(32): 20 km // MENU // program · data · preferences // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔ // … |
| `phone_menu_Story` | OPEN | labels(19): 20 km // STORY // Time · Journeys · Conflicts · Notes // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE … |
| `phone_menu_Preferences` | OPEN | labels(52): 20 km // MENU // program · data · preferences // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔ // … |
| `phone_menu_Window` | OPEN | labels(39): 20 km // MENU // program · data · preferences // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔ // … |
| `phone_menu_Help` | OPEN | labels(22): 20 km // MENU // program · data · preferences // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔ // … |
| `phone_window_context_panel_rows` | READ | 2 rows titled Context panel at y=[163, 211] |
| `phone_context_panel_submenu` | OPEN | labels: 20 km // MENU // program · data · preferences // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔ // STOR… |
| `phone_context_pin to` | PRESSED | enabled=true; new texts: Tap selects · hold opens the card; pipeline · seed 4242 |
| `phone_context_follow` | ABSENT | Follow the selection |
| `phone_help_gesture_reference` | OK | Help > Gesture reference via phone-menu; new: 16:41; program · data · preferences; GENERATE · WORLD; Tap selects · hold opens the cartwheel and the card; ‹; GESTURE REFE… |
| `phone_file_new_world` | NOT-REACHED | File > New world via phone-menu; new: Tap selects · hold opens the card; pipeline · seed 4242 |
| `phone_story_timeline` | OK | Story > Timeline via phone-menu; new: CIVIL; settlements · territory · ways · conflicts; TIMELINE · 0 AD; ▴; ◍ |
| `phone_records_factions` | OK | Records > Factions via phone-menu; new: FACTIONS; roster · identity · territory · economy · military; 6 factions  ·  124 255 total settled population  ·  215 sett; Aurel… |
| `phone_assets_library` | OK | Assets > ⧉ Asset library via phone-menu; new: ASSET LIBRARY; Splat channels; Sort: slot order; ▤ Slicer…; ☐ Select · 0; Apply; Export .zip; ✕; FAMILIES; SLOTS; SLOT; TX … |
| `phone_help_about` | OK | Help > About via phone-menu; new: ABOUT; build & platform; Cartalith v.26.11.24-003 (build dc3039230d6f) |
| `phone_navpad` | PRESENT | Zoom in true Reset view true |
| `phone_zoom_to_fit_via_reset_view` | OK | 3.467 -> in 6.318 -> reset 3.467 |
| `phone_map_sheet` | OPEN | labels: 20 km // Tap selects · hold opens the card // MAP // layers · style · annotation // § VIEW FIELD // Showing // Opacity // 100% // § MEASURE // § VISIBLE LAYERS /… |
| `phone_map_sheet_fit_world_press` | PRESSED | zoom 3.987 -> 3.467 (start 3.467) |
| `phone_search_commands_zoom` | RESULTS | new texts: . zoom; 5 of 535 commands · rebuilt on open; MATCHED THE NAME; AUTO ON ZOOM; Selected · Preferences menu; ZOOM; Not selected · Preferences menu; ZOOM TO FIT; … |
| `phone_search_commands_new_seed` | RESULTS | new texts: . New seed; 0 of 535 commands · rebuilt on open; No matches |
| `phone_overflow` | OPEN | rows: 20 km // equirect · zoom 347% · relief · Default // CARTO // 16:41 // ▲ ▮▮ -- // CARTALITH // Rahnashwell · 4242 // ⋮ // Tap selects · hold opens the card // MAP /… |
| `phone_tab_GENERATE` | NOT-FOUND |  |
| `phone_tab_CIVIL` | NOT-FOUND |  |
| `phone_tab_CARTO` | OPEN | labels: 20 km // Tap selects · hold opens the card // MAP // layers · style · annotation // CARTOGRAPHY · STYLE // Presentation only — nothing here marks a generatio // … |
| `phone_tab_STORY` | OPEN | labels: 20 km // STORY // Time · Journeys · Conflicts · Notes // CARTOGRAPHY · STYLE // Presentation only — nothing here marks a generatio // ▤ // MAP // ▦ // CARTO // ➔… |
| `phone_hold_peek_card` | NOTHING | new: |

**phone2** (7 result lines; rows folded into the notes below: 0)

| Row | Result | What was read or seen |
|---|---|---|
| `phone_domain_sheet` | OPEN | labels: 20 km // Tap selects · hold opens the card // GENERATE // pipeline · seed 4242 // 9 // The one act: seed, extent, steering, run -- plus t // § RUN // SEED  91985… |
| `phone_sheet_generate_world` | PRESENT | the domain sheet's GENERATE WORLD button |
| `phone_palette_measure` | OK | armed_tool=measure |
| `phone_rd_measure_actions` | READ | right-dock Measure actions in the tree: Save measurement=in-tree enabled hidden, Copy reading=in-tree enabled hidden, Copy saved as CSV=in-tree disabled hidden, Plan a j… |
| `phone_hold_peek_card` | OPENED | new: River (order 1, 4 km to the sea · rapids 0 · falls 0); Map · cell 128, 32; Inspect river; Trace downstream; Show catchment; Centre view here |
| `phone_domain_fan_hold` | OPENED | new: Tap selects · hold opens the card; ↩ |
| `phone_story_tab` | OPEN | labels: 20 km // STORY // Time · Journeys · Conflicts · Notes // GENERATE · WORLD // Tap selects · hold opens the cartwheel and the car // ▤ // MAP // ⌗ // GENERATE // ➔… |

**Notes on the folded lines and on what the tables show.**

* **G-1 on every form.** The wheel zoomed the map on desktop (1.236 to 1.635) and tablet, as the positive control. Home, 0, keypad 0, =, -, +, keypad +,
  keypad - and End, each alone and with Ctrl, changed the zoom by 0.0000 on the desktop and the tablet. On the desktop no control with the tooltip
  Reset view, Zoom in or Zoom out is on screen (`g1_navpad_controls_visible` ABSENT) and the only row in the eight menus naming "zoom" is `Preferences ▸ Tiled LOD
  Auto on zoom`. The tablet and the phone show the navpad (frames `tablet_02_world`, `tablet_06_ring_open`, `phone_03_navpad`): a zoom out and zoom in pair and a Reset view
  button, and the phone MAP sheet carries Fit world.
* **The command index pointer.** `. zoom to fit` returns one row, "ZOOM TO FIT, View menu"; pressing it changed nothing (desktop 1.6349 to 1.6349, tablet
  1.9837 to 1.9837). `. fit` returns the same row, `. reset view` "No matches". There is no View menu on any form.
* **Dock actions in the index.** `. New seed`, `. Generate roads` and `. Settlement types` returned "No matches"; `. Seed villages` returned the generation
  parameter of that name (group Civ), and `. Print sheet (PDF)` returned the disabled export row with its reason.
* **File ▸ Export** on the desktop lists Player map…, DM / full map…, Export map image…, Print sheet (PDF)… (disabled), VTT battle map (grid + walls)… (disabled),
  Maps, GIS / GeoJSON, World Data and Assets (X-1 and the export rows of 2.1).
* **Window ▸ Context panel** on the desktop lists Inspect, Note, Ask, Pin to the current subject, Follow the selection, a MODULES band of ten modules and Reset panel,
  all enabled. On the phone the same submenu lists five rows (Inspect, Note, Ask (assistant), Pin to the current subject, Follow the selection), no modules
  and no Reset panel, as 1.3 says; Pin reads "Keeps the panel on what it shows now while you select other things. A banner then offers to pin it to the new selection or to follow again", a banner the phone does
  not have, and pressing it (enabled) changed nothing visible (frame `phone_window_context_panel_sub`): X-16.
* **Phone homes seen working** (frames in 7.4): the MENU tab and its eight menus; Help ▸ Gesture reference (phone only); Records ▸ Factions…, Story ▸ Timeline,
  Assets ▸ ⧉ Asset library and Help ▸ About by real taps; the navpad (zoom in twice 3.467 to 6.318, Reset view back to 3.467) and the MAP sheet's Fit world
  (3.987 back to 3.467); the search overlay (`. zoom` lists "ZOOM TO FIT, View menu" among 5 of 535 commands, `. New seed` "No matches"); the domain sheet with its
  palette (Inspect, Measure, Region select) and GENERATE WORLD; Measure armed from that palette draws its line; a hold on the map opens the peek card (River: Inspect river,
  Trace downstream, Show catchment, Centre view here); a hold on the domain tab opens the domain fan. **Not seen:** the ⋮ popover (the tap landed on the MAP sheet), the undo chip,
  the quick drawer, the tool fan.
* **Phone MENU is the desktop's menus.** The first phone pass (a window Windows clamped to 1080 x 1031, which drew the landscape layout) read the MENU root's row counts: File 21,
  Edit 14, Assets 14, Records 14, Story 12, Preferences 34. These equal the walk's headless phone dump and differ from the desktop's only where 1.3 says (Edit 18 on
  the desktop: the four rows Previous and Next context window, Context card and Cartwheel at the pointer; Preferences 32 against 34; Help 6 against 7 with Gesture reference).

### 7.3 Completeness samples

Three samples of **134 function names** in all; each was looked up in this document's text (case-insensitive, ellipsis dropped) and, where
it had no row, at its symbol.

* **Sample A, 66 labels** chosen by eye from the 294 distinct button and row labels in `shell/*.gd` that the audit's text does not contain
  (a regex over `_live(`, `add_item(`, `add_check_item(`, `DccWidgets.action(`, `DccWidgets.chip(` and the window builders). **15 had a row, 51 had none.**
  Had a row: bookmark, welcome, commit to map, eyedropper, stamp, recompute stale, export region, drag, pen double-tap, history popover, grip, ink,
  reverse, contour, save look. Had none: save measurement, copy reading, copy saved as csv, layer properties, delete conflict, open in factions, plan a journey, pop out, fit screen, hide colour paint, convert line art, current look, transfer, claim cells, focus on capital, run belief model, new religion, import csv, use as world default, rename all, connect vault, insert updated section, attach existing, reseed, open project .ctl, don't ask again, go to year, run simulation, delete place, focus camera, ink plan, knowledge search, token counter, hide the assistant chip, show all, scale with zoom, export heightmap, channel atlas, re-scan vault, unlink, make seamless, undo stroke, spacing, smooth, favourites, wave lines, village map, coastal wave, multi-sun, reset all biome, add stop.
  Of the 51, **5 are functions with a home only in a context panel and no row in any menu, card, ring or the index** (Save measurement, Copy reading,
  Copy saved as CSV, Plan a journey from a reading, Delete conflict); they are in 2.16 and in finding G-14. The bookmark action was "found"
  only through the module's name (it has no phone home, G-13). Three more (Layer properties…, Open in Factions…, Hide colour paint) are buttons whose function a
  menu or dock also reaches. The rest are controls inside a window the index lists as one row (Name styles, Vault, Data manager, Faction window, Place editor, Journey
  planner, Asset library, Assistant settings), which 2.16 lists by window.
* **Sample B, 50 functions**: every `func open_*`, `toggle_*`, `show_*`, `run_*`, `export_*`, `import_*` of `app.gd`. **43 are named in the
  audit; 7 are not**: `open_city_viewer` (reached as the card row `civ.open_city_layout`, named there), `open_welcome` (named as "the welcome
  screen"), `toggle_bookmark` (**G-13**), `open_poi_card`, `open_viewer_marker_card`, `open_context_tab_window` and
  `open_journey_planner_with_route` (rows in 2.16).
* **Sample C, 18 keys**: the 7 branches of `app.gd::_unhandled_key_input` (Q key-up, Esc, Backspace, Ctrl+Y, Delete, Menu, Shift+J) and the 11 tool
  letters of `dcc_widgets.gd::_tool_entry` (V M R B S T ⇧T W ⇧R I L). All 18 are in the audit (G-2, G-3, section 2.9). **Windowed on the
  desktop** M, R and V armed Measure, Region and Inspect, and no key changed the zoom (G-1).

**Opus decision on granularity (2026-11-29).** The index as the walk left it was at the right grain for Ruling IA's first
axis (global functions: menu rows, tools, ring slots, card rows, keys, chrome) and too coarse for its second (what the
selected item, domain or object offers). Sample A's 51 misses were not random: 5 were selection-scoped actions in the
right dock with no other home, and most of the rest sat inside windows listed as one row. The selection-scoped actions
are exactly what IA must place, so they now have rows per right-dock context, Context-panel module and tool options bar
(section 2.17); every window's internal actions are listed per window (section 2.18) so a design can see what a window
holds before deciding whether a function belongs inside it. Method: a scan of the 27 window and dialog files and the
panels they host for every literal-labelled `DccWidgets.action`, `chip`, `text_button`, `toggle`, `confirm`, `add_item`
and button `.text`, grouped by builder function, then each builder opened (the scan script is in the Opus evidence
folder). Re-run against Sample A (each label searched in sections 2.x), all 51 of its misses now have a row in 2.13, 2.16,
2.17 or 2.18; the last nine (eight controls: Make seamless, Undo stroke, Favourites, Coastal wave lines, which
"wave lines" and "coastal wave" both name, Village map, Multi-sun lighting, Reset all biome colours, Add stop) were in the CARTO dock, the asset library and the assistant's region
painter, and were added to those rows. Still not enumerated: the 156 parameters (counted), per-item data rows, and the
journey planner view's internals beyond 2.16's row.

Per form, the sampled functions that the audit gives a home on all three forms were checked in 7.2: the menu rows (desktop and tablet by
click and keys, phone under MENU), the tool keys and the ring (desktop and tablet), the card (desktop, tablet; phone by touch-hold), the
right dock's measure actions (desktop and tablet: on screen; phone: in the tree and hidden, G-15), Fit and zoom (desktop none; tablet and phone navpad,
phone MAP sheet) and the command search.

### 7.4 Frames (opened and read; the files are in the evidence folder)

| Form | Frame (under `cartalith-native/docs/evidence/menu-audit-verification-2026-11-29/`) | What it shows |
|---|---|---|
| desktop | `desktop_02_world.png` | a generated world, desktop shell, no zoom chrome on the map |
| desktop | `desktop_03_zoomed.png` | after two wheel notches: the one way to zoom (G-1 positive control) |
| desktop | `desktop_04_find_zoom_to_fit.png` | Find on map, `. zoom to fit`: the pointer row "ZOOM TO FIT, View menu" (the one command that matched) |
| desktop | `desktop_05_find_zoom_pressed.png` | the row pressed: the zoom did not change |
| desktop | `desktop_06_ring_open.png` | the cartwheel opened with Q (CARTO slots: Label, Icon, View, Style; Undo disabled) |
| desktop | `desktop_06b_measure_two_points.png` | Measure, two points: the right dock ACTIONS group (Save measurement, Copy reading, Copy saved as CSV, Plan a journey) |
| desktop | `desktop_08_context_card.png` | the right-click context card |
| desktop | `desktop_10_dom_carto.png` | CARTO: the Context panel shows History and the ramp stops with nothing selected (P-11) |
| desktop | `desktop_file_export_map_image.png` | File > Export > Export map image… |
| desktop | `desktop_assets_asset_library.png` | Assets > Asset library (map hidden while open) |
| desktop | `desktop_records_factions.png` | Records > Factions… |
| desktop | `desktop_story_journey_planner.png` | Story > Journey planner |
| desktop | `desktop_window_3d_view.png` | Window > 3D view |
| tablet | `tablet_02_world.png` | the wide tablet bar (eight menus), rail, docks, navpad bottom right |
| tablet | `tablet_06_ring_open.png` | the cartwheel (touch form, same slots) |
| tablet | `tablet_06b_measure_two_points.png` | Measure on the tablet |
| tablet | `tablet_11_navpad.png` | after the navpad: zoom in twice, then Reset view |
| tablet | `tablet_records_factions.png` | Records > Factions… |
| tablet_short | `tablet_short_02_world.png` | the short bar: ☰ File World Records Story |
| tablet_short | `tablet_short_short_world_seed_and_size.png` | World > Seed & size…: the New world dialog |
| tablet_short | `tablet_short_short_burger_asset_library.png` | the burger: Asset library |
| tablet_short | `tablet_short_short_story_journey_planner.png` | Story > Journey planner |
| phone2 | `phone2_02_domain_sheet.png` | the domain sheet: palette Inspect, Measure, Region select; PIPELINE and SCULPT; GENERATE WORLD |
| phone2 | `phone2_04_measure_points.png` | Measure armed from the sheet palette: the pill, two points and the line; no reading on screen (G-15) |
| phone2 | `phone2_05_hold.png` | a touch-hold on the map: the peek card (River, Inspect river, Trace downstream, Show catchment, Centre view here) |
| phone2 | `phone2_06_domain_fan.png` | a hold on the domain tab: the domain fan |
| phone | `phone_menu_file.png` | MENU > File |
| phone | `phone_menu_window.png` | MENU > Window |
| phone | `phone_window_context_panel_sub.png` | MENU > Window > Context panel: Pin and Follow listed as live rows (X-16) |
| phone | `phone_03_navpad.png` | the navpad: zoom in twice, then Reset view |
| phone | `phone_04_map_sheet.png` | the MAP sheet |
| phone | `phone_05_search_zoom.png` | the search overlay, `. zoom`: five commands, among them ZOOM TO FIT, View menu |
| phone | `phone_phone_help_gesture_reference.png` | Help > Gesture reference (phone only) |
| phone | `phone_phone_records_factions.png` | Records > Factions… |

### 7.5 What the walk got wrong or missed

1. **The tablet is defined by shortest side, not width.** Section 0 said "touch, 900 dp or more wide". `DccTheme.classify` (Rulings EG and EM)
   makes a touch window a tablet only at 900 dp of shortest side when the density is known; the walk's wide (1 280) and short (1 024) tablet dumps
   ran with no `--density`, the legacy aspect rule. Windowed with `--density=1.0`, a 1 280 x 800 window booted as `is_phone=true`. Corrected in
   section 0 and 1.2. The tablet rows themselves held: the windowed 1 280 x 800 and 1 100 x 800 windows (no `--density`) drew the eight-menu bar and
   the five-item short bar the audit describes.
2. **X-12's mechanism was wrong** (the pin key is not disambiguated; Export atlas is never pinnable). Row corrected.
3. **T-8 was wrong** (Preferences has MEMORY, GRAPHICS and TILES & LOD bands, so those paths are right). Row corrected. **Added T-9 and T-10.**
4. **X-2's tooltip claim was wrong**, X-10's "every exported build" was too strong, P-12 and G-7 held only in part (verdict column).
5. **The Find on map `.` scope needs a space.** The legend said "the `.` scope"; `. zoom to fit` finds the pointer row, `.zoom to fit` finds
   "No matches" (windowed, desktop; the index held 504 or 505 commands in different runs).
6. **Missed functions and gaps.** Section 2.16 (25 rows), **G-13** (bookmarks have no phone home) and **G-14** (Delete conflict is single-door).
7. **The commit message of `decf2cb3` counts 17 dead entries; the file has 16** (X-1 to X-16): X-17 is a negative result. Section 4 already said
   16; the message was the stale one.
8. **Counts held.** Menu rows 363, 405, 414 and 388 and the 504 command rows were re-counted from the walk's dump files; the windowed index
   reported 504 commands in one desktop run and 505 in the final one (the one-row difference was not traced).

### 7.6 Not verified, and anything odd

* **No device.** Nothing ran on the OnePlus Pad 3 or the 6T. The tablet is a 1280 x 800 and a 1100 x 800 desktop window with the touch flag,
  not a touchscreen: touch-only features were exercised by pushed `InputEventScreenTouch` events and by mouse where the shell takes it.
* **The doubles' "deliberate" verdicts** are checked only as far as the cited comment or ruling reads that way; a design may still prefer
  one home. Judgements (P-8, P-11, D-4, D-10, D-20, D-21, D-27) were not re-argued.
* **Window internals** (the controls inside the 27 `*_window.gd` and `*_dialog.gd` files) were sampled (2.16), not enumerated.
* **The 38 dock-only actions of G-7** were not recounted; four of them were looked up in the index by search (New seed, Generate roads, Settlement types and Seed villages): three found nothing and "Seed villages" found the same-named generation parameter, not the action.
* **Rows still reading as the walk wrote them** were read, not re-run: the scripted ID-against-dispatcher and `_host.` call checks (X-17).
* **Two anomalies, not findings.** (1) In desktop sessions that pressed the Zoom to fit result of Find on map and used the cartwheel before opening
  menus, a menu popup stopped taking Down and Enter keys (the popup opened, no row highlighted, and with `set_focused_item` Enter still
  did not activate it); with the menu steps run first every row activated. The cause (the search result, the ring, or the harness's event path)
  was not isolated and a mouse click was not tried. (2) On the two touch bars, `File` rows targeted after `New world…` did not activate: on the
  1 280 x 800 tablet all three File rows ended with the New world dialog on screen and the script's row pick returning nothing, and on the short bar
  `File ▸ New world…` did the same when the dialog was already open; the desktop did not show this and every other menu worked on the tablets. Not traced,
  so not recorded as a defect; the File rows were pressed on the desktop (New world…, Change locations…, Export ▸ Export map image…) and only listed under the phone's MENU.
  **Opus trace (section 7.7):** (2) is real in part, and is finding X-19: on a touch bar the File popup does not fit a
  window under about 1 002 dp tall, Godot shifts it over the File button, and the release of the mouse click that
  opened it runs row 0, `New world…`; the Sonnet harness clicked with the mouse in an 800-tall window, so every File
  row it wanted ended on New world. A finger sent through Godot's own touch emulation did not misfire. (1) was not
  re-run: it needs the desktop sequence it describes and no IA input depends on it.
* **Not seen on the phone:** the ⋮ popover (the tap landed on the MAP sheet), the undo chip, the quick drawer and the tool fan. **The Opus pass reached the popover, the drawer and the fan, and the chip as a node whose shown state it could not produce (section 7.7).**

### 7.7 The Opus pass (2026-11-29)

**Model and advisor.** Claude Opus 5.5 at high effort (the brief carried `OPUS-REQUIRED`). The owner's rule names Fable as
the verifier's advisor; **this session had no `advisor` tool**, so no verdict was put to one, and none of the verdicts
below has had a second model's review.

**State read.** `origin/main` at `a2cb7e4d` (which adds the Icon and Pins touch grab, reflected in 2.9), in a separate
worktree. The windowed runs used a scratch copy of that tree's `godot-project` (own `config/name`, empty `APPDATA` and
`LOCALAPPDATA`, own `CARTALITH_CONFIG_PATH`) through a copy of `tools/fennara_drive.py`, under `C:/cw/.win_lock`, with a
`cartalith_godot.dll` built at `a2cb7e4d` (copied from that commit's own worktree, built 17:12, after the last `.rs`
change on `origin/main`, `66b8ba06`). No owner save or setting was read or written; no code changed.

**Forms**, each asserted at boot from `DccTheme.is_phone()` / `is_tablet()` (`MISTAKES.md`): desktop 1600 x 900; tablet
1700 x 1000 `--force-touch --density=1.0` (a real tablet by `DccTheme.classify`); tablet 1600 x 900 `--density=1.0` (the
shortest a known-density tablet can be); the legacy 1280 x 800 with no `--density` (the Sonnet pass's window); phone
450 x 975 `--force-touch --density 1.171875` (384 x 832 dp; the canvas was 450 x 975, scale 1.0).

**Input paths.** Three, logged per step, because they disagreed: (a) a mouse press and release pushed into the viewport
(`device` 0, what the Sonnet harness sent); (b) the push pair a probe usually sends for a finger (`InputEventScreenTouch`
plus the emulated mouse with `device` −1); (c) a finger as the OS hands it to Godot, `Input.parse_input_event` of a
`ScreenTouch`/`ScreenDrag`, with Godot's own `emulate_mouse_from_touch` (on) making the mouse events. Path (c) is the
nearest a desktop gets to a device and is what every phone step used. On the touch bar path (b) failed to open any menu
in the 1700 x 1000 window while (c) opened every one, so (b) is not evidence about menus.

**Re-judged** (verdict in each row, marked **Opus:**): P-12 CONFIRMED (five names, not three), G-7 CONFIRMED (36 labels
re-found in dock code, none a menu row), X-2 and X-10 PARTLY upheld, X-12 CONFIRMED as corrected and widened by X-18, T-8
WRONG upheld, G-15 PARTLY (the reading is reachable, four taps away).

**Spot-checked, adversarially, at their symbols** (22 CONFIRMED rows; all held): D-3, D-5, D-6, D-10 (wider: a third row
titled "Context panel" in `Window ▸ Open windows`), P-3, P-4, P-10, X-5, X-6, X-9, X-15, G-1, G-2, G-8, G-13, G-14, T-1,
T-3, T-4, T-5 (three occurrences, not one), T-6, T-7. Each row names what was opened.

**Anomaly 2 of 7.6 (touch-tablet File rows): traced, finding X-19.** `mvo_file_drive.gd` opened File and then Records with
each input path in three windows, with a listener on every bar popup's `id_pressed` and a backtrace on the New world
dialog's `about_to_popup`:

| Window | File popup rect | (a) mouse click on File | (b) push pair | (c) OS finger | then Down and Enter to Change locations… |
|---|---|---|---|---|---|
| tablet 1700 x 1000 | y 29, 951 tall (below the click at y 25) | popup opens, nothing runs | no popup | popup opens, nothing runs | id 17 runs, storage dialog |
| tablet 1600 x 900 | y −20, 951 tall (over the button) | **release runs id 10, New world…** (backtrace `_press` → `menus._on_file` → `app.open_new_world`) | same as (a) | popup opens, nothing runs | (c): id 17 runs |
| legacy 1280 x 800 | y 0 (a), y −20 (c) | **release runs id 10** | same as (a) | popup opens, nothing runs | (c): id 17 runs |

Records' popup (786 tall) fit every window and never misfired. So the Sonnet pass's "File rows after New world… do not
activate" was its mouse-path harness in an 800-tall window, and under it is a real hazard for a pointer on a touch-class
window under about 1 002 dp tall. Frames `tablet900_os_change_open` (the popup over the bar), `tablet900_m_change_open`
(New world opened by the click that opened File). Anomaly 1 (desktop Down and Enter after the cartwheel) was not re-run.

**G-15 (phone Measure): traced.** `mvo_phone_drive.gd`, phone form, path (c): the domain tab opened the GENERATE sheet,
its palette's Measure cell armed Measure, two taps on the map put 2 points down (`GlobalTools._measure_points`), the right
dock's context became `measure`, and nothing on screen changed but the line (frame `phone_measure_two_taps`). `MENU ▸
Window ▸ Context panel ▸ Inspect` then opened the selection sheet with the reading: Total length 67 km, 1 segment, the
derived rows, Save measurement, Copy reading, Copy saved as CSV (disabled until a save) and Plan a journey (frame
`phone_measure_via_context_panel`); its ✕ closed it. Cause read at the symbols: `right_dock.gd::show_measure` and
`show_region` call `_show_reading()` and `_rebuild()` but not `_show_on_phone()`.

**The four phone surfaces the Sonnet pass did not reach** (phone form, path (c), frames in the Opus evidence folder):

* **⋮ popover** (`dcc_shell.gd::_build_phone_overflow`): three rows, Save project ("—" before a save), Theme (shows
  "dark"; a tap flipped the theme to light, seen when a closing tap landed on it), Close world; all enabled; a tap outside
  closes it. Frame `phone_overflow`.
* **Tool fan** (`tool_fan.gd`): a hold of 400 ms on the armed-tool pill (the strip's MEASURE chip, 114 x 48 at the strip's
  left) and a 60 px slide up opened the half-fan with WORLD's slots N Inspect, E Measure, W Region, S Undo, NW Uplift, NE
  Carve, SE Freehand, SW Paint (hover SW at the slide's end); the lift went sticky (Escape, or a tap on the pill, then closed it), and the run
  ended with Paint armed. Frame `phone_tool_fan_open`. The domain fan (a hold on the domain tab) showed WORLD · GENERATE, CIVIL and
  CARTO and a slide-and-lift on CIVIL switched the domain (frame `phone_domain_fan_open`).
* **Quick drawer** (`quick_drawer.gd`, `quick_bar_phone.gd`): on a fresh settings file there is no grip, and MENU's root
  has no Quick section and no Customise… row (G-16; frame `phone_menu_root_nopins`). One pin stored as the Customise and
  right-click paths store it (set-up, `DccSettings.quick_bar_add`) mounted the grip at the map's left edge (52 x 103 px);
  a tap on it slid the drawer out with "QUICK 1", the pin and Customise… (frame `phone_quick_drawer_open`), and MENU's
  root gained QUICK with the same two rows (frame `phone_menu_root_onepin`). The pin used was `menu:17`, which is how
  X-18 showed itself: the drawer drew "asset packs /Packs, Unavailable" for a pin of Change locations…. Confirmed on
  the desktop bar (`mvo_pin_drive.gd`, frame `desktop_pin_change_locations`). `Preferences ▸ Quick bar…` sits below the
  fold of MENU ▸ Preferences and the scroll the script sent did not move the list, so that row was not pressed on the
  phone (it is in the dumped Preferences rows).
* **Undo chip** (`dcc_shell.gd::_build_phone_undo_chip`): reached as a node and read, **not seen shown**. It is a 52 x 52
  button at the map's lower left whose height follows the strip and the sheet (y 531 to 648 at the peek detent, 326
  with the sheet at half), tooltip "Undo (hold to see what
  it would undo)", hidden while `DccApp.can_undo_any()` is false, which it was after Generate (the generate is the
  history's base, not an undo step). Three attempts to make an undo step with real input did not make one: a CIVIL
  Settlement drop (the selection sheet opened on a hamlet, the settlement count read 215 before and after), a tap on a
  drawn region label in Inspect (no element chips came up), and a CARTO style preset (Natural Vibrant applied, see the
  map chip in frame `phone_undo3_after_preset`, and `can_undo_any()` stayed false: **a style preset is not an undo step**,
  an observation not checked against intent). The chip's shown state, its hold popover and its tap are covered by
  `tools/touch_grab_drive.gd`'s U2 and U3 (`a2cb7e4d`, a planner stop press), not by this pass.

**Completeness.** Section 7.3's decision paragraph and sections 2.17 and 2.18. The scan script is
`menu-audit-opus-2026-11-29/scan_user_actions.py.txt`; its output is `scan_out.txt` beside it.

**Not done.** No device (the Pad 3 and the 6T were not used); path (c) is Godot's own emulation on a desktop, not glass.
Anomaly 1 of 7.6 was not re-run. The X-17 script was not re-run. The style presets of G-7 were not recounted.
`Preferences ▸ Quick bar…` was not pressed on the phone.

**Opus evidence** (`cartalith-native/docs/evidence/menu-audit-opus-2026-11-29/`): the drive scripts (`*.gd.txt`), the
launcher copy, each run's `MV|` lines (`run_*.txt`) and these frames, each opened and read: `tablet900_os_change_open`,
`tablet900_m_change_open`, `legacy_m_new_open`, `phone_overflow`, `phone_measure_two_taps`,
`phone_measure_via_context_panel`, `phone_tool_fan_open`, `phone_domain_fan_open`, `phone_menu_root_nopins`,
`phone_quick_drawer_open`, `phone_menu_root_onepin`, `desktop_pin_change_locations`, and the undo chip frames named
above.
