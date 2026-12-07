# LABEL_MANAGER_SCOPE.md

**A scope of 2026-12-07, for the owner's approval.** Written from the owner's request of the same date (`OUTSTANDING_WORK.md`,
"Owner request 2026-12-07: a Label manager window"): one window that lists every label on the map, grouped by type and by
faction, with Locate / Edit / Hide / Delete on each row; style changes per category and for all labels together; and the
ideas worth taking from RustGIS's Labeling pane. It **defines** a milestone list and its reasoning; it does not track
progress (that is `cartalith-native/docs/STATUS.md`'s) and nothing in it is built. A clickable mockup of the window on
desktop, tablet and phone is at `design/label-manager-2026-12-07/label-manager.html` (open it in a browser; the device
switch re-lays it, and `?dev=phone` opens the phone form). Section 4 says what the mockup shows and what it only suggests.

Evidence tags. **[read]** read at a symbol in this tree on 2026-12-07. **[page]** a RustGIS pull request or issue page read on
2026-12-07 (a summary of the page, not the source code). **[recalled]** from memory, not re-read. **[judgement]** a labelled
choice with no measurement behind it. No timing in this document is a measurement; every figure with a bar is a target to
be measured in LM-0, and `MISTAKES.md`'s rule on quoting a timing applies when it is.

---

## 1. What was asked, and what it has to respect

1. A window listing **every label**, grouped by type (settlement, region, continent, water, river, lake, range, landmark,
   hand labels) and, switchable, by faction; search and filters; per row **Locate** (centre and select), **Edit** (open
   the Label tool on it), **Hide**, **Delete**; multi-select.
2. **Style** per category and global: font family, size, colour, halo, case and letter spacing, italic; reset to default.
   Stored per world; one grouped undo step.
3. From RustGIS's Labeling pane (Apache-2.0, learned and not copied; `RUSTGIS_STUDY.md`, `PROVENANCE.md` section 4): a
   ten-place placement grid per class, a line offset above or below, "try other places along the line", a per-class Lock and
   two-line wrapping of long names. Each marked included or later (section 5).
4. Desktop window, tablet and phone forms (44 dp floors); thousands of labels; the Label tool and the existing label digests
   untouched when the feature is off.

Standing rules that shape the design: one place holds state (`STATUS.md`); a deliberate behaviour change is a section 7p
switch (`DECISIONS.md`); a digest must be read by what it covers (`MISTAKES.md`); a window must survive a form-factor
change (`window_represent.gd`, MS-1 S4.5); nothing here may add a second source of truth for a value the engine already holds.

## 2. What exists, read at the symbols

| Piece | Where | What it is today |
|---|---|---|
| The label record | `cartalith_civ::labels::MapLabel` | `x, y, name, angle, arc, size, font (None = Georgia), color (None = #f0e4c8), size_mode, class, weight`. **No id**: a hand label is its index in `LabelBridge::labels`, which shifts on a delete [read]. No case, no letter spacing, no italic and no halo per label |
| Five classes | `LabelClass` (`Continental, Region, Settlement, Water, Landmark`), `LabelTypography { size, halo, tracking, italic, ink }`, `LABEL_TYPOGRAPHY_DEFAULTS` | One type spec per **class**, three dials (size 8-34, halo 0-4 px, tracking 0-0.4 em) clamped by `set_field`; italic and ink are fixed per class and not dials [read] |
| The class table in the bridge | `LabelBridge::typography: [LabelTypography; 5]`, `WorldGen::label_class_table`, `labels_generate`'s `typography` option | Reset by `WorldGen::absorb` with every new world, then restored by the CARTO dock pushing its own dials (`cartography_workspace.gd::_regenerate_labels_when_ready` says so). A grep of `project_bridge.rs` finds **no typography in the save**: the dock's values are the only home [read; LM-0 re-checks] |
| Hand labels | `LabelBridge::labels`, `label_create / label_get / label_list / label_set / label_delete / label_clear_all / label_select_set`, `LabelEditSession`, `SelectionSet` | Edited through the Label tool; saved in `annotations/labels.json` (`LabelsDoc`); undo through `anno_scope` (`AnnoStore::Labels`) [read] |
| Generated labels | `generate_labels`, `LabelBridge::generated`, `labels_generate` (`enabled`, `max_per_class`, `cull`), `label_candidates` | Placed at the feature's own point; the engine culls by box and the shell culls again live (`map_overlay.gd::_ensure_live_label_cull`) [read] |
| Overrides over a generated label | `LabelBridge::overrides` (`AutoOverride { label, hidden }`), `auto_key` = `class|name|x|y`, `auto_label_list / get / set / reset / reset_all / hit` in `label_bridge/auto.rs`, saved as `LabelsDoc::auto_overrides` | The existing "Hide" and "Reset" of a generated label. One undo step per write [read] |
| Settlement names | `LabelBridge::pins` (a name for every settlement, 240 on the default world against 158 kept by the cull), `settlement_name_rows` | Drawn with the pin; given an `auto_key` by Ruling IF so the override store accepts them [read] |
| River, lake and range names | `LabelBridge::rivers` (`river_name_rows`), `follow_label_lines` (lakes, ridges), `LabelBridge::ranges`, `range_names`; geometry in `labels/follow.rs`, `labels/range.rs`; laid by `map_overlay.gd::_place_river_labels`, `_lay_follow_line`, behind `labels_follow_lines` | A river is a water-class row at its mouth; a lake a water-class row; a range a landmark-class row at its anchor with a spine; all in the same override store. The river name sits `RIVER_LABEL_OFFSET_EM` = 0.75 em above its line [read] |
| Point-label places | `map_overlay.gd` `POINT_LABEL_CANDIDATES` (eight places in QGIS's order), `POINT_LABEL_GAP_H`, `_place_with_candidates`, `POINT_LABEL_CLASSES = {landmark}` | Already tries eight places before hiding a **landmark** name; the other classes name an area and keep their place [read] |
| Rendering | `labels_render_list` (`class`, `halo_em`, `tracking_em`, `italic`, `generated`, `key`, `edited`), `map_overlay.gd::_draw_labels`, `_label_font_for` (only "IBM Plex Mono" and "Fira Code" are resolved), `_label_inks_preset` | One list for the renderer. Bundled faces in `godot-project/fonts/`: Cinzel, Fira Code, Fira Sans, IBM Plex Mono [read] |
| The Label tool and its dock | `cartography_workspace.gd`: `_on_label_click`, `_build_label_classes` (the five-role list, three dials, size mode, "Apply to this role's labels"), the per-label form, `LABEL_FONT_CHOICE_VALUES` = `["", "IBM Plex Mono", "Fira Code"]` | Font family per **label** only. The dock states that case, weight and a role-level font have no field and no renderer (`_dead_text_row`) [read] |
| Shell plumbing | `CommandIndex` + `DccWidgets.as_command`, `ContextBroker` (`context_actions` provider contract), `window_represent.gd`, the roster, vault and data-manager windows, `DccTheme.is_phone / is_tablet` | A new window follows `faction_roster_window.gd` (`represent_capture`). **No virtualised list exists in the shell**: a grep for virtual / pooled rows found none [read] |
| Culling and digests | `tools/line_labels_drive.gd`, `tools/follow_labels_drive.gd`, `tools/labels_cull_dump.gd` | The label digests STATUS cites ("every label digest equals `69b112cc`'s at x1, x4 and x16 on desktop and phone") [read] |

**Findings that decide the design.**

1. **There is no single list of labels today.** Hand labels (`label_list`, by index), generated rows and pin and river
   names (`auto_label_list`, by key) and the render list (`labels_render_list`, no index) are three reads. The manager needs
   one read model (section 4.1). It must not become a fourth store.
2. **"Type" is finer than "class".** The five classes put lakes and rivers together in Water, and ranges and landmarks together
   in Landmark. The list the owner asked for (settlement, region, water, river, lake, range, landmark, hand) is a
   *category*, derived from where a row comes from. Style per category therefore needs somewhere to hang that is not the
   five-slot class table.
3. **A hand label has no stable id**, so a selection of hand labels cannot survive a delete without rule (section 4.3).
4. **Per-world style is not stored today**, and font, case and colour have no class-level field at all (the dock says so).
5. **Faction is not on a label.** The civ data holds it (`Province.faction`; `river_owner` takes a plurality of the
   territory raster along a run, `name_style_bridge.rs`). The manager derives it; it does not store it.

## 3. The window in one paragraph

A non-modal window (a full-screen sheet on the phone) with three regions: **filters** on the left (search, a Type / Faction
group toggle, type chips with counts, faction chips with counts, "hidden", "edited only", "hand-placed only"), the **list** in
the middle, grouped and collapsible, and the **style and placement panel** on the right. Selecting a row, or a category in
the style panel's "Style for" menu, shows the style that applies; changing a control changes it for that scope and
redraws the map at once; "Reset this scope" and "Reset all styles" undo the whole style. The window keeps no state of its own
beyond scroll, filters and selection: everything it changes is already in the world.

## 4. Design

### 4.1 One read model: `WorldGen::label_manager_rows`

A new `#[func]` in `label_bridge/` (a child module, like `auto.rs`) returning the manager's rows as **columns, not a
`Dictionary` per row** (`keys: PackedStringArray`, `kind: PackedByteArray`, `x`, `y`: `PackedFloat64Array`, flags as bits,
`faction: PackedInt32Array`, `size`, `text`, ...), because a per-row `Dictionary` marshal is the cost that grows with the
label count [judgement; LM-0 measures both]. It reads, never writes, and is pure over the bridge: same world and same
edits give byte-identical output.

| Category (`kind`) | Source | Row id | Delete means | Faction |
|---|---|---|---|---|
| `continental` | `generated`, class Continental | `auto_key` | not offered; Hide or Reset | none (sea or none) |
| `region` | `generated`, class Region | `auto_key` | not offered | the province's own faction |
| `settlement` | `pins` (every settlement) merged with `generated` by key | `auto_key` | not offered; Hide hides the **name** only, never the pin or the settlement | territory owner at the anchor |
| `lake` | `generated`, class Water | `auto_key` | not offered | territory owner at the lake's centroid |
| `river` | `rivers` | `auto_key` at the mouth | not offered | `river_owner`'s plurality |
| `range` | `generated`, class Landmark, anchor equal to a `LabelBridge::ranges` anchor | `auto_key` | not offered | plurality of the spine |
| `landmark` | `generated`, class Landmark, the rest | `auto_key` | not offered | territory owner at the point |
| `hand` | `labels` | `h:<index>` | **removes the label** (undo restores) | territory owner at the point |

**Faction is one rule for every row**: the owner of the territory raster at the label's anchor (a plurality along a line, as
`river_owner` does), so it is deterministic and costs one raster read per row; a region keeps its province's faction. Nothing
is stored. A row with no owner is listed under **Unclaimed**, never under a faction id `0` (`MISTAKES.md`: never encode "no
value" as a plausible value).

**Counts must close.** Every row is in exactly one category, and the category counts sum to the row count (a LM-0 bar). The
settlement merge is by `auto_key`: Ruling IF gives a pin's name the same key rule as a generated row, and LM-0 asserts the
240 pins and 158 generated settlement rows on the default world list **240**, not 398 [the two figures are from
`map_overlay.gd`'s `LABEL_CLASS_LOD` note; re-measured in LM-0].

### 4.2 The list

- **Group by Type** (the category order of the table above) or **by Faction** (factions in id order, Unclaimed last); the
  toggle changes the grouping only, never the filters or the selection.
- **Filters**: type chips (multi-select), faction chips, search (case-insensitive substring over the name as drawn, so an
  edited name is found by what is on the map), hidden / edited only / hand-placed only. Chip counts are over the whole world,
  not the filtered view, so a chip never reads 0 because of another chip.
- **Row**: select box, category glyph, name, a second line (category, faction, "hidden"), tags (`edited`, `on a line`,
  `locked`) and the four verbs. A hidden row is struck through and stays listed so it can be shown again (the override
  store's rule).
- **Sort** inside a group: name, A to Z, by default; weight (population, area) as an owner option [judgement].
- **Group headers** collapse, carry a tri-state select box for the whole group and a count.

### 4.3 The verbs, exactly

| Verb | Hand-placed label | Generated row (continent, region, settlement name, lake, river, range, landmark) |
|---|---|---|
| **Locate** | centres the view on the label and selects it | centres on the label's point, or, for a name laid along a line, on its laid run (a river's, lake's or ridge's glyph run) when one is laid at this zoom; the zoom is raised to where the name shows (its `LABEL_CLASS_LOD` floor) if it is too far out; a hidden row is centred and the status line says it is hidden |
| **Edit** | arms the Label tool (`label_select`) and opens its form | arms the Label tool on the row's key (`_auto_sel`); rename, resize, font, colour, hide as today |
| **Hide / Show** | toggles the label's visibility. A hand label has no hidden flag today (`MapLabel` has none), so this is a **new field** on the hand label, saved in `labels.json`, default absent = shown (LM-2 decides it with the owner, question Q3) | writes an override with `hidden: true` (`auto_label_set`); the row stays listed |
| **Delete** | removes it (`label_delete`); one undo step restores it | **not offered.** A generated label cannot be deleted: the next generation would return it, and a "delete" that comes back is a lie. The button reads **Reset**, enabled only when the row has an override, and drops it (`auto_label_reset`). To get a name off the map, Hide it |
| **Bulk** | Hide, Show, Reset edits (generated), Delete hand-placed, Style selection | one `anno_scope_multi` step per click, whatever the count. **Delete hand-placed** in a mixed selection removes only the hand labels and says how many generated rows it left alone |

**Hand-label identity.** Indices shift on a delete (a tested hazard in `label_bridge.rs`). The manager holds **keys, not
indices** for generated rows and reads hand rows fresh after every mutation. A bulk delete of hand labels deletes in descending
index order inside one undo step and clears the selection; the window never keeps an index across a call.

### 4.4 Style: per category and global, stored per world

**Fields** (the owner's list): font family, size, colour, halo, case, letter spacing, italic. Halo width is the engine's
`halo` dial (0-4 px at nominal size, kept as a ratio, `LabelTypography::halo_px`); halo **colour** is a fixed dark outline
today (`LABEL_STROKE_COLOR`) and stays one in LM-3, with a halo-colour field as an owner option (Q6).

**Precedence, highest first**: a label's own edit (an override or a hand label's own `font`/`color`/`size`), then its
**category** style, then the **global** style, then the shipped class default (`LABEL_TYPOGRAPHY_DEFAULTS`). A field a scope
has not set is absent, not a default value: "inherits" and "is set to the default" are different states, and the panel says
which (the mockup's hint line under "Style for").

**One resolution function, in Rust.** `labels_render_list` already resolves `halo_em`, `tracking_em` and `italic` from the
class table; it gains `font`, `case`, `color` and `size` the same way, so `map_overlay.gd` draws what it is handed and there is
no second copy of the precedence in GDScript (`MISTAKES.md`: a capability attached to a context is not the consumer reading
it; the consumer here is `_draw_labels`, `_label_font_for` and the box measurement, and LM-3's test reads all three).

**One source for the five classes.** For a category that *is* a class (continent, region, settlement, water, landmark) the
manager's size, halo and tracking write the **same** `LabelBridge::typography` slot the CARTO "Role defaults" dials write,
so the two UIs cannot disagree. A category that splits a class (lake against river, range against landmark, hand against
settlement) holds **overrides over its class's slot**. The "Role defaults" group in the dock stays and gains a line pointing
to the manager; its "Font family", "Weight" and "Case" dead rows are replaced by the manager's controls (LM-3).

**Where it is stored.** A new `style` member of `annotations/labels.json` (`LabelsDoc`), serialised only when non-empty,
exactly as `auto_overrides` is, so a save with no style is byte-identical to today's and an older save opens unchanged:

```
"style": { "v": 1,
  "global":  { "font": "Cinzel", "case": "upper" },
  "classes": { "water": { "size": 16, "halo": 2.0 } },          // the five typography slots, set fields only
  "kinds":   { "river": { "italic": false, "color": "#7fb0cc" } },
  "place":   { "landmark": { "pos": "tr" }, "river": { "off": 0.9, "other": true, "lock": false } },
  "locks":   { "<auto_key>": [x, y] } }
```

This also **closes finding 4**: the class table's dial values reach the save, so a reopened world no longer depends on the
dock pushing them. It changes nothing for a world that never touches them (absent keys, defaults equal today's).

**Undo.** The style store joins the `AnnoSnap::Labels` snapshot, so every change is one `anno_scope` step: a slider drag
merges its samples into one step (the drag rule icon resize already uses), "Style selection" over a category is one step,
and "Reset all styles" is one step. The mockup's Undo button shows the step name.

**Reset to default.** "Reset this scope" removes that scope's fields (the scope reverts to inheriting). "Reset all styles"
empties `style`. Neither touches an edited label's own values, a hand label's own colour, or a placement lock (which has its
own toggle); the confirm text says so.

**Fonts.** The bundled faces are Cinzel, Fira Code, Fira Sans and IBM Plex Mono; `_label_font_for` resolves only the second
and fourth. LM-3 resolves all of them (a small table, one place) and keeps the per-label picker's three choices as they are
unless Q5 says otherwise. A face the project does not bundle is not offered: no system-font picker (no cross-device
guarantee, and the glyph measurement the culler needs is per font).

**Case and spacing change a label's box.** Upper case is wider than the same name as written, and `LabelCullMetrics`
`advance_ratio` is the mean advance of the shell's font. LM-3 passes the ratio measured for the case and face in force
(case changes only the *drawn* string, never `MapLabel::name`, the search text or the saved name), and its test reads the
cull's rectangle against the drawn box for upper and lower case. Spacing already flows through `tracking_em`.

### 4.5 Placement and the RustGIS ideas

RustGIS's Labeling pane gathers label settings in one right-hand pane over the existing commands, so undo, the CLI and the
assistant behave the same [page, issue #617, closed by PR #620]. Each idea against what we have, and a verdict:

| Idea [page] | What we have | Verdict |
|---|---|---|
| **Ten placements as a grid** (issue #617: "the ten placements shown as a grid"; RustGIS's ten are placement *modes*, which this document did not read; ours are **positions**) | eight candidate places tried in a fixed order for a landmark name (`POINT_LABEL_CANDIDATES`), no choice by the user | **Included, LM-5.** Per point-class category (landmark first, then settlement names), a 3 x 3 grid plus **Automatic**: ten cells in the mockup. Automatic is today's order and the default, so absent = no change. A fixed position is tried first and, if it collides, falls back to Automatic's order (a pinned place that hides the name would be worse than the choice it replaces) |
| **Line offset above or below** (PR #1756: points from the line to the text's nearest edge, positive above, range -200..200, 0 on the line, default unchanged, stored only when non-zero) | a river name sits 0.75 em above its line, fixed (`RIVER_LABEL_OFFSET_EM`); lakes and ranges sit on theirs | **Included, LM-6.** In **em** of the label's own height (zoom-free, like the existing constant), range -1.5..1.5 [judgement]; the default equals today's value per category (river 0.75, lake and range 0) so an unset world draws as before; a curved name shifts each glyph with its own part of the line and a placement whose bend is too tight for the inside glyphs is skipped, as PR #1756 does and `line_label_layout`'s 25 degree limit already implies |
| **Try other places along the line** (PR #1411: for Parallel or Curved without repeat, a label that does not fit tries other stretches) | a river name is laid on the straightest stretch the zoom shows (`_place_river_labels`); if it collides it is not drawn | **Included, LM-6**, for river, lake and range names only, off by default (today's behaviour). Tries the next-best stretches in order of straightness; deterministic; never moves the anchor or the row's key |
| **Lock** (issue #617: Lock under Map labeling; PR #935 moved Lock, Pause, View Unplaced, Convert into one "Map Labeling" group) | none: the live cull and candidate pass re-decide at every zoom and every regenerate | **Included, LM-5**, per **category** (not per layer; there are no layers). Locking records where each label of the category stands **now** (`locks`), and the live pass treats a locked label as placed by hand: it is never moved or suppressed by a regeneration (the rule an edited label already has, `edited` in `labels_render_list`). Unlock deletes the records. A locked label that no longer exists is dropped silently on load |
| **Two-line wrapping** (issues #3779 points, #3849 polygons: per-class `stack`, off by default; all places on one line first, then two lines broken at the space that gives the shortest longer line, then a callout; not for one-word names, hand-moved or locked labels) | none; a long name is a long line | **Later, LM-7**, owner decision (Q8). It changes a label's box and so the cull; worth it for long region and lake names (the mockup has "The Ostrel Reaches", "Camp of the Third Host"); the break rule and the order above are the ones to take |
| **Try the best interior spot for an area label** (issue #3268) | an area name is at its centroid | **Later**, and not in this scope: it moves a region's name off its centre, which the engine's own comment says would misname the area. A separate owner call |
| **Callouts, View Unplaced, Pause** (issue #617, PR #935) | the live cull drops what does not fit | **Later.** A "not drawn at this zoom" tag per row (View Unplaced's use) is cheap once LM-1 exists; owner Q9 |
| **Label classes by SQL query, symbology, diagrams** (PR #640) | classes by origin | **Skipped** (`RUSTGIS_STUDY.md` row 3): no attribute tables |

The line-offset and other-places controls show only for the line categories, the grid only for the point categories, Lock for
all, and wrapping disabled with a "later" mark, as the mockup draws it.

### 4.6 Forms

All three forms are one window class reading `DccTheme.is_phone()` and `is_tablet()` at build time and re-presented in place
across a form change (`WindowRepresent`, the roster's pattern, MS-1 S4.5): its capture holds scroll, filters, group mode,
selection (as keys) and the open style scope.

| | Desktop | Tablet | Phone |
|---|---|---|---|
| Layout | three columns: filters 208, list, style 330 (all dp as the mockup) | filters and list; **Labels / Style** tabs; style takes the body | one column: a find field, group toggle and a one-line **scrolling chip row** above the list; **Labels / Style** tabs; the faction chips and the three "show" toggles move behind a **Filters** sheet |
| Row | verbs inline | verbs inline, 44 dp | tap a row to select and open its **action line** (Locate, Edit, Hide, Reset or Delete, each 44 dp tall and a quarter of the width); the select box is a 44 dp target |
| Locate / Edit | the window stays open | stays, docked left of the map | the sheet **minimises to a 44 dp "Label manager" return chip** so the map and the Label form can be seen; the chip reopens it where it was |
| Opened from | `Records` menu or `Window` menu, the CARTO dock's Labels category, the command index, a label's context card | same | MENU, the CARTO Labels drawer, the command index, the context card |
| Targets | rows 38 dp, buttons 28 dp (desktop only) | 44 dp floor, measured | 44 dp floor, measured in the safe area (`DESIGN_HANDOFF.md`) |

The menu home is Q1; the default is `Records ▸ Label manager...` because the window is a list of the world's names, beside
the roster and the data manager, with the CARTO dock button as the way in from the tool.

### 4.7 Thousands of labels

A world of 2048 x 1311 has 240 settlement names on the default world and a few hundred river, lake and range names; a larger
or denser world can reach thousands [the first figure `map_overlay.gd`; the rest judgement, LM-0 counts real worlds]. The list
is therefore **virtualised**: the filtered, grouped rows are flattened once into an array of headers and rows (O(n) per filter
change, not per frame), a `ScrollContainer` holds a spacer of the full height and a **fixed pool** of row nodes (the visible
count plus a margin) is re-bound as it scrolls. Fixed row heights (38 / 48 dp) make the arithmetic exact. Group headers are
rows in the same array, sticky while their group is on screen. Nothing in the window is built per label.

There is no virtualised list in the shell today [read], so this is new code with its own probe: a pool that keeps the
selection, the focus and a mid-scroll re-bind correct is where the bugs will be. The read model's cost is separate (4.1).

### 4.8 What it must not change

- **Switch-off equality.** With the window never opened and no style, placement or lock set, every label digest equals the
  tree before the change at x1, x4 and x16 on desktop and phone (`tools/line_labels_drive.gd`, `follow_labels_drive.gd`,
  `labels_cull_dump.gd`; the same bar STATUS records for Rulings IT and JI). Every default in 4.4 and 4.5 is today's value.
- **No switch of its own, and why.** Every new behaviour (a style, a place, an offset, a lock) is **absent until the user
  sets it** and absent means today. That is the §7p rule satisfied by construction for a *per-world user setting*, as
  `auto_overrides` is; it is not a generation change and moves no golden. Q10 asks the owner to confirm that reading; if not,
  LM-3 and LM-5 add one hidden switch (`labels_manager`), on in `params::defaults`, off in `WorldParams::defaults` and off
  when absent on load.
- **The Label tool.** The manager does not draw handles, drag labels or hold an edit session; Edit hands the label to the
  tool and the tool's snapshot-and-revert rules stand. The manager's own writes are the override store's and the new `style`
  store's, each one `anno_scope` step.
- **The engine.** Nothing here touches `generate_labels`' ordering, the candidate sweep or any generation parameter. A
  locked label is a *reservation the live pass reads*, not a change to what the engine emits.
- **Never a deleted simulation record.** The manager deletes hand labels only. A settlement, province, river or lake is a
  world record the settlement and terrain tools own.

## 5. Included, later, skipped (the whole list in one place)

| Item | Verdict | Milestone |
|---|---|---|
| Grouped list by type and by faction, search, filters, multi-select | included | LM-2 |
| Locate, Edit, Hide / Show, Reset (generated), Delete (hand-placed) | included | LM-2 |
| Bulk Hide, Show, Reset, Delete hand-placed, Style selection | included | LM-2 |
| Global and per-category style: font, size, colour, halo, case, spacing, italic; reset; per-world save; grouped undo | included | LM-3 |
| Phone and tablet forms | included | LM-4 |
| Placement grid (point categories), Lock per category | included | LM-5 |
| Line offset, try other places along the line | included | LM-6 |
| Two-line wrapping | **later** (owner decision) | LM-7 |
| "Not drawn at this zoom" tag and filter (View Unplaced's use) | later | after LM-2 |
| Halo colour, label weight (no bold face is bundled) | later | Q6 |
| Interior best-spot for area names, callouts, SQL classes | not in this scope | none |

## 6. Milestones

Each closes only on its bars; a probe uses real input on desktop, tablet and phone with frames that are opened and looked at
(`cartalith-playtest`); every fix has a named literal mutant that turns its check red; `cargo test --workspace` and a parse
check of every touched `.gd` file and `shell/app.gd` are green on the final tree (`MISTAKES.md`).

- **LM-0 Measure and fix the contract. No UI, no behaviour.** On the default world, a 2048 x 1311 New World and a synthetic
  5 000-label world: count rows per category, check the settlement merge, time the three existing reads and a draft columnar
  read, and re-check that the save holds no class typography. *Bars:* every row has a key; the category counts sum to the
  row count; the default world lists exactly one settlement row per settlement; median of 7 (with min..max) for the draft
  read at 5 000 rows **at or under 40 ms** or the columnar shape is revisited; the typography finding is confirmed or
  corrected in writing.
- **LM-1 The read model.** `label_manager_rows` and its faction rule in `label_bridge/`, a doc comment per Ruling BK, no UI.
  *Bars:* a Rust test per category pinning its row and faction against a built world (literals, not the function's own
  output); determinism over two builds; an Unclaimed row never carries faction 0; mutants on the category rule, the merge key
  and the faction rule each turn a test red; a row's `key` equals `auto_key` of the label the override store holds.
- **LM-2 The window: list, filters, verbs, multi-select.** The window with a virtualised list, desktop form first, the command
  index entry and the menu row, Locate / Edit / Hide / Reset / Delete and the bulk bar, grouped undo. *Bars (desktop, real
  input):* 5 000 rows open in **at most 150 ms** and hold **at most 60 row nodes** at any scroll position; a scroll step re-binds
  in **at most 8 ms** (medians of 7, min..max, run alone); Delete on a hand label removes exactly it and one Undo restores it;
  Reset and Hide never delete a generated row (the same row is listed after, with its flag); a 200-row bulk Hide is **one**
  undo step and one Undo restores all 200; Locate leaves the label inside the view and selected; every category and faction
  count in the window equals the read model's; a mixed bulk Delete reports the generated rows it left. Switch-off digests equal.
- **LM-3 Style: global and per category.** The `style` member of `labels.json`, the Rust resolver, the extended
  `labels_render_list`, `_label_font_for` for all four faces, case and spacing in `_draw_labels` and the box measurement,
  the panel, reset, undo. *Bars:* save, reopen and the same render-list digest; an old save with no `style` is byte-identical
  on a re-save; precedence tested by one mutant per tier (label, category, global, default); a slider drag is one undo step;
  upper case does not make the culler's rectangle narrower than the drawn box (measured, both cases); unset = switch-off
  digests equal; a frame at x1, x4 and x16 of a category restyle and of a global restyle, opened and read.
- **LM-4 Tablet and phone.** The tabs, the Filters sheet, the action line, the return chip, `represent_capture`. *Bars:*
  every target at or above 44 dp measured on the tablet (1280 x 800) and the phone (393 x 852 and 1080 x 2340 at density
  2.8125) at the touch-target level, not the layout; a form change with the window open keeps scroll, filters and selection;
  no horizontal scroll at 393 dp apart from the chip row; a device frame on the Pad and the 6T once available (owner-run).
- **LM-5 Placement grid and Lock.** The `place` and `locks` members, the grid for landmark and settlement-name categories,
  the live pass reading a lock as placed by hand. *Bars:* a fixed place is the label's place whenever it is free, and falls
  back to Automatic's order when it is not (test on a constructed collision); Automatic and no setting give today's digest; a
  locked category's labels keep their places across a regenerate and a save and reopen (compared by position, not by
  digest); an unlock restores the generator's places; a mutant that ignores the lock turns the test red.
- **LM-6 Line offset and other places.** The offset and the other-places option for river, lake and range names in
  `_place_river_labels` and `_lay_follow_line`. *Bars:* offset 0.75 on a river equals today's digest; offset -0.75 puts the
  name below the line and +0.75 above (geometry test on a constructed polyline, upright rule intact); a tight bend skips a
  placement rather than overlapping glyphs; "other places" off equals today, on tries stretches in a fixed order (two runs
  identical); frames at x4 and x16.
- **LM-7 Two-line wrapping.** Only if the owner approves (Q8). Point-class names first; the order one line, two lines,
  nothing. *Bars:* a name wraps only when no one-line place fits; a one-word, hand-moved or locked name never wraps; the
  box measurement and the cull agree with the drawn two-line box; off equals today.
- **LM-8 Close-out.** STATUS entry, the OUTSTANDING row removed, `FEATURES.md` line, a coverage pass on the new strings
  (`DccWidgets.note` text through `ux-copy` review), the digests re-run on the final tree after the last rebase.

### 6.1 LM-0 as measured (2026-12-07)

Measured in the real desktop shell (1600 x 900, scratch APPDATA) by `godot-project/tools/lm_drive.gd` (`LM_MODE=measure`),
after the shell's own world sequence (generate, markers, the landmark run, the labelling pass). Logs in
`cartalith-native/docs/evidence/label-manager-lm0-lm2-2026-12-07/`. Timings are medians of 7 with min..max, run alone,
debug build of the extension (`dev` profile, optimised).

| World | Rows | Continent | Region | Settlement | Lake | River | Range | Landmark | Hand | Claimed by a faction |
|---|---|---|---|---|---|---|---|---|---|---|
| Default (483920, 2048 x 1311, 1 200 km, sea 0.42) | 693 | 2 | 10 | 244 | 9 | 315 | 2 | 111 | 0 | 688 |
| New world (7731, 2048 x 1311, 1 200 km, sea 0.45) | 749 | 3 | 8 | 244 | 7 | 371 | 3 | 113 | 0 | 742 |
| Default plus 4 307 hand labels | 5 000 | 2 | 10 | 244 | 9 | 315 | 2 | 111 | 4 307 | 3 266 |

- **Keys and counts close** on all three: every row has a key, keys are unique, the categories sum to the row count, and no
  Unclaimed row carries faction 0.
- **Settlement merge.** The default world now has **244** named settlements (not the 240 of §4.1 and §4.7, which came from an
  older `map_overlay.gd` note; generation has moved since), and the read model lists exactly **244** settlement rows: one per
  settlement, pins and generated rows merged by `auto_key`.
- **Timings at 5 000 rows:** `label_list` 13.04 ms (12.93..14.47), `auto_label_list` 2.65 ms (2.64..2.80),
  `labels_render_list` 16.92 ms (16.77..18.13), the columnar `label_manager_rows` **2.03 ms (2.02..2.91)**, against the
  40 ms bar: the columnar shape stands. On the default world (693 rows) the four reads take 0.00, 2.70, 0.92 and 0.87 ms.
- **Typography:** confirmed. `project_bridge.rs` has no typography in any DTO (a grep for `typograph` finds nothing), and
  `cartography_workspace.gd` stores no class style through `DccSettings`; the dock's dials are the only home, as §2 says.
- **The list size:** a real 2048 x 1311 world lists about 700 labels, so the thousands of §4.7 come only from hand labels; the
  window was measured at 5 000 (§6, LM-2 bars) all the same.

## 7. Risks

1. **Two UIs for one dial.** The dock's "Role defaults" and the manager both write class typography. Mitigation: one slot,
   two views (4.4); a test that a change in either shows in the other.
2. **Virtualised list correctness** (selection and focus across re-bind, keyboard and screen-reader paths): new code, no shell
   precedent. Mitigation: a probe that scrolls and selects with real input at three sizes before LM-2 closes.
3. **Case changes the box.** A culler that thinks the box is narrower than it is lets labels overlap. Mitigation: measured
   advance per case (4.4) and a bar.
4. **Lock and regenerate.** A locked label whose feature moved after an edit to the world, a river re-routed, a settlement
   renamed (which re-keys it). Mitigation: a lock is keyed like an override and re-filed by the same rule `refile_pin_edit`
   uses for a re-keyed name; a lock whose key vanishes is dropped on load and the status line says how many.
5. **Delete confusion.** A user who expects a deleted generated label to be gone. Mitigation: the button is Reset, never
   Delete, on those rows, with a tooltip, and the bulk confirm names what was left alone (4.3).
6. **Faction cost and meaning.** A plurality along a long river is a label, not a fact; a map with no civilisation has no
   factions. Mitigation: Unclaimed, and the Faction toggle hidden when the world has none (the Records rule: dash with its
   reason, never a bare 0).
7. **Scope creep toward cartography software.** The RustGIS pane is a GIS tool's; this is a map-maker's. Only the five ideas
   in 4.5 are taken; everything else is skipped or later on purpose.
8. **Fonts.** Four bundled faces; the assistant, the export and the 3D view each draw text. Mitigation: LM-3 lists every
   consumer of `font` and checks each (the export draws labels through its own path; `EXPORT_SCOPE.md`).

## 8. Owner questions

Every question has a default; an unanswered one proceeds on it.

| # | Question | Default |
|---|---|---|
| Q1 | Where does the window open from? | `Records ▸ Label manager...`, the CARTO dock's Labels category, the command index and a label's context card; phone via MENU and the CARTO drawer |
| Q2 | Is "type" the eight categories of 4.1 (settlement, region, continent, lake, river, range, landmark, hand-placed), with water split into lake and river? | yes; the five engine classes stay underneath |
| Q3 | May a **hand-placed** label be hidden (a new `hidden` field, absent = shown)? | yes, so Hide means the same on every row |
| Q4 | Should the manager write the five classes' size, halo and tracking into the **same** slot as the CARTO Role defaults (one source), rather than its own? | yes, one source; the dock's dead Font / Weight / Case rows are replaced by the manager's |
| Q5 | Does the per-label font picker gain Cinzel and Fira Sans, or stay at Default, IBM Plex Mono, Fira Code? | gain them (one table, one place) |
| Q6 | Halo colour and a bold weight (no bold face of the label font is bundled)? | later; halo colour first, the same dark outline until then |
| Q7 | Is the Lock per **category** enough, or do you want it per label from the row? | per category now; a per-label lock is the same record and can follow |
| Q8 | Two-line wrapping of long names: build it (LM-7)? | later; decide after LM-5 and LM-6 are seen |
| Q9 | A "not drawn at this zoom" tag and filter on each row (RustGIS's View Unplaced)? | later |
| Q10 | Are these user settings, absent = today, enough without a section 7p switch? | yes; if you prefer the switch, LM-3 and LM-5 add `labels_manager` as 4.8 says |
| Q11 | Faction by territory owner at the anchor (4.1), or by the owner's own record where one exists (a region's province, a river's `river_owner`)? | the territory rule for every row, so one rule explains the list; a region keeps its province's faction |
| Q12 | Sort inside a group: name, or weight (population, area, importance)? | name, with a sort choice in the header |
| Q13 | Does Locate raise the zoom to where the name is drawn, or only centre? | raise to the name's floor, never lower |

## 9. What the mockup shows and what it only suggests

`design/label-manager-2026-12-07/label-manager.html` is self-contained (inline CSS and JS, Google Fonts for the bundled
faces, `DESIGN_HANDOFF.md`'s dark tokens, an invented world "Vael Orrin"). It **shows**: the grouped list by type and by
faction with counts; type and faction chips, search, the three "show" toggles; Locate, Edit, Hide / Show, Reset and Delete
with the semantics of 4.3 (Delete on hand labels only, a confirm, Undo); multi-select by box, group box, shift-click and
Select all, with the bulk bar and its mixed-selection message; the style panel with scope menu, all seven fields, the
precedence hint, Reset this scope and Reset all, and a live preview (a point mark or a line, with the halo, case, spacing
and italic applied); the ten-cell placement grid, the line offset, other places, Lock and the disabled wrapping box with its
"later" mark; and the desktop, tablet and phone layouts by container query (the device switch, or the page width). It only
**suggests**: row counts (38 rows, not thousands; the virtualised list is not drawn), the exact paddings, the sheet that
holds the phone's faction chips (they are simply hidden there), the return chip (not drawn), and every figure in
section 6, which are targets. Nothing in it is saved.

## 10. Sources

Read in this tree on 2026-12-07: `cartalith-civ/src/labels.rs`, `labels/follow.rs`, `labels/range.rs`;
`cartalith-godot/src/label_bridge.rs` and `label_bridge/auto.rs`, `generate.rs`, `line.rs`; `project_bridge.rs` (`LabelsDoc`,
`AutoOverrideDto`); `godot-project/map_overlay.gd`, `shell/workspaces/cartography_workspace.gd`; `STATUS.md` (labels, the
river, lake and range entries, "Labels on touch"); `RUSTGIS_STUDY.md`; `DESIGN_HANDOFF.md`. RustGIS (opengeos/RustGIS,
Apache-2.0), pages read 2026-12-07: issue 617 (the Labeling pane; closed by pull request 620), pull requests 935, 802, 1411
and 1756, issues 3779, 3849 and 3268. Concepts are taken, no code is copied.
