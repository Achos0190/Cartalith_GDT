extends RefCounted
class_name DccMenus

## The seven program menus (`DCC_SHELL_SPEC.md` §2).
##
## File · Edit · Assets · Data · Preferences · Window · Help -- and nothing
## else. Generate, Simulate, Render and View were menus in the previous shell
## and are workspaces on the domain rail here; that is the structural change
## this revision makes, and the reason there is no eighth entry.
##
## Honesty rule, inherited from the old `main.gd`: an item with no engine
## behind it is added **disabled**, with a tooltip that says what is missing.
## It is never added enabled and silently inert, and never omitted -- the menu
## is also the map of what the port still owes.

const ID_NEW_WORLD := 10  ## File ▸ New world… (Ctrl+N).
const ID_OPEN_PROJECT := 11  ## File ▸ Open project… (Ctrl+O).
const ID_SAVE := 12  ## File ▸ Save project (Ctrl+S).
const ID_SAVE_AS := 13  ## File ▸ Save as… (Ctrl+Shift+S).
## `14` was the one free id in §2.1's block; Autosave is a checkbox item, not
## an action, so it toggles `DccSettings.autosave_enabled()` and re-arms the
## shell's clock rather than doing anything itself.
const ID_AUTOSAVE := 14
const ID_REVERT := 15  ## File ▸ Revert to last save.
const ID_CLOSE := 16  ## File ▸ Close project (Ctrl+W).
const ID_STORAGE := 17  ## Retired by IA-3 (Q3): File ▸ Change locations…, the dialog `ID_PREF_STORAGE` opens. Kept so 17 is never reissued; a stored pin `menu:17` moves to `menu:56` (`DccSettings.PIN_KEY_MOVES`).
const ID_SHOW_ON_DISK := 19  ## File ▸ Show project on disk.
const ID_SHARE_PROJECT := 24  ## File ▸ Share project… (`app.gd::share_project()`): the Android share sheet, or reveal on desktop.
## `File ▸ New world from selection…` -- `ops_bridge.rs::region_new_world`, the
## reference's `#regionNewWorldBtn`. **`18` by the same whole-file grep of
## `^const ID_[A-Z_0-9]* := [0-9]+` its neighbours record making**: §2.1's block
## runs 10-19 and 18 is the one number in it nothing claims, so the row sits in
## its own menu's id range rather than being appended to the 700s.
##
## **Why File, and not a `Region` menu.** This file's own header fixes the bar
## at seven menus "and nothing else" (`DCC_SHELL_SPEC.md` §2), so an eighth is
## not available -- the same argument that put the Markdown vault under Data
## rather than giving it the top-level `▾ VAULT` its canvas drew. Of the seven,
## File already owns every command that decides *which world is open* (New
## world…, Open project…, Recent worlds, Revert, Close project), and that is
## exactly what this does: it replaces the live world with a resample of the
## marquee. Edit was the other candidate and is wrong -- its selection commands
## (Select all, Deselect, Cut/Copy/Paste, Delete) all edit *within* a world,
## and a command that discards the world is not an edit of it. Data was the
## third, because the reference draws this button inside its Region-export
## accordion beside `Refine & export`; it is wrong here because that menu is a
## list of Data-manager routes and this produces no file. File's own signpost
## ("imports live under Data ▸ Import") does not exclude it either: nothing is
## read from disk, the input is the world already open.
##
## **Appended after `Recent worlds`, not inserted under `New world…`,** so no
## row the canvas draws moves. No canvas draws this one, and the owner's rule
## for that case is to derive from the canvases' own vocabulary -- the first
## File band is "get a world into the app", and this is a fourth way to.
##
## **Ruling DY (owner, 2026-11-01) then inserted Generate world under New world…**
## (`_build_generate_world_row()`), which moves Open project… and Recent worlds down
## one row: an owner decision is newer than a canvas. File's signpost now reads
## "imports live under Records ▸ Import" (the menu was Data, then World).
const ID_NEW_WORLD_FROM_SELECTION := 18
## `File ▸ Autosave interval` (§2.1: "Toggle + interval submenu (off, 1, 5,
## 15 min). Default 5 min."). `Off` writes `DccSettings.set_autosave_enabled
## (false)` -- the same bit the `Autosave` check item above it flips, one
## setting with two entry points, exactly as `Storage locations…` is reached
## from both File and Preferences. The three minute values are §2.1's own.
const ID_AUTOSAVE_OFF := 130
const ID_AUTOSAVE_FIRST := 131      ## interval i is ID_AUTOSAVE_FIRST + i
## Autosave interval choices in minutes; rung i of `File ▸ Autosave interval` is
## `ID_AUTOSAVE_FIRST + i`. The values 1/5/15 are `DCC_SHELL_SPEC.md` §2.1's own (its
## "off, 1, 5, 15 min").
const AUTOSAVE_MINUTES: Array[int] = [1, 5, 15]

const ID_UNDO := 20  ## Edit ▸ Undo (Ctrl+Z).
const ID_REDO := 21  ## Edit ▸ Redo (Ctrl+Shift+Z).
## `GUI_GAP_REGISTER.md` **ED-02**. Its own id and not `ID_UNDO`'s: the panel
## and the action are different things, and routing both through one id is the
## shape this shell keeps having to undo.
const ID_DELETE := 77
const ID_DESELECT := 82  ## Edit ▸ Deselect (Ctrl+D).
## The four `Edit` clipboard commands (§2.2), step three of the owner's
## `LARGE_ITEM_RULINGS.md` ruling. `84`-`87` by the same whole-file grep of
## `^const ID_[A-Z_]+ := [0-9]+` its neighbours record making: `78`-`83` were
## taken (`ID_HELP_DOCS`, `ID_LOD_TILE_BORDERS`, `ID_LOD_REFINE_VIEW`,
## `ID_DESELECT` and `83`) and no `*_FIRST` block reaches this range. `81`
## (`ID_LOD_REFINE_VIEW`) was briefly free between its 2026-09-05 retirement
## and its 2026-09-21 restoration (Ruling U, see its own note below) -- it was
## left unallocated rather than recycled for exactly that reason.
const ID_CUT := 84
const ID_COPY := 85  ## Edit ▸ Copy (Ctrl+C); handler `_copy_selection()`.
const ID_PASTE := 86  ## Edit ▸ Paste (Ctrl+V); handler `_paste_clipboard()`.
const ID_SELECT_ALL := 87  ## Edit ▸ Select all (Ctrl+A); handler `_select_all()`, scoped to the active domain.
const ID_UNDO_HISTORY := 121  ## Edit ▸ Undo history… (`open_undo_history()` on the host).
const ID_PREF_UNDO_CLEAR := 22  ## Preferences ▸ Memory ▸ Undo history ▸ Clear undo history now.
## `Edit ▸ Search…` ("Find on map…" until IA-3). Was a `_todo` row (no id, since `_todo` never
## assigns one) claiming "the entity index and its pan-to-hit are both still
## owed" -- `PlaceSearch` (shell/place_search.gd) is that index, built now.
const ID_FIND_ON_MAP := 23

## `Preferences ▸ Memory ▸ Undo history` (PR-11). Budgets, not step counts --
## see the submenu's own comment in `_preferences` for why. 256 MB is
## `undo::DEFAULT_BUDGET_BYTES`; the engine floors any budget at 4 MB.
const UNDO_BUDGETS_MB: Array[int] = [64, 128, 256, 512, 1024]

const ID_ASSET_LIBRARY := 30  ## Assets ▸ Asset library (Shift+A).
const ID_SLICER := 31  ## Assets ▸ Sprite sheet slicer; opens the library window in slicer mode.
const ID_IMPORT_IMAGE := 32  ## Retired by PC-9: the row opened the Asset library under a second name. Kept so 32 is never reissued.
const ID_IMPORT_PACK := 33  ## Assets ▸ Import asset pack .zip…: onto the map AND into the library (AP-1, Ruling CQ Q1).
const ID_OPEN_PACK_LIBRARY := 34  ## Assets ▸ Open pack in library…: into the library only (AP-1).
const ID_PACK_REPORT := 35  ## Assets ▸ Pack report…: the Asset library's report card (AP-2).
const ID_IMPORT_FOLDER := 41  ## Assets ▸ Import folder of art…: a loose, Wonderdraft or unpacked Dungeondraft folder into the library (AP-8).
const ID_COMPARE_PACK := 42  ## Assets ▸ Compare pack with library…: AP-9's diff card, with its three merge choices.
const ID_APPLY_LIBRARY := 36  ## Assets ▸ Apply library to map.
const ID_CLEAR_LIBRARY := 37  ## Assets ▸ Clear library… (destructive; its confirmation is not this row's).
const ID_AP_VALIDATE := 38  ## Assets ▸ Asset pack ▸ Validate pack.
const ID_AP_EXPORT := 39  ## Assets ▸ Asset pack ▸ Export pack .zip… (Ctrl+Shift+P).
const ID_AP_PACK_META := 49  ## Assets ▸ Asset pack ▸ Pack metadata….

const ID_DATA_MANAGER := 40  ## Records ▸ Data manager (the menu was "Data" until SM-1, then "World" until Ruling DY).
## 41 held `Journey planner… ⇧J` until 2026-09-05, when the owner's structural-
## move ruling (`LARGE_ITEM_RULINGS.md`, 2026-09-05 item 4) sent the planner to
## the CIVIL rail node `planner` -- `03-menu-bar.md` §6.4 draws the Data menu as
## five heads and no planner row, and `00-REPLACEMENT-PLAN.md` §1.1 lists
## `Journey planner` as a CIVIL node. `dcc_shell.gd::_on_rail_node_pressed()` is
## the row's replacement and `app.gd::open_journey_planner()` is still the one
## call every entry point makes.
##
## 42/43/44/46 held one id per Data-manager *group* while the dropdown drew one
## row per group. It now draws one row per route (see `_data()`), so the group
## ids are gone and `ID_DATA_ROUTE_FIRST` below replaces them. Left out rather
## than left dangling: an unused id in a menu file is how a row ends up wired
## to the wrong thing later. 41 is left out for the same reason.
const ID_TRAVEL_LIBRARY := 48
## Travel library…'s shipped accelerator (Shift+L), the default `_bind_accelerator` falls back to; one constant so the
## dock button's caption (`travel_library_key_suffix`) shows the same key the row is bound to (Ruling IK, D-6).
const TRAVEL_LIBRARY_ACCEL := KEY_MASK_SHIFT | KEY_L

## " (Shift+L)" -- the key Story ▸ Travel library… is bound to NOW, rebinds included -- or "" on touch, where
## `DccTheme.key_hint` hides key hints. D-6 (Ruling IK): dock labels and footers read the live binding instead of
## writing a literal "(⇧L)" that a rebind would make wrong. Never returns "()".
static func travel_library_key_suffix() -> String:
	var accel := DccSettings.shortcut_binding(DccSettings.SHORTCUT_CONTEXT_MENU, ID_TRAVEL_LIBRARY, TRAVEL_LIBRARY_ACCEL)
	var hint := DccTheme.key_hint(DccTheme.key_name(accel)) if accel != 0 else ""
	return " (%s)" % hint if hint != "" else ""
const ID_VAULT := 45  ## Records ▸ Markdown vault… (overview, no entity scope; Ctrl+Shift+V since PC-9).
const ID_WORLD_DATA := 47  ## Records ▸ World data tables….
const ID_NAME_STYLES := 736  ## Records ▸ Name styles… (Ruling FZ).
## `TOWN_LAYOUT_SAVE_SCOPE.md` §6, Ruling HA Q7: the frozen towns' bulk commands (Records ▸ TECHNICAL), which the command
## index lists because it walks this menu.
const ID_SETTLEMENT_TYPES := 739  ## Records ▸ RULES ▸ Settlement types… (IA-3, P-4): `app.open_settlement_types()`.
const ID_GENERATION_RULES := 740  ## Records ▸ RULES ▸ Generation rules… (IA-3, P-3): `GenerationRulesWindow.open()`.
const ID_EXPORT_PRINT_SHEET := 742  ## File ▸ Export ▸ Print sheet (PDF)… (Ruling JV): `app.open_export_dialog("", "pdf")`.
const ID_LABEL_MANAGER := 741  ## Records ▸ Label manager… (Ruling JK, `LABEL_MANAGER_SCOPE.md` Q1): `app.open_label_manager()`.
const ID_CHECK_FROZEN_TOWNS := 737  ## Records ▸ Check frozen towns….
const ID_RELAY_FROZEN_TOWNS := 738  ## Records ▸ Re-lay all frozen towns….
## SM-1 (`STORY_MENUS_PROPOSAL.md` §3.2, Ruling CK): Records ▸ RECORDS ▸ Places… (World ▸ until Ruling DY),
## which opens CIVIL ▸ Settlements (`DccShell.select_domain_category`). 721 and
## 722 were unused (`grep ":= 72"` over `shell/`, 2026-10-18).
const ID_PLACES := 721
## SM-1: World ▸ RECORDS ▸ Timeline -- CIVIL ▸ Timeline plus the timeline bar
## (`_open_timeline()`). Its own id rather than Story's (`ID_STORY_TIMELINE`)
## because only Story's row carries the accelerator, and `_bind_accelerator`
## keys a rebind by id.
## Retired by PC-9 (the row became a signpost, which IA-3 removed). Kept defined, never
## reissued (`_storymenus_probe.gd` names it; a pin `menu:722` reads 'not in this build').
const ID_WORLD_TIMELINE := 722
## SM-2 (`STORY_MENUS_PROPOSAL.md` §3.3, Ruling CK): the Story menu's command
## rows. 723-728 were unused (`grep -rn ":= 72"` over `shell/`, 2026-10-18,
## found only 720-722). The readout takes no id; the three rows SM-2 drew
## disabled got theirs when SM-5/SM-6 built them (731-733, below).
const ID_STORY_TIMELINE := 723  ## Story ▸ TIME ▸ Timeline (Ctrl+Shift+T).
const ID_STORY_POLITICAL := 724  ## Story ▸ Political history of this place… (…of the selection once the Context panel has Inspect, PC-4).
const ID_STORY_FACTION_HISTORY := 725  ## Story ▸ Faction history….
const ID_STORY_JOURNEY_PLANNER := 726  ## Story ▸ JOURNEYS ▸ Journey planner (Shift+J is `app.gd`'s key).
const ID_STORY_DRAW_CONFLICT := 727  ## Retired by IA-3 (Q6): Story ▸ Draw a conflict. Kept so 727 is never reissued; a pin `menu:727` moves to `tool:conflict`.
const ID_STORY_NOTES_HERE := 728  ## Story ▸ NOTES ▸ Notes for this place (Ctrl+Shift+N; Note for the selection once the Context panel has Note, PC-5).
## SM-3 (`STORY_MENUS_PROPOSAL.md` §3.1, Ruling CK): File ▸ Export ▸ FOR THE
## TABLE's two presets over `export_dialog.gd`. 729 and 730 were unused
## (`grep -rn ":= 7[23]"` over `shell/`, 2026-10-18).
const ID_EXPORT_PLAYER := 729  ## File ▸ Export ▸ Player map… (Ctrl+Shift+E).
const ID_EXPORT_DM := 730  ## File ▸ Export ▸ DM / full map….
## SM-5 and SM-6 (`STORY_MENUS_PROPOSAL.md` §3.2, §3.3 and §5, Ruling CK): the
## three rows SM-1/SM-2 drew disabled. 731-733 were unused (`grep -rn ":= 73"`
## over `shell/`, 2026-10-18, found only 730). Places without notes… is one id
## on Records ▸ RECORDS (World ▸ until Ruling DY); Story ▸ NOTES carries a signpost
## to it since PC-9 (finding M3).
const ID_PLACES_WITHOUT_NOTES := 731  ## Records ▸ Places without notes….
const ID_SAVED_JOURNEYS := 732  ## Story ▸ JOURNEYS ▸ Saved journeys….
const ID_CONFLICTS_LIST := 733  ## Story ▸ CONFLICTS & CAMPAIGNS ▸ Conflicts….
## SM-7 (`STORY_MENUS_PROPOSAL.md` §3.4, Ruling CK): Window ▸ Session mode
## (Ctrl+Shift+M). 734 was unused (`grep -rn ":= 73[4-9]"` over `shell/`,
## 2026-10-18, no hits).
const ID_WIN_SESSION_MODE := 734
## 3D-1 (`3D_VIEWPORT_SCOPE.md` §3.14 and §4): Window ▸ 3D view and the
## 3D capability submenu. 800-806 were unused (the highest id in this file was
## 734, and no `_FIRST` span reaches 800: 620-623, 630-636, 640 + saved layouts).
const ID_WIN_VIEW_3D := 800
## The gate script, preloaded rather than reached by its `class_name`, so these
## rows work in a tree whose `.godot` class cache predates 3D-1 (a new
## `class_name` needs an import pass to register; `CLAUDE.md`'s
## `project.godot` note).
const View3DGate := preload("res://shell/view3d_gate.gd")
const View3DScript := preload("res://shell/view3d.gd")   ## no `class_name` there; the HEIGHT range constants for Preferences ▸ 3D height
const ID_VIEW3D_RETEST := 801  ## Window ▸ 3D capability ▸ Re-test 3D.
const ID_VIEW3D_FORCE_AUTO := 802  ## Window ▸ 3D capability, FORCE TIER band: Automatic (as measured).
const ID_VIEW3D_FORCE_FIRST := 803  ## Window ▸ 3D capability, FORCE TIER band: tier t is +t (803-806).
## The standalone browse-and-edit row (owner request, 2026-09-21): opens
## `vault_window.gd` with no entity/kind scope at all, via `open_vault_browse()`
## -- a second destination alongside `ID_VAULT`'s one, so it needs its own id.
const ID_VAULT_BROWSE := 716
## One id per Data-manager route, route i of `ROUTES` at 400 + i (`_add_route_rows()`),
## and `_on_data()` claims only that run. It is NOT above every other id
## in this file (it once said so): the World popup itself carries
## `ID_VAULT_BROWSE` (716), which an open-ended `id >= 400` check silently ate.
## The routes sit in World's Import ▸ and Sources & validation ▸ submenus and,
## since SM-3, File ▸ Export ▸; each one is its own destination rather than a
## group's first.
const ID_DATA_ROUTE_FIRST := 400
## Data-manager route ids in `ROUTES` order, index-parallel to the `ID_DATA_ROUTE_FIRST +
## i` rows; filled once by `_add_route_rows()`.
var _data_route_ids: Array[String] = []

const ID_PREF_GPU := 50  ## Preferences ▸ Performance ▸ GPU acceleration (check item).
const ID_PREF_THEME_DARK := 51  ## Preferences ▸ Theme ▸ Dark.
const ID_PREF_THEME_LIGHT := 52  ## Preferences ▸ Theme ▸ Light.
const ID_PREF_QUALITY := 53  ## Id 53, reserved for a render-quality row; nothing in this file uses it (the Render quality submenu is addressed by tier index) -- intent unverified, left defined so 53 is not reissued.
const ID_PREF_UNITS_KM := 54  ## Preferences ▸ Units ▸ kilometres.
const ID_PREF_UNITS_MI := 55  ## Preferences ▸ Units ▸ miles.
const ID_PREF_STORAGE := 56  ## Preferences ▸ Storage locations…, the storage dialog's one menu home since IA-3 (Q3).
const ID_PREF_THEME_SYSTEM := 58  ## Preferences ▸ Theme ▸ Follow system.
const ID_PREF_CLEAR_CACHES := 59  ## Preferences ▸ Clear caches….
## CM-4 residual (`OUTSTANDING_WORK.md`, `MAP_CONTEXT_SCOPE.md` §7.1):
## `DccSettings.dominant_hand()` was stored with no Preferences row to set it.
## 717/718 are free -- the highest ID this file used was 716
## (`ID_VAULT_BROWSE`), and 714 is the one earlier freed slot
## (`ID_TABLET_TOGGLE_THEME`'s own note above), already spoken for by a live
## row rather than sitting open.
const ID_PREF_HAND_LEFT := 717
## MS-1 S5: Preferences ▸ UI scale ▸ 100 % · 125 % · 150 % · 200 % (touch builds, and the PC since Ruling JJ). 930-933 were free.
const ID_PREF_UI_SCALE_100 := 930
const ID_PREF_UI_SCALE_125 := 931
const ID_PREF_UI_SCALE_150 := 932
const ID_PREF_UI_SCALE_200 := 933
const ID_PREF_UI_SCALE_OS := 937  ## Ruling JJ: Preferences ▸ UI scale ▸ Follow Windows (the PC only; 934-936 were taken).
## Preferences ▸ Text size (owner request 2026-12-07): five radio rows 952-956, one per `DccSettings.TEXT_SIZES` entry, in order;
## free by grep of `shell/` (950-951 are the stylus rows, 960+ the pen link).
const ID_PREF_TEXT_SIZE_FIRST := 952
const ID_PREF_HAND_RIGHT := 718  ## Preferences ▸ Handedness ▸ Right.
## SH-3 (Ruling EE, standard stylus input): Preferences ▸ Stylus. 940-949 are this submenu's; grepped for 94x across
## `shell/` before taking them (an id must be free everywhere, `78` was once issued twice).
const ID_PREF_PEN_DRAWS := 940  ## Preferences ▸ Stylus ▸ Pen draws, finger pans.
const ID_PREF_CURVE_SOFT := 941  ## Preferences ▸ Stylus ▸ Pressure curve ▸ Soft (SH-4).
const ID_PREF_CURVE_LINEAR := 942  ## ... Linear (the identity, the default).
const ID_PREF_CURVE_FIRM := 943  ## ... Firm.
## Comfortable maximum, 100 % to 50 % in steps of 10 (`StylusInput.PRESSURE_MAX_CHOICES`, same order).
const ID_PREF_MAX_100 := 944
const ID_PREF_MAX_90 := 945
const ID_PREF_MAX_80 := 946
const ID_PREF_MAX_70 := 947
const ID_PREF_MAX_60 := 948
const ID_PREF_MAX_50 := 949
const ID_PREF_TILT := 950  ## Preferences ▸ Stylus ▸ Tilt shapes the brush (SH-5).
const ID_PREF_TESTER := 951  ## Preferences ▸ Stylus ▸ Stylus tester… (SH-9).

## Ruling EK, Preferences > Stylus > Pen link (Stylo 2). 960-962 are switches; 963 is the status row (disabled);
## double-tap rows are 970 + kind*10 + action (action 0-3 fixed, 4-9 the first six quick-bar pins), slide rows
## 1000 + kind*10 + action. Grepped for 96x, 97x, 98x, 99x and 10xx across `shell/` before taking them.
const ID_PEN_LINK_ON := 960
const ID_PEN_SLIDE_FLIP := 961
const ID_PEN_CHIP := 962
const ID_PEN_STATUS := 963
const ID_PEN_TAP_BASE := 970
const ID_PEN_SLIDE_BASE := 1000
## Ruling EM item 3, Preferences > Stylus > Pressure controls: 1030 + kind*3 + choice (kind 0 sculpt, 1 paint; choice
## index into `DccSettings.PRESSURE_CHOICES`; kind 2 colour, Ruling EQ item 1). Ids 1030..1038.
## Grepped for 103x across `shell/` before taking them; slide rows end at 1029.
const ID_PRESSURE_CTRL_BASE := 1030
## `Data ▸ Factions…` (FH-1, `FACTION_HUB_DESIGN.md` §4). 719 is the next id
## after 717/718 above -- grepped this whole file for 719 before taking it,
## the same whole-file check every neighbouring block records (an id must be
## free everywhere, not just in its own popup: `78` was once issued twice).
const ID_FACTIONS := 719
## `File ▸ Export ▸ Export map image…` (`EXPORT_SCOPE.md` §7 E5; Data ▸ until SM-1, World ▸ until SM-3): opens
## `shell/export_dialog.gd`. 720 is the next id after 719; grepped this whole
## file for `720` before taking it (2026-10-13), as the block above records.
const ID_EXPORT_MAP_IMAGE := 720
## Disabled-row reasons for `Export map image…`, refreshed on `about_to_popup`.
const EXPORT_MAP_IMAGE_TIP := "One flat PNG of the whole map, 2K to 32K, with the overlays you pick (settlements down to towns by default), written off the main thread with progress and cancel."
## Ruling JV: the Print sheet (PDF) row's tooltip.
const EXPORT_PRINT_SHEET_TIP := "One printable page (A4, A3, A2 or Letter) as a PDF: the map at about 300 dpi with a title, the date, its scale, a scale bar and a biome legend."
const EXPORT_MAP_IMAGE_NO_WORLD := "No world yet. Generate or open one, then export it."
const EXPORT_MAP_IMAGE_BUSY := "A generation is running. The export snapshots a finished world; wait for it to finish."
const EXPORT_MAP_IMAGE_NO_API := "This version of the app can't do that yet -- an update is needed to add it (the engine has no export_session_begin)."

const ID_WIN_LEFT := 60  ## Window region toggle: Left dock.
const ID_WIN_RIGHT := 61  ## Window region toggle: Right dock, titled Context panel on every form factor from PC-4 (`_region_label()`).
const ID_WIN_TIMELINE := 62  ## Window region toggle: Timeline.
const ID_WIN_STATUS := 63  ## Window region toggle: Status bar.
const ID_WIN_RAIL := 64  ## Window region toggle: Domain rail.
const ID_WIN_RESET := 65  ## Window ▸ Reset layout.
const ID_WIN_DIAG_OVERLAY := 66  ## Window ▸ Diagnostics overlay (Shift+D, check item).
## IA-4 (Ruling IK, audit G-1, P-7): Window ▸ MAP VIEW's four new rows. 67-69 and 79 were free (`grep -rnE` for each
## value over `shell/`, 2026-11-29). Ctrl+0, Ctrl+= and Ctrl+- were free too: no `KEY_0`, `KEY_EQUAL` or `KEY_MINUS`
## anywhere in `shell/` before these rows.
const ID_WIN_FIT_WORLD := 67  ## Window ▸ MAP VIEW ▸ Fit world (Ctrl+0): `ViewportHost.reset_view()`, the navpad's ⌖.
const ID_WIN_ZOOM_IN := 68  ## Window ▸ MAP VIEW ▸ Zoom in (Ctrl+=): `zoom_step(ZOOM_BUTTON_STEP)`, the navpad's +.
const ID_WIN_ZOOM_OUT := 69  ## Window ▸ MAP VIEW ▸ Zoom out (Ctrl+-): `zoom_step(1 / ZOOM_BUTTON_STEP)`, the navpad's −.
const ID_WIN_LAYERS := 79  ## Window ▸ MAP VIEW ▸ Layers…: the map's Layers button's own signal, so the popover opens once.

## `Preferences ▸ Tiles & LOD ▸ Tile size` -- §2.5's "256/512/1024".
const ID_LOD_TILE_FIRST := 140      ## size i is ID_LOD_TILE_FIRST + i
## Tile edge lengths in pixels for `Tile size`; rung i is `ID_LOD_TILE_FIRST + i`.
## Source: `DCC_SHELL_SPEC.md` §2.5, "256/512/1024".
const ATLAS_TILE_SIZES: Array[int] = [256, 512, 1024]
## `Preferences ▸ Tiles & LOD ▸ Tile size · LOD levels ▸ LOD levels` --
## §2.5's "levels 0-8". Depth d is ID_LOD_LEVEL_FIRST + d.
const ID_LOD_LEVEL_FIRST := 150   ## depths 0..8 occupy 150-158
const ID_LOD_MODE_AUTO := 160  ## Tiled LOD ▸ Auto on zoom (radio).
const ID_LOD_MODE_MANUAL := 161  ## Tiled LOD ▸ Manual (radio).
const ID_LOD_ENTER_NOW := 162  ## Tiled LOD ▸ Enter deep detail now.
const ID_LOD_LEAVE_NOW := 163  ## Tiled LOD ▸ Leave deep detail.
## `Preferences ▸ Graphics ▸ Lighting rig defaults`. Four ladders, spaced 20
## apiece so a longer rung list cannot collide with the next ladder.
const ID_LIGHT_AZ_FIRST := 170
const ID_LIGHT_ALT_FIRST := 190  ## First id of the sun-altitude ladder; rung i is this + i (`LIGHT_ALT_STEPS`).
const ID_LIGHT_AMB_FIRST := 210  ## First id of the ambient-relief ladder (`LIGHT_AMB_STEPS`).
const ID_LIGHT_NUM_FIRST := 230  ## First id of the relief-light-count ladder (`LIGHT_NUM_STEPS`).
const ID_LIGHT_RESET := 250  ## Lighting rig defaults ▸ Use the engine's own rig.
const ID_LOD_CLEAR_ATLAS := 149  ## Atlas cache ▸ Clear atlas cache now….

const ID_HELP_DOCS := 78  ## Help ▸ Documentation (opens `_docs_dir()` in the OS shell).
const ID_HELP_CREDITS := 70  ## Help ▸ Credits & academic principles.
const ID_HELP_ABOUT := 71  ## Help ▸ About.
const ID_HELP_SHORTCUTS := 72  ## Help ▸ Keyboard reference… (read-only; "Keyboard shortcuts…" until PC-9).
const ID_HELP_GEN_INFO := 73  ## Help ▸ Generation info….
const ID_HELP_GESTURES := 919  ## Help ▸ Gesture reference… (phone only; MS-4, Ruling DX Q13, mobile-shell draft 09). 919 is free in `shell/`.
## `LARGE_ITEM_RULINGS.md`'s ruling on `Report an issue` -- see `_help()`
## below. Not slotted into 70-83 with its Help siblings: that neighbourhood is
## already fully booked (`74-76` are the LOD-debug trio, `77`/`80-83` belong to
## other menus entirely -- see the block comment a few lines down on why `78`
## and this file's own `_FIRST` blocks all get grepped for collisions before a
## number is picked). A fresh 700, the same way 500 and 600 were: nothing
## else in this file is within reach of it, including `ID_WIN_LAYOUT_FIRST`
## (640 + however many saved layouts a user has, the one open-ended range a
## nearby fixed number could actually collide with).
const ID_HELP_REPORT := 700
## `Preferences ▸ Tiles & LOD ▸ Chunk debug overlay` -- the reference's
## `lodDbgSeg` trio (line 1266). Named `ID_HELP_*` while the submenu lived
## under Help; renamed with it when §2.5's own placement was restored.
const ID_LOD_DBG_GRID := 74
const ID_LOD_DBG_COLORS := 75  ## Chunk debug overlay ▸ Colors (check item).
const ID_LOD_DBG_LABELS := 76  ## Chunk debug overlay ▸ Labels (check item).
## 80/81, not 78/79: `ID_HELP_DOCS` already holds 78. Godot dispatches
## `id_pressed` per PopupMenu, so two popups sharing an id do not cross-fire --
## but `get_item_index(id)` does not know that, and a probe or a later reader
## looking a row up by number would find the wrong menu's. Cheap to avoid.
const ID_LOD_TILE_BORDERS := 80
## `Atlas cache ▸ Refine detail for the current view`. Left this submenu
## 2026-09-05 for the WORLD tool-options bar (`LARGE_ITEM_RULINGS.md` item 4)
## and returned here 2026-09-21 (Ruling U): the 2026-09-07 design canvas never
## drew it on the WORLD bar -- its GENERATE panel states atlas/LOD work
## belongs under Preferences ▸ Tiles & LOD, and `03-menu-bar.md` §6.5's TILES
## & LOD block draws it here, not there. The pass itself
## (`refine_current_view()`) never moved and never went private again; the
## presser is this submenu's own `id_pressed` handler now, not
## `app.gd::_tool_options_generate()`.
const ID_LOD_REFINE_VIEW := 81
## Was 82 until 2026-11-29, which is also `ID_DESELECT` (audit X-12/X-18: two constants on one value; the
## assistant had to pick a name per row). 89: free by `grep -E '^const ID_' shell/menus.gd`, and no `*_FIRST`
## block reaches it. Never pinnable (its popup's open handler is unsafe), so no stored pin key named it.
const ID_LOD_EXPORT_ATLAS := 89  ## Atlas cache ▸ Export atlas….
const ID_LOD_IMPORT_ATLAS := 83  ## Atlas cache ▸ Import atlas….
## `Atlas cache ▸ Refine viewshed for the current view` (Ruling AT,
## 2026-09-24): the manual "recompute and refine" visibility pass over the
## current view only, saved with the project. `88` by a whole-file grep of
## `^const ID_[A-Z_]+ := [0-9]+`: `84`-`87` are the Edit clipboard block and
## nothing between `87` and `121` was taken.
const ID_LOD_REFINE_VIEWSHED := 88

## §2.3's `Assets ▸ Landmark types…` row. Ruling EH item 2 (2026-11-08) replaced the three-level cascade
## (`design/landmark-generation/LANDMARK_UI_DESIGN.md` §6) with this one row, which opens
## `landmark_types_window.gd`. Its old ids went with it: `500`-`502` (icons, labels, hand) are the window's
## own buttons now, and `510`+ (one "Open <family> in the dock" per family) its per-family buttons. The row takes a FRESH id,
## `503`, never a retired one: a saved quick-bar pin stores the action id, so reusing `500` (the old Landmark
## icons row) would have turned an old pin into a different command silently. `500`-`502` and `510`-`573`
## stay unissued.
const ID_LM_TYPES := 503

## The 2026-08-31 `UNWIRED_FUNCTIONS.md` batch. A fresh 600 block, allocated
## above everything else the way the 500 block was: `ID_DATA_ROUTE_FIRST`'s run
## is fourteen long (400-413) and the retired `ID_LM_FAMILY_FIRST`'s was one per landmark
## family (Ruling EH item 2 removed it), so 600 clears both with room to spare. Grepped the whole file for
## every `ID_`/`_FIRST` value before picking it -- `78` was issued twice once
## (`ID_HELP_DOCS` and what is now `ID_LOD_TILE_BORDERS`), and this file's own
## note on that says why a number must be free everywhere, not just in its own
## popup.
const ID_EDIT_RESET_PARAMS := 600
const ID_PREF_GPU_RETRY := 601  ## Preferences ▸ Performance ▸ Try the GPU again.
const ID_WIN_SAVE_LAYOUT := 602  ## Window ▸ Layouts ▸ Save layout as….
const ID_WIN_FORGET_LAYOUT := 603  ## Window ▸ Layouts ▸ Forget layout….
## PR-15's third unit. `ID_PREF_UNITS_KM`/`_MI` (54/55, above) were reserved
## before either was ever wired to anything; 604 is free -- grepped the whole
## file for every `ID_`/`_FIRST` value before picking it, the same check this
## file's own note on `78` being issued twice says to make.
const ID_PREF_UNITS_NMI := 604
## `Preferences ▸ Keyboard shortcuts…` (PR-16/HE-02). 605 is free by the same
## whole-file grep the neighbours above record making.
const ID_PREF_SHORTCUTS := 605
## `Preferences ▸ Assistant…` (LLM-2, `LLM_ASSISTANT_SCOPE.md` s.6). 900 is free: grepped
## the whole file for every `ID_`/`_FIRST` value, the highest of which is 806 (the 3D tiers).
const ID_PREF_ASSISTANT := 900
## LLM-3: Story ▸ NOTES' assistant row opens the prose and Vault assistant (`LlmAssistantWindow`): "Ask the
## assistant about the selection", Ctrl+J, the Context panel's Ask tab, since PC-6 built it ("Assistant panel…"
## before);
## 900 above is its SETTINGS (Preferences ▸ Assistant…). 901 was unused (`grep -rn ":= 90"` over `shell/`, 2026-10-25).
const ID_STORY_ASSISTANT := 901
## CQ-3: `Preferences ▸ Quick bar…` opens the Customise window for the pinned commands
## (`CUSTOM_QUICK_BAR_SCOPE.md` s.3.5). 902 was unused (`grep -n ":= 90" shell/menus.gd`, 2026-10-26).
const ID_PREF_QUICK_BAR := 902
## PW-1: `Preferences ▸ Open panels in their own window` (`POPOUT_WINDOWS_SCOPE.md` s.4, Ruling DK).
## 903 was unused (`grep -rn "903" shell/*.gd`, 2026-10-26).
const ID_PREF_POPOUT := 903
## `Preferences ▸ Brush edge sliders` (tablet; `MAP_CONTEXT_SCOPE.md` s.7.3). 904 was unused (`grep -rn -E "\b904\b" shell/*.gd`, 2026-11-17).
const ID_PREF_EDGE_SLIDERS := 904
const ID_PREF_TRACE_OFF := 906  ## Preferences ▸ Diagnostic trace ▸ Off (TR-4).
const ID_PREF_TRACE_INFO := 907  ## ... Info.
const ID_PREF_TRACE_DEBUG := 908  ## ... Debug.
const ID_PREF_RESET_SETTINGS := 905  ## Preferences ▸ Reset to default settings… (owner, 2026-11-21, F40).
## Node name of `Preferences ▸ Application` (Ruling JQ item 1), the submenu holding the APPLICATION band.
const APP_PREFS_NODE := "AppPrefs"
## Node name of `Preferences ▸ Performance` (Ruling JT item 3), the submenu holding the PERFORMANCE band.
const PERF_PREFS_NODE := "PerfPrefs"
## Ruling JT item 3 follow-up (2026-12-08): the TILES & LOD band's four rows (Tiled LOD, Tile size, Atlas cache, Chunk
## debug overlay) live in this submenu so Preferences fits at UI scale 150 % (see `_preferences`).
const TILES_PREFS_NODE := "TilesLodPrefs"
## PC-9's rows (`PC_SHELL_PROPOSAL.md` §3.8, §3.9; mockup `design/mobile-shell-2026-10-31/Shell.dc.html`'s
## desktop menus). 910-918 were unused, measured 2026-11-01 at `a38e0ac`: no `ID_` constant in this
## file is above 903 (`grep -n -E '^const ID_[A-Z_0-9]+ := 9[0-9]{2}' shell/menus.gd` lists 900-903
## only), `grep -rn -E ':= 91[0-9]\b' shell/` finds nothing, and none of the generated spans that
## `command_index.gd::_is_dynamic_id()` names reaches 900 (the highest is the layouts' 640-671).
## Each is a command identity: a rebind (`DccSettings.shortcut_binding`) and a quick-bar pin
## (`menu:<id>`) are keyed by it, so none may ever be reissued to a different command.
const ID_EDIT_SELECT_BACK := 910  ## Edit ▸ Previous selection (Alt+←); live from PC-1.
const ID_EDIT_SELECT_FORWARD := 911  ## Edit ▸ Next selection (Alt+→); live from PC-1.
const ID_EDIT_CONTEXT_CARD := 912  ## Edit ▸ Context card (Shift+F10); the key moved here from `app.gd` (§3.9, M8).
const ID_EDIT_CTX_BACK := 935  ## Edit ▸ Previous context window (Ctrl+[): Back along the context windows' trail (`context_nav.gd`).
const ID_EDIT_CTX_FORWARD := 936  ## Edit ▸ Next context window (Ctrl+]): Forward along it.
const ID_EDIT_CARTWHEEL := 913  ## Edit ▸ Cartwheel at the pointer (Q); the key moved here from `app.gd` (§3.9, M8).
const ID_WIN_CTX_INSPECT := 914  ## Window ▸ Context panel ▸ Inspect (Ctrl+1); live from PC-4.
const ID_WIN_CTX_NOTE := 915  ## Window ▸ Context panel ▸ Note (Ctrl+2); live from PC-5.
const ID_WIN_CTX_ASK := 916  ## Window ▸ Context panel ▸ Ask (assistant) (Ctrl+3); live from PC-6.
const ID_WIN_CTX_PIN := 917  ## Window ▸ Context panel ▸ Pin to the current subject; live from PC-4.
const ID_WIN_CTX_FOLLOW := 918  ## Window ▸ Context panel ▸ Follow the selection; live from PC-4.

## Ruling DY (owner, 2026-11-01; `PC_SHELL_PROPOSAL.md` PQ1 and its follow-up): the Context panel is modular,
## "tabs you arrange", and these are the rows of Window ▸ Context panel ▸ MODULES, one per module the owner
## chose, plus Reset panel (`05_menus_window.gd::CTX_MODULES`). 919 is mobile-shell draft 09's
## (`ID_HELP_GESTURES`). 920-930 were unused, measured 2026-11-01 at `3099309`: `grep -n -E '^const
## ID_[A-Z_0-9]+ := 9[0-9]{2}' shell/menus.gd` still lists 900-903 only, `grep -rn -E ':= 9[2-3][0-9]\b'
## shell/ drafts/` finds nothing, and `command_index.gd::_is_dynamic_id()`'s spans end below 700. The same
## rule as 910-918: a command identity, never reissued. Each module row is a check row once its module is built,
## so `command_index.gd::_why_not_pinnable()` leaves it unpinnable ("A check or radio row …"); the ids are
## still what a rebind is keyed by.
const ID_WIN_CTX_MOD_HISTORY := 920  ## Window ▸ Context panel ▸ MODULES ▸ History (check); live with its module.
const ID_WIN_CTX_MOD_ECONOMY := 921  ## … ▸ Economy (check); live with its module.
const ID_WIN_CTX_MOD_MILITARY := 922  ## … ▸ Military (check); live with its module.
const ID_WIN_CTX_MOD_FAITH := 923  ## … ▸ Faith, culture & relations (check); live with its module.
const ID_WIN_CTX_MOD_TERRITORY := 924  ## … ▸ Territory (check); live with its module.
const ID_WIN_CTX_MOD_CITY := 925  ## … ▸ City layout (check); live with its module.
const ID_WIN_CTX_MOD_HERE := 926  ## … ▸ Here (check); live with its module.
const ID_WIN_CTX_MOD_ROUTES := 927  ## … ▸ Routes & journeys (check); live with its module.
const ID_WIN_CTX_MOD_LINKS := 928  ## … ▸ Links (check); live with its module.
const ID_WIN_CTX_MOD_RECENT := 929  ## … ▸ Recent & bookmarks (check); live with its module.
## Was 930 in draft 01; MS-1 S5 shipped `ID_PREF_UI_SCALE_100` as 930 first (2026-11-07), so this row moved
## to 934 before either id reached a user: free by `grep -rnE ':= 9[3-9][0-9]' shell/ drafts/` (930-933 are UI
## scale's), and no rebind or pin can name it yet.
const ID_WIN_CTX_RESET := 934  ## Window ▸ Context panel ▸ Reset panel (back to Inspect · Note · Ask); live from PC-4.
const ID_RESET_STAGE_FIRST := 610   ## stage i is +i; `STAGES` is ten long (610-619)
const ID_GFX_EXAG_FIRST := 620      ## rung i is +i (620-622)
const ID_GFX_EXAG_ENGINE := 623  ## Relief exaggeration ▸ Use the engine's own value.
## 625-626 were Preferences ▸ Graphics ▸ Town look (CL-1), moved to CARTO ▸ Style by F31 (2026-11-21); left free.
## Marker style (owner request 2026-11-14): row 0 Pins, row 1 Circles. 627-628, free by grep of shell/ and drafts/.
## The two icon-set rows (owner, 2026-11-15) take 629 and 637, the two free ids around the atlas rungs (630-636), by the same
## grep: `MARKER_STYLE_IDS` maps each id to its `DccSettings.MARKER_STYLES` entry. Retired by IA-3 with Assets ▸
## Marker style (CARTO ▸ Style is the choice's one home); kept so 627-629 and 637 are never reissued. None was pinnable.
const ID_GFX_MARKER_STYLE_FIRST := 627
const MARKER_STYLE_IDS := {627: "pins", 628: "circles", 629: "icons", 637: "painted"}
const ID_ATLAS_CAP_FIRST := 630     ## rung i is +i (630-636)
## The built-in `Default` is `ID_WIN_LAYOUT_FIRST`; saved layout i is +1+i.
## Preferences ▸ Graphics ▸ 3D height: rung i is +i, `HEIGHT_RUNGS` (13) long, 680-692. Clear of the layout span at 640
## and of the 700s.
const ID_GFX_H3D_FIRST := 680
## Preferences ▸ 3D detail (§2.5's 3D viewport detail): Standard, High, Ultra are 693-695, after the 3D height rungs.
const ID_GFX_D3D_FIRST := 693
const ID_WIN_LAYOUT_FIRST := 640

## Tablet-only World menu (`TABLET_UI_SPEC.md` §2.1), 2026-09-12. 710-713 --
## clear of every block above (highest is `ID_HELP_REPORT := 700`, and
## `ID_WIN_LAYOUT_FIRST`'s own span is nowhere near it either).
const ID_WORLD_RUN_PIPELINE := 710
const ID_WORLD_MODE_PIPELINE := 711  ## Tablet World menu ▸ Generation pipeline (radio).
const ID_WORLD_MODE_SCULPT := 712  ## Tablet World menu ▸ Sculpt (radio).
const ID_WORLD_SEED_SIZE := 713  ## Tablet World menu ▸ Seed & size….

## 714 tried and freed 2026-09-13 (`ID_TABLET_TOGGLE_THEME`, a flat ☰ "Toggle
## theme" row matching `Cartalith Tablet.dc.html`'s VIEW section) -- reverted
## the same session because it dropped "Follow system" with no path to it
## anywhere on tablet; see `_build_theme_submenu()`'s own header for the full
## account. Left named here, not reused, so a future attempt does not collide
## with a stale reference to it in history.
##
## **715 is the real, kept row**, same session: the MENUS lane relocated the
## Dark/Light/Follow-system submenu into ☰ ▸ Preferences ▸ Theme (still a real,
## clickable submenu, just one level deeper) before flattening the top-level
## row, so this id's flat toggle adds a fast path rather than replacing the
## only one there was.
const ID_TABLET_TOGGLE_THEME := 715

## Marks a popup row as a **readout**: disabled, carrying a live value, and not
## a command at all. `command_index.gd`'s walk reads it -- without it, a row
## that exists to print `1.6 GB of 12 GB` was indexed as an action a user could
## search for, tap, and get nothing from, which is the exact defect that file's
## own header says it was built to prevent. Only `_todo()` mints an unavailable
## command; `_readout()` mints one of these.
const META_READOUT := "readout"

## Marks a popup row as a **signpost**: prose that points somewhere else, or
## states what the rows around it do. Disabled because there is nothing to
## press, and deliberately without a tooltip -- a tooltip on a sentence is a
## second copy of the sentence.
##
## The marker exists because "disabled and silent" is not, on its own, a
## distinguishable claim. `_menuwire_probe.gd` asserts that every disabled row
## states a reason, and it was matching the three signposts by their wording;
## the day one of those sentences is reworded, the probe either fails on a row
## that is fine or -- far worse -- a genuinely undisclosed gap slips through by
## resembling one. An author has to opt a row in here, which is the same
## explicitness the probe's old hand-written caption list had, minus the
## dependence on prose that moves.
const META_SIGNPOST := "signpost"

## The `DccShell` that owns these menus (popup styling, shell actions). Set by `build()`;
## never use before it.
var _shell: DccShell
## The engine bridge the engine-backed rows read and call. Set by `build()`.
var _bridge: EngineBridge
var _host: Node                 ## Where dialogs are parented and callbacks live.
## Edit ▸ Undo/Redo row refreshers: one closure per built Edit popup (the PC, tablet
## and phone builds may each make one), each closing over its popup and row
## indices. Run by `refresh_undo_rows()` and on every popup of that menu.
var _undo_row_refreshers: Array[Callable] = []
## True once the look-history and engine signals below are connected, so a second
## Edit-menu build does not double-connect them.
var _undo_rows_wired := false
## `Render quality` tiers submenu (radio rows addressed by tier index).
var _quality_popup: PopupMenu
## `File ▸ Recent worlds` submenu.
var _recent_popup: PopupMenu
## `File ▸ Autosave interval` submenu (Off plus `AUTOSAVE_MINUTES`).
var _autosave_popup: PopupMenu
## `Assets ▸ Icon families` submenu; row i is `_icon_family_keys[i]`.
var _icon_families_popup: PopupMenu
## `Assets ▸ Texture sets` submenu; row i is `_texture_family_keys[i]`.
var _texture_sets_popup: PopupMenu
## Family keys, index-parallel to the two submenus above. Members rather than
## locals because §2.3's "filled/capacity counts" have to be re-read on every
## popup -- an import changes them, and the submenus are built once.
var _icon_family_keys: Array[String] = []
## Texture family keys, index-parallel to `_texture_sets_popup`.
var _texture_family_keys: Array[String] = []
## `Assets ▸ Landmark types…`'s window (`landmark_types_window.gd`), built on the first open. Ruling EH item 2.
var _landmark_win: AcceptDialog = null

## AS-13 / omission O2: `Assets ▸ Asset pack ▸`, `DCC_CONTROL_INDEX.md` §2.3.1.
var _asset_pack_popup: PopupMenu
## The `Edit ▸`/`Batch ▸`/`Build ▸` child popups these three held are gone
## (2026-08-25); the four labelled bands that replaced them are gone too
## (2026-09-05). `_build_asset_pack_submenu()` now builds the newest design's
## flat nine rows -- see its header.
##
## The five `ACTIVE PACK` readouts, in build order (`NAME`, `AUTHOR`, `LICENSE`,
## `SCHEMA`, `FILLED`), so `_refresh_asset_pack_stats()` can rewrite each one on
## `about_to_popup`. An array rather than five ints, and rather than one base
## index plus arithmetic: five contiguous rows is a property of today's build
## order, not of the design, and an offset would go quietly wrong the first time
## a row is inserted between them.
var _ap_read_idx: Array[int] = []
## §2.5 Performance ▸ the four multi-GPU rows (`GUI_GAP_REGISTER.md`
## PR-01/PR-02/PR-04/PR-05). `_gpu_devices` is cached rather than
## re-enumerated on every popup: enumeration opens a `wgpu` instance and walks
## every backend, which is far too much work for a menu that opens on hover.
## `Rescan devices…` is the explicit refresh, and is the honest place to put
## the cost.
var _gpu_devices_popup: PopupMenu
## `Multi-GPU mode` submenu.
var _gpu_mode_popup: PopupMenu
## `VRAM budget` submenu (`GPU_VRAM_CHOICES`).
var _gpu_vram_popup: PopupMenu
## `Fallback when VRAM full` submenu.
var _gpu_fallback_popup: PopupMenu
## Cached `gpu_devices()` result; refreshed by the first open and `Rescan devices…` only
## (see the block comment above).
var _gpu_devices: Array = []
## Whether `gpu_devices()` has run this session. See `_on_gpu_devices_about_to_popup`.
var _gpu_enumerated := false
## The Preferences rows that must go dark while a generation owns the engine
## (`engine_bridge.gd`'s `gpu_settings_locked`), with the tooltips to put back
## afterwards. A submenu row carries no id, so it is tracked by index.
var _gpu_pref_rows: Array[int] = []
## Tooltips to restore on each tracked GPU row once a generation ends, index-parallel to
## `_gpu_pref_rows`.
var _gpu_pref_tips: Array[String] = []
## Id of the `Automatic` row in the Devices submenu; device rows start at
## `GPU_DEV_FIRST`.
## IA-0: inside the list block `ID_LIST_GPU_DEVICES` (was 0, 1 and 100, which shared `menu:0`/`menu:1` with
## every other ladder and could meet a command id at 100 and up).
const GPU_DEV_AUTO := ID_LIST_GPU_DEVICES
## Id of the `Rescan devices…` row in the Devices submenu.
const GPU_DEV_RESCAN := ID_LIST_GPU_DEVICES + 1
const GPU_DEV_FIRST := ID_LIST_GPU_DEVICES + 100      ## device i is GPU_DEV_FIRST + i
## §2.5's "VRAM budget · GB". A fixed ladder rather than a spinner: the value
## only ever gates whole grid sizes, so a free-form GB field would offer a
## precision the decision does not have.
const GPU_VRAM_CHOICES: Array[float] = [0.0, 1.0, 2.0, 4.0, 8.0, 12.0, 16.0, 24.0]
## §2.5's "CPU worker threads" ladder. See `_build_cpu_threads_menu()`.
var _cpu_threads_popup: PopupMenu
## Rung id -> worker count, rebuilt from the live core count each time the
## submenu is constructed. `0` (auto) is always the first entry.
var _cpu_thread_choices: Array[int] = []
## The kernels `use_gpu` sends to the GPU on a generate, by the engine's own names
## (`cartalith_engine::GPU_PATH_KERNELS`, Ruling EZ item 3), as the readout prints them.
## Erode (droplet)'s slope-collapse passes are a third GPU user, listed in the tooltip.
const GPU_KERNEL_LABELS := {"plate_assignment": "plate assignment", "base_field_blur": "plate-height blur"}

## The Preferences ▸ Performance ▸ GPU acceleration readout line (F7): says whether the GPU is on, which
## kernels it runs, and -- once a generation has run -- which adapter actually did, measured
## (`gpu_last_adapter`, `gpu_stages_used`), never inferred. A run that opened no device says
## so instead of claiming acceleration it did not get.
func _gpu_status_text() -> String:
	if not bool(_bridge.param_get("use_gpu")):
		return "   GPU off: every stage runs on the CPU"
	var used := _bridge.gpu_stages_used()
	var adapter := _bridge.gpu_last_adapter()
	if not _bridge.has_world:
		return "   On: plate assignment and plate-height blur run on the GPU"
	if adapter == "" or used.is_empty():
		return "   On, but the last Generate used no GPU stage (CPU fallback)"
	var names: Array[String] = []
	for k in used:
		names.append(String(GPU_KERNEL_LABELS.get(String(k), String(k))))
	return "   %s · %s" % [adapter, ", ".join(names)]

## The GPU-acceleration row's own tooltip, named because `about_to_popup` has
## to put it back after a generation released the row.
## Stage list checked 2026-11-15 against what is pushed onto
## `gpu_stages_used` after Ruling EZ item 3: `generate_terrain_inner` --
## plate_assignment, base_field_blur (`cartalith_engine::GPU_PATH_KERNELS`);
## `compute_civilisation` -- nothing (CPU on both paths); and `erode_op`'s
## thermal passes (`thermal_on_gpu`). Warp, stress, flexure, heterogeneity,
## flow, rainfall and the two civilisation maps left the GPU path because they
## gave a different world on each device or were slower on a phone or the
## tablet (PERFORMANCE_BENCHMARKS.md 12.8).
const GPU_TOGGLE_TIP := "Runs plate assignment and the plate-height blur on the GPU during generation, plus the slope-collapse passes of Erode (droplet). Only work that gives the same result on every device measured, and is faster there, goes to the GPU; the rest stays on the CPU. A given seed makes a slightly different world with this on than off -- both are valid, but they don't match each other. Takes effect on the next Generate or Erode."

var _lod_debug_popup: PopupMenu   ## `Help ▸ LOD debug` -- see
	## `_build_lod_debug_submenu()`. Holds no state of its own; the check
	## marks are read back off `ViewportHost` each time it opens.
var _theme_popup: PopupMenu
var _edge_sliders_pref_row := -1   ## `Preferences ▸ Brush edge sliders (tablet)` row index, -1 until built
var _trace_popup: PopupMenu   ## `Preferences ▸ Diagnostic trace` (TR-4)
var _popout_pref_row := -1   ## `Preferences ▸ Open panels in their own window` row index (PW-1), -1 where absent
var _text_size_popup: PopupMenu  ## `Preferences ▸ Text size` (every form).
var _ui_scale_popup: PopupMenu  ## MS-1 S5: `Preferences ▸ UI scale` (touch, and the PC since Ruling JJ; null on the phone's disabled row).
var _stylus_popup: PopupMenu   ## `Preferences ▸ Stylus` (SH-3): the stylus input preferences, per install.
var _penlink_popup: PopupMenu  ## Preferences > Stylus > Pen link (Ruling EK): the Stylo 2 BLE link's settings.
var _pen_kind_popups: Dictionary = {}  ## "tap_<kind>" / "slide_<kind>" -> that kind's action PopupMenu.
var _hand_popup: PopupMenu   ## `Preferences ▸ Handedness` -- CM-4's touch-hold
	## ring/card dock side (`MAP_CONTEXT_SCOPE.md` §7.1), read by
	## `context_broker.gd`'s tablet path via `DccSettings.dominant_hand()`.
var _units_popup: PopupMenu   ## `Preferences ▸ Units` -- see the block right
	## after `_theme_popup`'s own build in `_preferences()`. Unlike theme,
	## which mirrors its choice into `_theme_mode` for `_apply_theme_mode()`
	## to read, nothing here needs a parallel field: every reader goes through
	## `DccSettings.units_mode()` directly (`DccUnits` included), so the popup
	## checkmarks are the only local state and `_refresh_units_menu()` sets
	## them straight from the store.
var _theme_mode := "dark"  ## "dark" / "light" / "system" -- which of the three
	## radio rows shows checked. **Persisted since 2026-08-31**
	## (`DccSettings.theme_mode()`); the note that stood here said there was
	## "no ongoing mode to save beyond the plain dark/light bit", which was
	## wrong in exactly the way that mattered: `system` is a third mode, and
	## dropping it on exit meant a user who chose Follow system got Dark back
	## every launch. `BUILD_ANSWERS.md:98-99`: "Device, theme and units persist
	## ... and restore on load."
## §2.5 Tiles & LOD. `_atlas_popup`'s first row is a live status readout, so
## its index is kept the way `_ap_read_idx` keeps the Asset pack ones.
var _tile_size_popup: PopupMenu
## `LOD levels` submenu (depths 0-8, ids from `ID_LOD_LEVEL_FIRST`).
var _lod_levels_popup: PopupMenu
## `Tiled LOD` submenu.
var _tiled_lod_popup: PopupMenu
## `Lighting rig defaults` parent popup; its four ladders are the `_light_*_popup`s
## below.
var _lighting_popup: PopupMenu
## Sun-azimuth ladder (`LIGHT_AZ_STEPS`).
var _light_az_popup: PopupMenu
## Sun-altitude ladder (`LIGHT_ALT_STEPS`).
var _light_alt_popup: PopupMenu
## Ambient-relief ladder (`LIGHT_AMB_STEPS`).
var _light_amb_popup: PopupMenu
## Relief-light-count ladder (`LIGHT_NUM_STEPS`).
var _light_num_popup: PopupMenu
## The rig submenu's own provenance readout -- which of the four keys the user
## has stored and which are following the engine. Tracked by index because,
## like the atlas stats row, it carries no id.
var _light_source_idx: int = -1
## `Atlas cache` submenu.
var _atlas_popup: PopupMenu
## Row index of the atlas cache's status readout; `-1` until built.
var _atlas_stats_idx: int = -1
## The disabled status row under `Refine viewshed for the current view`
## (Ruling AT): fresh / stale / never refined. `-1` until the submenu is built.
var _viewshed_status_idx: int = -1
## §2.5 Memory: "Working set — read-only, `1.6 GB of 12 GB`." A disabled row
## refreshed in `about_to_popup`, tracked by index because it carries no id.
var _working_set_row := -1
## §2.5 Graphics: "Render quality — `performance · balanced · quality ·
## ultra`." A submenu row, so index-tracked like `_undo_pref_row`. Held only
## so `about_to_popup` can put the engine's recommendation on its tooltip --
## see `_refresh_quality_row()` for why that sentence had to land somewhere.
var _quality_pref_row := -1
## `Undo history` budget submenu (`UNDO_BUDGETS_MB` plus a Clear row).
var _undo_budget_popup: PopupMenu
var _undo_pref_row := -1   ## `Preferences ▸ Memory ▸ Undo history`'s own row; a
	## submenu row carries no id, so its index is the only handle there is --
	## the same reason `_track_gpu_pref_row` below keeps indices.
## `File ▸ Reset one stage`, `Preferences ▸ Graphics ▸ Relief exaggeration`,
## `Preferences ▸ Tiles & LOD ▸ Atlas cache ▸ Size cap` and `Window ▸ Layouts` --
## the 2026-08-31 batch. `_layout_names` is index-parallel to the saved rows of
## `_layouts_popup` (which is rebuilt on every popup, since saving adds to it);
## `_window_popup` is held because the five region flags a layout captures live
## as that popup's own check state and nothing else publishes them.
var _reset_stage_popup: PopupMenu
## `Relief exaggeration` submenu.
var _exag_popup: PopupMenu
var _h3d_popup: PopupMenu  ## Preferences ▸ 3D height rungs (`_build_h3d_menu`)
var _d3d_popup: PopupMenu  ## Preferences ▸ 3D detail (`_build_d3d_menu`)
## `Size cap · GB` submenu of the atlas cache.
var _atlas_cap_popup: PopupMenu
## `Window ▸ Layouts` submenu; rebuilt on every popup because saving adds rows.
var _layouts_popup: PopupMenu
## Saved layout names, index-parallel to the saved rows of `_layouts_popup`.
var _layout_names: Array[String] = []
## The Window menu popup; held because its check state is the only publisher of the
## region flags a layout captures.
var _window_popup: PopupMenu
## `Preferences ▸ Performance ▸ Try the GPU again`. Enabled only while a
## readback failure is on record, so its index is tracked the way
## `_working_set_row` is -- it carries an id, but the refresh needs the row
## whether or not `get_item_index` is cheap on a menu opened by hover.
var _gpu_retry_row := -1
## `Window ▸ Workspace` submenu: one radio row per `DccShell.DOMAINS` entry.
var _workspace_popup: PopupMenu
## `Window ▸ Open windows` submenu; items are index-parallel to `_open_windows`.
var _windows_popup: PopupMenu
var _open_windows: Array = []  ## what each `_windows_popup` row raises, index-parallel to its items: an open `Window`, or `CONTEXT_PANEL_LABEL` (a String) for the Context panel

## Entry point, called once by `app.gd` after the shell exists: stores the shell, bridge
## and host, reads the STORED theme mode, adds the top-level menus (tablet: ☰ / File /
## World / Records / Story, Ruling DY; PC and phone: File, Edit, Assets, Records, Story,
## Preferences, Window, Help, which the phone drill-down then re-presents as screens),
## and finally applies the theme.
## Must not be called twice on one shell (every menu would be added again), and must
## not run before `app.gd` has set the touch/phone state the tablet branch reads.
func build(shell: DccShell, bridge: EngineBridge, host: Node) -> void:
	_shell = shell
	_bridge = bridge
	_host = host
	## **The stored choice, not whatever `DccTheme` booted with.** This line
	## read `"dark" if DccTheme.is_dark() else "light"`, which could only ever
	## answer "dark": `DccTheme._dark` is a static initialised to `true` and
	## nothing writes it before this point. So the radio described the boot
	## palette rather than a setting, and there was no setting.
	_theme_mode = DccSettings.theme_mode()
	## **Tablet only** (`TABLET_UI_SPEC.md` §2.1, `LARGE_ITEM_RULINGS.md`
	## DS-03): the canvas draws exactly `['File','World','Data']` preceded by
	## an overflow ☰ square, so a tablet gets four top-level menus in place of
	## the shipped seven. **PC and phone are byte-identical to before** -- the
	## `else` branch is the original seven calls, untouched, and every row
	## either menu ever showed is still reachable on tablet, just nested one
	## level deeper under ☰ for whichever shipped menu the row moved out of
	## (`_overflow()`'s own header has the full mapping).
	##
	## `is_tablet()` reads `DccShell._touch`/`_phone_mode`, both written by
	## `_ready()` before `menus.build()` runs (`app.gd:449`), so the branch
	## sees the real device/`--force-touch` state rather than a boot default.
	##
	## **SM-1 (`STORY_MENUS_PROPOSAL.md` §3.2 and §6, Ruling CK, owner
	## 2026-10-18): the Data menu is now `World`.** On PC and phone the title
	## changes and `_data()` builds the regrouped RECORDS / TECHNICAL rows. On
	## tablet there was already a `World` menu (the pipeline rows of `_world()`),
	## so the tablet does NOT get a second one: Q2's default merges Data's rows
	## into it, below the pipeline rows (`_tablet_world()`), which dropped the
	## tablet bar from ☰ · File · World · Data to ☰ · File · World. That is a
	## departure from DS-03's "match the canvas 100%", taken by Ruling CK.
	##
	## **Ruling DY (owner, 2026-11-01, PQ6): the menu is `Records`** on every bar,
	## and the tablet's short bar is ☰ · File · World · Records · Story: World is
	## `_world()` alone (the WORLD domain's rows, Generate world first) and Records
	## is the same `_data()` popup as everywhere else. `_tablet_world()` is retired.
	##
	## **SM-2 (§3.3, Q1's default): an eighth menu, Story**, after World on
	## every form factor -- desktop File · Edit · Assets · World · Story ·
	## Preferences · Window · Help (the mockup's A2), tablet ☰ · File · World ·
	## Story (A7). The phone builds it too; `phone_menu.gd` re-presents it as the
	## MORE screen's STORY section (A8).
	## **MS-7 (Ruling DU Q7, amended by Ruling DY PQ6):** a tablet from `DccTheme.TABLET_WHOLE_BAR_DP` (1 180 dp)
	## of width gets the PC's eight menus whole; below it, the short bar. `_tablet_bar_whole()` answers false before
	## the first classification (`DccTheme.layout()` empty), which is the short bar this branch always was, never a
	## guess at a width. A resize that crosses the line is a remount (`DccShell._swap_needed()`), which calls this
	## again on a new bar, so `_generate_in_world` is written in both branches.
	var short_bar := DccTheme.is_tablet() and not _tablet_bar_whole()
	_generate_in_world = short_bar
	if short_bar:
		shell.add_menu("☰", _overflow)
		## Ruling DY (PQ6): this bar's World menu holds Generate world, so File leaves its own out.
		shell.add_menu("File", _file)
		shell.add_menu("World", _world)
		shell.add_menu("Records", _data)
		shell.add_menu("Story", _story)
	else:
		shell.add_menu("File", _file)
		shell.add_menu("Edit", _edit)
		shell.add_menu("Assets", _assets)
		shell.add_menu("Records", _data)
		shell.add_menu("Story", _story)
		shell.add_menu("Preferences", _preferences)
		shell.add_menu("Window", _window)
		shell.add_menu("Help", _help)
	## After the menus, never before: `_apply_theme_mode()` repaints the
	## whole tree through `DccShell.rebuild_theme()`, and the menu bar built
	## above is part of that tree. Everything created *later* -- every dialog
	## in `app.gd`'s `_ready` -- is built straight from the palette this has
	## already swapped, so one pass here covers both halves.
	_apply_theme_mode(_theme_mode)
	## SM-7: after every builder, so the Session-mode re-apply is connected
	## after each popup's own refreshers and runs last (`_connect_session_gate()`).
	_connect_session_gate()

## True when the tablet this bar is built for is wide enough for the whole bar (`DccTheme.TABLET_WHOLE_BAR_DP`).
## False before the first classification: an empty layout is "not classified yet", never a width.
func _tablet_bar_whole() -> bool:
	var dp: Vector2 = DccTheme.layout().get("dp", Vector2.ZERO)
	return DccTheme.tablet_bar_whole(dp.x)

## **The phone's written exceptions to "row for row"** (IA-7, Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` 4.3): the one
## place a phone difference in the menus is coded. The phone's MENU sheet re-presents these same popups
## (`phone_menu.gd::_fill_root`), so it equals the desktop's row set minus exactly the rows keyed here, plus the
## `PHONE_ONLY` rows and the touch rows every touch form has (Handedness, UI scale, the pen link). Each value is the
## reason, kept for a reader and for `tools/ia7_phone_rows.py`, which checks the dumped rows against this table's
## titles. A builder asks `_phone_omits(key)`; it must never test `DccTheme.is_phone()` itself to drop a menu row.
const PHONE_ABSENT := {
	"context_card": "Edit ▸ Context card: Ruling DX PQ10 (the card opens by touch-hold)",
	"cartwheel": "Edit ▸ Cartwheel at the pointer: Ruling DX PQ10 (no pointer)",
	"context_trail": "Edit ▸ Previous / Next context window: no trail on touch (`ContextWindow.applies()`)",
	"context_modules": "Window ▸ Context panel ▸ the modules and Reset panel: Ruling DY (no panel to add a tab to)",
	"context_pin_follow": "Window ▸ Context panel ▸ Pin, Follow: X-16 (`pin_context_panel` answers false on the phone)",
	"edge_sliders": "Preferences ▸ Application ▸ Brush edge sliders: X-9 (a tablet control)",
	"popout": "Preferences ▸ Application ▸ Open panels in their own window: `PopoutHost.unsupported_reason`",
}
## Rows only the phone carries (4.3's last line): Help ▸ Gesture reference….
const PHONE_ONLY := {
	"gesture_reference": "Help ▸ Gesture reference…: the phone's gesture sheet (`phone_open_menu_screen`)",
}

## True when the phone leaves the row group `key` of `PHONE_ABSENT` out of its menus. False on every other form,
## and for a key the table does not hold (a typo fails loud in the assert, never silently drops a row).
static func _phone_omits(key: String) -> bool:
	assert(PHONE_ABSENT.has(key), "PHONE_ABSENT has no key %s" % key)
	return DccTheme.is_phone() and PHONE_ABSENT.has(key)

## Audit X-18 (2026-11-29): the first id handed to a row that runs nothing (`_todo`, `_readout`, `_signpost`).
## `PopupMenu.add_item(text)` with no id gives a row its INDEX as its id, so File's "asset packs" readout (index 17)
## shared `ID_STORAGE` 17 and `CommandIndex.find_pin("menu:17")` returned the readout, killing a pin of
## Change locations…. Every command id in this file is under 1 100 (`ID_PRESSURE_CTRL_BASE` 1030 is the highest
## block, by `grep -E '^const ID_' shell/menus.gd`, 2026-11-29), so ids from here up cannot meet one. A row that
## runs nothing must never be given an id below this.
const ID_NO_COMMAND_FIRST := 100000
## The next such id. It counts up across every popup, so no two rows that run nothing share one either.
var _no_command_next := ID_NO_COMMAND_FIRST

## IA-0 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` section 7 risk 3's migration rule): rows of a popup built
## from data or a ladder (recent worlds, icon families, the GPU and CPU ladders, Window's workspace list...) used to
## number from 0, so seven `menu:<id>` keys were each carried by up to ten rows (`tools/x18_pin_drive.gd`'s
## SHAREDKEY lines, 2026-11-29). Each such popup now owns a block of `ID_LIST_SPAN` ids from its base, and its
## handler subtracts the base to get back the index it always used, so behaviour is unchanged. The blocks sit above
## `ID_NO_COMMAND_FIRST` and its counter (a few hundred rows), so neither can meet the other or a command id.
## `CommandIndex._is_index_popup` reads an id in `[ID_LIST_FIRST, ID_LIST_END)` as the data-list mark that id 0 was,
## so these rows stay unpinnable exactly as before. Never hand a command an id in this range.
const ID_LIST_FIRST := 200000
## Ids per list popup; the longest list (the GPU devices, from `GPU_DEV_FIRST`) needs 100 plus one per adapter.
const ID_LIST_SPAN := 1000
const ID_LIST_RECENT := ID_LIST_FIRST                        ## File ▸ Recent worlds, index into `recent_projects()`
const ID_LIST_ICON_FAMILIES := ID_LIST_FIRST + 1 * ID_LIST_SPAN  ## Assets ▸ Icon families, index into `_icon_family_keys`
const ID_LIST_TEXTURE_SETS := ID_LIST_FIRST + 2 * ID_LIST_SPAN   ## Assets ▸ Texture sets, index into `_texture_family_keys`
const ID_LIST_QUALITY := ID_LIST_FIRST + 3 * ID_LIST_SPAN        ## Preferences ▸ Render quality, index into `quality_tiers()`
const ID_LIST_UNDO_BUDGET := ID_LIST_FIRST + 4 * ID_LIST_SPAN    ## Preferences ▸ Undo budget, index into `UNDO_BUDGETS_MB`
const ID_LIST_GPU_DEVICES := ID_LIST_FIRST + 5 * ID_LIST_SPAN    ## Preferences ▸ Performance ▸ Devices (`GPU_DEV_*`)
const ID_LIST_GPU_MODE := ID_LIST_FIRST + 6 * ID_LIST_SPAN       ## Preferences ▸ Performance ▸ Multi-GPU mode, index into its names
const ID_LIST_CPU_THREADS := ID_LIST_FIRST + 7 * ID_LIST_SPAN    ## Preferences ▸ Performance ▸ CPU worker threads, index into `_cpu_thread_choices`
const ID_LIST_GPU_VRAM := ID_LIST_FIRST + 8 * ID_LIST_SPAN       ## Preferences ▸ Performance ▸ VRAM budget, index into `GPU_VRAM_CHOICES`
const ID_LIST_GPU_FALLBACK := ID_LIST_FIRST + 9 * ID_LIST_SPAN   ## Preferences ▸ Performance ▸ Fallback when VRAM full, index into its names
const ID_LIST_WORKSPACE := ID_LIST_FIRST + 10 * ID_LIST_SPAN     ## Window ▸ Workspace, index into `DccShell.DOMAINS`
const ID_LIST_OPEN_WINDOWS := ID_LIST_FIRST + 11 * ID_LIST_SPAN  ## Window ▸ Open windows, index into `_open_windows`
const ID_LIST_BOOKMARKS := ID_LIST_FIRST + 12 * ID_LIST_SPAN     ## Edit ▸ Bookmarks (IA-5), index into `DccApp.context_bookmarks`
## One past the last block. A new list popup takes the next block and moves this up.
const ID_LIST_END := ID_LIST_FIRST + 13 * ID_LIST_SPAN

## A fresh id for a row that runs nothing (see `ID_NO_COMMAND_FIRST`). Not stable across rebuilds, and need not
## be: such a row is never pinnable (`CommandIndex._why_not_pinnable`: disabled or a readout) and nothing
## dispatches on it.
func _no_command_id() -> int:
	_no_command_next += 1
	return _no_command_next - 1

## Add an item the port cannot yet honour. Disabled, with the reason attached,
## so the menu never promises behaviour that does not exist.
func _todo(p: PopupMenu, text: String, why: String) -> void:
	p.add_item(text, _no_command_id())
	var i := p.item_count - 1
	p.set_item_disabled(i, true)
	p.set_item_tooltip(i, why)

## Add a row that **prints something** rather than doing something: disabled,
## with its live value as the text and the explanation as the tooltip.
##
## Distinct from `_todo()`, which is disabled for the opposite reason -- a
## command that cannot run yet. The two look identical on screen and are not
## the same claim, and `command_index.gd` was reading all five of this shell's
## readouts as unavailable *commands* because nothing told them apart. The
## marker is the metadata, not the tooltip: several of these have their text
## and tooltip rewritten on every `about_to_popup`, and metadata survives that.
##
## Returns the row index, since every caller refreshes it later.
func _readout(p: PopupMenu, text: String, why: String) -> int:
	p.add_item(text, _no_command_id())
	var i := p.item_count - 1
	p.set_item_disabled(i, true)
	p.set_item_tooltip(i, why)
	p.set_item_metadata(i, META_READOUT)
	return i

## Add a line of **signposting prose**: disabled, silent, and marked as chrome.
##
## Not a command and not a claim about one, so `_todo()`'s tooltip would have
## nothing to say that the text does not already say. See `META_SIGNPOST`.
##
## Returns the row index; a caller that rewrites the line later needs it.
func _signpost(p: PopupMenu, text: String) -> int:
	p.add_item(text, _no_command_id())
	var i := p.item_count - 1
	p.set_item_disabled(i, true)
	p.set_item_metadata(i, META_SIGNPOST)
	return i

## Whether the loaded **native library** exports `method` -- which is not the
## same question as whether `EngineBridge` has a wrapper for it, and only the
## first one can decide whether a row is honest.
##
## Every wrapper in `engine_bridge.gd` degrades to a safe default on an older
## cdylib (`_has()` warns once and returns a zero/false/empty), so
## `_bridge.has_method()` goes on answering `true` long after the feature is
## gone -- and a row gated on it would sit enabled over a call that quietly
## does nothing, which is precisely what this file's honesty rule forbids.
## Both are asked, because a shell can also be older than its own bridge.
## `app.gd` reaches the same way (`bridge.world_gen.has_method(...)`).
func _engine_has(method: String) -> bool:
	return _bridge != null and _bridge.world_gen != null and _bridge.world_gen.has_method(method)

## Whether the host (`DccApp`) has `method`, which is how a row tells whether the milestone that adds
## it has landed. The same question `_on_world()` and `_on_edit()` already ask before calling a host
## method another pass owns (`_host.has_method("open_find_on_map")`), named so that every form
## decision in PC-9 reads alike.
##
## It answers for the METHOD, not for the work behind it: a placeholder body pasted early makes it
## true. That is why `90_pc_milestone_stubs.gd` is a contract that is not pasted, and why
## `check_symbols.sh` fails while any `STUB(PC-` marker is in the shipped tree. Must never be used to
## hide a row: a row whose method is missing is built with `_todo()` and its reason, never left out.
func _host_has(method: String) -> bool:
	return _host != null and _host.has_method(method)

## Whether the Context panel has the tab `tab` ("inspect", "note" or "ask") in this build:
## `DccApp.context_tabs()` lists the tabs that exist, and PC-4, PC-5 and PC-6 each add one. Asked
## per tab rather than "has the panel landed", because the three tabs land in three milestones and a
## row for the Note tab must stay a `_todo` while only Inspect exists.
##
## Must never infer a tab from the panel's other methods: `open_context_tab()` existing says nothing
## about which tabs it can open.
func _context_tab_ready(tab: String) -> bool:
	if not _host_has("context_tabs"):
		return false
	var tabs: PackedStringArray = _host.context_tabs()
	return tabs.has(tab)

## True when a text field has focus AND row `id`'s own key is down, i.e. this press came from the
## row's accelerator while the user was typing, not from a click on the row.
##
## Why: Q and Shift+F10 used to be matched in `app.gd::_unhandled_key_input`, behind a guard that
## ignored them while a `LineEdit`, `TextEdit` or `SpinBox` had focus. As menu accelerators they run
## from `_shortcut_input`, after the focused control has had the key. A field consumes a printable Q
## itself, but nothing guarantees it consumes Shift+F10, so the guard moves into the handler. Alt+← and
## Alt+→ (Edit ▸ Previous / Next selection) take the same guard: Ruling DX, PQ12, says they must not act
## while a text field has focus, and on Windows and Linux a field lets them through. Asking
## the focus alone would also swallow a mouse click on the row while a field keeps focus (`MenuButton`
## takes no focus), hence the key test. `Input.is_key_pressed` is true for the press being dispatched.
##
## Reads the binding through `DccSettings.shortcut_binding`, so a rebound key is the one tested.
## Must never be used on a row whose key a text field needs (Ctrl+C, Delete): those rely on the field
## consuming the key first, which this does not replace.
##
## **A probe cannot reach the guard through `Viewport.push_input()`**: `Input` learns of a key only
## from `Input.parse_input_event()`, which real key presses go through and `push_input()` skips, so a
## pushed press reads as "not held" and the row acts. A probe of the guard must use
## `Input.parse_input_event()`.
func _typed_into_field(id: int) -> bool:
	if _host == null:
		return false
	var focus := (_host as Node).get_viewport().gui_get_focus_owner()
	if not (focus is LineEdit or focus is TextEdit or focus is SpinBox):
		return false
	var accel := DccSettings.shortcut_binding(DccSettings.SHORTCUT_CONTEXT_MENU, id, shortcut_default(id))
	if accel == KEY_NONE:
		return false
	return Input.is_key_pressed((accel & KEY_CODE_MASK) as Key)

## The key the cartwheel answers to, without modifiers: Edit ▸ Cartwheel at the pointer's binding (Q
## until the user rebinds it). `app.gd::_unhandled_key_input` matches the key-UP of the cartwheel's
## hold-aim-release gesture against it, because a menu accelerator fires on the press only.
##
## The default comes from `shortcut_default()`, which only `_bind_accelerator` fills, so the
## `KEY_Q` written on the row is the single source. Returns `KEY_NONE` where the row is not built
## (the phone, `03_menus_edit.gd`), which matches no real key-up.
func cartwheel_keycode() -> Key:
	var accel := DccSettings.shortcut_binding(DccSettings.SHORTCUT_CONTEXT_MENU,
		ID_EDIT_CARTWHEEL, shortcut_default(ID_EDIT_CARTWHEEL))
	return (accel & KEY_CODE_MASK) as Key

## Why `File ▸ Export ▸ Export map image…` (and the two presets beside it) cannot open right now, or `""` when it can:
## the binary lacks the E4 session, a generation holds the engine, or no world
## exists. Busy before no-world: the first generation of a session has both,
## and "wait for it" is the answer that is about to come true. Never opens anything; the dialog re-checks the busy case itself
## (a generation can start while it is open).
func export_map_image_refusal() -> String:
	if not _engine_has("export_session_begin"):
		return EXPORT_MAP_IMAGE_NO_API
	if bool(_bridge.generating):
		return EXPORT_MAP_IMAGE_BUSY
	if not bool(_bridge.has_world):
		return EXPORT_MAP_IMAGE_NO_WORLD
	return ""

## Add an ENABLED command row, optionally bound to an accelerator through
## `_bind_accelerator`. This is the helper for a row that really does something;
## `_todo` is for a row that cannot yet, `_readout` for a row that only prints a value.
## Must not be used for a row whose dispatcher arm does not exist.
func _live(p: PopupMenu, text: String, id: int, accel: Key = KEY_NONE) -> void:
	p.add_item(text, id)
	if accel != KEY_NONE:
		_bind_accelerator(p, p.item_count - 1, id, int(accel))

## Every rebindable action's SHIPPED accelerator, `id -> default`. Populated
## only by `_bind_accelerator` below, so it can never name an id this file
## did not itself just give a real accelerator to.
##
## **This is the whole reach of PR-16/HE-02's "menu" context.** `DccSettings`'
## own header names the other real keyboard contexts (armed-tool Escape/
## Backspace/Delete in `app.gd`, the per-domain tool buttons in
## `dcc_widgets.gd`, the Layers popover's `1`-`8`); none of them populate this
## dict, because none of them route an accelerator through this file.
var _shortcut_defaults: Dictionary = {}

## The one place every accelerator in this file is actually set. Called from
## `_live()` and from the two call sites that set one without it (Asset pack
## ▸ Export, Window ▸ Diagnostics overlay) -- **never `PopupMenu.
## set_item_accelerator` directly**, or the item drawn would be the shipped
## key regardless of what `DccSettings` holds, and a rebind saved in an
## earlier session would silently not restore on the next boot.
##
## This IS "applied over the menu accelerators at build time" (the owner's
## own words): `default_accel` is what `_live()`/the two direct callers used
## to pass straight to `set_item_accelerator`; now it is only ever the
## fallback `DccSettings.shortcut_binding()` returns when nobody has rebound
## `id` yet.
func _bind_accelerator(p: PopupMenu, idx: int, id: int, default_accel: int) -> void:
	_shortcut_defaults[id] = default_accel
	p.set_item_accelerator(idx,
		DccSettings.shortcut_binding(DccSettings.SHORTCUT_CONTEXT_MENU, id, default_accel))

## Whether `id` is one this file will actually rebind -- the guard
## `shortcuts_dialog.gd`'s editable rows use to decide whether to draw a
## rebind control at all, rather than offer one that would silently do
## nothing for a row this store does not own.
func is_rebindable_shortcut(id: int) -> bool:
	return _shortcut_defaults.has(id)

## The key this action shipped with, before any override -- what "Reset"
## reverts a row to, and what an unrebound row's accelerator already is.
func shortcut_default(id: int) -> int:
	return int(_shortcut_defaults.get(id, KEY_NONE))

# -- §2.1 File ----------------------------------------------------------------

## What `File ▸ New world from selection…` does, on the row itself. The three
## reasons it can be unavailable are separate strings below, because "this
## build has no such call", "there is no world" and "there is no marquee" are
## three different things to do next and one sentence covering all three would
## name the wrong one twice.
## `ops_bridge.rs::region_new_world` / `WorldGen::region_new_world` --
## the reference's "Extract as new world".
const REGION_NEW_WORLD_TIP := "Replaces the live world with a higher-resolution resample of the Region-select marquee. The selection's real width in km is preserved, so a smaller region reads as a closer look rather than a rescaled copy, and fresh tectonics are inferred under it. Asks first: everything positioned in the old grid is discarded."
## Disabled-row reason for `New world from selection…` when the loaded cdylib lacks
## `region_new_world`.
const REGION_NEW_WORLD_NO_API := "This version of the app can't do that yet -- an update is needed to add it."
## Disabled-row reason when no world is open.
const REGION_NEW_WORLD_NO_WORLD := "No world yet. Generate or open one, then select a region of it."
## Disabled-row reason when no marquee region is selected.
const REGION_NEW_WORLD_NO_REGION := "No region is selected. Arm the Region select tool (R) and drag a marquee on the map -- this resamples that marquee and nothing else."
## Disabled-row reason while a generation owns the engine object.
const REGION_NEW_WORLD_BUSY := "A generation is running. The engine object belongs to the worker thread until it finishes."

## Builds the File menu in three bands (IA-3, Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` section 2):
## WORLD (New world, Generate world, Reset generation parameters, Reset one stage, New world from selection),
## PROJECT (Open project, Recent worlds, Save / Save as / Autosave + interval, Revert, Close, Show on disk,
## Share) and FILES IN AND OUT (Import, moved here from Records by Q2, and Export). The STORAGE LOCATIONS band
## is gone (Q3): its Change locations… was the dialog `Preferences ▸ Storage locations…` opens, and its four
## readouts repeat what that dialog lists. Enabled state of the save-related rows is refreshed in this menu's
## `about_to_popup`, not fixed here; clicks go to `_on_file` (and `_on_world`, `_on_data`, the reset popups'
## own handlers for the rows those own). Must not assume a world or a saved path exists when it builds.
func _file(p: PopupMenu) -> void:
	## IA-7 (Ruling IK, proposal 4.1): on the short tablet bar the whole WORLD band is the World menu's
	## (`_world()`), so File starts at PROJECT there: one row per command per bar.
	if not _generate_in_world:
		p.add_separator("WORLD")
		_build_world_band(p)

	p.add_separator("PROJECT")
	_live(p, "Open project…", ID_OPEN_PROJECT, KEY_MASK_CTRL | KEY_O)
	## A real submenu, per §2.1: "last 10 projects, path shown as secondary
	## text." Rebuilt on every `about_to_popup` -- unlike `_quality_popup`'s
	## fixed tier list, the recent list changes as projects are opened, so
	## the cached-once-at-build-time pattern those other submenus use would
	## go stale.
	_recent_popup = PopupMenu.new()
	_recent_popup.name = "RecentWorlds"
	_shell.style_popup(_recent_popup)
	p.add_child(_recent_popup)
	p.add_submenu_item("Recent worlds", "RecentWorlds")
	_recent_popup.id_pressed.connect(_on_recent_world)
	## All five were `_todo` rows reading "requires a save writer" until
	## `cartalith-io` grew one (`GUI_GAP_REGISTER.md` FI-01). They stay
	## honest by a different mechanism now: enabled only against a build of
	## the extension that actually has `save_project`, and only while there
	## is a world to save, both refreshed in `about_to_popup` below.
	_live(p, "Save project", ID_SAVE, KEY_MASK_CTRL | KEY_S)
	var save_idx := p.item_count - 1
	_live(p, "Save as…", ID_SAVE_AS, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_S)
	var save_as_idx := p.item_count - 1
	p.add_check_item("Autosave", ID_AUTOSAVE)
	var autosave_idx := p.item_count - 1
	## Its tooltip carries the live interval and is therefore set in
	## `about_to_popup` below, not here: the submenu directly underneath can
	## change that number while this same menu is open.
	##
	## **§2.1's interval submenu**, which this menu shipped without: the row was
	## a bare check item and the interval was read-only, taken from
	## `DccSettings.autosave_minutes()` for the tooltip and settable nowhere.
	## `set_autosave_minutes()` was already there; nothing called it.
	##
	## §2.1's four values verbatim -- off, 1, 5, 15 min -- as radio rows, `Off`
	## writing the same `autosave_enabled` bit the check item above flips. Two
	## entry points onto one setting, the shape `Storage locations…` already has
	## in File and Preferences, rather than two settings that can disagree.
	##
	## §2.1's "Default 5 min" is now the store's too: `DccSettings
	## .autosave_minutes()` defaulted to 10 -- a figure not on this ladder, so a
	## fresh install opened this submenu with every row unchecked -- and was
	## corrected to 5 on 2026-09-05, with `autosave_enabled()` flipped to the
	## design's `true` in the same pass. The unchecked-row path below is kept
	## rather than removed: a hand-edited `minutes` still has no row of its own,
	## and is reported on the parent row instead of being silently rounded into
	## one of the four.
	_autosave_popup = PopupMenu.new()
	_autosave_popup.name = "AutosaveInterval"
	_shell.style_popup(_autosave_popup)
	_autosave_popup.add_radio_check_item("Off", ID_AUTOSAVE_OFF)
	for i in AUTOSAVE_MINUTES.size():
		_autosave_popup.add_radio_check_item("Every %d min" % AUTOSAVE_MINUTES[i],
			ID_AUTOSAVE_FIRST + i)
	_autosave_popup.id_pressed.connect(_on_autosave_interval)
	_autosave_popup.about_to_popup.connect(_refresh_autosave_menu)
	p.add_child(_autosave_popup)
	p.add_submenu_item("Autosave interval", "AutosaveInterval")
	var autosave_int_idx := p.item_count - 1
	_refresh_autosave_menu()
	_live(p, "Revert to last save", ID_REVERT)
	var revert_idx := p.item_count - 1
	## **Close sits here, directly after Revert, and this position has now moved
	## twice -- so the reasoning is written down rather than the conclusion.**
	##
	## It was moved to the END of the menu on the authority of the artboard
	## `DCC Cartography style 1920`, which draws the storage band *between*
	## Revert and Close. **That artboard was last touched 2026-08-23.**
	## `design/dcc-environment-2026-08-31/cartalith-dcc-parts.js` (committed
	## `660cbef`) draws `Revert to last save` → `Close project` → `sep()` →
	## `STORAGE LOCATIONS`, and it is eight days newer.
	##
	## The owner's standing rule settles it: **when two design canvases
	## disagree, the newer one wins.** Checked before moving: the three
	## 2026-09-07 canvases do not draw the File menu open at all, so they do not
	## supersede either -- the 08-31 parts file is the newest artefact that
	## actually states this order. IA-3 (Q3) removed the storage band, so Show project on disk and Share project…
	## now follow Close directly, closing the PROJECT band.
	_live(p, "Close project", ID_CLOSE, KEY_MASK_CTRL | KEY_W)
	var close_idx := p.item_count - 1
	_live(p, "Show project on disk", ID_SHOW_ON_DISK)
	var show_idx := p.item_count - 1
	p.set_item_tooltip(show_idx,
		"Reveals the project's folder in the OS file manager. Disabled until a project has been opened this session.")
	## Share project…: one row on every form factor, through this builder, so the MENU parity probe stays row for
	## row. Enabled whenever a world exists (the action saves first); `app.gd::share_project()` says what it does
	## on this platform. Never a dead row: with no world it is disabled with its reason as the tooltip.
	_live(p, "Share project…", ID_SHARE_PROJECT)
	var share_idx := p.item_count - 1
	p.set_item_tooltip(share_idx,
		"Saves the world, then hands the .zip to another app (Android share sheet) or reveals it in the file manager (desktop). Disabled until a world exists.")

	## IA-3 (Q2): Import beside Export. The Import submenu moved here from Records with its route ids (400-404) and
	## its node name, so `_on_data` still serves it; a search for "Records ▸ Import" finds the pointer row in
	## `command_index.gd::EXTRAS`. The signposts that said "imports live under Records ▸ Import" went with it.
	p.add_separator("FILES IN AND OUT")
	_route_submenu(p, "Import", "WorldImport", ["Import"])
	_build_file_export(p)

	p.about_to_popup.connect(func():
		_refresh_recent_worlds()
		p.set_item_disabled(show_idx, _host.current_project_path == "")
		p.set_item_disabled(share_idx, not _bridge.has_world)
		var can_write: bool = _bridge.save_api
		var has_world: bool = _bridge.has_world
		for idx in [save_idx, save_as_idx]:
			p.set_item_disabled(idx, not (can_write and has_world))
			if not can_write:
				p.set_item_tooltip(idx, "Saving is not available in this version of Cartalith.")
			elif not has_world:
				p.set_item_tooltip(idx, "No world to save yet.")
			else:
				p.set_item_tooltip(idx, "")
		p.set_item_disabled(autosave_idx, not can_write)
		p.set_item_checked(autosave_idx, DccSettings.autosave_enabled())
		p.set_item_tooltip(autosave_idx,
			"Writes a backup beside the project (world.ctl -> world.autosave.ctl) every %d minutes while it has unsaved changes. Never overwrites the project itself."
				% DccSettings.autosave_minutes())
		p.set_item_disabled(autosave_int_idx, not can_write)
		p.set_item_text(autosave_int_idx, "Autosave interval   %s" % _autosave_summary())
		p.set_item_tooltip(autosave_int_idx,
			"How often the backup above is written. SS2.1 offers off / 1 / 5 / 15 min and names 5 as the default; this install's stored value is %d min."
				% DccSettings.autosave_minutes())
		## Revert reloads the file on disk, so it needs one -- a world that
		## has never been saved has nothing to revert *to*.
		p.set_item_disabled(revert_idx, _host.current_project_path == "")
		p.set_item_tooltip(revert_idx,
			"" if _host.current_project_path != "" else "This world has never been saved.")
		p.set_item_disabled(close_idx, not has_world))
	p.id_pressed.connect(_on_file)

## What the `Autosave interval` row prints beside its own label -- the same
## live-state-in-the-label pattern `Edit ▸ Undo` uses. Says `off` when the
## toggle is off, because an interval that is not running is not a truth worth
## printing on its own.
func _autosave_summary() -> String:
	if not DccSettings.autosave_enabled():
		return "off"
	return "every %d min" % DccSettings.autosave_minutes()

## Re-ticks the Autosave interval submenu from `DccSettings`: item 0 is "Off" and is
## checked when autosave is disabled; a minutes rung is checked only while autosave is on.
## Reads settings only; it must not start or stop the autosave clock (`_on_autosave_interval`
## does that).
func _refresh_autosave_menu() -> void:
	var on := DccSettings.autosave_enabled()
	var mins := DccSettings.autosave_minutes()
	_autosave_popup.set_item_checked(0, not on)
	for i in AUTOSAVE_MINUTES.size():
		_autosave_popup.set_item_checked(i + 1, on and AUTOSAVE_MINUTES[i] == mins)

## Serves File ▸ Autosave ▸ interval. `ID_AUTOSAVE_OFF` disables autosave; a rung stores
## its minutes AND enables autosave. Always re-arms the clock through
## `apply_autosave_setting()` so a changed interval takes effect at once. Ignores an id
## outside the ladder rather than indexing past `AUTOSAVE_MINUTES`.
func _on_autosave_interval(id: int) -> void:
	if id == ID_AUTOSAVE_OFF:
		DccSettings.set_autosave_enabled(false)
	else:
		var i := id - ID_AUTOSAVE_FIRST
		if i < 0 or i >= AUTOSAVE_MINUTES.size():
			return
		DccSettings.set_autosave_minutes(AUTOSAVE_MINUTES[i])
		DccSettings.set_autosave_enabled(true)
	## The clock is re-armed here, not on the next popup: `apply_autosave_setting()`
	## is what File ▸ Autosave already calls, and a changed interval that only
	## takes effect after the next toggle is the silently-inert shape this file
	## forbids.
	_host.apply_autosave_setting()
	_refresh_autosave_menu()

## `"edited 5 days ago"` -> `"5 d ago"` -- `OpenProjectDialog._relative_time()`'s
## own prose, reformatted to the canvas's terse wording
## (`cartalith-dcc-parts.js:136`: `'VHAREN REACH — 129384 · 5 d ago'`,
## `'KESSA — 774201 · 3 w ago'`) at the one place it is displayed, in
## `menus.gd`. **Display-only**: the time bucketing itself (just now / min / h
## / yesterday / days / weeks / a date) is `open_project_dialog.gd`'s, computed
## once and read here unchanged -- this only rewrites the two multi-word units
## the canvas ever shows abbreviated, the same way `DccUnits.suffix()`'s own
## header prefers "nm" over "nmi" for a shorter, still-standard unit. The other
## branches ("edited just now", "edited yesterday", a bare date) have no canvas
## example to match, so per rule 2 (derive minimally, do not invent a
## treatment) they are left as `open_project_dialog.gd` wrote them, minus the
## same leading "edited " every branch carries.
func _terse_age(edited: String) -> String:
	var s := edited
	if s.begins_with("edited "):
		s = s.substr(7)
	return s.replace(" days ago", " d ago").replace(" weeks ago", " w ago")

## Rebuilds File ▸ Recent worlds from `DccSettings.recent_projects()` on every popup,
## because the list changes as projects are opened. A path that no longer exists is
## labelled "file not found" instead of borrowing a made-up age. Item ids are the list
## indices, which `_on_recent_world` reads back, so the two must stay index-parallel.
## An empty list shows a `_readout` row, never a bare disabled item.
func _refresh_recent_worlds() -> void:
	_recent_popup.clear()
	var recents: Array = DccSettings.recent_projects()
	if recents.is_empty():
		_readout(_recent_popup, "No recent projects",
			"Projects are opened by path -- this fills in as File ▸ Open project… is used.")
		return
	for i in recents.size():
		var path := String(recents[i])
		var label := path.get_file().get_basename()
		## **Gate C2: a moved/deleted file must still show something true.**
		## `FileAccess.get_modified_time()` on a path that no longer resolves
		## returns 0, and `_relative_time(0)` answers "never opened" -- false
		## for an entry that is only in this list because `remember_project()`
		## ran after a real `load_save`. Checked here, before that path is
		## taken, so the row states the true reason (the file moved or was
		## deleted) instead of repeating a borrowed phrase that does not fit.
		if not FileAccess.file_exists(path):
			label += " — file not found"
			_recent_popup.add_item(label, ID_LIST_RECENT + i)
			_recent_popup.set_item_tooltip(i,
				"%s\nThis file has moved or been deleted since it was last opened. Choose this row to remove it from the list; nothing on disk is touched." % path)
			continue
		## **The world, not the file.** These read `__diagreview_project__.zip`
		## until 2026-09-07 -- a filename with its extension -- where the
		## 2026-08-31 canvas draws `VHAREN REACH — 129384 · 5 d ago`: name, seed,
		## age.
		##
		## `OpenProjectDialog.project_meta()` is public precisely so a second
		## caller does not write a second `ZIPReader` walk -- its own header says
		## so, for `phone_project_picker.gd` -- and it caches on path+mtime, so
		## rebuilding this submenu on every `about_to_popup` re-opens nothing.
		##
		## **The secondary-text half of the canvas row stays impossible**: a
		## `PopupMenu` item has no second line, which is why the full path is
		## still the tooltip rather than a subtitle. The label half was never
		## blocked by that, and is what this fixes.
		##
		## **The name half was reported rather than fixed 2026-09-13 (Part C,
		## Gate C1), and now is fixed.** That entry's own premise turned out
		## half right: `project.json` genuinely carried no world name then, but
		## the reason was never that a world has no name concept -- a
		## `cartalith-civ` culture/syllable naming stream has named continents
		## and settlements since before this row was filed. `world.name`
		## (`SAVEFILE_COMPAT.md` §7, `SaveParams::name`, `cartalith_civ::
		## naming::world_name`) is that same mechanism generating one more
		## thing, written into `project.json`'s `world` object the same
		## additive-MAY way `world.origin` already was -- no `format_version`
		## bump, and an archive saved before this field existed still opens
		## with `meta.get("name", "")` reading empty, same as before.
		var meta: Dictionary = OpenProjectDialog.project_meta(path)
		var name_s := String(meta.get("name", ""))
		if name_s != "":
			label = name_s
		var seed_s := String(meta.get("seed", ""))
		if seed_s != "" and seed_s != "seed unread":
			label += " — %s" % seed_s
		var edited := String(meta.get("edited", ""))
		if edited != "":
			label += " · %s" % _terse_age(edited)
		_recent_popup.add_item(label, ID_LIST_RECENT + i)
		_recent_popup.set_item_tooltip(i, path)

## Serves a File ▸ Recent worlds row: the id is an index into the CURRENT
## `DccSettings.recent_projects()`, and an out-of-range id (the list shrank since the
## popup was built) is ignored rather than opening a wrong path.
##
## Opens under the busy overlay (`DccApp.open_project_busy`, 2026-10-12): the result was never read
## here, so nothing waits on it. A host without that method (an older or stub host) gets the plain
## synchronous open it always had.
##
## **A row whose file is gone is removed when chosen, and says so** (6T device pass 2026-12-12, `s94_file.jpg`:
## `t15_483920 — file not found` sat in the list with no way out but a failed open). Chosen over pruning missing rows
## when the list is built, which would drop an entry the user never saw go (a save on a card or drive that is only
## unplugged comes back). The removal is the user's own choice of that row, and the toast names it.
func _on_recent_world(id: int) -> void:
	id -= ID_LIST_RECENT   ## IA-0: the row's index (see `ID_LIST_FIRST`)
	var recents: Array = DccSettings.recent_projects()
	if id >= 0 and id < recents.size() and not FileAccess.file_exists(String(recents[id])):
		var gone := String(recents[id])
		DccSettings.forget_project(gone)
		var line := "Removed %s from Recent worlds: the file is no longer on disk (nothing on disk was changed)." % gone.get_file()
		_host.set_status("hint", line, "text_dim")
		if _host.has_method("phone_toast"):   ## the phone's status line is hidden; the toast draws nothing elsewhere
			_host.phone_toast(line)
		return
	if id >= 0 and id < recents.size():
		if _host.has_method("open_project_busy"):
			_host.open_project_busy(String(recents[id]))
		else:
			_host.open_recent_project(String(recents[id]))

## Dispatcher for the File menu's `id_pressed`: each arm calls the matching `_host`
## method (new/open/save/save-as/autosave toggle/revert/close/show-on-disk/share); Reset generation parameters
## (moved from Edit by IA-3) goes to `_reset_all_params()`, the one arm Edit's and the tablet World menu's share.
## Enabled/disabled state is NOT decided here (the builder's `about_to_popup` does it),
## so each host method must refuse its own bad states. `New world from selection` is
## guarded with `has_method` so an older `app.gd` does not crash the dispatch.
func _on_file(id: int) -> void:
	match id:
		ID_NEW_WORLD: _host.open_new_world()
		ID_OPEN_PROJECT: _host.open_project_picker()
		ID_SAVE: _host.save_project()
		ID_SAVE_AS: _host.save_project_as()
		ID_AUTOSAVE:
			DccSettings.set_autosave_enabled(not DccSettings.autosave_enabled())
			_host.apply_autosave_setting()
		ID_REVERT: _host.revert_to_saved()
		ID_CLOSE: _host.close_project()
		ID_SHOW_ON_DISK: _host.show_project_on_disk()
		ID_SHARE_PROJECT: _host.share_project()
		## Guarded rather than called bare, the same way `ID_FIND_ON_MAP` is:
		## the confirm and every refusal live in `app.gd`, which is a different
		## pass's file, so a shell built against an older `app.gd` opens every
		## other File row cleanly instead of crashing this popup's dispatch.
		ID_NEW_WORLD_FROM_SELECTION:
			if _host.has_method("new_world_from_selection"):
				_host.new_world_from_selection()
		ID_EDIT_RESET_PARAMS: _reset_all_params()

# -- §2.2 Edit ----------------------------------------------------------------

## Undo / Redo / Undo history -- factored out of `_edit()` 2026-09-12 so the
## tablet's ☰ overflow can promote this block to its own top level
## (`TABLET_UI_SPEC.md` §2.1's OVERFLOW row) while `_edit()` keeps calling it
## in place for PC/phone, unchanged. Wires its own `about_to_popup` refresh;
## the caller still owns connecting `p.id_pressed` to `_on_edit`.
func _build_undo_redo(p: PopupMenu) -> void:
	## Global heightmap undo -- the reference's `undoBtn`/`undoLast`, register
	## ED-01. Covers the two destructive height operations this port has
	## bound (Sculpt ▸ Commit to map, and Carve fjords), which is the same
	## set the reference's own `pushUndo()` guards minus the eight erosion
	## passes it has and this port does not yet run.
	##
	## Not the same control as the right dock's Sculpt ▸ Undo, which steps
	## back through an *uncommitted* draft's stamps. The reference draws the
	## identical line and routes Ctrl+Z to whichever is in context; here the
	## accelerator stays on this one, since the draft's own Undo sits two
	## clicks away in the dock beside the stack it edits.
	_live(p, "Undo", ID_UNDO, KEY_MASK_CTRL | KEY_Z)
	var undo_idx := p.item_count - 1
	## **The reason on this row expired on 2026-08-31.** It said "global undo
	## has no redo, in this port or the reference", which was true of a ledger
	## that popped rather than cursored -- and the engine grew `redo_available`
	## / `redo_label` / `redo_last` that same day. A reason that outlives its
	## gap is the same defect as wiring that does not work.
	##
	## Guarded on the binding rather than assumed present, exactly as every
	## other row here that reaches a young `#[func]` is: a shell newer than the
	## `libcartalith_godot` beside it must go back to being disabled and say
	## which half is missing (`engine_bridge.gd`'s `_has()` block).
	var redo_idx := -1
	if _bridge.has_method("redo_available") and _engine_has("redo_available"):
		_live(p, "Redo", ID_REDO, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_Z)
		redo_idx = p.item_count - 1
	else:
		## `WorldGen.redo_available` missing -- this build predates it.
		_todo(p, "Redo",
			"This version of the app can't do that yet -- an update is needed to add it. " +
			"The Sculpt draft's own stamp history (right dock, while the Sculpt tool is active) " +
			"has a Redo either way, and is a different stack: it steps back through an " +
			"uncommitted draft's stamps rather than through committed height operations.")
	## `GUI_GAP_REGISTER.md` **ED-02**, built 2026-08-25 as the *ledger* §7.1
	## asked for rather than the five-row list a previous pass declined to
	## ship. It records every commit and reverses the ones it can, saying per
	## row which is which.
	_live(p, "Undo history…", ID_UNDO_HISTORY)
	p.set_item_tooltip(p.item_count - 1,
		"Opens the history ledger in the right dock: every committed operation this "
		+ "session, newest first, with the open Sculpt draft above them as its own "
		+ "tier. A row marked ▲ still has a height snapshot and can be reverted to; "
		+ "one marked · happened and cannot be walked back, and says exactly what is "
		+ "not retained; ◼ is a generate or a load, where history starts. Reverting "
		+ "is linear -- it discards everything after the row -- and asks first when "
		+ "it would discard more than one step.")
	## The row's label carries the operation name and the live cost, the way
	## the reference's own header pairs "↩ Undo" with `#undoMem`'s
	## "N steps saved · M MB". Rebuilt on every popup because both change
	## with every commit -- there is no signal to subscribe to.
	var refresh_rows := func():
		## **Skipped while a worker holds the engine** (found-bug sweep 2026-10-11, G6, found by
		## the ET-C4 agent): every read below (`undo_stats`, `can_undo_any`, the labels) is a
		## `WorldGen` call, and a look-history commit mid-generation reaches this through the
		## `lh_sig.changed` connection, which was the `bind() failed` panic. The rows keep the
		## state they had and are re-evaluated by the signals wired below, which now include the
		## two landmark runs (they set `generating` without `generation_finished`).
		if _bridge.generating:
			return
		var stats: Dictionary = _bridge.undo_stats()
		## Ruling BY item 2: the shared look history (ramp / biome colours /
		## style) answers this row whenever the most recent edit was a look edit
		## (`look_history.wants_undo`) or the height stack has nothing left.
		var lh = _host.look_history
		var look_undo: bool = lh.wants_undo(_bridge)
		var can: bool = _host.can_undo_any()
		p.set_item_disabled(undo_idx, not can)
		if look_undo:
			p.set_item_text(undo_idx, "Undo %s" % _host.undo_target_label())
			p.set_item_tooltip(undo_idx, "Look history: %d step%s. Separate from the height-map undo; "
				% [lh.cursor, "" if lh.cursor == 1 else "s"] + "Ctrl+Z steps whichever you edited last.")
		elif can:
			p.set_item_text(undo_idx, "Undo %s" % _host.undo_target_label())
			p.set_item_tooltip(undo_idx, "%s · %s held" % [
				_undo_depth_text(stats), _mb(int(stats.get("bytes", 0)))])
		else:
			p.set_item_text(undo_idx, "Undo")
			p.set_item_tooltip(undo_idx, _undo_empty_reason())
		if redo_idx >= 0:
			var can_redo: bool = _host.can_redo_any()
			p.set_item_disabled(redo_idx, not can_redo)
			p.set_item_text(redo_idx,
				("Redo %s" % _host.redo_target_label()) if can_redo else "Redo")
			## The empty-state reason says only what was actually checked --
			## `redo_available()` came back false -- and points at the ledger
			## rather than describing a stack shape this file has not read.
			## `WorldGen.redo_available()` is false in the empty-state case.
			p.set_item_tooltip(redo_idx,
				"Puts back the step Undo took off. Edit ▸ Undo history… shows the whole ledger." if can_redo
				else "Nothing to redo. Edit ▸ Undo history… shows what the ledger is holding.")
	_undo_row_refreshers.append(refresh_rows)
	p.about_to_popup.connect(refresh_rows)
	## An Edit row that is disabled does NOT fire its accelerator, so the rows must
	## be right BEFORE the menu is ever opened (a user who never opens Edit presses
	## Ctrl+Z). Found 2026-10-10 by a real key event: the rows were refreshed only
	## on popup, so after one visit to Edit while empty, Ctrl+Z stayed dead until the
	## next visit. Re-run on every look-history change and every engine signal that
	## can move the height stack, plus from `refresh_undo_rows()` (called by the
	## host after each undo/redo).
	if not _undo_rows_wired:
		_undo_rows_wired = true
		var lh_sig = _host.get("look_history")
		if lh_sig != null:
			lh_sig.changed.connect(refresh_undo_rows)
		## `annotations_edited`: a label, icon or landmark-name edit is an undo step with no height snapshot behind it,
		## so without this the Undo row stayed disabled after one and swallowed Ctrl+Z (found by `_announdo_probe.gd`).
		for sig in ["generation_finished", "params_applied", "world_loaded", "dirty_changed",
				"landmark_finished", "landmark_refine_finished", "annotations_edited"]:
			_bridge.connect(sig, func(_a = null): refresh_undo_rows())
	refresh_undo_rows()

## The Window ▸ 3D capability menu's relay on `ViewportHost.view_mode_changed` and the viewport it is on
## (`_build_view3d_rows()`), held so a class swap can undo it (`S4_INVENTORY.md` section 15.4).
var _view3d_mode_relay: Callable
var _view3d_viewport: ViewportHost

## MS-1 S4.2: disconnects what this object connected to a survivor that `DccApp._drop_connections_to()` cannot
## find by receiver (see `_view3d_mode_relay`). Called by `DccApp._unmount_app_composition()` on the old object
## before it is replaced; harmless on one that never built.
func release_survivor_connections() -> void:
	if _view3d_viewport != null and is_instance_valid(_view3d_viewport) and _view3d_mode_relay.is_valid() 			and _view3d_viewport.view_mode_changed.is_connected(_view3d_mode_relay):
		_view3d_viewport.view_mode_changed.disconnect(_view3d_mode_relay)
	_view3d_mode_relay = Callable()
	_view3d_viewport = null

## Re-evaluate the enabled state, label and tooltip of every built Edit ▸ Undo /
## Redo row against `DccApp.can_undo_any()` routing. Must be called whenever a
## history changes (the look history and the engine signals are wired to it in
## the Edit builder; the host also calls it after each undo/redo), because a
## disabled row silently swallows its accelerator.
func refresh_undo_rows() -> void:
	for r in _undo_row_refreshers:
		r.call()

## Deselect's tooltip until PC-1: the shipped string, moved here unchanged.
const DESELECT_TIP := "Clears the settlement, label or icon selection in the active domain. Not the same as Escape, which puts the tool down and deliberately leaves the selection alone."

## Deselect's tooltip from PC-1, when `clear_selection()` clears the one shared selection
## (`PC_SHELL_PROPOSAL.md` §3.1, finding S1). **Its last sentence says what Escape does since §3.9's Escape change**
## ("With nothing open, it deselects", `app.gd::_unhandled_key_input`).
const DESELECT_ONE_TIP := "Clears the selection: everything that shows it empties together, and Previous selection (Alt+←) brings it back. Escape does the same once nothing else has a use for it: it closes or puts down what is open first, then clears the selection."

## Why Previous / Next selection are disabled before PC-1. Checked 2026-11-01 at `a38e0ac`: the
## shell holds three separate selections (`app.gd::clear_selection()`'s own header: "none of them
## knew about the others"), and nothing in `shell/` records past ones (`grep -rn -i "selection
## history\|select_back\|previous selection" shell/` finds nothing).
const SELECTION_HISTORY_TODO := "Not built yet: each workspace keeps its own selection and nothing records the ones before, so there is nothing to step back or forward to. This comes later, with one shared selection."

## Previous selection's tooltip once it is live.
const SELECT_BACK_TIP := "Selects what was selected before, like a browser's Back. Everything that shows the selection follows."
## Next selection's tooltip once it is live.
const CTX_BACK_TIP := "Shows the context window you had open before this one (the roster, a place, a city, Conflicts, Saved journeys), as it was left. The same step as the window's BACK button."
const CTX_FORWARD_TIP := "Undoes a Previous context window. The same step as the window's FORWARD button."
const CTX_BACK_NONE := "No earlier context window to go back to."
const CTX_FORWARD_NONE := "No later context window to go forward to."
const SELECT_FORWARD_TIP := "Selects again what Previous selection stepped back from, like a browser's Forward."
## Status line when Previous selection has nowhere to go. A statement about the history, never an
## error: the row is enabled whenever PC-1 exists, and an empty history is an ordinary state.
const SELECT_BACK_NONE := "No earlier selection to go back to."
## Status line when Next selection has nowhere to go.
const SELECT_FORWARD_NONE := "No later selection to go forward to."

## Edit ▸ Context card's tooltip. What `app.gd::_open_context_card_from_keyboard()` does today, read at
## the symbol: `request_at(last_mouse_pos(), "keyboard")`, and the map's centre when that request is
## empty. **When §3.1's S3 lands (the card opens at the selection) this must change with it.**
const CONTEXT_CARD_TIP := "Opens the map's context card at the pointer's last position over the map, or at the map's centre when the pointer is off it. The Menu key does the same."

## Edit ▸ Cartwheel at the pointer's tooltip. The two gestures are `radial_ring.gd`'s: a key-up with no
## slot under the pointer leaves the ring open ("sticky") for a click, a key-up over a slot picks it
## (`release()`). Opened from the menu, a click on a slot picks it (`context_broker.gd::ring_click()`).
const CARTWHEEL_TIP := "Opens the cartwheel where the pointer last was over the map. Tap the key to leave it open and click a slot; hold the key, aim at a slot and let go to pick it."

## Deselect's tooltip for the form this build can honour: `DESELECT_ONE_TIP` once the host has the
## selection history (PC-1's `select_back`), `DESELECT_TIP` before. The row's behaviour is
## `app.gd::clear_selection()`'s in both forms; only the claim about it changes.
func _deselect_tip() -> String:
	return DESELECT_ONE_TIP if _host_has("select_back") else DESELECT_TIP

## Edit ▸ Previous selection (Alt+←) and Next selection (Alt+→), after Deselect, in the mockup's
## order (`design/mobile-shell-2026-10-31/Shell.dc.html`, the desktop Edit menu).
##
## Live only when the host has the method each row calls (PC-1's selection history); a `_todo` row
## with `SELECTION_HISTORY_TODO` before that, so the menu never offers a step it cannot take.
## Alt+← and Alt+→ were free: no row in this file binds an Alt chord, and the only Left/Right
## handlers in the project belong to a surface that is open at the time (`context_card.gd::_key()`
## while the card is open; `quick_bar_window.gd` uses Alt+Up/Down). `check_symbols.sh`, keys section.
##
## **Guarded against a focused text field (Ruling DX, PQ12: "no").** A menu accelerator runs after the
## focused control has had the key. On macOS a `LineEdit` takes Alt+← as word-left first; on Windows and
## Linux it does not, so the press reaches the row while the user types. `_on_edit_selection()` drops a
## press that came from the key while a field has focus (`_typed_into_field()`), the guard the map rows
## below use, and still acts on a click on the row.
func _build_selection_rows(p: PopupMenu) -> void:
	if _host_has("select_back"):
		_live(p, "Previous selection", ID_EDIT_SELECT_BACK, KEY_MASK_ALT | KEY_LEFT)
		p.set_item_tooltip(p.item_count - 1, SELECT_BACK_TIP)
	else:
		_todo(p, "Previous selection", SELECTION_HISTORY_TODO)
	if _host_has("select_forward"):
		_live(p, "Next selection", ID_EDIT_SELECT_FORWARD, KEY_MASK_ALT | KEY_RIGHT)
		p.set_item_tooltip(p.item_count - 1, SELECT_FORWARD_TIP)
	else:
		_todo(p, "Next selection", SELECTION_HISTORY_TODO)
	## The context windows' own trail (PC-7's leftover). Ctrl+[ and Ctrl+] are the browser and editor
	## "back / forward" pair and are bound nowhere else in this file (`grep BRACKET` was empty); Alt+←/→
	## above are the map's selection history, so the two histories cannot share keys. Not on the phone and
	## tablet, which register no trail (`ContextWindow.applies()`); a press with nothing to walk to says so.
	if _host_has("context_window_back") and not _phone_omits("context_trail") and not DccTheme.is_tablet():
		_live(p, "Previous context window", ID_EDIT_CTX_BACK, KEY_MASK_CTRL | KEY_BRACKETLEFT)
		p.set_item_tooltip(p.item_count - 1, CTX_BACK_TIP)
		_live(p, "Next context window", ID_EDIT_CTX_FORWARD, KEY_MASK_CTRL | KEY_BRACKETRIGHT)
		p.set_item_tooltip(p.item_count - 1, CTX_FORWARD_TIP)

## Edit ▸ Context card (Shift+F10) and Edit ▸ Cartwheel at the pointer (Q), after Find on map….
##
## **Why rows at all:** §3.9 makes the two keys rebindable and listed (finding M8). Both used to be
## matched in `app.gd::_unhandled_key_input`, which `shortcuts_dialog.gd` cannot read and
## `DccSettings`' shortcut store does not cover. A row's accelerator goes through `_bind_accelerator`,
## so it is rebindable and the reference lists it with no table written anywhere.
##
## **What stays in `app.gd`** (`09_app_keys.gd`): the cartwheel's key-UP, which follows this row's
## binding through `cartwheel_keycode()`, and the Menu key, the card's fixed second key (one `PopupMenu`
## item holds one accelerator; `shortcuts_dialog.gd::UNLISTED` lists it). Each handler keeps the old
## text-field guard (`_typed_into_field()`), so typing Q or Shift+F10 in a field opens nothing.
##
## **Not built on the phone** (Ruling DX, PQ10: a stated exception to the phone's row for row). The
## phone's menu bar lives in a hidden model node
## (`dcc_shell.gd`, `PhoneMenuModel`, `visible = false`), so no accelerator fires there, and both
## surfaces are pointer surfaces: the cartwheel's touch scale is the tablet's (`radial_ring.gd::
## _apply_touch_scale()`), and the phone opens the card by its own gesture (`MAP_CONTEXT_SCOPE.md`,
## fork F1). A phone with a hardware keyboard loses Q and Shift+F10, which it has today through
## `_unhandled_key_input`, and keeps the Menu key. That is a stated drop (README).
##
## Bare Q as a menu accelerator: a focused `LineEdit` or `TextEdit` consumes a printable key before
## `_shortcut_input` runs, and no tool button uses Q (the tool letters are B F I L M R S T V W).
## Behaviour change: Ctrl+Q and Shift+Q no longer open the cartwheel, which the old
## `event.keycode == KEY_Q` test let them do; a menu accelerator matches its modifiers exactly.
func _build_map_surface_rows(p: PopupMenu) -> void:
	if not _phone_omits("context_card"):
		_live(p, "Context card", ID_EDIT_CONTEXT_CARD, KEY_MASK_SHIFT | KEY_F10)
		p.set_item_tooltip(p.item_count - 1, CONTEXT_CARD_TIP)
	if _phone_omits("cartwheel"):
		return
	_live(p, "Cartwheel at the pointer", ID_EDIT_CARTWHEEL, KEY_Q)
	p.set_item_tooltip(p.item_count - 1, CARTWHEEL_TIP)

## The dispatcher for the four rows above, connected beside `_on_edit` by `_edit()`. Ignores every id
## it does not own, like every dispatcher sharing a popup in this file.
##
## Previous / Next: their ids exist only on live rows, so the host has the method whenever one
## arrives here; a `false` (nothing to step to) says so in the status line rather than doing nothing.
## All four rows skip a press that came from the key while a text field has focus (for the map rows,
## the guard `app.gd::_unhandled_key_input` used to apply; for Alt+← and Alt+→, Ruling DX PQ12), and run
## on a click whatever has focus.
func _on_edit_selection(id: int) -> void:
	match id:
		ID_EDIT_SELECT_BACK:
			if _typed_into_field(id):
				return
			if not bool(_host.select_back()):
				_host.set_status("hint", SELECT_BACK_NONE, "text_ghost")
		ID_EDIT_SELECT_FORWARD:
			if _typed_into_field(id):
				return
			if not bool(_host.select_forward()):
				_host.set_status("hint", SELECT_FORWARD_NONE, "text_ghost")
		ID_EDIT_CTX_BACK:
			if not bool(_host.context_window_back()):
				_host.set_status("hint", CTX_BACK_NONE, "text_ghost")
		ID_EDIT_CTX_FORWARD:
			if not bool(_host.context_window_forward()):
				_host.set_status("hint", CTX_FORWARD_NONE, "text_ghost")
		ID_EDIT_CONTEXT_CARD:
			if not _typed_into_field(id):
				_host.open_context_card()
		ID_EDIT_CARTWHEEL:
			if not _typed_into_field(id):
				_host.open_cartwheel_at_pointer()


## Cut / Copy / Paste / Delete / Select all / Deselect / Find on map -- what
## remains of Edit once Undo/Redo/Undo history promote to the tablet's ☰
## overflow and Reset generation parameters moves to the tablet's World menu
## (factored out 2026-09-12; unchanged call site and order for PC/phone).
func _build_edit_actions(p: PopupMenu) -> void:
	## **These six rows used to say "Nothing is selectable for editing yet
	## beyond settlements, which are read-only." Both halves of that were
	## false**, and had been since well before 2026-08-30 when a Nortantis
	## comparison happened to read them next to the bindings.
	##
	## Three independent selections exist and this shell calls all three:
	## icons (`icon_get_selected` / `icon_hit_test` / `icon_delete`, reached
	## from `cartography_workspace.gd`), labels (`label_select` /
	## `label_get_selected` / `label_delete`, same file), and settlements --
	## which are not read-only either: `app.gd`'s `KEY_DELETE` branch has
	## routed to `civilization_workspace.on_delete_key()` →
	## `place_editor_window.confirm_delete()` the whole time.
	##
	## So Delete already worked from the keyboard while the menu row beside it
	## said deletion could not exist. That is `PARITY_AUDIT.md` §23's defect
	## class with the polarity reversed -- the *disclosure* was the stale
	## artefact, not the wiring -- which is exactly why `audit_wiring.py`
	## cannot see it: every one of those `#[func]`s scores as reached.
	##
	## Delete went live on that finding, through the same
	## `app.delete_selection()` the key does. **The other five followed on
	## 2026-09-03 and none of them is a `_todo` any more**: the sentence that
	## stood here -- *"what is missing is not selectability, it is a clipboard
	## model and a multi-selection"* -- named the two gaps `PARITY_AUDIT.md`
	## §20 sized ED-03/ED-04 as large for, and both are closed (the
	## multi-selection by `selection.rs`, the clipboard by `_clipboard` below).
	## **Steps two and three of the owner's ruling, built 2026-09-03.** These
	## three rows carried a `_todo` whose reason -- *"No clipboard model
	## exists ... nothing can serialise an icon or a label into a buffer"* --
	## was true when it was written and is retired here rather than reworded,
	## because the buffer now exists: see `_clipboard` and `_carto_snapshot()`
	## below for the model and for why it is in-process rather than serialised.
	##
	## They are `_live` and not `_todo`, and the availability that used to be a
	## permanent "no" is now a per-popup question the `about_to_popup` handler
	## at the end of this function answers against real state -- the same shape
	## `Undo` and `Redo` above already use. A row that is dark because nothing
	## is selected says so; it does not claim the capability is missing.
	##
	## Ctrl+X/C/V do not steal a text field's own clipboard, for the reason the
	## Delete row below records: Godot delivers `_gui_input` to the focused
	## `Control` before `_shortcut_input` runs the popup accelerators, so a
	## `LineEdit` eats its own copy and paste first. That matters more here
	## than it does for Delete -- this shell has `LineEdit`s in the label
	## prompt, the vault, the data manager and every search field.
	_live(p, "Cut", ID_CUT, KEY_MASK_CTRL | KEY_X)
	var cut_idx := p.item_count - 1
	_live(p, "Copy", ID_COPY, KEY_MASK_CTRL | KEY_C)
	var copy_idx := p.item_count - 1
	_live(p, "Paste", ID_PASTE, KEY_MASK_CTRL | KEY_V)
	var paste_idx := p.item_count - 1
	## §2.2 prints this row's shortcut as `⌫`. That glyph is the Mac name for
	## the key `app.gd` already binds -- `KEY_DELETE`, routed to
	## `delete_selection()` through every workspace's `on_delete_key()` -- so the
	## accelerator names the real key rather than the spec's glyph. The row had
	## none at all, which made it the one live Edit item whose shortcut column
	## was blank while the key worked.
	##
	## Safe to put on the menu even though `app.gd` also handles it: Godot
	## delivers `_gui_input` to a focused `Control` **before** `_shortcut_input`
	## runs the popup accelerators, so a `LineEdit` still eats its own Delete.
	_live(p, "Delete", ID_DELETE, KEY_DELETE)
	p.set_item_tooltip(p.item_count - 1,
		"Delete the current selection. The Delete key does the same thing; this row " +
		"exists because a keyboard-only capability is not a discoverable one.")
	p.add_separator()
	## **This row's old reason is now false and is replaced.** It read: *"Every
	## selection in the shell holds exactly one item -- icon_get_selected and
	## label_get_selected each return a single index -- so there is no
	## multi-selection for this to select into."* Both getters still return a
	## single index, but each is now that entity kind's selection *set* primary
	## (`selection.rs`), the sets hold any number, and `icon_select_all()` /
	## `label_select_all()` / `sculpt_select_all_stamps()` are bound and
	## wrapped. The thing this row said did not exist now does.
	##
	## **It stopped being disabled on 2026-09-03.** The last thing it was
	## waiting on was §2.2's "scoped to the active layer" dispatch, which
	## `_select_all()` below now is: CARTO selects its icons and labels, WORLD
	## selects the open Sculpt draft's stamps, and CIVIL is dark with the one
	## true reason left (settlements have no selection set of their own -- the
	## fourth entity kind `selection.rs` does not cover).
	_live(p, "Select all", ID_SELECT_ALL, KEY_MASK_CTRL | KEY_A)
	var select_all_idx := p.item_count - 1
	## §2.2's other half, live since 2026-08-30. Its reason used to be "no
	## shared way to clear them", which was true of all three selections at
	## once: settlements had no `on_deselect`, and icons had no engine call to
	## clear with (labels always did -- `label_select(-1)`). `DccApp.
	## clear_selection()` is that shared way and `icon_deselect()` is the
	## binding it needed.
	##
	## **Select all above is live too now, and the two are still not the same
	## job.** Two sentences have been retired from this spot in turn: *"Every
	## selection here holds exactly one item, so there is nothing for Select
	## all to select INTO"* (2026-09-03, with the multi-selection model), then
	## *"Select all above stays disabled"* (later the same day, with the
	## clipboard). Deselect never depended on either: clearing a set of any
	## size is `clear_selection()`'s same one call per owner. Since PC-1 it
	## clears the one selection in every domain first (`DccApp.select("", -1)`,
	## so Previous selection brings it back); labels and icons stay scoped by
	## the workspace guard rather than by `_select_all()`'s own `match`.
	_live(p, "Deselect", ID_DESELECT, KEY_MASK_CTRL | KEY_D)
	p.set_item_tooltip(p.item_count - 1, _deselect_tip())
	_build_selection_rows(p)
	p.add_separator()
	## §2.2: "Search places, labels, factions, routes; result pans the
	## viewport." Both halves now exist: `PlaceSearch` (shell/place_search.gd)
	## builds the entity index off `EngineBridge.settlements()` /
	## `get_factions()` / `label_list()` / `roads()` / `sea_routes()`, and
	## `ViewportHost.move_view_to()` was always the pan half. This row only
	## opens the picker -- `_host.open_find_on_map()`, guarded the way every
	## `_host` call this file did not itself add already is, since `_host`
	## (`dcc_shell.gd`) is owned by a different pass and may not carry the
	## method yet.
	## IA-3 (P-6): "Search…", the name the dialog it opens answers to on every form; "Find on map" stays findable
	## as an alias row (`command_index.gd::EXTRAS`) that runs this row.
	_live(p, "Search…", ID_FIND_ON_MAP, KEY_MASK_CTRL | KEY_F)
	_build_map_surface_rows(p)
	## The four clipboard rows, in their own function because the state
	## they read is five questions deep and this lambda is already long.
	p.about_to_popup.connect(func():
		_refresh_clipboard_rows(p, cut_idx, copy_idx, paste_idx, select_all_idx))

## File's WORLD band, built by this one function (IA-7, Ruling IK, proposal 4.1): New world…, Generate world, Reset
## generation parameters, Reset one stage ▸ and New world from selection… (ids 10, 710, 600, 610-619, 18). File calls
## it on the PC, the phone and the wide tablet; the short tablet bar's World menu calls it instead, so the two can never
## list different rows. It connects `_on_world` (for 710, in `_build_generate_world_row`) and the selection row's
## refresher; the caller routes 10, 18 and 600 through `_on_file`. Must never run twice on one bar (each id once).
func _build_world_band(p: PopupMenu) -> void:
	_live(p, "New world…", ID_NEW_WORLD, KEY_MASK_CTRL | KEY_N)
	_session_gate_row(p, p.item_count - 1)
	## Ruling DY (PQ6): Generate world, directly after New world….
	_build_generate_world_row(p)
	## IA-3 (Q4): the two reset rows moved here from Edit, beside Generate world, with their ids (600, 610-619).
	_build_reset_generation(p)

	## `ID_NEW_WORLD_FROM_SELECTION`'s own const carries why this row is in
	## File and in this position. The tooltip is set **here** as well as in
	## `about_to_popup`, because `CommandIndex` reads the BUILT state (its own
	## header says so) and a row whose only tooltip arrives on a popup is
	## indexed silent -- the defect that dropped the lighting-rig readout out
	## of the index entirely on 2026-09-05. `about_to_popup` overwrites it with
	## the reason when the row is disabled.
	_live(p, "New world from selection…", ID_NEW_WORLD_FROM_SELECTION)
	var region_new_idx := p.item_count - 1
	p.set_item_tooltip(region_new_idx, REGION_NEW_WORLD_TIP)
	_session_gate_row(p, region_new_idx)
	## The four gates of New world from selection…, moved here from File's own refresher with the row (IA-7).
	p.about_to_popup.connect(func():
		var has_world: bool = _bridge.has_world
		## Four gates, reported in the order a user would clear them. The
		## marquee one is the reference's own (`#regionNewWorldBtn` ships
		## `disabled` and is enabled only once a region is selected) and the
		## same one `data_manager_window.gd` already draws over the other
		## consumer of this rect, Export ▸ Maps -- one marquee, two commands,
		## one sentence about arming it.
		##
		## **The order is load-bearing: `generating` is asked BEFORE
		## `region_get()`.** During a generation the engine object belongs to
		## the worker thread -- `engine_bridge.gd`'s own rule, the reason
		## `param_get` answers from `_params_cache` until `_finish` -- so
		## reaching a `#[func]` on it from this handler is the defect, not the
		## disabled row. Reordering these two branches reintroduces it silently.
		var region_why := ""
		if not _engine_has("region_new_world"):
			region_why = REGION_NEW_WORLD_NO_API
		elif not has_world:
			region_why = REGION_NEW_WORLD_NO_WORLD
		elif _bridge.generating:
			region_why = REGION_NEW_WORLD_BUSY
		elif _bridge.region_get().is_empty():
			region_why = REGION_NEW_WORLD_NO_REGION
		p.set_item_disabled(region_new_idx, region_why != "")
		p.set_item_tooltip(region_new_idx,
			region_why if region_why != "" else REGION_NEW_WORLD_TIP))

## Reset generation parameters + Reset one stage -- moved to the tablet's
## World menu (canvas "Reset to seed…", `TABLET_UI_SPEC.md` §2.1) 2026-09-12;
## built here for File's WORLD band on the PC, the phone and the wide tablet
## (moved from Edit by IA-3, Q4; ids 600 and 610-619 unchanged). Kept as "Reset generation parameters" rather than renamed to the
## canvas's "Reset to seed…": the row does not touch the seed specifically
## (RESET_ALL_TIP says so), and Ruling E's precedent -- keep the engine's own
## truthful name over the canvas's imprecise one -- applies the same way here.
func _build_reset_generation(p: PopupMenu) -> void:
	## `reset_params()` has been on the bridge (`engine_bridge.gd`) and bound
	## in `lib.rs` since the parameter table landed, in **both** of its forms --
	## the whole table, or a named subset -- and the shell called neither. The
	## two rows here are those two forms and nothing more.
	##
	## Neither regenerates. The engine reads the table once at the start of a
	## run, so a reset is a change to what the *next* Generate will build, and
	## saying otherwise on the row would be the same overclaim `param_set`'s own
	## comment warns about.
	_live(p, "Reset generation parameters", ID_EDIT_RESET_PARAMS)
	var reset_idx := p.item_count - 1
	p.set_item_tooltip(reset_idx, RESET_ALL_TIP)
	_session_gate_row(p, reset_idx)
	_build_reset_stage_menu(p)
	## The `Reset one stage` submenu row `_build_reset_stage_menu()` just added:
	## disabling the parent row is what keeps the ten stage rows closed.
	_session_gate_row(p, p.item_count - 1)
	## Both reset rows go dark for a generation, for `param_set`'s own
	## reason: the worker thread holds the engine object mutably borrowed,
	## and reaching a `#[func]` anyway is the `Gd<T>::bind() failed, already
	## bound` failure `engine_bridge.gd`'s multi-GPU block documents.
	p.about_to_popup.connect(func():
		var params_busy: bool = _bridge.generating or not _bridge.params_available()
		p.set_item_disabled(reset_idx, params_busy)
		p.set_item_tooltip(reset_idx, RESET_BUSY_TIP if params_busy else RESET_ALL_TIP))

## `full=false` on the tablet builds only the middle part (Cut…Cartwheel at the pointer, then IA-5's bookmark rows): Undo/Redo/Undo history
## promote to ☰'s own top level -- see `_overflow()`. `full=true` (the default, and PC/phone's only call) adds
## them on top. Reset generation parameters and Reset one stage left Edit in IA-3 (Q4): they are File's WORLD band
## now, or the short tablet bar's World menu.
func _edit(p: PopupMenu, full: bool = true) -> void:
	if full:
		_build_undo_redo(p)
		p.add_separator()
	_build_edit_actions(p)
	_build_bookmark_rows(p)
	p.id_pressed.connect(_on_edit)
	p.id_pressed.connect(_on_edit_selection)

## IA-5 (Ruling IK, Q13, G-13): Edit ▸ Bookmark the selection (Ctrl+B, checked free against every `_bind_accelerator` and
## key handler in `shell/` on 2026-11-30) and Edit ▸ Bookmarks ▸. Built in its own function so the IA-3 menu moves do not
## touch it. Both run `DccApp.toggle_bookmark` / `DccApp.select`, the same calls the Recent & bookmarks module, the card's
## Bookmark row and the Context panel's ☆ make; nothing here keeps a copy of the bookmarks.
const ID_EDIT_BOOKMARK := 1300
const ID_EDIT_BOOKMARKS_MENU := 1301
## Said when Bookmark the selection runs with nothing a bookmark can hold selected.
const BOOKMARK_NONE := "Select a settlement, faction, landmark, label, icon or pin to bookmark it."
const ContextNoteScript := preload("res://shell/context_note.gd")

## Adds the Bookmarks rows to the Edit menu: a "Bookmark the selection" toggle (Ctrl+B) and a Bookmarks submenu rebuilt
## each time it is about to open from the saved list.
func _build_bookmark_rows(p: PopupMenu) -> void:
	p.add_separator()
	_live(p, "Bookmark the selection", ID_EDIT_BOOKMARK, KEY_MASK_CTRL | KEY_B)
	p.set_item_tooltip(p.item_count - 1, "Bookmarks the selected place, faction, landmark, label, icon or pin, or removes its bookmark. Saved in the world file.")
	var bp := PopupMenu.new()
	bp.name = "Bookmarks"
	_shell.style_popup(bp)
	bp.about_to_popup.connect(_refresh_bookmarks_menu.bind(bp))
	bp.id_pressed.connect(_on_bookmark_pick)
	p.add_child(bp)
	p.add_submenu_item("Bookmarks", "Bookmarks", ID_EDIT_BOOKMARKS_MENU)
	_refresh_bookmarks_menu(bp)
	p.id_pressed.connect(_on_bookmark_row)

## Edit ▸ Bookmark the selection. Ctrl+B typed into a text field (the note editor's bold) stays the field's.
func _on_bookmark_row(id: int) -> void:
	if id != ID_EDIT_BOOKMARK or _typed_into_field(id):
		return
	var sel: Dictionary = _host.selection
	if sel.is_empty() or not ContextNoteScript.BINDABLE.has(String(sel.get("kind", ""))):
		_host.set_status("hint", BOOKMARK_NONE, "text_ghost")
		return
	_host.toggle_bookmark(sel)

## Edit ▸ Bookmarks ▸ rows, re-read on every open: one per bookmark, named as now, selecting it.
func _refresh_bookmarks_menu(bp: PopupMenu) -> void:
	bp.clear()
	var marks: Array = _host.context_bookmarks
	if marks.is_empty():
		bp.add_item("No bookmark in this world", ID_LIST_BOOKMARKS)
		bp.set_item_disabled(0, true)
		return
	for i in marks.size():
		var m: Dictionary = marks[i]
		var nm := String(m.get("name", ""))
		if _host.right_dock_ctrl != null:
			nm = String(_host.right_dock_ctrl.subject_name(m))
		bp.add_item(nm if nm != "" else "%s %d" % [String(m["kind"]), int(m["id"])], ID_LIST_BOOKMARKS + 1 + i)

## A bookmark row was chosen: selects that bookmark's subject (kind and id) in the host. An index outside the saved list
## does nothing.
func _on_bookmark_pick(id: int) -> void:
	var i := id - ID_LIST_BOOKMARKS - 1
	var marks: Array = _host.context_bookmarks
	if i < 0 or i >= marks.size():
		return
	_host.select(String(marks[i]["kind"]), int(marks[i]["id"]))

## `WorldGen.reset_params`.
const RESET_ALL_TIP := "Puts every generation parameter, and File ▸ New world's map width, plates, resolution and aspect, back to the app's own default. It does not regenerate: the settings are read once at the start of a run, so this changes what the next Generate builds and leaves the world on screen alone."
## Tooltip for the reset rows while a generation runs: the engine object belongs to the
## worker thread, so `reset_params` must not be called.
const RESET_BUSY_TIP := "A generation is running. The engine object belongs to the worker thread until it finishes, and a reset landing mid-run could not have affected the world being built anyway."

## `File ▸ Reset one stage` -- the `keys` half of `reset_params(keys)`.
##
## The stage list is `WorldWorkspace.STAGES`, **read and never copied**: that
## table already carries each stage's parameter `groups` and its loose `keys`,
## and a second copy of a ten-stage mapping here is exactly the
## hand-maintained catalogue `command_index.gd`'s header calls "the most
## reliably stale document a project can own". A stage the engine does not
## parameterise resolves to no keys and is drawn disabled carrying that stage's
## own `gap` prose, which is the true reason rather than an invented one.
func _build_reset_stage_menu(p: PopupMenu) -> void:
	_reset_stage_popup = PopupMenu.new()
	_reset_stage_popup.name = "ResetStage"
	_shell.style_popup(_reset_stage_popup)
	for i in WorldWorkspace.STAGES.size():
		var stage: Dictionary = WorldWorkspace.STAGES[i]
		_reset_stage_popup.add_item("%02d %s" % [i + 1, String(stage.get("name", "?"))],
			ID_RESET_STAGE_FIRST + i)
	_reset_stage_popup.id_pressed.connect(_on_reset_stage)
	_reset_stage_popup.about_to_popup.connect(_refresh_reset_stage_menu)
	p.add_child(_reset_stage_popup)
	## `reset_params(keys)`, the binding's second form.
	p.add_submenu_item("Reset one stage", "ResetStage")
	p.set_item_tooltip(p.item_count - 1,
		"The same reset narrowed to just one pipeline stage's own parameters. Stage numbering is WORLD's own 01-10.")
	_refresh_reset_stage_menu()

## Which parameter keys a stage owns: everything in its `groups`, by the
## engine's own `param_info(key).group`, plus the loose `keys` the table lists
## for stages whose controls do not share a group. A listed key the running
## cdylib does not publish is dropped rather than counted -- `reset_params`
## would skip it anyway, and a count that overstates what a click does is the
## same lie as an inert control.
func _stage_param_keys(stage: Dictionary) -> Array:
	var out: Array = []
	var groups: Array = stage.get("groups", [])
	if not groups.is_empty():
		for k in _bridge.param_keys():
			var info: Dictionary = _bridge.param_info(String(k))
			if groups.has(String(info.get("group", ""))):
				out.append(String(k))
	for k in stage.get("keys", []):
		var key := String(k)
		if out.has(key) or _bridge.param_info(key).is_empty():
			continue
		out.append(key)
	return out

## Refreshes File ▸ Reset one stage on popup: every row is disabled while a generation
## runs or no parameter set is available, and a stage that exposes no parameter keys is
## also disabled with that stage's own `gap` prose as the reason. Must not invent a
## reason of its own, and must not touch the engine while a generation owns it.
func _refresh_reset_stage_menu() -> void:
	if _reset_stage_popup == null:
		return
	var busy: bool = _bridge.generating or not _bridge.params_available()
	for i in WorldWorkspace.STAGES.size():
		var idx := _reset_stage_popup.get_item_index(ID_RESET_STAGE_FIRST + i)
		if idx < 0:
			continue
		var stage: Dictionary = WorldWorkspace.STAGES[i]
		var keys := _stage_param_keys(stage)
		_reset_stage_popup.set_item_disabled(idx, busy or keys.is_empty())
		if keys.is_empty():
			_reset_stage_popup.set_item_tooltip(idx,
				"This stage exposes no parameters to reset. " + String(stage.get("gap", "")))
		elif busy:
			_reset_stage_popup.set_item_tooltip(idx, RESET_BUSY_TIP)
		else:
			_reset_stage_popup.set_item_tooltip(idx,
				"Puts this stage's %d parameter%s back to the engine's default. Takes effect on the next Generate." % [
					keys.size(), "" if keys.size() == 1 else "s"])

## Serves File ▸ Reset one stage: resets only that stage's parameter keys (derived from
## `WorldWorkspace.STAGES` by `_stage_param_keys`) through `reset_params(keys)`. It does
## not regenerate; the status line says the change lands on the next Generate. Refuses
## while generating or when the stage has no keys, even if the row was somehow enabled.
func _on_reset_stage(id: int) -> void:
	var i := id - ID_RESET_STAGE_FIRST
	if i < 0 or i >= WorldWorkspace.STAGES.size():
		return
	var stage: Dictionary = WorldWorkspace.STAGES[i]
	var keys := _stage_param_keys(stage)
	if keys.is_empty() or _bridge.generating:
		return
	_bridge.reset_params(keys)
	_host.set_status("hint", "%s: %d parameter%s back to default (next Generate)" % [
		String(stage.get("name", "?")), keys.size(),
		"" if keys.size() == 1 else "s"], "text_dim")

## Why there is nothing to undo -- three genuinely different situations, and
## saying "nothing to undo" for all three would hide the interesting one (a
## generate cleared the stack, which is a deliberate divergence from the
## reference, not a missing feature).
func _undo_empty_reason() -> String:
	if not _bridge.has_world:
		return "Nothing to undo: no world yet."
	return ("Nothing to undo. The stack holds up to 5 snapshots of the height field, pushed by " +
		"Sculpt ▸ Commit to map and by Carve fjords, and is cleared by every Generate " +
		"(a snapshot of the previous world is the wrong content, and at a different " +
		"resolution the wrong length). Cost and depth: Preferences ▸ Memory ▸ Undo history.")

## "N step(s) saved" from an `undo_stats()` dictionary's `depth`. A missing key reads as
## 0 steps, which is true of an empty stack but is also what an absent binding yields,
## so callers must have checked `stats.is_empty()` first where that distinction matters.
func _undo_depth_text(stats: Dictionary) -> String:
	var d := int(stats.get("depth", 0))
	return "%d step%s saved" % [d, "" if d == 1 else "s"]

## Bytes as the coarse MB the reference's own `#undoMem` prints (`toFixed(0)`),
## with a sub-MB floor so a small world does not read as "0 MB".
func _mb(bytes: int) -> String:
	if bytes <= 0:
		return "0 MB"
	if bytes < 1048576:
		return "<1 MB"
	return "%d MB" % int(round(float(bytes) / 1048576.0))

## Dispatcher for Edit's `id_pressed` (also connected on the tablet ☰ overflow and World
## menu for the Undo/Redo/Undo-history rows). Undo goes through `_host.undo_last()`, which
## routes to the look history or the height stack and refreshes the rows itself. Redo goes through
## `_host.redo_last()` the same way, which refreshes the rows itself. Clipboard rows are local; Find on map is
## `has_method`-guarded. Reset parameters re-checks `generating` / `params_available()`
## because the row can be stale.
func _on_edit(id: int) -> void:
	match id:
		ID_UNDO: _host.undo_last()
		ID_UNDO_HISTORY: _host.open_undo_history()
		## Same path the Delete key takes -- see the Edit block's own comment
		## on why this row was a `_todo` claiming deletion was impossible while
		## the key it duplicates already worked.
		ID_DELETE: _host.delete_selection()
		ID_DESELECT: _host.clear_selection()
		ID_CUT: _cut_selection()
		ID_COPY: _copy_selection()
		ID_PASTE: _paste_clipboard()
		ID_SELECT_ALL: _select_all()
		## `_host` is `dcc_shell.gd`, owned by a different pass -- guarded
		## rather than called bare so a build that has not yet grown
		## `open_find_on_map()` still opens every other Edit row cleanly
		## instead of crashing the whole popup's `id_pressed` dispatch.
		ID_FIND_ON_MAP:
			if _host.has_method("open_find_on_map"):
				_host.open_find_on_map()
		## One redo path: `app.gd::redo_last()` (gate, look-vs-height routing, repaint, then
		## `_refresh_undo_ui()`), the same one the toolbar square and Ctrl+Shift+Z run. The
		## second copy that used to live in this file was deleted (OUTSTANDING_WORK.md,
		## `menus._redo_last` duplicate) so the two cannot drift again.
		ID_REDO: _host.redo_last()
		ID_EDIT_RESET_PARAMS: _reset_all_params()

## Reset generation parameters, from whichever menu holds the row (File on the PC, phone and wide tablet since
## IA-3; the short tablet bar's World menu, whose popup dispatches through `_on_edit`). Refuses while a generation
## owns the engine or no parameter table is published, even if the row was somehow enabled. Never regenerates.
func _reset_all_params() -> void:
	if not _bridge.generating and _bridge.params_available():
		_bridge.reset_params()
		## New World's size controls are the dialog's own state, not parameters, so the reset above never reached them:
		## the dialog kept a planet's 40 075 km and 36 plates (6T device pass 2026-12-12, frames `s105`, `s107`).
		var nw: Variant = _host.get("new_world_dialog")
		if nw != null and nw.has_method("reset_size_to_defaults"):
			nw.reset_size_to_defaults()
		_host.set_status("hint",
			"every generation parameter and New world's size back to default (next Generate)", "text_dim")

# -- §2.2's clipboard ---------------------------------------------------------

## **The clipboard is in-process, typed, and lives for the session.** Step two
## of the owner's ruling in `LARGE_ITEM_RULINGS.md` -- *"Selection sets ->
## clipboard -> commands, in that order"* -- and the four commands above are
## step three.
##
## ## Why in-process rather than serialised
##
## The alternative considered was a serialised buffer -- JSON into
## `DisplayServer.clipboard_set`, the way this shell's export paths encode
## entities. It was rejected on four counts, and the decision is recorded here
## because it is a design choice, not a wiring one:
##
##   1. **There is nothing to serialise *into* that the engine would read
##      back.** No entity serialiser exists in `cartalith-godot`; an encoding
##      would be a second representation of a `ManualIcon` and a `MapLabel`,
##      hand-maintained beside `icon_dict()`/`label_dict()`, and the first
##      field either side grew would silently drop on paste.
##   2. **The engine's own dictionaries already ARE a complete
##      representation.** `icon_get()` returns every field of `ManualIcon`
##      (x, y, family, slot, set, scale -- the struct has no seventh) and
##      `label_get()` every field of `MapLabel` that `label_set()` accepts
##      (text, font, color, size, size_mode, arc, angle) plus the x/y that
##      `label_create()` takes. Holding those Dictionaries **is** the buffer.
##   3. **`DisplayServer.clipboard_set` is the user's text clipboard.**
##      Writing entity JSON there destroys whatever they had copied, and
##      nothing can tell our payload from a URL they pasted in.
##   4. Cross-session and cross-instance paste was not asked for.
##
## **The cost, stated rather than discovered:** this clipboard does not
## survive restarting the app, and does not cross to a second Cartalith
## window. If either is ever wanted, the fix is a serialiser in
## `cartalith-godot` with `icon_dict`/`label_dict` as its schema -- not a
## second encoder here.
##
## ## Shape
##
## `{}` means *nothing has been copied*. Otherwise the keys present are the
## entity kinds actually captured -- `"labels"` and/or `"icons"`, each an
## `Array` of that kind's own engine Dictionary. **A kind with nothing in it
## is absent, never an empty Array**: `has()` is the question every reader
## asks, and an empty Array would make "no icons were copied" and "icons were
## copied" the same value at a glance.
##
## ## What it deliberately does not hold
##
##   - **Sculpt stamps.** Measured, not assumed: `sculpt_list_stamps()` reports
##     a stamp's `point_count`, not its points, and no binding adds a stamp to
##     a draft (`sculpt_begin_stroke`/`sculpt_add_point`/`sculpt_end_stroke`
##     build one from a live gesture). A stamp cannot be read out or written
##     back, so Copy in WORLD says exactly that rather than copying a hollow
##     record. `Select all` there does work, because selecting needs neither.
##   - **Settlements.** They have no selection set -- `selection.rs` covers
##     icons, labels and sculpt stamps, and a settlement is a single index on
##     `CivilizationWorkspace` -- and no create-from-record binding.
var _clipboard: Dictionary = {}

## How far a pasted entity lands from the one it was copied from, in grid
## cells. Small enough to stay inside the viewport at any zoom the copy was
## made at, and non-zero because a paste that lands exactly under the original
## is indistinguishable from a paste that did nothing -- and a second Ctrl+V
## would then stack invisibly. Both pasted coordinates are clamped into the
## grid by `_offset_into_grid()`, so this never pushes an entity off the map.
const PASTE_OFFSET_CELLS := 4.0

## The `label_set()` keys a pasted label carries over. `label_create()` already
## takes x/y/text, so this is `label_dict()`'s remainder -- and it is exactly
## `label_set`'s own accepted set minus `text`, which is why a field added to
## one has to be added here too.
const LABEL_PASTE_FIELDS: Array[String] = ["font", "color", "size_mode", "size", "arc", "angle"]

## The active domain, or `""` if `_host` predates `active_domain()` -- the same
## guard `open_find_on_map` above takes, and for the same reason: `_host`
## (`dcc_shell.gd`) belongs to a different pass.
func _active_domain() -> String:
	if _host == null or not _host.has_method("active_domain"):
		return ""
	return String(_host.active_domain())

## Every selected Cartography entity, in the clipboard's own shape. `{}` when
## nothing is selected -- which is what makes Cut and Copy dark rather than
## silently copying nothing.
func _carto_snapshot() -> Dictionary:
	var buf := {}
	if not _bridge.has_world:
		return buf
	var labels: Array = []
	for i in _bridge.label_get_selection():
		var d: Dictionary = _bridge.label_get(int(i))
		if not d.is_empty():
			labels.append(d)
	if not labels.is_empty():
		buf["labels"] = labels
	var icons: Array = []
	for i in _bridge.icon_get_selection():
		var d: Dictionary = _bridge.icon_get(int(i))
		if not d.is_empty():
			icons.append(d)
	if not icons.is_empty():
		buf["icons"] = icons
	return buf

## How many entities a buffer holds, across whichever kinds it carries.
func _clip_count(buf: Dictionary) -> int:
	var n := 0
	for k in buf:
		n += (buf[k] as Array).size()
	return n

## One line naming what a buffer holds, by kind. Used for Cut's and Copy's
## status line and for Paste's own row text.
func _clip_summary(buf: Dictionary) -> String:
	var parts: Array[String] = []
	if buf.has("icons"):
		var n: int = (buf["icons"] as Array).size()
		parts.append("%d icon%s" % [n, "" if n == 1 else "s"])
	if buf.has("labels"):
		var n: int = (buf["labels"] as Array).size()
		parts.append("%d label%s" % [n, "" if n == 1 else "s"])
	return ", ".join(parts) if not parts.is_empty() else "nothing"

## `variant` for `icon_arm()`, from the `family`/`slot` pair `icon_get()`
## returns. `-1` for a family or a slot this numeric API cannot address.
##
## **Read from `CartographyWorkspace.ICON_FAMILIES`, never copied**, exactly as
## `_build_reset_stage_menu()` reads `WorldWorkspace.STAGES`: that table is
## already the engine's frozen slot vocabulary transcribed once, its order is
## load-bearing (`icon_bridge::resolve_variant` indexes a family's list
## positionally, by `variant`), and a second copy here would be the
## hand-maintained catalogue `command_index.gd`'s own header calls the most
## reliably stale document a project can own.
func _icon_variant_of(family_key: String, slot: String) -> int:
	for fam in CartographyWorkspace.ICON_FAMILIES:
		if String(fam["key"]) == family_key:
			return (fam["slots"] as Array).find(slot)
	return -1

## Put the Icon tool's armed brush back after a paste borrowed it.
##
## `icon_place()` places whatever `icon_arm()` last armed, so pasting an icon
## necessarily overwrites the user's own arming. This restores it from the
## `icon_armed()` snapshot taken before the paste, and disarms when there was
## nothing armed -- leaving the paste's last icon armed would be a side effect
## nobody asked for.
func _restore_armed(before: Dictionary) -> void:
	if not (before.has("family") and before.has("slot")):
		_bridge.icon_disarm()
		return
	var variant := _icon_variant_of(String(before["family"]), String(before["slot"]))
	if variant < 0:
		_bridge.icon_disarm()
		return
	_bridge.icon_arm(String(before["family"]), variant,
		float(before["scale"]) if before.has("scale") else 1.0,
		float(before["rotation"]) if before.has("rotation") else 0.0,
		float(before["jitter"]) if before.has("jitter") else 0.0)

## A copied entity's paste position: its own, offset, clamped inside the grid.
##
## The clamp is not belt-and-braces. `place_manual_icon()` returns `None` --
## and `icon_place()` therefore `-1` -- for any coordinate at or past `gw`/`gh`,
## so an icon copied from the right edge would simply fail to paste without it.
func _offset_into_grid(d: Dictionary, g: Vector2i) -> Vector2:
	var x: float = (float(d["x"]) if d.has("x") else 0.0) + PASTE_OFFSET_CELLS
	var y: float = (float(d["y"]) if d.has("y") else 0.0) + PASTE_OFFSET_CELLS
	return Vector2(
		clampf(x, 0.0, maxf(0.0, float(g.x) - 1.0)),
		clampf(y, 0.0, maxf(0.0, float(g.y) - 1.0)))

## Delete `sel` highest index first, so each removal cannot move an index still
## to be deleted. `IconEditor` and `LabelBridge` both hold a `Vec` whose
## `remove()` shifts everything after the hole down by one; ascending deletion
## would skip every second entity.  Returns how many actually went.
func _delete_descending(sel: PackedInt64Array, del: Callable, step_name: String = "") -> int:
	var idx: Array[int] = []
	for i in sel:
		idx.append(int(i))
	idx.sort()
	idx.reverse()
	var n := 0
	## One undo step for the whole batch when named (a cut of three labels is one Ctrl+Z), not one per label.
	if step_name != "" and _bridge != null:
		_bridge.annotation_compound_begin(step_name)
	for i in idx:
		if bool(del.call(i)):
			n += 1
	if step_name != "" and _bridge != null:
		_bridge.annotation_compound_end()
	return n

## The map and the on-canvas handles after entities appeared, vanished or
## changed hands. The handle drop is `DccApp.clear_selection()`'s own reason: a
## resize handle floating over an entity that is gone, or over one the
## selection no longer holds, is the same class of lie as a menu row claiming a
## capability it does not have.
func _repaint_after_entity_change() -> void:
	if _host == null or _host.viewport == null:
		return
	_host.viewport.tool_overlay.set_handles([])
	_host.viewport.refresh_annotations()

## Edit ▸ Copy: snapshots the current label + icon selection into the in-process
## `_clipboard` (see the clipboard section header). An empty selection leaves the
## previous clipboard untouched. Never deletes or modifies anything on the map.
func _copy_selection() -> void:
	## Refused while `generating` (mid-generation sweep, 2026-10-12): the snapshot reads both
	## selections from the engine the worker thread holds (the `bind() failed` panic).
	if _host._engine_busy_for_history("Copy"):
		return
	var buf := _carto_snapshot()
	if buf.is_empty():
		return
	_clipboard = buf
	_host.set_status("pass", "copied %s" % _clip_summary(buf), "text_dim")

## Edit ▸ Cut: copy, then delete the selected labels and icons by index, highest first
## (`_delete_descending`, so earlier deletes cannot shift later indices). The selections are
## re-read rather than derived from the snapshot, which holds records, not indices. An
## empty selection does nothing and must not clear the clipboard.
func _cut_selection() -> void:
	## Refused while `generating` (mid-generation sweep, 2026-10-12): it reads and deletes
	## through the engine the worker thread holds (the `bind() failed` panic).
	if _host._engine_busy_for_history("Cut"):
		return
	var buf := _carto_snapshot()
	if buf.is_empty():
		return
	_clipboard = buf
	## Both selections are read again here rather than derived from `buf`:
	## `buf` holds entity *records*, and what has to be deleted is *indices*.
	_delete_descending(_bridge.label_get_selection(),
		func(i: int) -> bool: return _bridge.label_delete(i), "Cut labels")
	_delete_descending(_bridge.icon_get_selection(),
		func(i: int) -> bool: return _bridge.icon_delete(i), "Cut icons")
	_repaint_after_entity_change()
	_host.set_status("pass", "cut %s" % _clip_summary(buf), "text_dim")

## Edit ▸ Paste: re-creates the clipboard's labels (text plus `LABEL_PASTE_FIELDS`) and
## icons (re-armed per family/variant, then placed) offset into the grid, then selects
## the new entities and repaints. Needs a world; icons whose family/slot cannot be
## resolved, or that have no pack, are counted as refused and reported rather than
## faked. Must set the selection LAST, since `label_create` selects as it goes.
func _paste_clipboard() -> void:
	## Refused while `generating` (mid-generation sweep, 2026-10-12): creating, arming, placing
	## and `_restore_armed`'s `icon_disarm` all reach the engine the worker thread holds (the
	## `bind() failed` panic). The clipboard is kept, so the same paste works after the run.
	if _host._engine_busy_for_history("Paste"):
		return
	if _clipboard.is_empty() or not _bridge.has_world:
		return
	var g := _bridge.grid_size()
	var made_labels := PackedInt64Array()
	var made_icons := PackedInt64Array()
	var refused_no_pack := 0
	var refused_unaddressable := 0

	if _clipboard.has("labels"):
		## One undo step for every pasted label (each is a create and a style set), and one for the icons below.
		_bridge.annotation_compound_begin("Paste labels")
		for d in _clipboard["labels"]:
			var pos := _offset_into_grid(d, g)
			var made: int = _bridge.label_create(pos.x, pos.y,
				String(d["text"]) if d.has("text") else "")
			if made < 0:
				continue
			var fields := {}
			for k in LABEL_PASTE_FIELDS:
				if d.has(k):
					fields[k] = d[k]
			if not fields.is_empty():
				_bridge.label_set(made, fields)
			made_labels.append(made)
		_bridge.annotation_compound_end()

	if _clipboard.has("icons"):
		_bridge.annotation_compound_begin("Paste icons")
		var armed_before: Dictionary = _bridge.icon_armed()
		for d in _clipboard["icons"]:
			var fam := String(d["family"]) if d.has("family") else ""
			var variant := _icon_variant_of(fam, String(d["slot"]) if d.has("slot") else "")
			if variant < 0:
				refused_unaddressable += 1
				continue
			## `arm()` clamps scale to ICON_SCALE_MIN..ICON_SCALE_MAX, which
			## cannot alter a copied value: the only two producers of a
			## `ManualIcon` -- `arm` itself and `icon_bridge/generate.rs` --
			## clamp to that same pair, so no icon can carry a scale outside it.
			if not _bridge.icon_arm(fam, variant,
					float(d["scale"]) if d.has("scale") else 1.0, 0.0, 0.0):
				refused_no_pack += 1
				continue
			var pos := _offset_into_grid(d, g)
			var made: int = _bridge.icon_place(pos.x, pos.y)
			if made >= 0:
				made_icons.append(made)
		_restore_armed(armed_before)
		_bridge.annotation_compound_end()

	## The paste owns the selection afterwards -- the platform convention, and
	## what makes Ctrl+C Ctrl+V Ctrl+V walk down the map instead of piling two
	## copies on one spot. Set last: `label_create()` selects each new label as
	## it goes, so anything set earlier would be overwritten.
	if not made_labels.is_empty():
		_bridge.label_select_set(made_labels)
	if not made_icons.is_empty():
		_bridge.icon_select_set(made_icons)
	_repaint_after_entity_change()

	var made_total := made_labels.size() + made_icons.size()
	if made_total == 0:
		_host.set_status("hint",
			_paste_failure_reason(refused_no_pack, refused_unaddressable), "text_ghost")
		return
	var note := ""
	if refused_no_pack > 0:
		note = " · %d icon%s needed an asset pack" % [
			refused_no_pack, "" if refused_no_pack == 1 else "s"]
	elif refused_unaddressable > 0:
		note = " · %d icon%s in a family this API cannot arm" % [
			refused_unaddressable, "" if refused_unaddressable == 1 else "s"]
	_host.set_status("pass", "pasted %d%s" % [made_total, note], "text_dim")

## Why a paste produced nothing -- three genuinely different situations, and
## one "paste failed" for all three would hide the only actionable one.
func _paste_failure_reason(no_pack: int, unaddressable: int) -> String:
	if no_pack > 0:
		return "nothing pasted: no asset pack loaded, and icon_arm refuses without one (Assets ▸ Import asset pack…)"
	if unaddressable > 0:
		return "nothing pasted: the clipboard's icons are in a family icon_arm cannot address"
	return "nothing pasted"

## `Select all`, scoped to the active layer (§2.2). The dispatch `DccApp.
## clear_selection()` has a shape for, done here as a `match` on the domain
## rather than as a per-workspace `on_select_all()`: both selectable sets are
## one engine call each, and adding a method to three workspace files to reach
## them would put this work in three files this pass does not own.
func _select_all() -> void:
	## Refused while `generating` (mid-generation sweep, 2026-10-12): both selections live in the
	## engine the worker thread holds (the `bind() failed` panic).
	if _host._engine_busy_for_history("Select all"):
		return
	match _active_domain():
		"cartography":
			var icons: int = _bridge.icon_select_all()
			var labels: int = _bridge.label_select_all()
			_repaint_after_entity_change()
			_host.set_status("pass", "selected %d icon%s, %d label%s" % [
				icons, "" if icons == 1 else "s",
				labels, "" if labels == 1 else "s"], "text_dim")
		"world":
			var stamps: int = _bridge.sculpt_select_all_stamps()
			## The stack list is the right dock's, and it reads the engine's
			## selection when it paints -- the same re-announce `app.gd::_redo_last_impl()`
			## does for the history ledger, guarded the same way.
			if _host.right_dock_ctrl != null and _host.right_dock_ctrl.has_method("show_sculpt_stack"):
				_host.right_dock_ctrl.show_sculpt_stack()
			_host.set_status("pass", "selected %d stamp%s" % [
				stamps, "" if stamps == 1 else "s"], "text_dim")

## The four rows' availability, re-asked on every popup because every input to
## it -- the domain, two selection sets, the draft's stamp count, the clipboard
## and whether a pack is loaded -- moves with no signal to subscribe to.
##
## Every disabled state carries the reason it is disabled **now**, never a
## statement that the feature does not exist. That distinction is the honesty
## rule at the top of this file, and it is what these four rows spent months
## getting wrong in the other direction.
func _refresh_clipboard_rows(p: PopupMenu, cut_idx: int, copy_idx: int, paste_idx: int, select_all_idx: int) -> void:
	## Nothing below reads the engine while a generation owns it. `param_set`'s
	## own reason: the worker thread holds the object mutably borrowed, and
	## reaching a `#[func]` anyway is the `Gd<T>::bind() failed, already bound`
	## panic that crosses the gdext boundary.
	if _bridge.generating:
		for i in [cut_idx, copy_idx, paste_idx, select_all_idx]:
			p.set_item_disabled(i, true)
			p.set_item_tooltip(i, CLIP_BUSY_TIP)
		p.set_item_text(paste_idx, "Paste")
		return

	var domain := _active_domain()
	var has_world: bool = _bridge.has_world
	var sel := 0
	if has_world and domain == "cartography":
		sel = _bridge.icon_get_selection().size() + _bridge.label_get_selection().size()

	var can_copy := sel > 0
	var copy_why := ""
	if not has_world:
		copy_why = "No world yet. Generate or open one first."
	elif domain == "cartography":
		copy_why = ("Nothing selected. Click an icon or a label on the map -- Ctrl-click adds "
			+ "to the selection, Shift-click takes the range.")
	elif domain == "world":
		## `sculpt_list_stamps` reports only a stamp's point COUNT, not its
		## points, so a stamp's shape can't be read back out to copy it.
		copy_why = ("The clipboard carries Cartography's icons and labels. Sculpt's own "
			+ "stamps can't go on it -- their shapes can't be read back out to copy, and "
			+ "nothing can add a stamp back to a draft anyway. Select all does work "
			+ "here -- selecting needs neither.")
	else:
		## `selection.rs` covers icons, labels and sculpt stamps, not settlements.
		copy_why = ("The clipboard carries Cartography's icons and labels. Settlements have "
			+ "no way to be selected, and no way to be created back from a copied record.")

	p.set_item_disabled(copy_idx, not can_copy)
	p.set_item_tooltip(copy_idx, COPY_TIP if can_copy else copy_why)
	p.set_item_disabled(cut_idx, not can_copy)
	p.set_item_tooltip(cut_idx, CUT_TIP if can_copy else copy_why)

	var held := _clip_count(_clipboard)
	var can_paste := held > 0 and has_world
	p.set_item_text(paste_idx, "Paste" if held == 0 else "Paste %s" % _clip_summary(_clipboard))
	p.set_item_disabled(paste_idx, not can_paste)
	if can_paste:
		var pack_note := ""
		## The only way to place a pasted icon needs an asset pack loaded.
		if _clipboard.has("icons") and not _bridge.has_asset_pack():
			pack_note = (" The clipboard's icons will be refused: placing an icon "
				+ "needs an asset pack loaded, and none is.")
		p.set_item_tooltip(paste_idx, PASTE_TIP + pack_note)
	elif not has_world:
		p.set_item_tooltip(paste_idx, "No world yet. Generate or open one first.")
	else:
		p.set_item_tooltip(paste_idx, PASTE_EMPTY_TIP)

	var can_select_all := false
	var select_why := ""
	if not has_world:
		select_why = "No world yet. Generate or open one first."
	elif domain == "cartography":
		can_select_all = true
	elif domain == "world":
		can_select_all = _bridge.sculpt_stamp_count() > 0
		select_why = ("The open Sculpt draft has no stamps. Select all is scoped to the active "
			+ "domain, and WORLD's selectable set is that draft's stamp stack.")
	else:
		## `selection.rs` covers icons, labels and sculpt stamps, not settlements.
		select_why = ("Nothing in Civilization holds a selection set. A settlement is "
			+ "a single index on the workspace, not something that can be multi-selected.")
	p.set_item_disabled(select_all_idx, not can_select_all)
	p.set_item_tooltip(select_all_idx,
		(SELECT_ALL_CARTO_TIP if domain == "cartography" else SELECT_ALL_WORLD_TIP)
		if can_select_all else select_why)

## The engine object belongs to the worker thread until a generation finishes,
## and reading a selection out of it mid-run is unsafe (`engine_bridge.gd`
## calls it a bind-already-bound panic).
const CLIP_BUSY_TIP := "A generation is running, so selection can't be read right now."
## Tooltip of `Edit ▸ Cut`.
const CUT_TIP := "Copies the selected icons and labels onto the clipboard and deletes them. The clipboard is in-process: it lasts for this session and does not cross to another window."
## Tooltip of `Edit ▸ Copy`.
const COPY_TIP := "Copies the selected icons and labels onto the clipboard. The clipboard is in-process: it lasts for this session and does not cross to another window."
## Tooltip of `Edit ▸ Paste` when the clipboard holds something.
const PASTE_TIP := "Adds the clipboard's entities back, offset a few cells from where they were copied, and selects what it added."
## Tooltip of `Edit ▸ Paste` while the clipboard is empty.
const PASTE_EMPTY_TIP := "Nothing on the clipboard. Copy or Cut an icon or a label first; the clipboard is in-process and starts empty every time the app opens."
## Tooltip of `Edit ▸ Select all` in the cartography domain.
const SELECT_ALL_CARTO_TIP := "Selects every placed icon and every hand-placed label. Scoped to the active domain -- in WORLD it takes the Sculpt draft's stamps instead."
## Tooltip of `Edit ▸ Select all` in the world (Sculpt) domain.
const SELECT_ALL_WORLD_TIP := "Selects every stamp in the open Sculpt draft. Scoped to the active domain -- in CARTO it takes the icons and labels instead."

# -- §2.3 Assets --------------------------------------------------------------

## The one-line "⧉ Asset library" row, its own function since 2026-09-12 so
## the tablet's ☰ overflow and PC/phone's Assets menu build the identical row
## from one source rather than two calls that could drift out of step.
func _build_asset_library_row(p: PopupMenu) -> void:
	_live(p, "⧉ Asset library", ID_ASSET_LIBRARY, KEY_MASK_SHIFT | KEY_A)

## `full=false` on the tablet omits the two rows the ☰ overflow promotes --
## "⧉ Asset library" and the Landmark types row
## (`TABLET_UI_SPEC.md` §2.1) -- so they exist exactly once on tablet rather
## than twice. `full=true` (the default, PC/phone's only call) is byte-for-
## byte the original single-body function.
func _assets(p: PopupMenu, full: bool = true) -> void:
	## §2.3's own table: "⧉ Asset library (⇧A)" / "⧉ Sprite sheet slicer (▦)"
	## -- ⧉ is the "opens a dedicated window" marker (§2, §12: "the ⧉ window
	## marker in menus"), not the phone app-bar's "panels" glyph (▤) these two
	## items were built with; the literal Unicode "⧉" is already how every
	## window this shell opens marks its own title (`asset_library_window.gd`'s
	## "⧉ ASSET LIBRARY", `data_manager_window.gd`'s "⧉ DATA MANAGER"), so this
	## matches that convention rather than reaching for `DccIcons`, whose own
	## `PATHS` has no path a `PopupMenu` text item could render anyway --
	## every glyph elsewhere in this menu is plain text, never `add_icon_item`.
	##
	## The canvas runs these four as **one unbroken block** -- there is no rule
	## between the slicer and Import image in `DCC shell 1920` (three rows since
	## PC-9 removed Import image: Asset library, slicer, Import asset pack) -- and puts its
	## only two rules after Texture sets and before Apply. The shell had three
	## rules here and `Asset pack ▸` alone at the very foot, below Clear
	## library…, where the canvas has it directly above Icon families.
	if full:
		_build_asset_library_row(p)
	_live(p, "⧉ Sprite sheet slicer", ID_SLICER)   ## no "(▦)": a glyph in a label is not a key hint (menu visual check 2026-12-05); keyed by id, so pins and the index are unmoved
	## PC-9 (`PC_SHELL_PROPOSAL.md` §3.8, finding M2): "Import image…" left
	## this menu. It opened the Asset library under a second name (the same
	## `open_asset_library()` as ⧉ Asset library); the import itself is the
	## library's own "Import image…" chip, into the focused slot.
	## `command_index.gd::EXTRAS` keeps the words findable.
	_live(p, "Import asset pack .zip…", ID_IMPORT_PACK)
	## AP-1 (`ASSET_PACK_TOOLS_PROPOSAL.md` §4, Ruling CQ Q1): the two rows do
	## different things, so each says which in its tooltip.
	p.set_item_tooltip(p.item_count - 1,
		"Loads a pack onto the map and also opens it in the Asset library for editing.")
	_live(p, "Open pack in library…", ID_OPEN_PACK_LIBRARY)
	p.set_item_tooltip(p.item_count - 1,
		"Opens a pack in the Asset library for editing. The map is not changed until Apply to map.")
	## AP-2 (`ASSET_PACK_TOOLS_PROPOSAL.md` §4): a shortcut into the window's
	## own Report, never a second implementation.
	_live(p, "Pack report…", ID_PACK_REPORT)
	p.set_item_tooltip(p.item_count - 1,
		"Opens the Asset library's pack report: what is wrong with the art before you export or apply it. Read-only.")
	## AP-8 (`ASSET_PACK_TOOLS_PROPOSAL.md` §6, Ruling CQ Q10): a folder you
	## already have, read where it is; nothing outside it is read.
	_live(p, "Import folder of art…", ID_IMPORT_FOLDER)
	p.set_item_tooltip(p.item_count - 1,
		"Opens a folder of PNGs in the Asset library: a loose folder, a Wonderdraft asset folder or an unpacked Dungeondraft asset folder. Its licence file, if it has one, is kept with each slot. The map is not changed.")
	## AP-9: a shortcut into the library's own compare card.
	_live(p, "Compare pack with library…", ID_COMPARE_PACK)
	p.set_item_tooltip(p.item_count - 1,
		"Shows slot by slot how a pack .zip differs from the Asset library, then merges it if you choose: keep the library's art, take the pack's, or keep both.")
	p.add_separator()
	_build_asset_pack_submenu(p)

	## §2.3: "Submenu listing the 24 families with filled/capacity counts."
	## `cartalith-assets` ships EIGHT families, not 24 -- verified reading
	## `slots.rs`/`library.rs` directly (`ASSET_LIBRARY_SCOPE.md` §1 already
	## recorded this: "eight families, seven of them closed vocabularies").
	## These two submenus list the real eight, split the way the crate itself
	## splits them (`Family::is_texture()`); each entry is a real scoped-open
	## shortcut into `AssetLibraryWindow`.
	##
	## **Both halves of §2.3's "filled/capacity counts" are drawn now.** The
	## rows used to print capacity alone, on the stated grounds that "no query
	## for it is exposed" -- `as_family_slots()` has always returned a per-slot
	## `filled` flag, and `asset_library_window.gd`'s own rail counts it that
	## way (`_refresh_rail_counts`). That was a gap in this file, not in the
	## engine. Counted on every popup rather than at build time, because an
	## import between two opens changes it.
	_icon_families_popup = PopupMenu.new()
	_icon_families_popup.name = "IconFamilies"
	_shell.style_popup(_icon_families_popup)
	p.add_child(_icon_families_popup)
	p.add_submenu_item("Icon families", "IconFamilies")
	p.set_item_tooltip(p.item_count - 1, AssetLibraryWindow.FAMILIES_NOTE)
	_icon_family_keys.clear()
	for fam in AssetLibraryWindow.FAMILIES:
		if not bool(fam.get("texture", false)):
			_icon_families_popup.add_item(String(fam["title"]), ID_LIST_ICON_FAMILIES + _icon_family_keys.size())
			_icon_family_keys.append(String(fam["key"]))
	_icon_families_popup.about_to_popup.connect(func():
		_refresh_family_counts(_icon_families_popup, _icon_family_keys, ID_LIST_ICON_FAMILIES))
	_icon_families_popup.id_pressed.connect(
		func(i: int): _host.open_asset_library(_icon_family_keys[i - ID_LIST_ICON_FAMILIES]))
	_refresh_family_counts(_icon_families_popup, _icon_family_keys, ID_LIST_ICON_FAMILIES)

	_texture_sets_popup = PopupMenu.new()
	_texture_sets_popup.name = "TextureSets"
	_shell.style_popup(_texture_sets_popup)
	p.add_child(_texture_sets_popup)
	p.add_submenu_item("Texture sets", "TextureSets")
	p.set_item_tooltip(p.item_count - 1, AssetLibraryWindow.FAMILIES_NOTE)
	_texture_family_keys.clear()
	for fam in AssetLibraryWindow.FAMILIES:
		if bool(fam.get("texture", false)):
			_texture_sets_popup.add_item(String(fam["title"]), ID_LIST_TEXTURE_SETS + _texture_family_keys.size())
			_texture_family_keys.append(String(fam["key"]))
	_texture_sets_popup.about_to_popup.connect(func():
		_refresh_family_counts(_texture_sets_popup, _texture_family_keys, ID_LIST_TEXTURE_SETS))
	_texture_sets_popup.id_pressed.connect(
		func(i: int): _host.open_asset_library(_texture_family_keys[i - ID_LIST_TEXTURE_SETS]))
	_refresh_family_counts(_texture_sets_popup, _texture_family_keys, ID_LIST_TEXTURE_SETS)

	if full:
		_build_landmark_types_row(p)

	p.add_separator()
	_live(p, "Apply library to map", ID_APPLY_LIBRARY)
	## §6.3 row 13, and the only `Clear library…` in the shell since 2026-09-05
	## -- the Asset pack expansion's duplicate went with the four bands. The
	## design marks this row `danger:1 → color:var(--block)`; Godot 4's
	## `PopupMenu` has no per-item font colour, so the word carries it, exactly
	## as `_data()`'s route badges carry a column a `PopupMenu` cannot draw.
	##
	## The confirmation is not this row's: `ID_CLEAR_LIBRARY` reaches
	## `asset_library_window.gd::clear_library_now()` -> `_on_clear_library()`,
	## which raises a `DccWidgets.modal_card(..., MODAL_DESTRUCTIVE)` and clears
	## only from that card's `modal_choices()` destructive branch.
	##
	## **Corrected 2026-09-07 (mechanism only; the behaviour claim held).** This
	## and the twin claim in `_build_asset_pack_submenu`'s header both said
	## `ConfirmationDialog` / `confirmed`; `asset_library_window.gd` contains
	## neither string -- `grep -n 'ConfirmationDialog\|confirmed' shell/
	## asset_library_window.gd` returns nothing. It does still confirm before
	## acting, which is what the paragraph was written to assert.
	_live(p, "Clear library…   destructive", ID_CLEAR_LIBRARY)
	p.id_pressed.connect(_on_assets)

## §2.3's "filled/capacity counts", per family, on one of the two family
## submenus. The capacity rule is `asset_library_window.gd`'s own
## (`_refresh_rail_counts`): a custom family's capacity is however many slots
## it currently has, a frozen one's is the count the crate froze -- the two
## differ, and taking `as_family_slots().size()` for both would report a
## custom family as permanently full. `base` is the popup's IA-0 list block (row i has id `base + i`).
func _refresh_family_counts(pm: PopupMenu, keys: Array[String], base: int) -> void:
	for i in keys.size():
		var key: String = keys[i]
		var fam := _family_by_key(key)
		if fam.is_empty():
			continue
		var slots: Array = AssetLibraryWindow.family_slots_of(_bridge, key)   ## Ruling FP: Pins is a set of Custom
		var filled := 0
		for slot in slots:
			if bool((slot as Dictionary).get("filled", false)):
				filled += 1
		var capacity: int = slots.size() if bool(fam.get("custom", false)) 			else (fam["slots"] as Array).size()
		var idx := pm.get_item_index(base + i)
		if idx < 0:
			continue
		pm.set_item_text(idx, "%s   %d/%d" % [String(fam["title"]), filled, capacity])
		pm.set_item_tooltip(idx,
			"%d of %d slots filled. Opens the Asset library scoped to this family." % [
				filled, capacity])

## `AssetLibraryWindow.FAMILIES`' row for `key`, or an empty Dictionary. Reads the
## window's table rather than keeping a copy here, so a family added there needs no edit.
func _family_by_key(key: String) -> Dictionary:
	for fam in AssetLibraryWindow.FAMILIES:
		if String((fam as Dictionary)["key"]) == key:
			return fam
	return {}

# -- CQ-8: where a pinnable check or radio row's on/off state really lives ------------------------
#
# `CUSTOM_QUICK_BAR_SCOPE.md` Q8 / Ruling EH item 3. A chip for a toggle must show its LIVE state, "read from
# the command's own state source, never a mirrored copy". The menu's own check marks are not that source: most
# are refreshed only in an `about_to_popup` handler (which the index must never fire, `command_index.gd`'s
# header), so a chip reading them would show the state of the last time the menu was opened. Each row below
# instead names the store the menu's own refresh reads from. A row NOT listed stays unpinnable, with its reason.

## The getter (`func() -> bool`) for the on/off state of action `id`, or an invalid `Callable` when none is
## registered. Called by `CommandIndex` once per index build and then polled by the chip, so it must be cheap
## and read-only. The ids are this file's own constants, so a renumber cannot desynchronise them.
func state_source(id: int) -> Callable:
	if WIN_REGION_IDS.has(id):
		return func() -> bool: return _host != null and _host.is_region_shown(id)
	match id:
		ID_AUTOSAVE:
			return func() -> bool: return DccSettings.autosave_enabled()
		ID_PREF_THEME_DARK:
			return func() -> bool: return DccSettings.theme_mode() == "dark"
		ID_PREF_THEME_LIGHT:
			return func() -> bool: return DccSettings.theme_mode() == "light"
		ID_PREF_THEME_SYSTEM:
			return func() -> bool: return DccSettings.theme_mode() == "system"
		ID_PREF_POPOUT:
			return func() -> bool: return DccSettings.popout_enabled()
		ID_PREF_EDGE_SLIDERS:
			return func() -> bool: return DccSettings.edge_sliders_enabled()
		ID_WIN_SESSION_MODE:
			return func() -> bool: return _shell != null and _shell.is_session_mode()
		ID_WIN_DIAG_OVERLAY:
			return func() -> bool: return _host != null and _host.resource_overlay != null and _host.resource_overlay.visible
		ID_WIN_VIEW_3D:
			return func() -> bool:
				var vp = _host.viewport if _host != null and "viewport" in _host else null
				return vp != null and vp.is_3d()
	return Callable()

# -- §2.3 Assets ▸ Landmark types… -------------------------------------------
#
# **Ruling EH item 2 (owner, 2026-11-08): the cascade is a window.** `Assets ▸ Landmark types ▸ <family> ▸
# <type>` was the last three-level menu path (finding M7; `5c1d178f` flattened the other four): about 49
# read-only engine-state rows whose per-family ids (0..n) collided in the phone's flattened MENU and the
# searchable index. It is now ONE row, `Landmark types…`, that opens `landmark_types_window.gd` -- a
# browsable list that shows everything the cascade showed (that file's header carries the before/after
# table, and `_lmtypes_probe.gd` proves it row for row against a baseline taken from the cascade).
#
# **There is still no `Run landmark pass` here, and no top-level Landmarks menu.** §2 is explicit that the
# menu bar holds *program* functions and that world generation is a workspace reached through the domain
# rail, "never menu items" (§2.4's Conversion group was removed 2026-08-20 for the structurally identical
# reason). **The window reads state and does not toggle:** a row that armed a type would be a second store
# to keep in sync with CIVIL ▸ Landmarks' slider. `UI_SHELL_DESIGN.md`: *"The dropdown that opens a window is
# a shortcut into it, never a second implementation of it."*
#
# **Assets is the right menu, not Data**: the window's two destination buttons (the `poi` icon family, the
# label style) are Assets business.

## Tooltip of the one row (the old cascade parent's own note, kept).
const LANDMARK_TYPES_NOTE := ("Every landmark family with its armed and placed "
	+ "counts, and every type's cap, result and limiting reason. Read-only: the "
	+ "slider that arms a type lives in CIVIL ▸ Landmarks and only there. "
	+ "Picking any row opens that panel at the family.")

## The window class (`landmark_types_window.gd`); no `class_name`, so no import pass.
const LANDMARK_TYPES_WINDOW := preload("res://shell/landmark_types_window.gd")

## Adds the one `Landmark types…` row (Assets, and ☰ on tablet). Its dispatch is `_on_assets`, on the popup it
## is added to. It carries no family or type name of its own: the window reads the engine.
func _build_landmark_types_row(p: PopupMenu) -> void:
	_live(p, "Landmark types…", ID_LM_TYPES)
	p.set_item_tooltip(p.item_count - 1, LANDMARK_TYPES_NOTE)
	## IA-3 (D-20, P-2): the Marker style submenu that sat here left Assets. It was a second door to the one stored
	## choice (`DccSettings.marker_style()`); CARTO ▸ Style's control is its home, and the command index lists that
	## control as the "Marker style" dock row (IA-2), so a search still finds it.

## Opens (building on first use) the Landmark types window. Also the entry for probes and the phone MENU.
func _open_landmark_types() -> void:
	if _landmark_win == null or not is_instance_valid(_landmark_win):
		_landmark_win = LANDMARK_TYPES_WINDOW.new()
		_host.add_child(_landmark_win)
		_landmark_win.setup(_host, _bridge, {
			"dock": _open_landmark_dock,
			"icons": func() -> void: _host.open_asset_library("poi"),
			"labels": func() -> void: _shell.select_domain_category("cartography", "Labels"),
		})
	_landmark_win.open()

## §9.1 row 20's two halves: the domain-and-category jump exists, and opening the *family group* inside it
## does too -- `civilization_workspace.gd`'s `open_landmark_family()`. `family == ""` opens the category only
## (the hand-placed icons' destination).
##
## The workspace is found by name rather than through `_workspace_panels`, which `DccShell` keeps private and
## exposes no accessor for. `register_workspace()` is what names it, so the name is as stable as the
## registration is.
func _open_landmark_dock(family: String) -> void:
	_shell.select_domain_category("civilization", "Landmarks")
	## MS-4 (Ruling DX Q13): on the phone the CIVIL dock is the left sheet, closed until something opens it, so
	## switching the category alone left the row looking dead (the reason the deleted
	## `phone_menu.gd::_go_civilization()` gave). Deferred past `PhoneMenu._activate()`'s close. This is the phone's
	## door to the landmark caps and spacing that the deleted Civilization screen's "Landmark generation" row was.
	if DccTheme.is_phone():
		_shell.call_deferred("_set_sheet_open", "left", true)
	if family.is_empty():
		return
	var ws := _shell.find_child("CivilizationWorkspace", true, false)
	if ws != null and ws.has_method("open_landmark_family"):
		ws.call("open_landmark_family", family)

## AS-13 / omission O2: the `Assets ▸ Asset pack ▸` submenu
## `DCC_CONTROL_INDEX.md` §2.3.1 describes (24 controls, "19 backed-unwired
## against 1 engine gap") -- most of it real once `asset_bridge.rs`'s
## session exists.
##
## **Flattened once (2026-08-25) and again (2026-09-05).** §2.3.1's four groups
## were first three *nested submenus* (`Edit ▸`, `Batch ▸`, `Build ▸`) hanging
## off a fourth popup; the 2026-08-25 pass made them four labelled bands --
## `ACTIVE PACK`, `EDIT`, `BATCH · 12 SELECTED`, `BUILD` -- in one popup, which
## is what the `DCC shell tablet 2560` artboard draws. Three popups became zero,
## which also removed three places for MN-10's trap (a submenu's `id_pressed`
## does not bubble to its parent in Godot 4) to reappear.
##
## The newest design replaces the bands outright, and the owner ruled for it
## (`LARGE_ITEM_RULINGS.md`, 2026-09-05 item 4: *"the Asset-pack submenu
## flattens from four bands to the newest 9-row expansion"*).
## `design/dcc-environment-2026-08-31/spec/03-menu-bar.md` §6.3a is that
## expansion, and it is exactly nine rows: one head, five reads, three items.
##
##     head ACTIVE PACK · read NAME · read AUTHOR · read LICENSE
##     read SCHEMA · read FILLED
##     item Pack metadata… · item Validate pack · item Export pack .zip… ⌘⇧P
##
## ## Where the fifteen dropped rows went, one by one
##
## Fifteen item rows leave (seven `EDIT`, five `BATCH`, two of `BUILD`'s four,
## and the foot); `Validate pack`, `Export pack .zip…` and `Pack metadata…`
## stay, and the two old readouts become five. Nothing here is deleted
## capability; §6.3's own parent menu already carries every destination, which
## is the whole reason the expansion can be this short. Checked against
## `_assets()` above rather than assumed:
##
## | dropped band row | where it lives now |
## |---|---|
## | `Open library workspace ▤` | §6.3 row 1, `⧉ Asset library` (⇧A) |
## | `Sprite sheet slicer…` | §6.3 row 2, `⧉ Sprite sheet slicer (▦)` |
## | `Import image into slot…` | §6.3 row 4, `Import image…` |
## | `Import pack .zip…` | §6.3 row 5, `Import asset pack .zip…` |
## | `Apply to map` | §6.3 row 12, `Apply library to map` |
## | `Clear library…   destructive` | §6.3 row 13, `Clear library…` -- see below |
## | `Add variant to slot`, `Replace · delete slot art`, `Slot transform`, `Preview background`, and BATCH's `Tag…` / `Collect into set…` / `Rename…` / `Duplicate` / `Delete` | all nine opened the Asset library window, which row 1 does -- eight carried `ID_ASSET_LIBRARY` and `Add variant to slot` carried `ID_IMPORT_IMAGE`, which `_on_assets` sends to the same `open_asset_library()`. They were nine shortcuts into one window, not nine commands, and their own tooltips said so |
##
## ## `Clear library…` — the consequence the owner raised, and where it went
##
## The ruling names it in terms: *"the flat shape has nowhere for `Clear
## library… destructive` … do not silently drop it — find it a home and say
## where, because losing a destructive action to a layout change is a capability
## loss wearing conformance clothes."*
##
## **It needed no new home: it already had the design's own.** §6.3 row 13 is
## `Clear library…` with `danger:1 → color:var(--block)`, and `_assets()` has
## built that row since the menu existed -- so the band's copy at this popup's
## foot was the *second* of two, not the only one. What this pass does is drop
## the duplicate and move the word `destructive` onto the surviving row, which
## is the only way a `PopupMenu` can render `danger:1` (Godot 4 has no per-item
## font colour; the badge-in-the-label shape is the one `_data()`'s route rows
## already use for the same reason). It still confirms before acting --
## `ID_CLEAR_LIBRARY` reaches `asset_library_window.gd::_on_clear_library()`,
## which raises a `DccWidgets.modal_card(..., MODAL_DESTRUCTIVE)` and clears
## only from that card's `modal_choices()` destructive branch. (Said
## `ConfirmationDialog` / `confirmed` until 2026-09-07; that file contains
## neither string. The behaviour claim -- it confirms -- was correct.)
##
## ## What this costs the command index, and the decision that closes it
##
## `command_index.gd` walks the live `MenuBar`, so the nine library-window
## shortcuts stop being searchable by their own words -- searching `Rename` or
## `Collect into set` will find the parameter table and the other menus, not
## these.
##
## **Re-derived 2026-09-05 against the live index, not the paragraph above**
## (`_apcmdcheck_probe.gd`, title match only -- `search()` also matches
## blurb/group, which is exactly what produced a false positive in the
## verifier's own first pass on the same batch's Refine-detail move, off two
## atlas rows whose tooltips happen to mention "Refine detail"
## (`_idxfind_probe.gd`'s own header)). Of the fifteen dropped item rows,
## **eleven measure a literal zero title matches** for their own words today.
## Of the other four,
## two are genuine survivors under the unchanged title (`Sprite sheet slicer`,
## `Clear library`) and two are false rescues that look like matches and are
## not: `Tag` only "hits" because the substring sits inside the unrelated
## landmark row `Portage` (`not buildable`), and `Delete` hits the real, live
## `Edit ▸ Delete` -- which reaches `app.gd::delete_selection()` ->
## per-workspace `on_delete_key()` and never touches `asset_library_window`, so
## pressing it does nothing for a library selection. A searcher typing either
## word is not rescued; they are misdirected.
##
## **No `EXTRAS` row for any of the fifteen, decided per command rather than as
## a blanket call.** Six are pure navigation and already indexed under their
## surviving §6.3 title one entry point up (`Open library workspace` ->
## `⧉ Asset library`, `Import image into slot` -> `Import image…`, `Sprite
## sheet slicer`, `Import pack .zip` -> `Import asset pack .zip…`, `Apply to
## map` -> `Apply library to map`, `Clear library`) -- a rename, not a loss;
## "library"/"import"/"pack"/"apply"/"clear" all still resolve there. The other
## nine (`Add variant to slot`, `Replace · delete slot art`, `Slot transform`,
## `Preview background`, `Tag…`, `Collect into set…`, `Rename…`, `Duplicate`,
## `Delete`) never had independent capability -- every one called straight
## into `open_asset_library()` -- and checked at the window's own build rather
## than assumed still true: `asset_library_window.gd::_build_slot_grid()`'s
## batch-verb row draws `Tag…` / `Collect…` / `Rename…` / `Duplicate` / `Delete`
## the instant any slot is selected, and `_build_inspector()`'s own
## `Scale`/`Fit`/`Reset`/`Replace`/`+Variant`/`bg`/tags row draws the rest the
## instant one slot is focused. Every one of the nine is a labelled control one
## click past a window this index already finds under `⧉ Asset library` -- an
## `EXTRAS` pointer for each would only ever open that same window, recreating
## inside this table the nine-shortcuts-to-one-window shape the owner's ruling
## flattened out of the menu.
##
## **The gap this paragraph named is closed.** It ended *"The honest remaining
## gap is the window's own search, still unbuilt"* -- written 2026-09-05, false
## by 2026-09-06 and corrected here 2026-09-07. `asset_library_window.gd` has a
## live search well in **both** compositions (`SEARCH_PLACEHOLDER`, wired at
## `_build_window_bar()`'s phone and pointer branches into `_search_text` ->
## `_refresh_grid()`), and `_slot_matches()` reads name, id, grid code, set and
## tag. So the nine dropped rows' words are one window away and then findable
## inside it, which is what the decision above assumed and could not yet cite.
func _build_asset_pack_submenu(p: PopupMenu) -> void:
	_asset_pack_popup = PopupMenu.new()
	_asset_pack_popup.name = "AssetPack"
	_shell.style_popup(_asset_pack_popup)
	p.add_child(_asset_pack_popup)
	p.add_submenu_item("Asset pack", "AssetPack")

	var ap := _asset_pack_popup
	## Row 1 of §6.3a: the head. `add_separator(text)` is this file's only band
	## head, and it is what the four retired bands used too.
	ap.add_separator("ACTIVE PACK")

	## Rows 2-6: the five reads, in §6.3a's order. Every one is rewritten by
	## `_refresh_asset_pack_stats()` on `about_to_popup` (the same pattern
	## `_quality_popup`'s live-check row and `_refresh_recent_worlds()` use), so
	## the text below is the placeholder for exactly one frame.
	##
	## `_readout`, not `add_item` + `set_item_disabled`: the marker is what stops
	## `command_index.gd` filing five live values as five unavailable *commands*
	## -- see `_readout()`'s own header.
	##
	## The design draws label and value as two columns. A `PopupMenu`'s only
	## right column is the accelerator, which renders a real keystroke or
	## nothing, so the value is appended to the label -- the same compromise
	## `_data()`'s route badges make, and for the same reason.
	_ap_read_idx.clear()
	for r in [
		["NAME", "The pack's own name, as Export pack .zip will write it into pack.json. Pack metadata… edits it."],
		["AUTHOR", "Written into pack.json on export. Pack metadata… edits it."],
		["LICENSE", "Written into pack.json on export. Pack metadata… edits it."],
		## `2 · STORED zip` is the canvas's own value, verbatim. The longer
		## "(frozen timestamps, byte-reproducible)" gloss this used to carry
		## made the popup 512 px wide against the canvas's 306 -- a `PopupMenu`
		## sizes itself to its widest item, and that one row set the width of
		## the whole panel. The gloss is on the tooltip.
		["SCHEMA", "Frozen timestamps, byte-reproducible: the same library exports to the same bytes. Schema and packaging are the exporter's, not the pack's, and are not editable."],
		## §6.3a draws `FILLED` as `148 of 212 · 26 MB`. The slot halves are
		## real and counted below; **the byte size is not, and is therefore not
		## drawn** -- nothing in `asset_bridge.rs` reports the library's size in
		## memory or on disk, and the only byte figure that exists is whatever
		## `Export pack .zip…` happens to write. Dashing an invented megabyte
		## count here would be the "no value as a plausible value" shape this
		## project keeps having to undo.
		["FILLED", "Filled slots out of capacity, counted across all nine families the same way the Asset library's own rail counts them, plus the item total (a slot can hold several variants). The pack's size in bytes is not shown: nothing reports it until Export pack .zip writes the archive."],
	]:
		_ap_read_idx.append(_readout(ap, "%s   — loading —" % String(r[0]), String(r[1])))

	## Rows 7-9: the three items. None of them needs a focused slot or a
	## multi-selection, which is exactly why these three survived the flatten
	## and the nine window shortcuts did not -- all three call straight into the
	## engine through `_on_assets`.
	ap.add_item("Pack metadata…", ID_AP_PACK_META)
	## `as_set_pack_info()`.
	ap.set_item_tooltip(ap.item_count - 1,
		"A modal editing name / author / license. The change is saved immediately; the three values above are the same record, read back.")
	ap.add_item("Validate pack", ID_AP_VALIDATE)
	ap.set_item_tooltip(ap.item_count - 1,
		"Runs AssetValidator over the live library and reports its warnings. Reads only -- it changes nothing and writes nothing.")
	## The canvas draws `⌘⇧P` in the popup's own *accelerator column*, right
	## of the label — not inside the label. Baking it into the text put the
	## shortcut on the row twice, `Export pack .zip… ⌘⇧P    Ctrl+Shift+P`, one
	## of them naming a modifier key that exists on neither platform this port
	## ships on. `set_item_accelerator` alone renders exactly the canvas's
	## layout, in the notation the machine actually has.
	ap.add_item("Export pack .zip…", ID_AP_EXPORT)
	_bind_accelerator(ap, ap.item_count - 1, ID_AP_EXPORT, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_P)

	## `GUI_GAP_REGISTER.md` **MN-10**. The three child popups this used to
	## build each connected their own `id_pressed` and this one never did, so
	## `Pack metadata…` -- the one live row the parent owned -- was enabled,
	## carried an id, had a written handler branch, and could not reach it.
	## With the children gone there is one connection and one place to lose.
	ap.id_pressed.connect(_on_assets)
	ap.about_to_popup.connect(_refresh_asset_pack_stats)

## The five `ACTIVE PACK` reads, rewritten from the live session on every open.
##
## An unset name / author / license is dashed rather than given a plausible
## substitute: `as_pack_info()` returns `""` for all three on a fresh library,
## and `(unnamed)` reads like a value the pack actually carries. The reason
## lives on the row's tooltip, which `_build_asset_pack_submenu()` set once and
## this never overwrites.
func _refresh_asset_pack_stats() -> void:
	if _ap_read_idx.size() != 5:
		return
	var info: Dictionary = _bridge.as_pack_info()
	var total := int(info.get("total_items", 0))
	var slots := _pack_slot_totals()
	var vals := [
		_dashed(String(info.get("name", ""))),
		_dashed(String(info.get("author", ""))),
		_dashed(String(info.get("license", ""))),
		"2 · STORED zip",
		"%d of %d slots · %d item%s" % [int(slots["filled"]), int(slots["capacity"]),
			total, "" if total == 1 else "s"],
	]
	var labels := ["NAME", "AUTHOR", "LICENSE", "SCHEMA", "FILLED"]
	for i in 5:
		_asset_pack_popup.set_item_text(_ap_read_idx[i],
			"%s   %s" % [labels[i], vals[i]])

## An em dash for a string the session has not been given, so the row cannot be
## read as reporting a value.
static func _dashed(s: String) -> String:
	return s if s != "" else "—"

## Filled slots and capacity across every family, by the Asset library's own
## rule (`_refresh_family_counts()` above, and `asset_library_window.gd`'s
## `_refresh_rail_counts`): a **custom** family's capacity is however many slots
## it currently has, a **frozen** one's is the count the crate froze. Taking
## `as_family_slots().size()` for both would report every custom family as
## permanently full.
func _pack_slot_totals() -> Dictionary:
	var filled := 0
	var capacity := 0
	for fam in AssetLibraryWindow.FAMILIES:
		var f: Dictionary = fam
		var slots: Array = _bridge.as_family_slots(String(f["key"]))
		for slot in slots:
			if bool((slot as Dictionary).get("filled", false)):
				filled += 1
		capacity += slots.size() if bool(f.get("custom", false)) \
			else (f["slots"] as Array).size()
	return {"filled": filled, "capacity": capacity}

## §2.3.1: "Pack metadata… — modal editing name / author / license."
##
## **This row was the file's own honesty rule broken from the other side.** It
## was enabled, carried an id, had a handler branch -- and the branch called
## `open_asset_library()`, so the one item §2.3.1 describes as a modal opened a
## window that edits something else. The write binding it needed
## (`as_set_pack_info`) had been on the bridge the whole time; nothing called
## it. Three fields, and the modal the spec asks for.
##
## **The cited precedent was wrong, and correcting it names a real gap
## (2026-09-07).** This said the row uses "the same `ConfirmationDialog`-with-
## a-body shape `asset_library_window.gd`'s `_prompt_text()` uses for its batch
## prompts". `_prompt_text()` uses **`DccWidgets.modal_card(..., MODAL_CONFIRM,
## 360)` + `modal_prose` + a `well()`-styled `LineEdit` + `modal_choices`** --
## the shell's own card. `asset_library_window.gd` contains no
## `ConfirmationDialog` at all. The body below is still a stock
## `ConfirmationDialog` with `popup_centered()`, so this is the one row in
## `Assets` that raises OS-styled modal chrome while the sibling row above it
## (`Validate pack`) and the destructive row below (`Clear library…`) both use
## `modal_card`. Left as-is deliberately: converting it changes what a user
## sees, which is an owner call, not an audit's. Reported, not edited.
func _open_pack_metadata() -> void:
	var info: Dictionary = _bridge.as_pack_info()
	var d := ConfirmationDialog.new()
	d.title = "Pack metadata"
	d.min_size = Vector2i(380, 0)
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 8)
	var fields: Array[LineEdit] = []
	for spec in [["Name", "name"], ["Author", "author"], ["License", "license"]]:
		body.add_child(DccTheme.label(String(spec[0]), "text_dim", DccTheme.FS_SMALL))
		var le := LineEdit.new()
		le.text = String(info.get(String(spec[1]), ""))
		le.select_all_on_focus = true
		DccWidgets.well(le)
		body.add_child(le)
		fields.append(le)
	## The one thing the three fields do NOT cover, said rather than implied:
	## schema and the STORED-zip packaging are the exporter's, not the pack's.
	DccWidgets.note(body,
		"Written into pack.json on the next Export pack .zip. Schema and packaging are the exporter's and are not editable here.")
	d.add_child(body)
	_phone_title(d, body)
	d.ok_button_text = "Save"
	d.confirmed.connect(func():
		var ok := _bridge.as_set_pack_info(
			fields[0].text.strip_edges(), fields[1].text.strip_edges(),
			fields[2].text.strip_edges())
		_host.set_status("hint",
			"pack metadata updated" if ok else "pack info cannot be saved in this version of Cartalith",
			"accent" if ok else "text_dim")
		_refresh_asset_pack_stats()
		d.queue_free())
	d.canceled.connect(func(): d.queue_free())
	if _host.is_phone():
		DccWidgets.phone_window(d, _host)
	_host.add_child(d)
	## Call two of the phone protocol, missing from all four dialogs in this
	## file. They had one (`phone_window`) and three (`phone_present`), which
	## is why they read as converted; without the fit nothing walks the built
	## tree to raise controls under the 44 dp floor.
	##
	## After `add_child`, never before: `phone_fit()` measures a tree that is
	## in the scene, and the same three lines appear at the other three sites.
	if _host.is_phone():
		_host.phone_fit(d, 1.0)
	if not DccWidgets.phone_present(d, _host):
		d.popup_centered()
	fields[0].grab_focus.call_deferred()

## Dispatcher for the Assets menu's `id_pressed`: pack import, the library / slicer
## windows, and the library-window actions (apply, clear, validate, export pack, pack
## metadata). The `asset_library_window` actions are called unguarded, so that window must
## exist by the time its rows are enabled.
func _on_assets(id: int) -> void:
	match id:
		ID_IMPORT_PACK: _host.open_asset_pack_picker()
		ID_OPEN_PACK_LIBRARY: _host.open_pack_in_library_picker()
		ID_PACK_REPORT: _host.asset_library_window.report_now()
		ID_IMPORT_FOLDER: _host.open_asset_folder_picker()
		ID_COMPARE_PACK: _host.open_pack_compare_picker()
		ID_ASSET_LIBRARY: _host.open_asset_library()
		ID_LM_TYPES: _open_landmark_types()
		ID_SLICER: _host.open_asset_library("", true)
		ID_APPLY_LIBRARY: _host.asset_library_window.apply_to_map_now()
		ID_CLEAR_LIBRARY: _host.asset_library_window.clear_library_now()
		ID_AP_VALIDATE: _host.asset_library_window.validate_now()
		ID_AP_EXPORT: _host.asset_library_window.export_pack_now()
		ID_AP_PACK_META: _open_pack_metadata()

# -- §2.4 Data, titled World since SM-1 (Ruling CK) ---------------------------
#
# §2.4: the dropdown mirrors the Data manager window's four groups and is a
# shortcut into it, never a second implementation. The window (`§9`,
# `data_manager_window.gd`) now exists -- each group item below opens it
# scoped to that group's first route. Most routes inside are still disclosed
# gaps (see that file's own header comment for the full breakdown); what
# changed here is that the item now opens a real window that is honest about
# which of its own routes work, rather than being disabled at the menu level.

## **Journey planner left this menu on 2026-09-05** (owner ruling,
## `LARGE_ITEM_RULINGS.md` 2026-09-05 item 4: *"Journey planner becomes a CIVIL
## rail node (v3/RP) rather than a Data menu row"*). §2.4's own 2026-08-19
## addition put it here, above the five Data manager groups, because it arms the
## INFRA JOURNEY tool takeover rather than opening a window -- and that is
## exactly the property the newest design acts on: it is the one item in the bar
## that changes the *viewport*, so it belongs on the navigation surface, not in a
## file-and-data dropdown. `03-menu-bar.md` §6.4 draws Data as five heads with no
## planner row; `00-REPLACEMENT-PLAN.md` §1.1 lists `Journey planner` as CIVIL
## node `planner`, which `DccShell.RAIL_NODES` has carried since stage 2.
##
## What moved with it, row by row, so nothing is assumed:
##   - the **accelerator ⇧J** moved to `app.gd::_unhandled_key_input()` (a rail node has
##     no accelerator column) and came back as the accelerator of Story ▸ Journey
##     planner (D-5, Ruling IK), so it is rebindable again; `app.gd` answers it on the phone only.
##   - the **command index** entry went with the row: `command_index.gd` walks
##     the live `MenuBar` and knows nothing about the rail, so `EXTRAS` needs a
##     `Journey planner` row. Also reported rather than installed.
##   - the **phone** keeps both of its routes -- the PLAN tab
##     (`dcc_shell.gd::PHONE_TABS`) and the floating rail -- and loses only the
##     re-presented Data popup row, which is what the design intends.
##   - **`right_dock.gd`'s `Plan a journey` / `Logistics` and
##     `infrastructure_workspace.gd`'s `Open Journey Planner`** all call
##     `app.open_journey_planner()` and are untouched.
##
## Travel library (⇧L, `TRAVEL_LIBRARY_SPEC.md`) stayed then: it opens its own
## window, which is what every other row in this menu does. SM-1 put it at the
## end of the RECORDS band; SM-2 (2026-10-18) moved it to Story ▸ JOURNEYS (§3.3).
## **Conversion is deliberately absent** (owner decision, 2026-08-20). The
## row used to read "Conversion ▸ Coordinate systems · Formats" and open the
## Data manager on a three-route group of disclosed gaps. `GUI_GAP_REGISTER
## .md` §7.4's research found that no serious GIS or mapping application
## carries a top-level Conversion route -- reprojection and format handling
## belong to import/export, where the file is actually being read or
## written -- so the group was removed outright rather than left as three
## permanently-empty rows promising a shape the product will not take. See
## `DCC_SHELL_SPEC.md` §2.4's correction note.
## **Rebuilt against the canvas 2026-08-25.** `DCC shell tablet 2560` is the one
## artboard that draws this menu open, and it draws it as four *labelled bands*
## carrying **fourteen indented rows** -- `Maps`, `Heightmaps · PNG · TIFF`,
## `GIS / GeoJSON`, `World Data · .zip · fields`, `Assets · → Assets`, and so on
## down through Export, Sources and Validation. The shell had collapsed each
## band into a single `Import ▸ Maps · Heightmaps · GIS · World data` row that
## opened the group's *first* route, so four of the canvas's fourteen
## destinations were reachable from the menu and ten were not.
##
## The rows are generated from `DataManagerWindow.ROUTES` rather than retyped:
## that table already carries a label and a badge for every route, and a second
## copy here is a second thing to keep in step.
##
## **This said "the canvas's own label and badge for every route" until
## 2026-09-07, and that overstated it.** Measured against the Data menu as
## `DCC shell tablet 2560` draws it: five badges are the canvas's or a
## deliberate truncation of it (`→ Assets` verbatim; `PNG · TIFF` -> `PNG`,
## `.zip · fields` -> `.zip`, `image · tiles` -> `tiles`, `pack .zip` ->
## `.zip`); two are dropped on purpose and say why in their `reason`
## (Connected Sources' `vault · 412`, Check Data's `8 warnings`, both mockup
## counts this build cannot produce); and **two are this port's own** --
## `.geojson` on Export ▸ GIS and `map + atlas` on Export ▸ World Data, neither
## of which appears in `Cartalith DCC Shell.dc.html`, `Cartalith Menu Structure
## v2.dc.html` or `v3.dc.html` (`grep -c` = 0 in all three, 2026-09-07). The
## labels themselves *are* the canvas's, all fifteen -- **`DCC shell tablet
## 2560`'s. The canvas that governs this shell draws a different menu.**
##
## Measured 2026-09-07 against `cartalith-dcc-parts.js`, the method body behind
## `design/mcp-2026-09-07/Cartalith DCC Environment.dc.html` (the owner's PC
## canvas, imported live from the project the same day). Its `id==='data'` arm
## builds, in order: IMPORT `Maps · heightmaps (PNG · TIFF)` / `GIS / GeoJSON` /
## `World data (.zip · fields)`; EXPORT `Maps (image · tiles)` / `GIS / GeoJSON`
## / `World data` / `Assets (pack .zip)`; SOURCES `External sources` /
## `Source registry`; CONVERSION `Coordinate systems (EPSG)` /
## `Format conversion`; VALIDATION `Check data · 3 warnings` /
## `Repair / normalize`. Against `DataManagerWindow.ROUTES`:
##
##   - **Case.** Every multi-word label here is Title Case (`World Data`,
##     `External Sources`, `Source Registry`, `Check Data`,
##     `Repair / Normalize`); the governing canvas is sentence case throughout.
##   - **Three rows this shell has and that canvas does not**: Import > Assets,
##     Sources > Connected Sources, Validation > Definitions.
##   - **One row it merges**: `Maps · heightmaps (PNG · TIFF)` is one
##     destination there and two here (`Maps`, `Heightmaps`).
##   - CONVERSION's absence here is **correct and already ruled** -- owner,
##     2026-08-20, the paragraph above. The canvas is the stale party on that
##     one, which is worth stating precisely because everything else in this
##     list runs the other way.
##
## **Not changed here.** The case is a one-line-per-row edit and safe; the three
## extra rows and the merge are not -- each is a live destination
## `open_data_manager_route()` reaches, so "conform to the canvas" means
## deleting reachable capability, which needs an owner ruling and an inventory,
## not a rename pass. Doing only the halves that are safe would leave this menu
## conforming in typography and not in content, which is a worse state to audit
## than the honest one. Recorded so the next reader does not re-measure it, and
## so this paragraph stops claiming a conformance it does not have.
##
## One thing the canvas has that a `PopupMenu` cannot draw: its badge is a
## right-aligned second column in `13px 'IBM Plex Mono';color:#6f7478`. Godot's
## only right column is the accelerator, which renders a real keystroke or
## nothing, so the badge is appended to the label instead. Content matches;
## the two-column alignment does not, and inventing a custom-drawn item to get
## it would be a new widget for one menu.
##
## **SM-1, 2026-10-18 (`STORY_MENUS_PROPOSAL.md` §3.2, Ruling CK): this menu is
## `World`, regrouped into two labelled bands.** RECORDS holds what a
## worldbuilder keeps track of (factions, places, notes, the timeline); TECHNICAL
## holds the data plumbing (tables, the Data manager's four route bands). The
## route bands moved from flat labelled bands into submenus (Import ▸, Export ▸,
## Sources & validation ▸) with the same rows, ids and destinations, built in
## `GROUP_ORDER` so `ID_DATA_ROUTE_FIRST + i` still names route i. Inventory of
## the old Data menu, row by row (`MISTAKES.md` "Delete a surface"): Data
## manager, World data tables, Factions, Travel library, the 15 route rows,
## Export map image, Markdown vault and Browse & edit a note -- every one is
## still in this popup or one of its three submenus; none was dropped (Travel
## library has since moved on to Story, SM-2). Two rows
## are new over built targets (Places…, Timeline), and Places without notes…
## (drawn disabled until SM-5, 2026-10-18) opens the vault panel's view of it.
##
## **PC-9, `PC_SHELL_PROPOSAL.md` §3.8.** Two rows changed and none left. Factions… gained
## Ctrl+Shift+F and opens on the current faction once the host can name one (`_open_factions()`,
## finding W6). Markdown vault… gained Ctrl+Shift+V (`_build_vault_rows()`, finding M8). The Timeline
## row is a signpost to Story ▸ Timeline (finding M3: two rows, one action), the mockup's wording.
##
## **Ruling DY (owner, 2026-11-01): this menu is titled `Records` on every bar** (`build()`), which
## reopens Ruling CK Q3 ("World"): the audit behind `PC_SHELL_PROPOSAL.md` PQ6 found that name collided
## with the WORLD domain, which means terrain. Its rows did not change. Generate world is not one of them:
## it is File ▸ Generate world (`_build_generate_world_row()`) on the PC, the phone and the wide tablet, and
## World ▸ Generate world on the tablet's short bar, whose World menu is `_world()` alone. The short bar
## no longer merges this popup into World (`_tablet_world()`, Ruling CK Q2, retired by the same ruling).
func _data(p: PopupMenu) -> void:
	## The canvas's own head row: `⧉ DATA MANAGER`, the window this whole menu
	## is a shortcut into. It had no row at all here -- the four group rows were
	## the only way in.
	_live(p, "⧉ Data manager", ID_DATA_MANAGER)

	p.add_separator("RECORDS")
	## FH-1: the Factions hub is a window over world data (a faction's identity,
	## land, settlements, economy and military). The phone twin needs no row of
	## its own -- `phone_menu.gd::_fill_data (deleted by MS-4)` draws this popup through
	## `_rest_of`, so the row appears there by being here.
	##
	## **Ctrl+Shift+F since PC-9** (`PC_SHELL_PROPOSAL.md` §3.8 and §3.9, finding
	## M8; PQ8 asks the owner for the whole key set). This said "No accelerator: a
	## shortcut is a new binding the owner has not asked for"; the proposal asks
	## for it now. Free: no row in this file binds it, and nothing else in the
	## project matches a modified F (the Freehand tool's bare F is an exact-match
	## `Shortcut`; `check_symbols.sh`, keys section). Where the window opens is
	## `_open_factions()`'s decision, and the tooltip follows the same test.
	_live(p, "Factions…", ID_FACTIONS, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_F)
	p.set_item_tooltip(p.item_count - 1,
		FACTIONS_CURRENT_TIP if _host_has("current_faction") else FACTIONS_TIP)
	## SM-1: a new row over a built target -- the CIVIL dock's Settlements
	## category (`civilization_workspace.gd`, `DccWidgets.category(self,
	## "Settlements", ...)`), which `RAIL_NODES` lists under CIVIL's `owns`.
	_live(p, "Places…", ID_PLACES)
	p.set_item_tooltip(p.item_count - 1,
		"Opens the CIVIL dock's Settlements category: the place list, its "
		+ "filters and each place's editor.")
	_build_vault_rows(p)
	## SM-5: the vault panel's Places without notes section
	## (`vault_window.gd::open_places_without_notes`). Story ▸ NOTES carried the
	## same row until PC-9 made it a signpost to this one (finding M3), so this
	## is the row, and the id the command index and a pin resolve to.
	_live(p, "Places without notes…", ID_PLACES_WITHOUT_NOTES)
	p.set_item_tooltip(p.item_count - 1, PLACES_WITHOUT_NOTES_TIP)
	## PC-9 (finding M3) made SM-1's Timeline row here a signpost to Story ▸ TIME ▸ Timeline; IA-3 removed the
	## signpost (the proposal's "Records signposts" drop). `ID_WORLD_TIMELINE` is retired, never reissued.
	## IA-3: World data tables… and Name styles… are records, so they close the RECORDS band; the TECHNICAL
	## band became TOWN LAYOUTS below.
	_live(p, "World data tables…", ID_WORLD_DATA)
	## Ruling FZ: the owner called it `Data > Name styles…`; the Data menu is Records since Ruling DY.
	_live(p, "Name styles…", ID_NAME_STYLES)
	p.set_item_tooltip(p.item_count - 1, "Import a CSV name style, preview it per section, give it to the world or a faction, and Rename all with it. Hand-given names are never touched.")
	## Ruling JK (`LABEL_MANAGER_SCOPE.md` Q1 at its default): the list of the world's names sits with its other records.
	_live(p, "Label manager…", ID_LABEL_MANAGER)
	p.set_item_tooltip(p.item_count - 1, "Every label on the map in one list, by type or faction: find, locate, edit, hide, reset or delete hand-placed ones. Each change is one undo step.")
	## IA-3 (P-3, P-4): the two rule windows that had one door each get a menu home. Each row runs the very call
	## its other door makes: `app.open_settlement_types()` (the CIVIL ▸ Factions button) and the Generation rules
	## window's `open()` (the place editor's link).
	p.add_separator("RULES")
	_live(p, "Settlement types…", ID_SETTLEMENT_TYPES)
	p.set_item_tooltip(p.item_count - 1, "Opens the Settlement types library, the same window the CIVIL ▸ Factions dock's Settlement types… button opens.")
	_live(p, "Generation rules…", ID_GENERATION_RULES)
	p.set_item_tooltip(p.item_count - 1, "Opens Generation rules, the rules town layouts are generated with: the same window as the place editor's Generation rules… link.")
	p.add_separator("TOWN LAYOUTS")
	_live(p, "Check frozen towns…", ID_CHECK_FROZEN_TOWNS)
	p.set_item_tooltip(p.item_count - 1, "Lays every frozen town out again with the current rules and says, for each, whether it would be unchanged, the same within rounding, or different, and why. Changes nothing.")
	_live(p, "Re-lay all frozen towns…", ID_RELAY_FROZEN_TOWNS)
	p.set_item_tooltip(p.item_count - 1, "Re-lays every frozen town with the current rules, after asking. Pins, labels and icons follow their places; one that finds no match stays where it is and is listed. One undo step.")
	## IA-3: Import moved to File ▸ FILES IN AND OUT (Q2), and the five Sources & validation routes that have no
	## engine behind them (External, Connected, Source Registry, Check Data, Repair / Normalize) left the menu (Q5);
	## they and Import ▸ Maps were then deleted from `DataManagerWindow.ROUTES` itself (2026-12-01). Definitions is what is left,
	## a row of its own under the band rather than a submenu of one. The "Export is in File ▸ Export" signpost went.
	p.add_separator("SOURCES & VALIDATION")
	_add_route_rows(p, "Validation")
	p.id_pressed.connect(_on_data)

## True while `build()` builds a bar whose World menu is `_world()` (the WORLD domain's own rows, Generate
## world first): the touch tablet's short bar, ☰ · File · World · Records · Story (Ruling DY). `_file()` then
## leaves its own Generate world row out (`_build_generate_world_row()`): one row per command per bar, so the
## command index never lists one command twice on one bar. Written only by `build()`, before it adds File,
## and in both of its branches where `build()` can run again on one instance (MS-1's mount path rebuilds the
## bar; `drafts/mobile-shell/08` sets it each time). Must never be read as "this is a tablet": a wide tablet
## from MS-7 builds the PC's bar and leaves it false.
var _generate_in_world := false

## File ▸ Generate world (Ctrl+R), directly after New world… (Ruling DY: the owner chose "File, after New
## world…"): the PC's, the phone's and the wide tablet's row for the one "regenerate the world" command.
##
## The SAME command as the short tablet bar's World ▸ Generate world (`_world()`, EDIT W5): one id
## (`ID_WORLD_RUN_PIPELINE`, 710), one dispatcher arm (`_on_world()`, connected here), one guarded path
## (`world_workspace.gd::_regenerate_live()`, which asks before discarding hand-authored work), one tooltip
## (`RUN_PIPELINE_TIP`). One id is what keeps a rebind and a quick-bar pin (`menu:710`) the same command on
## every form factor. Ctrl+R is the tablet's key already; on the PC nothing else binds it (`check_symbols.sh`,
## keys section). Session mode disables the row (`_session_gate_row`), as it does New world….
##
## Why File: the owner's answer to where it goes once World became Records. File already holds the commands
## that decide which world is open (New world…, Open project…, Recent worlds, New world from selection…).
## Called only by `_build_world_band` (File's WORLD band, or the short tablet bar's World menu: IA-7). Must never
## be added to `_data()` (Records): the owner moved it out of that menu.
func _build_generate_world_row(p: PopupMenu) -> void:
	_live(p, "Generate world", ID_WORLD_RUN_PIPELINE, KEY_MASK_CTRL | KEY_R)
	_session_gate_row(p, p.item_count - 1)
	p.set_item_tooltip(p.item_count - 1, RUN_PIPELINE_TIP)
	## Ruling JR: the row carries the Generate lock (padlock, disabled, the lock's tooltip) on a sculpted world.
	_jr_rows.append({"p": p, "i": p.item_count - 1})
	p.about_to_popup.connect(_refresh_generate_rows)
	if _bridge != null and not _bridge.generate_lock_changed.is_connected(_refresh_generate_rows):
		_bridge.generate_lock_changed.connect(_refresh_generate_rows)
	_refresh_generate_rows()
	## `_on_file()` has no arm for 710 and `_on_world()` matches only 710-713, none of which is a File id,
	## so the two dispatchers share File's popup the way `_overflow()`'s four do.
	p.id_pressed.connect(_on_world)

## The tooltip of the one "regenerate the world" command, on both of its rows: File ▸ Generate world
## (`_build_generate_world_row()`: the PC, the phone, the wide tablet) and World ▸ Generate world on the
## tablet's short bar (`_world()`; W5 gives it the same label, Ruling DX PQ11). One string, so the two rows
## cannot come to describe the same command differently.
## Same guarded path as `world_workspace.gd::_regenerate_live()`.
## "The engine has no partial recompute" removed 2026-09-24 (ALIGNMENT_
## AUDIT Part 2 B6): `recompute_stale_stages`/`recompute_civilisation`
## exist; Generate itself always runs every stage.
const RUN_PIPELINE_TIP := "Runs the whole generation pipeline -- the same path the WORLD dock's own Generate button uses: it asks first if the world holds hand-authored work (sculpt stamps, icons, labels, paint, routes, hand-drawn ways) a regenerate would discard. Every stage runs, from the start. On a sculpted world it is locked until you tick \"I understand generating discards my sculpting\" under the WORLD dock's Generate world (Ruling JR)."

## Records ▸ Factions…'s tooltip while the window opens on the last faction viewed (shipped
## behaviour, until the host has `current_faction()`). The shipped string, moved here unchanged.
const FACTIONS_TIP := "Open the Factions window: each faction's identity, territory, settlements, economy and military in one place."

## Records ▸ Factions…'s tooltip once the host has `current_faction()` (PC-1, finding W6). Says what
## `90_pc_milestone_stubs.gd::current_faction()`'s contract says, so the claim and the call agree.
const FACTIONS_CURRENT_TIP := "Open the Factions window on the current faction: the selected faction, or the one that holds the selected place in the year the timeline shows; the last faction you viewed when nothing is selected. Each faction's identity, territory, settlements, economy and military in one place."

## Records ▸ Factions… and Story ▸ Faction history… (`tab = "history"`): opens the Factions window on
## the current faction (finding W6) once the host can name one (`current_faction()`, PC-1), and on
## the last faction viewed before that, which is what `open_faction_roster(-1, …)` has always done
## and what `current_faction()` answers too when nothing is selected. Never guesses a faction: -1
## is `open_faction_roster`'s own documented "none", not a plausible id.
func _open_factions(tab: String = "") -> void:
	var fid := -1
	if _host_has("current_faction"):
		fid = int(_host.current_faction())
	_host.open_faction_roster(fid, tab)

## Tooltip of Story ▸ TIME ▸ Timeline (Records' row is a signpost since PC-9):
## what `_open_timeline()` does, in the user's words.
const TIMELINE_TIP := "Opens CIVIL ▸ Timeline -- the recorded year snapshots: add a year, go to one, compare two -- and shows the timeline bar if it is hidden."

## One TECHNICAL submenu over `DataManagerWindow.ROUTES`: a child popup named
## `node`, titled `title` in `p`, holding every route of each group in `groups`
## (a labelled separator per group when there is more than one; rows by
## `_add_route_rows()`). Clicks go to `_on_data`, the same dispatcher as the
## parent's.
func _route_submenu(p: PopupMenu, title: String, node: String, groups: Array) -> PopupMenu:
	var sub := PopupMenu.new()
	sub.name = node
	_shell.style_popup(sub)
	p.add_child(sub)
	p.add_submenu_item(title, node)
	for group in groups:
		if groups.size() > 1:
			sub.add_separator(String(group).to_upper())
		_add_route_rows(sub, String(group))
	sub.id_pressed.connect(_on_data)
	return sub

## Adds every `DataManagerWindow.ROUTES` row of `group` to `sub`, row i of the
## table taking id `ID_DATA_ROUTE_FIRST + i`.
##
## **The id is the route's index in `ROUTES`, not its build order** (SM-3,
## 2026-10-18). Until then each row took the next free slot of
## `_data_route_ids` as its menu builders ran, so the ids only matched the
## table while every route was built from ONE menu in `GROUP_ORDER`. SM-3
## builds the Export routes from File (which `build()` adds before World), and
## a build-order id would have renumbered all fifteen. Since `ROUTES` lists its
## groups in `GROUP_ORDER` anyway, the ids are the same 400-414 as before.
func _add_route_rows(sub: PopupMenu, group: String) -> void:
	if _data_route_ids.size() != DataManagerWindow.ROUTES.size():
		_data_route_ids.clear()
		for r in DataManagerWindow.ROUTES:
			_data_route_ids.append(String((r as Dictionary)["id"]))
	for i in DataManagerWindow.ROUTES.size():
		var route: Dictionary = DataManagerWindow.ROUTES[i]
		if String(route["group"]) != group:
			continue
		var badge := String(route.get("badge", ""))
		sub.add_item("%s%s" % [String(route["label"]),
			("   " + badge) if badge != "" else ""], ID_DATA_ROUTE_FIRST + i)
		sub.set_item_tooltip(sub.item_count - 1, String(route.get("sub", "")))

## What the Player preset turns off today, on the row itself (Q4; §7 risk 7:
## "do not relabel it safe for players"). `export_dialog.gd::LAYERS` has
## switches for ways, labels, icons, territory, coast, routes and colour paint (no Rivers: Ruling KW (a)) -- and of those
## only Journey routes is a planning layer a DM would hide; nothing in the
## engine or the save marks a single place, label or icon "DM only"
## (`grep -rn dm_only` over the shell and the crates, 2026-10-17, found none).
const EXPORT_PLAYER_TIP := "The map image dialog with the players' preset: everything the map shows except Journey routes. This hides whole layers only -- nothing can be marked DM-only one place or label at a time yet, so a secret place on a shown layer still exports. Check the preview before sharing."
## The DM preset's tooltip: every switch on.
const EXPORT_DM_TIP := "The map image dialog with every layer switched on, Journey routes included: the full map for the DM's own use."

## **File ▸ Export ▸** (SM-3, `STORY_MENUS_PROPOSAL.md` §3.1, Ruling CK Q4;
## mockup A2). Export is an act on the open project, so it joins File. Imports
## stayed in Records (`DCC_SHELL_SPEC.md` §2.1 kept them out of File) until
## IA-3: Ruling IK's Q2 put Import beside Export, overruling that line. Three
## bands, the mockup's:
##   FOR THE TABLE  Player map… (Ctrl+Shift+E) and DM / full map…, both the
##                  E5 dialog opened with a layer preset
##                  (`app.open_export_dialog(preset)`)
##   SHARE          Export map image… (`ID_EXPORT_MAP_IMAGE`, moved unchanged
##                  from World ▸ Export), then Print sheet (PDF)…
##                  (`ID_EXPORT_PRINT_SHEET`, Ruling JV: the same dialog on its
##                  PDF format). IA-3 (Q5) removed VTT battle map (unbuilt)
##   DATA           the four `DataManagerWindow.ROUTES` Export routes, same
##                  ids as before (`_add_route_rows()`)
## The four dialog rows share `export_map_image_refusal()` (no API, a
## generation running, no world), refreshed on the submenu's `about_to_popup`.
## They are re-enabled when it closes so Ctrl+Shift+E is never swallowed by a
## refusal that has since cleared; `_on_file_export` re-checks and says why in
## the status line instead.
func _build_file_export(p: PopupMenu) -> void:
	var sub := PopupMenu.new()
	sub.name = "FileExport"
	_shell.style_popup(sub)
	p.add_child(sub)
	p.add_submenu_item("Export", "FileExport")
	sub.add_separator("FOR THE TABLE")
	_live(sub, "Player map…", ID_EXPORT_PLAYER, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_E)
	var player_idx := sub.item_count - 1
	_live(sub, "DM / full map…", ID_EXPORT_DM)
	var dm_idx := sub.item_count - 1
	sub.add_separator("SHARE")
	## E5: the 16K/32K single-image export's own row (its own id, not a route:
	## it opens a dialog, not the data manager). Build-time tooltips are set so
	## `CommandIndex`, which reads the built state, indexes each with a
	## description (`ID_NEW_WORLD_FROM_SELECTION`'s comment gives that reason).
	_live(sub, "Export map image…", ID_EXPORT_MAP_IMAGE)
	var image_idx := sub.item_count - 1
	## Ruling JV (2026-12-08): the print sheet is back, built (`print_sheet.rs`); it opens the same dialog on
	## its PDF format. IA-3 (Q5, X-1) had taken it out as a `_todo` row. VTT battle map (grid + walls)… stays
	## out (no grid, wall or light data) and is an `OUTSTANDING_WORK.md` row.
	_live(sub, "Print sheet (PDF)…", ID_EXPORT_PRINT_SHEET)
	var sheet_idx := sub.item_count - 1
	sub.add_separator("DATA")
	_add_route_rows(sub, "Export")
	var tips := {player_idx: EXPORT_PLAYER_TIP, dm_idx: EXPORT_DM_TIP, image_idx: EXPORT_MAP_IMAGE_TIP,
		sheet_idx: EXPORT_PRINT_SHEET_TIP}
	for i in tips:
		sub.set_item_tooltip(int(i), String(tips[i]))
	sub.about_to_popup.connect(func() -> void:
		var why := export_map_image_refusal()
		for i in tips:
			sub.set_item_disabled(int(i), why != "")
			sub.set_item_tooltip(int(i), why if why != "" else String(tips[i])))
	sub.popup_hide.connect(func() -> void:
		for i in tips:
			sub.set_item_disabled(int(i), false))
	sub.id_pressed.connect(_on_file_export)

## File ▸ Export ▸'s dispatcher: the two presets here, everything else (the
## image row and the route ids) through `_on_data`, which owns them.
func _on_file_export(id: int) -> void:
	if id == ID_EXPORT_PLAYER or id == ID_EXPORT_DM or id == ID_EXPORT_MAP_IMAGE or id == ID_EXPORT_PRINT_SHEET:
		var why := export_map_image_refusal()
		if why != "":
			_host.set_status("hint", why, "text_ghost")
			return
	match id:
		ID_EXPORT_PLAYER: _host.open_export_dialog("player")
		ID_EXPORT_DM: _host.open_export_dialog("dm")
		ID_EXPORT_PRINT_SHEET: _host.open_export_dialog("", "pdf")
		_: _on_data(id)

## The Records menu's dispatcher (the World menu until Ruling DY, the Data menu
## until SM-1), shared by the popup and its three route submenus. Ignores every id
## it does not own, so a fan-out with other dispatchers on one popup is safe.
func _on_data(id: int) -> void:
	## Bounded on BOTH ends. This used to be `if id >= ID_DATA_ROUTE_FIRST:
	## ... return`, which swallowed every id at or above 400 whether or not
	## it was a route -- and `ID_VAULT_BROWSE` (716) is one, so "Browse &
	## edit a note…" landed here as route 316 of 15, failed the size check,
	## and returned before the `match` below: the row did nothing, silently,
	## from the day it shipped (`_vaultclick_probe.gd`).
	var i := id - ID_DATA_ROUTE_FIRST
	if i >= 0 and i < _data_route_ids.size():
		_host.open_data_manager_route(_data_route_ids[i])
		return
	match id:
		ID_DATA_MANAGER: _host.open_data_manager()
		ID_WORLD_DATA: _host.open_world_data()
		ID_NAME_STYLES: _host.open_name_styles()
		ID_LABEL_MANAGER: _host.open_label_manager()
		ID_CHECK_FROZEN_TOWNS: _host.open_frozen_towns_report(false)
		ID_RELAY_FROZEN_TOWNS: _host.open_frozen_towns_report(true)
		## PC-9 (finding W6): through `_open_factions()`, which opens on the
		## current faction once the host can name one.
		ID_FACTIONS: _open_factions()
		ID_PLACES: _shell.select_domain_category("civilization", "Settlements")
		## `ID_WORLD_TIMELINE` has no arm since PC-9: no row carries it (the row is
		## a signpost), so an arm here could only ever be reached by a probe
		## emitting the id by hand, and would make that probe pass on dead code.
		ID_EXPORT_MAP_IMAGE: _host.open_export_dialog()
		ID_VAULT: _host.open_vault_overview()
		ID_VAULT_BROWSE: _host.open_vault_browse()
		ID_PLACES_WITHOUT_NOTES: _host.open_places_without_notes()
		ID_SETTLEMENT_TYPES: _host.open_settlement_types()
		ID_GENERATION_RULES:
			if _host.get("generation_rules_window") != null:
				_host.generation_rules_window.open()

## Story ▸ TIME ▸ Timeline's action: open CIVIL ▸ Timeline (the year snapshots,
## `civilization_workspace.gd`'s `"Timeline"` category) and, on PC and tablet,
## show the timeline bar region if it is hidden -- `toggle_region` flips, so it
## is called only when `is_region_shown` says the bar is off. The phone has no
## bar to show (its timeline is the MORE ▸ Simulation strip), so the region is
## left alone there.
func _open_timeline() -> void:
	_shell.select_domain_category("civilization", "Timeline")
	if DccTheme.is_phone():
		return
	if _host.has_method("is_region_shown") and not _host.is_region_shown(ID_WIN_TIMELINE):
		_host.toggle_region(ID_WIN_TIMELINE)

# -- Story (SM-2, Ruling CK) ---------------------------------------------------

## Disabled-row reason for the two "this place" rows while nothing is current.
## Names both ways to make a place current that exist today: a map pick (the
## right dock's Settlement context, `right_dock.gd::current_settlement_index`)
## and the context card's own Open note row (`civilization_workspace.gd`).
const STORY_NO_PLACE := "Nothing selected. Select a settlement on the map (it opens in the right dock), or right-click one ▸ Open note."
## Disabled-row reason while a generation holds the engine: `bridge.settlements()`
## answers `[]` then, so the selected place cannot be read (the 2026-10-12 gate).
const STORY_BUSY := "A generation is running. The place list is read when it finishes."
## Disabled-row reason with no world at all.
const STORY_NO_WORLD := "No world yet. Generate or open one first."

## Which rows `_story()` refreshes on every popup, by index: the two "this
## place" rows and the campaigns readout. Kept on the instance (not captured in
## a lambda) because the accelerator path re-checks through `_story_place()`.
var _story_popup: PopupMenu
var _story_political_idx := -1
var _story_notes_idx := -1
var _story_campaigns_idx := -1

## **The Story menu** (`STORY_MENUS_PROPOSAL.md` §3.3, Ruling CK, owner
## 2026-10-18; mockup `design/story-menus-2026-10-17/` A2). It gathers the
## tools a writer or a DM uses to plot -- time, journeys, conflicts, notes --
## which were scattered over a rail node, an `app.gd` key, a window region, a
## dock category and three windows. Four labelled bands, in the mockup's order.
##
## Every enabled row calls something already built; it is a new entry point,
## never a second implementation:
##   TIME       Timeline (Ctrl+Shift+T, `_open_timeline()`; Records' copy is a
##              signpost since PC-9) · Political history of this place…
##              (`place_editor_window.gd::open_for_tab(i, "political")`), or of
##              the selection (PC-4: the Context panel's Inspect page) · Faction
##              history… (`_open_factions("history")`, FH-8's tab; on the
##              current faction from PC-1)
##   JOURNEYS   Journey planner (`app.open_journey_planner()`; its own window on
##              the desktop from PC-8, Ruling DY PQ4) · Saved
##              journeys… (SM-6, `saved_journeys_window.gd`) · Travel library…
##              (⇧L, moved here from World, now Records, by this milestone, same id)
##   CONFLICTS  Conflicts… (SM-6, `conflicts_window.gd`) · Draw a conflict (arms CIVIL's
##   & CAMPAIGNS Conflict tool, SP-4) · Campaigns this year (a readout over
##              `conflict_campaigns(year)`, one row per active conflict)
##   NOTES      Notes for this place (Ctrl+Shift+N, `app.open_vault(
##              "settlement", tid, name)`, the card's own call), or Note for the
##              selection (PC-5: the Note tab) · a signpost to Records'
##              Places without notes… (PC-9; SM-5 put a second row here) ·
##              Assistant panel… (LLM-3), or Ask the assistant about the
##              selection (Ctrl+J, PC-6: the Ask tab)
##
## **Journey planner carries Shift+J as its accelerator** (D-5, Ruling IK, `MENU_REORGANISATION_PROPOSAL.md`
## section 2: the key moved from `app.gd::_unhandled_key_input` to the row, so it is rebindable and the Keyboard
## reference lists it with no table written anywhere). `app.gd` keeps answering Shift+J ONLY on the phone, whose menu
## bar is a hidden model node where no accelerator fires; on every other form a second answer there would keep the
## OLD key alive after a rebind. This row reverses nothing in Ruling 4: the rail node stays; this is an additional
## entry point (§7 risk 4).
##
## **Campaigns this year has no world-wide readout anywhere else** --
## `conflict_campaigns` is read per selected siege in the right dock
## (`_build_siege_garrison`) and by the CARTO layer -- so the row is a
## `_readout()` whose text is counted off that same call for the Timeline
## cursor's year, refreshed on every popup. Nothing is invented: before a world
## or during a generation it says which, and never prints a count it did not read.
##
## **PC-9 (`PC_SHELL_PROPOSAL.md` §3.8): three rows have two forms**, decided
## once here and recorded in `_story_forms`, so the label, the gate
## (`_refresh_story_menu()`) and the handler (`_on_story()`) always agree about
## which row is on the menu. Each keeps its id, so a rebind (keyed by id in
## `DccSettings`) and a quick-bar pin (`menu:<id>`) follow it from one form to
## the other:
##   724  "Political history of this place…" (Place editor, a settlement only)
##        → "Political history of the selection" (Inspect, any kind) once the
##        Context panel has Inspect (PC-4)
##   728  "Notes for this place" (vault window, a settlement only) → "Note for
##        the selection" (the Note tab, any kind) once it has Note (PC-5);
##        Ctrl+Shift+N in both
##   901  "Assistant panel…" (its own window) → "Ask the assistant about the
##        selection", Ctrl+J, once it has Ask (PC-6)
## The shipped form stays until then because it works: a `_todo` in its place
## would take away a working row and Ctrl+Shift+N (`MISTAKES.md`, "Delete a
## surface"). The new labels drop the ellipsis, as the mockup does: they open a
## tab of the panel, not a window. Places without notes… is a signpost to
## Records from now (finding M3); the row and id 731 are Records'.
##
## Must never call the engine while `bridge.generating` (the worker holds
## `WorldGen`): every refresh and handler asks `generating` first, which matters
## for `conflict_campaigns` in particular because its bridge wrapper has no
## gate of its own.
func _story(p: PopupMenu) -> void:
	_story_popup = p
	_story_forms = {
		"political": _context_tab_ready("inspect"),
		"note": _context_tab_ready("note"),
		"ask": _context_tab_ready("ask"),
	}
	p.add_separator("TIME")
	_live(p, "Timeline", ID_STORY_TIMELINE, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_T)
	p.set_item_tooltip(p.item_count - 1, TIMELINE_TIP)
	if bool(_story_forms["political"]):
		_live(p, "Political history of the selection", ID_STORY_POLITICAL)
	else:
		_live(p, "Political history of this place…", ID_STORY_POLITICAL)
	_story_political_idx = p.item_count - 1
	p.set_item_tooltip(_story_political_idx, _story_political_tip())
	_live(p, "Faction history…", ID_STORY_FACTION_HISTORY)
	p.set_item_tooltip(p.item_count - 1,
		FACTION_HISTORY_CURRENT_TIP if _host_has("current_faction") else FACTION_HISTORY_TIP)

	p.add_separator("JOURNEYS")
	_live(p, "Journey planner", ID_STORY_JOURNEY_PLANNER, STORY_PLANNER_ACCEL)
	## Ruling DY, PQ4: the window form's tooltip only where the host opens one (PC-8, the desktop).
	var planner_window := _host_has("planner_in_window") and bool(_host.planner_in_window())
	p.set_item_tooltip(p.item_count - 1,
		STORY_PLANNER_WINDOW_TIP if planner_window else STORY_PLANNER_TIP)
	_live(p, "Saved journeys…", ID_SAVED_JOURNEYS)
	p.set_item_tooltip(p.item_count - 1,
		"Lists every journey saved in this world (name, party, start year, length, mode); a row opens it in the Journey planner. Journeys are saved from the planner.")
	_live(p, "Travel library…", ID_TRAVEL_LIBRARY, TRAVEL_LIBRARY_ACCEL)
	p.set_item_tooltip(p.item_count - 1,
		"Animals, vehicles, vessels and parties: the classifications and constraints the Journey planner reads.")

	p.add_separator("CONFLICTS & CAMPAIGNS")
	_live(p, "Conflicts…", ID_CONFLICTS_LIST)
	p.set_item_tooltip(p.item_count - 1,
		"Lists every conflict in this world with its kind, years and sides, active or not in the Timeline cursor's year; a row selects it on the map and opens it in the right dock.")
	## IA-3 (Q6, P-10): "Draw a conflict" left the menu: it was the only tool-arming row in any menu, and the
	## CIVIL palette's Conflict tool is that tool's home. Search still finds the old title (an alias row in
	## `command_index.gd::EXTRAS` that arms the tool).
	_story_campaigns_idx = _readout(p, "Campaigns this year", "")

	p.add_separator("NOTES")
	if bool(_story_forms["note"]):
		_live(p, "Note for the selection", ID_STORY_NOTES_HERE, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_N)
	else:
		_live(p, "Notes for this place", ID_STORY_NOTES_HERE, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_N)
	_story_notes_idx = p.item_count - 1
	p.set_item_tooltip(_story_notes_idx, _story_note_tip())
	## PC-9 (finding M3): SM-2's second "Places without notes…" row
	## (`STORY_MENUS_PROPOSAL.md` §3.3: "the same row as in World") is a
	## signpost to that row now. Its id, 731, stays
	## on Records ▸ RECORDS, which the command index already preferred (it walks
	## Records, the old World, first and made this copy an unpinnable alias).
	_signpost(p, PLACES_WITHOUT_NOTES_SIGNPOST)
	## LLM-3. Always enabled, in both forms: the panel says why it cannot send
	## (off, no provider, no consent), which is the `CommandIndex` rule -- a
	## reason, never a dead row. Ctrl+J only with the Ask tab (PC-6), whose
	## conversation lasts the session (an open never rebuilds it, finding A1).
	if bool(_story_forms["ask"]):
		_live(p, "Ask the assistant about the selection", ID_STORY_ASSISTANT, KEY_MASK_CTRL | KEY_J)
		p.set_item_tooltip(p.item_count - 1, STORY_ASK_TIP)
	else:
		_live(p, "Assistant panel…", ID_STORY_ASSISTANT)
		p.set_item_tooltip(p.item_count - 1, STORY_ASSISTANT_TIP)

	_refresh_story_menu()
	p.about_to_popup.connect(_refresh_story_menu)
	## The two gated rows are disabled only while the menu is OPEN. A popup's
	## accelerator is skipped while its row is disabled, so a row left disabled
	## after the menu closed would swallow Ctrl+Shift+N for good once the user
	## had opened Story with nothing selected. Re-enabled on close; the handler
	## re-checks (`_story_place()`, or `_story_selection()` for a PC-4/PC-5 form)
	## and says why in the status line instead.
	p.popup_hide.connect(func() -> void:
		for i in [_story_political_idx, _story_notes_idx]:
			p.set_item_disabled(i, false))
	p.id_pressed.connect(_on_story)

## Why a PC-4/PC-5 form of a gated row is disabled: nothing is selected. Names what a selection is
## made from rather than the right dock, because from PC-1 the dock reads the selection.
const STORY_NO_SELECTION := "Nothing selected. Select a place, a faction or a conflict on the map or in a list first."
## Why a PC-4/PC-5 form of a gated row is disabled while a generation runs: the Inspect page and the
## note both read the engine, which the worker holds (the same gate as `STORY_BUSY`, worded for a
## selection of any kind).
const STORY_BUSY_SELECTION := "A generation is running. The selection is read when it finishes."
## "Political history of the selection"'s tooltip (PC-4). What `PC_SHELL_PROPOSAL.md` §3.3 says
## Inspect shows for each kind; the page itself is PC-4's to build.
const STORY_POLITICAL_SEL_TIP := "Opens the Context panel's Inspect page on the selection, at its history: who held a place year by year, the places a faction held and its wars, a conflict's years and sides. Every name there selects it and every year moves the timeline."
## "Note for the selection"'s tooltip (PC-5), from §3.4.
const STORY_NOTE_SEL_TIP := "Opens the Context panel's Note tab on the selection's own note, found through its link rather than its name. With no note yet it offers to create one from the kind's template, already linked. The whole vault is Records ▸ Markdown vault… (Ctrl+Shift+V)."
## "Ask the assistant about the selection"'s tooltip (PC-6), from §3.5. PQ5 is answered by Ruling DY
## (2026-11-01): one conversation per session, kept across selections and cleared only by New, which is PC-6's
## bar ("opening, closing or reselecting never empties the transcript"), so the tooltip says so. The same
## answer adds an option to save the conversation inside the world file, off by default and asked at first
## use; that needs a save slot nothing has built, so the tooltip does not claim it.
const STORY_ASK_TIP := "Opens the Context panel's Ask tab with the cursor in its input. One conversation lasts the session: it stays while you select other things, and New starts another. The chips above the input show what goes with your next message (the selection and the year), read when you press Send; tick Send: selection and year in Preferences ▸ Application ▸ Assistant to send them. Off until you turn the assistant on there; nothing is sent until then."
## "Assistant panel…"'s tooltip: the shipped string, moved here unchanged.
const STORY_ASSISTANT_TIP := "Optional language-model help with prose for a place, its story, or a Vault note. Off until you turn it on in Preferences ▸ Application ▸ Assistant; saved only when you click."
## Faction history…'s tooltip before PC-1: the shipped string, moved here unchanged.
const FACTION_HISTORY_TIP := "Opens the Factions window on its History tab: each faction's recorded years, territory and conflicts."
## Faction history…'s tooltip once the host has `current_faction()` (finding W6). Says what that
## method's contract says (`90_pc_milestone_stubs.gd`).
const FACTION_HISTORY_CURRENT_TIP := "Opens the Factions window on its History tab, on the current faction: the selected faction, or the one that holds the selected place in the year the timeline shows; the last faction you viewed when nothing is selected."
## The signpost that replaces Story's second "Places without notes…" row (finding M3), in the
## mockup's own words (`design/mobile-shell-2026-10-31/Shell.dc.html`, the desktop Story menu).
const PLACES_WITHOUT_NOTES_SIGNPOST := "Places without notes is in Records"

## Journey planner's tooltip while the planner replaces the view (shipped behaviour; the tablet and the phone
## keep it after PC-8). The shipped string, moved here unchanged.
## Journey planner's shipped accelerator (Shift+J, D-5): the row's default, which `_bind_accelerator` falls back to.
const STORY_PLANNER_ACCEL := KEY_MASK_SHIFT | KEY_J
const STORY_PLANNER_TIP := "Opens the Journey planner (also the CIVIL rail's Journey planner node, or Shift+J anywhere on the map): party, season, carriage, stages and cost over a drawn route."
## Journey planner's tooltip once the host opens it in its own window (`planner_in_window()`, PC-8; Ruling DY,
## PQ4: "a separate window that doesn't block the map"). Says only what `90_pc_milestone_stubs.gd`'s PC-8
## contract requires that window to do: leave the map live, take its stops from the selection, and carry
## Ruling DK's per-window Pop out button.
const STORY_PLANNER_WINDOW_TIP := "Opens the Journey planner in its own window and leaves the map live: select a settlement to start, add a stop or end the journey there. Pop out moves the window out of Cartalith's, onto a second screen if you have one. Party, season, carriage, stages and cost over a drawn route; also the CIVIL rail's Journey planner node, or Shift+J anywhere on the map."

## Which form each of Story's two-form rows was built in: `true` is PC-9's row, `false` the shipped
## one. Written once by `_story()`; read by `_refresh_story_menu()` and `_on_story()`, so the label, the
## gate and the handler cannot disagree about which row is on the menu. Never re-derived at press
## time: the menu does not rebuild when a milestone's method appears, so asking again could pick a
## form the row's label does not show.
var _story_forms := {"political": false, "note": false, "ask": false}

## The selection for the PC-4/PC-5 forms of Story's gated rows: the host's `selection` (`{kind, id}`,
## PC-1), or `{why}` with the reason it cannot be used. Busy first, as `_story_place()` asks it, then no
## world, then nothing selected. Returns a copy, so a caller can never edit the host's selection.
## Reads `DccApp.selection` through `get()`, which answers null where the property does not exist, so
## a host without PC-1 gets the "nothing selected" reason rather than an error.
func _story_selection() -> Dictionary:
	if bool(_bridge.generating):
		return {"why": STORY_BUSY_SELECTION}
	if not bool(_bridge.has_world):
		return {"why": STORY_NO_WORLD}
	var sel = _host.get("selection")
	if typeof(sel) != TYPE_DICTIONARY or (sel as Dictionary).is_empty():
		return {"why": STORY_NO_SELECTION}
	return (sel as Dictionary).duplicate()

## The political-history row's tooltip for the form `_story()` built.
func _story_political_tip() -> String:
	return STORY_POLITICAL_SEL_TIP if bool(_story_forms["political"]) else STORY_POLITICAL_TIP

## The note row's tooltip for the form `_story()` built.
func _story_note_tip() -> String:
	return STORY_NOTE_SEL_TIP if bool(_story_forms["note"]) else STORY_NOTES_TIP


## Tooltip of Political history of this place… while a place is current.
const STORY_POLITICAL_TIP := "Opens the Place editor on the selected settlement's Political history tab: who held it, year by year, with its conflicts lane."
## Tooltip of Notes for this place while a place is current.
const STORY_NOTES_TIP := "Opens the selected settlement's linked vault note, or attaches one."
## The Places without notes… tooltip (Records ▸ RECORDS; Story ▸ NOTES signposts it since PC-9).
const PLACES_WITHOUT_NOTES_TIP := "Opens the Markdown vault panel on the places that have no linked note -- settlements, provinces, continents or factions -- each with New from template… and Attach existing…."

## The current place for the two "this place" rows: `{index, tid, name}`, or
## `{why}` with the reason it cannot be read. Asks `generating` before any
## engine read (`bridge.settlements()` answers `[]` then, which would read as
## "nothing selected" -- the wrong reason).
func _story_place() -> Dictionary:
	if bool(_bridge.generating):
		return {"why": STORY_BUSY}
	if not bool(_bridge.has_world):
		return {"why": STORY_NO_WORLD}
	var dock = _host.get("right_dock_ctrl")
	var idx := -1
	if dock != null and dock.has_method("current_settlement_index"):
		idx = int(dock.current_settlement_index())
	var all: Array = _bridge.settlements()
	if idx < 0 or idx >= all.size():
		return {"why": STORY_NO_PLACE}
	var s: Dictionary = all[idx]
	return {"index": idx, "tid": int(s.get("tid", idx)), "name": String(s.get("name", "(unnamed)"))}

## Refreshes the Story menu's live rows: the two gated rows (enabled, and
## tooltipped, only while their subject can be read: a settlement in the
## shipped forms, anything selected in the PC-4/PC-5 forms; `_story_forms`
## says which) and the campaigns readout.
func _refresh_story_menu() -> void:
	var p := _story_popup
	if p == null:
		return
	var place := _story_place()
	var subject := _story_selection()
	for row in [[_story_political_idx, bool(_story_forms["political"]), _story_political_tip()],
			[_story_notes_idx, bool(_story_forms["note"]), _story_note_tip()]]:
		var gate: Dictionary = subject if bool(row[1]) else place
		var ok := not gate.has("why")
		p.set_item_disabled(int(row[0]), not ok)
		p.set_item_tooltip(int(row[0]), String(row[2]) if ok else String(gate["why"]))
	var text := "Campaigns this year"
	var tip := ""
	if bool(_bridge.generating):
		text += " — generating"
		tip = "A generation is running; the conflict store is read when it finishes."
	elif not bool(_bridge.has_world):
		text += " — no world"
		tip = STORY_NO_WORLD
	elif not _engine_has("conflict_campaigns"):
		text += " — not available"
		tip = "Conflict campaigns are not available in this version of Cartalith."
	else:
		var year := int(_bridge.get_civ_year())
		var rows: Array = _bridge.conflict_campaigns(year)
		## A conflict's `name` can be blank until the user fills it in (the
		## Conflict tool commits first, names later), so the id stands in.
		var names: Array = []
		for r in rows:
			var nm := String((r as Dictionary).get("name", ""))
			names.append(nm if nm != "" else "#%d" % int((r as Dictionary).get("id", 0)))
		text = "Campaigns in year %d: %d" % [year, rows.size()]
		if names.is_empty():
			tip = "No conflict is active in the Timeline cursor's year. "
		else:
			## Six names keep the tooltip to a few lines; the rest are counted.
			tip = "Conflicts active in the Timeline cursor's year: %s" % ", ".join(names.slice(0, 6))
			tip += (", and %d more. " % (names.size() - 6)) if names.size() > 6 else ". "
		tip += "The CARTO Conflict layer draws them; select one under CIVIL ▸ Military ▸ Conflicts for its sides and manpower."
	p.set_item_text(_story_campaigns_idx, text)
	p.set_item_tooltip(_story_campaigns_idx, tip)

## The Story menu's dispatcher. Ignores every id it does not own. Each row
## with two forms acts on the form `_story()` built (`_story_forms`), so the
## handler cannot do something the row's label did not say.
func _on_story(id: int) -> void:
	match id:
		ID_STORY_TIMELINE: _open_timeline()
		ID_STORY_FACTION_HISTORY: _open_factions("history")
		ID_STORY_JOURNEY_PLANNER:
			## The text-field guard the old `app.gd` branch had: Shift+J while naming a settlement is the letter J.
			if not _typed_into_field(id):
				## The first open of a world runs under the busy card (`app.gd::open_journey_planner_with_card`).
				if _host.has_method("open_journey_planner_with_card"):
					_host.open_journey_planner_with_card()
				else:
					_host.open_journey_planner()
		ID_TRAVEL_LIBRARY: _host.open_travel_library()
		## No `ID_PLACES_WITHOUT_NOTES` arm since PC-9: Story's row is a signpost,
		## and Records' row is dispatched by `_on_data()`.
		ID_SAVED_JOURNEYS: _host.open_saved_journeys()
		ID_STORY_ASSISTANT:
			if bool(_story_forms["ask"]):
				_host.open_context_tab("ask")
			else:
				_host.open_assistant_panel()
		ID_CONFLICTS_LIST: _host.open_conflicts_list()
		ID_STORY_POLITICAL, ID_STORY_NOTES_HERE:
			if bool(_story_forms["political" if id == ID_STORY_POLITICAL else "note"]):
				var subject := _story_selection()
				if subject.has("why"):
					_host.set_status("hint", String(subject["why"]), "text_ghost")
					return
				if id == ID_STORY_POLITICAL:
					_host.open_context_tab("inspect", "history")
				else:
					_host.open_context_tab("note")
				return
			var place := _story_place()
			if place.has("why"):
				_host.set_status("hint", String(place["why"]), "text_ghost")
				return
			if id == ID_STORY_POLITICAL:
				_host.place_editor_window.open_for_tab(int(place["index"]), "political")
			else:
				_host.open_vault("settlement", int(place["tid"]), String(place["name"]))


## **The Markdown vault's program-scope entry point** (2026-08-24, `design/
## Cartalith Menu Structure v3.dc.html`).
##
## v3 draws `▾ VAULT` as its own top-bar menu. **It is not one here** (owner,
## 2026-08-24: *"the vault menu can be shoved into data"*) — a vault is a
## folder of files this app reads and writes, which is what every other row
## in this menu already is, and an eighth top-level menu for one window is
## the kind of bar growth `DCC_SHELL_SPEC.md` §2 exists to prevent.
##
## **Two live rows now, cut from three, 2026-09-21.** The three-row shape
## (`8e3b824` onward) folded all seven of v3's `▾ VAULT` rows -- connect/relink,
## note templates, path convention, frontmatter mapping, sync direction,
## missing & orphan notes, create-notes -- into three *labels* over one route,
## every one calling `open_vault_overview()` (`open_for("", 0, "")`). That route
## is unscoped, and `vault_window.gd::_rebuild()` builds `_build_create()` only
## when `scoped`, so the "Create a note from a template…" and "Vault index…"
## rows landed on a panel with no template block and no way to reach one short
## of already having a note linked to the entity you wanted -- known and
## disclosed here for over three weeks rather than fixed.
##
## Owner decision: fold to two rows, not three. The Index (VA-01) is no longer
## one of the two lower rows' problems -- `vault_window.gd::_build_overview()`
## calls `_build_index()` first, so it is the first thing under Search on the
## unscoped panel regardless of which row opened it. The template flow (VA-02)
## needed an actual fix, not just a merge: `vault_window.gd::_build_pick_entity()`
## (new, 2026-09-21) gives the unscoped panel a settlement/province/continent
## picker, and picking any entity re-enters through `open_for()` scoped to it,
## which is what makes `_build_create()` build. Nothing the two removed rows
## promised is gone; both destinations are sections inside the one row below,
## reached by picking an entity rather than by a second and third menu promise
## of a place neither ever actually landed on.
##
## SM-1: the two rows now sit inside World's RECORDS band (between Places… and
## Places without notes…), so the separator that used to open this block is
## gone -- the band's own labelled separator heads them.
func _build_vault_rows(p: PopupMenu) -> void:
	## PC-9 (§3.8/§3.9, M8): Ctrl+Shift+V. Free: no row binds it; Paste is Ctrl+V.
	_live(p, "Markdown vault…", ID_VAULT, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_V)
	p.set_item_tooltip(p.item_count - 1,
		"Connect or re-link a vault folder (any folder of .md files -- Obsidian is one, "
		+ "and nothing here requires it), browse it, attach a settlement, province or "
		+ "continent to a note section, and see every link in this world. Also carries "
		+ "the frontmatter mapping and sync direction, as a per-write choice rather "
		+ "than a global setting: the field-fill picker chooses which derived keys go "
		+ "in, fills only empty ones by default, previews every write, and refuses if "
		+ "the note changed since the preview. Cartalith never rewrites a note's body. "
		+ "The panel itself opens on an index of missing & orphan notes "
		+ "and an Attach-or-create-a-note picker onto any "
		+ "settlement, province or continent, whose New-note-from-a-template block "
		+ "writes Settlements/{name}.md (or the matching folder) from one of your own "
		+ "templates -- Cartalith ships none of its own.")
	## Owner request, 2026-09-21: the file browser gained a raw-text preview
	## and edit panel, and the owner wanted it reachable without attaching a
	## note to an entity first. A second row rather than folding it into
	## `ID_VAULT`'s row, because that one opens the panel *for* an entity
	## picked elsewhere (or the whole link store) and this one opens it for no
	## entity at all -- a different id, per this function's own header on why
	## seven of v3's rows collapsed onto two ids and not seven onto one.
	_live(p, "Browse & edit a note…", ID_VAULT_BROWSE)
	p.set_item_tooltip(p.item_count - 1,
		"Opens the vault panel with no entity scope: pick any note, see its "
		+ "frontmatter and filled-in fields, and preview/edit/write its raw text "
		+ "-- without attaching it to a settlement, province or continent first. "
		+ "Writing refuses and changes nothing if the note was edited outside "
		+ "Cartalith since it was opened here.")

# -- §2.5 Preferences ---------------------------------------------------------

## **Owner specification, 2026-09-07, and it outranks both the canvas and
## `DCC_SHELL_SPEC.md` §2.5** -- recorded here at the call site so the next
## conformance pass does not revert it as an unsourced addition. Owner, on the
## device: *"in the preferences menu we should show what options have been
## selected. For the preferences I'd say make the text of the selected option
## bold in the overview."*
##
## **Per-item bold is not achievable on a `PopupMenu`, and that was measured
## rather than assumed** (`_prefbold_probe.gd`, 4.7.1):
##
## * 25 `set_item_*` methods, and **none** names a font, weight or style.
## * the only per-item properties an instance exposes are `text`, `icon`,
##   `checkable`, `checked`, `id`, `disabled` and `separator`.
## * the only font levers are whole-popup theme overrides --
##   `theme_override_fonts/font` and `font_separator`, plus their sizes -- and
##   a whole-popup bold bolds every row, which is the opposite of the ask.
##
## So the three per-item levers that exist are text, icon and indent. This
## takes **text**, and it takes the *wider* reading of "the overview": the
## parent Preferences row carries its group's current value, so the selection
## is visible **without opening the submenu at all**. The narrower reading --
## bold the selected row inside each submenu -- is the one the engine refuses;
## it would need `PopupMenu` replaced by a custom-drawn list, which is a much
## larger change than an owner sentence authorises.
##
## **Not a new vocabulary**: `GPU acceleration   WebGPU · on` is built three
## screens up by this same `about_to_popup` handler, with exactly this
## separator. This generalises that row's shape to every value group.
##
## `%s` from the submenu, never from a table here: the value shown is the text
## of the submenu's own checked item, so a group whose labels change cannot
## drift from its readout. The alternative -- a `match` over each setting --
## is the "second parameter table" defect this project keeps finding.
const PREF_VALUE_SEP := "   "

## The authored label of each stamped row, keyed by its submenu's node name --
## which is unique and stable, unlike an index into a popup whose row count
## depends on which engine APIs this build has. Captured the first time a row
## is stamped, so re-stamping on the next `about_to_popup` appends to the
## label rather than to the last readout.
var _pref_row_labels := {}

## The text of a group's sole checked item, or `""` when there is not exactly
## one. **Empty is returned rather than a guess**, and the caller omits the
## readout entirely when it gets one: a submenu whose own `about_to_popup`
## refresher has never run may carry no check at all, and rendering that as a
## plausible-looking value is precisely the "no value encoded as a value"
## failure `MISTAKES.md` opens with. Two checked is treated the same way --
## a group that cannot say which one is selected should not claim one.
func _sole_checked_text(sub: PopupMenu, first_group_only := false) -> String:
	var found := ""
	var n := 0
	for j in sub.item_count:
		## PC-9 / finding M7: `AtlasTileSize` holds two radio groups since "LOD levels" was flattened into it
		## as a captioned band. Its readout is the tile size (the first group), as it was before, rather than
		## "" for two checked rows.
		if first_group_only and sub.is_item_separator(j) and n > 0:
			break
		if sub.is_item_separator(j) or not sub.is_item_checked(j):
			continue
		n += 1
		found = sub.get_item_text(j)
	return found if n == 1 else ""

## Walk the Preferences popup's own submenu rows and stamp each with its
## group's current value. Rows with no submenu are untouched -- the check
## items, the dialogs and the actions are not value groups.
##
## Safe to re-run: `_pref_row_labels` holds the authored label, so this is
## idempotent however many times `about_to_popup` fires.
##
## **This cannot disturb the searchable command index.** `command_index.gd`'s
## `_walk_popup()` recurses into a submenu and `continue`s *before* it reads a
## row's text, so a parent row's wording has never been indexed as a command --
## checked at that function rather than assumed, because `MISTAKES.md`'s
## "move a command off the menu bar" row is exactly this hazard one class over.
func _stamp_pref_values(p: PopupMenu) -> void:
	for i in p.item_count:
		var sub_name := p.get_item_submenu(i)
		## Ruling JQ item 1: `Application` is a group of rows, not a value group; its sole checked row (the pop-out
		## switch) would otherwise be stamped onto it as if it were the group's value. Ruling JT item 3: the same for
		## `Performance` (its GPU acceleration tick), and for `Tiles & LOD`, whose rows are themselves value groups.
		if sub_name == "" or sub_name == APP_PREFS_NODE or sub_name == PERF_PREFS_NODE or sub_name == TILES_PREFS_NODE:
			continue
		var sub := p.get_node_or_null(NodePath(sub_name))
		if not (sub is PopupMenu):
			continue
		if not _pref_row_labels.has(sub_name):
			_pref_row_labels[sub_name] = p.get_item_text(i)
		var base: String = _pref_row_labels[sub_name]
		var picked := _sole_checked_text(sub as PopupMenu, sub_name == "AtlasTileSize")
		p.set_item_text(i, base if picked == ""
			else base + PREF_VALUE_SEP + picked)

## Theme and Units -- factored out of `_preferences()` 2026-09-12 so the
## tablet's ☰ overflow can promote both to its own top level
## (`TABLET_UI_SPEC.md` §2.1) while `_preferences()` keeps calling these in
## place for PC/phone, unchanged (`full` true there, the default).
##
## **Split into two functions 2026-09-13, and Theme relocated rather than
## flattened in place.** `Cartalith Tablet.dc.html`'s OVERFLOW ▸ VIEW draws a
## flat row (`it('Toggle theme','theme',{sc:''})`, a direct dark/light flip)
## where Preferences draws a Dark/Light/Follow-system submenu. A first pass
## the same session built the flat row literally in ☰'s VIEW section and
## deleted the submenu outright: `_tabletparity_probe.gd`'s SS13 caught what
## that dropped, because `_preferences(p, false)` -- tablet's OWN nested
## Preferences submenu -- never called this code at all (the old `if full:`
## guard), so ☰'s top-level copy was the ONLY place Theme existed on tablet.
## Deleting it left "Follow system" with no path to select it anywhere in the
## tablet tree, not merely unsearchable -- a real capability loss DS-03
## forbids ("keep everything, reflow only"), not only a cosmetic one. Reverted
## that session (`ID_TABLET_TOGGLE_THEME` freed at 714, see this file's own
## note on it above).
##
## **This time the submenu is not deleted, it MOVES**: `_build_theme_submenu`
## now also runs inside ☰ ▸ Preferences (via `_preferences(p, false, true)`'s
## new third argument, below), so Dark/Light/Follow system stay real, clickable,
## walked `PopupMenu` rows -- `_command_titles()`'s `kind == "menu"` filter
## still finds all three, which is what keeps SS13's per-title occurrence
## count passing without any change to that probe's comparison logic. `☰ ▸
## View`'s own copy of this row is now the flat canvas toggle
## (`ID_TABLET_TOGGLE_THEME`, `_on_toggle_theme()` below), a second, faster
## path onto the same two settings the submenu already exposes -- not a
## replacement for it. `command_index.gd`'s `EXTRAS` carries a "Theme" pointer
## row so a search for the word "theme" itself (which matches none of "Dark" /
## "Light" / "Follow system" / "Toggle theme" by substring) still finds
## something, the same convention `EXTRAS`' own header documents for Journey
## planner -- a real rail node with no menu row of its own to be found by.
## (Refine detail carried the same kind of `EXTRAS` row from 2026-09-05 to
## 2026-09-21, while it too was off the menu bar; Ruling U put it back on a
## real `PopupMenu` row, so `EXTRAS` no longer needs an entry for it.)
##
## Units, below, has no such conflict: its own three real choices (km/mi/nmi)
## stay in a submenu on both compositions (the canvas's own Units row is a
## binary label, but the three-way is a real capability its mock does not
## model, and DS-03 forbids dropping it to match a mock too) -- what tablet's
## copy of THAT row was actually missing is the live value suffix Preferences'
## own row shows, added below, now rewritten to the canvas's own
## `'Units — '+(kilometres|miles)` wording rather than the shared
## `PREF_VALUE_SEP` spacing every other Preferences group uses (Part B,
## 2026-09-13) -- scoped to this one tablet-only stamp, so Preferences' own
## suffix format elsewhere is untouched.
func _build_theme_submenu(p: PopupMenu) -> void:
	## PR-13/PR-14: `DccTheme.LIGHT` was always fully defined -- §11's own
	## light token column -- the blocker was that `DccShell` built every
	## stylebox once at startup with no rebuild path. `DccShell.rebuild_theme()`
	## is that path now, so Light is live rather than disabled, and Follow
	## system (previously absent, §2.5's third choice) resolves the OS
	## preference once through it too.
	_theme_popup = PopupMenu.new()
	_theme_popup.name = "ThemeChoice"
	_theme_popup.add_radio_check_item("Dark", ID_PREF_THEME_DARK)
	_theme_popup.add_radio_check_item("Light", ID_PREF_THEME_LIGHT)
	## **The map does not follow the theme, and nothing said so.**
	## `BUILD_ANSWERS.md:106-107` rules that the canvas deliberately stays dark
	## under Light -- *"a light map is a style preset, not a theme
	## consequence"* -- and the product disclosed it nowhere, so Light read as
	## a half-broken repaint rather than a decision. Verified in the code this
	## session rather than taken from the answer: `viewport_host.gd` contains no
	## `is_dark`, no `rebuild_theme` and no palette reference at all, so the map
	## genuinely cannot follow.
	_theme_popup.set_item_tooltip(1,
		"Repaints the shell chrome. The map canvas stays dark either way -- a light map is a style preset, not a theme consequence. The map's own palette is chosen in CARTO ▸ Style ▸ Look, on the style chips (Antique, Ink, Watercolor, Print) and the Base look beside them.")
	_theme_popup.add_radio_check_item("Follow system", ID_PREF_THEME_SYSTEM)
	if not DisplayServer.is_dark_mode_supported():
		_theme_popup.set_item_disabled(2, true)
		## `DisplayServer.is_dark_mode_supported()` is false.
		_theme_popup.set_item_tooltip(2,
			"This system doesn't report a light/dark preference, so there is nothing for \"Follow system\" to follow here.")
	_refresh_theme_menu()
	_theme_popup.id_pressed.connect(_on_theme_choice)
	_shell.style_popup(_theme_popup)
	p.add_child(_theme_popup)
	p.add_submenu_item("Theme", "ThemeChoice")

## `tablet`: also stamp the canvas's own `'Units — '+value` wording (lower-
## cased value, single spaces around the em dash) onto this row's text on
## every `about_to_popup` -- Part B, 2026-09-13. Deliberately NOT
## `PREF_VALUE_SEP` (three spaces, no dash): that constant is shared with
## every other Preferences group's own suffix and changing it would move all
## of them, which is exactly what Gate B1 forbids.
func _build_units_submenu(p: PopupMenu, tablet: bool = false) -> void:
	## **Real as of 2026-09-02** (PR-15, `OUTSTANDING_WORK.md`). This row was a
	## `_todo` naming five call sites a setting would have to reach before it
	## meant anything -- re-grepped rather than trusted, and the count was
	## wrong: two of the five are real and reachable from here, two more are
	## real but sit in `right_dock.gd`, and the fifth was never built at all.
	##
	## - **Wired**: `viewport_host.gd`'s scale bar and cursor-coordinate
	##   readout, both now going through `DccUnits` (`refresh_scale_bar()`
	##   below repaints the first the instant the radio changes; the second
	##   has no equivalent trigger of its own and picks the new unit up on the
	##   next mouse move over the map, which is most of the time this menu is
	##   reachable at all).
	## - **Still km**: Measure's running total/per-segment lengths and Region
	##   select's km column, both real and both in `right_dock.gd` -- out of
	##   this lane's reach by explicit instruction, not by difficulty. Whoever
	##   next owns that file has `DccUnits.format_adaptive()` /
	##   `format_thousands()` sitting ready.
	## - **Not a wiring gap**: Sculpt's `#sBrushKm` hint (reference 9418,
	##   *"≈ N km radius -- stays this real-world size at any zoom"*) has no
	##   port-side counterpart to convert -- `world_workspace.gd`'s
	##   `_build_brush_globals()` shows brush size in px only, unconditionally.
	##   Building that readout from nothing is a separate job from wiring an
	##   existing one, and is not done here.
	_units_popup = PopupMenu.new()
	_units_popup.name = "UnitsChoice"
	_units_popup.add_radio_check_item(DccUnits.label("km"), ID_PREF_UNITS_KM)
	_units_popup.add_radio_check_item(DccUnits.label("mi"), ID_PREF_UNITS_MI)
	_units_popup.add_radio_check_item(DccUnits.label("nmi"), ID_PREF_UNITS_NMI)
	_refresh_units_menu()
	_units_popup.id_pressed.connect(_on_units_choice)
	_shell.style_popup(_units_popup)
	p.add_child(_units_popup)
	p.add_submenu_item("Units", "UnitsChoice")
	if tablet:
		## The value suffix Preferences shows (`_stamp_pref_values()`, wired
		## only to that popup's own `about_to_popup`) never reached ☰'s copy
		## of this row -- found 2026-09-13. Scoped to just this one item
		## rather than calling `_stamp_pref_values(p)` on the whole overflow
		## popup, which also carries Edit/Assets/Preferences/Window/Help
		## submenu rows `_sole_checked_text()` was never meant to read.
		var units_idx := p.item_count - 1
		p.about_to_popup.connect(func():
			var picked := _sole_checked_text(_units_popup)
			p.set_item_text(units_idx,
				"Units" if picked == "" else "Units — " + picked.to_lower()))

## `Preferences ▸ Handedness` -- the CM-4 residual `OUTSTANDING_WORK.md` left:
## `DccSettings.dominant_hand()`/`set_dominant_hand()` have existed since CM-4
## landed, read by `context_broker.gd`'s tablet touch-hold dock choice
## (§7.1: "the card docks on the side *away from* the dominant hand"), but no
## menu row ever wrote the setting -- it could only ever read back its own
## "right" default. Built the same shape as `_build_units_submenu` right above:
## a two-item radio submenu, no dialog, because the whole choice is binary.
##
## Unconditional in `_preferences()` -- not gated on `full`/`include_theme`
## the way Units/Theme are -- because a tablet is the only device the setting
## does anything on today, and the tablet's own `_preferences(p, false, true)`
## call must still reach this row; gating it on `full` would hide it from the
## one form factor it matters to.
func _build_handedness_submenu(p: PopupMenu) -> void:
	_hand_popup = PopupMenu.new()
	_hand_popup.name = "HandChoice"
	_hand_popup.add_radio_check_item("Left", ID_PREF_HAND_LEFT)
	_hand_popup.add_radio_check_item("Right", ID_PREF_HAND_RIGHT)
	_hand_popup.set_item_tooltip(0,
		"The tablet's touch-hold ring and card dock on the side away from this hand, so the palm does not cover the card. No effect on desktop or phone.")
	_hand_popup.set_item_tooltip(1, _hand_popup.get_item_tooltip(0))
	_refresh_handedness_menu()
	_hand_popup.id_pressed.connect(_on_handedness_choice)
	_shell.style_popup(_hand_popup)
	p.add_child(_hand_popup)
	p.add_submenu_item("Handedness", "HandChoice")

## `Preferences ▸ Stylus` (SH-3/SH-4, Ruling EE -- standard pointer input only: pressure, tilt, hover, touch):
## *Pen draws, finger pans*, then SH-4's pressure curve (Soft / Linear / Firm) and comfortable maximum; SH-5 adds
## its row below. Unconditional, like Handedness:
## a Windows pen reaches the same code. The row stores a preference only (`DccSettings`, never a world's); the
## shell's routing (`ViewportHost._finger_navigates`) reads it, and takes effect once a pen has been seen.
func _build_stylus_submenu(p: PopupMenu) -> void:
	_stylus_popup = PopupMenu.new()
	_stylus_popup.name = "StylusChoice"
	_stylus_popup.add_check_item("Pen draws, finger pans", ID_PREF_PEN_DRAWS)
	_stylus_popup.set_item_tooltip(0,
		"Once a pen has been seen, a finger only moves the map and the pen draws; a finger that lands while the pen is near is ignored as a resting palm. The pen is told from a finger by its input device, which is best-effort. Stored on this device, never in a world.")
	_stylus_popup.add_item("Stylus tester…", ID_PREF_TESTER)
	_stylus_popup.set_item_tooltip(_stylus_popup.item_count - 1,
		"Shows what the pen reports: pressure, tilt, hover, the eraser flag, report rate and device. Reads input only; changes nothing.")
	_stylus_popup.add_check_item("Tilt shapes the brush", ID_PREF_TILT)
	_stylus_popup.set_item_tooltip(_stylus_popup.item_count - 1,
		"Sends the pen's tilt to the paint brush. The engine does not read tilt yet, so this changes nothing visible until it does. Stored on this device.")
	_stylus_popup.add_separator("Pressure curve")
	for row in [["Soft", ID_PREF_CURVE_SOFT], ["Linear", ID_PREF_CURVE_LINEAR], ["Firm", ID_PREF_CURVE_FIRM]]:
		_stylus_popup.add_radio_check_item(String(row[0]), int(row[1]))
		_stylus_popup.set_item_tooltip(_stylus_popup.item_count - 1,
			"How a pen's pressure maps to stroke strength. Linear is the pen as it reports; Soft eases light pressure in; Firm holds back until a harder press. Applies to sculpt and paint with a pen; a mouse or a finger carries no pressure.")
	_stylus_popup.add_separator("Comfortable maximum")
	for row in [["100 % (the pen as it reports)", ID_PREF_MAX_100], ["90 %", ID_PREF_MAX_90], ["80 %", ID_PREF_MAX_80],
			["70 %", ID_PREF_MAX_70], ["60 %", ID_PREF_MAX_60], ["50 %", ID_PREF_MAX_50]]:
		_stylus_popup.add_radio_check_item(String(row[0]), int(row[1]))
		_stylus_popup.set_item_tooltip(_stylus_popup.item_count - 1,
			"The pressure that counts as full strength. If you never press past 70 %, choose 70 % and that press reaches full strength.")
	_stylus_popup.add_separator("Pressure controls")
	for ki in DccSettings.PRESSURE_KINDS.size():
		var kind: String = DccSettings.PRESSURE_KINDS[ki]
		for ci in (DccSettings.PRESSURE_CHOICES[kind] as Array).size():
			var mode: String = DccSettings.PRESSURE_CHOICES[kind][ci]
			_stylus_popup.add_radio_check_item("%s: pressure sets %s" % [kind.capitalize(), mode] if mode != "off"
				else "%s: pressure ignored" % kind.capitalize(), ID_PRESSURE_CTRL_BASE + ki * 3 + ci)
			_stylus_popup.set_item_tooltip(_stylus_popup.item_count - 1,
				"What a pen's pressure does on this tool. Also in the tool's option bar. Stored on this device, never in a world.")
	if DccTheme.is_touch():   ## F19: the Stylo 2 pen link is Android-only (Bluetooth LE through the Kotlin plugin)
		_build_penlink_submenu(_stylus_popup)
	_refresh_stylus_menu()
	_stylus_popup.id_pressed.connect(_on_stylus_choice)
	_shell.style_popup(_stylus_popup)
	p.add_child(_stylus_popup)
	p.add_submenu_item("Stylus", "StylusChoice")

## Ruling EK: Preferences > Stylus > Pen link (Stylo 2). Switches, a status row, and per tool kind one submenu for the
## double tap and one for the slide. Off by default; it has no vibration setting (P6). Built once; the action
## submenus are refilled by `_refresh_penlink_menu` because the pinnable commands come from the user's quick bar.
func _build_penlink_submenu(p: PopupMenu) -> void:
	_penlink_popup = PopupMenu.new()
	_penlink_popup.name = "PenLinkChoice"
	_penlink_popup.add_check_item("Pen link on", ID_PEN_LINK_ON)
	_penlink_popup.set_item_tooltip(0,
		"Listens to the OnePlus Stylo 2 over Bluetooth for its double tap, side slide and battery. Off by default. Switching it on asks for the Nearby devices permission once. Read-only: it never changes the pen's settings or makes it vibrate. Experimental.")
	_penlink_popup.add_item("Status", ID_PEN_STATUS)
	_penlink_popup.set_item_disabled(_penlink_popup.item_count - 1, true)
	_penlink_popup.add_check_item("Flip slide direction", ID_PEN_SLIDE_FLIP)
	_penlink_popup.set_item_tooltip(_penlink_popup.item_count - 1,
		"Which end of the strip raises the value is not known for every pen; flip it here.")
	_penlink_popup.add_check_item("Low-battery notice", ID_PEN_CHIP)
	_penlink_popup.set_item_tooltip(_penlink_popup.item_count - 1,
		"Says so once per session when the pen is at 20 % or lower.")
	_penlink_popup.add_separator("Double tap, by tool kind")
	for kind in DccSettings.PEN_KINDS:
		_add_pen_kind_submenu("tap", String(kind))
	_penlink_popup.add_separator("Side slide, by tool kind")
	for kind in DccSettings.PEN_KINDS:
		_add_pen_kind_submenu("slide", String(kind))
	_penlink_popup.id_pressed.connect(_on_penlink_choice)
	_shell.style_popup(_penlink_popup)
	p.add_child(_penlink_popup)
	p.add_submenu_item("Pen link (Stylo 2)", "PenLinkChoice")

## Adds one submenu of the Pen link popup: the double-tap or slide action for one kind of tool (drawing, placing or
## inspect), registered in `_pen_kind_popups` so the choice handler and probes can find it.
func _add_pen_kind_submenu(what: String, kind: String) -> void:
	var sm := PopupMenu.new()
	sm.name = "Pen_%s_%s" % [what, kind]
	sm.id_pressed.connect(_on_penlink_choice)
	_shell.style_popup(sm)
	_penlink_popup.add_child(sm)
	_pen_kind_popups["%s_%s" % [what, kind]] = sm
	var label: String = {"drawing": "Drawing tools", "placing": "Placing tools", "none": "Inspect"}[kind]
	_penlink_popup.add_submenu_item("%s: %s" % ["Double tap" if what == "tap" else "Slide", label], sm.name)

const _PEN_TAP_LABELS := {"last_tool": "Last tool", "off": "Off", "eraser": "Eraser / lower toggle", "undo": "Undo"}
const _PEN_SLIDE_LABELS := {"brush_size": "Brush size", "off": "Off", "zoom": "Zoom", "year": "Timeline year"}

## Refills the Pen link menu from `DccSettings` and the live link. Reads settings and the facade only.
func _refresh_penlink_menu() -> void:
	if _penlink_popup == null:
		return
	_penlink_popup.set_item_checked(_penlink_popup.get_item_index(ID_PEN_LINK_ON), DccSettings.pen_link_on())
	_penlink_popup.set_item_checked(_penlink_popup.get_item_index(ID_PEN_SLIDE_FLIP), DccSettings.pen_slide_invert())
	_penlink_popup.set_item_checked(_penlink_popup.get_item_index(ID_PEN_CHIP), DccSettings.pen_low_battery_chip())
	var link = _host.get("pen_link") if _host != null else null
	var st := "Needs a OnePlus Stylo 2 on Android" if link == null else String(link.reason())
	if link != null and link.state() == "connected":
		st = "Connected" + ("" if link.battery() < 0 else ", battery %d %%" % link.battery())
	_penlink_popup.set_item_text(_penlink_popup.get_item_index(ID_PEN_STATUS), "Status: " + st)
	var pins: Array = DccSettings.quick_bar_value("bar")
	for ki in DccSettings.PEN_KINDS.size():
		var kind: String = DccSettings.PEN_KINDS[ki]
		var tp: PopupMenu = _pen_kind_popups["tap_" + kind]
		tp.clear()
		var cur := DccSettings.pen_double_tap(kind)
		for a in DccSettings.PEN_TAP_ACTIONS.size():
			var act: String = DccSettings.PEN_TAP_ACTIONS[a]
			tp.add_radio_check_item(String(_PEN_TAP_LABELS[act]), ID_PEN_TAP_BASE + ki * 10 + a)
			tp.set_item_checked(tp.item_count - 1, cur == act)
		for pi in mini(pins.size(), 6):
			var pk := "pin:" + String((pins[pi] as Dictionary).get("k", ""))
			tp.add_radio_check_item("Quick bar: " + String((pins[pi] as Dictionary).get("t", "")), ID_PEN_TAP_BASE + ki * 10 + 4 + pi)
			tp.set_item_checked(tp.item_count - 1, cur == pk)
		var sp: PopupMenu = _pen_kind_popups["slide_" + kind]
		sp.clear()
		var scur := DccSettings.pen_slide(kind)
		for a in DccSettings.PEN_SLIDE_ACTIONS.size():
			var sact: String = DccSettings.PEN_SLIDE_ACTIONS[a]
			sp.add_radio_check_item(String(_PEN_SLIDE_LABELS[sact]), ID_PEN_SLIDE_BASE + ki * 10 + a)
			sp.set_item_checked(sp.item_count - 1, scur == sact)

## Serves Pen link: stores the choice, re-ticks, and tells the facade to start or stop on the switch.
func _on_penlink_choice(id: int) -> void:
	if id == ID_PEN_LINK_ON:
		DccSettings.set_pen_link_on(not DccSettings.pen_link_on())
		var link = _host.get("pen_link") if _host != null else null
		if link != null:
			link.apply_setting()
	elif id == ID_PEN_SLIDE_FLIP:
		DccSettings.set_pen_slide_invert(not DccSettings.pen_slide_invert())
	elif id == ID_PEN_CHIP:
		DccSettings.set_pen_low_battery_chip(not DccSettings.pen_low_battery_chip())
	elif id >= ID_PEN_TAP_BASE and id < ID_PEN_TAP_BASE + 30:
		var ki := (id - ID_PEN_TAP_BASE) / 10
		var a := (id - ID_PEN_TAP_BASE) % 10
		var act := ""
		if a < DccSettings.PEN_TAP_ACTIONS.size():
			act = DccSettings.PEN_TAP_ACTIONS[a]
		else:
			var pins: Array = DccSettings.quick_bar_value("bar")
			if a - 4 < pins.size():
				act = "pin:" + String((pins[a - 4] as Dictionary).get("k", ""))
		DccSettings.set_pen_double_tap(DccSettings.PEN_KINDS[ki], act)
	elif id >= ID_PEN_SLIDE_BASE and id < ID_PEN_SLIDE_BASE + 30:
		var sk := (id - ID_PEN_SLIDE_BASE) / 10
		var sa := (id - ID_PEN_SLIDE_BASE) % 10
		if sa < DccSettings.PEN_SLIDE_ACTIONS.size():
			DccSettings.set_pen_slide(DccSettings.PEN_KINDS[sk], DccSettings.PEN_SLIDE_ACTIONS[sa])
	_refresh_penlink_menu()

## Ticks Preferences ▸ Stylus from `DccSettings`. Reads settings only.
func _refresh_stylus_menu() -> void:
	_refresh_penlink_menu()
	_stylus_popup.set_item_checked(_stylus_popup.get_item_index(ID_PREF_PEN_DRAWS), DccSettings.pen_draws_finger_pans())
	_stylus_popup.set_item_checked(_stylus_popup.get_item_index(ID_PREF_TILT), DccSettings.pen_tilt_to_size())
	var curve := DccSettings.pen_pressure_curve()
	_stylus_popup.set_item_checked(_stylus_popup.get_item_index(ID_PREF_CURVE_SOFT), curve == "soft")
	_stylus_popup.set_item_checked(_stylus_popup.get_item_index(ID_PREF_CURVE_LINEAR), curve == "linear")
	_stylus_popup.set_item_checked(_stylus_popup.get_item_index(ID_PREF_CURVE_FIRM), curve == "firm")
	for ki in DccSettings.PRESSURE_KINDS.size():
		var pk: String = DccSettings.PRESSURE_KINDS[ki]
		for ci in (DccSettings.PRESSURE_CHOICES[pk] as Array).size():
			_stylus_popup.set_item_checked(_stylus_popup.get_item_index(ID_PRESSURE_CTRL_BASE + ki * 3 + ci),
				DccSettings.pressure_control(pk) == DccSettings.PRESSURE_CHOICES[pk][ci])
	var pmax := DccSettings.pen_pressure_max()
	for k in StylusInput.PRESSURE_MAX_CHOICES.size():
		_stylus_popup.set_item_checked(_stylus_popup.get_item_index(ID_PREF_MAX_100 + k),
			is_equal_approx(StylusInput.PRESSURE_MAX_CHOICES[k], pmax))

## Serves Preferences ▸ Stylus: stores the toggled preference, re-ticks, and tells the map host so the pan latch
## follows at once. An unknown id is ignored.
func _on_stylus_choice(id: int) -> void:
	match id:
		ID_PREF_PEN_DRAWS:
			DccSettings.set_pen_draws_finger_pans(not DccSettings.pen_draws_finger_pans())
		ID_PREF_TESTER:
			StylusTester.open_in_window(_host)
			return
		ID_PREF_TILT:
			DccSettings.set_pen_tilt_to_size(not DccSettings.pen_tilt_to_size())
		ID_PREF_CURVE_SOFT:
			DccSettings.set_pen_pressure_curve("soft")
		ID_PREF_CURVE_LINEAR:
			DccSettings.set_pen_pressure_curve("linear")
		ID_PREF_CURVE_FIRM:
			DccSettings.set_pen_pressure_curve("firm")
		_:
			if id >= ID_PRESSURE_CTRL_BASE and id < ID_PRESSURE_CTRL_BASE + 9:
				var pk2: String = DccSettings.PRESSURE_KINDS[(id - ID_PRESSURE_CTRL_BASE) / 3]
				DccSettings.set_pressure_control(pk2, DccSettings.PRESSURE_CHOICES[pk2][(id - ID_PRESSURE_CTRL_BASE) % 3])
				_refresh_stylus_menu()
				return
			if id < ID_PREF_MAX_100 or id > ID_PREF_MAX_50:
				return
			DccSettings.set_pen_pressure_max(StylusInput.PRESSURE_MAX_CHOICES[id - ID_PREF_MAX_100])
	_refresh_stylus_menu()
	if _host != null and _host.viewport != null and _host.viewport.has_method("refresh_stylus_mode"):
		_host.viewport.refresh_stylus_mode()

## The tooltip every UI-scale row carries unless the PC disables it (`_refresh_ui_scale_menu`).
func _ui_scale_tip() -> String:
	return "Scales the whole interface. Stored on this device, never in a world. At 100 % a screen of 900 dp or more of shortest width uses the tablet layout." if DccTheme.is_touch() 			else "Scales the whole interface. Follow Windows uses the display scale set in Windows for this screen; a percentage chosen here overrides it. Stored on this computer, never in a world."

## MS-1 S5: each UI-scale menu id's factor (spec §3.6's four values, `DccSettings.UI_SCALES`).
const _UI_SCALE_IDS := {930: 1.0, 931: 1.25, 932: 1.5, 933: 2.0}

## `Preferences ▸ UI scale` (MS-1 S5, `MOBILE_SHELL_MS1_SPEC.md` §3.6): a four-item radio submenu built the
## way Handedness is. It was touch builds only until Ruling JJ (below; MQ-4's "the PC gets no UI scale" is
## superseded for the desktop). **On the phone the row is drawn
## disabled with its reason** (MQ-3 (a)): phones follow Android's Display size until the phone layout
## reflows below 412 dp (MS-2 to MS-6). On the tablet a choice is stored and re-runs the shell's class
## question and unit (`DccShell.ui_scale_changed()`).
##
## **The one exception is a phone that holds a stored scale other than 100 %** (OnePlus Pad 3, measured
## 2026-11-09: stored 200 % x density 2.225 = 539 dp of shortest width, so the 13-inch tablet booted the
## phone shell by `DccTheme.classify()`'s design, Ruling EG's 900 dp line over density x scale). There the
## row used to be disabled, which left the user no way back to 100 % and so no way back to the tablet:
## a trap, not a rule. With a non-default scale stored the radio choices are live on the phone too, and a
## choice re-runs the class question exactly as on the tablet (`ui_scale_changed()`), so 100 % crosses back
## to the tablet shell when the screen's density says it is one. At 100 % on a real phone the row stays
## disabled, unchanged. Never hide or disable the only control that can undo a stored setting.
##
## **Ruling JJ (owner, 2026-12-07) brings the row to the PC**, with a first radio choice, "Follow Windows (N %)",
## ticked while no scale is stored: the PC then renders at Windows' display scale (`DccShell._os_ui_scale()`), and a
## stored percentage overrides it. Applied live on the PC (`DccShell._desktop_unit_changed()`); no class can change.
func _build_ui_scale_submenu(p: PopupMenu) -> void:
	if DccTheme.is_phone() and is_equal_approx(DccSettings.ui_scale(), 1.0):
		p.add_item("UI scale", ID_PREF_UI_SCALE_100)
		var idx := p.item_count - 1
		p.set_item_disabled(idx, true)
		p.set_item_tooltip(idx, "Phones follow Android's Display size setting until the phone layout reflows below 412 dp.")
		return
	_ui_scale_popup = PopupMenu.new()
	_ui_scale_popup.name = "UiScaleChoice"
	if not DccTheme.is_touch():
		_ui_scale_popup.add_radio_check_item("Follow Windows", ID_PREF_UI_SCALE_OS)
	_ui_scale_popup.add_radio_check_item("100 %", ID_PREF_UI_SCALE_100)
	_ui_scale_popup.add_radio_check_item("125 %", ID_PREF_UI_SCALE_125)
	_ui_scale_popup.add_radio_check_item("150 %", ID_PREF_UI_SCALE_150)
	_ui_scale_popup.add_radio_check_item("200 %", ID_PREF_UI_SCALE_200)
	_refresh_ui_scale_menu()
	_ui_scale_popup.about_to_popup.connect(_refresh_ui_scale_menu)   ## the window may have been resized since it was built
	_ui_scale_popup.id_pressed.connect(_on_ui_scale_choice)
	_shell.style_popup(_ui_scale_popup)
	p.add_child(_ui_scale_popup)
	p.add_submenu_item("UI scale", "UiScaleChoice")

## TR-4: Preferences ▸ Diagnostic trace ▸ Off / Info / Debug. Off by default; the choice is stored per device
## (`DccSettings.trace_level()`) and applied at once (`_apply_trace_level`). The log holds timings and sizes only
## (`cartalith-trace` accepts no free text), in `user://logs/`.
func _build_trace_submenu(p: PopupMenu) -> void:
	_trace_popup = PopupMenu.new()
	_trace_popup.name = "TraceChoice"
	_trace_popup.add_radio_check_item("Off", ID_PREF_TRACE_OFF)
	_trace_popup.add_radio_check_item("Info (stage and job timings)", ID_PREF_TRACE_INFO)
	_trace_popup.add_radio_check_item("Debug (finer records)", ID_PREF_TRACE_DEBUG)
	for i in 3:
		_trace_popup.set_item_tooltip(i, "Writes a timing log to the app's logs folder to help find slow steps. Only operation names, sizes and times are written: never a note, a prompt, a key or a path. Off by default; stored on this device, never in a world.")
	_refresh_trace_menu()
	_trace_popup.id_pressed.connect(_on_trace_choice)
	_shell.style_popup(_trace_popup)
	p.add_child(_trace_popup)
	p.add_submenu_item("Diagnostic trace", "TraceChoice")

## Ticks Preferences ▸ Diagnostic trace from `DccSettings.trace_level()`.
func _refresh_trace_menu() -> void:
	if _trace_popup == null:
		return
	var lv := DccSettings.trace_level()
	_trace_popup.set_item_checked(0, lv == "")
	_trace_popup.set_item_checked(1, lv == "info")
	_trace_popup.set_item_checked(2, lv == "debug")

## Serves Preferences ▸ Diagnostic trace: stores the level, ticks, and starts or stops the trace now.
func _on_trace_choice(id: int) -> void:
	var lv: String
	match id:
		ID_PREF_TRACE_OFF: lv = ""
		ID_PREF_TRACE_INFO: lv = "info"
		ID_PREF_TRACE_DEBUG: lv = "debug"
		_: return
	DccSettings.set_trace_level(lv)
	_refresh_trace_menu()
	apply_trace_level(lv)

## Switches the trace to `level` (`""` off) without a restart. Static so Reset to default settings reuses it.
static func apply_trace_level(level: String) -> void:
	Trace.stop()
	if level != "":
		Trace.start(level, ProjectSettings.globalize_path("user://logs"))

## `Preferences ▸ Text size` (owner request 2026-12-07): a five-item radio submenu, 90 / 100 / 115 / 130 / 150 %, built the way
## UI scale is but offered on every form (a phone and a PC want bigger type as much as a tablet does). It scales fonts only:
## UI scale scales every dimension and stays touch-only. Stored per user (`DccSettings.text_size()`), applied live
## through `DccShell.apply_text_size()`; the rows are `DccSettings.TEXT_SIZES` in order, never a literal list here.
func _build_text_size_submenu(p: PopupMenu) -> void:
	_text_size_popup = PopupMenu.new()
	_text_size_popup.name = "TextSizeChoice"
	for i in DccSettings.TEXT_SIZES.size():
		_text_size_popup.add_radio_check_item("%d %%" % roundi(DccSettings.TEXT_SIZES[i] * 100.0), ID_PREF_TEXT_SIZE_FIRST + i)
		_text_size_popup.set_item_tooltip(i, "Makes the interface's text smaller or larger without resizing the rest (UI scale does that). Stored on this device, never in a world.")
	_refresh_text_size_menu()
	_text_size_popup.id_pressed.connect(_on_text_size_choice)
	_shell.style_popup(_text_size_popup)
	p.add_child(_text_size_popup)
	p.add_submenu_item("Text size", "TextSizeChoice")

## Ticks Preferences ▸ Text size from `DccSettings.text_size()`. Reads settings only.
func _refresh_text_size_menu() -> void:
	if _text_size_popup == null:
		return
	var v := DccSettings.text_size()
	for i in _text_size_popup.item_count:
		_text_size_popup.set_item_checked(i, is_equal_approx(DccSettings.TEXT_SIZES[i], v))

## Serves Preferences ▸ Text size: stores the factor, re-ticks, and applies it to the whole tree now. An unknown id is ignored.
func _on_text_size_choice(id: int) -> void:
	var i := id - ID_PREF_TEXT_SIZE_FIRST
	if i < 0 or i >= DccSettings.TEXT_SIZES.size():
		return
	DccSettings.set_text_size(DccSettings.TEXT_SIZES[i])
	_refresh_text_size_menu()
	if _shell != null and _shell.has_method("apply_text_size"):
		_shell.apply_text_size()

## Ticks Preferences ▸ UI scale from `DccSettings.ui_scale()`. Reads settings only. On the PC (Ruling JJ) "Follow
## Windows" is ticked while nothing is stored, and its label carries the scale Windows reports now; a percentage row is
## ticked only for a stored choice, never for the 1.0 that `ui_scale()` answers when unset.
func _refresh_ui_scale_menu() -> void:
	if _ui_scale_popup == null:   ## not built: the phone's disabled row
		return
	var follow := not DccTheme.is_touch() and not DccSettings.has_ui_scale()
	var v := DccSettings.ui_scale()
	for i in _ui_scale_popup.item_count:
		var id := _ui_scale_popup.get_item_id(i)
		if id == ID_PREF_UI_SCALE_OS:
			_ui_scale_popup.set_item_tooltip(i, _ui_scale_tip())
			_ui_scale_popup.set_item_checked(i, follow)
			if _shell != null and _shell.has_method("_os_ui_scale"):
				_ui_scale_popup.set_item_text(i, "Follow Windows (%d %%)" % roundi(float(_shell._os_ui_scale()) * 100.0))
		else:
			_ui_scale_popup.set_item_checked(i, not follow and is_equal_approx(float(_UI_SCALE_IDS[id]), v))
			## Ruling JJ leftovers: on the PC a choice that would leave the window under the layout's floor is
			## disabled with its reason (`DccShell._desktop_max_scale`); the tick still shows a stored choice.
			var too_big := not DccTheme.is_touch() and _shell != null and _shell.has_method("_desktop_max_scale") 				and float(_UI_SCALE_IDS[id]) > float(_shell._desktop_max_scale()) + 0.001
			_ui_scale_popup.set_item_disabled(i, too_big)
			_ui_scale_popup.set_item_tooltip(i, ("Too large for this window: the layout needs at least %d x %d units, and this window would leave %d x %d. Make the window larger, or choose a smaller scale." % [
				int(_shell.DESKTOP_MIN_UNITS.x), int(_shell.DESKTOP_MIN_UNITS.y),
				int(_shell._host_px().x / float(_UI_SCALE_IDS[id])), int(_shell._host_px().y / float(_UI_SCALE_IDS[id]))]) if too_big else _ui_scale_tip())

## Serves Preferences ▸ UI scale: stores the scale, re-ticks, and asks the shell to re-apply its unit. An
## unknown id is ignored.
func _on_ui_scale_choice(id: int) -> void:
	if id == ID_PREF_UI_SCALE_OS:
		DccSettings.clear_ui_scale()
	elif not _UI_SCALE_IDS.has(id):
		return
	else:
		DccSettings.set_ui_scale(float(_UI_SCALE_IDS[id]))
	_refresh_ui_scale_menu()
	if _shell != null and _shell.has_method("ui_scale_changed"):
		_shell.ui_scale_changed()

## Ticks Preferences ▸ Handedness from `DccSettings.dominant_hand()` (item 0 left, item 1
## right). Reads settings only; storing the hand is `_on_handedness_choice`'s job.
func _refresh_handedness_menu() -> void:
	if _hand_popup == null:   ## F19: not built on a pointer build
		return
	var hand := DccSettings.dominant_hand()
	_hand_popup.set_item_checked(0, hand == "left")
	_hand_popup.set_item_checked(1, hand == "right")

## Serves Preferences ▸ Handedness: stores "left" or "right" in `DccSettings` and
## re-ticks. An unknown id is ignored. It stores a preference only; consumers read it.
func _on_handedness_choice(id: int) -> void:
	var hand: String
	match id:
		ID_PREF_HAND_LEFT: hand = "left"
		ID_PREF_HAND_RIGHT: hand = "right"
		_:
			return
	DccSettings.set_dominant_hand(hand)
	_refresh_handedness_menu()

## `full=false` on the tablet omits Units (and, unless `include_theme` says
## otherwise, Theme too), both of which the ☰ overflow promotes elsewhere:
## Units to its own top-level submenu (unchanged position, `TABLET_UI_SPEC.md`
## §2.1's "Units — kilometres/miles" row) and Theme to a flat top-level
## "Toggle theme" action PLUS this same submenu, nested one level deeper under
## ☰ ▸ Preferences -- see `_build_theme_submenu()`'s own header for why Theme,
## unlike Units, keeps a submenu copy reachable from inside Preferences on
## tablet as well.
##
## `include_theme`: added 2026-09-13 so `_overflow()` can ask for Theme alone
## without Units, which already has its own top-level home and would
## duplicate if built again here. PC/phone never pass it -- `full=true`
## already covers both, unchanged.
## Preferences' own "Keyboard shortcuts…" (the editable ShortcutsDialog,
## `ID_PREF_SHORTCUTS`) stays here even on tablet: it is a different id and a
## different capability from Help's read-only row, which is what the ☰
## overflow's plain "Shortcuts…" promotes instead -- so nothing is duplicated.
## `full=true` (the default, PC/phone's only call) is byte-for-byte the
## original single-body function.
func _preferences(p: PopupMenu, full: bool = true, include_theme: bool = false) -> void:
	## `use_gpu` is a plain entry in the engine's own flat parameter table
	## (`params.rs`) -- `bridge.param_set("use_gpu", ...)` is the whole
	## mechanism, identical to every slider in the Generation Pipeline. It was
	## shipped disabled here on the mistaken assumption that it needed its own
	## binding; it does not, and disabling a control that already works is
	## worse than the gap it was meant to be honest about.
	##
	## Its boot default is OFF on every device (Ruling HP; `EngineBridge.default_gpu_on`), the
	## same as `WorldParams::default()`, which stays `false` in
	## Rust so golden-parity tests keep pinning the CPU path exactly as
	## `GPU_LAYER_INTEGRATION_SCOPE.md` requires. The tooltip below is the
	## "honest 'this may produce a different world' messaging" that same
	## document says a GPU toggle needs before it can be user-facing at all
	## (`DECISIONS.md` §7c: GPU-path noise is genuinely different, not
	## tolerance-different, for the same seed).
	_gpu_pref_rows.clear()
	_gpu_pref_tips.clear()
	## **The five bands are §2.5's own five groups**, drawn as the canvas draws
	## a group inside a menu: a labelled band, `font:9px 'IBM Plex Mono';
	## letter-spacing:.18em;color:#5f6468`. No artboard draws Preferences open,
	## so the *names* come from §2.5's table and the *treatment* from the three
	## menus that are drawn (File's `STORAGE LOCATIONS`, Assets' `ACTIVE PACK`/
	## `EDIT`/`BATCH`/`BUILD`, Data's `IMPORT`/`EXPORT`/`SOURCES`/`VALIDATION`).
	## Until now this menu had four unlabelled rules for five groups -- Tiles &
	## LOD and Memory shared one band, so `Tiled LOD` and `Undo history` read as
	## the same subject.
	## Ruling JT item 3 (owner, 2026-12-08): the PERFORMANCE band's eight rows (GPU acceleration, its status readout,
	## Devices, Multi-GPU mode, CPU worker threads, VRAM budget, Fallback when VRAM full, Try the GPU again) live in a
	## `Performance` submenu, so Preferences fits at 1280x720 and on the tablet without scrolling -- the same move as
	## the APPLICATION band's (Ruling JQ item 1, `APP_PREFS_NODE`). Every row keeps its id, so its accelerator, its
	## `CommandIndex` row (`_walk_popup` recurses under the same "Preferences" group), its quick-bar `pin_key`
	## ("menu:<id>") and the action catalogue are unchanged. `_on_preferences` is bound to this popup too, so the GPU
	## check row's tick and its readout are rewritten in the popup that holds them; the busy gating and the retry row's
	## refresh moved with the rows into this popup's own `about_to_popup`. Must never move a row's id or add a second
	## copy of a row at the top level.
	var perf := PopupMenu.new()
	perf.name = PERF_PREFS_NODE
	_shell.style_popup(perf)
	perf.add_check_item("GPU acceleration", ID_PREF_GPU)
	var gpu_idx := perf.item_count - 1
	perf.set_item_checked(gpu_idx, bool(_bridge.param_get("use_gpu")))
	perf.set_item_tooltip(gpu_idx, GPU_TOGGLE_TIP)
	## F7 (owner, 2026-11-21: "GPU support seems completely removed on PC"): the toggle's
	## own row only carried a backend that stayed blank until Devices was opened, and
	## which kernels run lived in a tooltip. This line says it outright, from the run.
	var gpu_status_idx := _readout(perf, _gpu_status_text(), GPU_TOGGLE_TIP)
	## Every row in this group reaches a `WorldGen` `#[func]`, and a generation
	## in flight holds that object mutably borrowed on its worker thread --
	## reaching it anyway is the `Gd<T>::bind() failed, already bound` failure
	## `engine_bridge.gd`'s multi-GPU block documents. The bridge refuses those
	## calls; this is where the refusal is made visible, because a control that
	## silently no-ops is exactly what this file's own honesty rule forbids.
	perf.about_to_popup.connect(func():
		var use_gpu := bool(_bridge.param_get("use_gpu"))
		perf.set_item_checked(gpu_idx, use_gpu)
		perf.set_item_text(gpu_status_idx, _gpu_status_text())
		## §2.5: "Toggle + backend readout (`WebGPU · on`)." The row carried no
		## backend at all. See `_active_backend()` for why it can be blank.
		var backend := _active_backend()
		perf.set_item_text(gpu_idx, "GPU acceleration" if backend == ""
			else "GPU acceleration   %s · %s" % [backend, "on" if use_gpu else "off"])
		var busy := _bridge.gpu_settings_locked()
		var why := "A generation is running. Every setting in this group takes effect on the next generate anyway, and the engine object belongs to the worker thread until this one finishes."
		perf.set_item_disabled(gpu_idx, busy)
		perf.set_item_tooltip(gpu_idx, why if busy else GPU_TOGGLE_TIP)
		for i in _gpu_pref_rows.size():
			var row: int = _gpu_pref_rows[i]
			if row < perf.item_count:
				perf.set_item_disabled(row, busy)
				perf.set_item_tooltip(row, why if busy else _gpu_pref_tips[i])
		_refresh_gpu_retry_row(perf)
		_stamp_pref_values(perf))
	## PR-01/PR-02/PR-04/PR-05: the four §2.5 Performance rows the engine now
	## backs. Each is a submenu rather than a dialog -- every one of them is a
	## small fixed choice, and a modal for four radio lists would be more
	## chrome than content.
	if _bridge.gpu_api:
		_build_gpu_devices_menu(perf)
		_build_gpu_mode_menu(perf)
	else:
		## `WorldGen.gpu_enumerate_devices` missing -- this build predates the multi-GPU API.
		_todo(perf, "Devices", "This version of the app can't do that yet -- an update is needed to add it.")
		_todo(perf, "Multi-GPU mode", "Same.")
	if _engine_has("set_cpu_thread_count") and _engine_has("cpu_logical_core_count"):
		_build_cpu_threads_menu(perf)
	else:
		## `WorldGen.set_cpu_thread_count` missing -- this build predates the CPU worker-thread API.
		_todo(perf, "CPU worker threads",
			"This version of the app can't do that yet -- an update is needed to add it.")
	if _bridge.gpu_api:
		_build_gpu_vram_menu(perf)
		_build_gpu_fallback_menu(perf)
	else:
		_todo(perf, "VRAM budget", "Not available in this version of Cartalith.")
		_todo(perf, "Fallback when VRAM full", "Same.")
	## `cartalith-gpu`'s own `multi.rs::clear_readback_failures()`, whose doc
	## asks for exactly this row: *"for a 'try the GPU again' affordance after
	## the user changes something (a driver update, a smaller world) that might
	## make it work."* A failed readback records that grid size against the
	## adapter and every later dispatch at that size or larger is refused
	## (`cartalith-gpu/src/lib.rs:1217 multi::readback_failure_cells` decides,
	## recorded at `:1240 multi::note_readback_failure`) -- for the rest of
	## the session, with no way back short of restarting the app.
	_build_gpu_retry_row(perf)
	perf.id_pressed.connect(_on_preferences.bind(perf))
	p.add_child(perf)
	p.add_submenu_item("Performance", PERF_PREFS_NODE)
	## Rows that stay at the top level and still need a fresh tooltip or text on every popup.
	p.about_to_popup.connect(func():
		if _undo_pref_row >= 0 and _undo_pref_row < p.item_count:
			p.set_item_tooltip(_undo_pref_row, _undo_pref_tip())
		_refresh_quality_row(p)
		_refresh_working_set_row(p)
		_stamp_pref_values(p))
	p.add_separator("GRAPHICS")

	## Render quality is real: the engine ships named tiers and recommends one.
	_quality_popup = PopupMenu.new()
	_quality_popup.name = "QualityTiers"
	var tiers := _bridge.quality_tiers()
	var current := _bridge.quality_tier()
	for i in tiers.size():
		## Capitalised for the eye: the engine's tier names are lower case ("quality"), and the Preferences row stamps the
		## checked row's text after its own label, which read "Render quality   quality" on the Pad 2026-12-14
		## (`m01_prefs`). The id is the tier's index (`_on_quality`), never this text, so the engine's name is untouched.
		_quality_popup.add_radio_check_item(String(tiers[i]).capitalize(), ID_LIST_QUALITY + i)
		_quality_popup.set_item_checked(i, tiers[i] == current)
	_quality_popup.id_pressed.connect(_on_quality)
	_shell.style_popup(_quality_popup)
	p.add_child(_quality_popup)
	p.add_submenu_item("Render quality", "QualityTiers")
	_quality_pref_row = p.item_count - 1
	_refresh_quality_row(p)

	## IA-3 (Q5): "Anti-aliasing · anisotropy" (a `_todo`: no sample-count or anisotropy setting is built for the 3D
	## view) left the menu; it is an `OUTSTANDING_WORK.md` row now.
	## Live since 2026-09-03, and this row's `_todo` was false the moment it
	## shipped: it read *"the renderer is sRGB-only end to end: render.rs writes
	## 8-bit sRGB bytes and nothing carries a colour space through to the
	## texture"*, and every clause of that became untrue in the same session.
	## `render::apply_color_space` runs as the last stage of
	## `build_color_texture`, and `WorldGen::color_space` carries it.
	##
	## Two of SS2.5's three rows, not three: sRGB and Display P3 are display
	## devices and **linear is a working space**, which `GUI_GAP_REGISTER.md`
	## §7.6 records as a distinction that "would be a category error that becomes
	## very expensive to unpick later" if one dropdown served both. Linear is
	## additionally unshippable at this depth -- Godot's own `srgb_to_linear`
	## doc says 8-bit formats "are not suitable for storing linearly encoded
	## values", and `render.rs` composites into a `u8` RGB buffer.
	##
	## The control itself lives in CARTO ▸ COLOURS beside the grade, because it
	## is a per-session display setting rather than a saved preference; this
	## entry points at it rather than duplicating it.
	## `_signpost`, not `_todo`: this is not an unavailable command, and
	## `_todo` here would make `command_index.gd` count a shipped feature as
	## missing -- the exact confusion `_readout`'s own doc records.
	##
	## **The destination reads `CARTO`, corrected 2026-09-07.** It said
	## *"Render ▸ Colours ▸ Colour management"*, and **there is no RENDER
	## domain**: `DccShell.DOMAINS` is World / Civilization / Cartography, and
	## `dcc_shell.gd` records the merge in two doc blocks -- above `DOMAINS`
	## itself and above the phone tab bar's own list -- both naming it as an
	## owner decision of 2026-08-20 (`RenderWorkspace` is composed into
	## `cartography_workspace.gd`, which builds this control's home as
	## `DccWidgets.category(self, "Colours", categories)` -> `build_colours_into`
	## -> `_build_color_management`). A signpost that names a rail button the
	## shell does not draw sends the reader looking for a domain that was
	## removed -- and the *"The control itself lives in CARTO ▸ COLOURS"*
	## sentence in this same comment block already said so. `CARTO`
	## rather than `Cartography` because that is the string the rail draws
	## (`dcc_shell.gd` renders `String(d.rail).to_upper()`).
	_signpost(p, "Colour management — CARTO ▸ Colours ▸ Colour management")
	_build_h3d_menu(p)
	_build_d3d_menu(p)
	## IA-3 (Q5): "3D viewport defaults" (a `_todo`: detail and light were not wired; relief exaggeration is 3D height
	## above) left the menu. Since 3D-4 the light is the 3D card's LIGHT row and the phone MAP sheet's (`View3D.
	## set_light_az`, remembered per install by `DccSettings.view3d_light_az`); detail is still unwired.
	## Live since 2026-08-30. The reason that stood here identified its own fix
	## exactly -- *"what is missing is only the project-level default store
	## those per-layer values would seed from -- a settings key, not new
	## rendering"* -- and then left it unbuilt. `DccSettings.lighting_defaults()`
	## is that key; the four values are `render.rs` tunables the engine has
	## bound all along.
	##
	## Applied on a fresh Generate only, NOT on opening a project: a save
	## carries its own `appearance.json` slot (`project_bridge.rs:92`), and
	## overwriting a loaded world's lighting with a preference would be this
	## menu destroying data on the user's behalf. `app.gd`'s
	## `_apply_lighting_defaults()` carries that reasoning at the call site.
	_build_lighting_menu(p)
	## §2.5 Graphics, and `BUILD_ANSWERS.md` §3's own destination for the
	## phone's 2D/3D FAB toast -- which had nowhere real to point. (Since 3D-1
	## the FAB is real, as the navpad's `3D` pill, and it opens the 3D view
	## instead of toasting here.)
	##
	## **The same shape as the lighting rig above, for the same reason.** `exag`
	## is a `render.rs` tunable the engine has bound all along and
	## `render_workspace.gd` already renders live per world; what was missing is
	## only the project-level default a fresh Generate starts from, which is a
	## settings key rather than new rendering. The 3D view does not read it:
	## this is the 2D relief the hillshade is computed from, exactly as the
	## reference's own Relief slider was, and the 3D view's vertical scale
	## defaults to true scale instead (Ruling CT; `View3D.VERTICAL_EXAGGERATION_DEFAULT`).
	_build_relief_exag_menu(p)
	## F31 (owner findings 2026-11-21): Town look and Marker style moved out of Preferences into CARTO ▸ Style
	## (`render_workspace.gd::_build_town_and_markers`); the one setting store (`DccSettings.city_look()` /
	## `marker_style()`) is unchanged; IA-3 removed Assets ▸ Marker style, its second door.
	## Owner follow-up to Ruling JT item 3 (2026-12-08): Preferences still scrolled at UI scale 150 % (desktop 1600 x 900 by
	## 2 px, tablet 1700 x 1000 by 117 px). The TILES & LOD band (a heading and four submenu rows) moves into one
	## `Tiles & LOD` submenu, the same move as `Application` and `Performance`: five rows become one. Each builder
	## below takes its parent popup as an argument and keeps its own node name, id and refresher, so `CommandIndex`
	## (which recurses under "Preferences"), the quick-bar pin keys and the accelerators are unchanged; the value
	## suffix each row stamps (`Tiled LOD · Auto on zoom`) is stamped on `t`'s own `about_to_popup`. Must never move a
	## row's id or leave a second copy of one at the top level.
	var t := PopupMenu.new()
	t.name = TILES_PREFS_NODE
	_shell.style_popup(t)
	## **§2.5's Tiles & LOD group is four items, and this menu shipped all four
	## behind one disabled row** reading `Tiled LOD · tile size · LOD level ·
	## chunk debug`. That row was scrupulously honest about what was missing and
	## wrong about the shape: two of the four are real. `atlas_tile_size()` /
	## `atlas_set_tile_size()` have been on the bridge since the atlas landed
	## and the row itself said "nothing in Preferences calls it"; the chunk-debug
	## overlay was fully built and sitting under `Help ▸ LOD debug`. Folding a
	## live control in with a gap is how a built thing stays unreachable, which
	## is the defect class `PARITY_AUDIT.md` §23 exists for. Split here into
	## §2.5's own four rows, each carrying its own status.

	## §2.5: "Tiled LOD — `auto on zoom` (default) · `manual`. Replaces
	## #lodAutoChk." Live since 2026-08-30.
	##
	## The reason that stood here was accurate and stopped one step early: there
	## WAS no public suppressor, so a manual row "would be the second half of a
	## radio pair that does nothing". The missing half was three functions on
	## `ViewportHost`, not a design problem.
	##
	## **Manual ships with its own way in, and that is not optional.** The
	## reference gates only the WHEEL handler on `state.lodAuto` (line 13986)
	## and keeps `enterLodFromView` as the explicit route; a suppressor without
	## one would make deep detail unreachable, which is worse than not offering
	## the choice at all. `Enter deep detail now` is that route, and it reports
	## when the camera is not far enough in rather than appearing inert.
	_build_tiled_lod_menu(t)

	_build_atlas_tiles_menu(t)
	_build_atlas_cache_menu(t)
	## §2.5 puts the chunk-debug overlay in **this** group. It was built under
	## `Help ▸ LOD debug`, on the stated reasoning that "this shell has no Atlas
	## panel" and a developer overlay belongs beside `Generation info…`. The
	## first half stopped being true one row above this line; the second is a
	## preference for Help over the spec, and `CLAUDE.md`'s own rule is that an
	## owner decision or the newer canvas wins over the shell's improvisation.
	## Moved, not duplicated -- Help no longer carries it.
	_build_lod_debug_submenu(t)
	t.about_to_popup.connect(func(): _stamp_pref_values(t))
	p.add_child(t)
	p.add_submenu_item("Tiles & LOD", TILES_PREFS_NODE)
	## PR-11, live. §2.5 asked for a depth control; the engine's bound is a
	## **byte budget** rather than a step count, because one height field is
	## 16 MB at 2048² and 256 MB at 8192² -- a flat "5 deep" would commit to
	## 1.25 GB of undo buffer on the largest world this shell offers. The
	## step count (5, the reference's own `MAX_UNDO`) is still the ceiling;
	## the budget is what actually binds on a big world. Rows are budgets,
	## and each shows how many steps that buys at the current resolution,
	## which is the honest way to present a bound whose depth is
	## resolution-dependent (`undo.rs`).
	p.add_separator("MEMORY")
	_undo_budget_popup = PopupMenu.new()
	_undo_budget_popup.name = "UndoBudget"
	for i in UNDO_BUDGETS_MB.size():
		_undo_budget_popup.add_radio_check_item("%d MB" % UNDO_BUDGETS_MB[i], ID_LIST_UNDO_BUDGET + i)
	_undo_budget_popup.add_separator()
	_undo_budget_popup.add_item("Clear undo history now", ID_PREF_UNDO_CLEAR)
	_undo_budget_popup.id_pressed.connect(_on_undo_budget)
	_undo_budget_popup.about_to_popup.connect(_refresh_undo_budget_menu)
	## Refreshed at build time as well as on `about_to_popup`, matching the
	## atlas pattern this file already cites as its model. Two reasons, and
	## the second is new: `CommandIndex` needs the rows populated before the
	## submenu is ever opened, and so does `_stamp_pref_values()` -- a group
	## with no check yet shows no value at all, by design, so a group whose
	## refresher only ever runs on open would read as having no setting.
	## Measured by `_prefvalue_probe.gd`: 8 of 15 groups carried a value
	## before these three calls existed.
	_refresh_undo_budget_menu()
	_shell.style_popup(_undo_budget_popup)
	p.add_child(_undo_budget_popup)
	p.add_submenu_item("Undo history", "UndoBudget")
	_undo_pref_row = p.item_count - 1
	## §2.5's Memory group has three items -- Undo history (above, a real
	## gap), Working set and Clear caches -- but only the first ever made it
	## into this menu; the other two were missing outright, not even as
	## honest `_todo()`s, found in the 2026-08-19 GUI audit. Working set is
	## real: `OS.get_static_memory_usage()`, the same source the menu bar's
	## own `top_mem` readout already uses (`app.gd`'s `_wire_status()`).
	## §2.5: "Working set — read-only, `1.6 GB of 12 GB`." **A read row, and
	## only a read row.** This used to be a pair -- the readout plus a
	## `Working set…` row opening `PerformanceWindow` -- and
	## `LARGE_ITEM_RULINGS.md` ruling 19 (2026-09-06) removed the window:
	## *"The spec draws exactly two (§8 Asset library, §9 Data manager) ...
	## `performance_window.gd` folds away -- ... since the *rows* move."* The
	## opener went with it; what it carried that nothing else did is now on
	## this row's own tooltip (`_refresh_working_set_row`) and on the Render
	## quality row above.
	_working_set_row = _readout(p, "Working set",
		"Memory the whole app process holds (interface and generation engine together), against the machine's physical RAM. Refreshed on every popup.")
	_refresh_working_set_row(p)
	## PR-12, live 2026-08-24. There is now a real cache to clear: the
	## persistent tile atlas (`bake_bridge.rs`), written by WORLD ▸ Generate ▸ Finalize ▸
	## Bake. Clearing un-finalizes too -- a lock protecting nothing would
	## strand the world read-only for no reason.
	## IA-3 (D-27): the label says its scope, beside the other three "clear" rows that each say theirs.
	_live(p, "Clear caches (all worlds)…", ID_PREF_CLEAR_CACHES)
	## Ruling JQ item 1 (owner, 2026-12-07): the APPLICATION band's rows live in an `Application` submenu, so
	## Preferences fits at 1600x900 and on the tablet without scrolling (it held 36 rows, 900 px of contents, and
	## its last eight sat below the fold; `docs/evidence/menu-visual-check-2026-12-05/desktop1600_04.jpg`). The
	## whole band moves, not only the seven rows the ruling names: the band's heading already said these rows are
	## one group, and a half-moved band would leave an `Application` row under an APPLICATION heading. Every row
	## keeps its id, so its accelerator, its `CommandIndex` row (`_walk_popup` recurses under the same "Preferences"
	## group), its quick-bar `pin_key` ("menu:<id>") and the action catalogue are unchanged. `_on_preferences` is
	## bound to this popup too, so a check row's index (`_popout_pref_row`, `_edge_sliders_pref_row`) is read where
	## it was built. Must never move a row's id or add a second copy of a row at the top level.
	p.add_separator()
	var a := PopupMenu.new()
	a.name = APP_PREFS_NODE
	_shell.style_popup(a)

	## §2.5's Application group: "Storage locations… — Same modal as File."
	## Genuinely the same dialog `File ▸ Storage locations` opens --
	## `DccApp.open_storage_locations()` is the one method both call.
	_live(a, "Storage locations…", ID_PREF_STORAGE)
	## LLM-2: the optional assistant's settings. One row, in the APPLICATION band beside
	## Storage locations (scope s.6: "beside the Preferences and Performance groups");
	## the dialog it opens is `LlmSettingsWindow`. It reaches the phone's Preferences screen
	## the way every row does -- by being in this popup.
	_live(a, "Assistant…", ID_PREF_ASSISTANT)
	## CQ-3: the Customise window for the user's pinned quick-bar commands. CQ-3 withheld it from the phone
	## (a window editing an invisible list is a dead control); CQ-6 gives the phone its two consumers -- the
	## MAP sheet's chip row and MORE's Quick section -- so the row is on every form now. On the phone it is
	## also the ONLY way to a first pin when nothing is pinned, because an empty bar draws no row and no
	## section (`quick_bar_phone.gd`'s header: the pixel-identity bar).
	_live(a, "Quick bar…", ID_PREF_QUICK_BAR)
	## PW-1: the pop-out switch (Ruling DK Q1: off by default). Desktop only -- the phone and the
	## tablet keep every window embedded (`PopoutHost.supported()`); the tablet's disabled-with-
	## reason row is PW-5's (the `else` below). The tooltip says what the switch does TODAY: only the windows in
	## `PopoutHost.LIVE_KEYS` leave the main window (the faction roster since PW-2, which closed the
	## busy-overlay and shortcut holes PW-0 measured; the other six v1 windows since PW-3); Data
	## Manager, Asset Library and the file dialogs stay docked by decision (scope Q4).
	if PopoutHost.supported():
		a.add_check_item("Open panels in their own window", ID_PREF_POPOUT)
		var popout_idx := a.item_count - 1
		a.set_item_checked(popout_idx, DccSettings.popout_enabled())
		a.set_item_tooltip(popout_idx,
			"Opens the listed panels as separate operating-system windows you can move to a second monitor. Off keeps every panel inside this window. Applies to the Factions, Settlement types, Place editor, Generation rules, City viewer, Vault and Assistant panels (the Data Manager, the Asset Library and file dialogs stay inside this window), and each one's own Pop out button works with this off. Stored per device, never in a world.")
		_popout_pref_row = popout_idx
	else:
		## PW-5: where it cannot work the row is absent on the phone and DISABLED WITH ITS REASON
		## elsewhere (the tablet; an Android process; a display with no multi-window support), never
		## a silent omission and never an enabled row that does nothing. `_popout_pref_row` stays
		## -1: the row has no check state to rewrite. `_todo()` puts the reason in the tooltip.
		var why := PopoutHost.reason_text(PopoutHost.unsupported_reason(
			DisplayServer.has_feature(DisplayServer.FEATURE_SUBWINDOWS),
			OS.has_feature("mobile"), DccTheme.is_phone(), DccTheme.is_tablet()))
		if why != "" and not _phone_omits("popout"):
			_todo(a, "Open panels in their own window", why)

	if full or include_theme:
		_build_theme_submenu(a)
	if full:
		_build_units_submenu(a)
	## Owner request 2026-12-07: Text size sits with Theme and Units (the look of the text), on every form and in the
	## tablet overflow too (`full` only decides Units), so it is reachable without scrolling to UI scale at the foot.
	_build_text_size_submenu(a)
	## CM-4 residual: unconditional, unlike the two rows above -- see this
	## function's own header comment for why.
	## F19 (owner findings 2026-11-21): Handedness and the brush edge sliders only do anything on a touch form (a tablet's
	## touch-hold dock and edge sliders), so the PC does not draw them. The phone keeps Handedness only: IA-1, audit
	## X-9 (Ruling IK, `MENU_REORGANISATION_PROPOSAL.md` section 4.3), since `edge_sliders.gd` never mounts on the
	## phone and the row's own tooltip says it has no effect there.
	if DccTheme.is_touch():
		_build_handedness_submenu(a)
	if DccTheme.is_touch() and not _phone_omits("edge_sliders"):
		a.add_check_item("Brush edge sliders (tablet)", ID_PREF_EDGE_SLIDERS)
		a.set_item_checked(a.item_count - 1, DccSettings.edge_sliders_enabled())
		a.set_item_tooltip(a.item_count - 1,
			"On a tablet, while a brush is armed, two thin sliders (radius and strength) sit on the screen edge nearest your non-dominant hand (Preferences > Application > Handedness). They change the same settings as the tool options bar. A pen stroke never moves them. Stored on this device. No effect on desktop or phone.")
		_edge_sliders_pref_row = a.item_count - 1
	else:
		_edge_sliders_pref_row = -1   ## not built on this form: a rebuild must not keep a row index from another form
	_build_stylus_submenu(a)
	_build_ui_scale_submenu(a)
	## **Built.** This row was a `_todo` reading "SS2.5 asks for an editable,
	## per-context table... what is missing is rebinding: a per-context store
	## in DccSettings that both the menu accelerators here and app.gd's own
	## key handlers read back instead of hard-coding." The first half of that
	## is now true -- `_bind_accelerator()` above is that read-back, for every
	## accelerator this file owns. The second half (`app.gd`'s own Escape/
	## Backspace/Delete dispatch, the per-domain tool buttons, the Layers
	## popover) is real and still owed; it needs a pass that owns those files,
	## which this one does not (see `DccSettings.SHORTCUT_CONTEXT_MENU`'s own
	## header). Opens `ShortcutsDialog` in its editable mode -- the same
	## live-menu walk Help's read-only row uses, so the two can never disagree
	## about what the list *is*, only about whether it can be clicked.
	_live(a, "Keyboard shortcuts…", ID_PREF_SHORTCUTS)
	_build_trace_submenu(a)
	## F40 (owner, 2026-11-21): *"make an option to Reset to base settings in Preferences."* Last in the popup, after a
	## separator, so it is never one slip from a row people use.
	a.add_separator()
	_live(a, "Reset to default settings…", ID_PREF_RESET_SETTINGS)
	a.id_pressed.connect(_on_preferences.bind(a))
	## The value suffixes (Theme, Units, Text size, UI scale, Stylus, Diagnostic trace) are stamped where the rows now
	## are; `_stamp_pref_values` on Preferences itself skips this row (see there).
	a.about_to_popup.connect(func(): _stamp_pref_values(a))
	p.add_child(a)
	p.add_submenu_item("Application", APP_PREFS_NODE)
	p.id_pressed.connect(_on_preferences.bind(p))

## Tooltip of `Try the GPU again` while no readback failure is on record (row disabled).
const GPU_RETRY_NONE_TIP := "Nothing to clear: no GPU readback has failed this session, so nothing is banned. When one does fail, that grid size and every larger one are refused on that adapter until the app restarts -- and this row is what lifts it, after a driver update or on a smaller world."
## Tooltip of `Try the GPU again` while a failure is on record (row enabled).
const GPU_RETRY_READY_TIP := "A GPU readback failed this session, so that grid size and every larger one are being refused on that adapter and the work is falling back to the CPU. Clearing the record lets the next generate try the GPU again."

## `Preferences ▸ Performance ▸ Try the GPU again`.
##
## Both halves of the binding are required before the row goes live: one to ask
## whether anything is banned, one to clear it. With only the clearer, the row
## could never be honestly enabled -- it would be permanently dark under a
## reason nothing had checked.
func _build_gpu_retry_row(p: PopupMenu) -> void:
	## Both halves are asked of the **native library**, not of `EngineBridge`:
	## its wrappers exist unconditionally and degrade to a safe default, so
	## `_bridge.has_method()` only answers whether this shell is new enough to
	## have them at all. `_engine_has()` is the half that can say no.
	var can_clear: bool = (_bridge.has_method("gpu_clear_readback_failures")
			and _engine_has("gpu_clear_readback_failures"))
	var can_ask: bool = (_bridge.has_method("gpu_readback_failed")
			and _engine_has("gpu_readback_failed"))
	if not (can_clear and can_ask):
		## `cartalith-gpu`'s `multi.rs::clear_readback_failures()` records a GPU
		## ban and can lift it; this build is missing the binding for it.
		_todo(p, "Try the GPU again",
			"This version of the app can't do that yet -- an update is needed to add it.")
		return
	_live(p, "Try the GPU again", ID_PREF_GPU_RETRY)
	_gpu_retry_row = p.item_count - 1
	p.set_item_disabled(_gpu_retry_row, true)
	p.set_item_tooltip(_gpu_retry_row, GPU_RETRY_NONE_TIP)

## Gating for Preferences ▸ Performance ▸ Try the GPU again: enabled only when a GPU
## readback failure is on record AND no generation holds the engine (the clearer is a
## `#[func]` that would fail its `bind()` mid-run). The tooltip changes with the state,
## so each state's reason is true. A row index outside the popup is ignored.
func _refresh_gpu_retry_row(p: PopupMenu) -> void:
	if _gpu_retry_row < 0 or _gpu_retry_row >= p.item_count:
		return
	## Dark for the duration of a generation, like every other row in this
	## group: the clearer is a `#[func]` on `WorldGen` whatever it reaches
	## inside `cartalith-gpu`, so calling it while the worker thread holds the
	## object mutably borrowed is the same `Gd<T>::bind()` failure. Not routed
	## through `_track_gpu_pref_row`, which only tracks submenu rows whose one
	## tooltip never changes; this row has two.
	var busy: bool = _bridge.gpu_settings_locked()
	var banned: bool = _bridge.gpu_readback_failed()
	p.set_item_disabled(_gpu_retry_row, busy or not banned)
	if busy:
		p.set_item_tooltip(_gpu_retry_row,
			"A generation is running. The engine object belongs to the worker thread until it finishes.")
		return
	p.set_item_tooltip(_gpu_retry_row, GPU_RETRY_READY_TIP if banned else GPU_RETRY_NONE_TIP)

# -- §2.5 Graphics ▸ relief exaggeration default -----------------------------

## Builds the Graphics relief-exaggeration submenu (`_exag_popup`) for parent `p`: one radio row per
## `DccSettings.RELIEF_EXAG_CHOICES` rung plus a "use the engine's own" row that erases the stored
## preference instead of storing the engine default. Wires `id_pressed` to `_on_relief_exag` and refreshes
## the check marks at build time and on `about_to_popup`.
func _build_relief_exag_menu(p: PopupMenu) -> void:
	_exag_popup = PopupMenu.new()
	_exag_popup.name = "ReliefExag"
	_shell.style_popup(_exag_popup)
	for i in DccSettings.RELIEF_EXAG_CHOICES.size():
		_exag_popup.add_radio_check_item("%dx" % int(DccSettings.RELIEF_EXAG_CHOICES[i]),
			ID_GFX_EXAG_FIRST + i)
	_exag_popup.add_separator()
	## The engine's own 3.4 is deliberately **not** a rung -- see
	## `DccSettings.RELIEF_EXAG_ENGINE_DEFAULT`. This row is how a user gets
	## back to it, and it erases the key rather than storing 3.4, so a later
	## change to the engine's default still reaches anyone who has reset. Same
	## reasoning as `Reset to the reference rig` one submenu up.
	_exag_popup.add_item("Use the engine's own %.1fx" % DccSettings.RELIEF_EXAG_ENGINE_DEFAULT,
		ID_GFX_EXAG_ENGINE)
	## The renderer's own built-in exaggeration (`render.rs`) is 3.4.
	_exag_popup.set_item_tooltip(_exag_popup.item_count - 1,
		"The app's own default, 3.4x, used when nothing is stored here. It is not one of the three choices on purpose, so existing installs render as before.")
	_exag_popup.id_pressed.connect(_on_relief_exag)
	_exag_popup.about_to_popup.connect(_refresh_relief_exag_menu)
	## Refreshed at build time as well as on `about_to_popup`, matching the
	## atlas pattern this file already cites as its model. Two reasons, and
	## the second is new: `CommandIndex` needs the rows populated before the
	## submenu is ever opened, and so does `_stamp_pref_values()` -- a group
	## with no check yet shows no value at all, by design, so a group whose
	## refresher only ever runs on open would read as having no setting.
	## Measured by `_prefvalue_probe.gd`: 8 of 15 groups carried a value
	## before these three calls existed.
	_refresh_relief_exag_menu()
	p.add_child(_exag_popup)
	## IA-3 (D-21): "for new worlds", because the live look is CARTO ▸ Relief & light; this is the default a fresh
	## Generate starts from.
	p.add_submenu_item("Relief exaggeration for new worlds", "ReliefExag")
	p.set_item_tooltip(p.item_count - 1,
		"The vertical exaggeration a fresh Generate starts from -- the relief the hillshade is computed from, the reference's own Relief slider. Per world it stays live under CARTO ▸ Relief & light ▸ Map view; this is only where a new world begins. Applied on Generate and never on opening a project, which carries its own stored appearance.")
	_refresh_relief_exag_menu()

## Ticks Preferences ▸ relief exaggeration default: a rung is checked only when a value
## was actually stored and equals it, so the engine's off-ladder 3.4 default reports no
## choice rather than the nearest rung.
func _refresh_relief_exag_menu() -> void:
	if _exag_popup == null:
		return
	## Nothing checked when the key has never been written: the stored value is
	## then the engine's 3.4, which is not on the ladder, and rounding it onto a
	## rung would report a choice the user did not make. Same rule the autosave
	## interval submenu states for its own off-ladder default.
	var chosen := DccSettings.has_relief_exaggeration_default()
	var cur := DccSettings.relief_exaggeration_default()
	for i in DccSettings.RELIEF_EXAG_CHOICES.size():
		_exag_popup.set_item_checked(i,
			chosen and is_equal_approx(DccSettings.RELIEF_EXAG_CHOICES[i], cur))

## Serves the relief-exaggeration default submenu: `ID_GFX_EXAG_ENGINE` forgets the stored
## value (engine default again), a rung stores it. Either way it applies on the NEXT
## Generate; the status line says so and nothing regenerates here.
func _on_relief_exag(id: int) -> void:
	if id == ID_GFX_EXAG_ENGINE:
		DccSettings.clear_relief_exaggeration_default()
		_refresh_relief_exag_menu()
		_host.set_status("hint", "relief exaggeration back to the engine's %.1fx (next Generate)" % [
			DccSettings.RELIEF_EXAG_ENGINE_DEFAULT], "text_dim")
		return
	var i := id - ID_GFX_EXAG_FIRST
	if i < 0 or i >= DccSettings.RELIEF_EXAG_CHOICES.size():
		return
	DccSettings.set_relief_exaggeration_default(DccSettings.RELIEF_EXAG_CHOICES[i])
	_refresh_relief_exag_menu()
	_host.set_status("hint", "relief exaggeration default %dx (next Generate)" % [
		int(DccSettings.RELIEF_EXAG_CHOICES[i])], "text_dim")

# -- Preferences ▸ 3D height (3D-2's HEIGHT row, Preferences control) ---------

## Number of rungs: 1x to 4x in 0.25 steps (Ruling EB items 5-6; `View3D.HEIGHT_MIN/MAX/STEP`) = 13. A literal
## on purpose: a probe asserts it against the view's own constants, so the two cannot drift silently.
const H3D_RUNGS := 13

## The rung value i: HEIGHT_MIN + i * HEIGHT_STEP, read from the view's constants so the range has one owner.
func _h3d_rung(i: int) -> float:
	return View3DScript.HEIGHT_MIN + float(i) * View3DScript.HEIGHT_STEP

## Builds `Preferences ▸ 3D height` (`_h3d_popup`): one radio row per rung. Choosing one writes through
## `View3D.set_height()` -- the SAME call as the PC/tablet card's HEIGHT row and the phone MAP slider -- so the mesh,
## the stored preference (`DccSettings.view3d_exaggeration`) and every control read one state. Never the world or
## its save. Rows are plain popup items, so the shared popup style gives touch its 44 dp floor.
func _build_h3d_menu(p: PopupMenu) -> void:
	_h3d_popup = PopupMenu.new()
	_h3d_popup.name = "Height3D"
	_shell.style_popup(_h3d_popup)
	for i in H3D_RUNGS:
		_h3d_popup.add_radio_check_item("%.2fx" % _h3d_rung(i), ID_GFX_H3D_FIRST + i)
	_floor_h3d_rows()
	_h3d_popup.id_pressed.connect(_on_h3d)
	_h3d_popup.about_to_popup.connect(_refresh_h3d_menu)
	p.add_child(_h3d_popup)
	p.add_submenu_item("3D height", "Height3D")
	p.set_item_tooltip(p.item_count - 1,
		"The 3D view's vertical scale, 1x (true scale) to 4x. The same setting as the 3D card's HEIGHT row and the phone's MAP sheet; the last value set is the next session's default. Never the world or its save.")
	_refresh_h3d_menu()

## Raises the rung rows to 44 dp of REAL density on touch when the density is known. `style_popup()` draws a row at the
## shell's own pitch (44 phone units, which is 40.9 dp at density 2.8125 on the 6T); a thirteen-rung list is a column of
## taps, so it takes the real floor like the phone HEIGHT slider does. Extra pitch goes into `v_separation` with the
## hover box's `expand_margin` claiming it back, exactly as `style_popup()` does. No-op on desktop or unknown density.
func _floor_h3d_rows() -> void:
	if not DccTheme.is_touch():
		return
	var d: Dictionary = _shell._density()
	if not bool(d["known"]):
		return
	var f: Font = _h3d_popup.get_theme_font("font")
	var fs: int = _h3d_popup.get_theme_font_size("font_size")
	var line: float = f.get_height(fs) if f != null else float(fs)
	var want: float = ceil(44.0 * float(d["value"]) / maxf(_shell.phone_scale(), 1.0))
	var gap: int = maxi(_h3d_popup.get_theme_constant("v_separation"), int(ceil(want - line)))
	_h3d_popup.add_theme_constant_override("v_separation", gap)
	var hov := _h3d_popup.get_theme_stylebox("hover").duplicate() as StyleBoxFlat
	if hov != null:
		hov.expand_margin_top = gap / 2.0
		hov.expand_margin_bottom = gap / 2.0
		_h3d_popup.add_theme_stylebox_override("hover", hov)

## The live value: the view's own (`current_height()`) when it exists, else the stored preference.
func _h3d_current() -> float:
	var vp = _host.viewport if _host != null and "viewport" in _host else null
	if vp != null and vp.view3d() != null:
		return vp.view3d().current_height()
	return DccSettings.view3d_exaggeration(View3DScript.VERTICAL_EXAGGERATION_DEFAULT)

## Ticks the rung equal to the current value (none when it is off-ladder).
func _refresh_h3d_menu() -> void:
	if _h3d_popup == null:
		return
	var cur := _h3d_current()
	for i in H3D_RUNGS:
		_h3d_popup.set_item_checked(i, is_equal_approx(_h3d_rung(i), cur))

## §2.5's detail choices, the reference's `#v3dDetail` labels in its order (index = `DccSettings.view3d_detail`).
const D3D_NAMES := ["Standard", "High", "Ultra"]

## Builds `Preferences ▸ 3D detail` (`_d3d_popup`): one radio row per `D3D_NAMES` entry. Choosing one stores it
## (`DccSettings.set_view3d_detail`) and, when the 3D view exists, applies it at once (`View3D.set_detail`). It changes
## only the 3D mesh's vertices per node (`View3DQuadtree.detail_verts`), never the world, its save or the 2D map.
func _build_d3d_menu(p: PopupMenu) -> void:
	_d3d_popup = PopupMenu.new()
	_d3d_popup.name = "Detail3D"
	_shell.style_popup(_d3d_popup)
	for i in D3D_NAMES.size():
		_d3d_popup.add_radio_check_item(D3D_NAMES[i], ID_GFX_D3D_FIRST + i)
	_d3d_popup.id_pressed.connect(_on_d3d)
	_d3d_popup.about_to_popup.connect(_refresh_d3d_menu)
	p.add_child(_d3d_popup)
	p.add_submenu_item("3D detail", "Detail3D")
	p.set_item_tooltip(p.item_count - 1,
		"The 3D view's mesh smoothness: Standard (lighter), High (default), Ultra (heavier). Remembered on this device. Never the world or its save.")
	_refresh_d3d_menu()

## Ticks the stored detail.
func _refresh_d3d_menu() -> void:
	if _d3d_popup == null:
		return
	var cur := DccSettings.view3d_detail()
	for i in D3D_NAMES.size():
		_d3d_popup.set_item_checked(i, i == cur)

## Applies a detail row: through the 3D view when it exists (which stores it), else straight to the setting.
func _on_d3d(id: int) -> void:
	var i := id - ID_GFX_D3D_FIRST
	if i < 0 or i >= D3D_NAMES.size():
		return
	var vp = _host.viewport if _host != null and "viewport" in _host else null
	if vp != null and vp.view3d() != null:
		vp.view3d().set_detail(i)
	else:
		DccSettings.set_view3d_detail(i)
	_refresh_d3d_menu()
	_host.set_status("hint", "3D detail: %s" % D3D_NAMES[i], "text_dim")

## Applies a rung through `ViewportHost.ensure_view3d().set_height()`.
func _on_h3d(id: int) -> void:
	var i := id - ID_GFX_H3D_FIRST
	if i < 0 or i >= H3D_RUNGS:
		return
	_host.viewport.ensure_view3d().set_height(_h3d_rung(i))
	## The phone MAP sheet's slider is seeded once per entry, so it is told (a no-op off the phone, or before the sheet exists).
	if _shell.has_method("_sync_phone_height"):
		_shell._sync_phone_height(_host.viewport.is_3d())
	_refresh_h3d_menu()

# -- §2.5 Performance ▸ multi-GPU ---------------------------------------------

## Record the row `add_submenu_item` just appended, and give it its tooltip, so
## `_preferences`' `about_to_popup` can darken it for the duration of a
## generation and put the real text back afterwards. A submenu row carries no
## id, so the index is the only handle there is.
func _track_gpu_pref_row(p: PopupMenu, tip: String) -> void:
	var i := p.item_count - 1
	p.set_item_tooltip(i, tip)
	_gpu_pref_rows.append(i)
	_gpu_pref_tips.append(tip)

## §2.5: "Expands to a per-device checklist with live utilisation ... Unchecking
## a device excludes it from dispatch."
##
## The checklist is real. The **utilisation percentage is not, and is not
## faked**: `wgpu` 30 reports no system-wide GPU utilisation and no VRAM size
## on any backend, so `GPU 0 · discrete 16 GB 71%` cannot be produced honestly.
## What each row shows instead is what is genuinely knowable -- class, backend
## and driver -- and the footer shows the one real memory number there is:
## this application's own allocation total from the last GPU generation.
func _build_gpu_devices_menu(p: PopupMenu) -> void:
	_gpu_devices_popup = PopupMenu.new()
	_gpu_devices_popup.name = "GpuDevices"
	_shell.style_popup(_gpu_devices_popup)
	_gpu_devices_popup.id_pressed.connect(_on_gpu_device_choice)
	_gpu_devices_popup.about_to_popup.connect(_on_gpu_devices_about_to_popup)
	p.add_child(_gpu_devices_popup)
	p.add_submenu_item("Devices", "GpuDevices")
	_track_gpu_pref_row(p, "Which physical GPU(s) the GPU-accelerated work runs on (the stages GPU acceleration lists). Takes effect on the next generate.")
	## Deliberately NOT enumerated here. `build()` runs inside `DccApp._ready`,
	## and `gpu_devices()` stands up a `wgpu::Instance` and walks its backends
	## -- doing that while Godot's own GL Compatibility renderer is still
	## coming up corrupts its GLES3 resource caches and takes the process down
	## with a signal-11 inside `update_texture_atlas`, no GDScript frame in the
	## backtrace. Bisected against a real launch (AMD RX 7800 XT, OpenGL 3.3
	## Core): stubbing this one call out made the launch clean, and it is the
	## reason "launching from Godot's launcher stopped working" (owner,
	## 2026-08-20). Restricting `wgpu` to non-GL backends was tried first and
	## is *not* sufficient on its own -- kept anyway, in `multi.rs`, because a
	## second GL context in this process is wrong regardless.
	##
	## `about_to_popup` above already refreshes, so the list fills the first
	## time the submenu is actually opened -- by which point the renderer is
	## long since up. This also happens to be what this file's own
	## `_gpu_devices` doc comment asked for: enumeration is "far too much work
	## for a menu that opens on hover", and now nobody pays it until they ask.
	_refresh_gpu_devices_menu()

## The only place a *first* enumeration is allowed to happen: a real user
## opening the submenu, long after the renderer is up. Kept separate from
## `_refresh_gpu_devices_menu` because that one also runs at build time, where
## enumerating is exactly the crash `_build_gpu_devices_menu` documents.
## `_gpu_enumerated` rather than `_gpu_devices.is_empty()` so a machine that
## genuinely has no adapters does not re-enumerate on every hover.
## A generation in flight owns the engine object outright (see
## `engine_bridge.gd`'s `_gpu_read` note), so `gpu_devices()` would answer
## from an empty cache. Latching `_gpu_enumerated` on that answer is what
## left the submenu permanently reading "No GPU detected" for the rest of the
## session -- so the latch only closes over a reply that was really enumerated.
func _on_gpu_devices_about_to_popup() -> void:
	if not _gpu_enumerated and not _bridge.gpu_settings_locked():
		_gpu_enumerated = true
		_gpu_devices = _bridge.gpu_devices()
	_refresh_gpu_devices_menu()

## Rebuilds Preferences ▸ Performance ▸ Devices on every popup from the cached `_gpu_devices` and
## the bridge's selection: Automatic, each adapter (software rasterizers disabled, no-compute
## adapters flagged), the last measured per-device memory, and Rescan. The empty list and the
## unmeasured memory are `_readout` rows with their reason, not fake values.
func _refresh_gpu_devices_menu() -> void:
	var pm := _gpu_devices_popup
	pm.clear()
	var selected := _bridge.gpu_selected_devices()

	pm.add_check_item("Automatic (highest-performance GPU)", GPU_DEV_AUTO)
	pm.set_item_checked(pm.item_count - 1, selected.is_empty())
	## `PowerPreference::HighPerformance` picks the adapter.
	pm.set_item_tooltip(pm.item_count - 1,
		"The default, and what this app always did: automatically use the single fastest graphics adapter. Check a device below to override it.")
	pm.add_separator()

	if _gpu_devices.is_empty():
		## **`_readout`, not a bare disabled row.** The sentence itself is true
		## and stays word for word; what was wrong was the *class*. This is the
		## empty state of a LIST -- the same shape as `Open recent`'s "No recent
		## projects", which is already a `_readout` -- and it carries a live
		## value: what the enumeration returned on this machine. It is not a
		## command that cannot run yet, which is the only thing `_todo()` and a
		## bare disabled-plus-tooltip row mean to `command_index.gd`. Indexed
		## that way it became an `available: false` entry a searcher could find,
		## tap and get nothing from -- the exact defect that file's own header
		## opens by describing, and the reason `_readout()` exists at all.
		##
		## Found 2026-09-03 by dumping every unavailable row of the index and
		## reading its stated reason against the code, rather than by reading
		## this function.
		_readout(pm, "No GPU detected",
			## `gpu_devices()` (wgpu) enumerated no adapters. §7p: CPU is not
			## framed as the standard here; it is the path that runs without one.
			"No graphics card was found for compute work, so every stage runs on the CPU. Worlds still generate, more slowly, and a given seed comes out as it does with GPU acceleration off.")
	for i in _gpu_devices.size():
		var d: Dictionary = _gpu_devices[i]
		var label := "%s · %s · %s" % [String(d.get("name", "?")), String(d.get("kind", "?")), String(d.get("backend", "?"))]
		pm.add_check_item(label, GPU_DEV_FIRST + i)
		var idx := pm.item_count - 1
		pm.set_item_checked(idx, String(d.get("key", "")) in selected)
		var alts: PackedStringArray = d.get("alt_backends", PackedStringArray())
		var alt_txt := (" Also reachable over %s." % ", ".join(alts)) if not alts.is_empty() else ""
		if bool(d.get("software", false)):
			pm.set_item_disabled(idx, true)
			pm.set_item_tooltip(idx,
				"A software rasterizer, not a GPU. Never dispatched to: it would be slower than the CPU path it is pretending to accelerate. Listed rather than hidden because it is genuinely what the system enumerates.")
		else:
			pm.set_item_tooltip(idx,
				"driver %s %s.%s Max buffer %d MB.%s" % [
					String(d.get("driver", "?")), String(d.get("driver_info", "")), alt_txt,
					int(d.get("max_buffer_mb", 0)),
					"" if bool(d.get("compute", true)) else " No compute-shader support -- cannot run this pipeline."])

	pm.add_separator()
	## The honest memory readout, in place of §2.5's un-obtainable percentage.
	var usage := _bridge.gpu_last_device_usage()
	if usage.is_empty():
		_readout(pm, "Memory: not measured yet",
			"Measured during a GPU generation, not polled. Generate once with GPU acceleration on and this shows real numbers.")
	else:
		for u in usage:
			_readout(pm, "%s: %d MB allocated (%d MB reserved)" % [
				String(u.get("name", "?")), int(u.get("allocated_mb", 0)), int(u.get("reserved_mb", 0))],
				"This application's own GPU memory at the end of the last GPU generation, from wgpu's allocator. Not system-wide VRAM use, and not a utilisation percentage -- neither is queryable through wgpu on any backend. Read the two together: every dispatch frees its buffers as it returns, so allocated falls back to the idle baseline while reserved is what the allocator still holds from the driver -- reserved is the number that answers how much of the card this app is occupying.")
	pm.add_separator()
	pm.add_item("Rescan devices…", GPU_DEV_RESCAN)

## Serves GPU devices: Rescan re-enumerates; Automatic clears the selection; an adapter
## row toggles its `key` in the stored selection. Always redraws the submenu, because the
## popup stays open after a click. An out-of-range id is ignored.
func _on_gpu_device_choice(id: int) -> void:
	if id == GPU_DEV_RESCAN:
		_gpu_devices = _bridge.gpu_devices()
		_refresh_gpu_devices_menu()
		return
	if id == GPU_DEV_AUTO:
		_bridge.gpu_set_selected_devices(PackedStringArray())
		_refresh_gpu_devices_menu()
		return
	var i := id - GPU_DEV_FIRST
	if i < 0 or i >= _gpu_devices.size():
		return
	var key := String((_gpu_devices[i] as Dictionary).get("key", ""))
	var selected := _bridge.gpu_selected_devices()
	var at := Array(selected).find(key)
	if at >= 0:
		selected.remove_at(at)
	else:
		selected.append(key)
	_bridge.gpu_set_selected_devices(selected)
	_refresh_gpu_devices_menu()

## §2.5: "`split tiles` (default) · `alternate frames` · `single device`".
##
## Two deliberate departures, both disclosed in the rows themselves:
## `alternate frames` is **disabled** (§2.5's own note is that it only helps
## the 3D viewport, which since 3D-2 draws one 131 k-triangle patch, far inside one device's frame), and the default here is
## `single device` rather than `split tiles`, because splitting was measured
## on real hardware and only paid above 2048². Since Ruling EZ item 3
## (2026-11-15) `split tiles` is disabled too: the warp it split runs on the
## CPU now. IA-3 (Ruling IK Q5) took both disabled rows out of the menu, so
## Single device is the one row (the two are `OUTSTANDING_WORK.md` rows).
func _build_gpu_mode_menu(p: PopupMenu) -> void:
	_gpu_mode_popup = PopupMenu.new()
	_gpu_mode_popup.name = "GpuMultiMode"
	_shell.style_popup(_gpu_mode_popup)
	_gpu_mode_popup.add_radio_check_item("Single device", ID_LIST_GPU_MODE)
	_gpu_mode_popup.set_item_tooltip(0,
		"Everything on the one selected (or automatic) device. The default.")
	## IA-3 (Q5, X-3): "Split tiles" (+1; disabled since Ruling EZ item 3 moved the one stage it split, the domain
	## warp, to the CPU) and "Alternate frames" (+2; never built, and only the 3D view could use it) were disabled
	## radios here. They left the menu and are `OUTSTANDING_WORK.md` rows; their ids stay reserved.
	_gpu_mode_popup.id_pressed.connect(_on_gpu_mode_choice)
	_gpu_mode_popup.about_to_popup.connect(_refresh_gpu_mode_menu)
	_shell.style_popup(_gpu_mode_popup)
	p.add_child(_gpu_mode_popup)
	p.add_submenu_item("Multi-GPU mode", "GpuMultiMode")
	_track_gpu_pref_row(p, "How work is divided when more than one device is selected. Takes effect on the next generate.")
	_refresh_gpu_mode_menu()

## Ticks Multi-GPU mode from the bridge. Only Single device has a row since IA-3; a stored "split_tiles" (an older
## install) leaves it unticked, which is the truth: the engine is not in single-device mode.
func _refresh_gpu_mode_menu() -> void:
	_gpu_mode_popup.set_item_checked(0, _bridge.gpu_multi_mode() == "single_device")

## Serves Multi-GPU mode: maps the item index to the engine's mode name and only
## re-ticks if the bridge accepted it. The name list must stay in item order.
func _on_gpu_mode_choice(id: int) -> void:
	id -= ID_LIST_GPU_MODE   ## IA-0: the row's index (see `ID_LIST_FIRST`)
	var names := ["single_device", "split_tiles", "alternate_frames"]
	if id < 0 or id >= names.size():
		return
	if _bridge.gpu_set_multi_mode(names[id]):
		_refresh_gpu_mode_menu()

## §2.5: "CPU worker threads — an integer from 1 to the logical core count,
## default cores − 4 (its own example is 12 of 16)."
##
## The ladder is the spec's own: automatic / 1 / quarter / half / cores − 4 /
## all, deduplicated, since on a 4-core machine several rungs collide.
##
## **The row says when a choice is not live, because usually it is not.**
## Rayon's global pool builds exactly once per process, implicitly, the first
## time anything calls `par_iter()` -- which in this shell has already
## happened by the time a menu can be opened. `cpu_set_thread_count()`
## returns whether the request actually took effect, and the readout under
## the ladder prints the measured running count next to the stored
## preference, so "12 chosen, 16 running, next start" is visible rather than
## implied. This row shipped 2026-09-02 as a `_todo` claiming there was no
## `#[func]` to call; there is, and its own first version returned `true`
## from a call that changed nothing -- see `cartalith_engine`'s "CPU worker
## threads" section.
func _build_cpu_threads_menu(p: PopupMenu) -> void:
	_cpu_threads_popup = PopupMenu.new()
	_cpu_threads_popup.name = "CpuWorkerThreads"
	_shell.style_popup(_cpu_threads_popup)
	var cores := _bridge.cpu_logical_core_count()
	## `0` = auto, always offered first: it is what an untouched install runs
	## and the only rung that needs no core count to be meaningful.
	_cpu_thread_choices = [0]
	var labels := ["Automatic"]
	for rung in [[1, "1 thread"], [cores / 4, "a quarter of the cores"], [cores / 2, "half the cores"],
			[cores - 4, "all but four cores (default)"], [cores, "all cores"]]:
		var n: int = int(rung[0])
		if n >= 1 and n <= cores and not _cpu_thread_choices.has(n):
			_cpu_thread_choices.append(n)
			labels.append("%d — %s" % [n, rung[1]])
	for i in _cpu_thread_choices.size():
		_cpu_threads_popup.add_radio_check_item(String(labels[i]), ID_LIST_CPU_THREADS + i)
	_cpu_threads_popup.set_item_tooltip(0,
		"Let Rayon size its own pool, which is one worker per logical core (%d here). What this install has always run; choosing it back is not the same as never having chosen -- it is still stored." % cores)
	_cpu_threads_popup.id_pressed.connect(_on_cpu_threads_choice)
	_cpu_threads_popup.about_to_popup.connect(_refresh_cpu_threads_menu)
	p.add_child(_cpu_threads_popup)
	p.add_submenu_item("CPU worker threads", "CpuWorkerThreads")
	## Not `_track_gpu_pref_row()`, which the four rows around it use: that
	## helper darkens a row on `gpu_settings_locked()`, i.e. only on a build
	## that has the multi-GPU API at all, and this row has nothing to do with
	## it. It also does not need darkening -- a click during a generation
	## still stores the preference, and the readout below says the running
	## count is unreadable rather than pretending there is no pool.
	p.set_item_tooltip(p.item_count - 1,
		"How many Rayon workers the parallel stages spread across. Applied at startup from the stored preference; a change made here reaches the pool only if nothing has used it yet this session, and the submenu says which happened.")
	_refresh_cpu_threads_menu()

## Ticks the CPU thread-count ladder from `DccSettings.cpu_thread_count()` and rebuilds the
## measured readout row (running count vs stored preference). While a generation owns the
## engine the running count is unreadable and says so, rather than reporting "0".
func _refresh_cpu_threads_menu() -> void:
	var stored := DccSettings.cpu_thread_count()
	for i in _cpu_thread_choices.size():
		_cpu_threads_popup.set_item_checked(i, _cpu_thread_choices[i] == stored)
	## The readout, rebuilt each time: measured running count vs. stored
	## preference. Carries an id past the ladder's own so the removal finds it.
	var id := ID_LIST_CPU_THREADS + _cpu_thread_choices.size()
	var idx := _cpu_threads_popup.get_item_index(id)
	if idx >= 0:
		_cpu_threads_popup.remove_item(idx)
	var active := _bridge.cpu_thread_count_active()
	var label: String
	if _bridge.generating:
		## `cpu_thread_count_active()` answers 0 while the worker thread owns
		## the engine, and 0 also means "no pool yet". Saying "not started"
		## here would be flatly false -- a generation is the one moment the
		## pool is certainly running.
		label = "Running count unreadable while a generation holds the engine"
	elif active <= 0:
		label = "Pool not started yet — the next choice applies immediately"
	elif stored == 0 or stored == active:
		label = "Running %d workers now" % active
	else:
		label = "Running %d workers — %d takes effect at next start" % [active, stored]
	## Measured through `WorldGen.cpu_thread_count_active`, not inferred from
	## the choice above -- the underlying (Rayon) thread pool is built once
	## per process launch and can't be resized live.
	var i2 := _readout(_cpu_threads_popup, label,
		"This is measured, not just read from the setting above. The worker pool is built once when the app starts and can't be resized while it's running: a new count is stored and takes effect the next time the app launches. Reads 0, and says so, while a generation is in progress.")
	_cpu_threads_popup.set_item_id(i2, id)

## Serves the CPU thread-count ladder: stores the chosen count through the bridge and
## redraws. The worker pool is built once per launch, so a new count applies at next start
## (the readout row says which). An out-of-range id is ignored.
func _on_cpu_threads_choice(id: int) -> void:
	id -= ID_LIST_CPU_THREADS   ## IA-0: a rung's index (see `ID_LIST_FIRST`); the readout's index is past the ladder
	if id < 0 or id >= _cpu_thread_choices.size():
		return
	_bridge.cpu_set_thread_count(_cpu_thread_choices[id])
	_refresh_cpu_threads_menu()

## §2.5: "VRAM budget — GB, default 75 % of the smallest active device."
##
## The cap is real; **that default is not implementable and is not faked**.
## `wgpu` 30 reports no VRAM size for an adapter at all, so there is no
## quantity to take 75 % of -- the default is "no cap", and the row says so.
func _build_gpu_vram_menu(p: PopupMenu) -> void:
	_gpu_vram_popup = PopupMenu.new()
	_gpu_vram_popup.name = "GpuVramBudget"
	_shell.style_popup(_gpu_vram_popup)
	for i in GPU_VRAM_CHOICES.size():
		var gb: float = GPU_VRAM_CHOICES[i]
		_gpu_vram_popup.add_radio_check_item("No cap" if gb <= 0.0 else "%d GB" % int(gb), ID_LIST_GPU_VRAM + i)
	_gpu_vram_popup.set_item_tooltip(0,
		"The default. The spec asks for 75 percent of the smallest active device, which cannot be computed: wgpu exposes no VRAM size for an adapter on any backend, so there is nothing to take a percentage of.")
	_gpu_vram_popup.id_pressed.connect(_on_gpu_vram_choice)
	_gpu_vram_popup.about_to_popup.connect(_refresh_gpu_vram_menu)
	p.add_child(_gpu_vram_popup)
	p.add_submenu_item("VRAM budget", "GpuVramBudget")
	_track_gpu_pref_row(p, "A cap on the GPU working set this pipeline may allocate for a grid. Takes effect on the next generate.")
	_refresh_gpu_vram_menu()

## Ticks the GPU VRAM budget ladder from the bridge and rebuilds the estimate row for
## the CURRENT grid. Before the first generate the grid is 0x0, which is reported as such,
## not as a measurement.
func _refresh_gpu_vram_menu() -> void:
	var cur := _bridge.gpu_vram_budget_gb()
	for i in GPU_VRAM_CHOICES.size():
		_gpu_vram_popup.set_item_checked(i, is_equal_approx(GPU_VRAM_CHOICES[i], cur))
	## The estimate is the whole reason the cap is meaningful, so it is shown
	## against the *current* grid rather than left for the user to guess.
	var est := _bridge.gpu_vram_estimate()
	var idx := _gpu_vram_popup.get_item_index(ID_LIST_GPU_VRAM + GPU_VRAM_CHOICES.size())
	if idx >= 0:
		_gpu_vram_popup.remove_item(idx)
	if not est.is_empty():
		## `gw`/`gh` are 0 until the first generate -- say that, rather than
		## printing "0x0 needs about 0 MB", which reads like a measurement.
		var label := "Current grid %dx%d needs about %d MB" % [
			int(est.get("gw", 0)), int(est.get("gh", 0)), int(est.get("estimate_mb", 0))]
		if int(est.get("gw", 0)) <= 0:
			label = "Estimate available after the first generate"
		## Carries an id (so the removal above can find it) and is still a
		## readout, not a command: `_readout()` marks it, then the id is set.
		var i2 := _readout(_gpu_vram_popup, label,
			"An upper bound on what this pipeline's own GPU buffers need, not a measurement of card occupancy: ten f32 grids, the count the heaviest stage (plate assignment) binds plus its staging buffers. Over budget, the fallback below decides what happens.")
		_gpu_vram_popup.set_item_id(i2, ID_LIST_GPU_VRAM + GPU_VRAM_CHOICES.size())

## Serves the GPU VRAM budget ladder: stores the chosen budget (GB) through the bridge
## and redraws. An out-of-range id is ignored.
func _on_gpu_vram_choice(id: int) -> void:
	id -= ID_LIST_GPU_VRAM   ## IA-0: a rung's index (see `ID_LIST_FIRST`); the estimate's index is past the ladder
	if id < 0 or id >= GPU_VRAM_CHOICES.size():
		return
	_bridge.gpu_set_vram_budget_gb(GPU_VRAM_CHOICES[id])
	_refresh_gpu_vram_menu()

## §2.5: "`CPU tile pass` (default) · `reduce working res` · `fail with error`".
## The first is already exactly what this port does whenever the GPU path is
## unavailable, so wiring it discloses existing behaviour; the third is real;
## the middle one has no implementation; it was a disabled row until IA-3 (Ruling
## IK Q5) took it out of the menu (an `OUTSTANDING_WORK.md` row now).
func _build_gpu_fallback_menu(p: PopupMenu) -> void:
	_gpu_fallback_popup = PopupMenu.new()
	_gpu_fallback_popup.name = "GpuVramFallback"
	_shell.style_popup(_gpu_fallback_popup)
	_gpu_fallback_popup.add_radio_check_item("CPU tile pass", ID_LIST_GPU_FALLBACK)
	_gpu_fallback_popup.set_item_tooltip(0,
		## Made consistent with `GPU_TOGGLE_TIP` 2026-09-24 (ALIGNMENT_AUDIT
		## Part 2 B11, DECISIONS.md §7p): the old text called CPU "the reference
		## implementation" and the result unchanged, while the toggle's tip
		## (correctly) says GPU and CPU produce different worlds from one seed.
		"The default, and already what happens on any GPU failure: the stage runs on the CPU instead. The world still generates, more slowly -- but that stage comes out as it does with GPU acceleration off, so the same seed can give a different world than a run where the GPU took it.")
	## IA-3 (Q5, X-3): "Reduce working res" (+1) was a disabled radio here (nothing computes a stage at a reduced grid);
	## it left the menu and is an `OUTSTANDING_WORK.md` row. Its id stays reserved, so Fail with error keeps +2.
	_gpu_fallback_popup.add_radio_check_item("Fail with error", ID_LIST_GPU_FALLBACK + 2)
	_gpu_fallback_popup.set_item_tooltip(1,
		"Refuse to generate rather than quietly dropping to the CPU. Useful when a benchmark run must be GPU or nothing.")
	_gpu_fallback_popup.id_pressed.connect(_on_gpu_fallback_choice)
	_gpu_fallback_popup.about_to_popup.connect(_refresh_gpu_fallback_menu)
	p.add_child(_gpu_fallback_popup)
	p.add_submenu_item("Fallback when VRAM full", "GpuVramFallback")
	_track_gpu_pref_row(p, "What happens when a grid is over the budget above. Takes effect on the next generate.")
	_refresh_gpu_fallback_menu()

## Ticks the VRAM-exceeded fallback choice (cpu_tile_pass / fail_with_error, rows 0 and 1 since IA-3) from the bridge.
## The names must match `_on_gpu_fallback_choice`, which maps by id, not row.
func _refresh_gpu_fallback_menu() -> void:
	var cur := _bridge.gpu_vram_fallback()
	_gpu_fallback_popup.set_item_checked(0, cur == "cpu_tile_pass")
	_gpu_fallback_popup.set_item_checked(1, cur == "fail_with_error")

## Serves the VRAM fallback choice: maps the item index to the engine's policy name and
## only re-ticks if the bridge accepted it.
func _on_gpu_fallback_choice(id: int) -> void:
	id -= ID_LIST_GPU_FALLBACK   ## IA-0: the row's index (see `ID_LIST_FIRST`)
	var names := ["cpu_tile_pass", "reduce_working_res", "fail_with_error"]
	if id < 0 or id >= names.size():
		return
	if _bridge.gpu_set_vram_fallback(names[id]):
		_refresh_gpu_fallback_menu()

## §2.5's "backend readout (`WebGPU · on`)" beside the GPU-acceleration
## toggle. Three deliberate departures, all forced:
##
##   1. The spec's literal `WebGPU` is the *browser* reference's backend. This
##      port is native, so what gets printed is whatever `wgpu` really chose --
##      `Vulkan`, `Dx12`, `Metal`, `Gl` -- rather than the spec's example
##      string, which would be false on every machine this ships to.
##   2. Read off `_gpu_devices` **only**, never by enumerating. `gpu_devices()`
##      stands up a `wgpu::Instance` and walks every backend, and
##      `_build_gpu_devices_menu()` documents at length the signal-11 that
##      caused. So until `Devices ▸` has been opened once, this is blank --
##      honest, because nothing has asked the driver yet.
##   3. Blank again when the selected devices disagree on a backend, or when
##      selection is automatic and the enumerated adapters do not all share
##      one: `PowerPreference::HighPerformance` picks the adapter, not this
##      code, so naming one of several would be a guess printed as a fact.
func _active_backend() -> String:
	var sel := _bridge.gpu_selected_devices()
	var found := ""
	for d in _gpu_devices:
		var dd: Dictionary = d
		if bool(dd.get("software", false)):
			continue
		if not sel.is_empty() and not (String(dd.get("key", "")) in sel):
			continue
		var b := String(dd.get("backend", ""))
		if found == "":
			found = b
		elif found != b:
			return ""
	return found

## §2.5 Memory: "Working set — read-only, `1.6 GB of 12 GB`."
##
## Numerator is `OS.get_static_memory_usage()`, the same source the menu bar's
## `top_mem` slot already reads, so the two cannot disagree. Denominator is
## `OS.get_memory_info()["physical"]`, which is `-1` on any platform that will
## not report it -- in which case only the numerator is printed rather than a
## fabricated total.
##
## ## The renderer's own video memory rides on this row's tooltip
##
## `LARGE_ITEM_RULINGS.md` ruling 19 folded `performance_window.gd` away and
## asked that each thing it showed get a row or a stated drop. Its Memory
## section carried three of Godot's render monitors -- `RENDER_VIDEO_MEM_USED`,
## `RENDER_TEXTURE_MEM_USED`, `RENDER_BUFFER_MEM_USED` -- and grepping the
## whole `godot-project` for those three names on 2026-09-06 found them in
## that one file and nowhere else, probes included. They land here because the
## tooltip on this exact row was already **making a claim about them**: it read
## *"Not GPU memory -- that is under Performance > Devices"*, and Devices is a
## per-device checklist and a VRAM *budget*, not a measurement of what the
## renderer is holding. The old sentence pointed at a place that does not
## answer it; this one answers it in place.
##
## `GUI_GAP_REGISTER.md` §50 is why the pairing matters rather than being
## trivia, and that reason came with the numbers rather than being left in the
## deleted file: on the handset this row read **0.2 GB** while `dumpsys
## meminfo` reported **818 MB** of TOTAL PSS for the same process at the same
## moment. Neither the Rust allocations nor the GPU's textures live inside
## Godot's static heap, so the numerator alone was never the figure that gets
## the app killed.
func _refresh_working_set_row(p: PopupMenu) -> void:
	if _working_set_row < 0 or _working_set_row >= p.item_count:
		return
	## The whole process, Rust engine included (`EngineBridge.memory_bytes`), as the top bar reads it; Godot's own allocator
	## alone reads 0 in a release export and never saw the engine (OUTSTANDING "Dock labels", 2026-11-23).
	var used := _bridge.memory_bytes() if _bridge != null else OS.get_static_memory_usage()
	var info := OS.get_memory_info()
	var total := int(info.get("physical", -1))
	if total > 0:
		p.set_item_text(_working_set_row, "Working set   %s of %s" % [_gb(used), _gb(total)])
		p.set_item_tooltip(_working_set_row,
			"Memory the whole app process holds (interface and generation engine together), against the machine's physical RAM. " + _video_mem_line())
	else:
		p.set_item_text(_working_set_row, "Working set   %s" % _gb(used))
		p.set_item_tooltip(_working_set_row,
			"Memory the whole app process holds (interface and generation engine together). This device does not report its total RAM, so no total is shown. " + _video_mem_line())

## The second half of both tooltips above, shared because the sentence is the
## same fact whichever branch printed the numerator -- and because writing it
## twice is how the two drift.
##
## `String.humanize_size` rather than `_gb()`: these three are tens of
## megabytes on a 2D shell, and `_gb()` floors to `0 MB` under a megabyte,
## which would print a real buffer allocation as nothing.
##
## **A total of zero is dashed, not printed.** `0 B` is the most plausible
## wrong number this row could carry -- it reads as a measurement rather than
## as an absence, which is `MISTAKES.md`'s own "never encode no value as a
## plausible value" row. Measured both ways on 2026-09-06 with
## `_perfwin_probe.gd`, same build, same machine:
##
##   windowed    34.52 MiB total -- textures 26.28 MiB, buffers 8.24 MiB
##   --headless   0 B    total -- textures  0 B,     buffers 0 B
##
## The dummy display server holds no render memory, so a running renderer
## reporting a flat zero is the dead giveaway that nothing is rasterising --
## the gate is that total, not `RenderingServer.get_rendering_device()`, which
## is also null under `gl_compatibility` where the monitors are real
## (`diagnostic_report.gd::_gpu_section` says the same thing about the same
## call).
static func _video_mem_line() -> String:
	var total := int(Performance.get_monitor(Performance.RENDER_VIDEO_MEM_USED))
	if total <= 0:
		return "Video memory is separate and outside this figure, and is not being reported: this session's display server is holding no render memory at all (Godot's own monitors read zero, which is what the headless dummy driver does -- a real window reports tens of MiB)."
	return "Video memory is separate and outside this figure: %s in total -- textures %s, buffers %s (Godot's own render monitors)." % [
		String.humanize_size(total),
		String.humanize_size(int(Performance.get_monitor(Performance.RENDER_TEXTURE_MEM_USED))),
		String.humanize_size(int(Performance.get_monitor(Performance.RENDER_BUFFER_MEM_USED))),
	]

## Coarse GB/MB for the two memory readouts. Same floor logic as `_mb()`, one
## unit up, because a working set is gigabytes and `1638 MB` is harder to read
## against a 12 GB machine than `1.6 GB`.
static func _gb(bytes: int) -> String:
	if bytes <= 0:
		return "0 MB"
	if bytes < 1073741824:
		return "%d MB" % int(round(float(bytes) / 1048576.0))
	return "%.1f GB" % (float(bytes) / 1073741824.0)

# -- §2.5 Tiles & LOD -----------------------------------------------------------

## §2.5 Graphics ▸ Lighting rig defaults. Four ladders over
## `DccSettings.LIGHTING_DEFAULTS`' own keys, plus a reset.
##
## Ladders rather than free numbers because a `PopupMenu` has no slider, and
## the rungs are the values a cartographer actually picks: the eight compass
## bearings for azimuth, the reference's own band for elevation. The per-world
## controls in CARTO stay continuous -- this sets where they START.
const LIGHT_AZ_STEPS: Array[float] = [0.0, 45.0, 90.0, 135.0, 180.0, 225.0, 270.0, 315.0]
## Sun-altitude rungs in degrees. The band is described above as the reference's own; no
## source found for the individual rung values at this line.
const LIGHT_ALT_STEPS: Array[float] = [15.0, 25.0, 35.0, 45.0, 55.0, 65.0, 75.0]
## Ambient-relief rungs (fraction); no source found at this line for the
## individual values.
const LIGHT_AMB_STEPS: Array[float] = [0.0, 0.15, 0.25, 0.35, 0.5, 0.7]
## Relief light counts offered; no source found at this line for the individual
## values.
const LIGHT_NUM_STEPS: Array[float] = [1.0, 2.0, 4.0, 6.0, 8.0, 12.0]

## Builds Preferences ▸ Lighting rig defaults: a source readout row (how many of the four
## keys are stored) and four ladders (azimuth, elevation, ambient, multidirectional lights)
## plus a reset row. Stored rungs are sent on the next Generate; unstored keys send nothing.
## Refreshed on every popup by `_refresh_lighting_menu`; dispatch is `_on_lighting`.
func _build_lighting_menu(p: PopupMenu) -> void:
	_lighting_popup = PopupMenu.new()
	_lighting_popup.name = "LightingRig"
	_shell.style_popup(_lighting_popup)
	## Which of the four keys are actually stored, refreshed on every open.
	## Needed since 2026-09-01, when this menu stopped sending an untouched
	## key: a checked rung no longer proves the user picked it, so the menu
	## has to say which reading it is. Silent chrome for one frame, exactly
	## like the atlas stats row.
	_light_source_idx = _readout(_lighting_popup, "— loading —", "")
	_light_az_popup = _light_ladder("LightAz", "Azimuth", LIGHT_AZ_STEPS,
		ID_LIGHT_AZ_FIRST, "sun_az_deg",
		"Compass bearing the light comes from. 315 deg (north-west) is the cartographic convention -- lighting from the south-east makes ridges read as valleys.")
	_light_alt_popup = _light_ladder("LightAlt", "Elevation", LIGHT_ALT_STEPS,
		ID_LIGHT_ALT_FIRST, "sun_alt_deg",
		"How high the light sits. Low angles lengthen shadows and exaggerate relief; high angles flatten it.")
	_light_amb_popup = _light_ladder("LightAmb", "Ambient", LIGHT_AMB_STEPS,
		ID_LIGHT_AMB_FIRST, "relief_ambient",
		"The floor under the shading -- how much light reaches a slope facing away from the sun. 0 makes shadowed faces black.")
	_light_num_popup = _light_ladder("LightNum", "Multidirectional", LIGHT_NUM_STEPS,
		ID_LIGHT_NUM_FIRST, "relief_lights",
		"Hillshade light directions, evenly spaced from the azimuth. 1 is the reference's exact single-sun shading; more reveals ridges running parallel to the primary sun.")
	_lighting_popup.add_separator()
	## Named the way `Relief exaggeration`'s own `Use the engine's own 3.4x` is
	## named, and for the same reason: it erases the stored keys rather than
	## writing values over them, so a later change to the engine's own rig
	## still reaches anyone who has reset.
	##
	## **It forgets a default; it does not undo one already sent.** Checked
	## against `lib.rs` 2026-09-01: `set_appearance()` writes into
	## `appearance_over`, which nothing clears on Generate -- only
	## `reset_appearance()` and a preset load do. So a rung sent by an earlier
	## Generate is still overriding the tier after this row runs, and the
	## control that takes it back is CARTO ▸ Relief & light's own
	## `Reset to quality tier`. The
	## tooltip says so rather than claiming a reach this row does not have.
	##
	## It used to be called `Reset to the reference rig` and its tooltip said
	## "315 deg / 45 deg / 0.35 ambient / 1 light -- what this build renders
	## with out of the box", which was false in both halves: those four were
	## being *sent* on every Generate even when untouched, and they are not
	## what the engine renders with -- `render.rs` ships 40 deg, 0.34 ambient
	## and 6 lights (10 on Ultra).
	_lighting_popup.add_item("Use the engine's own rig", ID_LIGHT_RESET)
	## `render.rs`'s own rig: six light directions (ten on Ultra), 40 deg
	## elevation, 0.34 ambient -- not the reference HTML's single-sun shading.
	_lighting_popup.set_item_tooltip(_lighting_popup.item_count - 1,
		"Forgets all four stored settings, so this menu stops sending them and a new world takes the app's own default lighting rig instead. That is a multi-light rig, not a single sun. It does NOT undo a setting already applied -- once sent, a value stays an override until CARTO > Relief & light > Reset to quality tier hands it back.")
	_lighting_popup.id_pressed.connect(_on_lighting)
	_lighting_popup.about_to_popup.connect(_refresh_lighting_menu)
	p.add_child(_lighting_popup)
	## IA-3 (D-21): "for new worlds", as Relief exaggeration's row says it too.
	p.add_submenu_item("Lighting rig defaults for new worlds", "LightingRig")
	## **Missing until 2026-09-05, found auditing `command_index.gd`'s chrome
	## skip.** `_light_source_idx` is a readout built with an empty `why` --
	## "Silent chrome for one frame, exactly like the atlas stats row" above --
	## but the atlas stats row's own build calls `_refresh_atlas_cache_menu()`
	## right here, and this one never called its equivalent. A `CommandIndex`
	## built before this submenu is ever opened (every index a cold search
	## builds) read that first, permanent, empty-tooltip frame and, since a
	## disabled+silent row reads as chrome, dropped this row out of the search
	## index entirely -- a real, correctly-marked readout, gone rather than
	## merely unavailable. `command_index.gd::_walk_popup` no longer trusts
	## every readout to be refreshed this eagerly (readouts are exempted from
	## the chrome skip outright), but the row should not have needed that
	## safety net to begin with, so it is fixed here too.
	_refresh_lighting_menu()

## Adds one radio ladder of the lighting rig (`steps` rungs with ids from `first_id`) as its own submenu of the
## lighting popup, under a row named `label`, and returns that submenu so the caller can keep it (`_light_ladders`).
## **Ruling JQ item 1 (owner, 2026-12-07) undoes finding M7 here.** M7 (`PC_SHELL_PROPOSAL.md` s.3.8) flattened the
## four ladders into captioned bands of one popup to save a click; that popup grew to 35 rows and scrolled at every
## window size (`docs/evidence/menu-visual-check-2026-12-05/`), so the owner asked for it shortened. Back to one
## submenu per kind: the lighting popup is seven rows, the longest ladder eight. The rung ids are unchanged, so
## pins, accelerators and the command index are too; each submenu routes to `_on_lighting` as the band did, and
## `_refresh_lighting_menu` stamps the chosen rung onto this row (`_stamp_pref_values`). `tip`, which a band could not
## carry, stays on every rung and goes on the row too. Must never renumber a rung.
func _light_ladder(node_name: String, label: String, steps: Array,
		first_id: int, key: String, tip: String) -> PopupMenu:
	var sub := PopupMenu.new()
	sub.name = node_name
	for i in steps.size():
		sub.add_radio_check_item(_light_rung_text(key, float(steps[i])), first_id + i)
		sub.set_item_tooltip(sub.item_count - 1, tip)
	sub.id_pressed.connect(_on_lighting)
	_shell.style_popup(sub)
	_lighting_popup.add_child(sub)
	_lighting_popup.add_submenu_item(label, node_name)
	_lighting_popup.set_item_tooltip(_lighting_popup.item_count - 1, tip)
	return sub

## Display text of one lighting rung: degrees for the two sun angles, a light count for
## `relief_lights`, otherwise two decimals. Display only; the stored value is the float.
func _light_rung_text(key: String, v: float) -> String:
	match key:
		"sun_az_deg", "sun_alt_deg":
			return "%d deg" % int(v)
		"relief_lights":
			return "1 light (single sun)" if v <= 1.0 else "%d lights" % int(v)
	return "%.2f" % v

## Ladder, its rungs, its id base and its key, in one place so the refresh and
## the handler cannot disagree about which is which.
func _light_ladders() -> Array:
	return [
		[_light_az_popup, LIGHT_AZ_STEPS, ID_LIGHT_AZ_FIRST, "sun_az_deg"],
		[_light_alt_popup, LIGHT_ALT_STEPS, ID_LIGHT_ALT_FIRST, "sun_alt_deg"],
		[_light_amb_popup, LIGHT_AMB_STEPS, ID_LIGHT_AMB_FIRST, "relief_ambient"],
		[_light_num_popup, LIGHT_NUM_STEPS, ID_LIGHT_NUM_FIRST, "relief_lights"],
	]

## What a new world would actually start its rig from, per key: the stored
## rung if there is one, otherwise the engine's own live value, otherwise
## `LIGHTING_DEFAULTS`' label.
##
## The middle term is the one that matters and is why this is not just
## `DccSettings.lighting_defaults()` any more. Since 2026-09-01 that call
## returns *only* stored keys, so an untouched install would leave every
## `cur.get(key, 0.0)` at zero and check the wrong rung in all four ladders --
## azimuth 0 deg, ambient 0.00 -- while the engine went on rendering at 315,
## 40, 0.34 and 6 lights. `_bridge.appearance()` is the merged tier value the
## engine will really use, and degrades to `{}` on a build with no appearance
## API, which is what the third term is for.
func _effective_lighting() -> Dictionary:
	var out: Dictionary = {}
	for k in DccSettings.LIGHTING_DEFAULTS:
		out[k] = float(DccSettings.LIGHTING_DEFAULTS[k])
	if _bridge != null:
		var live: Dictionary = _bridge.appearance()
		for k in DccSettings.LIGHTING_DEFAULTS:
			if live.has(k):
				out[k] = float(live[k])
	out.merge(DccSettings.lighting_defaults(), true)
	return out

## Refreshes the lighting menu on popup: checks the rung NEAREST the effective value per
## key (so an old stored value still reads as checked somewhere) and rewrites the source
## readout to say how many of the four keys are stored here versus following the engine.
## A checked rung on a key that is not stored is the engine's value, not a choice made here.
func _refresh_lighting_menu() -> void:
	if _lighting_popup == null:
		return
	var cur: Dictionary = _effective_lighting()
	var following := PackedStringArray()
	for row in _light_ladders():
		var sub: PopupMenu = row[0]
		var steps: Array = row[1]
		var key := String(row[3])
		if not DccSettings.has_lighting_default(key):
			following.append(key)
		if sub == null:
			continue
		var v := float(cur.get(key, 0.0))
		## Nearest rung, not equality: a value stored before a rung list changed
		## must still read as checked somewhere rather than as nothing checked.
		## It also lands an unstored key on the rung nearest whatever the engine
		## is really using, which is the honest reading of "where a new world
		## starts" -- the readout above says which of the two it is.
		var best := 0
		for i in steps.size():
			if absf(float(steps[i]) - v) < absf(float(steps[best]) - v):
				best = i
		for i in steps.size():
			sub.set_item_checked(sub.get_item_index(int(row[2]) + i), i == best)
	if _light_source_idx >= 0 and _light_source_idx < _lighting_popup.item_count:
		var stored := 4 - following.size()
		_lighting_popup.set_item_text(_light_source_idx,
			"Following the engine" if stored == 0
			else ("All four stored here" if stored == 4
			else "%d of 4 stored here" % stored))
		_lighting_popup.set_item_tooltip(_light_source_idx,
			("Nothing is stored, so this menu sends the engine nothing on the next Generate. "
				+ "Every rung checked below is the one nearest what the engine is rendering "
				+ "with right now, not a choice made here."
				if stored == 0 else
			"A stored rung is sent on the next Generate and overrides the engine's own value. "
				+ "Still following the engine (checked against what it renders with right now): "
				+ " · ".join(following)
				+ ". Use the engine's own rig below forgets the stored ones."
				if stored < 4 else
			"All four rungs are stored here and are sent on the next Generate, overriding the "
				+ "engine's own values. Use the engine's own rig below forgets them."))
	## Ruling JQ item 1: each ladder is a submenu again, so its row shows the rung it starts a new world from.
	_stamp_pref_values(_lighting_popup)

## Serves the lighting ladders: the reset id forgets every stored default; any other id is
## matched to the ladder that owns it and stores that rung. Applies on the next Generate
## (the status line says so); nothing regenerates here. Ids outside every ladder are ignored.
func _on_lighting(id: int) -> void:
	if id == ID_LIGHT_RESET:
		DccSettings.reset_lighting_defaults()
		_refresh_lighting_menu()
		_host.set_status("hint",
			"lighting rig defaults forgotten — nothing is sent on the next Generate; CARTO ▸ Relief & light ▸ Reset to quality tier takes back one already applied", "text_dim")
		return
	for row in _light_ladders():
		var steps: Array = row[1]
		var first := int(row[2])
		var key := String(row[3])
		var i := id - first
		if i >= 0 and i < steps.size():
			DccSettings.set_lighting_default(key, float(steps[i]))
			_refresh_lighting_menu()
			_host.set_status("hint", "lighting default %s = %s (next Generate)" % [
				key, _light_rung_text(key, float(steps[i]))], "text_dim")
			return

## §2.5's Tiled LOD mode, plus the manual mode's own entry point.
func _build_tiled_lod_menu(p: PopupMenu) -> void:
	_tiled_lod_popup = PopupMenu.new()
	_tiled_lod_popup.name = "TiledLod"
	_shell.style_popup(_tiled_lod_popup)
	_tiled_lod_popup.add_radio_check_item("Auto on zoom", ID_LOD_MODE_AUTO)
	_tiled_lod_popup.set_item_tooltip(0,
		## Both gates of `viewport_host.gd::_update_lod()`:
		## `LOD_PX_PER_CELL_THRESHOLD` (1.0) AND `LOD_AUTO_ZOOM` (2.2). The
		## second was missing from this tooltip until 2026-09-24 (B12).
		"The default, and the reference's own: detailed tiles come up by themselves once you have zoomed in past 2.2x and each grid cell covers more than one screen pixel -- both must hold.")
	_tiled_lod_popup.add_radio_check_item("Manual", ID_LOD_MODE_MANUAL)
	_tiled_lod_popup.set_item_tooltip(1,
		"Zooming in never enters the pyramid; use Enter deep detail now below. Panning a deep view stays cheap either way -- the mode is about entering, not about staying.")
	_tiled_lod_popup.add_separator()
	_tiled_lod_popup.add_item("Enter deep detail now", ID_LOD_ENTER_NOW)
	_tiled_lod_popup.add_item("Leave deep detail", ID_LOD_LEAVE_NOW)
	_tiled_lod_popup.id_pressed.connect(_on_tiled_lod)
	_tiled_lod_popup.about_to_popup.connect(_refresh_tiled_lod_menu)
	## Refreshed at build time as well as on `about_to_popup`, matching the
	## atlas pattern this file already cites as its model. Two reasons, and
	## the second is new: `CommandIndex` needs the rows populated before the
	## submenu is ever opened, and so does `_stamp_pref_values()` -- a group
	## with no check yet shows no value at all, by design, so a group whose
	## refresher only ever runs on open would read as having no setting.
	## Measured by `_prefvalue_probe.gd`: 8 of 15 groups carried a value
	## before these three calls existed.
	_refresh_tiled_lod_menu()
	p.add_child(_tiled_lod_popup)
	p.add_submenu_item("Tiled LOD", "TiledLod")

## Refreshes Tiled LOD on popup: ticks Auto/Manual and gates "Enter deep detail now" and
## "Leave deep detail" with a reason each (already in / not in deep detail; leaving under
## Auto would be undone by the next camera move). Needs a viewport exposing `lod_auto`;
## otherwise it leaves the menu untouched.
func _refresh_tiled_lod_menu() -> void:
	if _tiled_lod_popup == null or _host == null or _host.viewport == null:
		return
	var vp = _host.viewport
	if not vp.has_method("lod_auto"):
		return
	var auto: bool = vp.lod_auto()
	_tiled_lod_popup.set_item_checked(0, auto)
	_tiled_lod_popup.set_item_checked(1, not auto)
	var up: bool = vp.lod_active()
	var enter_i := _tiled_lod_popup.get_item_index(ID_LOD_ENTER_NOW)
	var leave_i := _tiled_lod_popup.get_item_index(ID_LOD_LEAVE_NOW)
	## Both rows say why they cannot run, rather than only greying out.
	_tiled_lod_popup.set_item_disabled(enter_i, up)
	_tiled_lod_popup.set_item_tooltip(enter_i, "Already in the deep-detail view." if up
		else "Brings the tile pyramid up at the current camera. Needs the camera zoomed past the detail threshold -- it will say so if it is not.")
	## Leaving under Auto would be undone by the next camera move, so it is
	## refused with that as the reason instead of being offered and reverting.
	_tiled_lod_popup.set_item_disabled(leave_i, not up or auto)
	_tiled_lod_popup.set_item_tooltip(leave_i,
		"Not in the deep-detail view." if not up
		else ("Auto mode would bring it straight back on the next camera move. Switch to Manual first." if auto
			else "Drops back to the base raster without moving the camera."))

## Serves Tiled LOD: the mode rows store the choice in `DccSettings` AND the viewport;
## Enter asks the viewport to enter deep detail and reports when the camera is not zoomed
## in far enough; Leave releases it. Needs a viewport with `set_lod_auto`; redraws the menu.
func _on_tiled_lod(id: int) -> void:
	if _host == null or _host.viewport == null:
		return
	var vp = _host.viewport
	if not vp.has_method("set_lod_auto"):
		return
	match id:
		ID_LOD_MODE_AUTO, ID_LOD_MODE_MANUAL:
			var auto := id == ID_LOD_MODE_AUTO
			DccSettings.set_lod_auto(auto)
			vp.set_lod_auto(auto)
			_host.set_status("hint", "tiled LOD: %s" % (
				"auto on zoom" if auto else "manual — use Enter deep detail now"), "text_dim")
		ID_LOD_ENTER_NOW:
			if vp.request_lod_entry():
				_host.set_status("hint", "deep detail on", "text_dim")
			else:
				_host.set_status("hint",
					"not zoomed in far enough for deep detail — zoom in, then try again", "text_dim")
		ID_LOD_LEAVE_NOW:
			vp.release_lod_entry()
			_host.set_status("hint", "deep detail off", "text_dim")
	_refresh_tiled_lod_menu()

## §2.5: "Tile size · LOD levels — 256/512/1024; levels 0–8 (#lodMaxLevel)."
##
## The tile size is real and was never called from here: `atlas_tile_size()`
## and `atlas_set_tile_size()` are both on the bridge, and the collapsed row
## this replaces said so in its own tooltip for six days.
##
## **The levels half is live since 2026-08-30, and the thing that unblocked it
## was a settings key, not an engine call.** The reason that stood here was
## right about the blocker: bake depth already had ONE owner, the WORLD dock's
## Finalize foot, and it was a private field, so a ladder here would have been
## a copy free to disagree with the number `bake_all()` is actually called
## with. Promoting it to `DccSettings.bake_depth()` -- read by BOTH surfaces,
## re-read by the dock on every atlas refresh -- removes the objection rather
## than working around it.
##
## The range is §2.5's own 0-8. The engine's ceiling is higher
## (`lod_bridge::MAX_LEVEL` is 16 since Ruling FG), so the clamp is the spec's, not a
## capability limit. Each rung carries its tile count, because depth 8 is
## 87 381 tiles and a synchronous bake that deep is a decision rather than a
## click -- the same reason the dock already prints the count before the user
## commits.
func _build_atlas_tiles_menu(p: PopupMenu) -> void:
	_tile_size_popup = PopupMenu.new()
	_tile_size_popup.name = "AtlasTileSize"
	_shell.style_popup(_tile_size_popup)
	for i in ATLAS_TILE_SIZES.size():
		_tile_size_popup.add_radio_check_item("%d px" % ATLAS_TILE_SIZES[i],
			ID_LOD_TILE_FIRST + i)
	## PC-9 / finding M7 (`PC_SHELL_PROPOSAL.md` s.3.8): "LOD levels" was a third-level submenu of this popup
	## (`Preferences > Tile size · LOD levels > LOD levels > LOD 0-n`). It is a captioned band of this popup now,
	## same ids, so one popup serves both ladders: each handler ignores the other's ids. The band's tooltip,
	## which the parent row carried, is on every rung. Tile size stays first (rows 0-2) because
	## `_refresh_tile_size_menu()` addresses them by index.
	_tile_size_popup.add_separator("LOD LEVELS")
	_lod_levels_popup = _tile_size_popup
	for d in range(0, 9):
		_lod_levels_popup.add_radio_check_item("LOD 0–%d   %s tile%s" % [
			d, _pyramid_tiles(d), "" if d == 0 else "s"], ID_LOD_LEVEL_FIRST + d)
		_lod_levels_popup.set_item_tooltip(_lod_levels_popup.item_count - 1,
			"How deep Bake ALL levels & finalize goes. The same setting as WORLD > Finalize > Bake depth -- one store, two entry points.")
	_tile_size_popup.id_pressed.connect(_on_lod_levels)
	_tile_size_popup.about_to_popup.connect(_refresh_lod_levels_menu)
	_tile_size_popup.id_pressed.connect(_on_tile_size)
	_tile_size_popup.about_to_popup.connect(_refresh_tile_size_menu)
	p.add_child(_tile_size_popup)
	p.add_submenu_item("Tile size · LOD levels", "AtlasTileSize")
	_refresh_tile_size_menu()

## Tiles in a pyramid of `depth` levels: (4^(depth+1) - 1) / 3, thousands
## separated. Duplicated from `world_workspace.gd::_pyramid_tiles` on purpose
## and it is four lines of exact arithmetic, not a shared value: making this a
## helper on a third object to serve two label builders is the abstraction the
## `/ponytail` rule exists to refuse. The NUMBER that must not diverge is the
## depth, and that is a settings key, not this.
func _pyramid_tiles(depth: int) -> String:
	var n := 0
	for z in range(0, depth + 1):
		n += (1 << z) * (1 << z)
	var out := ""
	var txt := str(n)
	for i in txt.length():
		if i > 0 and (txt.length() - i) % 3 == 0:
			out += " "
		out += txt[i]
	return out

## Ticks the bake-depth ladder (LOD 0-8) from `DccSettings.bake_depth()`, the same key
## the WORLD dock's Finalize foot reads. Settings only; baking is not triggered here.
func _refresh_lod_levels_menu() -> void:
	if _lod_levels_popup == null:
		return
	var cur := DccSettings.bake_depth()
	for d in range(0, 9):
		_lod_levels_popup.set_item_checked(_lod_levels_popup.get_item_index(ID_LOD_LEVEL_FIRST + d), d == cur)

## Serves the bake-depth ladder: stores depth 0-8 in `DccSettings` (the engine's ceiling
## is higher; the range is the spec's), re-ticks, nudges the atlas dock, and reports the
## tile count. Does not bake anything. Ids outside 0-8 are ignored.
func _on_lod_levels(id: int) -> void:
	var d := id - ID_LOD_LEVEL_FIRST
	if d < 0 or d > 8:
		return
	DccSettings.set_bake_depth(d)
	_refresh_lod_levels_menu()
	## The dock re-reads the key on its own atlas refresh, but nudging it here
	## means the change is visible immediately rather than at the next bake or
	## cache change -- the same courtesy `_on_tile_size` already does.
	if _host != null and _host.has_method("refresh_atlas_status"):
		_host.refresh_atlas_status()
	_host.set_status("hint", "bake depth set to LOD 0–%d (%s tile%s)" % [
		d, _pyramid_tiles(d), "" if d == 0 else "s"], "text_dim")

## Locked once anything is baked, and this is a real constraint rather than
## caution: `atlas_set_tile_size()` writes `bake.tile_size` and nothing else
## (`lib.rs` line 7273), so chunks already on disk keep the size they were
## written at. Changing it with a populated atlas mixes two tile sizes under
## one world key. Clearing the cache first is the way through, which is why
## `Atlas cache ▸ Clear` sits directly below this row.
func _refresh_tile_size_menu() -> void:
	var st: Dictionary = _bridge.atlas_status()
	## `st` is `{}` mid-generation (gated) and `atlas_tile_size()` then serves its last-seen value,
	## so the tick stays on the real size rather than moving to a guessed one.
	var cur := int(st.get("tile_size", _bridge.atlas_tile_size()))
	var baked := int(st.get("chunks", 0))
	for i in ATLAS_TILE_SIZES.size():
		_tile_size_popup.set_item_checked(i, ATLAS_TILE_SIZES[i] == cur)
		_tile_size_popup.set_item_disabled(i, baked > 0)
		_tile_size_popup.set_item_tooltip(i, "" if baked <= 0 else
			"%d chunk%s already baked at %d px. Clear the atlas cache below first -- a size change does not rewrite tiles already on disk." % [
				baked, "" if baked == 1 else "s", cur])

## Serves the atlas tile-size ladder: sets the bridge's tile size, re-ticks and nudges the
## atlas dock. It applies to the NEXT bake and re-renders nothing already baked.
func _on_tile_size(id: int) -> void:
	var i := id - ID_LOD_TILE_FIRST
	if i < 0 or i >= ATLAS_TILE_SIZES.size():
		return
	## Mid-generation the worker holds `WorldGen`: refuse with the shared line, not silently.
	if _host._engine_busy_for_history("Atlas tile size"):
		return
	_bridge.set_atlas_tile_size(ATLAS_TILE_SIZES[i])
	_refresh_tile_size_menu()
	if _host.has_method("refresh_atlas_status"):
		_host.refresh_atlas_status()
	_host.set_status("hint", "tile size %d px — applies to the next bake" % ATLAS_TILE_SIZES[i],
		"text_dim")

## §2.5: "Atlas cache — size cap in GB + Clear (#lodBakeBtn,
## #lodClearAtlasBtn)."
##
## Clear is the same action as `Memory ▸ Clear caches…` and goes through the
## same `_clear_caches()` -- one implementation, two entry points, the shape
## `Storage locations…` already has in File and Preferences, not a second
## clearer. The reference's Refine pass was the third row here, left for the
## WORLD tool-options bar on 2026-09-05 and returned 2026-09-21 (Ruling U) --
## the note below the `_build_atlas_cap_menu()` call says the current story.
##
## # The atlas is still write-only, and every row here says so (2026-08-31)
##
## Bake fills the store; nothing reads it back at draw time. That is not an
## oversight that a one-line branch closes, and the reason changed on
## 2026-09-21 without the conclusion changing. Both halves are pictures now:
## a baked chunk is `atlas_tile_png`'s **Relief** colouring (the hypsometric
## height ramp), while the tile `_build_lod_tile()` draws is the **biome**
## colouring the map itself uses (`render::render_biome_tile_rgba`,
## `LOD_DETAIL_SCOPE.md` LOD-D2). Substituting one for the other would put a
## second, disagreeing picture on top of the map -- which is the owner's own
## "a zoom action exposes the underlying heightmap", the pre-2026-08-23 defect
## verbatim. Until the bake stores the same coloriser the screen runs, or a
## second material path draws a Relief chunk deliberately, the honest thing is
## what these tooltips do: describe the cache, the skip and the finalize lock,
## and promise no read.
##
## (Until LOD-D2 the argument ran the other way -- a live tile was a
## relief-detail shade ratio rather than a picture, so the mismatch was of
## *kind* rather than of palette. The stored chunk has not moved.)
func _build_atlas_cache_menu(p: PopupMenu) -> void:
	_atlas_popup = PopupMenu.new()
	_atlas_popup.name = "AtlasCache"
	_shell.style_popup(_atlas_popup)
	_atlas_stats_idx = 0
	## Same as the Asset pack stats row above: silent chrome for one frame,
	## then a live store readout with its own tooltip.
	_readout(_atlas_popup, "— loading —", "")
	_build_atlas_cap_menu(_atlas_popup)
	## **`Refine detail for the current view` is back in this submenu,
	## 2026-09-21, owner Ruling U.** It left here 2026-09-05
	## (`LARGE_ITEM_RULINGS.md` item 4) for the WORLD tool-options bar beside
	## Bake & finalize. The 2026-09-07 design canvas (`design/Cartalith Menu
	## Structure v3.dc.html`) never drew it there, though -- its GENERATE panel
	## states atlas/LOD work belongs under Preferences ▸ Tiles & LOD, matching
	## `03-menu-bar.md` §6.5's TILES & LOD block, which has always drawn it
	## here. The canvas postdates the ruling it revisits, so per this
	## project's own "the newer canvas wins" rule the owner has ruled to
	## follow it back to this submenu.
	##
	## The pass (`refine_current_view()`) never left this file; only its
	## presser moved, and has now moved back to this popup's own
	## `id_pressed` handler below. The tooltip is unchanged -- `REFINE_TOOLTIP`
	## is still where the "does NOT speed up panning back" limit is written
	## down, and staying a shared constant costs nothing now that there is
	## only the one caller again.
	##
	## **The command-index entry went with the row, both ways.** It needed an
	## `EXTRAS` row while off the menu bar (`command_index.gd`'s own header);
	## now that it is a real `PopupMenu` row again, `_add_menu_commands()`
	## finds it by walking the tree the same as any other row, and the
	## `EXTRAS` row has been removed rather than left as a silent duplicate.
	_atlas_popup.add_item("Refine detail for the current view", ID_LOD_REFINE_VIEW)
	_atlas_popup.set_item_tooltip(_atlas_popup.item_count - 1, REFINE_TOOLTIP)
	## **Ruling AT (2026-09-24): the manual viewshed refine, beside the row it
	## is named after.** Same vocabulary and same "current view" scope as
	## `Refine detail for the current view` above, but a different product:
	## that bakes terrain tiles into the atlas cache, this re-runs the landmark
	## pass's visibility analysis at higher fidelity over the view and **saves
	## the result with the project** (`entities/landmarks.json`). It is gated on
	## the binding, not on a pyramid being up: it needs only a world and a view.
	if _engine_has("landmark_refine_view") and _engine_has("landmark_refine_status"):
		_atlas_popup.add_item("Refine viewshed for the current view", ID_LOD_REFINE_VIEWSHED)
		_atlas_popup.set_item_tooltip(_atlas_popup.item_count - 1, REFINE_VIEWSHED_TOOLTIP)
		_viewshed_status_idx = _readout(_atlas_popup, "Viewshed: never refined", "")
	else:
		## `landmark_refine_view()` / `landmark_refine_status()` missing.
		_todo(_atlas_popup, "Refine viewshed for the current view",
			"This version of the app can't do that yet -- an update is needed to add it.")
	_atlas_popup.add_separator()
	## **The portable pair, wired 2026-09-01.** `atlas_export_zip(gzip)` and
	## `atlas_import_zip(bytes)` have been bound, wrapped in
	## `engine_bridge.gd` and exercised by `_bake_probe.gd` since the store
	## existed, with no row anywhere -- so a bake that costs minutes could
	## not be moved to a second machine even though the engine could do it
	## in one call. `atlas_export_zip`'s own doc comment names this submenu
	## as where the two rows belong; this is that.
	##
	## **These move the cache, not the world.** An imported archive is filed
	## under the world key it was baked from, never this session's
	## (`atlas_import_zip`'s own note), so importing someone else's atlas
	## cannot silently serve their terrain as yours. `matches_current` is
	## what says whether the two agree, and the status line reports it.
	if _engine_has("atlas_export_zip"):
		_atlas_popup.add_item("Export atlas…", ID_LOD_EXPORT_ATLAS)
		_atlas_popup.set_item_tooltip(_atlas_popup.item_count - 1,
			"Writes this world's baked chunks to one portable .zip -- the archive another machine can import to skip the bake. It carries the cache only: the world, its parameters and every edit live in the project .zip and are not in this file.")
	else:
		## `atlas_export_zip()` missing.
		_todo(_atlas_popup, "Export atlas…",
			"This version of the app can't do that yet -- an update is needed to add it.")
	if _engine_has("atlas_import_zip"):
		_atlas_popup.add_item("Import atlas…", ID_LOD_IMPORT_ATLAS)
		_atlas_popup.set_item_tooltip(_atlas_popup.item_count - 1,
			"Reads a portable atlas .zip into this machine's store, filed under the world it was baked from. It only helps a matching world, and only by letting Bake skip chunks it already has -- the map's detailed tiles are still drawn fresh either way. The status line says whether this world matches.")
	else:
		## `atlas_import_zip()` missing.
		_todo(_atlas_popup, "Import atlas…",
			"This version of the app can't do that yet -- an update is needed to add it.")
	_atlas_popup.add_separator()
	_atlas_popup.add_item("Clear atlas cache now…", ID_LOD_CLEAR_ATLAS)
	_atlas_popup.set_item_tooltip(_atlas_popup.item_count - 1,
		"The same action as Preferences > Memory > Clear caches (all worlds)..., confirmation and all -- one clearer with two entry points, since SS2.5 lists it in both groups.")
	_atlas_popup.id_pressed.connect(func(id: int):
		if id == ID_LOD_CLEAR_ATLAS:
			_clear_caches()
		elif id == ID_LOD_REFINE_VIEW:
			_refine_current_view_busy()
		elif id == ID_LOD_REFINE_VIEWSHED:
			refine_viewshed_for_view()
		elif id == ID_LOD_EXPORT_ATLAS:
			_export_atlas()
		elif id == ID_LOD_IMPORT_ATLAS:
			_import_atlas())
	_atlas_popup.about_to_popup.connect(_refresh_atlas_cache_menu)
	p.add_child(_atlas_popup)
	p.add_submenu_item("Atlas cache", "AtlasCache")
	_refresh_atlas_cache_menu()

## §2.5's `Atlas cache ▸ Size cap · GB`, live since 2026-08-31.
##
## The reason that stood on this row was true and named its own blocker
## exactly -- *"a cap needs an eviction policy … there is no access order or
## level priority recorded to choose by"* -- and the engine grew one:
## `atlas_evict_to(max_bytes)`, which returns the bytes it freed. What is left
## here is the ladder and the key, which is what that reason predicted the GB
## half would be (*"would mirror Performance ▸ VRAM budget"*), so the ladder
## is that one's shape.
##
## Guarded on the binding: on an older native library the row goes back to
## being disabled, because a cap nothing enforces is a number pretending to be
## a setting.
func _build_atlas_cap_menu(p: PopupMenu) -> void:
	## `atlas_evict_to()` missing -- the cache is real and measured
	## (`atlas_status` reports chunks and bytes) but there is nothing to
	## enforce a cap set here yet.
	if not (_bridge.has_method("atlas_evict_to") and _engine_has("atlas_evict_to")):
		_todo(p, "Size cap · GB",
			"This version of the app can't do that yet -- an update is needed to add it. Setting a cap here would be a number nothing enforces.")
		return
	## PC-9 / finding M7 (`PC_SHELL_PROPOSAL.md` s.3.8): "Size cap · GB" was a third-level submenu of Atlas cache
	## (`Preferences > Atlas cache > Size cap · GB > n GB`). Its rungs are a captioned band of `p` (the Atlas cache
	## popup) now, same ids; `_on_atlas_cap` ignores every id outside its ladder, so it shares the popup's
	## `id_pressed` with the Refine, Export and Clear rows. The parent row's tooltip is on every rung but the
	## first, which keeps its own ("No cap").
	_atlas_cap_popup = p
	p.add_separator("SIZE CAP · GB")
	for i in DccSettings.ATLAS_CAP_CHOICES.size():
		var gb: float = DccSettings.ATLAS_CAP_CHOICES[i]
		var text := "No cap"
		if gb > 0.0:
			text = ("%.1f GB" % gb) if gb < 1.0 else ("%d GB" % int(gb))
		_atlas_cap_popup.add_radio_check_item(text, ID_ATLAS_CAP_FIRST + i)
		if i == 0:
			p.set_item_tooltip(p.item_count - 1,
				"The default, and what the atlas did before a cap existed: it grows until Clear atlas cache now, and nothing trims it.")
		else:
			p.set_item_tooltip(p.item_count - 1,
			"A ceiling on the baked tile store. Enforced when the cap is set and whenever this menu is opened -- a cap the app honoured only at the moment it was typed would let the very next bake walk past it. Nothing is lost that cannot be rebuilt: every evicted chunk is re-bakeable from WORLD > Finalize, which is why this trims without asking and Clear atlas cache now (which also releases the finalize lock) asks first.")
	p.id_pressed.connect(_on_atlas_cap)
	p.about_to_popup.connect(_refresh_atlas_cap_menu)
	_refresh_atlas_cap_menu()

## Ticks the atlas disk-cap ladder from `DccSettings.atlas_cap_gb()` (<= 0 means no cap).
func _refresh_atlas_cap_menu() -> void:
	if _atlas_cap_popup == null:
		return
	var cur := DccSettings.atlas_cap_gb()
	for i in DccSettings.ATLAS_CAP_CHOICES.size():
		_atlas_cap_popup.set_item_checked(_atlas_cap_popup.get_item_index(ID_ATLAS_CAP_FIRST + i),
			is_equal_approx(DccSettings.ATLAS_CAP_CHOICES[i], cur))

## Serves the atlas disk-cap ladder: stores the cap, then immediately trims the store to it
## (`_enforce_atlas_cap`) and says how much was freed, or that the store is already under it.
## Must refresh the cache menu afterwards since the byte counts changed.
func _on_atlas_cap(id: int) -> void:
	var i := id - ID_ATLAS_CAP_FIRST
	if i < 0 or i >= DccSettings.ATLAS_CAP_CHOICES.size():
		return
	DccSettings.set_atlas_cap_gb(DccSettings.ATLAS_CAP_CHOICES[i])
	_refresh_atlas_cap_menu()
	var freed := _enforce_atlas_cap()
	if freed > 0:
		_host.set_status("hint", "atlas trimmed to the cap -- %s freed" % _gb(freed), "text_dim")
	else:
		_host.set_status("hint",
			"atlas cap off" if DccSettings.ATLAS_CAP_CHOICES[i] <= 0.0
			else "atlas cap set -- the store is already under it", "text_dim")
	_refresh_atlas_cache_menu()

## Trim the store to the stored cap; returns the bytes freed. Zero for "no
## cap", zero when the store is already under it, and zero on a build with no
## `atlas_evict_to` -- so every caller can treat a zero as "say nothing".
func _enforce_atlas_cap() -> int:
	if not (_bridge.has_method("atlas_evict_to") and _engine_has("atlas_evict_to")):
		return 0
	var gb := DccSettings.atlas_cap_gb()
	if gb <= 0.0:
		return 0
	return int(_bridge.atlas_evict_to(int(gb * 1073741824.0)))

## The live store, from `atlas_status()` -- the same dictionary the status
## bar's `atlas` slot already reads, so the menu cannot report a different
## cache than the bar does.
func _refresh_atlas_cache_menu() -> void:
	if _atlas_stats_idx < 0:
		return
	_refresh_viewshed_status()
	## Enforce first, then read: otherwise this menu would print a size the cap
	## is about to invalidate, which is the one thing a status readout must not
	## do. Silent when it frees nothing.
	var freed := _enforce_atlas_cap()
	if freed > 0:
		_host.set_status("hint", "atlas trimmed to the cap -- %s freed" % _gb(freed), "text_dim")
	var st: Dictionary = _bridge.atlas_status()
	if st.is_empty():
		_atlas_popup.set_item_text(_atlas_stats_idx, "No atlas available")
		## `atlas_status()` missing.
		_atlas_popup.set_item_tooltip(_atlas_stats_idx,
			"This version of the app can't report the atlas cache yet -- an update is needed to add it.")
		return
	var chunks := int(st.get("chunks", 0))
	var deepest := int(st.get("deepest_level", -1))
	_atlas_popup.set_item_text(_atlas_stats_idx, "%d chunk%s · %s · %s" % [
		chunks, "" if chunks == 1 else "s", String(st.get("bytes_text", "0 B")),
		"empty" if deepest < 0 else "to LOD %d" % deepest])
	_atlas_popup.set_item_tooltip(_atlas_stats_idx,
		"%s\nRoot: %s" % [String(st.get("text", "")), String(st.get("root", ""))])
	## **The tooltip has to move with the disabling, and until 2026-09-03 it did
	## not.** This row was built with one build-time sentence -- *"The same
	## action as Preferences > Memory > Clear caches (all worlds)..., confirmation and all"* --
	## and a comment here used to argue that Clear, unlike Export below, need
	## not say why it goes dark. That was wrong for one reader in particular:
	## `command_index.gd` takes a disabled row's tooltip as its `why`, so the
	## searchable index carried Clear as an unavailable command whose stated
	## reason was a description of what the command *does*. A sentence that
	## looks like a checked reason and is not one is worse than a blank, which
	## is the whole premise of `_todo()`'s signature.
	##
	## `_clear_caches()` already refuses on exactly this condition, with
	## exactly this wording (*"nothing baked for this world"*), so the row now
	## says up front what the handler would have said after the click. The
	## cross-reference survives, on the enabled branch where it is the useful
	## half: two entry points, one clearer, because SS2.5 lists it in both
	## groups.
	var clear_idx := _atlas_popup.get_item_index(ID_LOD_CLEAR_ATLAS)
	if clear_idx >= 0:
		_atlas_popup.set_item_disabled(clear_idx, chunks <= 0)
		_atlas_popup.set_item_tooltip(clear_idx,
			"Nothing is baked for this world, so there is no cache to clear. Bake ALL levels & finalize (WORLD dock), or Refine detail for the current view above, first."
			if chunks <= 0 else
			"Deletes this world's %d baked chunk%s (%s), asking first. The same action as Preferences > Memory > Clear caches (all worlds)..., confirmation and all -- one clearer with two entry points, since SS2.5 lists it in both groups." % [
				chunks, "" if chunks == 1 else "s", String(st.get("bytes_text", "0 B"))])
	## Export has exactly the same precondition Clear does -- an empty store
	## exports an empty `PackedByteArray`, which would write a .zip holding
	## nothing -- so it takes the same gate and says so the same way.
	## Import is deliberately NOT gated on `chunks`: reading an archive in is
	## the one atlas action that is useful precisely when the store is empty.
	##
	## Both empty-state sentences name the dock's button exactly: it reads
	## `Bake ALL levels & finalize` (`world_workspace.gd`'s `_bake_button`),
	## where this row used to send the user to a "Bake ALL levels" that is not
	## what any control is called. Corrected 2026-09-03.
	var exp_idx := _atlas_popup.get_item_index(ID_LOD_EXPORT_ATLAS)
	if exp_idx >= 0:
		_atlas_popup.set_item_disabled(exp_idx, chunks <= 0)
		_atlas_popup.set_item_tooltip(exp_idx,
			"Nothing is baked for this world, so there is nothing to export. Bake ALL levels & finalize (WORLD dock), or Refine detail for the current view above, first."
			if chunks <= 0 else
			"Writes this world's %d baked chunk%s (%s) to one portable .zip -- the archive another machine can import to skip the bake. It carries the cache only: the world, its parameters and every edit live in the project .zip and are not in this file." % [
				chunks, "" if chunks == 1 else "s", String(st.get("bytes_text", "0 B"))])

## `Atlas cache ▸ Export atlas…`. One engine call, one file write.
##
## `DccBrowseDialog.choose_save_path`, not a stock `FileDialog`, for the
## reason `app.gd`'s Save-as already gives; and `exports` is the storage
## root this belongs under rather than `atlas_cache`, which names where
## the LIVE store is and is not somewhere a user should be steered to
## drop an archive.
##
## `gzip` is true: the chunk `rg16` payloads compress and the PNGs are
## stored either way (`atlas_export_zip`'s own note), so the flag costs
## nothing and the archive is the one worth moving over a network.
##
## An empty return is "nothing baked", not a failure -- but the row is
## disabled in that case, so reaching it here means the export itself
## failed and it is reported as one.
func _export_atlas() -> void:
	var st: Dictionary = _bridge.atlas_status()
	if int(st.get("chunks", 0)) <= 0:
		_host.set_status("hint", "nothing baked for this world — nothing to export", "text_dim")
		return
	var start := DccSettings.storage_root("exports")
	DccBrowseDialog.choose_save_path(_host, "Export atlas cache", "zip", start,
		"The baked tile pyramid only. The world itself is saved from File > Save project.",
		"atlas.zip", func(path: String):
			## Under the busy overlay since 2026-10-12: the zip is built in one engine call
			## and written in one buffer, both on the main thread.
			if _host.has_method("busy_run"):
				_host.busy_run("exporting atlas cache…", _write_atlas_export.bind(path))
			else:
				_write_atlas_export(path))

## `_export_atlas()`'s write, lifted out of its picker callback unchanged (2026-10-12) so it can run
## under `DccApp.busy_run`: builds the archive, writes it to `path`, and reports each outcome --
## empty archive, unwritable file, success -- on the status line. Synchronous.
func _write_atlas_export(path: String) -> void:
	var bytes: PackedByteArray = _bridge.atlas_export_zip(true)
	if bytes.is_empty():
		_host.set_status("hint", "atlas export produced no data", "warn")
		return
	var f := FileAccess.open(path, FileAccess.WRITE)
	if f == null:
		_host.set_status("hint", "could not write %s (error %d)" % [
			path.get_file(), FileAccess.get_open_error()], "warn")
		return
	f.store_buffer(bytes)
	f.close()
	_host.set_status("hint", "atlas exported — %s, %s" % [
		path.get_file(), _gb(bytes.size())], "text_dim")

## `Atlas cache ▸ Import atlas…`, the read half.
##
## The status line reports `matches_current` because that is the only
## thing distinguishing a useful import from an inert one: the archive is
## always filed under the world key it was baked from, so importing one
## from a different world stores chunks this session will never read.
## Saying "for a different world" is the honest report of a call that did
## exactly what it promised and still bought this world nothing.
func _import_atlas() -> void:
	var start := DccSettings.storage_root("exports")
	DccBrowseDialog.choose_file(_host, "Import atlas cache", PackedStringArray(["zip"]),
		start, "A portable atlas archive, as written by Export atlas…. Not a project .zip.",
		func(path: String):
			var f := FileAccess.open(path, FileAccess.READ)
			if f == null:
				_host.set_status("hint", "could not read %s (error %d)" % [
					path.get_file(), FileAccess.get_open_error()], "warn")
				return
			var bytes := f.get_buffer(f.get_length())
			f.close()
			var r: Dictionary = _bridge.atlas_import_zip(bytes)
			if not bool(r.get("ok", false)):
				_host.set_status("hint", "atlas import failed: %s" % String(r.get("error", "unknown")), "warn")
				return
			var n := int(r.get("chunks", 0))
			_host.set_status("hint", "imported %d chunk%s %s" % [n, "" if n == 1 else "s",
				## A matching atlas does not stop tile synthesis -- nothing reads
				## the store at draw time (header note above; B12, 2026-09-24).
				"for this world (Bake will skip them)" if bool(r.get("matches_current", false))
				else "— baked from a DIFFERENT world, so they do not apply to this one"],
				"text_dim")
			if _host.has_method("refresh_atlas_status"):
				_host.refresh_atlas_status()
			_refresh_atlas_cache_menu())

## §2.5: "Clear caches… — **Confirmation**; clears atlas + field caches, never
## project data."
##
## **The confirmation was missing.** The row fired the moment it was clicked,
## and it is genuinely destructive twice over: it deletes every baked chunk
## (minutes of bake time, and `bake_all` at depth 5 is 1365 tiles) and it
## clears the finalize lock, so a finalized world silently becomes editable
## again. `Assets ▸ Clear library…` is marked destructive and does confirm;
## this one is at least as destructive and did not. The freed-bytes figure the
## old handler only printed *afterwards* is what the prompt shows *first*.

## Give a hand-built dialog its title back on a phone.
##
## `DccWidgets.phone_window()` sets `borderless`, and that is deliberate: the
## embedded window's title bar is drawn by the PARENT viewport at the parent's
## scale, so it does not grow with `content_scale_factor` and its close box
## lands at about 5 dp. The documented consequence is that each window carries
## its own titled header inside the content -- and the three dialogs in this
## file that build a `body` did not, so on a phone they opened with no name at
## all, the destructive "Clear cached tiles?" among them.
##
## Wrapping rather than prepending, because `phone_head()` appends to the
## container it is given and `body` already holds its content by this point;
## re-ordering children after the fact is the fragile version of this.
##
## `vault_window.gd` and `cartography_workspace.gd` solve the same problem
## inline at their single sites. Three sites in one file earns a helper.
func _phone_title(d: AcceptDialog, body: Control) -> void:
	if not _host.is_phone():
		return
	var wrap := VBoxContainer.new()
	wrap.add_theme_constant_override("separation", 0)
	d.remove_child(body)
	d.add_child(wrap)
	DccWidgets.phone_head(wrap, d.title, "")
	wrap.add_child(body)
	body.size_flags_vertical = Control.SIZE_EXPAND_FILL

## Preferences ▸ Clear cached tiles: refuses with a hint when nothing is baked; otherwise
## asks first (`DccWidgets.confirm`) naming the chunk count and size it will delete. On
## confirm it clears the atlas only (never the world, parameters or edits; a finalized
## world is unlocked by this) and refreshes the atlas status and menus.
func _clear_caches() -> void:
	var st: Dictionary = _bridge.atlas_status()
	var chunks := int(st.get("chunks", 0))
	var freed := String(st.get("bytes_text", "0 B"))
	if chunks <= 0:
		_host.set_status("hint", "nothing baked for this world — no cache to clear", "text_dim")
		return
	## `DccWidgets.confirm()`. This site was the awkward one of the four -- the
	## other three build a `body` VBox a `phone_head()` can head, and this one
	## used `dialog_text` with no container at all, so it looked like it needed
	## a second remedy. It does not: text-plus-a-verb IS `confirm()`'s shape,
	## and the helper builds the phone body, draws the header, runs the fit and
	## presents it.
	##
	## It also disarms the ordering trap for free: `confirm()` sets the caller's
	## `ok_text` AFTER `phone_window()`, which sets `ok_button_text` to
	## "Close". Written by hand here, "Clear 412 MB" would have become
	## "Close" on phones only -- on the most destructive prompt in this file,
	## whose whole point is naming what it is about to delete.
	DccWidgets.confirm(_host, "Clear cached tiles?",
		("Deletes %d baked chunk%s (%s) for this world.\n\n"
			+ "The world itself, its parameters and every edit are untouched -- only the "
			+ "rendered tile pyramid goes, and it can be baked again from WORLD > Finalize. "
			+ "%s") % [chunks, "" if chunks == 1 else "s", freed,
				"This world is finalized; clearing releases that lock, because a lock protecting nothing would strand it read-only."
					if bool(st.get("finalized", false)) else ""],
		"Clear %s" % freed,
		func():
			var n := _bridge.atlas_clear()
			_host.set_status("hint", "cleared %d baked chunk%s (%s)" % [
				n, "" if n == 1 else "s", freed], "text_dim")
			if _host.has_method("refresh_atlas_status"):
				_host.refresh_atlas_status()
			_refresh_atlas_cache_menu()
			_refresh_tile_size_menu())

## F40: Preferences ▸ Reset to default settings…. Says what goes and what stays before doing anything, then calls
## `DccSettings.reset_to_defaults()`, which copies the old file aside first (that backup is the undo).
func _reset_settings() -> void:
	DccWidgets.confirm(_host, "Reset to default settings?",
		"This puts your user settings back to the app's own defaults: keyboard shortcuts, interface and window layout, "
		+ "graphics and GPU choices, theme and units, the quick bar, and the assistant's settings.\n\n"
		+ "It does not touch your worlds, vault, asset library, name styles or storage locations, and the assistant's "
		+ "API keys and key names stay as they are.\n\n"
		+ "Your current settings file is copied to %s first, so this can be undone by copying it back. Some changes "
		+ "take full effect when the app restarts." % ProjectSettings.globalize_path(DccSettings.RESET_BACKUP_PATH),
		"Reset settings",
		func():
			var r: Dictionary = DccSettings.reset_to_defaults()
			if bool(r.get("ok", false)):
				## TR-4: the trace level is a stored setting, so the reset has put it back to off; stop the live trace and
				## re-tick the row too (a CARTALITH_TRACE environment variable is the launcher's choice, and is left).
				if OS.get_environment("CARTALITH_TRACE") == "":
					apply_trace_level(DccSettings.trace_level())
				_refresh_trace_menu()
				_refresh_text_size_menu()
				if _shell != null and _shell.has_method("apply_text_size"):
					_shell.apply_text_size()
				## Ruling JJ: the reset erased any stored UI scale, so the PC follows Windows again, at once.
				_refresh_ui_scale_menu()
				if not DccTheme.is_touch() and _shell != null and _shell.has_method("ui_scale_changed"):
					_shell.ui_scale_changed()
				_host.set_status("hint", "settings reset to defaults -- the old file is at %s" % String(r.get("backup", "")), "text_dim")
			else:
				_host.set_status("hint", "settings were not reset: %s" % String(r.get("error", "unknown")), "text_dim"))

## Dispatcher for Preferences' `id_pressed`: storage locations, the editable shortcuts
## dialog, Try the GPU again, Clear cached tiles, and the GPU acceleration toggle (the
## fall-through arm: it flips `use_gpu`, and rewrites the row text so the backend readout
## matches the tick). `p` is the popup whose GPU row is rewritten. The GPU-retry status
## reports what the call returned, since the row's gating can be one popup stale.
func _on_preferences(id: int, p: PopupMenu) -> void:
	if id == ID_PREF_EDGE_SLIDERS:
		var es_on := not DccSettings.edge_sliders_enabled()
		DccSettings.set_edge_sliders_enabled(es_on)
		if _edge_sliders_pref_row >= 0 and _edge_sliders_pref_row < p.item_count:
			p.set_item_checked(_edge_sliders_pref_row, es_on)
		return
	if id == ID_PREF_POPOUT:
		var on := not DccSettings.popout_enabled()
		DccSettings.set_popout_enabled(on)
		## PW-2: the per-window buttons are session overrides of this setting; flipping the setting
		## makes every window follow it again, so the row and the buttons never disagree.
		PopoutHost.forget_choices(_host.get_tree())
		if _popout_pref_row >= 0 and _popout_pref_row < p.item_count:
			p.set_item_checked(_popout_pref_row, on)
		return
	if id == ID_PREF_STORAGE:
		_host.open_storage_locations()
		return
	if id == ID_PREF_ASSISTANT:
		_host.open_assistant_settings()
		return
	if id == ID_PREF_QUICK_BAR:
		_host.open_quick_bar_window()
		return
	if id == ID_PREF_SHORTCUTS:
		## `_host` is `app.gd`'s `DccApp`, which already owns one
		## `ShortcutsDialog` instance (`Help ▸ Keyboard reference…` reaches
		## the same node through the `open_shortcuts()` wrapper, matched
		## below in `_on_help`) -- reached directly through the field rather
		## than a new `_host` wrapper method, the same way this file already
		## reaches `_host.viewport`, `_host.right_dock_ctrl` and
		## `_host.asset_library_window` with no wrapper of their own.
		_host.shortcuts_dialog.open_editable()
		return
	if id == ID_PREF_GPU_RETRY:
		## The status line reports what the call answered, not what the row
		## intended: `EngineBridge.gpu_clear_readback_failures()` refuses while
		## a generation owns the engine, and this row's gating is only as fresh
		## as the last `about_to_popup`.
		if _bridge.gpu_clear_readback_failures():
			_host.set_status("hint",
				"GPU readback failures cleared -- the next generate will try the GPU again",
				"text_dim")
		else:
			_host.set_status("hint",
				"Could not clear the GPU readback record -- a generation is running.",
				"text_dim")
		return
	if id == ID_PREF_CLEAR_CACHES:
		_clear_caches()
		return
	if id == ID_PREF_RESET_SETTINGS:
		_reset_settings()
		return
	if id != ID_PREF_GPU:
		return
	var idx := p.get_item_index(ID_PREF_GPU)
	var on := not bool(_bridge.param_get("use_gpu"))
	if _bridge.param_set("use_gpu", on):
		p.set_item_checked(idx, on)
		DccSettings.set_gpu_enabled(on)  ## explicit choice: boot default no longer applies (Ruling EY)
		## §2.5's backend readout carries the on/off half of `WebGPU · on`, so
		## it has to move with the check mark rather than waiting for the next
		## `about_to_popup` -- the popup stays open after a toggle, and a row
		## reading `Vulkan · off` beside a ticked box is the kind of
		## disagreement this file's own region-check bug already cost once.
		var backend := _active_backend()
		p.set_item_text(idx, "GPU acceleration" if backend == ""
			else "GPU acceleration   %s · %s" % [backend, "on" if on else "off"])
		p.set_item_text(idx + 1, _gpu_status_text())  ## the readout row directly under the toggle (F7)

# -- §2.5 Memory ▸ Undo history (PR-11) ---------------------------------------

## The parent row's own tooltip: the live cost, and -- the number that makes
## the budget legible -- what one step costs at *this* resolution.
func _undo_pref_tip() -> String:
	var s: Dictionary = _bridge.undo_stats()
	if s.is_empty():
		return "Undo is not available in this version of Cartalith."
	var step := int(s.get("step_bytes", 0))
	var head := "%s · %s of a %s budget." % [
		_undo_depth_text(s), _mb(int(s.get("bytes", 0))), _mb(int(s.get("budget_bytes", 0)))]
	if step <= 0:
		return head + " No world yet, so a step costs nothing."
	return head + (" One step costs %s at this resolution, so the budget holds %d of the %d " +
		"steps the reference keeps. Cleared by every Generate.") % [
			_mb(step), _steps_affordable(s), int(s.get("max_steps", 5))]

## How many steps the current budget actually buys at the current step size --
## the engine's own eviction rule (`undo.rs`: both bounds, floor of one),
## restated so the menu can show it before a push proves it.
func _steps_affordable(s: Dictionary) -> int:
	var step := int(s.get("step_bytes", 0))
	var max_steps := int(s.get("max_steps", 5))
	if step <= 0:
		return max_steps
	return maxi(1, mini(max_steps, int(s.get("budget_bytes", 0)) / step))

## Refreshes the undo memory-budget ladder from `undo_stats()`: ticks the current budget,
## rewrites each rung's text with how many steps it buys at THIS resolution (plain MB when no
## world), and gates Clear history on `_bridge.can_undo()` with a tooltip that matches the
## state. This is the height-stack budget only, not the look history.
func _refresh_undo_budget_menu() -> void:
	var s: Dictionary = _bridge.undo_stats()
	var budget_mb := int(s.get("budget_bytes", 0)) / 1048576
	var step := int(s.get("step_bytes", 0))
	for i in UNDO_BUDGETS_MB.size():
		var mb: int = UNDO_BUDGETS_MB[i]
		_undo_budget_popup.set_item_checked(i, mb == budget_mb)
		if step > 0:
			var steps: int = maxi(1, mini(int(s.get("max_steps", 5)), (mb * 1048576) / step))
			_undo_budget_popup.set_item_text(i, "%d MB — %d step%s here" % [
				mb, steps, "" if steps == 1 else "s"])
		else:
			_undo_budget_popup.set_item_text(i, "%d MB" % mb)
	var clear_idx := _undo_budget_popup.get_item_index(ID_PREF_UNDO_CLEAR)
	if clear_idx >= 0:
		var can_clear: bool = _bridge.can_undo()
		_undo_budget_popup.set_item_disabled(clear_idx, not can_clear)
		## **The tooltip has to move with the disabling, and until 2026-09-07 it
		## did not** -- the identical defect `Clear atlas cache now…` was fixed
		## for on 2026-09-03, one submenu away in this same file (see
		## `_refresh_atlas_cache_menu()`, which carries the full reasoning).
		## `command_index.gd` takes a disabled row's tooltip as its `why`, so the
		## one sentence written on both branches reached the searchable index as
		## the stated reason the row could not be pressed. Measured through the
		## index before the fix: `available=false  why=Frees 0 MB immediately.
		## The next destructive edit starts a new stack.` -- a description of
		## what the command *does*, wearing a justification's clothes, with a
		## `0 MB` standing in for "nothing" on top of it.
		##
		## **The disabled branch states the gate and no more.** `can_undo()` is
		## `!self.undo.is_empty()` (`WorldGen::can_undo`), so the row is dark
		## exactly when the backward stack is empty -- which is NOT the same
		## claim as "nothing is held": `WorldGen::clear_undo` drops the redo tail
		## as well, and the tail is non-empty in the commonest way of arriving
		## here (undo the only step). So the reason names the empty stack and
		## points at the control that does free a tail, rather than asserting
		## there is no memory to reclaim.
		_undo_budget_popup.set_item_tooltip(clear_idx,
			"Frees %s immediately. The next destructive edit starts a new stack." % _mb(int(s.get("bytes", 0)))
			if can_clear else
			"The undo stack is empty -- nothing has been committed that could be reverted, so there is no history here to drop. It fills again on the next destructive edit. Steps you have already undone sit in the redo tail instead, which Edit > Undo history... lists with its own discard row.")

## Serves the undo-budget submenu: Clear drops the height undo stack; a rung sets the
## budget (MB) and redraws. Ids outside the ladder are ignored. The look history is not affected.
##
## While `generating` (mid-generation sweep, 2026-10-12) neither reaches the engine: Clear is
## refused with the shared "Not done" line (`EngineBridge.clear_undo` would skip it silently), and
## a rung is deferred by `EngineBridge.set_undo_budget_mb` and applied when the run finishes, which
## the status line says rather than leaving the menu's old tick to look like a refusal.
func _on_undo_budget(id: int) -> void:
	if id == ID_PREF_UNDO_CLEAR:
		if _host._engine_busy_for_history("Clear undo history"):
			return
		_bridge.clear_undo()
		return
	id -= ID_LIST_UNDO_BUDGET   ## IA-0: a rung's index (see `ID_LIST_FIRST`)
	if id >= 0 and id < UNDO_BUDGETS_MB.size():
		_bridge.set_undo_budget_mb(UNDO_BUDGETS_MB[id])
		if _bridge.generating:
			_host.set_status("hint", "Undo budget set to %d MB -- applied when the run finishes." % UNDO_BUDGETS_MB[id], "text_dim")
			return
		_refresh_undo_budget_menu()

## Ticks Preferences ▸ Theme (dark / light / system) from `_theme_mode`, the STORED choice.
func _refresh_theme_menu() -> void:
	_theme_popup.set_item_checked(0, _theme_mode == "dark")
	_theme_popup.set_item_checked(1, _theme_mode == "light")
	_theme_popup.set_item_checked(2, _theme_mode == "system")

## Dark/Light set the mode and the palette directly; Follow system resolves
## `DisplayServer`'s own preference once and applies it -- §2.5's "dark ·
## light · follow system" as three discrete choices, not a live subscription:
## nothing here re-checks it if the OS preference changes later, matching the
## owner's own "does not need to live-watch it".
func _on_theme_choice(id: int) -> void:
	match id:
		ID_PREF_THEME_DARK: _theme_mode = "dark"
		ID_PREF_THEME_LIGHT: _theme_mode = "light"
		ID_PREF_THEME_SYSTEM: _theme_mode = "system"
		_:
			return
	DccSettings.set_theme_mode(_theme_mode)
	_refresh_theme_menu()
	_apply_theme_mode(_theme_mode)

## Resolve a mode to a palette and put it on screen if it differs from what is
## drawn. Shared by the radio above and by `build()`'s boot restore, so the
## click path and the launch path cannot drift -- the only difference between
## them is that the boot path does not write the setting back.
##
## `system` is resolved **once**, here, per §2.5: not a live subscription, and
## nothing re-checks it if the OS preference changes later.
func _apply_theme_mode(mode: String) -> void:
	var want_dark: bool
	match mode:
		"dark": want_dark = true
		"light": want_dark = false
		"system":
			want_dark = DisplayServer.is_dark_mode() if DisplayServer.is_dark_mode_supported() \
				else DccTheme.is_dark()
		_:
			return
	if want_dark == DccTheme.is_dark():
		return
	var was_dark := DccTheme.is_dark()
	DccTheme.apply_theme(want_dark)
	_shell.rebuild_theme(was_dark)

## Ticks Preferences ▸ Units (km / mi / nmi) from `DccSettings.units_mode()`.
func _refresh_units_menu() -> void:
	var mode := DccSettings.units_mode()
	_units_popup.set_item_checked(0, mode == "km")
	_units_popup.set_item_checked(1, mode == "mi")
	_units_popup.set_item_checked(2, mode == "nmi")

## Display-only, like the reference's own `_setUnits` (13722): nothing but the
## stored mode changes here, and every readout picks it up through
## `DccUnits` on its own next read. `viewport_host.gd`'s scale bar is the one
## exception -- it has no zoom/pan event of its own to ride a unit change in
## on, so `refresh_scale_bar()` is called directly, the same reason
## `_apply_lighting_defaults()`'s caller in `app.gd` repaints eagerly rather
## than waiting for an unrelated redraw. Guarded on `_host`/`viewport`/the
## method existing: this popup is built by `DccShell.add_menu()`, which a bare
## `DccShell` (the capture probes) also constructs, and `viewport` lives on
## `DccApp` alone.
func _on_units_choice(id: int) -> void:
	var mode: String
	match id:
		ID_PREF_UNITS_KM: mode = "km"
		ID_PREF_UNITS_MI: mode = "mi"
		ID_PREF_UNITS_NMI: mode = "nmi"
		_:
			return
	DccSettings.set_units_mode(mode)
	_refresh_units_menu()
	if _host == null or _host.viewport == null:
		return
	if _host.viewport.has_method("refresh_scale_bar"):
		_host.viewport.refresh_scale_bar()

## `WorldGen::get_recommended_quality_tier` had exactly one consumer in the
## whole project -- the Performance window `LARGE_ITEM_RULINGS.md` ruling 19
## deleted on 2026-09-06 (`grep -rn recommended_quality_tier` on that day:
## `engine_bridge.gd`'s forwarder, and `performance_window.gd`). The ruling
## asks for a menu-row home or a stated drop; this is the home, and it is the
## row §2.5 already draws rather than a new one.
##
## On the SUBMENU row, not on the four tier rows inside it: `command_index.gd`
## recurses into a submenu and skips the row that owns it, so a tooltip here
## changes no indexed title -- and the recommendation is one sentence about
## the set, not four sentences about its members.
##
## Refreshed rather than set once: the tier is recommended from the machine
## the app is on, and this shell runs on a phone where that answer is not the
## desktop's.
## What the tiers actually change, in user words -- `render.rs::
## TerrainAppearance::for_tier` (checked 2026-09-24, ALIGNMENT_AUDIT Part 2
## B12): tiers switch whole stages off or on, they do not change "sample
## counts", which the old tooltip said. The empty-recommendation branch is
## `WorldGen.get_recommended_quality_tier` answering "".
const QUALITY_TIP_LEAD := "How much of the map's look is rendered: Balanced drops local contrast and the paper's ageing mottle, Performance also drops paper grain, forest stippling and the geology tint, and Ultra adds extra light directions, stronger occlusion and more local contrast."

## Writes the quality-tier parent row's tooltip: the recommendation for this machine and the
## current tier. An empty recommendation says none is available instead of showing a tier name.
func _refresh_quality_row(p: PopupMenu) -> void:
	if _quality_pref_row < 0 or _quality_pref_row >= p.item_count:
		return
	var rec := String(_bridge.recommended_quality_tier())
	if rec == "":
		## Not "none recommended" dressed up as a tier name: an empty string is
		## a binding that answered nothing, and it is dashed with that reason.
		p.set_item_tooltip(_quality_pref_row,
			"%s No recommendation is available for this machine." % QUALITY_TIP_LEAD)
		return
	p.set_item_tooltip(_quality_pref_row,
		"%s Recommended for this machine: %s -- currently %s." % [QUALITY_TIP_LEAD, rec, _bridge.quality_tier()])

## Serves the Quality tier submenu: applies the chosen tier through the bridge and, only on
## success, moves the radio tick and marks the project dirty. An unknown id is ignored.
func _on_quality(id: int) -> void:
	id -= ID_LIST_QUALITY   ## IA-0: the row's index (see `ID_LIST_FIRST`)
	var tiers := _bridge.quality_tiers()
	if id < 0 or id >= tiers.size():
		return
	if _bridge.set_quality_tier(tiers[id]):
		for i in tiers.size():
			_quality_popup.set_item_checked(i, i == id)
		_bridge.mark_dirty()

# -- §2.6 Window --------------------------------------------------------------

## Fills the Window menu `p`: one check row per region in `WIN_REGION_IDS` (labels from
## `_region_label()`), kept in step with the real region state by `_sync_region_checks`, then the
## rows below them. Keeps `p` in `_window_popup` for `_capture_layout()` and `_apply_layout()`.
# -- 3D-1: the 3D view's entry point and its capability gate -------------------

## `Window ▸ 3D view` and `Window ▸ 3D capability` (`3D_VIEWPORT_SCOPE.md` §3.14,
## §4.2-§4.4, milestone 3D-1).
##
## **Why Window and not `View ▸ 3D`.** The scope names `View ▸ 3D`, but this
## shell has no View menu on PC or phone (the bar is File · Edit · Assets ·
## World · Story · Preferences · Window · Help; only the tablet's ☰ has a VIEW
## section). Window is where this shell already keeps view-state toggles
## (the regions, Session mode, the diagnostics overlay), and it reaches every
## form factor: PC directly, tablet as ☰ ▸ Window, phone as MORE ▸ Window.
## Recorded as a placement departure in the scope, not chosen silently.
##
## What the rows say: the check row switches the viewport and carries the
## gate's §4.3 disclosure as its tooltip; the readout row prints the tier; the
## re-test and force rows drive the gate. **The rows read the stored result**
## (`DccSettings.view3d_result()` through `View3DGate`'s static helpers), so
## building or opening this menu never creates the 3D view or runs the gate.
## Window ▸ MAP VIEW's first four rows (IA-4): Fit world, Zoom in, Zoom out, Layers…. The desktop had no control for
## any of them (G-1: the navpad is touch-only), so the keys and rows are the desktop's door to the very calls the
## navpad and the Layers button make. Each row is a presentation, never a second zoom: `_on_map_view()` calls the
## viewport's own `reset_view()` / `zoom_step()` and emits its own `layers_button_pressed`. Must never act on a
## key press typed into a text field (`_typed_into_field()`): Ctrl+- in a field is the field's.
## `with_fit` false leaves Fit world out: the short tablet bar's ☰ carries it at its top level (IA-7), and one id is
## one row per bar (a second row would share its `menu:67` pin key).
func _build_map_view_rows(p: PopupMenu, with_fit: bool = true) -> void:
	if with_fit:
		_build_fit_world_row(p)
	_live(p, "Zoom in", ID_WIN_ZOOM_IN, KEY_MASK_CTRL | KEY_EQUAL)
	p.set_item_tooltip(p.item_count - 1, "One step closer about the view's centre, the navpad's + step.")
	_live(p, "Zoom out", ID_WIN_ZOOM_OUT, KEY_MASK_CTRL | KEY_MINUS)
	p.set_item_tooltip(p.item_count - 1, "One step further out about the view's centre, the navpad's − step.")
	_live(p, "Layers…", ID_WIN_LAYERS)
	p.set_item_tooltip(p.item_count - 1, "Opens the Layers popover, the same one the map's Layers button opens.")
	p.id_pressed.connect(_on_map_view)

## Fit world (id 67, Ctrl+0): Window ▸ MAP VIEW's first row, or the short tablet bar's ☰ top-level row (IA-7, proposal
## 4.1: the keyboard-less door beside the navpad's ⌖). One builder, so both doors carry the same text, key and tooltip.
## Adds the row only; the caller's popup routes the press through `_on_map_view`.
func _build_fit_world_row(p: PopupMenu) -> void:
	_live(p, "Fit world", ID_WIN_FIT_WORLD, KEY_MASK_CTRL | KEY_0)
	p.set_item_tooltip(p.item_count - 1, "Frames the whole world in the view, as the navpad's ⌖ does (in the 3D view it frames the world in 3D).")

## Serves Window ▸ MAP VIEW's four rows (`_build_map_view_rows()`); ignores every other id. Does nothing without a
## viewport (a probe building the menus bare) and nothing when the press is the row's key typed into a text field.
func _on_map_view(id: int) -> void:
	if not [ID_WIN_FIT_WORLD, ID_WIN_ZOOM_IN, ID_WIN_ZOOM_OUT, ID_WIN_LAYERS].has(id) or _typed_into_field(id):
		return
	var vp: ViewportHost = _host.viewport if "viewport" in _host else null
	if vp == null:
		return
	match id:
		ID_WIN_FIT_WORLD: vp.reset_view()
		ID_WIN_ZOOM_IN: vp.zoom_step(ViewportHost.ZOOM_BUTTON_STEP)
		ID_WIN_ZOOM_OUT: vp.zoom_step(1.0 / ViewportHost.ZOOM_BUTTON_STEP)
		ID_WIN_LAYERS: vp.layers_button_pressed.emit()

## Adds the 3D view check row and the 3D capability submenu (a tier readout and "Re-test 3D") to the Window menu. The
## rows only call the host; the 3D view itself lives in `view3d.gd`.
func _build_view3d_rows(p: PopupMenu) -> void:
	p.add_check_item("3D view", ID_WIN_VIEW_3D)
	var row := p.item_count - 1
	var cap := PopupMenu.new()
	cap.name = "View3DCapability"
	_shell.style_popup(cap)
	p.add_child(cap)
	p.add_submenu_item("3D capability", "View3DCapability")
	var tier_row := _readout(cap, "", "")
	_live(cap, "Re-test 3D", ID_VIEW3D_RETEST)
	cap.set_item_tooltip(cap.item_count - 1,
		"Runs the 3D test again now (about 3 seconds), in the 3D view. It measures this device's graphics and stores the result; the 2D map is not touched.")
	## PC-9 / finding M7 (`PC_SHELL_PROPOSAL.md` s.3.8): "Force tier" was a third-level submenu, `Window >
	## 3D capability > Force tier > tier`. It is a captioned band of this popup now, with the same ids, so
	## the path is two levels deep and the phone's MENU draws it as a band with its radios beneath it.
	cap.add_separator("FORCE TIER")
	cap.add_radio_check_item("Automatic (as measured)", ID_VIEW3D_FORCE_AUTO)
	for t in View3DGate.TIER_NAMES.size():
		cap.add_radio_check_item(View3DGate.TIER_NAMES[t], ID_VIEW3D_FORCE_FIRST + t)
	var refresh := func():
		var r := DccSettings.view3d_result()
		var forced := DccSettings.view3d_forced_tier()
		var vp: ViewportHost = _host.viewport if "viewport" in _host else null
		## The live view's own disclosure when it exists, because only it holds
		## this session's forced-tier drop note; otherwise the stored state's.
		var text := View3DGate.disclosure(r, forced)
		if vp != null and vp.view3d() != null:
			text = vp.view3d().disclosure()
		p.set_item_checked(row, vp != null and vp.is_3d())
		p.set_item_tooltip(row, text)
		var tier_text := "not tested" if r.is_empty() else View3DGate.TIER_NAMES[View3DGate.effective_tier(r, forced)]
		if forced >= 0:
			tier_text += " (forced)"
		cap.set_item_text(tier_row, "3D tier: " + tier_text)
		cap.set_item_tooltip(tier_row, text)
		cap.set_item_checked(cap.get_item_index(ID_VIEW3D_FORCE_AUTO), forced < 0)
		for t in View3DGate.TIER_NAMES.size():
			cap.set_item_checked(cap.get_item_index(ID_VIEW3D_FORCE_FIRST + t), forced == t)
	## Eager, so a `CommandIndex` built before either menu is opened reads a
	## real tooltip (`command_index.gd`'s 2026-09-05 note on readouts).
	refresh.call()
	p.about_to_popup.connect(refresh)
	cap.about_to_popup.connect(refresh)
	var vp0: ViewportHost = _host.viewport if "viewport" in _host else null
	if vp0 != null:
		## MS-1 S4.2: kept in `_view3d_mode_relay` so `release_survivor_connections()` can disconnect it. The
		## lambda is defined in a function whose owner `Callable.get_object()` reports as the script, not this
		## object, so `DccApp._drop_connections_to(menus)` cannot find it by receiver; and its `refresh`
		## captures popups that are freed with the bar it was built for.
		_view3d_mode_relay = func(_on):
			refresh.call()
			if vp0.view3d() != null and not vp0.view3d().state_changed.is_connected(refresh):
				vp0.view3d().state_changed.connect(refresh)
		_view3d_viewport = vp0
		vp0.view_mode_changed.connect(_view3d_mode_relay)
	p.id_pressed.connect(func(id: int):
		if id == ID_WIN_VIEW_3D and vp0 != null:
			vp0.set_3d(not vp0.is_3d()))
	cap.id_pressed.connect(func(id: int):
		if vp0 == null:
			return
		if id == ID_VIEW3D_RETEST:
			vp0.set_3d(true)
			vp0.view3d().retest()
		elif id == ID_VIEW3D_FORCE_AUTO or (id >= ID_VIEW3D_FORCE_FIRST 				and id < ID_VIEW3D_FORCE_FIRST + View3DGate.TIER_NAMES.size()):
			vp0.set_3d(true)
			vp0.view3d().request_force(-1 if id == ID_VIEW3D_FORCE_AUTO else id - ID_VIEW3D_FORCE_FIRST))

## Builds the Window menu in three bands: MAP VIEW (fit, zoom, layers, 3D, diagnostics overlay), REGIONS (the five region
## toggles with the Context panel submenu) and SESSION AND LAYOUT (workspace, session mode, open windows, layouts, reset layout).
## It keeps the popup for the layout capture, whose region flags live as this popup's check state.
func _window(p: PopupMenu) -> void:
	## Held for `_capture_layout()`/`_apply_layout()`: the five region flags a
	## layout records live as this popup's own check state (kept honest by
	## `_sync_region_checks`), and `DccApp` publishes no reader for them.
	_window_popup = p
	## IA-3 / IA-4 (Ruling IK, proposal section 2, P-7, G-1): three bands. MAP VIEW first: what the map shows and
	## how it is framed (Fit world, Zoom in and out, Layers…, 3D view, 3D capability, Diagnostics overlay); then
	## REGIONS (the five region toggles and the Context panel's submenu); then SESSION AND LAYOUT (Workspace, Session mode,
	## Open windows, Layouts, Reset layout). Every row keeps its id; only the order and the band labels changed.
	p.add_separator("MAP VIEW")
	## IA-7: under the short tablet bar's ☰, Fit world is ☰'s own top-level row, so this band leaves it out there.
	_build_map_view_rows(p, not _generate_in_world)
	## 3D-1's rows, then Diagnostics overlay: the 3D view is a way of showing the map, and the overlay draws on it.
	_build_view3d_rows(p)
	## `PARITY_AUDIT.md` §5 item 5: the reference's `#resOverlay` (Shift+D) --
	## a top-right diagnostics HUD (`resource_overlay.gd`'s own header
	## comment explains why "Resource" is a misnomer). Off by default,
	## unlike the five region checks above -- this is a debug aid, not a
	## layout region a "Reset layout" click should ever have to re-show.
	p.add_check_item("Diagnostics overlay", ID_WIN_DIAG_OVERLAY)
	var diag_idx := p.item_count - 1
	_bind_accelerator(p, diag_idx, ID_WIN_DIAG_OVERLAY, KEY_MASK_SHIFT | KEY_D)
	p.id_pressed.connect(func(id: int):
		if id == ID_WIN_DIAG_OVERLAY:
			_host.toggle_resource_overlay()
			p.set_item_checked(diag_idx, _host.resource_overlay.visible))
	p.add_separator("REGIONS")
	## `WIN_REGION_IDS` for the order, `WIN_REGION_LABELS` for the wording --
	## the same two sources `_layout_readout()` reads, so the save modal's
	## rows cannot come to name a region this menu does not have, or miss one
	## it does. The five labels were written out inline here until 2026-09-06,
	## which made the readout a second copy of them.
	for rid in WIN_REGION_IDS:
		## IA-3 (D-10): the Context panel's check row reads "Show Context panel", so it does not carry the exact title
		## of the submenu built under it. Only the row: the Save layout readout still names the region itself.
		var label := _region_label(rid)
		p.add_check_item("Show " + label if label == CONTEXT_PANEL_LABEL else label, rid)
		p.set_item_checked(p.item_count - 1, true)
		## PC-9 (§3.3, §3.8): the Context panel's submenu sits directly under
		## its region row, as the mockup draws it, on every form factor (Ruling DX PQ13).
		if rid == ID_WIN_RIGHT:
			_build_context_panel_menu(p)
	## **Part A, 2026-09-13.** The five checks above are built once, true, and
	## were otherwise only ever flipped LOCALLY by `id_pressed`
	## (`_sync_region_checks()`) -- nothing read the real region state back
	## into them, so a region opened or closed by any other route (the phone
	## sheets' own close button, `phone_menu.gd::_open_left_sheet() (deleted by MS-4)` from the
	## CIVIL/Simulation rows, `Reset layout`'s phone branch, a restored
	## layout) left this popup showing the opposite of the truth until the
	## next press of the SAME row. `_leftdockcheck_probe.gd` reproduces it:
	## on phone, Left dock reads checked at boot while the sheet is closed.
	## `about_to_popup` is the only moment these checkmarks are visible to
	## anyone, so it is where they are re-read -- through
	## `_host.is_region_shown()`, the query counterpart `toggle_region()`
	## never had, with the same phone/desktop branches.
	p.about_to_popup.connect(func():
		for wid in WIN_REGION_IDS:
			var wi := p.get_item_index(wid)
			if wi >= 0:
				p.set_item_checked(wi, _host.is_region_shown(wid)))
	p.add_separator("SESSION AND LAYOUT")   ## was "WORKSPACE", the name of its first row (menu visual check 2026-12-05)
	## WI-02: a real submenu over `DccShell.DOMAINS` -- the list itself is
	## fixed so it's built once, like `_quality_popup`'s own tier list;
	## `about_to_popup` only refreshes which row shows as the active domain,
	## the same split the GPU checkbox above already uses for "static rows,
	## live check".
	_workspace_popup = PopupMenu.new()
	_workspace_popup.name = "WorkspaceList"
	_shell.style_popup(_workspace_popup)
	p.add_child(_workspace_popup)
	p.add_submenu_item("Workspace", "WorkspaceList")
	for i in DccShell.DOMAINS.size():
		_workspace_popup.add_radio_check_item(String(DccShell.DOMAINS[i].label), ID_LIST_WORKSPACE + i)
		## SM-7: a domain Session mode hides is drawn disabled with the reason,
		## so the row stays visible and says how to get it back.
		if DccShell.SESSION_HIDDEN_DOMAINS.has(String(DccShell.DOMAINS[i].id)):
			_session_gate_row(_workspace_popup, i)
	_workspace_popup.about_to_popup.connect(func():
		for i in DccShell.DOMAINS.size():
			_workspace_popup.set_item_checked(i, DccShell.DOMAINS[i].id == _shell.active_domain()))
	_workspace_popup.id_pressed.connect(func(i: int):
		_shell.select_domain(String(DccShell.DOMAINS[i - ID_LIST_WORKSPACE].id)))
	## SM-7: Session mode. It sat between the region toggles and Diagnostics overlay (the mockup's A2 Window list,
	## `design/story-menus-2026-10-17/mockup.html` `P_WIN`) until IA-3 put it in the SESSION AND LAYOUT band, after
	## Workspace, as Ruling IK's proposal section 2 orders it (a session is a way of working). A check row like the region toggles,
	## because it is an on/off state the user reads back, and through
	## `_bind_accelerator` so Ctrl+Shift+M is rebindable and listed by Help ▸
	## Keyboard reference (which reads the live menus). Ctrl+Shift+M was free:
	## `grep -rn "KEY_M\b" shell/` had no hits and `shortcuts_dialog.gd`'s
	## `UNLISTED` names no M (2026-10-18, the §3.5 check re-run).
	p.add_check_item("Session mode", ID_WIN_SESSION_MODE)
	var sess_idx := p.item_count - 1
	_bind_accelerator(p, sess_idx, ID_WIN_SESSION_MODE, KEY_MASK_CTRL | KEY_MASK_SHIFT | KEY_M)
	p.set_item_tooltip(sess_idx, SESSION_MODE_TIP)
	_session_check_rows.append([p, sess_idx])
	p.about_to_popup.connect(func():
		p.set_item_checked(sess_idx, _shell.is_session_mode()))
	p.id_pressed.connect(func(id: int):
		if id == ID_WIN_SESSION_MODE:
			set_session_mode(not _shell.is_session_mode()))
	## WI-03: `DccApp`'s own `AcceptDialog`s, listed live while `visible` and
	## cleared+rebuilt on every `about_to_popup` -- the same rebuild-on-popup
	## convention `_refresh_recent_worlds()` already uses above, because
	## unlike the workspace list this one genuinely changes between opens.
	_windows_popup = PopupMenu.new()
	_windows_popup.name = "OpenWindows"
	_shell.style_popup(_windows_popup)
	p.add_child(_windows_popup)
	p.add_submenu_item("Open windows", "OpenWindows")
	_windows_popup.about_to_popup.connect(_refresh_open_windows)
	_windows_popup.id_pressed.connect(_on_open_window)
	## §2.6's `Save layout as…`, live since 2026-08-31. The reason that stood
	## on it was true and inventoried its own fix: *"a named-preset section over
	## data the shell is already holding, plus the read side that applies one."*
	## That is all this is -- `DccSettings`' `layout` section and the two
	## functions below it. Nothing new was needed on `DccShell`.
	_build_layouts_menu(p)
	_live(p, "Reset layout", ID_WIN_RESET)
	p.id_pressed.connect(func(id: int):
		_host.toggle_region(id)
		_sync_region_checks(p, id))

## §2.6's named layouts. Rebuilt on every popup, like `Recent worlds` and for
## the same reason: saving adds to the list while the menu that lists it is
## alive.
##
## **`Reset layout` is the built-in first entry and is not a stored snapshot.**
## It is code (`DccApp.toggle_region`'s own `ID_WIN_RESET` branch, which
## re-shows every region and collapses the rail), so a saved copy of it could
## go stale against the shell it resets -- the same reasoning
## `DccSettings.reset_lighting_defaults()` gives for erasing keys rather than
## writing default values over them.
func _build_layouts_menu(p: PopupMenu) -> void:
	_seed_layouts_once()
	_layouts_popup = PopupMenu.new()
	_layouts_popup.name = "Layouts"
	_shell.style_popup(_layouts_popup)
	_layouts_popup.id_pressed.connect(_on_layout)
	_layouts_popup.about_to_popup.connect(_refresh_layouts_menu)
	p.add_child(_layouts_popup)
	p.add_submenu_item("Layouts", "Layouts")
	p.set_item_tooltip(p.item_count - 1,
		"Named snapshots of the five region toggles in REGIONS above, the active domain and its mode, and the domain rail's expansion -- plus the tool sheet's detent on the phone, which is recorded and restored for real since 2026-09-01. Reset layout is the built-in first entry; Save layout as… adds one and Forget layout… removes one. Generate, Sculpt, Cartography and Journey are seeded once on a first run and are ordinary saved layouts: forget them, or save over them, like any other.")
	_refresh_layouts_menu()

## Rebuilds Window ▸ Layouts on every popup: Default, each saved layout (id = first + 1 +
## index into `_layout_names`), Save layout as, and Forget layout (disabled with a reason when
## none are stored). Index-parallel with `_on_layout`, which reads `_layout_names` back.
func _refresh_layouts_menu() -> void:
	if _layouts_popup == null:
		return
	_layouts_popup.clear()
	_layout_names.clear()
	_layouts_popup.add_item("Default (reset layout)", ID_WIN_LAYOUT_FIRST)
	_layouts_popup.set_item_tooltip(0,
		"Every region shown and the rail collapsed -- the layout the shell boots into. The same act as Reset layout below.")
	for name in DccSettings.layout_names():
		_layout_names.append(String(name))
		_layouts_popup.add_item(String(name), ID_WIN_LAYOUT_FIRST + _layout_names.size())
	_layouts_popup.add_separator()
	_layouts_popup.add_item("Save layout as…", ID_WIN_SAVE_LAYOUT)
	_layouts_popup.set_item_tooltip(_layouts_popup.item_count - 1,
		"Stores what is on screen now under a name, in this device's settings file beside the storage locations and the GPU selection. Machine state, not world state: a layout is which docks this screen has room for, which says nothing about the world and does not belong in its .zip.")
	## The prune half. `DccSettings.forget_layout()` has existed alongside
	## `save_layout`/`layout` since layouts did and had no caller, so a
	## mistyped or obsolete name stayed in the config file forever and the
	## list this submenu draws could only ever grow. It is the settings
	## store's only prune path, so it is wired rather than deleted
	## (2026-09-01).
	if _layout_names.is_empty():
		_todo(_layouts_popup, "Forget layout…",
			"No saved layouts to forget. Save layout as… above makes the first one; Default is built in and is not stored. The four seeded task layouts are seeded once, on a first run, and do not come back once forgotten.")
	else:
		_layouts_popup.add_item("Forget layout…", ID_WIN_FORGET_LAYOUT)
		_layouts_popup.set_item_tooltip(_layouts_popup.item_count - 1,
			"Deletes one saved layout from this device's settings file. It does not change what is on screen -- a layout is a stored snapshot, not the live arrangement -- and Default cannot be forgotten because it is built in rather than stored.")

## WI-01's four task layouts, seeded on first run because `Window ▸ Layouts`
## is otherwise **empty but for `Default`**, and a user who has never arranged
## the window has no reason to save one. `SaveLayout.dc.html` C2 draws both
## states side by side; this is the second.
##
## **`mode` here is the `RAIL_NODES` mode string, and two of the four are not
## what the design named them.** The artboard's own note says the code wins,
## and it does: `dcc_shell.gd`'s `RAIL_NODES` spells WORLD's two modes `a`
## (label "Generation pipeline") and `b` (label "Sculpt"), not `pipeline` and
## `sculpt`. CARTO `style` and CIVIL `planner` match as drawn. `domain` is
## likewise `DOMAINS[].id` -- `world` / `cartography` / `civilization` -- not
## the `rail` tokens WORLD / CARTO / CIVIL the artboard labels them with;
## `_apply_layout()` passes it to `DccShell.select_domain()`, which matches on
## the id. Both errors are silent if made: `select_domain_mode()` returns
## early on an unknown mode and `select_domain()` on an unknown id, so a seed
## with the artboard's strings would restore the domain-and-mode half of the
## snapshot to nothing at all. `_seed_layouts_once()` therefore checks each
## pair against `DccShell.rail_node()` before writing it rather than trusting
## this table.
##
## **Four tasks over three domains is not a conflict**, because a layout is
## not a domain: the snapshot carries `domain` *and* `mode`, and WORLD's two
## nodes are two different tasks.
const SEED_LAYOUTS: Array = [
	{"name": "Generate", "domain": "world", "mode": "a"},
	{"name": "Sculpt", "domain": "world", "mode": "b"},
	{"name": "Cartography", "domain": "cartography", "mode": "style"},
	{"name": "Journey", "domain": "civilization", "mode": "planner"},
]

## Plant `SEED_LAYOUTS` once per install, then never again.
##
## **The record that it happened is `DccSettings.layouts_seeded()`, a stored
## flag -- deliberately not "the list is empty".** A seed is an ordinary saved
## layout: forgettable, and re-saveable over. A user who forgets "Sculpt" must
## not find it back on the next launch, and emptiness cannot tell the
## difference between a first run and a user who forgot all four. That header
## on `layouts_seeded()` carries the rest of the argument.
##
## Two guards on top of the flag, and each answers a way this could damage
## something a user already had:
##
##  - **A name already in `layouts()` is left alone**, so an install that
##    predates this seeding and already has a layout called `Sculpt` keeps its
##    own. The flag alone would not cover that: it is absent on exactly those
##    installs.
##  - **A pair `RAIL_NODES` does not have is skipped and warned about**, not
##    written. A layout naming a mode that no longer exists restores nothing
##    and says nothing, which is the failure mode a typo here would ship.
##
## The region flags are the shell's own boot state -- all five shown, rail
## collapsed, the arrangement `Reset layout` restores. **No design specifies
## per-task dock hiding**, and inventing one here would put a decision nobody
## made into four files a user then has to undo; what the seeds are for is the
## domain-and-mode jump, and the rest is the arrangement the shell already
## boots into.
func _seed_layouts_once() -> void:
	if DccSettings.layouts_seeded():
		return
	var existing := DccSettings.layouts()
	var regions := {}
	for rid in WIN_REGION_IDS:
		regions[rid] = true
	for seed_row in SEED_LAYOUTS:
		var name := String(seed_row["name"])
		var domain := String(seed_row["domain"])
		var mode := String(seed_row["mode"])
		if existing.has(name):
			continue
		if DccShell.rail_node(domain, mode).is_empty():
			push_warning("DccMenus: seed layout \"%s\" names (%s, %s), which is not a RAIL_NODES pair -- not seeded."
				% [name, domain, mode])
			continue
		DccSettings.save_layout(name, {
			"regions": regions.duplicate(),
			"domain": domain,
			"mode": mode,
			"rail_expanded": false,
		})
	DccSettings.mark_layouts_seeded()

# -- Session mode (SM-7, `STORY_MENUS_PROPOSAL.md` §3.4 and §9 Q5) -------------
#
# Q5's default, taken by Ruling CK: **a toggle in Window that also seeds a
# layout.** The toggle is `Window ▸ Session mode` (Ctrl+Shift+M); the layout
# is an ordinary entry in `Window ▸ Layouts` named `Session`, stored by the
# same `DccSettings.save_layout()` every other layout uses -- there is no
# second store. What it does, in order:
#
#   on   refuse while a generation runs or a sculpt/paint draft is open
#        (`session_mode_refusal()`); remember the arrangement on screen
#        (`_capture_layout()`, plus every domain's mode); apply `Session`,
#        seeding it the first time (`_session_seed()`); disarm a WORLD tool;
#        raise the shell's gate (`DccShell.set_session_gate()`); disable the
#        generation rows (`_session_gate_row()` registrations).
#   off  store what is on screen as `Session` (so an arrangement adjusted at
#        the table is kept); lower the gate; re-enable the rows exactly as
#        they were; re-apply the remembered arrangement.
#
# **Never persisted.** The flag lives on `DccShell` and boots off; quitting
# with the mode on loses the remembered arrangement, and the next boot is the
# ordinary boot layout. That is SM-7's stated default (a toggle for one table
# session, not a preference), not an omission.

## The layout name Session mode seeds and restores. A user may forget it or
## save over it in Window ▸ Layouts like any other; the next toggle re-seeds a
## forgotten one.
const SESSION_LAYOUT := "Session"

## The row's tooltip, and the list of what the mode hides -- **derived from
## §3.4** ("hide WORLD generation and sculpt controls and the pipeline
## readouts; keep the map, notes, timeline bar and planner"), resolved to this
## shell's surfaces by `dcc_shell.gd`'s Session-mode block. `_sessionmode_probe`
## checks each named item against the live shell.
const SESSION_MODE_TIP := "For running a game or a writing session at the table. Hides the WORLD domain -- its rail mark and the Generate and Sculpt nodes, its dock (Generate, Planet, Geology, Hydrology, Climate, Ecology, World data, Terrain, Biomes), its sculpt and paint tool palette and RUN bar, and the right dock's pipeline and sculpt-stack readouts -- and disables the rows that start or reshape a world: File ▸ New world…, Generate world, Reset generation parameters, Reset one stage and New world from selection…, Window ▸ Workspace ▸ World, and on a tablet whose bar has a World menu the same rows there, with Generation pipeline, Sculpt and Seed & size…; on a phone the GENERATE tab goes. Keeps the map, CIVIL and CARTO, the timeline bar, notes and the vault, the Journey planner and the Story menu. Switches to the layout named Session (seeded the first time) and back to the previous one when turned off; arrangement changes made meanwhile are kept as Session. The world, its generation settings and the undo history are not touched. Not remembered across restarts."
## The reason every gated row carries while the mode is on.
const SESSION_GATED_TIP := "Hidden by Session mode, which keeps generation out of reach at the table. Window ▸ Session mode, Ctrl+Shift+M, turns it off and brings this back."
## Refusal: a generation owns the engine. The draft check below reads the
## engine (`sculpt_stamp_count`, `paint_draft_count`), and reaching it now is
## the `Gd<T>::bind() failed, already bound` panic (`engine_bridge.gd::_worker()`).
const SESSION_BUSY := "A generation is running. Session mode waits for it: turn it on when the run finishes."
## Refusal: an uncommitted draft. Its Commit and Discard live in WORLD, which
## the mode hides -- §7 risk 6 ("the draft is stranded"), answered by refusing.
const SESSION_DRAFT := "A sculpt or paint draft is not committed yet, and its Commit and Discard are in WORLD, which Session mode hides. Commit or discard it first."

## Ruling JR: every built Generate world row (710), as `{p, i}`; rows of a freed popup are skipped.
var _jr_rows: Array = []

## Ruling JR: paints every Generate world row from `EngineBridge.generate_locked()`: disabled with the padlock and
## `GENERATE_LOCK_TIP` while locked, enabled with `RUN_PIPELINE_TIP` otherwise. Runs on each popup's `about_to_popup`
## and on `generate_lock_changed`, so `CommandIndex` (which reads `is_item_disabled`) and the menu's own accelerator
## see the lock while the menu is closed. Leaves the rows alone while Session mode is on: that mode owns them then
## (`_reapply_session_rows`) and restores its own record when it goes off.
func _refresh_generate_rows() -> void:
	if _bridge == null or (_shell != null and _shell.is_session_mode()):
		return
	var locked: bool = _bridge.generate_locked()
	_jr_rows = _jr_rows.filter(func(r): return is_instance_valid(r["p"]))
	for r in _jr_rows:
		var p: PopupMenu = r["p"]
		var i := int(r["i"])
		if not is_instance_valid(p) or i >= p.item_count:
			continue
		p.set_item_disabled(i, locked)
		p.set_item_tooltip(i, EngineBridge.GENERATE_LOCK_TIP if locked else RUN_PIPELINE_TIP)
		p.set_item_icon(i, DccIcons.get_icon("lock", 12) if locked else null)

## Every row Session mode disables, as `{p, i}`, plus the state it had when the
## mode came on (`dis`, `tip`), restored verbatim when it goes off.
var _session_rows: Array = []
## Every `Window ▸ Session mode` check row, as `[popup, index]` (one per built
## Window menu), kept in step by `_sync_session_checks()`.
var _session_check_rows: Array = []
## What was on screen when the mode came on: `_capture_layout()`'s dictionary,
## and every domain's mode (a layout records only the active domain's).
var _session_prev_layout: Dictionary = {}
var _session_prev_modes: Dictionary = {}

## Registers row `i` of `p` as one Session mode disables. Called at build time
## beside the row; `_connect_session_gate()` (end of `build()`) then re-applies
## the gate after each popup's own refreshers, connected later so it runs last.
func _session_gate_row(p: PopupMenu, i: int) -> void:
	_session_rows.append({"p": p, "i": i})

## Connects the re-apply to `about_to_popup` and `popup_hide` of every popup
## holding a gated row, once, after every builder has connected its own
## refreshers (signal handlers run in connection order). Without it, a refresher
## such as `_build_reset_generation()`'s would re-enable its row on the next
## open, and a hide handler could re-enable one for the keyboard.
func _connect_session_gate() -> void:
	var seen := {}
	for r in _session_rows:
		var p: PopupMenu = r["p"]
		if seen.has(p):
			continue
		seen[p] = true
		p.about_to_popup.connect(_reapply_session_rows)
		p.popup_hide.connect(_reapply_session_rows)

## While the mode is on, forces every gated row disabled with the reason.
## A no-op while it is off: the rows' own refreshers own them then.
func _reapply_session_rows() -> void:
	if _shell == null or not _shell.is_session_mode():
		return
	for r in _session_rows:
		var p: PopupMenu = r["p"]
		var i := int(r["i"])
		if is_instance_valid(p) and i < p.item_count:
			p.set_item_disabled(i, true)
			p.set_item_tooltip(i, SESSION_GATED_TIP)

## Why the mode cannot come on now, or `""`. Busy is asked first and alone:
## the draft counts are engine reads.
func session_mode_refusal() -> String:
	if _bridge == null:
		return ""
	if bool(_bridge.generating):
		return SESSION_BUSY
	if bool(_bridge.has_world) and (_bridge.sculpt_stamp_count() > 0 or _bridge.paint_draft_count() > 0):
		return SESSION_DRAFT
	return ""

## The `Session` layout written the first time the mode comes on: every region
## shown, the rail collapsed, and the domain the table needs. Desktop and
## tablet open CIVIL ▸ Journey planner, which is the domain that draws the
## timeline bar (`app.gd::_on_workspace_changed`: `timeline_bar.visible = id ==
## "civilization"`) and holds Timeline, Travel and Factions. The phone opens
## CARTO ▸ Style instead, its MAP tab: CIVIL is not a phone tab, and selecting
## it lights MORE without the MORE screen open (`_phone_tab_for_domain()`).
## Judgement, not design: no artboard draws the Session layout.
func _session_seed() -> Dictionary:
	var regions := {}
	for rid in WIN_REGION_IDS:
		regions[rid] = true
	var phone: bool = _host != null and _host.has_method("is_phone") and _host.is_phone()
	return {
		"regions": regions,
		"domain": "cartography" if phone else "civilization",
		"mode": "style" if phone else "planner",
		"rail_expanded": false,
	}

## Turn Session mode on or off. Returns whether the shell is now in the asked
## state (false only when coming on was refused, with the reason on the status
## bar). Never touches the world, its generation parameters or the undo
## history; the only engine reads are the two draft counts, behind the busy
## check.
func set_session_mode(on: bool) -> bool:
	if _shell == null:
		return false
	if on == _shell.is_session_mode():
		_sync_session_checks()
		return true
	if on:
		var why := session_mode_refusal()
		if why != "":
			_host.set_status("hint", why, "warn")
			_sync_session_checks()
			return false
		_session_prev_layout = _capture_layout()
		_session_prev_modes.clear()
		for d in DccShell.DOMAINS:
			_session_prev_modes[String(d["id"])] = _shell.active_mode(String(d["id"]))
		if not DccSettings.layouts().has(SESSION_LAYOUT):
			DccSettings.save_layout(SESSION_LAYOUT, _session_seed())
		var data: Dictionary = DccSettings.layout(SESSION_LAYOUT).duplicate(true)
		## A `Session` saved by hand from WORLD (Save layout as… while the mode
		## was off) names a domain the mode is about to hide; take the seed's
		## domain and mode for that one field pair, keep the rest as stored.
		if DccShell.SESSION_HIDDEN_DOMAINS.has(String(data.get("domain", ""))):
			var seed := _session_seed()
			data["domain"] = seed["domain"]
			data["mode"] = seed["mode"]
		_apply_layout(data)
		## A WORLD tool still armed would keep its map-click handler live over a
		## domain the user can no longer see. Released through `arm_tool()`, the
		## same call Escape makes.
		if _host.has_method("arm_tool") and _world_tool_ids().has(String(_host.get("armed_tool"))):
			_host.arm_tool("inspect")
		_shell.set_session_gate(true)
		for r in _session_rows:
			var p: PopupMenu = r["p"]
			var i := int(r["i"])
			if is_instance_valid(p) and i < p.item_count:
				r["dis"] = p.is_item_disabled(i)
				r["tip"] = p.get_item_tooltip(i)
		_reapply_session_rows()
		_host.set_status("hint", "Session mode on: WORLD is hidden. Ctrl+Shift+M turns it off.", "text_dim")
	else:
		DccSettings.save_layout(SESSION_LAYOUT, _capture_layout())
		_shell.set_session_gate(false)
		for r in _session_rows:
			var p: PopupMenu = r["p"]
			var i := int(r["i"])
			if is_instance_valid(p) and i < p.item_count and r.has("dis"):
				p.set_item_disabled(i, bool(r["dis"]))
				p.set_item_tooltip(i, String(r["tip"]))
		## Every domain but the active one first, through `apply_domain_mode()`
		## (writes the mode, switches nothing); the layout then restores the
		## active domain and its mode, so the remembered arrangement is what
		## comes back, not only the half a layout records.
		var prev_dom := String(_session_prev_layout.get("domain", ""))
		for id in _session_prev_modes:
			var m := String(_session_prev_modes[id])
			if id != prev_dom and m != "" and m != _shell.active_mode(String(id)):
				_shell.apply_domain_mode(String(id), m)
		_apply_layout(_session_prev_layout)
		_host.set_status("hint", "Session mode off.", "text_dim")
	_sync_session_checks()
	return true

## The tool ids WORLD registers on the palette (`app.gd::set_domain_tools()`),
## plus `sculpt` and `paint`, which the sculpt/paint options bar also arms
## (`tool_bar.gd`). Read from the live registry, not copied.
func _world_tool_ids() -> Array:
	var out: Array = ["sculpt", "paint"]
	var reg = _host.get("_domain_tools")
	if reg is Dictionary:
		for e in (reg as Dictionary).get("world", []):
			if e is Dictionary and (e as Dictionary).has("id"):
				out.append(String(e["id"]))
	return out

## Moves every Session mode check row to the shell's real state.
func _sync_session_checks() -> void:
	for pair in _session_check_rows:
		var p: PopupMenu = pair[0]
		if is_instance_valid(p) and int(pair[1]) < p.item_count:
			p.set_item_checked(int(pair[1]), _shell.is_session_mode())

## Everything §2.6 names, off the live shell. **No new API was added for
## this**: the five region flags are the Window menu's own check state, and the
## rest are `DccShell` accessors that already existed.
func _capture_layout() -> Dictionary:
	## **Part A, 2026-09-13**: reads the REAL region state through
	## `_host.is_region_shown()` -- `toggle_region()`'s query counterpart --
	## rather than the Window popup's own check state. The popup's checks are
	## a shadow that only moved when ITS OWN row was pressed, so a layout
	## saved after a region changed some other way (a phone sheet's close
	## button, a restored layout, `Reset layout`'s phone branch) used to
	## capture the shadow's stale value instead of what was actually on
	## screen. Needs no popup at all now, so this no longer depends on the
	## Window menu ever having been opened.
	var regions := {}
	if _host != null and _host.has_method("is_region_shown"):
		for rid in WIN_REGION_IDS:
			regions[rid] = _host.is_region_shown(rid)
	var out := {
		"regions": regions,
		"domain": _shell.active_domain(),
		"mode": _shell.active_mode(),
		"rail_expanded": _shell.is_rail_expanded(),
	}
	## The phone tool sheet's detent. `DccShell.phone_detent()` publishes it
	## since 2026-09-01; until then this guard and its partner in
	## `_apply_layout()` named two methods that did not exist anywhere, so the
	## key was never written and never read while the submenu tooltip promised
	## it. The guard stays, and is now doing what it always claimed: the
	## capture probes instantiate `DccShell` bare, and an absent key restores
	## nothing -- the right answer on desktop, where there is no sheet.
	if _shell.has_method("phone_detent"):
		out["detent"] = String(_shell.phone_detent())
	## 3D-8 (`3D_VIEWPORT_SCOPE.md` §3.14: "a seeded layout may hold the 3D view"): whether the map shows the 3D view,
	## so a layout, Session mode's included, restores it, and turning Session mode off gives back the view it found.
	## Written only when the host has a viewport that can say (a bare `DccShell` in a capture probe has none).
	var vp = _host.get("viewport") if _host != null else null
	if vp != null and is_instance_valid(vp) and vp.has_method("is_3d"):
		out["view3d"] = bool(vp.is_3d())
	return out

## Applies a stored layout dictionary: toggles each region whose shown state differs (on a
## phone the left/right docks are skipped, since they are sheets), then domain, mode, rail
## expansion (collapsed when the key is absent) and the phone detent (only when present).
## `toggle_region` only flips, so each region is compared against the real checked state first.
func _apply_layout(data: Dictionary) -> void:
	var regions: Dictionary = data.get("regions", {})
	if _window_popup != null:
		for rid in WIN_REGION_IDS:
			if not regions.has(rid):
				continue
			## On a phone the docks are sheets opened on demand, not regions a
			## layout arranges: a layout's `left`/`right` flags describe the
			## desktop composition (the seed layouts' own note calls them the boot
			## arrangement, which on a phone is both sheets closed). Now that the
			## check marks read the sheets' real state, comparing against them
			## would open a sheet on every applied layout -- leave the sheets alone.
			if _host.is_phone() and (rid == ID_WIN_LEFT or rid == ID_WIN_RIGHT):
				continue
			var i := _window_popup.get_item_index(rid)
			if i < 0 or bool(regions[rid]) == _window_popup.is_item_checked(i):
				continue
			## `toggle_region` flips; there is no set-visible entry point, so a
			## difference is closed by one toggle and the menu's own check is
			## moved with it, exactly as a click on that row would.
			_host.toggle_region(rid)
			_sync_region_checks(_window_popup, rid)
	var domain := String(data.get("domain", ""))
	## SM-7: a layout naming a domain Session mode hides (any layout applied
	## from Window ▸ Layouts while the mode is on) restores its regions and the
	## rail but not its domain or mode -- `_shell.select_domain()` would refuse
	## it anyway, and the mode that follows would then be written against the
	## wrong domain. The shell's own refusal prints the way back.
	var domain_hidden := domain != "" and _shell.session_hides_domain(domain)
	if domain_hidden:
		_shell.select_domain(domain)
	elif domain != "" and domain != _shell.active_domain():
		_shell.select_domain(domain)
	var mode := String(data.get("mode", ""))
	if not domain_hidden and mode != "" and mode != _shell.active_mode():
		_shell.select_domain_mode(_shell.active_domain(), mode)
	_shell.set_rail_expanded(bool(data.get("rail_expanded", false)))
	if data.has("detent") and _shell.has_method("set_phone_detent"):
		_shell.set_phone_detent(String(data["detent"]))
	## 3D-8: the 2D or 3D view the layout was saved in. A layout saved before 3D-8 has no key and changes neither.
	if data.has("view3d"):
		var vp = _host.get("viewport") if _host != null else null
		if vp != null and is_instance_valid(vp) and vp.has_method("set_3d") and bool(vp.is_3d()) != bool(data["view3d"]):
			vp.set_3d(bool(data["view3d"]))

## Serves Window ▸ Layouts: Save / Forget open their prompts, index 0 is Default (reset every
## region), later ids apply a saved layout by name via `_apply_layout`. An id past the name
## list (the list changed since the popup was built) is ignored.
func _on_layout(id: int) -> void:
	if id == ID_WIN_SAVE_LAYOUT:
		_prompt_save_layout()
		return
	if id == ID_WIN_FORGET_LAYOUT:
		_prompt_forget_layout()
		return
	var i := id - ID_WIN_LAYOUT_FIRST
	if i == 0:
		_host.toggle_region(ID_WIN_RESET)
		if _window_popup != null:
			_sync_region_checks(_window_popup, ID_WIN_RESET)
		return
	i -= 1
	if i < 0 or i >= _layout_names.size():
		return
	var name := _layout_names[i]
	_apply_layout(DccSettings.layout(name))
	_host.set_status("hint", "layout \"%s\"" % name, "text_dim")

## The save modal's "THIS LAYOUT WILL RECORD" block -- `SaveLayout.dc.html` C3.
##
## **The same information the note used to carry as a sentence, read out of
## `snap` instead.** The sentence was accurate on the day it was written and
## had no way to stay that way: it named five region toggles, a domain, a mode
## and the rail, and nothing would have failed if `_capture_layout()` had
## stopped recording one of them. Reading the snapshot the modal is about to
## store cannot drift from it, because it *is* it.
##
## Takes the dictionary rather than calling `_capture_layout()` itself, so both
## branches of every row are reachable from a probe -- an absent key is not a
## state the live shell reaches from a built Window menu, and a row that dashes
## only in code nobody runs is a row whose reason nobody has read.
##
## `_host` is not touched here; `DccTheme.is_phone()` answers the one
## composition question this needs, and it is the same static the widget
## factories already resolve density from.
func _layout_readout(parent: Control, snap: Dictionary) -> void:
	parent.add_child(DccTheme.mono_label("THIS LAYOUT WILL RECORD", "text_faint",
		DccTheme.FS_MICRO, 1))
	var stats := DccWidgets.modal_inset(parent)
	var regions: Dictionary = snap.get("regions", {})
	for rid in WIN_REGION_IDS:
		var label := _region_label(rid)
		if regions.has(rid):
			DccWidgets.modal_stat(stats, label, "shown" if bool(regions[rid]) else "hidden")
		else:
			## True whenever it fires: `_capture_layout()` (Part A, 2026-09-13:
			## now reads `_host.is_region_shown()`, not a menu's check state)
			## writes nothing for a row only when `_host` itself carries no
			## such query -- not when a menu happens to be closed, since the
			## query reads live state and needs no popup built at all. An
			## absent key here means this snapshot did not come from a full
			## app host. Encoding it as "hidden" would be a plausible value
			## for no value, and it would be wrong in the common direction:
			## every region boots shown.
			DccWidgets.modal_stat_absent(stats, label,
				"Not readable. This snapshot was not captured through a full app host, so this region's live state is unknown here, not off.")
	var domain := String(snap.get("domain", ""))
	var mode := String(snap.get("mode", ""))
	if domain != "" and mode != "":
		## The rail token (`WORLD` / `CIVIL` / `CARTO`) for the domain, because
		## that is what the rail this layout restores actually says; the mode
		## is the stored `RAIL_NODES` string verbatim -- `a` and `b` included,
		## which is why the node's own label goes on the tooltip rather than
		## being shown in place of the value that is stored.
		var node := DccShell.rail_node(domain, mode)
		var rail := domain
		for dom in DccShell.DOMAINS:
			if String(dom["id"]) == domain:
				rail = String(dom["rail"])
		var row := DccWidgets.modal_stat(stats, "domain · mode", "%s · %s" % [rail, mode])
		row.tooltip_text = ("Restores the %s rail node \"%s\"." % [rail, String(node["label"])]) \
			if not node.is_empty() else \
			("Stored as (%s, %s), which is not a place the rail can show." % [domain, mode])
	else:
		DccWidgets.modal_stat_absent(stats, "domain · mode",
			"No domain is active on the shell this modal was opened from, so there is none to record.")
	if snap.has("rail_expanded"):
		DccWidgets.modal_stat(stats, "rail",
			"expanded" if bool(snap["rail_expanded"]) else "collapsed")
	else:
		DccWidgets.modal_stat_absent(stats, "rail",
			"Not readable: the snapshot carries no rail_expanded key, which only happens when it was not taken off a live DccShell.")
	## Phone only, and only when the key is there. The desktop and tablet
	## compositions draw no tool sheet, so a detent row there would describe a
	## surface the reader does not have -- `_capture_layout()` still stores the
	## key on every composition, and `_apply_layout()` still restores it, which
	## is what makes the row honest on the phone and noise everywhere else.
	if snap.has("detent") and DccTheme.is_phone():
		DccWidgets.modal_stat(stats, "tool sheet", String(snap["detent"]))
	## 3D-8: the map's view, when the snapshot could read it.
	if snap.has("view3d"):
		DccWidgets.modal_stat(stats, "map view", "3D" if bool(snap["view3d"]) else "2D")
	else:
		DccWidgets.modal_stat_absent(stats, "map view",
			"Not readable: the snapshot was not taken off a live map, so whether it shows 2D or 3D is unknown here.")
	## Drawn rather than omitted, on the artboard's own instruction: the docks
	## are drag-resizable (`DccShell._left_width` / `_right_width`, clamped
	## between `DccTheme.W_*_DOCK_MIN` and `_MAX` by the drag handler), and
	## neither `_capture_layout()` nor `_apply_layout()` touches a width. So
	## restoring a layout leaves both docks exactly where the user dragged
	## them. Whether it should is unresolved by two rounds of design and is not
	## settled here; the row makes the answer visible instead of assumed.
	DccWidgets.modal_stat_absent(stats, "dock widths",
		"Not recorded. The docks are drag-resizable, but a layout stores no width -- restoring one leaves both docks at their current size.")

## Name-and-save. Same modal shape as `Pack metadata…` above, phone presentation
## included -- one `LineEdit`, over a live `_layout_readout()` of the snapshot
## about to be stored.
##
## **A same-named entry is overwritten rather than duplicated**
## (`DccSettings.save_layout`), and the modal says so at the moment it matters
## rather than in advance: the OK button reads `Replace` and a warning line
## appears under the well exactly while the typed name is one that already
## exists. That is a wording change, not a behaviour change -- replacing has
## always been what this does, and the note used to disclose it as a sentence
## a user read before typing anything.
func _prompt_save_layout() -> void:
	var d := ConfirmationDialog.new()
	d.title = "Save layout as"
	d.min_size = Vector2i(360, 0)
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 8)
	body.add_child(DccTheme.label("Name", "text_dim", DccTheme.FS_SMALL))
	var le := LineEdit.new()
	## The first **free** `Layout N`, not `count + 1`. The counter was a fair
	## approximation while the list was empty until the user filled it; seeding
	## four named task layouts on first run broke it in both directions at once
	## -- it offered `Layout 5` on a first save (the artboard draws `Layout 1`),
	## and it can land on a name that already exists as soon as the numbering
	## and the count disagree, which is the one thing a pre-filled name must
	## never do.
	var n := 1
	while DccSettings.layouts().has("Layout %d" % n):
		n += 1
	le.text = "Layout %d" % n
	le.select_all_on_focus = true
	DccWidgets.well(le)
	body.add_child(le)
	var clash := DccTheme.label("", "warn", DccTheme.FS_MICRO)
	clash.autowrap_mode = TextServer.AUTOWRAP_WORD_SMART
	clash.visible = false
	body.add_child(clash)
	_layout_readout(body, _capture_layout())
	d.add_child(body)
	_phone_title(d, body)
	## `layouts()` rather than the `_layout_names` the submenu drew: that array
	## is only as fresh as the last `_refresh_layouts_menu()`, the same reason
	## `_prompt_forget_layout()` re-reads its own list at open.
	var restate := func():
		var typed := le.text.strip_edges()
		var hit := typed != "" and DccSettings.layouts().has(typed)
		clash.visible = hit
		if hit:
			clash.text = "\"%s\" already exists. Saving replaces it." % typed
		d.ok_button_text = "Replace" if hit else "Save"
	le.text_changed.connect(func(_t: String): restate.call())
	restate.call()
	d.confirmed.connect(func():
		var name := le.text.strip_edges()
		if name != "":
			var replaced := DccSettings.layouts().has(name)
			DccSettings.save_layout(name, _capture_layout())
			_refresh_layouts_menu()
			_host.set_status("hint",
				"layout \"%s\" %s" % [name, "replaced" if replaced else "saved"], "text_dim")
		d.queue_free())
	d.canceled.connect(func(): d.queue_free())
	if _host.is_phone():
		DccWidgets.phone_window(d, _host)
	_host.add_child(d)
	## Call two -- see `_open_pack_metadata` above for why.
	if _host.is_phone():
		_host.phone_fit(d, 1.0)
	if not DccWidgets.phone_present(d, _host):
		d.popup_centered()
	le.grab_focus.call_deferred()

## Pick-and-forget, the mirror of `_prompt_save_layout()` above and built to
## the same shape: one modal, one control, one note, the phone presentation
## the rest of this file's dialogs already get.
##
## An `OptionButton` rather than a `LineEdit`: forgetting is destructive and
## the set of valid answers is finite and already known, so there is no
## reason to let a typo name something that does not exist -- and no reason
## for a second confirmation on top of a modal whose OK button says Forget.
##
## The list is re-read at open rather than reusing `_layout_names`, which is
## only as fresh as the last `_refresh_layouts_menu()`.
func _prompt_forget_layout() -> void:
	var names := DccSettings.layout_names()
	if names.is_empty():
		return
	var d := ConfirmationDialog.new()
	d.title = "Forget layout"
	d.min_size = Vector2i(360, 0)
	var body := VBoxContainer.new()
	body.add_theme_constant_override("separation", 8)
	body.add_child(DccTheme.label("Layout", "text_dim", DccTheme.FS_SMALL))
	var ob := OptionButton.new()
	for n in names:
		ob.add_item(String(n))
	ob.selected = 0
	body.add_child(ob)
	DccWidgets.note(body,
		"Removes the stored snapshot only. Nothing on screen moves, and the built-in Default is unaffected.")
	d.add_child(body)
	_phone_title(d, body)
	d.ok_button_text = "Forget"
	d.confirmed.connect(func():
		var i := ob.selected
		if i >= 0 and i < names.size():
			var name := String(names[i])
			DccSettings.forget_layout(name)
			_refresh_layouts_menu()
			_host.set_status("hint", "layout \"%s\" forgotten" % name, "text_dim")
		d.queue_free())
	d.canceled.connect(func(): d.queue_free())
	if _host.is_phone():
		DccWidgets.phone_window(d, _host)
	_host.add_child(d)
	## Call two -- see `_open_pack_metadata` above for why.
	if _host.is_phone():
		_host.phone_fit(d, 1.0)
	if not DccWidgets.phone_present(d, _host):
		d.popup_centered()

## The five region rows were checked once at build time and never again, so a
## toggle left the checkmark saying the opposite of the truth until the next
## restart. Not noticed on desktop, where the mark is a small tick a pointer
## user glances past; unmissable on the phone, where `phone_menu.gd` draws the
## same state as a full 40 dp switch that visibly refused to move. Fixed here
## rather than there, because the stale state is the popup's, not the
## presentation's -- the desktop menu was wrong too.
##
## `Reset layout` re-shows every region (`DccApp.toggle_region`'s own
## `ID_WIN_RESET` branch), so it re-checks all five rather than flipping one.
const WIN_REGION_IDS: Array[int] = [ID_WIN_LEFT, ID_WIN_RIGHT, ID_WIN_TIMELINE,
	ID_WIN_STATUS, ID_WIN_RAIL]

## The wording of those five rows, in one place (the one exception is
## `_region_label()`, which renames the right dock once it is the Context panel). `_window()` builds the check
## items from it and `_layout_readout()` labels the save modal's rows from it,
## so the modal cannot describe a region the Window menu does not have.
##
## **The fifth region is `Domain rail`, not "Tool options".** The
## `SaveLayout.dc.html` artboard drew Left dock / Right dock / **Tool options**
## / Timeline / Status bar and told the reader to confirm the five against the
## code before drawing them. Confirmed 2026-09-06: `WIN_REGION_IDS` above is
## the list, there is no tool-options region toggle anywhere in this menu, and
## the rail appears twice in a layout for two different reasons -- as a
## *visibility* flag here, and as `rail_expanded` in `_capture_layout()`, which
## is its width. The artboard is the stale party and the readout follows this.
const WIN_REGION_LABELS := {
	ID_WIN_LEFT: "Left dock",
	ID_WIN_RIGHT: "Right dock",
	ID_WIN_TIMELINE: "Timeline strip",  ## IA-3 (D-4): the region's own name, so it is not read as Story ▸ Timeline
	ID_WIN_STATUS: "Status bar",
	ID_WIN_RAIL: "Domain rail",
}

## The name the right dock takes once it is the Context panel (`PC_SHELL_PROPOSAL.md` §3.3, PC-4),
## used for its region row, its submenu and its Open windows row. One string, so the three cannot
## drift apart.
const CONTEXT_PANEL_LABEL := "Context panel"

## Why Window ▸ Context panel ▸ Inspect is disabled before PC-4. Checked 2026-11-01 at `a38e0ac`:
## `right_dock.gd` holds one `_context` at a time and builds no tabs (`grep -c 'TabBar\|TabContainer'
## shell/right_dock.gd` is 0).
const CTX_INSPECT_TODO := "Not built yet: the right dock shows one thing at a time and has no tabs. Inspect, Note and Ask come later, with the Context panel."
## Why Note is disabled before PC-5. Points at the row that does the nearest thing today, which is
## Story's shipped form until PC-5 (`04_menus_story.gd`).
const CTX_NOTE_TODO := "Not built yet: the Note tab comes later. Meanwhile Story ▸ Notes for this place opens a settlement's note in the vault window."
## Why Ask is disabled before PC-6. Points at Story's shipped assistant row.
const CTX_ASK_TODO := "Not built yet: the Ask tab comes later. Meanwhile Story ▸ Assistant panel… opens the assistant in its own window."
## Why Pin is disabled before PC-4. `right_dock.gd` has no pinned state of its own: its "pin" words
## are map pins and the settlement it shows, which every pick replaces.
const CTX_PIN_TODO := "Not built yet: the right dock always shows the latest pick and cannot hold one subject while you select another. Pinning comes later, with the Context panel."
## Why Follow is disabled before PC-4: with no pin there is nothing to release.
const CTX_FOLLOW_TODO := "Not built yet: there is no pin to release, because the right dock always follows the latest pick. This comes later, with the Context panel."

## The five rows' tooltips once each is live, from §3.3 and §3.5. `CTX_NOTE_TIP` follows Ruling DY's VQ4
## (2026-11-01, "Open in Write"): a note opens in Write, with Preview a toggle. It said "in Preview", the
## proposal's default before that ruling; if the Note tab is ruled to differ from the vault editor, this
## string changes with it.
const CTX_INSPECT_TIP := "Shows the Context panel's Inspect page: the selection, or what the panel is pinned to, with its facts and history. Every name there selects it; every year moves the timeline."
const CTX_NOTE_TIP := "Shows the Context panel's Note tab: the subject's own note, open in Write as every note opens. Preview (Ctrl+E) renders it."
const CTX_ASK_TIP := "Shows the Context panel's Ask tab with the cursor in its input. Off until you turn the assistant on in Preferences ▸ Application ▸ Assistant."
const CTX_PIN_TIP := "Keeps the panel on what it shows now while you select other things. A banner then offers to pin it to the new selection or to follow again."
const CTX_FOLLOW_TIP := "Releases a pin: the panel shows the selection again and follows each new one."
## Status line when Pin finds nothing to hold (`pin_context_panel()` answered false).
const CTX_PIN_NOTHING := "Nothing to pin: the panel is empty. Select something first."

## **Ruling DY's modules** (owner, 2026-11-01): `[key, title, id]` for each of the ten the owner chose, in the
## order the ruling lists them. The key is the module's id in the panel's registry and in the user's stored
## arrangement (`DccApp.context_module_registry()`, `context_panel_modules()`, `90_pc_milestone_stubs.gd`),
## the title is its row's and its tab's label, and the id is its row's (`01_menus_ids_helpers.gd`).
## Append-only: a key, an id and a title's meaning are a module's identity (a rebind is keyed by the id, a
## saved arrangement by the key), so none is ever reordered, reused or renamed in place. The registry must
## use these keys and titles, never a second spelling of them. "Compare" was offered and not chosen.
const CTX_MODULES: Array = [
	["history", "History", ID_WIN_CTX_MOD_HISTORY],
	["economy", "Economy", ID_WIN_CTX_MOD_ECONOMY],
	["military", "Military", ID_WIN_CTX_MOD_MILITARY],
	["faith", "Faith, culture & relations", ID_WIN_CTX_MOD_FAITH],
	["territory", "Territory", ID_WIN_CTX_MOD_TERRITORY],
	["city", "City layout", ID_WIN_CTX_MOD_CITY],
	["here", "Here", ID_WIN_CTX_MOD_HERE],
	["routes", "Routes & journeys", ID_WIN_CTX_MOD_ROUTES],
	["links", "Links", ID_WIN_CTX_MOD_LINKS],
	["recent", "Recent & bookmarks", ID_WIN_CTX_MOD_RECENT],
]

## Why a MODULES row is disabled when its module is not in this build's registry: `%s` is the module's title,
## then where that content lives (`CTX_MODULE_TODAY`), so the reason is a door, not only a "not yet". Since
## PC-10 (2026-11-08) every module is registered (`DccApp.context_module_registry()`), so no row takes this
## form in a shipped build; it stays as the row's form should a module ever be withdrawn from the registry.
const CTX_MODULE_TODO := "Not built yet: %s comes later, as a tab of the Context panel. %s"

## Where each module's content lives today, each read at its builder on 2026-11-01 at `3099309`
## (`90_pc_milestone_stubs.gd::context_module_registry()` names the symbols). Recent & bookmarks has no
## home today and says so; a "Meanwhile" that pointed nowhere would be a dead control's promise.
const CTX_MODULE_TODAY: Dictionary = {
	"history": "Meanwhile the Place editor's Timeline and Political history tabs, and the Factions window's History tab.",
	"economy": "Meanwhile the Place editor's Economy & notables tab, and the Factions window's Economy tab.",
	"military": "Meanwhile the Factions window's Military tab; a selected place's garrison is in the right dock.",
	"faith": "Meanwhile the Factions window's Relations tab (relations and faith) and its Identity tab (culture).",
	"territory": "Meanwhile the Factions window's Territory tab.",
	"city": "Meanwhile the Place editor's Layout tab, and the City viewer.",
	"here": "Meanwhile the right dock's cursor sample, its default view, reads the terrain under the cursor.",
	"routes": "Meanwhile the right dock shows a picked route, and Story ▸ Journey planner and Saved journeys… plan and list journeys.",
	"links": "Meanwhile the Place editor's Vault notes tab and the Markdown vault window list a note's backlinks.",
	"recent": "Nothing shows the selection history yet: it comes later, with one shared selection, and bookmarks are new.",
}

## Each MODULES row's tooltip once its module is built: what the tab shows, in the words of the owner's
## options (Ruling DY), so the row says what ticking it adds.
const CTX_MODULE_TIPS: Dictionary = {
	"history": "Adds a History tab: who held a place over time and its timeline, a faction's history, and the dated entries in the subject's note. Every year moves the timeline.",
	"economy": "Adds an Economy tab: a place's economy and notables, or a faction's economy, currency and tariffs.",
	"military": "Adds a Military tab: a faction's armies, garrisons and conflicts, or whether a place is fortified and its garrison.",
	"faith": "Adds a Faith, culture & relations tab: a faction's relations, its faith and its culture.",
	"territory": "Adds a Territory tab: a faction's claims, provinces and influence.",
	"city": "Adds a City layout tab: a settlement's layout, as the City viewer draws it.",
	"here": "Adds a Here tab: the terrain under the subject, or under the cursor while nothing is selected (elevation, climate, biome).",
	"routes": "Adds a Routes & journeys tab: the roads from the subject, saved journeys through it, and Plan a journey from here.",
	"links": "Adds a Links tab: the notes that link to the subject, and unlinked mentions with a one-click Link.",
	"recent": "Adds a Recent & bookmarks tab: the selection history as a list, and the subjects you bookmark.",
}

## Why Reset panel is disabled before PC-4: there is no arrangement to reset.
const CTX_RESET_TODO := "Not built yet: there are no tabs to rearrange. This comes later, with the Context panel."
## Reset panel's tooltip once it is live.
const CTX_RESET_TIP := "Puts the Context panel back to its three tabs, Inspect · Note · Ask, in that order. Added modules are removed; their content is not touched."
## Status line when a module could not be added or removed (`set_context_module_shown()` answered false):
## the one refusal its contract allows for a listed module, which is leaving the panel with no tab.
const CTX_MODULE_REFUSED := "The Context panel keeps at least one tab. Add another before removing this one."

## The suffix an Open windows row carries when its window is popped out into its own OS window
## (`Window.is_embedded()` false). The `PREF_VALUE_SEP` spacing, the house way of adding a second
## column a `PopupMenu` cannot draw.
## The suffix of an Open windows row for a context window held in the trail, behind the one on screen.
const OPEN_WINDOW_TRAIL_SUFFIX := "   in trail"
const OPEN_WINDOW_NATIVE_SUFFIX := "   own window"
## Open windows' empty state. The shipped readout said "none of the dialogs this menu tracks is
## open"; it tracks every window now.
const OPEN_WINDOWS_NONE_TIP := "Nothing to raise: no window is open. It fills in as windows are opened, popped-out ones included, and picking a row brings that window to the front."

## The label of region row `rid`: `WIN_REGION_LABELS`' wording, except that the right dock is called
## the Context panel once it is one (PC-4), on every form factor: on the phone the row then names the
## selection sheet (Ruling DX PQ13; it read "Right dock" there until that ruling). `_window()` and
## `_layout_readout()` both read this, so the menu and the Save layout modal cannot name the region
## differently. Must never rename a region the build does not have: the test is the panel's own Inspect
## tab (on the phone, its route to the sheet), not the proposal.
func _region_label(rid: int) -> String:
	if rid == ID_WIN_RIGHT and _context_tab_ready("inspect"):
		return CONTEXT_PANEL_LABEL
	return String(WIN_REGION_LABELS[rid])

## Window ▸ Context panel ▸ (§3.3, §3.8): Inspect, Note, Ask (assistant) with Ctrl+1/2/3, then Pin to
## the current subject and Follow the selection, in the mockup's order and words. A submenu of its
## own (node `ContextPanelMenu`, free in `shell/` at a38e0ac), so its ids never reach the Window popup's
## `toggle_region` handler.
##
## Each row is live only when the panel has what it calls (`_context_tab_ready()`; Pin and Follow also
## need the panel itself, so they test Inspect, the panel's first tab), and a `_todo` with its reason
## otherwise. Ctrl+1, Ctrl+2 and Ctrl+3 were free: no row binds a digit, and the Layers popover's 1-8
## answer only while it is open (`layers_popover.gd::_input` returns while hidden). **While the popover
## is open, Ctrl+1-3 pick a layer**: its `is_action_pressed()` uses the default `exact_match = false`, so
## an unmodified action matches a Ctrl chord too. That is the popover's own scope and is left alone.
##
## Built on every form factor. On the tablet below 1 180 dp it is ☰ ▸ Window ▸ Context panel ▸. On the
## phone (Ruling DX PQ13) it is MENU ▸ Window ▸ Context panel ▸, its rows reaching the selection sheet, the
## vault and the assistant through `open_context_tab()`'s phone contract, and its Ctrl+1/2/3 never fire
## there (the phone's menu bar is a hidden model, so no accelerator does).
##
## **Ruling DY (2026-11-01): then a MODULES band** of ten rows (`CTX_MODULES`, `_build_context_module_row()`)
## and Reset panel, on the desktop and the tablet only. Ctrl+1/2/3 stay on Inspect, Note and Ask whatever the
## order of the tabs (the owner's "tabs you arrange" moves tabs, not keys); a module gets no default key, and
## its row is rebindable by id like any other. The ticks are read on every popup
## (`_refresh_context_modules()`), because the tab strip's own + and Remove change them while this menu is shut.
func _build_context_panel_menu(p: PopupMenu) -> void:
	var sub := PopupMenu.new()
	sub.name = "ContextPanelMenu"
	_shell.style_popup(sub)
	p.add_child(sub)
	p.add_submenu_item(CONTEXT_PANEL_LABEL, sub.name)
	if _context_tab_ready("inspect"):
		_live(sub, "Inspect", ID_WIN_CTX_INSPECT, KEY_MASK_CTRL | KEY_1)
		sub.set_item_tooltip(sub.item_count - 1, CTX_INSPECT_TIP)
	else:
		_todo(sub, "Inspect", CTX_INSPECT_TODO)
	if _context_tab_ready("note"):
		_live(sub, "Note", ID_WIN_CTX_NOTE, KEY_MASK_CTRL | KEY_2)
		sub.set_item_tooltip(sub.item_count - 1, CTX_NOTE_TIP)
	else:
		_todo(sub, "Note", CTX_NOTE_TODO)
	if _context_tab_ready("ask"):
		_live(sub, "Ask (assistant)", ID_WIN_CTX_ASK, KEY_MASK_CTRL | KEY_3)
		sub.set_item_tooltip(sub.item_count - 1, CTX_ASK_TIP)
	else:
		_todo(sub, "Ask (assistant)", CTX_ASK_TODO)
	## IA-1, audit X-16 (Ruling IK; `MENU_REORGANISATION_PROPOSAL.md` section 4.3): Pin and Follow are not built on
	## the phone. The phone has no pin (`app.gd::pin_context_panel` answers false there, `right_dock.gd::pin` needs
	## the panel chrome) and Follow acts only while pinned, so the two rows did nothing; Ruling DX PQ13's "every row
	## a meaning there" now drops them, leaving Inspect, Note and Ask.
	if not _phone_omits("context_pin_follow"):
		sub.add_separator()
		if _context_tab_ready("inspect") and _host_has("pin_context_panel"):
			_live(sub, "Pin to the current subject", ID_WIN_CTX_PIN)
			sub.set_item_tooltip(sub.item_count - 1, CTX_PIN_TIP)
		else:
			_todo(sub, "Pin to the current subject", CTX_PIN_TODO)
		if _context_tab_ready("inspect") and _host_has("follow_selection"):
			_live(sub, "Follow the selection", ID_WIN_CTX_FOLLOW)
			sub.set_item_tooltip(sub.item_count - 1, CTX_FOLLOW_TIP)
		else:
			_todo(sub, "Follow the selection", CTX_FOLLOW_TODO)
	## Ruling DY: the modules, on the desktop and the tablet. Not on the phone, which has no panel to add a
	## tab to (§3.11, "the model, not the panel"); its three rows above (X-16) are its whole submenu.
	if not _phone_omits("context_modules"):
		sub.add_separator("MODULES")
		for m in CTX_MODULES:
			_build_context_module_row(sub, m)
		sub.add_separator()
		if _host_has("reset_context_panel"):
			_live(sub, "Reset panel", ID_WIN_CTX_RESET)
			sub.set_item_tooltip(sub.item_count - 1, CTX_RESET_TIP)
		else:
			_todo(sub, "Reset panel", CTX_RESET_TODO)
		sub.about_to_popup.connect(_refresh_context_modules.bind(sub))
		_refresh_context_modules(sub)
	sub.id_pressed.connect(_on_context_panel)

## Whether module `key` is built in this host: `DccApp.context_module_registry()` lists an entry whose
## "key" is `key`. Asked per module, as `_context_tab_ready()` asks per tab, because the ten modules are
## extracted from their windows one by one and a row must stay a `_todo` until its own module exists.
## Must never infer a module from the panel's other methods: a registry with three entries says nothing
## about the other seven.
func _context_module_ready(key: String) -> bool:
	if not _host_has("context_module_registry"):
		return false
	for e in _host.context_module_registry():
		if typeof(e) == TYPE_DICTIONARY and String((e as Dictionary).get("key", "")) == key:
			return true
	return false

## One MODULES row, `m` being a `CTX_MODULES` entry: a check row with its tooltip once the module is built
## (`_context_module_ready()`), otherwise a `_todo` whose reason names where that content lives today
## (`CTX_MODULE_TODAY`). Its tick is not set here: `_refresh_context_modules()` reads it.
func _build_context_module_row(sub: PopupMenu, m: Array) -> void:
	var key := String(m[0])
	var title := String(m[1])
	if _context_module_ready(key):
		sub.add_check_item(title, int(m[2]))
		sub.set_item_tooltip(sub.item_count - 1, String(CTX_MODULE_TIPS[key]))
	else:
		_todo(sub, title, CTX_MODULE_TODO % [title, String(CTX_MODULE_TODAY[key])])

## Ticks each built module's row when that module is in the user's panel (`context_panel_modules()`), on
## every popup of the submenu and once at build. A row still a `_todo` has no item with the module's id
## (`_todo()` adds by index), so `get_item_index()` answers -1 and it is skipped. Reads only; never adds or
## removes a tab.
func _refresh_context_modules(sub: PopupMenu) -> void:
	if not _host_has("context_panel_modules"):
		return
	var shown: PackedStringArray = _host.context_panel_modules()
	for m in CTX_MODULES:
		var i := sub.get_item_index(int(m[2]))
		if i >= 0 and sub.is_item_checkable(i):
			sub.set_item_checked(i, shown.has(String(m[0])))

## The `CTX_MODULES` key of row `id`, or "" when `id` is not a module row's.
func _context_module_key(id: int) -> String:
	for m in CTX_MODULES:
		if int(m[2]) == id:
			return String(m[0])
	return ""

## Window ▸ Context panel ▸'s dispatcher. Its ids are on live rows only, so the host has each method
## whenever one arrives (a module row is live only once the registry lists it, and
## `90_pc_milestone_stubs.gd` makes the registry, the arrangement and its setter land together). Pin's `false`
## (nothing to hold) says so in the status line. A module row (Ruling DY) flips its module in or out of the
## panel, reading the arrangement at the press, never a tick cached at build; a refusal (the panel's last
## tab) says why in the status line.
func _on_context_panel(id: int) -> void:
	match id:
		ID_WIN_CTX_INSPECT: _host.open_context_tab("inspect")
		ID_WIN_CTX_NOTE: _host.open_context_tab("note")
		ID_WIN_CTX_ASK: _host.open_context_tab("ask")
		ID_WIN_CTX_PIN:
			if not bool(_host.pin_context_panel()):
				_host.set_status("hint", CTX_PIN_NOTHING, "text_ghost")
		ID_WIN_CTX_FOLLOW: _host.follow_selection()
		ID_WIN_CTX_RESET: _host.reset_context_panel()
		_:
			var key := _context_module_key(id)
			if key == "":
				return
			var shown: PackedStringArray = _host.context_panel_modules()
			if not bool(_host.set_context_module_shown(key, not shown.has(key))):
				_host.set_status("hint", CTX_MODULE_REFUSED, "text_ghost")

## Moves Window-menu check marks to match a region toggle without waiting for the next
## popup: `ID_WIN_RESET` checks every region; a region id flips its own tick; any other id is
## ignored. Mirrors what a click on the row would have done.
func _sync_region_checks(p: PopupMenu, id: int) -> void:
	if id == ID_WIN_RESET:
		for rid in WIN_REGION_IDS:
			var ri := p.get_item_index(rid)
			if ri >= 0:
				p.set_item_checked(ri, true)
		return
	if not WIN_REGION_IDS.has(id):
		return
	var i := p.get_item_index(id)
	if i >= 0:
		p.set_item_checked(i, not p.is_item_checked(i))

## Every window open right now: each visible `AcceptDialog` anywhere under `DccApp`, docked or popped
## out, in tree order. Walked rather than listed (finding W5): the six fields this menu named by hand
## missed the faction roster, the Place editor, the vault, the City viewer, the assistant, Conflicts,
## Saved journeys and every pop-out, and a hand list falls behind the next window someone adds.
## `owned = false`, because windows built in code have no owner and the default would find none. A
## pop-out is still a child of `DccApp` (`PopoutHost.prepare()` only sets `force_native`), so the walk
## finds it like any other window.
func _visible_windows() -> Array:
	var out: Array = []
	if _host == null:
		return out
	for n in (_host as Node).find_children("*", "AcceptDialog", true, false):
		if (n as Window).visible:
			out.append(n)
	return out

## The Open windows row for window `w`: its own title (most windows put their subject there,
## "Place — Korrath", "Markdown vault — …"), or its `PopoutHost.key_for()` key made readable when the
## title is empty (a borderless phone window draws its title in its own header instead), plus
## `OPEN_WINDOW_NATIVE_SUFFIX` when it is popped out.
func _open_window_label(w: Window) -> String:
	var t := w.title.strip_edges()
	if t == "":
		t = PopoutHost.key_for(w).replace("_", " ").capitalize()
	if not w.is_embedded():
		t += OPEN_WINDOW_NATIVE_SUFFIX
	return t

## Window ▸ Open windows (WI-03), rebuilt on every popup because it changes between opens: the
## Context panel first while it is shown (from PC-4; §3.6: "lists every open window, the Context panel
## and pop-outs included"), then every window `_visible_windows()` finds. Rows are checked, as they
## always were: an Open windows row is an open thing. Its empty state is a readout, never a silent dark
## row (`_menuwire_probe.gd` checks that every disabled row states a reason).
##
## While an exclusive dialog is open the menu bar takes no input. Since PC-7 (§3.6) the five context
## windows (the faction roster, the Place editor, the City viewer, Conflicts, Saved journeys) are not
## exclusive on the desktop, so the menu is reachable with them open and lists them; the walk needed no
## change for it. Every other window is still modal, and the list cannot be opened over one.
## The same test on every form factor (Ruling DX PQ13). On the phone it lists the selection sheet only
## while that sheet is shown, which MENU's own opening ends (`DccShell._close_all_phone_overlays()`), so
## the phone's list shows windows in practice.
func _refresh_open_windows() -> void:
	_windows_popup.clear()
	_open_windows.clear()
	if _context_tab_ready("inspect") and _host.is_region_shown(ID_WIN_RIGHT):
		_windows_popup.add_check_item(CONTEXT_PANEL_LABEL, ID_LIST_OPEN_WINDOWS + _open_windows.size())
		_windows_popup.set_item_checked(_windows_popup.item_count - 1, true)
		_open_windows.append(CONTEXT_PANEL_LABEL)
	for w in _visible_windows():
		_windows_popup.add_check_item(_open_window_label(w as Window), ID_LIST_OPEN_WINDOWS + _open_windows.size())
		_windows_popup.set_item_checked(_windows_popup.item_count - 1, true)
		_open_windows.append(w)
	## The context windows the trail holds behind the one on screen (`context_nav.gd`): not visible, so the
	## walk above cannot find them. Unchecked, since they are not open on screen; picking one walks the trail
	## to it. Its own title (the faction, the place), so a row names its subject like any other.
	var nav = _host.get("context_nav")
	if nav != null:
		for w in nav.hidden_windows():
			_windows_popup.add_item(_open_window_label(w as Window) + OPEN_WINDOW_TRAIL_SUFFIX, ID_LIST_OPEN_WINDOWS + _open_windows.size())
			_open_windows.append(w)
	if _open_windows.is_empty():
		_readout(_windows_popup, "No windows open", OPEN_WINDOWS_NONE_TIP)

## Brings the picked entry to the front. The Context panel: `open_context_tab("")`, which shows it on
## the tab it already has. A docked modal window: `popup_centered()`, as shipped (on a visible
## `AcceptDialog` it re-centres and raises it). A docked non-blocking window (PC-7) and a popped-out
## window: `grab_focus()` only, which raises it where it is, because a window the user dragged beside
## the map, or placed on a second screen, must not be pulled back to the centre.
## Ignores an index past the list or a window freed since the menu was built.
func _on_open_window(id: int) -> void:
	id -= ID_LIST_OPEN_WINDOWS   ## IA-0: the row's index (see `ID_LIST_FIRST`)
	if id < 0 or id >= _open_windows.size():
		return
	var entry = _open_windows[id]
	if typeof(entry) == TYPE_STRING:
		_host.open_context_tab("")
		return
	if not is_instance_valid(entry):
		return
	var w := entry as Window
	var nav = _host.get("context_nav")
	if not w.visible and nav != null:
		nav.show_window(w)
		return
	if w.is_embedded() and w.exclusive:
		w.popup_centered()
	else:
		w.grab_focus()


# -- §2.7 Help ----------------------------------------------------------------

## Help ▸ Keyboard reference…'s tooltip: what it lists and where the editor is, so the two rows that
## open one dialog say which way each opens it. Enabled rows' tooltips do not enter the command index
## (its blurb for a live row is the menu's name), so this changes no search result.
const HELP_KEYBOARD_REFERENCE_TIP := "Every keyboard shortcut, read from the menus each time it opens, and the keys no menu carries. Read-only: Preferences ▸ Application ▸ Keyboard shortcuts… changes them."

## Help ▸ Gesture reference…'s tooltip, which the phone draws as the row's second line. Says what the screen is,
## in the words its own header uses (`phone_menu.gd::SCREEN_TITLES`' "the gestures Cartalith understands").
const HELP_GESTURES_TIP := "Every touch gesture the map and the sheets answer to."

## Help ▸ Gesture reference…, on the phone only (MS-4; mobile-shell draft 09): opens `PhoneMenu`'s `gestures`
## screen through `DccShell.phone_open_menu_screen()`. It is the mockup's own row (`Shell.dc.html`, Help,
## `mobile: true`), and since MS-4 it is that screen's only door: MENU no longer opens the Preferences and Help
## screens that carried it. The row sits third, the mockup's order (Documentation, Keyboard reference…, Gesture
## reference…, Credits…). Not built on the tablet shell or the desktop, whose rows have no surface to open (the
## gesture screen is `PhoneMenu`'s, and only the phone builds one). Must never be built where
## `phone_open_menu_screen()` does nothing, or the row would be a dead control.
func _build_gesture_reference_row(p: PopupMenu) -> void:
	if not (DccTheme.is_phone() and PHONE_ONLY.has("gesture_reference")):
		return
	_live(p, "Gesture reference…", ID_HELP_GESTURES)
	p.set_item_tooltip(p.item_count - 1, HELP_GESTURES_TIP)

## The one-line "Keyboard reference…" row (Help's read-only `ID_HELP_SHORTCUTS`),
## its own function since 2026-09-12 for the same reason as
## `_build_asset_library_row()`: the tablet's ☰ overflow and PC/phone's Help
## menu build the identical row from one source.
##
## **"Keyboard shortcuts…" until PC-9** (`PC_SHELL_PROPOSAL.md` §3.8, finding
## M2). Preferences ▸ Keyboard shortcuts… is the editor (`ShortcutsDialog.
## open_editable()`); this row opens the same dialog read-only
## (`app.gd::open_shortcuts()` -> `ShortcutsDialog.open()`), so it is named for
## what it opens. Same id: a quick-bar pin (`menu:72`) and the assistant's
## window list (`llm_view.gd::WINDOWS`, entry "shortcuts") still name it.
func _build_help_shortcuts_row(p: PopupMenu) -> void:
	_live(p, "Keyboard reference…", ID_HELP_SHORTCUTS)
	p.set_item_tooltip(p.item_count - 1, HELP_KEYBOARD_REFERENCE_TIP)

## `full=false` on the tablet omits Keyboard reference and About, which the ☰
## overflow promotes to its own top level (`TABLET_UI_SPEC.md` §2.1's plain
## "Shortcuts…" and "About Cartalith" rows -- this is Help's READ-ONLY
## `ID_HELP_SHORTCUTS`, not Preferences' editable `ID_PREF_SHORTCUTS`, which
## stays where it is; see `_preferences()`'s own note). `full=true` (the
## default, PC/phone's only call) is byte-for-byte the original function.
func _help(p: PopupMenu, full: bool = true) -> void:
	## §2.7 lists Documentation first. There is no in-app manual and the spec
	## names no URL, so inventing one would be the worst kind of gap-filling --
	## a row that opens something that may not exist. What *does* exist is the
	## repository the tooltip has always pointed at, and opening a real folder
	## is a real behaviour. Resolved once, at build time (the filesystem does
	## not move under a running app), and left disabled with the true reason
	## when it is not there -- which is every exported build, where `res://`
	## lives inside the `.pck` and the repository is not shipped beside it.
	var docs := _docs_dir()
	if docs == "":
		_todo(p, "Documentation",
			"There is no in-app manual. The documents live in the project folder, which an installed copy does not carry; this row works when Cartalith runs from the project folder.")
	else:
		_live(p, "Documentation", ID_HELP_DOCS)
		p.set_item_tooltip(p.item_count - 1,
			"Opens the project's documents in your file manager: %s. There is no in-app manual." % docs)
	## Was a `_todo` reading "No shortcut table yet." There is no table now
	## either, and that is the point: `ShortcutsDialog` walks these very menus
	## and reports what it finds, so the list cannot disagree with the app.
	if full:
		_build_help_shortcuts_row(p)
	_build_gesture_reference_row(p)
	_live(p, "Credits & academic principles", ID_HELP_CREDITS)
	## `PARITY_AUDIT.md` §5 item 6: the reference's ℹ️ `#genInfoBtn` --
	## dumps every generation parameter as plain text, a bug-report
	## affordance `diagnostic_report.gd` below reuses wholesale rather than
	## duplicating (see its own header comment).
	_live(p, "Generation info…", ID_HELP_GEN_INFO)
	## `LOD debug ▸` used to be built here. §2.5 puts the chunk-debug overlay
	## under `Preferences ▸ Tiles & LOD`, and that is where it is now -- see the
	## note at that call site for why the reason it was put in Help stopped
	## being true.
	## **Was a `_todo` reading "SS2.7 lists it and names no destination... no
	## issue tracker, support address or crash endpoint in this port to send
	## to."** True, and beside the point: `LARGE_ITEM_RULINGS.md`'s "Build"
	## ruling on this exact row replaces the reference's issue-tracker affordance
	## with a **local** diagnostic dump -- "No endpoint required" is the ruling's
	## own words. `diagnostic_report.gd` is that dump; see its header for what
	## it writes and why each of the five named readouts is or is not new.
	##
	## **The row opens a review panel first, and did not until 2026-09-06.** A
	## pre-filled report is a claim about what the app knows, so
	## `DiagnosticReviewDialog` lists every value and where it came from, offers
	## the two disclosure toggles and a copy-to-clipboard that needs no file
	## manager, and only then writes. The ellipsis is the shell's own signal
	## that a row asks before it acts. Deliberately NOT the round-3 canvas's
	## `OPEN TRACKER` button beside it: that opens a browser, which is the
	## endpoint the ruling says is not required, and an owner decision is newer
	## than any canvas.
	_live(p, "Save diagnostic report…", ID_HELP_REPORT)
	p.set_item_tooltip(p.item_count - 1,
		"Shows generation info, the project format version, GPU state, the last error this session saw and the end of the log, and writes the ones you keep to a text file. Nothing is sent anywhere and no tracker is opened: attach the file yourself.")
	if full:
		_live(p, "About", ID_HELP_ABOUT)
	p.id_pressed.connect(_on_help)

## §2.5's `Preferences ▸ Tiles & LOD ▸ Chunk debug overlay` -- the reference's
## own overlay, whose three toggles live on a `seg sm` segmented control
## (`lodDbgSeg`, reference line 1266) inside an "Atlas cache ▸ Chunk debug
## overlay" accordion.
##
## **Built under `Help ▸ LOD debug` and moved here 2026-08-30.** The reason it
## was in Help was that "this shell has no Atlas panel" -- it has one now, the
## `Atlas cache ▸` row directly above this call, so the reference's own
## accordion placement and §2.5's group are the same place again. Help keeps
## `Generation info…`, which is a dump rather than an overlay.
##
## The three rows keep the reference's own labels and order: Grid, Colors,
## Labels.
##
## Checkable rows rather than a segmented control: a `PopupMenu` has no
## segment, and a check mark is what "this overlay is on" looks like in a
## menu. They are independent toggles in the reference too -- three separate
## booleans, any combination legal -- so check items, not radio items.
func _build_lod_debug_submenu(p: PopupMenu) -> void:
	_lod_debug_popup = PopupMenu.new()
	_lod_debug_popup.name = "LodDebug"
	_lod_debug_popup.add_check_item("Grid", ID_LOD_DBG_GRID)
	_lod_debug_popup.add_check_item("Colors", ID_LOD_DBG_COLORS)
	_lod_debug_popup.add_check_item("Labels", ID_LOD_DBG_LABELS)
	## Reference: the overlay draws only under the tiled LOD view
	## (`drawLODChunkDebug` is called from `drawLODView`'s tail, and the
	## handler re-renders only `if(_lodOn)`). Said in the tooltip rather than
	## disabling the rows, because deep zoom is a camera state the user
	## reaches by scrolling, not a mode they switch on -- greying these out
	## would read as "not built".
	for i in 3:
		_lod_debug_popup.set_item_tooltip(i,
			"Chunk-debug overlay for the deep-zoom tile pyramid. Draws only while the tiled LOD view is up -- zoom in past the threshold to see it.")
	## §2.5's fourth element of this row: "`off · grid · colours` (#lodDbgSeg)
	## **+ tile borders**".
	##
	## **It is not a fourth chunk-debug toggle, and this file said it was.**
	## The reason that stood here until 2026-08-30 read "this would outline
	## each composited LOD TILE's own edge ... `_lod_sprite_rect()` already
	## returns exactly the rect one would need". That was inferred from the
	## spec's wording and is wrong on both halves. The reference settles it:
	##
	##   - The control is `#lodShowGrid`, labelled "Show tile borders on the
	##     map" (reference line 1281). Its handler sets `_showExportGrid`
	##     (line 13880) -- not one of `_lodGrid`/`_lodChunkCol`/`_lodLabels`.
	##   - Its draw is `drawExportTileGrid()` (line 9602): a dashed
	##     `refCols` x `refRows` split of the WHOLE map, where those two are
	##     the tile-export block's Cols/Rows fields (lines 1276-1277).
	##   - Its call site is `if(_showExportGrid && !_lodOn)` (line 8658) --
	##     it draws when the pyramid is DOWN, the opposite of the three
	##     toggles above, which draw only when it is up.
	##
	## So it is an export preview that happens to be filed under the same
	## accordion, and §2.5 lists it here because the reference PANEL groups
	## them, not because they are the same feature. It ships as a live row
	## against `ViewportHost.set_export_tile_grid()`, drawing the split
	## `DataManagerWindow` will actually export, and the mismatch is left in
	## this comment rather than corrected in the spec, which is the owner's
	## to change.
	_lod_debug_popup.add_separator()
	_lod_debug_popup.add_check_item("Show tile borders on the map", ID_LOD_TILE_BORDERS)
	_lod_debug_popup.set_item_tooltip(_lod_debug_popup.item_count - 1,
		"The export tile split (File ▸ Export ▸ Maps ▸ Tile grid), dashed over the map -- NOT the chunk overlay above. Draws while the deep-zoom pyramid is down, since the split is taken off the full-resolution grid.")
	_refresh_lod_debug_menu()
	_lod_debug_popup.id_pressed.connect(_on_lod_debug)
	_shell.style_popup(_lod_debug_popup)
	p.add_child(_lod_debug_popup)
	p.add_submenu_item("Chunk debug overlay", "LodDebug")

## Mirrors `ViewportHost`'s own three booleans onto the check marks. The
## viewport is the single source of truth -- this menu keeps no copy, which is
## the bug shape `PARITY_AUDIT.md` §23 F14 found in the three world-dialog
## getters (shell and engine each holding a copy, free to disagree after a
## load).
func _refresh_lod_debug_menu() -> void:
	if _lod_debug_popup == null or _host == null or _host.viewport == null:
		return
	_lod_debug_popup.set_item_checked(0, _host.viewport.lod_debug_enabled("grid"))
	_lod_debug_popup.set_item_checked(1, _host.viewport.lod_debug_enabled("colors"))
	_lod_debug_popup.set_item_checked(2, _host.viewport.lod_debug_enabled("labels"))
	## Index 4, past the separator the three toggles are followed by. Found by
	## id rather than by counting, so inserting a row above cannot silently
	## check the wrong one.
	var bi := _lod_debug_popup.get_item_index(ID_LOD_TILE_BORDERS)
	if bi >= 0 and _host.viewport.has_method("export_tile_grid_enabled"):
		_lod_debug_popup.set_item_checked(bi, _host.viewport.export_tile_grid_enabled())

## `#lodRefineBtn` -- bake just what is on screen.
##
## Every argument comes from `ViewportHost.visible_grid_rect()`, which is
## `_update_lod()`'s own camera math published; nothing here re-derives a
## rectangle the viewport would compute differently. The three refusals are
## distinct on purpose and each says which one it is, because "nothing
## happened" is the failure mode this repository keeps finding:
##
##   - no world, or the camera is off the map entirely -> the rect is not ok
##   - the pyramid is down (a fitted view) -> there is no level to refine to,
##     and baking level 0 would silently do something other than what the row
##     says
##   - no atlas directory -> `bake_visible` refuses, and its own message says so
## What a refine actually buys, and what it does not. Carried as a constant
## rather than an inline string because the row spent 2026-09-05 to 2026-09-21
## on the WORLD tool-options bar (`app.gd`), and a copied string would have
## been the second thing to keep in step with this one; kept as a constant now
## it is back on this submenu's own row (Ruling U) since nothing forces it
## back to an inline literal and the next move is not this file's to predict.
##
## **The read side is not wired, and this text does not say it is.** Until
## 2026-08-31 the row promised "panning back over this area reads from disk
## instead of synthesizing", which no draw path performs: `viewport_host.gd`'s
## `_build_lod_tile()` calls `_bridge.lod_synthesize_tile()` unconditionally
## with no atlas branch, and `atlas_tile_png()` -- the reader -- is wrapped in
## `engine_bridge.gd` (`func atlas_tile_png`, cited by name rather than by line:
## the number moved under a concurrent edit within one session of being written)
## and called by no shell file. See `_build_atlas_cache_menu()`'s own header for
## why the read cannot simply be switched on.
const REFINE_TOOLTIP := "Bakes the pyramid chunks the current view touches, at the level this zoom resolves to, into the atlas cache: already-baked chunks are skipped, the store persists across sessions, and Preferences > Tiles & LOD > Chunk debug overlay marks which chunks it covers. It does NOT speed up panning back -- the deep-zoom layer still synthesizes every tile it draws, because nothing reads the cache at draw time yet. Zoom in first: at a fitted view the pyramid is not up and there is nothing to refine."

## The reference's `#lodRefineBtn`. Live since 2026-08-30: the accessor that was
## owed -- `ViewportHost.visible_grid_rect()` -- returns the grid rectangle the
## camera is showing plus the pyramid level that rectangle resolves to, which is
## exactly `bake_visible`'s five arguments and nothing more. Measured on a
## 256x192 world at 6x zoom: 16 chunks baked in 0.26 s.
##
## **Public since 2026-09-05**, when the row moved off `Preferences ▸ Atlas
## cache` and onto the WORLD tool-options bar; the caller was
## `app.gd::_tool_options_generate()` for that stretch. **2026-09-21, Ruling U
## moved the row back to `Preferences ▸ Tiles & LOD ▸ Atlas cache`** (see
## `_build_atlas_cache_menu()` for the ruling), and the caller is that popup's
## own `id_pressed` handler again -- this function never moved either time,
## because everything it needs (`_bridge`, `_host.viewport`, the status
## vocabulary) is this file's. Left public rather than reprivatised: nothing
## depends on the visibility either way, and a second round trip is cheap
## insurance against a third move costing another rename.
func refine_current_view() -> void:
	if _host == null or _host.viewport == null:
		return
	if not _host.viewport.has_method("visible_grid_rect"):
		_host.set_status("hint", "refine is not available in this version of Cartalith", "text_dim")
		return
	var r: Dictionary = _host.viewport.visible_grid_rect()
	if not bool(r.get("ok", false)):
		_host.set_status("hint", "nothing to refine — no world is on screen", "text_dim")
		return
	if not bool(r.get("lod_active", false)):
		_host.set_status("hint", "nothing to refine at this zoom — the tile pyramid is not up; zoom in first", "text_dim")
		return
	var t0 := Time.get_ticks_msec()
	var res: Dictionary = _bridge.bake_visible(int(r.get("z", 0)),
		float(r["x0"]), float(r["y0"]), float(r["x1"]), float(r["y1"]))
	if not bool(res.get("ok", false)):
		_host.set_status("hint", "refine failed — %s" % String(res.get("error", "unknown")), "accent")
		return
	_host.set_status("hint", "refined LOD %d — %d chunk%s baked, %d already cached, %.1f s" % [
		int(r.get("z", 0)), int(res.get("baked", 0)),
		"" if int(res.get("baked", 0)) == 1 else "s",
		int(res.get("skipped", 0)), float(Time.get_ticks_msec() - t0) / 1000.0], "text_dim")

## The Refine row's handler (2026-10-12): `refine_current_view()` under the busy overlay, with the
## HTML's own label for this button (`#lodRefineBtn`'s `withBusy('refining tiles…', …)`). Only when
## the bake will actually run: the refusals (no world on screen, pyramid not up) are instant and say
## why on the status line, so flashing the card for three frames ahead of them would only hide that
## line. The gate reads the same `lod_active` key `refine_current_view()` itself refuses on, and
## that function re-checks everything, so the gate can only decide WHETHER the card shows.
## `refine_current_view()` stays synchronous for its other callers.
func _refine_current_view_busy() -> void:
	var r: Dictionary = {}
	if _host != null and _host.viewport != null and _host.viewport.has_method("visible_grid_rect"):
		r = _host.viewport.visible_grid_rect()
	if not bool(r.get("ok", false)) or not bool(r.get("lod_active", false)) or not _host.has_method("busy_run"):
		refine_current_view()
		return
	await _host.busy_run("refining tiles…", refine_current_view)

## Ruling AT's tooltip. States what the pass reads, where the result lives, what
## makes it stale and what scoring does then, because the status line below it
## is only a few words.
const REFINE_VIEWSHED_TOOLTIP := "Re-runs the landmark pass's visibility analysis at higher fidelity over the part of the map on screen -- a longer, finer horizon and a denser road sample -- and saves the result with the project. The next Run landmark pass reads it for that area only while it is fresh. Sculpting, regenerating, or changing settlements or roads marks it stale and the pass falls back to the coarse result; refine again to renew it. Zoom in first: a view over about four million cells is refused."

## The status line's text for one `landmark_refine_status()` state. Pure, so the
## probe can read every row without a popup. `st` is the status dictionary;
## `{}` (a pass is running, or an old build) reads as unknown, never as "never
## refined".
static func viewshed_status_text(st: Dictionary) -> String:
	if st.is_empty():
		return "Viewshed: unknown"
	match String(st.get("state", "")):
		"never":
			return "Viewshed: never refined"
		"fresh":
			return "Viewshed: fresh (%d km horizon, %d × %d cells)" % [
				int(round(float(st.get("radius_km", 0.0)))), int(st.get("w", 0)), int(st.get("h", 0))]
		"stale_terrain":
			return "Viewshed: stale -- terrain changed"
		"stale_observers":
			return "Viewshed: stale -- settlements or roads changed"
		"stale_both":
			return "Viewshed: stale -- terrain and settlements changed"
	return "Viewshed: unknown"

## Rewrites the viewshed status row (text and tooltip) from `landmark_refine_status()`:
## stale says scoring uses the coarse result, fresh names the covered rectangle. Silent when
## the atlas popup, row or bridge is missing.
func _refresh_viewshed_status() -> void:
	if _atlas_popup == null or _viewshed_status_idx < 0 or _bridge == null:
		return
	var st: Dictionary = _bridge.landmark_refine_status()
	_atlas_popup.set_item_text(_viewshed_status_idx, viewshed_status_text(st))
	var why := ""
	var state := String(st.get("state", ""))
	if state.begins_with("stale"):
		why = "Scoring is using the coarse result for this area. Refine again to renew it."
	elif state == "fresh":
		why = "Scoring reads this result for the area it covers (%d, %d) to (%d, %d)." % [
			int(st.get("x", 0)), int(st.get("y", 0)),
			int(st.get("x", 0)) + int(st.get("w", 0)), int(st.get("y", 0)) + int(st.get("h", 0))]
	_atlas_popup.set_item_tooltip(_viewshed_status_idx, why)

## `Atlas cache ▸ Refine viewshed for the current view` (Ruling AT). The
## camera's grid rectangle (`visible_grid_rect()`: floats clamped to the grid)
## is widened to whole cells and handed to the engine, which refuses -- with a
## reason -- a view it cannot do honestly (too large, no observers, no world).
## The status bar says what happened either way, including the refusal.
##
## A coroutine: the engine call is threaded and awaited, so the UI keeps
## drawing during a multi-second pass. A second press while one runs is
## refused by `generating` inside the bridge, with its own message.
func refine_viewshed_for_view() -> void:
	if _host == null or _host.viewport == null or _bridge == null:
		return
	if not _host.viewport.has_method("visible_grid_rect"):
		_host.set_status("hint", "refine is not available in this version of Cartalith", "text_dim")
		return
	var r: Dictionary = _host.viewport.visible_grid_rect()
	if not bool(r.get("ok", false)):
		_host.set_status("hint", "nothing to refine — no world is on screen", "text_dim")
		return
	var rect := view_cell_rect(r, _bridge.grid_size())
	if rect.size.x <= 0 or rect.size.y <= 0:
		_host.set_status("hint", "nothing to refine — the view holds no cells", "text_dim")
		return
	_host.set_status("hint", "refining viewshed for %d × %d cells…" % [rect.size.x, rect.size.y], "text_dim")
	var t0 := Time.get_ticks_msec()
	var res: Dictionary = await _bridge.landmark_refine_view(
		rect.position.x, rect.position.y, rect.size.x, rect.size.y)
	_refresh_viewshed_status()
	if not bool(res.get("ok", false)):
		_host.set_status("hint", "viewshed refine failed — %s" % String(res.get("error", "unknown")), "accent")
		return
	_host.set_status("hint", "viewshed refined — %d observers, %.1f s; the next landmark pass reads it" % [
		int(res.get("observers", 0)), float(Time.get_ticks_msec() - t0) / 1000.0], "text_dim")

## The whole-cell rectangle covering `visible_grid_rect()`'s float view: the
## lower corner floored and the upper ceiled so no on-screen cell is left out,
## then clamped to the `grid` (a `Vector2i`). Pure and static so the probe can
## pin it; an empty rectangle means the view held no cell.
static func view_cell_rect(r: Dictionary, grid: Vector2i) -> Rect2i:
	var x0 := clampi(int(floor(float(r.get("x0", 0.0)))), 0, grid.x)
	var y0 := clampi(int(floor(float(r.get("y0", 0.0)))), 0, grid.y)
	var x1 := clampi(int(ceil(float(r.get("x1", 0.0)))), 0, grid.x)
	var y1 := clampi(int(ceil(float(r.get("y1", 0.0)))), 0, grid.y)
	return Rect2i(x0, y0, maxi(x1 - x0, 0), maxi(y1 - y0, 0))

## Serves the LOD debug submenu: the tile-border row toggles the export tile grid; the other
## rows toggle one named debug overlay (grid / colors / labels). Redraws the ticks. Needs a
## viewport; an unknown id is ignored.
func _on_lod_debug(id: int) -> void:
	if _host == null or _host.viewport == null:
		return
	if id == ID_LOD_TILE_BORDERS:
		if not _host.viewport.has_method("set_export_tile_grid"):
			return
		_host.viewport.set_export_tile_grid(
			not _host.viewport.export_tile_grid_enabled())
		_refresh_lod_debug_menu()
		return
	var which := ""
	match id:
		ID_LOD_DBG_GRID: which = "grid"
		ID_LOD_DBG_COLORS: which = "colors"
		ID_LOD_DBG_LABELS: which = "labels"
		_: return
	_host.viewport.set_lod_debug(which, not _host.viewport.lod_debug_enabled(which))
	_refresh_lod_debug_menu()

## Where `Help ▸ Documentation` points, or `""` when nothing is there.
##
## `res://` is the Godot project directory, so the repository root is two
## levels up and `cartalith-native/` is one. The root is preferred because
## `CLAUDE.md` names its `README.md` as the reading entry point; presence of
## that file is also how this tells a source checkout from an exported build,
## rather than trusting `OS.has_feature("editor")` -- an exported build run
## from inside the repository has the documents too.
static func _docs_dir() -> String:
	var base := ProjectSettings.globalize_path("res://")
	for rel in ["../..", ".."]:
		var dir := base.path_join(rel).simplify_path()
		if FileAccess.file_exists(dir.path_join("README.md")):
			return dir
	return ""

## Dispatcher for Help's `id_pressed`: documentation folder, credits, shortcuts, generation
## info, the diagnostic-report review panel (not the write itself), and About. Also connected
## on the tablet ☰ overflow for Shortcuts and About.
func _on_help(id: int) -> void:
	match id:
		## `file://` rather than the bare path: `OS.shell_open` takes a URI on
		## every platform this ships to, and a bare Windows path with a drive
		## letter is not one.
		ID_HELP_DOCS: OS.shell_open("file://" + _docs_dir())
		ID_HELP_CREDITS: _host.open_credits()
		ID_HELP_SHORTCUTS: _host.open_shortcuts()
		ID_HELP_GEN_INFO: _host.open_gen_info()
		## The panel, not the write. `DiagnosticReport.write()` is still the
		## thing that produces the file and is still callable on its own --
		## `DiagnosticReviewDialog` calls it once the user has seen the rows.
		ID_HELP_REPORT: DiagnosticReviewDialog.open(_host, _bridge)
		ID_HELP_ABOUT: _host.open_about()
		## Deferred: `PhoneMenu._activate()` closes MENU once this returns; the screen opens after it.
		ID_HELP_GESTURES: _shell.call_deferred("phone_open_menu_screen", "gestures")

# -- Tablet only: the ☰ overflow and the World menu ---------------------------
#
# `TABLET_UI_SPEC.md` §2.1: the canvas draws exactly three menus,
# `['File','World','Data']`, preceded by an overflow ☰ square. Built here
# 2026-09-12 per `LARGE_ITEM_RULINGS.md` DS-03 ("keep everything, reflow
# only") -- every PC/phone row is still reachable, most one level deeper than
# the canvas draws it:
#
#   - File and Data are the shipped menus, unchanged (`_file`, `_data`).
#   - World is new, built only from canvas rows with a real action today
#     (below). "Run from stale" is not a separate command -- the RUN button
#     just relabels itself, so there is nothing to bind -- and "Plate
#     settings…" has no single target (live WORLD-dock parameters, not one
#     dialog), so both are omitted rather than fabricated.
#   - ☰ holds the canvas's remaining overflow rows, moved (not copied) from
#     Edit/Assets/Preferences/Help, then Edit/Assets/Preferences/Window/Help's
#     own remaining rows as submenus named for their shipped menu. Two canvas
#     overflow rows -- Stylus pressure, Palm rejection -- had no counterpart
#     in this shell when this menu was written (2026-09) and were omitted rather than
#     fabricated, the same treatment World gives Plate settings. They have one now:
#     `_build_stylus_submenu` (Preferences > Stylus, Ruling EE) holds the pressure curve and the palm rule.
#
# **No manual `command_index.gd` / `shortcuts_dialog.gd` update is needed for
# any of this.** Both already walk the live menu bar recursively
# (`_walk_popup` recursing into `get_item_submenu()`), so a row nested one or
# two levels deeper under ☰ is still found -- proven, not assumed, by
# `_menutab_probe.gd`'s own title/accelerator dump before and after this
# change (see this batch's report). `MISTAKES.md`'s "Move a command off the
# menu bar" warns about a row that stops being ANY menu row (a rail node, a
# bar button); nothing here does that -- every relocated row is still a real
# `PopupMenu` item.

## Adds `title` as a submenu of `parent`, built by calling `builder(new_popup)`
## -- used only to nest each shipped menu's remaining rows one level deeper
## under ☰ without duplicating their construction. `builder` is typically
## `_edit.bind(false)` etc.: the same function PC/phone calls, with `full`
## forced off so the rows ☰ already promoted are not built twice.
func _add_submenu(parent: PopupMenu, title: String, builder: Callable) -> PopupMenu:
	var sub := PopupMenu.new()
	sub.name = title + "Overflow"
	_shell.style_popup(sub)
	parent.add_child(sub)
	parent.add_submenu_item(title, sub.name)
	builder.call(sub)
	return sub

## Builds the tablet's ☰ overflow: Undo/Redo/Undo history, Asset library, Landmark types,
## Toggle theme, Units, Shortcuts, About, then the shipped Edit / Assets / Preferences /
## Window / Help menus nested as submenus (`full=false`, so rows already promoted are not
## built twice). Four dispatchers share the popup's `id_pressed`; each ignores ids it did not
## add. PC and phone never call this.
func _overflow(p: PopupMenu) -> void:
	_build_undo_redo(p)
	p.add_separator()
	_build_asset_library_row(p)
	_build_landmark_types_row(p)
	p.add_separator()
	## Canvas: `sep();head('VIEW');it('Toggle theme','theme',{sc:''});
	## it('Units — '+...)` (`Cartalith Tablet.dc.html:1008`). Toggle theme is a
	## flat action, not the submenu Preferences draws -- see `_on_toggle_theme()`
	## for what it does and `_build_theme_submenu()`'s own header for where the
	## full three-way choice still lives on tablet (☰ ▸ Preferences ▸ Theme,
	## built below via `include_theme`).
	## IA-7 (Ruling IK, proposal 4.1): Fit world at ☰'s top level, the keyboard-less door to Window ▸ MAP VIEW's row
	## (`_window()` leaves it out on this bar). The press goes to `_on_map_view`, connected below.
	_build_fit_world_row(p)
	_live(p, "Toggle theme", ID_TABLET_TOGGLE_THEME)
	_build_units_submenu(p, true)
	p.add_separator()
	_build_help_shortcuts_row(p)
	_live(p, "About", ID_HELP_ABOUT)
	## Four dispatchers on one popup: each `match`es only the ids its own
	## builder just added and is silent on everything else, so connecting all
	## four is a fan-out, not a conflict (`_on_edit` for Undo/Redo/Undo
	## history, `_on_assets` for Asset library and Landmark types…, `_on_help` for
	## Shortcuts/About, `_on_view` for Toggle theme). `_build_theme_submenu()`/`_build_units_submenu()` wire their own
	## child popups' `id_pressed` internally and need nothing added here.
	p.id_pressed.connect(_on_edit)
	p.id_pressed.connect(_on_assets)
	p.id_pressed.connect(_on_help)
	p.id_pressed.connect(_on_view)
	p.id_pressed.connect(_on_map_view)
	p.add_separator()
	_add_submenu(p, "Edit", _edit.bind(false))
	_add_submenu(p, "Assets", _assets.bind(false))
	## `include_theme=true`: Theme's Dark/Light/Follow-system submenu is built
	## a second time here, nested under ☰ ▸ Preferences ▸ Theme -- see
	## `_build_theme_submenu()`'s own header for why the VIEW-section flat
	## toggle above does not replace it. Units is NOT re-requested (`full`
	## stays false): it already has its own top-level ☰ row, unchanged, and
	## `_preferences()`'s own header explains `full`/`include_theme` do not
	## overlap for it.
	_add_submenu(p, "Preferences", _preferences.bind(false, true))
	_add_submenu(p, "Window", _window)
	_add_submenu(p, "Help", _help.bind(false))

## `☰ ▸ View ▸ Toggle theme` (`ID_TABLET_TOGGLE_THEME`). Canvas: `if(a==='theme')
## this.setState({light:!s.light,...})` -- a bare binary flip, because the mock
## has no "Follow system" concept at all (`s.light` is the mock's whole theme
## state, `Cartalith Tablet.dc.html:915`). This port's real third mode needs a
## decision the mock does not have to make: **toggling while the preference is
## Follow system flips the CURRENTLY DRAWN palette to its explicit opposite**,
## the same as toggling from an explicit Dark or Light -- it reads
## `DccTheme.is_dark()` (what is actually on screen right now), not
## `_theme_mode` (which choice produced it), so the row always does what its
## name says: flips what you see. That necessarily leaves Follow system,
## landing on an explicit Dark or Light instead -- there is no third state a
## two-state flip could land on. A user who wants Follow system back (or wants
## to pick Dark/Light without leaving it, e.g. to check the OS is still
## respected) still has ☰ ▸ Preferences ▸ Theme's full three-way submenu.
func _on_toggle_theme() -> void:
	_on_theme_choice(ID_PREF_THEME_LIGHT if DccTheme.is_dark() else ID_PREF_THEME_DARK)

## Dispatcher for the tablet overflow's View row: only `ID_TABLET_TOGGLE_THEME` is handled,
## via `_on_toggle_theme`. Every other id is ignored (the other dispatchers own them).
func _on_view(id: int) -> void:
	if id == ID_TABLET_TOGGLE_THEME:
		_on_toggle_theme()

## Builds the tablet's World menu from its canvas: Generate world (Ctrl+R; "Run pipeline" until Ruling DX PQ11), Reset generation
## parameters, the Generation pipeline / Sculpt mode radios (ticked from the shell's active
## WORLD mode on popup) and Seed & size. `id_pressed` goes to `_on_edit` and `_on_world`,
## each ignoring ids it does not own. PC and phone have no such menu.
func _world(p: PopupMenu) -> void:
	## `world_workspace.gd::_regenerate_live()` -- the guarded path the WORLD
	## dock's own Generate button already uses (`_on_generate_pressed()`),
	## not `app.gd::_run_pipeline()`, which skips the discard prompt, that the
	## tool-options RUN button calls. Guarded is the safer of the two real
	## candidates: it asks first when the world holds hand-authored work a
	## regenerate would discard (`_authored_inventory()`), which is the
	## disclosure Owner ruling 9 asks every regenerate to carry.
	## Canvas: `sc:'⌘R'` -- this project's `⌘` = `KEY_MASK_CTRL`, the same
	## convention `_live(p, "Save project", ID_SAVE, KEY_MASK_CTRL | KEY_S)`
	## already uses for File's `⌘S`. Missing entirely before 2026-09-13;
	## `Ctrl+R` was free (grepped `KEY_R` across `shell/*.gd`, no hits) so
	## this is a new binding, not a fix to an existing double one.
	## IA-7 (Ruling IK, proposal 4.1): File's WORLD band, built by the same function as File's, then the two mode
	## rows and Seed & size….
	_build_world_band(p)
	p.add_separator()
	## Canvas: "Generation pipeline / Sculpt (radio)". `select_domain_mode()`
	## is `dcc_shell.gd`'s, real since 2026-08-31 (the retired phone column's `_pg_set_mode()`
	## called it the same way) -- WORLD's own mode ids are
	## "a" (pipeline) and "b" (sculpt), not the words (`world_workspace.gd`'s
	## retired `_pg_set_mode()` said: "RAIL_NODES' own mode ids for WORLD are
	## a and b, not the words").
	p.add_radio_check_item("Generation pipeline", ID_WORLD_MODE_PIPELINE)
	var mode_pipe_idx := p.item_count - 1
	p.add_radio_check_item("Sculpt", ID_WORLD_MODE_SCULPT)
	var mode_sculpt_idx := p.item_count - 1
	_session_gate_row(p, mode_pipe_idx)
	_session_gate_row(p, mode_sculpt_idx)
	p.add_separator()
	## Canvas: "Seed & size…" -> `new_world_dialog.gd::request()`. Opening the
	## dialog is `_host.open_new_world()` -- the same call File ▸ New world…
	## makes (`ID_NEW_WORLD` below); `request()` itself only reads the
	## dialog's fields back, at Generate time, so it is not what "opens" this
	## row. Two labels reaching the same dialog is an established shape here,
	## not a new one -- `Storage locations…` already does this from both File
	## and Preferences.
	_live(p, "Seed & size…", ID_WORLD_SEED_SIZE)
	_session_gate_row(p, p.item_count - 1)
	p.set_item_tooltip(p.item_count - 1,
		"Opens New world -- seed, extent, resolution and archetype. The same dialog New world… opens; Generate reads its fields when it runs.")
	p.about_to_popup.connect(func():
		var m := _shell.active_mode("world")
		p.set_item_checked(mode_pipe_idx, m != "b")
		p.set_item_checked(mode_sculpt_idx, m == "b"))
	## `_on_file`, not `_on_edit`, for the band's 10, 18 and 600 (both answer 600: connecting both would reset twice).
	## `_build_generate_world_row` already connected `_on_world` (710, the modes, Seed & size…); connecting the same
	## callable twice is an error in Godot.
	p.id_pressed.connect(_on_file)

## Dispatcher for the tablet World menu and File ▸ Generate world: Generate world calls the world workspace's guarded
## `_regenerate_live()` (asks before discarding authored work); the mode rows select the
## WORLD domain's mode a or b; Seed and size opens New world. Calls are `has_method`-guarded.
func _on_world(id: int) -> void:
	match id:
		ID_WORLD_RUN_PIPELINE:
			var ws: WorldWorkspace = _host._world_workspace() if _host.has_method("_world_workspace") else null
			if ws != null:
				ws._regenerate_live()
		ID_WORLD_MODE_PIPELINE:
			_shell.select_domain_mode("world", "a")
		ID_WORLD_MODE_SCULPT:
			_shell.select_domain_mode("world", "b")
		ID_WORLD_SEED_SIZE:
			if _host.has_method("open_new_world"):
				_host.open_new_world()
