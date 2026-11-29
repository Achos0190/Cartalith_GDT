# Menu reorganisation proposal: global function and selection (Ruling IA)

> **Scope (owner, 2026-11-29):** only how tools, menus and context menus are grouped and where each function lives. The mockup in `design/menu-reorg-2026-11-29/` illustrates the grouping; its graphics, styling and layout are **not** to be integrated. The shell keeps its existing look.

**What this is.** Queue item 5a of `OUTSTANDING_WORK.md`, Ruling IA (owner, 2026-11-28): *"move and order how the tools
and context menu's work based on global function and selected menu item"*, designed from the verified function index
`MENU_FUNCTION_AUDIT.md` (Opus pass, `df6e1e79`). It is a **proposal with a mockup and owner questions; nothing in it is
built**, and it changes no product code. Status lives in `cartalith-native/docs/STATUS.md`. The mockup is
`design/menu-reorg-2026-11-29/index.html` (desktop, tablet and phone side by side, menus open on click, a selection
switcher for the context card per object kind; colours are `shell/dcc_theme.gd`'s `DARK` and `LIGHT` tables).

**Read at.** `origin/main` `df6e1e79`, from a separate worktree. Every premise below that is not an audit finding was
re-opened at its symbol in this pass and is named where it is used. Audit ids (D-, P-, X-, T-, G-) are the audit's.

**Rulings this must not break** (each re-read in this pass):

| Ruling | What it fixes for this design |
|---|---|
| `UI_SHELL_DESIGN.md` (owner-supplied) | *"The top bar is about the program, the map is about the world."* No View menu: view state lives in Window (also `menus.gd` 3D-1 header, "Why Window and not `View ▸ 3D`"). Program settings (GPU, render quality, lighting defaults, tiled LOD, atlas cache) live under Preferences. A menu row that opens a window is a shortcut into it, never a second implementation |
| DT Q2 | The phone's MENU repeats the eight desktop menus row for row, in order, under the same names; *"Leave the pc menu as is"*: the eight menu **names and order** stay |
| DX PQ10, PQ11, PQ13 | Context card and Cartwheel rows are desktop and tablet only; one label "Generate world"; the phone's Window ▸ Context panel rows open what the phone has |
| DY PQ1, PQ6 | the modular Context panel (modules not on the phone); World renamed Records; Generate world in File after New world…; short tablet bar File · World · Records · Story, one row per command per bar |
| EG, EM | phone versus tablet is decided by the shortest side in dp (900 dp line); the tablet's wide or short bar by 1 180 dp of width |
| `MAP_CONTEXT_SCOPE.md` §4.1, §5.2, F5 | the card's fixed section order; ring positions are meaning, at most one sub-ring, arming from the ring is arming; re-slotting a built-in diagonal stays later (F5, partly lifted by DH Q3 for the ring dock and shared sub-rings only) |
| `CUSTOM_QUICK_BAR_SCOPE.md` §3.3, §3.4 | a pin is `menu:<action_id>`, `extra:<slug>` or `tool:<id>`, stored per device; an unknown key renders greyed, never invents a command |
| FC, IF | unaffected (pin visibility; auto-placed names editable through the Label tool); IF's label rows appear on the card for names |

## 1. The organising principle

Two axes, one registry.

**Axis A, global function: "what can the program do, wherever I am".** Its surfaces are the **eight menus**, the
**command search** (`Edit ▸ Search…`) and the **quick bar**. A command on this axis does not need anything selected,
or acts on "the current selection" generically (Delete, Copy). Each such command has **exactly one menu path**, its
global home, chosen by the job the menu names:

| Menu | Its one job |
|---|---|
| File | the world and the project as files: make, generate, open, save, close, import, export |
| Edit | history, clipboard, the selection as a thing (select, step back and forward, bookmark), finding and summoning (Search…, the card, the cartwheel) |
| Assets | the asset library and its packs |
| Records | the world's records and their rules: factions, places, notes, tables, names, settlement types, generation rules, town layouts, sources |
| Story | time, journeys, conflicts, notes and questions about the selection (the Story bands as built) |
| Preferences | stored choices of the program, each with its own "do it now" verb beside it where one exists |
| Window | what is on screen: the map view, the regions, the Context panel, workspaces, layouts |
| Help | reference and reports |

**Axis B, selection-scoped: "what does the thing I have chosen offer".** Three levels of choice, each with its own
surfaces, nearest first:

| Chosen | Surfaces | Content |
|---|---|---|
| a **domain** (WORLD, CIVIL, CARTO) | rail and left dock (phone: domain tab, fan, sheet); tool palette; the ring's four diagonals | the domain's tools and its workspace commands |
| an **armed tool** | options bar (phone: tool strip and its chips); the card's Draft and Tool sections; the tool fan | the tool's parameters and its draft verbs (commit, discard, undo point) |
| an **object** (or a bare point) | context card (phone: peek card); Context panel / selection sheet; element chips | the verbs on that object, in the card's fixed section order |

**The registry that joins them.** Today six hand-built lists agree only because they call the same functions (audit §5
item 1). The cheapest join that the code already has a pattern for: each workspace gains a `command_rows()` beside its
`context_actions()` and `ring_slots()`, and `CommandIndex.build` reads it the way it reads tools. The dock button and the
index row then call the **same callable**, and the assistant's catalogue (built from the index, audit §2.15) sees them.
No new class, no menu rows for them: a workspace command keeps its dock home and gains an index row.

**Six rules** (the checklist each milestone is verified against):

1. **One home per command per axis.** Other appearances are *presentations* (a card row, a ring slot, a key, a quick-bar
   pin, an index row, a phone mirror), each calling the home's callable. A second *home* needs a stated reason (section 5).
2. **Menus carry no tool-arming rows.** The palette is the tool home; the index already lists all fourteen tools (P-10).
3. **Every action the user can press is in the command index** (G-7): menu rows, tools, workspace commands, and the
   single-door window openers. Selection-scoped rows are searchable only while their subject exists.
4. **A selection surface shows only verbs about its subject**, in the card's order (Header, Draft, Tool, Object, Place
   here, Go / measure, Info). The card and the Context-panel header draw from the same `context_actions` list per kind.
5. **The phone mirrors, with a written exception list** (section 4.3). No live-looking row that does nothing (X-16, X-9).
6. **One name per function** on every surface; old names survive only as index aliases (P-12, D-4, D-10, P-6).

*UX source:* the `ui-ux-pro-max` search returned no verified match for menu hierarchy or context-menu discoverability
(two queries, one retry); the touch rules used are its built-in priority table (44 px targets, no hover-only, five or
fewer bottom tabs) and the project's own 44 dp floor (`DccTheme.PHONE_TAP_MIN`).

## 2. The eight desktop menus, proposed

Names and order unchanged (DT Q2). Bands are separator labels as `menus.gd` draws them today (`add_separator("…")`).
**Bold** = changed from today; the reason is the finding in brackets.

**File**
- WORLD **(new band)**: New world… `Ctrl+N` · Generate world `Ctrl+R` · **Reset generation parameters** (from Edit, P-5) ·
  **Reset one stage ▸** (from Edit, P-5) · New world from selection…
- PROJECT: Open project… `Ctrl+O` · Recent worlds ▸ · Save project `Ctrl+S` · Save as… `Ctrl+Shift+S` · Autosave ✓ ·
  Autosave interval ▸ · Revert to last save · Close project `Ctrl+W` · Show project on disk · Share project…
- FILES IN AND OUT **(new band)**: **Import ▸** (from Records: Heightmaps, GIS / GeoJSON, World Data (.ctl), Assets,
  Maps (tiles) gap row; Q2) · Export ▸ (as today; its two unbuilt rows are Q5)
- **STORAGE LOCATIONS band removed**: `Change locations…` was the same dialog as `Preferences ▸ Storage locations…`
  (D-3, both call `app.open_storage_locations`), and the four readouts repeat what that dialog already lists ("four rows",
  `app.gd::open_storage_locations`'s own comment). Q3.

The WORLD band is exactly the short tablet bar's World menu minus its two mode rows, so the two forms group the same
rows the same way (section 4.1). File goes from 21 rows to 17 (the four readouts, Change locations… and the two signposts leave; Reset generation
parameters, Reset one stage ▸ and Import ▸ arrive; counted from `menus.gd::_file`), which shortens the popup X-19
shifts over its own button. X-19 still needs its own placement fix (IA-3's bar).

**Edit**
- HISTORY: Undo `Ctrl+Z` · Redo `Ctrl+Shift+Z` (Ctrl+Y kept) · Undo history…
- CLIPBOARD: Cut · Copy · Paste · Delete
- SELECTION: Select all `Ctrl+A` · Deselect `Ctrl+D` · Previous / Next selection `Alt+← →` · Previous / Next context
  window `Ctrl+[ ]` (desktop only) · **Bookmark the selection `Ctrl+B`** (new presentation of `app.toggle_bookmark`, G-13) ·
  **Bookmarks ▸** (the bookmark list, dynamic, not pinnable; G-13)
- FIND: **Search…** `Ctrl+F` (renamed from Find on map…; "Find on map" stays an index alias; P-6) · Context card
  `Shift+F10` · Cartwheel at the pointer `Q`

**Assets** as today, except: **Marker style ▸ removed** (the CARTO ▸ Style control holds the same stored value, D-20,
P-2; it gains an index row so search still finds it). Landmark types… stays (Ruling EH item 2, D-23).

**Records**
- RECORDS: ⧉ Data manager · Factions… `Ctrl+Shift+F` · Places… · Markdown vault… `Ctrl+Shift+V` · Browse & edit a note… ·
  Places without notes… · World data tables… · Name styles…
- RULES **(new band)**: **Settlement types…** (today one door, the CIVIL ▸ Factions dock, P-4) · **Generation rules…**
  (today one door, the place editor's link, P-3)
- TOWN LAYOUTS **(the TECHNICAL band, renamed; P-9 kept here, since a frozen layout is a world record saved in the
  project)**: Check frozen towns… · Re-lay all frozen towns…
- SOURCES & VALIDATION: Definitions (its five gap rows are Q5)
- **Import ▸ moved to File** (Q2); an index alias "Records ▸ Import" points there.

**Story** as today (TIME · JOURNEYS · CONFLICTS & CAMPAIGNS · NOTES), except: the Journey planner row **shows Shift+J as
its accelerator** (D-5, G-3: the key moves from `shortcuts_dialog.gd::UNLISTED` to the row, so it can be rebound);
**Draw a conflict removed** (P-10; the palette cell, the Conflicts window's own button and a new card row keep it; Q6).

**Preferences** keeps its five bands (PERFORMANCE · GRAPHICS · TILES & LOD · MEMORY · APPLICATION) and every setting.
P-1's verbs are judged one by one against `UI_SHELL_DESIGN.md`'s rule that GPU, tiled LOD and the atlas cache are
program settings: a verb that applies **its own setting now** stays beside it, as that setting's "do it now" row (Try
the GPU again, Rescan devices, Refine detail and viewshed (Ruling U), Enter / Leave deep detail now, Clear atlas cache
now, Clear undo history now, Stylus tester, Reset to default settings). Changed:
- **Lighting rig defaults for new worlds**, **Relief exaggeration for new worlds** (renamed; D-21: they are not the live
  look, which is CARTO ▸ Relief & light).
- **Clear caches (all worlds)…** (renamed; D-27's four "clear" rows each carry their scope in the label).
- **Storage locations…** is the dialog's one menu home (D-3, Q3).
- **Brush edge sliders** built on the tablet only (X-9; `edge_sliders.gd` header says never on the phone).
- Anti-aliasing · anisotropy and 3D viewport defaults (X-2), and the three disabled GPU radios (X-3): Q5.
- Atlas cache ▸ Export atlas… / Import atlas…: files, but of a program cache; kept (Q2 asks whether they join File).

**Window**
- MAP VIEW **(new band, first; G-1, P-7)**: **Fit world `Ctrl+0`** (`ViewportHost.reset_view`) · **Zoom in `Ctrl+=`** ·
  **Zoom out `Ctrl+-`** (`ViewportHost.zoom_step`, the navpad's own calls) · **Layers…** (opens the Layers popover,
  `viewport_host.layers_button_pressed`) · 3D view ✓ · 3D capability ▸ · Diagnostics overlay ✓ `Shift+D`.
  The three keys are free: no `KEY_0`, `KEY_EQUAL` or `KEY_MINUS` in `menus.gd` or `app.gd` (grep, this pass), and the
  audit's G-1 run found none of them doing anything. The index's "Zoom to fit" pointer (X-11) becomes this real row.
- REGIONS: Left dock ✓ · **Show Context panel ✓** (renamed; D-10: today it has the submenu's exact title,
  `menus.gd::CONTEXT_PANEL_LABEL`) · **Timeline strip ✓** (renamed; D-4) · Status bar ✓ · Domain rail ✓
- Context panel ▸ (Inspect `Ctrl+1` · Note `Ctrl+2` · Ask `Ctrl+3` · Pin · Follow · MODULES · Reset panel)
- WORKSPACE: Workspace ▸ · Session mode ✓ `Ctrl+Shift+M` · Open windows ▸ · Layouts ▸ · Reset layout

**Help** unchanged (Documentation's disabled state stays, by design: X-10).

## 3. The selection axis

### 3.1 Tool palette, ring and fan per domain

The palette stays the tool home: the four global cells first (Inspect V, Measure M, Region R, Pan), a divider, then the
domain's cells. **The ring keeps all 32 positions** (`MAP_CONTEXT_SCOPE.md` §5.2 rule 1). G-8's three tools without a
slot get homes without moving a slot:

| Domain | N | E | S | W | NW | NE | SE | SW |
|---|---|---|---|---|---|---|---|---|
| all | Inspect | Measure ▸ (6) | Undo | Region | | | | |
| WORLD | | | | | Uplift ▸ | Carve ▸ | Freehand ▸ | Paint ▸ |
| CIVIL | | | | | Settle ▸ | Territory ▸ Add · Subtract · **Lasso** | Way ▸ | Route |
| CARTO | | | | | Label | Icon ▸ | View ▸ | Style ▸ |

- **Territory lasso** joins the Territory sub-ring (it is already a sub-ring, so no slot changes cost; G-8).
- **Conflict** and **Pins** get a tool key and a card row instead of a slot (Q7 offers converting SW Route and NW Label
  into sub-rings instead). Keys proposed: `P` for Pins and `C` for Conflict, both to be checked free at IA-5 against
  `DccWidgets.GLOBAL_TOOL_ENTRIES` and every workspace's `tools_block` (today's letters V M R B S T ⇧T W ⇧R I L).
- The phone's tool fan reads the same slots (`tool_fan.gd`, `ContextBroker.ring_collect`), so it changes with them.
- The **Measure and lasso "undo point"** gets a chip on the options bar and the tool strip (G-2: Backspace is the only
  door today, `app.gd::register_tool_backspace_handler`'s two callers).

### 3.2 The context card per object kind

Sections in the fixed order (`MAP_CONTEXT_SCOPE.md` §4.1). Ids are today's `context_actions` ids; **NEW** rows are
second presentations of a callable that already ships (named), except where marked **P** (needs a new pick). The Info
section always ends with Note… (`note.open`), Ask about this (`ask.about`, for the `ContextBroker.ASK_KINDS`) and the new
**Bookmark** row (`app.toggle_bookmark`, G-13) for every kind the vault binds (`ContextNote.BINDABLE`).

| Kind | Object | Place here | Go / measure | Info |
|---|---|---|---|---|
| **Settlement** | Rename (`el.settlement_rename`) · Edit… (`civ.edit`) · Open in city viewer… · Open faction… · Move viewer to · **Make this sphere a faction** (from the right dock, `right_dock.gd::_settlement_sphere_rows`) · **Select culture** (moved from Info, P-8) · Delete (danger, last) | -- | Centre · Measure from · Plan journey from / to · Cross-section from | Copy coordinate ▸ · Info here · Note · Ask · **Bookmark** |
| **Road / way** | Inspect way (`civ.way_inspect`) · Delete way | Start way here | Centre · Measure from | Copy coordinate ▸ |
| **Route** | Open in Journey planner · Rename… · Delete | -- | Journey from / to | Copy coordinate ▸ |
| **River** | Inspect · Trace · Catchment · Clear highlight (`world.river_*`) | -- | Centre · Cross-section from | Copy coordinate ▸ |
| **Label** | Rename · Move · Edit style (`el.label_*`, `carto.label_edit`) · Delete | -- | Centre | Note · **Bookmark** |
| **Icon** | Move · **Show settlement** · **Show landmark** (from the right dock, `right_dock.gd::_build_icon`) · Delete | -- | Centre | Note · **Bookmark** |
| **Pin** | Rename · Kind ▸ · Move · Delete (`el.poi_*`) | -- | Centre · Measure from | Note · **Bookmark** |
| **Landmark** | Inspect · Why here? · Rename · Kind ▸ (`civ.landmark_*`, `el.landmark_*`) | -- | Centre | Note · Ask · **Bookmark** |
| **Faction** (a claimed cell) | Open <faction>… (`civ.faction_open`) · Claim for <faction> · **Political history** (`app.open_context_tab("inspect","history")`) | Drop settlement here | Centre · Measure from | Note · Ask · **Bookmark** |
| **Province** **P** | **Select province** · **Conflicts here** · Open its faction… | Add event here | Centre | Copy coordinate ▸ |
| **Conflict** (selected) | Ongoing ✓ · **Delete conflict** (`bridge.conflict_delete`, today one door, G-14) | -- | Centre | Note |
| **Region** (a marquee exists) | **Export this region…** (the Region context's button, renamed from "Send to Data ▸ Export", T-7) · **New world from selection…** · **Clear region** | -- | Measure from | Copy coordinate ▸ |
| **Nothing** (bare cell) | -- | WORLD: Sculpt here · CIVIL: Drop settlement, Start way, Start route, Add event, **Start conflict here** (Q6) · CARTO: Add label here…, Stamp armed icon here, View field ▸, Style preset ▸ | Centre · Measure from · Cross-section from · Start export region here | Copy coordinate ▸ · Info here · Pin sample |
| **Armed tool with a draft** | Draft section first: Commit · Discard · Undo point (counts in the label) | | | |

The province row is **P**: provinces exist (`EngineBridge.provinces()`, `province_cell_counts()`, the province grid
those count) but no per-cell province answer reaches the shell's pick today (`sample_cell`'s province key was not found
in this pass); IA-5 measures the pick before the row ships, and drops it if the engine has none (rule: only
engine-backed rows ship, `MAP_CONTEXT_SCOPE.md` §4.2).

### 3.3 The Context panel and the selection sheet

- **Header:** ◀ ▶ · **☆ Bookmark** (new, every form; G-13) · Pin and Follow (desktop and tablet; **absent on the phone**,
  X-16) · Ask.
- **CARTO with nothing selected** stops repeating the CARTO dock's ramp stops and layer list (P-11, D-11); it shows the
  "Here" reading of the last point instead. The dead **Compare** button (X-6) goes with it. Q8.
- **The phone raises the sheet at peek for a Measure or Region reading** on the reading's second point (G-15:
  `right_dock.gd::show_measure` and `show_region` do not call `_show_on_phone()`, which the selection builders do), so
  the reading and its four actions are one tap away, not four. Q9.

## 4. Tablet and phone forms

### 4.1 Tablet

- **Wide bar (1 180 dp or more):** the eight menus of section 2, as the desktop.
- **Short bar:** ☰ · File · World · Records · Story (DY PQ6). **World = File's WORLD band** plus Generation pipeline /
  Sculpt and Seed & size… (the same rows, built by one function: today's `menus.gd::_world` builds them for the short bar
  and `_build_reset_generation` for Edit). File leaves its WORLD band out on that bar (one row per command per bar). The
  ☰ top level keeps its built set (Undo, Redo, Undo history, Asset library, Landmark types, Marker style **dropped with
  P-2**, Toggle theme, Units, Keyboard reference, About) and gains **Fit world** (the navpad already has it; a ☰ row is
  the keyboard-less door).
- Edge sliders, navpad, element chips, touch-hold card and ring: as built.

### 4.2 Phone

- **MENU sheet:** the eight menus row for row (DT Q2), then **Quick (always shown; G-16)** and Status. With nothing
  pinned, Quick shows one line, *"Nothing pinned yet. Customise… adds commands; a long-press on a MENU row pins it"*, and
  the Customise… row (today `phone_menu.gd::_fill_quick` returns when `QuickBarPhone.entries` is empty). The long-press
  clause is true only if IA-7 builds it; otherwise the line ends at "adds commands" (Q10).
- **Quick drawer:** its grip stays hidden until a pin exists (Q10 asks whether to show an empty grip).
- **Tool fan and tool strip:** as section 3.1; the strip gains the undo-point chip (G-2).
- **Peek card:** the section 3.2 rows minus sub-lists and steppers (as built), plus **Bookmark** (G-13).
- **Selection sheet:** header with ◀ ▶ ☆, no Pin or Follow (X-16); raised at peek for readings (G-15).

### 4.3 The phone's written exceptions to "row for row"

| Row | Phone | Reason |
|---|---|---|
| Edit ▸ Context card, Cartwheel at the pointer | absent | Ruling DX PQ10 (as built) |
| Edit ▸ Previous / Next context window | absent | no trail on touch, `ContextWindow.applies()` (as built) |
| Window ▸ Context panel ▸ modules, Reset panel | absent | Ruling DY (as built) |
| **Window ▸ Context panel ▸ Pin, Follow** | **absent (new)** | X-16: `pin_context_panel` answers false on the phone; DX PQ13's "every row a meaning there" |
| **Preferences ▸ Brush edge sliders** | **absent (new)** | X-9 |
| Preferences ▸ Open panels in their own window | absent | `PopoutHost.unsupported_reason` (as built) |
| Help ▸ Gesture reference… | phone only | as built |

## 5. What stays deliberately double, and why

Kept, each a presentation of one callable: Generate world (D-1: File, dock, short-bar World, phone sheet); New World
dialog (D-2); Journey planner (D-5); Faction window (D-7); vault (D-8); assistant (D-9); view field (D-12); undo and redo
(D-13); theme flips (D-14; only the menu row picks Follow system, stated in its tooltip); Measure (D-15); phone ⋮ Save and
Close (D-16); data export routes (D-17: the WORLD dock's Export GeoJSON… is the domain's own door to its data); import
routes (D-18); World data tables (D-19); 3D height (D-22); Landmark types (D-23); quick-bar editing (D-24); stylus
pressure (D-25); keyboard reference and rebind (D-26: read-only versus editable is two jobs); selection history (D-28);
domain switch (D-29); card and ring openers (D-30). The rule is section 1's rule 1: one home, many presentations.

Designed out: D-3 (one storage home), D-4 and D-10 (renamed), D-6 (the dock label reads the live accelerator instead of
the literal "(⇧L)"), D-11 (the right dock's layer list goes, P-11), D-20 (Assets copy goes), D-21 and D-27 (scope in the
label).

## 6. The move table

Every function of the audit's index, sections 2.1 to 2.16 row by row, and 2.17 and 2.18 by context and window (Ruling IA
moves where a window is opened from, not what is inside it; audit §2.18's own note). **Change**: `=` stays · `MOVE` ·
`ADD` (a new door) · `RENAME` · `DROP` (a door removed) · `IDX` (gains a command-index row) · `PHONE` (a phone-form
change). Paths are desktop; the tablet and phone follow section 4.

### 6.1 Menu rows (audit 2.1 to 2.8)

| Function | New home(s) | Change | Finding |
|---|---|---|---|
| New world… | File ▸ WORLD | = | -- |
| Generate world | File ▸ WORLD; WORLD dock; short bar World | = | D-1 |
| Open project… | File ▸ PROJECT | = | -- |
| Recent worlds | File ▸ PROJECT | = | -- |
| New world from selection… | File ▸ WORLD; card Region | ADD (card) | 3.2 Region |
| Save project, Save as… | File ▸ PROJECT; phone ⋮ | = | D-16 |
| Autosave, interval | File ▸ PROJECT | = | -- |
| Revert to last save | File ▸ PROJECT | = | -- |
| Close project | File ▸ PROJECT; phone ⋮ | = | D-16 |
| Change locations… / Storage locations… | Preferences ▸ APPLICATION ▸ Storage locations… | DROP (File row) | D-3, X-18 |
| Storage readouts (4) | inside the Storage locations dialog (already listed there) | DROP (File band) | D-3, X-19 (shorter popup) |
| Show project on disk | File ▸ PROJECT (a no-op on touch, as today) | = | -- |
| Share project… | File ▸ PROJECT | = | -- |
| Export ▸ Player map, DM / full map, map image | File ▸ FILES IN AND OUT ▸ Export | = | -- |
| Export ▸ Print sheet, VTT battle map | Q5 (default: removed from the menu, kept as backlog rows) | DROP (Q5) | X-1 |
| Export ▸ Maps, GIS / GeoJSON, World Data, Assets | File ▸ Export | = | D-17 |
| File signposts to Records and Assets | removed (the moves make them point nowhere new) | DROP | -- |
| Undo, Redo, Undo history… | Edit ▸ HISTORY; squares; ring S; chip | = | D-13 |
| Cut, Copy, Paste, Delete | Edit ▸ CLIPBOARD | = | -- |
| Select all, Deselect | Edit ▸ SELECTION | = | -- |
| Previous / Next selection | Edit ▸ SELECTION; panel ◀ ▶ | = | D-28 |
| Previous / Next context window | Edit ▸ SELECTION (desktop) | = | G-6 |
| Find on map… | **Edit ▸ FIND ▸ Search…** (alias "Find on map") | RENAME | P-6 |
| Context card, Cartwheel at the pointer | Edit ▸ FIND | = | D-30 |
| Reset generation parameters | **File ▸ WORLD** (short bar: World) | MOVE | P-5 |
| Reset one stage (10) | **File ▸ WORLD ▸ Reset one stage** | MOVE | P-5 |
| ⧉ Asset library, Sprite sheet slicer | Assets | = | -- |
| Import asset pack, Open pack, Pack report, Import folder, Compare pack | Assets | = | -- |
| Asset pack ▸ readouts, metadata, validate, export | Assets ▸ Asset pack | = | -- |
| Icon families (7), Texture sets (3) | Assets | = | -- |
| Landmark types… | Assets; CIVIL ▸ Landmarks | = | D-23 |
| Marker style (4) | **CARTO ▸ Style only**; IDX | DROP (Assets), IDX | D-20, P-2 |
| Apply library to map, Clear library… | Assets | = | -- |
| ⧉ Data manager | Records ▸ RECORDS | = | -- |
| Factions… | Records; dock; rail; card | = | D-7 |
| Places… | Records | = | -- |
| Markdown vault…, Browse & edit, Places without notes | Records | = | D-8 |
| World data tables… | Records; WORLD dock; RD | = | D-19 |
| Name styles… | Records | = | -- |
| Check / Re-lay frozen towns | Records ▸ **TOWN LAYOUTS** (band renamed) | RENAME (band) | P-9 |
| Import ▸ Maps, Heightmaps, GIS, World Data, Assets | **File ▸ FILES IN AND OUT ▸ Import** (alias "Records ▸ Import") | MOVE (Q2) | asymmetry with Export |
| Sources ▸ External / Connected / Registry; Validation ▸ Check, Repair | Q5 (default: removed from the menu until built) | DROP (Q5) | X-4 |
| Validation ▸ Definitions | Records ▸ SOURCES & VALIDATION | = | -- |
| Records signposts (Timeline, Export) | removed | DROP | -- |
| Timeline | Story ▸ TIME; CIVIL dock | = | D-4 |
| Political history | Story ▸ TIME; card Faction | ADD (card) | 3.2 |
| Faction history… | Story ▸ TIME | = | D-7 |
| Journey planner | Story ▸ JOURNEYS **with Shift+J shown and rebindable** | ADD (accelerator) | D-5, G-3 |
| Saved journeys…, Travel library… | Story ▸ JOURNEYS | = | -- |
| Conflicts… | Story ▸ CONFLICTS | = | -- |
| Draw a conflict | palette; key C; card "Start conflict here"; Conflicts window | DROP (menu, Q6), ADD (key, card) | P-10, G-8 |
| Campaigns this year (readout) | Story ▸ CONFLICTS | = | -- |
| Note for the selection | Story ▸ NOTES; card; RD Note | = | D-8 |
| Ask the assistant | Story ▸ NOTES; card; RD Ask; chip | = | D-9 |
| GPU acceleration, devices, multi-GPU, VRAM, fallback | Preferences ▸ PERFORMANCE | = | -- |
| Split tiles, Alternate frames, Reduce working res | Q5 | DROP (Q5) | X-3 |
| CPU worker threads, Try the GPU again | Preferences ▸ PERFORMANCE | = (kept as the setting's verb) | P-1 |
| Render quality | Preferences ▸ GRAPHICS | = | -- |
| Anti-aliasing · anisotropy, 3D viewport defaults | Q5 | DROP (Q5) | X-2 |
| Colour management signpost | Preferences ▸ GRAPHICS | = | -- |
| 3D height | Preferences ▸ GRAPHICS; 3D card; phone MAP | = | D-22 |
| Lighting rig defaults | Preferences ▸ GRAPHICS ▸ **Lighting rig defaults for new worlds** | RENAME | D-21 |
| Relief exaggeration | Preferences ▸ GRAPHICS ▸ **Relief exaggeration for new worlds** | RENAME | D-21 |
| Tiled LOD (incl. Enter / Leave deep detail now) | Preferences ▸ TILES & LOD | = (setting's verb) | P-1 |
| Tile size · LOD levels | Preferences ▸ TILES & LOD | = | -- |
| Atlas cache (cap, Refine, Export, Import, Clear) | Preferences ▸ TILES & LOD (Q2 asks about Export and Import) | = | P-1, D-27 |
| Chunk debug overlay | Preferences ▸ TILES & LOD | = | -- |
| Undo history budget, Clear undo history now | Preferences ▸ MEMORY | = | D-27 |
| Working set (readout) | Preferences ▸ MEMORY | = | -- |
| Clear caches… | Preferences ▸ MEMORY ▸ **Clear caches (all worlds)…** | RENAME | D-27 |
| Assistant…, Quick bar… | Preferences ▸ APPLICATION | = | D-24 |
| Open panels in their own window | Preferences ▸ APPLICATION (desktop live; tablet disabled with reason) | = | G-10 |
| Theme | Preferences ▸ APPLICATION; ◐; ☰ flip; ⋮ | = | D-14 |
| Units | Preferences ▸ APPLICATION | = | -- |
| Stylus, Pen link, Handedness, UI scale | Preferences ▸ APPLICATION (touch rows as built) | = | G-12 |
| Brush edge sliders (tablet) | Preferences ▸ APPLICATION, **tablet only** | PHONE | X-9 |
| Keyboard shortcuts…, Diagnostic trace, Reset to default settings… | Preferences ▸ APPLICATION | = | D-26 |
| Left dock, Status bar, Domain rail | Window ▸ REGIONS | = | -- |
| Timeline (region check) | Window ▸ REGIONS ▸ **Timeline strip** | RENAME | D-4 |
| Context panel (region check) | Window ▸ REGIONS ▸ **Show Context panel** | RENAME | D-10 |
| Context panel ▸ Inspect, Note, Ask | Window ▸ Context panel | = | -- |
| Context panel ▸ Pin, Follow | Window ▸ Context panel (desktop, tablet); **absent on the phone** | PHONE | X-16 |
| Context panel modules (10), Reset panel | Window ▸ Context panel ▸ MODULES (not on the phone) | = | G-5 |
| Session mode, Diagnostics overlay | Window (Diagnostics moves to MAP VIEW) | MOVE (band) | P-7 |
| 3D view, 3D capability | Window ▸ **MAP VIEW** | MOVE (band) | P-7 |
| Workspace, Open windows, Reset layout, Layouts | Window ▸ WORKSPACE | = | D-29 |
| Documentation | Help (disabled with reason where no docs) | = | X-10 |
| Keyboard reference…, Gesture reference… (phone), Credits, Generation info…, Save diagnostic report…, About | Help | = | D-26 |

### 6.2 Tools (audit 2.9)

| Tool | New home(s) | Change | Finding |
|---|---|---|---|
| Inspect, Measure, Region, Pan | palette; keys; ring N, E, W; fan | = (Measure gains the undo-point chip) | D-15, G-2 |
| Sculpt, Biome & Terrain Paint | palette (SCULPT); ring NW, NE, SE, SW | = | -- |
| Settlement, Territory, Way, Route | palette; ring | = | -- |
| Territory lasso | palette; ⇧T; **ring NE Territory ▸ Lasso**; undo-point chip | ADD | G-8, G-2 |
| Conflict | palette; **key C**; **card "Start conflict here"**; Conflicts window | ADD, DROP (Story row) | P-10, G-8 |
| Icon, Label | palette; keys; ring | = | -- |
| Point of interest | **renamed "Pins"** everywhere a user reads it; **key P**; card rows as today | RENAME, ADD | P-12, G-8 |
| Journey (takeover) | Story ▸ Journey planner and its doors | = | D-5 |

### 6.3 Map actions (audit 2.10)

| Group | New home | Change | Finding |
|---|---|---|---|
| Object rows | card Object per kind (3.2) | = plus NEW rows (sphere, show settlement / landmark, delete conflict, political history) | G-14, 2.16 |
| Note… | card Info, every bindable kind | = | -- |
| Place here | card Place here per domain; + Start conflict here | ADD | P-10 |
| Go / measure | card Go / measure | = | -- |
| Info: Copy coordinate, Info here, river rows, Ask | card Info; **Select culture → Object** | MOVE | P-8 |
| Tool rows while armed | card Draft and Tool | = | -- |
| Cartwheel slots | 3.1 | ADD (Lasso) | G-8 |

### 6.4 Dock functions (audit 2.11 to 2.13), the command-index coverage (G-7)

Every dock action keeps its dock home and **gains an index row** from its workspace's `command_rows()` (id form
`dock:<domain>.<slug>`, pinnable when it is a plain action with no argument; Q11). Parameters stay `kind: param` rows.

| Domain | Dock actions gaining an index row (the G-7 list, re-found at the dock code by the Opus pass) | Change |
|---|---|---|
| WORLD | New seed · Center landmasses · Load heightmap… · Infer tectonics from heightmap… · Bake depth · Bake ALL levels & finalize · Un-finalize · Clear this world's atlas · Erode (droplet) · Reset dials · Carve fjords · Show productivity · Show fauna · Commit to map · Discard draft (Sculpt and Biomes) · World data tables… · Export GeoJSON… · PIPELINE / SCULPT | IDX |
| CIVIL | Auto-populate world · Seed villages · Undo village seeding · Clear places & routes · Recompute civilisation · Compute regional population… · Run landmark pass · Arm all / Arm none (landmarks) · Generate roads · Clear ways & journeys · Open Journey Planner · Travel library… · Open factions… · Settlement types… · Recalculate territories · Generate provinces · Clear territory · Analyse contested borders · Run diffusion · Match trade flows · Add year · Simulate collapse / recovery | IDX |
| CARTO | the 18 style presets (each Dark / Light / Pastel, one row per preset with the variant as a sub-choice, not pinnable) · Save look · Load look · Reset to quality tier · Marker style · Add stop · Reverse ramp · Reset all biome colours · Paint on the map · Fill an area · New colour layer · Clear colour paint · Hide colour paint · Data overlays… · Generate labels · Apply base · Clear all labels · Place this family · Clear all icons | IDX |
| Rows that move as well | CIVIL ▸ Factions' Settlement types… also opens from Records ▸ RULES (P-4); Travel library's dock label drops its literal "(⇧L)" (D-6) | ADD, RENAME |

The exact list is fixed at IA-2 by walking each workspace's `DccWidgets.action(…)` calls (109 call sites in
`shell/workspaces/`, `grep -rn 'DccWidgets.action(' shell/workspaces | wc -l`, this pass), keeping the commands and
leaving list rows (a settlement in a list, a faction row) out, the way `MISTAKES.md` "Enumerate a surface" asks: walk
the code, then judge each entry.

### 6.5 Chrome (audit 2.14) and the rows the walk missed (2.16)

| Function | New home(s) | Change | Finding |
|---|---|---|---|
| Layers popover | map button; **Window ▸ MAP VIEW ▸ Layers…**; phone MAP | ADD (menu row) | P-7 |
| Zoom −/+, pan latch, Reset view | touch navpad; **desktop Window ▸ MAP VIEW, Ctrl+0 / = / -**; ☰ Fit world | ADD | G-1 |
| 2D / 3D | Window ▸ MAP VIEW; phone MAP | MOVE (band) | P-7 |
| Timeline strip | bottom strip; Window ▸ REGIONS ▸ Timeline strip | RENAME | D-4 |
| Timeline layer toggles (6) | strip, with its note | = (Q5 covers whether unbuilt controls stay) | X-7 |
| Rail nodes (10) | rail | = | G-9 |
| Quick bar | palette bar end; Preferences ▸ Quick bar…; **phone MENU ▸ Quick always shown** | PHONE | G-16 |
| Context panel chrome | right dock; **☆ Bookmark** in the header; Pin and Follow not on the phone | ADD, PHONE | G-13, X-16 |
| Right dock contexts | follow the pick; CARTO-with-nothing loses ramp and layer lists | DROP | P-11, X-6 |
| Element chips, tool strip, domain fan, tool fan, ⌕, ⋮, undo chip | as built; tool strip gains the undo-point chip | ADD | G-2 |
| Menu-bar squares and readouts | as built | = | -- |
| Recompute stale stages | status bar; phone MENU ▸ Status | = | -- |
| Edge sliders | tablet | = | -- |
| Pin palette | right dock while Pins is armed | RENAME (Pins) | P-12 |
| New World dialog, Export dialog | as their doors | = | D-2 |
| Windows with one door: Generation rules, Settlement types | + Records ▸ RULES; IDX | ADD, IDX | P-3, P-4 |
| Windows with one door: Stylus tester, Frozen towns report, Undo history | as built (each sits beside its setting or under its menu) | = | -- |
| Measure actions (Save measurement, Copy reading, Copy CSV, Plan a journey) | RD Measure; **phone sheet raised at peek**; IDX while a reading exists | PHONE, IDX | G-15, 2.16 |
| Layer properties… | dropped with the empty-CARTO layer list; the Layers popover and CARTO ▸ Layers remain | DROP | P-11 |
| Delete conflict | RD Conflict; **card Conflict**; **Conflicts window row** | ADD | G-14 |
| Open in Factions…, Show settlement, Show landmark | RD; **card** | ADD | 2.16 |
| Bookmarks | module; **Edit ▸ Bookmark the selection / Bookmarks ▸; panel ☆; card Bookmark** | ADD | G-13 |
| Pop out, Fit screen | each pop-out window | = | G-10 |
| Hide colour paint, colour fill, line art, name styles, vault, data manager, faction window, place editor, planner internals, export dialog internals, landmark filter, assistant settings, quick bar window, stylus options, pin palette, welcome / worlds grid, POI and marker cards, tab-in-a-window, planner-on-a-route | unchanged inside their windows (2.18's rule); the CARTO dock's colour commands gain IDX rows (6.4) | = | -- |

### 6.6 Selection-scoped actions and windows (audit 2.17, 2.18)

| Context or window | Change | Finding |
|---|---|---|
| Panel header | + ☆; Pin, Follow off the phone | G-13, X-16 |
| Settlement | Make this sphere a faction also on the card | 2.17 |
| Conflict | Delete also on the card and in the Conflicts window | G-14 |
| Icon | Show settlement / landmark also on the card | 2.17 |
| Faction | Open in Factions… = card's Open <faction>… (one callable) | -- |
| Measure, Region | raised on the phone; Region's button renamed **Export this region…** | G-15, T-7 |
| History, Sculpt draft, Paint, Labels, Pins palette, modules, tool options bar, cross-section strip, colour stacks, colour paint | = (the options bar gains the undo-point chip for Measure and lasso) | G-2 |
| Ramp stops with nothing selected | dropped from the panel (CARTO ▸ Colours keeps them); Compare dropped | P-11, X-6 |
| Module Recent & bookmarks | = (now one of four doors to bookmarks) | G-13 |
| All 27 windows (2.18) | internals unchanged; Conflicts window gains Delete; the Data manager's "Locate" (X-5) is Q5 | X-5, G-14 |

### 6.7 Stale text fixed in the same pass (T-1 to T-10)

| # | Today | After the move |
|---|---|---|
| T-1, T-2 | "File ▸ Import asset pack" (three strings, `cartography_workspace.gd`) | "Assets ▸ Import asset pack .zip…" |
| T-3 | "Assets ▸ Import pack…" (`asset_library_window.gd`) | "Assets ▸ Import asset pack .zip…" |
| T-4 | "(Data ▸ Travel library ⇧L)" (`journey_planner_view.gd`) | "Story ▸ Travel library… (Shift+L)", the key read live |
| T-5 | "Data ▸ Markdown vault" ×3 (`data_manager_window.gd`) | "Records ▸ Markdown vault…" |
| T-6 | "Data > Vault > Refresh index" (`llm_place_facts.gd`) | the vault window's Refresh index button |
| T-7 | "Send to Data ▸ Export" (`right_dock.gd::_build_region`) | "Export this region…" |
| T-8 | not stale (audit verdict upheld) | -- |
| T-9 | "(Render ▸ Display)" (`data_manager_window.gd`) | "CARTO ▸ Colours ▸ Colour management" |
| T-10 | "World ▸ Generate" in about a dozen strings | "WORLD dock ▸ Generate"; and every string naming a row this proposal moves (Reset generation parameters, Import, Find on map, Marker style, Change locations) is rewritten in the same commit as its move |

## 7. Risks

1. **Muscle memory.** Moved rows a user has learned: Reset generation parameters and Reset one stage (Edit → File),
   Import (Records → File), Change locations (File → Preferences only), Marker style (Assets → CARTO), Draw a conflict
   (Story → palette, key, card), Find on map (renamed Search…). Mitigation: every moved title keeps a command-index
   alias naming the new path ("Records ▸ Import → File ▸ Import"), as DY's "Records (was World)" row did; accelerators
   do not move (35 today, audit §4, none reused); three are added.
2. **Probes and drives that click menu paths.** 18 committed probe and tool scripts name a row this proposal moves or
   renames by its `ID_*` constant or its title (`grep -lE` over `godot-project/_*_probe.gd` and `tools/*.gd` for the
   moved ids and titles, this pass: `_cl11`, `_fgui1`, `_fgui4`, `_fileedit`, `_ms1swap`, `_pc4context`, `_pc5note`,
   `_pc6ask`, `_pc9menus`, `_pinicons`, `_placesearch`, `_seedlayout`, `_sessionmode`, `_storylists`, `_storymenus`,
   `_view3d`, `_view3d_quadtree`, `_view3d_terrain`). Ids do not change (risk 3's rule), so a probe that presses by id
   keeps working; one that walks titles or popup names must be updated in the move's commit, and each is re-run.
3. **Saved quick-bar pin keys.** A pin is `menu:<action_id>` (`command_index.gd`, `_walk_popup`), so a row that moves
   between menus **keeps its pin if it keeps its id**. Two traps: (a) `CommandIndex._disambiguate_pin_keys` renames a
   *colliding* pinnable row to `menu:<group>/<id>`, which **includes the menu's name**, so a colliding row that moves
   changes key; (b) rows added without an id take their index (X-18), so moving rows shifts other rows' implicit ids.
   **Migration rule:** (i) IA-0 first gives every row an explicit, globally unique id (no `add_item(text)` without an
   id; the shared 82 split), so no key needs the group form; (ii) an id is never reused or renumbered by a move; (iii)
   `DccSettings` gains one read-only table `PIN_KEY_MOVES` (old key → new key) applied when the `[quick_bar]` lists are
   read, for every key IA-0 or a later move changes (the group-form keys, `menu:17` if it is re-pointed, the dropped
   Assets Marker style ids → its new `dock:carto.marker_style` row); (iv) a key with no row still renders greyed with its
   stored title, as today. The test builds its fixture from a real settings file of the current format (`MISTAKES.md`,
   "Write a backward-compatibility test"), not an empty list.
4. **Rebinds.** `shortcuts_dialog.gd` persists a rebind by action id; rule (ii) keeps them. The Journey planner's Shift+J
   becoming a row accelerator must read an existing user rebind of nothing (it was unbindable), so no migration.
5. **The assistant's catalogue.** `MENU_REVIEW`, `DESC_ONLY` and `pick_name` key menu rows by a name slug (`menu:slicer`,
   `menu:world_timeline` in `cartalith-llm` tests), so a **rename** (Search…, Timeline strip, Show Context panel, the
   "for new worlds" pair, Pins) changes a slug. Each rename updates `actions.rs` in the same commit, and the IDX rows of
   6.4 enter as `unreviewed` until reviewed.
6. **Two views of one state.** Adding doors (Bookmark in four places, Delete conflict in three) is the
   `MISTAKES.md` "Add a second route" hazard: each door must call the one function and every other door must re-read the
   state after it (the ☆ in the panel after a card Bookmark).
7. **The phone mirror drifts.** `phone_menu.gd::_fill_root` re-presents the live popups, so it follows the desktop for
   free; the exception table (4.3) is the only hand-kept part and must be the only place an exception is coded.
8. **Documents that name the old paths.** `FEATURES.md`, `DESIGN_HANDOFF.md`, `ANDROID_UI_SPEC.md`, `TABLET_UI_SPEC.md`
   and `MENU_FUNCTION_AUDIT.md` itself (a dated cut; it gets a header note, not a rewrite).
9. **The selection surfaces get longer.** The settlement card gains two rows; the peek card's height on a 384 dp phone
   must stay under its half detent (measured at IA-5).

## 8. Milestones

Each closes with `cargo test --workspace --no-fail-fast` at 0 failures, a parse check of every touched `.gd` and
`shell/app.gd`, a windowed pass with real input on desktop 1600 x 900, tablet (`--density` set, wide and short bar) and
phone (a 384 x 832 dp window), frames opened and looked at, and a named literal mutant per fix that turns its probe red.
Bars are measured against the audit's baselines (§4 counts, 2026-11-29).

| Milestone | What | Numeric bars |
|---|---|---|
| **IA-0** ids and baselines (no visible change) | every menu row gets an explicit id; split the shared 82; `PIN_KEY_MOVES` table and its test; dump the menu tree and index per form as the before-picture | menu rows per form unchanged (desktop 363, wide tablet 405, short tablet 414, phone 388); of the pinnable rows **0** resolve to another row (today 1 of 106, X-18); **0** `menu:` keys shared by two rows (today 15); a real current-format `[quick_bar]` fixture round-trips with every pin resolving to the same row before and after |
| **IA-1** phone fixes that need no move | G-15 sheet at peek on the second reading point; G-16 Quick always in MENU with its empty line; X-16 Pin and Follow off the phone; X-9 edge-slider row off the phone | phone taps from the second Measure point to a visible reading: **0** (today 4); fresh settings: MENU root shows Quick (today absent); phone `Window ▸ Context panel` rows: **3** (Inspect, Note, Ask; today 5); phone Preferences has no edge-slider row |
| **IA-2** workspace commands in the index | `command_rows()` per workspace; Generation rules… and Settlement types… rows | index rows **504 + N** where N is the IA-2 walk's count (6.4 lists 59 candidates as written: WORLD 18, CIVIL 22, CARTO 19, the presets counted once); each listed action found by a `.`-scope search of its exact title (today New seed, Generate roads, Settlement types: "No matches"); pressing the index row and the dock button produce the same side effect, counted by the probe (one call each) |
| **IA-3** desktop menu moves | section 2's moves, renames and drops (Q2, Q3, Q5, Q6 as answered) | every moved row keeps its id (diff of the IA-0 dump: 0 id changes); accelerators 35 kept + 3 added, none used twice; the File popup's height on a touch tablet at density 1.0 is measured against today's 951 px (four fewer rows), and **no** pointer click on File runs a row on X-19's repro (1600 x 900, `--density=1.0`): 0 misfires in 10 (today it misfired every time, audit X-19) |
| **IA-4** the map view band | Fit world, Zoom in / out, Layers… on the desktop | Ctrl+0 leaves the zoom equal to `reset_view`'s within 1e-3; Ctrl+= and Ctrl+- each change it by `ZOOM_BUTTON_STEP` within 1e-3; the "Zoom to fit" pointer (X-11) runs |
| **IA-5** ring, card, keys | the Lasso sub-ring entry; P and C keys (checked free first); card rows of 3.2; the province pick measured or dropped; Select culture to Object | ring positions: the same 32 slot ids per domain as the IA-0 dump; tools reachable from the ring or a key: **14 of 14** (today 11 from the ring); Delete conflict reachable from **3** doors (today 1); peek card on the phone within its half detent for a settlement with every row |
| **IA-6** names and stale text | P-12 "Pins"; D-4, D-10, D-6, D-21, D-27 labels; T-1 to T-10; aliases for every old title | a scan of user-visible strings in `shell/` for each old path and name returns **0** (the patterns are the T table's "Today" column plus "Point of interest" and "Find on map…"); each old title still found by search, as an alias |
| **IA-7** forms and documents | short bar World built from File's WORLD band; ☰ Fit world; phone MENU exceptions coded in one table; the documents of risk 8 | short bar shows the same World rows as File's WORLD band plus the two mode rows (dump diff); phone MENU equals the desktop row set minus exactly the 4.3 table; windowed frames on three forms for every menu |

## 9. Owner questions, with recommended defaults

Each premise was checked at its symbol in this pass and `LARGE_ITEM_RULINGS.md` was searched for a prior answer (none
found for these; the View-menu question is not asked because `UI_SHELL_DESIGN.md` already answers it: no View menu).

- **Q1. The organising rule.** *Adopt section 1's two axes and six rules as the placement rule for every future row
  (menus = global jobs, one home each; card, panel, palette, ring and fan = the selection's offer)?*
  **Default: yes.**
- **Q2. Import beside Export.** *Move `Records ▸ Import ▸` to `File ▸ Import ▸` (beside Export), with an index alias at
  the old path? And should the tile-atlas Export / Import (today under `Preferences ▸ Atlas cache`) join them?*
  **Default: move Import to File; leave the atlas rows in Preferences** (the atlas is a program cache,
  `UI_SHELL_DESIGN.md`).
- **Q3. One storage home.** *Keep the storage-locations dialog only at `Preferences ▸ Storage locations…` and drop
  File's STORAGE LOCATIONS band (its row and four readouts, which the dialog already lists)?* **Default: yes.**
- **Q4. Reset generation parameters.** *Move `Edit ▸ Reset generation parameters` and `Reset one stage ▸` to a WORLD band
  at the top of File, beside Generate world (the same rows the short tablet bar's World menu already holds)?*
  **Default: yes.**
- **Q5. Rows for things not built.** *Remove the unconditionally disabled rows from the menus (Print sheet, VTT battle
  map, Anti-aliasing, 3D viewport defaults, Split tiles, Alternate frames, Reduce working res, the five data-manager gap
  routes, the "Locate" button) and keep them as backlog rows, or keep them visible as a roadmap?*
  **Default: remove them from menus and keep each as an `OUTSTANDING_WORK.md` row; the timeline strip's six layer
  toggles stay (they record a choice, and the strip says so).**
- **Q6. Draw a conflict.** *Drop `Story ▸ Draw a conflict` (the only tool row in any menu), and give Conflict a key (C)
  and a "Start conflict here" card row?* **Default: yes.**
- **Q7. Ring homes for Conflict and Pins.** *Leave the ring's direct slots as they are (Conflict and Pins get keys and card
  rows), or turn CIVIL SW Route into "Route ▸ Route · Conflict" and CARTO NW Label into "Label ▸ Label · Pins" (one more
  flick for Route and Label)?* **Default: leave the slots; Lasso joins Territory's sub-ring.**
- **Q8. CARTO's Context panel with nothing selected.** *Stop showing the ramp stops and layer list there (they repeat
  CARTO ▸ Colours and ▸ Layers) and show the last point's "Here" reading instead; drop the dead Compare button?*
  **Default: yes.**
- **Q9. Phone readings.** *On the phone, raise the selection sheet at its peek detent when a Measure or Region reading
  gets its second point?* **Default: yes, at peek** (the map stays mostly visible; a tap raises it further).
- **Q10. The phone's empty quick bar.** *Always show MENU ▸ Quick with a one-line "nothing pinned" note and Customise…,
  and keep the drawer grip hidden until a pin exists? Also: should a long-press on a MENU row pin it, as a right-click
  does on the desktop?* **Default: Quick always shown, grip hidden until a pin exists; long-press to pin: yes.**
- **Q11. Workspace commands as pins.** *May dock commands that gain an index row (Generate roads, Generate labels, Seed
  villages…) be pinned to the quick bar like menu rows?* **Default: yes for plain actions; not for a command that asks
  for an argument or acts on a selection.**
- **Q12. One name for the pin tool.** *Call it "Pins" everywhere a user reads it (palette, index, right dock, phone pill,
  assistant), with "Point of interest" and "POI" kept as search aliases?* **Default: "Pins".**
- **Q13. Bookmarks.** *Give bookmarks four doors: `Edit ▸ Bookmark the selection` (Ctrl+B) with `Edit ▸ Bookmarks ▸`, a ☆
  in the Context panel and selection-sheet header, and a Bookmark row on the card?* **Default: yes.**
- **Q14. Order of work.** *Build IA-0 and IA-1 first (no menu moves, phone fixes), then IA-2 (index coverage), then the
  moves (IA-3 to IA-7), before the refactor (queue item 6)?* **Default: yes.**
